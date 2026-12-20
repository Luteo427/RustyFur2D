# Записи 658001–659000

[По модулям](README.md) · [Предыдущий том](symbols-0658.md) · [Следующий том](symbols-0660.md)

<a id="sym-658001"></a>

## UMusicClock::GetCurrentSectionIndex

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 244 · function

```
int32 UMusicClock::GetCurrentSectionIndex() const
```

AST · строки 244–252

```
246 Объявляет — const ISongMapEvaluator* Maps = GetSongMaps();
247 Если (Maps)
249   Возвращает Maps->GetSectionIndexAtTick(CurrentPos.CurrentSongSection.StartTick)
251 Возвращает -1
```

<a id="sym-658002"></a>

## UMusicClock::GetCurrentSectionStartMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 254 · function

```
float UMusicClock::GetCurrentSectionStartMs() const
```

AST · строки 254–262

```
256 Объявляет — const ISongMapEvaluator* Maps = GetSongMaps();
257 Если (Maps)
259   Возвращает Maps->TickToMs(CurrentPos.CurrentSongSection.StartTick)
261 Возвращает 0.f
```

<a id="sym-658003"></a>

## UMusicClock::GetCurrentSectionLengthMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 264 · function

```
float UMusicClock::GetCurrentSectionLengthMs() const
```

AST · строки 264–272

```
266 Объявляет — const ISongMapEvaluator* Maps = GetSongMaps();
267 Если (Maps)
269   Возвращает Maps->TickToMs(CurrentPos.CurrentSongSection.LengthTicks)
271 Возвращает 0.f
```

<a id="sym-658004"></a>

## UMusicClock::GetDistanceFromCurrentBeat

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 274 · function

```
float UMusicClock::GetDistanceFromCurrentBeat() const
```

AST · строки 274–277

```
276 Возвращает CurrentPos.BeatsIncludingCountIn - FMath::FloorToFloat(CurrentPos.BeatsIncludingCountIn)
```

<a id="sym-658005"></a>

## UMusicClock::GetDistanceToNextBeat

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 279 · function

```
float UMusicClock::GetDistanceToNextBeat() const
```

AST · строки 279–282

```
281 Возвращает 1.0f - GetDistanceFromCurrentBeat()
```

<a id="sym-658006"></a>

## UMusicClock::GetDistanceToClosestBeat

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 284 · function

```
float UMusicClock::GetDistanceToClosestBeat() const
```

AST · строки 284–288

```
286 Объявляет — float Dist = GetDistanceFromCurrentBeat();
287 Возвращает FMath::Min(Dist, 1.0f - Dist)
```

<a id="sym-658007"></a>

## UMusicClock::GetDistanceFromCurrentBar

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 290 · function

```
float UMusicClock::GetDistanceFromCurrentBar() const
```

AST · строки 290–293

```
292 Возвращает CurrentPos.BarsIncludingCountIn - FMath::FloorToFloat(CurrentPos.BarsIncludingCountIn)
```

<a id="sym-658008"></a>

## UMusicClock::GetDistanceToNextBar

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 295 · function

```
float UMusicClock::GetDistanceToNextBar() const
```

AST · строки 295–298

```
297 Возвращает 1.0f - GetDistanceFromCurrentBar()
```

<a id="sym-658009"></a>

## UMusicClock::GetDistanceToClosestBar

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 300 · function

```
float UMusicClock::GetDistanceToClosestBar() const
```

AST · строки 300–304

```
302 Объявляет — float Dist = GetDistanceFromCurrentBar();
303 Возвращает FMath::Min(Dist, 1.0f - Dist)
```

<a id="sym-658010"></a>

## UMusicClock::GetDeltaBar

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 306 · function

```
float UMusicClock::GetDeltaBar() const
```

AST · строки 306–309

```
308 Возвращает DeltaBarF
```

<a id="sym-658011"></a>

## UMusicClock::GetDeltaBeat

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 311 · function

```
float UMusicClock::GetDeltaBeat() const
```

AST · строки 311–314

```
313 Возвращает DeltaBeatF
```

<a id="sym-658012"></a>

## UMusicClock::LoopedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 316 · function

```
bool UMusicClock::LoopedThisFrame() const
```

AST · строки 316–319

```
318 Возвращает bLoopedThisFrame
```

<a id="sym-658013"></a>

## UMusicClock::SeekedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 321 · function

```
bool UMusicClock::SeekedThisFrame() const
```

AST · строки 321–324

```
323 Возвращает bSeekedThisFrame
```

<a id="sym-658014"></a>

## UMusicClock::IsLooping

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 326 · function

```
bool UMusicClock::IsLooping() const
```

AST · строки 326–330

```
328 Объявляет — IMusicSource* SourcePtr = GetValidSource();
329 Возвращает SourcePtr ? SourcePtr->IsLooping() : false
```

<a id="sym-658015"></a>

## UMusicClock::GetLoopStartMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 332 · function

```
float UMusicClock::GetLoopStartMs() const
```

AST · строки 332–336

```
334 Объявляет — IMusicSource* SourcePtr = GetValidSource();
335 Возвращает SourcePtr ? SourcePtr->GetLoopStartMs() : 0.f
```

<a id="sym-658016"></a>

## UMusicClock::GetLoopLengthMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 338 · function

```
float UMusicClock::GetLoopLengthMs() const
```

AST · строки 338–342

```
340 Объявляет — IMusicSource* SourcePtr = GetValidSource();
341 Возвращает SourcePtr ? SourcePtr->GetLoopLengthMs() : 0.f
```

<a id="sym-658017"></a>

## UMusicClock::GetSongMaps

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 344 · function

```
const ISongMapEvaluator * UMusicClock::GetSongMaps() const
```

AST · строки 344–352

```
346 Объявляет — IMusicSource* SourcePtr = GetValidSource();
347 Если (SourcePtr)
349   Возвращает SourcePtr->GetCurrentSongMapEvaluator()
351 Возвращает nullptr
```

<a id="sym-658018"></a>

## UMusicClock::GetSongLengthMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 354 · function

```
float UMusicClock::GetSongLengthMs() const
```

AST · строки 354–362

```
356 Объявляет — const ISongMapEvaluator* Maps = GetSongMaps();
357 Если (Maps)
359   Возвращает Maps->GetSongLengthMs()
361 Возвращает 0.f
```

<a id="sym-658019"></a>

## UMusicClock::GetSongRemainingMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 364 · function

```
float UMusicClock::GetSongRemainingMs() const
```

AST · строки 364–372

```
366 Объявляет — float LengthMs = GetSongLengthMs();
367 Если (LengthMs <= 0.f)
369   Возвращает 0.f
371 Возвращает FMath::Max(0.f, LengthMs - (CurrentPos.SecondsIncludingCountIn * 1000.f))
```

<a id="sym-658020"></a>

## UMusicClock::TryGetAudioSourceLocation

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 374 · function

```
TOptional<FVector> UMusicClock::TryGetAudioSourceLocation() const
```

AST · строки 374–382

```
376 Объявляет — IMusicSource* SourcePtr = GetValidSource();
377 Если (SourcePtr)
379   Возвращает SourcePtr->TryGetAudioSourceLocation()
381 Возвращает {}
```

<a id="sym-658021"></a>

## UMusicClock::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 385 · function

```
FString UMusicClock::GetDisplayName() const
```

AST · строки 385–393

```
387 Объявляет — IMusicSource* SourcePtr = GetValidSource();
388 Если (SourcePtr)
390   Возвращает SourcePtr->GetDisplayName()
392 Возвращает TEXT("UMusicClock (no source)")
```

<a id="sym-658022"></a>

## UMusicClock::UpdatePlaybackRate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 396 · function

```
void UMusicClock::UpdatePlaybackRate(const FMidiSongPos & SongPos,float InClockAdvanceRate)
```

AST · строки 396–423

```
398 Объявляет — bool bChanged = false;
400 Если (!FMath::IsNearlyEqual(Tempo, SongPos.Tempo))
402   Записывает в Tempo значение SongPos.Tempo
403   Записывает в bChanged значение true
405 Если (!FMath::IsNearlyEqual(ClockAdvanceRate, InClockAdvanceRate))
407   Записывает в ClockAdvanceRate значение InClockAdvanceRate
408   Записывает в bChanged значение true
410 Если (TimeSignatureNum != SongPos.TimeSigNumerator || TimeSignatureDenom != SongPos.TimeSigDenominator)
412   Записывает в TimeSignatureNum значение SongPos.TimeSigNumerator
413   Записывает в TimeSignatureDenom значение SongPos.TimeSigDenominator
414   Записывает в bChanged значение true
417 Если (bChanged)
419   Объявляет — float BPM = GetCurrentBeatsPerMinute();
420   Записывает в CurrentBeatsPerSecondCached значение (BPM / 60.0f) * ClockAdvanceRate
421   Записывает в CurrentBarsPerSecondCached значение (TimeSignatureNum > 0) ? (CurrentBeatsPerSecondCached / TimeSignatureNum) : 0.f
```

<a id="sym-658023"></a>

## UMusicClock::BroadcastSongPosChanges

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 425 · function

```
void UMusicClock::BroadcastSongPosChanges()
```

AST · строки 425–458

```
427 Если (!CurrentPos.IsValid())
429   Завершает вызов без значения
432 Объявляет — const int32 CurrBar = FMath::FloorToInt32(CurrentPos.BarsIncludingCountIn);
433 Если (LastBroadcastBar != CurrBar)
435   Вызывает BarEvent.Broadcast(CurrentPos.Timestamp.Bar)
436   Записывает в LastBroadcastBar значение CurrBar
439 Объявляет — const int32 CurrBeat = FMath::FloorToInt32(CurrentPos.BeatsIncludingCountIn);
440 Если (LastBroadcastBeat != CurrBeat)
442   Вызывает BeatEvent.Broadcast(CurrBeat, FMath::FloorToInt32(CurrentPos.Timestamp.Beat))
443   Записывает в LastBroadcastBeat значение CurrBeat
446 Объявляет — const FSongSection& SongSection = CurrentPos.CurrentSongSection;
447 Если (LastBroadcastSection.StartTick != SongSection.StartTick || LastBroadcastSection.LengthTicks != SongSection.LengthTicks)
449   Объявляет — const ISongMapEvaluator* Maps = GetSongMaps();
450   Если (Maps)
452     Объявляет — float SectionStartMs = Maps->TickToMs(SongSection.StartTick);
453     Объявляет — float SectionLengthMs = Maps->TickToMs(SongSection.LengthTicks);
454     Вызывает SectionEvent.Broadcast(SongSection.Name, SectionStartMs, SectionLengthMs)
456   Записывает в LastBroadcastSection значение FSongSection(SongSection.Name, SongSection.StartTick, SongSection.LengthTicks)
```

<a id="sym-658024"></a>

## Harmonix::ITimeSource::SourceEventFromStateTransition

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/TimeSource.cpp, строка 5 · function

```
Harmonix::ESourceEvent Harmonix::ITimeSource::SourceEventFromStateTransition(ESourceState PrevState,ESourceState NewState)
```

Границы Ctags · строки 5–43

```
7 Выбор ветви — switch (PrevState)
9   Ветка ESourceState::Stopped
10     Выбор ветви — switch (NewState)
12       Ветка ESourceState::Running
13         Возвращает ESourceEvent::Start
14       Ветка default
15         Возвращает ESourceEvent::None
17   Ветка ESourceState::Running
18     Выбор ветви — switch (NewState)
20       Ветка ESourceState::Running
21         Возвращает ESourceEvent::Advance
22       Ветка ESourceState::Stopped
23         Возвращает ESourceEvent::Stop
24       Ветка ESourceState::Paused
25         Возвращает ESourceEvent::Pause
26       Ветка default
27         Возвращает ESourceEvent::None
29   Ветка ESourceState::Paused
30     Выбор ветви — switch (NewState)
32       Ветка ESourceState::Running
33         Возвращает ESourceEvent::Continue
34       Ветка ESourceState::Stopped
35         Возвращает ESourceEvent::Stop
36       Ветка ESourceState::Paused
37       Ветка default
38         Возвращает ESourceEvent::None
40   Ветка default
41     Возвращает ESourceEvent::None
```

<a id="sym-658025"></a>

## Harmonix::FWorldTimeSourceController::FWorldTimeSourceController

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/WorldTimeSourceController.cpp, строка 7 · function

```
Harmonix::FWorldTimeSourceController::FWorldTimeSourceController(UObject * InContextObj)
```

Границы Ctags · строки 7–10

```
9 Пустое тело функции.
```

<a id="sym-658026"></a>

## Harmonix::FWorldTimeSourceController::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/WorldTimeSourceController.cpp, строка 12 · function

```
FString Harmonix::FWorldTimeSourceController::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "RealTimeSourceController". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 12–15

```
14 Возвращает TEXT("RealTimeSourceController")
```

<a id="sym-658027"></a>

## Harmonix::FWorldTimeSourceController::TryGetAudioSourceLocation

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/WorldTimeSourceController.cpp, строка 17 · function

```
TOptional<FVector> Harmonix::FWorldTimeSourceController::TryGetAudioSourceLocation() const
```

Границы Ctags · строки 17–20

```
19 Возвращает {}
```

<a id="sym-658028"></a>

## Harmonix::FWorldTimeSourceController::GetDeltaTime

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/WorldTimeSourceController.cpp, строка 22 · function

```
double Harmonix::FWorldTimeSourceController::GetDeltaTime() const
```

Границы Ctags · строки 22–34

```
24 Если (TStrongObjectPtr<UObject> Obj = ContextObj.Pin())
26   Если (const UWorld* World = Obj->GetWorld())
28     Объявляет — FGameTime GameTime = World->GetTime();
29     Возвращает GameTime.GetDeltaWorldTimeSeconds()
33 Возвращает 0.0
```

<a id="sym-658029"></a>

## Harmonix::FWorldTimeSourceController::Update

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/WorldTimeSourceController.cpp, строка 37 · function

```
void Harmonix::FWorldTimeSourceController::Update()
```

Границы Ctags · строки 37–93

```
39 Объявляет — double DeltaTime = GetDeltaTime() * Speed;
41 Записывает в LatestSourceEvent значение ESourceEvent::None
43 Выбор ветви — switch (TransportRequest)
45   Ветка default
46     Выходит из ближайшего цикла или switch — break;
47   Ветка ETransportRequest::Stop
48     Записывает в CurrentSourceState значение ESourceState::Stopped
49     Записывает в LatestSourceEvent значение ESourceEvent::Stop
50     Записывает в RunTimeSeconds значение 0.0
51     Выходит из ближайшего цикла или switch — break;
52   Ветка ETransportRequest::Play
53     Если (CurrentSourceState == ESourceState::Stopped)
55       Записывает в RunTimeSeconds значение SeekRequestTime
56       Записывает в CurrentSourceState значение ESourceState::Running
57       Записывает в LatestSourceEvent значение ESourceEvent::Start
59     Выходит из ближайшего цикла или switch — break;
60   Ветка ETransportRequest::Pause
61     Если (CurrentSourceState == ESourceState::Running)
63       Записывает в CurrentSourceState значение ESourceState::Paused
64       Записывает в LatestSourceEvent значение ESourceEvent::Pause
66     Выходит из ближайшего цикла или switch — break;
67   Ветка ETransportRequest::Continue
68     Если (CurrentSourceState == ESourceState::Paused)
70       Записывает в CurrentSourceState значение ESourceState::Running
71       Записывает в LatestSourceEvent значение ESourceEvent::Continue
73     Выходит из ближайшего цикла или switch — break;
74   Ветка ETransportRequest::Seek
75     Если (CurrentSourceState != ESourceState::Stopped)
77       Записывает в RunTimeSeconds значение SeekRequestTime
78       Записывает в LatestSourceEvent значение ESourceEvent::Seek
80     Выходит из ближайшего цикла или switch — break;
83 Если (CurrentSourceState == ESourceState::Running)
85   Обновляет RunTimeSeconds операцией += с DeltaTime
86   Если (LatestSourceEvent == ESourceEvent::None)
88     Записывает в LatestSourceEvent значение ESourceEvent::Advance
92 Записывает в TransportRequest значение ETransportRequest::None
```

<a id="sym-658030"></a>

## Harmonix::FWorldTimeSourceController::GetCurrentSourceState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/WorldTimeSourceController.cpp, строка 95 · function

```
Harmonix::ESourceState Harmonix::FWorldTimeSourceController::GetCurrentSourceState() const
```

Границы Ctags · строки 95–98

```
97 Возвращает CurrentSourceState
```

<a id="sym-658031"></a>

## Harmonix::FWorldTimeSourceController::GetLatestSourceEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/WorldTimeSourceController.cpp, строка 100 · function

```
Harmonix::ESourceEvent Harmonix::FWorldTimeSourceController::GetLatestSourceEvent() const
```

Границы Ctags · строки 100–103

```
102 Возвращает LatestSourceEvent
```

<a id="sym-658032"></a>

## Harmonix::FWorldTimeSourceController::GetCurrentTime

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/WorldTimeSourceController.cpp, строка 105 · function

```
double Harmonix::FWorldTimeSourceController::GetCurrentTime() const
```

Границы Ctags · строки 105–108

```
107 Возвращает RunTimeSeconds
```

<a id="sym-658033"></a>

## Harmonix::FWorldTimeSourceController::GetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/WorldTimeSourceController.cpp, строка 110 · function

```
float Harmonix::FWorldTimeSourceController::GetSpeed() const
```

Границы Ctags · строки 110–122

```
112 Если (TStrongObjectPtr<UObject> Obj = ContextObj.Pin())
114   Если (const UWorld* World = Obj->GetWorld())
116     Объявляет — FGameTime GameTime = World->GetTime();
117     Возвращает GameTime.GetTimeDilation() * Speed
121 Возвращает 0.0
```

<a id="sym-658034"></a>

## Harmonix::FWorldTimeSourceController::SetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/WorldTimeSourceController.cpp, строка 124 · function

```
void Harmonix::FWorldTimeSourceController::SetSpeed(float InSpeed)
```

Границы Ctags · строки 124–127

```
126 Записывает в Speed значение FMath::Clamp(InSpeed, 0.01f, 10.0f)
```

<a id="sym-658035"></a>

## Harmonix::FWorldTimeSourceController::Start

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/WorldTimeSourceController.cpp, строка 129 · function

```
void Harmonix::FWorldTimeSourceController::Start(float InStartTime)
```

Границы Ctags · строки 129–133

```
131 Записывает в SeekRequestTime значение FMath::Max(InStartTime, 0.0f)
132 Записывает в TransportRequest значение ETransportRequest::Play
```

<a id="sym-658036"></a>

## Harmonix::FWorldTimeSourceController::Stop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/WorldTimeSourceController.cpp, строка 135 · function

```
void Harmonix::FWorldTimeSourceController::Stop()
```

Выполняет присваивание TransportRequest из ETransportRequest::Stop. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 135–138

```
137 Записывает в TransportRequest значение ETransportRequest::Stop
```

<a id="sym-658037"></a>

## Harmonix::FWorldTimeSourceController::Pause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/WorldTimeSourceController.cpp, строка 140 · function

```
void Harmonix::FWorldTimeSourceController::Pause()
```

Выполняет присваивание TransportRequest из ETransportRequest::Pause. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 140–143

```
142 Записывает в TransportRequest значение ETransportRequest::Pause
```

<a id="sym-658038"></a>

## Harmonix::FWorldTimeSourceController::Continue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/WorldTimeSourceController.cpp, строка 145 · function

```
void Harmonix::FWorldTimeSourceController::Continue()
```

Выполняет присваивание TransportRequest из ETransportRequest::Continue. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 145–148

```
147 Записывает в TransportRequest значение ETransportRequest::Continue
```

<a id="sym-658039"></a>

## Harmonix::FWorldTimeSourceController::Seek

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/WorldTimeSourceController.cpp, строка 150 · function

```
void Harmonix::FWorldTimeSourceController::Seek(float InSeekTime)
```

Границы Ctags · строки 150–154

```
152 Записывает в TransportRequest значение ETransportRequest::Seek
153 Записывает в SeekRequestTime значение FMath::Max(InSeekTime, 0.0f)
```

<a id="sym-658040"></a>

## UHarmonixMusicEnvironmentMetronome::Initialize

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 25 · function

```
bool UHarmonixMusicEnvironmentMetronome::Initialize(UWorld * InWorld)
```

AST · строки 25–33

```
27 Если (!bMetasoundIsPlaying)
29   Если (!BuildAndStartMetasound(InWorld))
30     Возвращает false
32 Возвращает true
```

<a id="sym-658041"></a>

## UHarmonixMusicEnvironmentMetronome::Tick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 35 · function

```
void UHarmonixMusicEnvironmentMetronome::Tick(float DeltaSecs)
```

AST · строки 35–38

```
36 Пустое тело функции.
```

<a id="sym-658042"></a>

## UHarmonixMusicEnvironmentMetronome::Start

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 40 · function

```
void UHarmonixMusicEnvironmentMetronome::Start(double FromSeconds)
```

AST · строки 40–59

```
42 Вызывает UE_LOGF(LogMIDI, Verbose, "UHarmonixMusicEnvironmentMetronome: Starting Metronome at %f seconds", FromSeconds)
44 Если (!AudioComponent || !MusicClockComponent)
46   Завершает вызов без значения
49 Вызывает RebuildMidiFile()
50 Записывает в SecondsWhenStarted значение FromSeconds
51 Записывает в MusicalTimeWhenStarted значение MidiFile->GetSongMaps()->GetMusicalTimeAtSeconds(FromSeconds)
52 Объявляет — FAudioParameter MidiFileParam(TEXT("MIDI File"), MidiFile);
53 Объявляет — FAudioParameter SeekTargetMs(TEXT("SeekTarget"), static_cast<float>(FromSeconds * 1000.0f));
54 Вызывает AudioComponent->Activate()
55 Вызывает AudioComponent->SetParameter(MoveTemp(MidiFileParam))
56 Вызывает AudioComponent->SetParameter(MoveTemp(SeekTargetMs))
57 Вызывает AudioComponent->SetTriggerParameter(TEXT("PlayMetronome"))
58 Вызывает MusicClockComponent->Start()
```

<a id="sym-658043"></a>

## UHarmonixMusicEnvironmentMetronome::Seek

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 61 · function

```
void UHarmonixMusicEnvironmentMetronome::Seek(double ToSeconds)
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-658044"></a>

## UHarmonixMusicEnvironmentMetronome::Stop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 65 · function

```
void UHarmonixMusicEnvironmentMetronome::Stop()
```

AST · строки 65–78

```
67 Вызывает UE_LOGF(LogMIDI, Verbose, "UHarmonixMusicEnvironmentMetronome: Stopping Metronome")
69 Если (MusicClockComponent)
71   Вызывает MusicClockComponent->Stop()
73 Если (AudioComponent)
75   Вызывает AudioComponent->SetTriggerParameter(TEXT("StopMetronome"))
76   Вызывает AudioComponent->Deactivate()
```

<a id="sym-658045"></a>

## UHarmonixMusicEnvironmentMetronome::Pause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 80 · function

```
void UHarmonixMusicEnvironmentMetronome::Pause()
```

AST · строки 80–86

```
82 Если (AudioComponent)
84   Вызывает AudioComponent->SetTriggerParameter(TEXT("PauseMetronome"))
```

<a id="sym-658046"></a>

## UHarmonixMusicEnvironmentMetronome::Resume

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 88 · function

```
void UHarmonixMusicEnvironmentMetronome::Resume()
```

AST · строки 88–94

```
90 Если (AudioComponent)
92   Вызывает AudioComponent->SetTriggerParameter(TEXT("ContinueMetronome"))
```

<a id="sym-658047"></a>

## UHarmonixMusicEnvironmentMetronome::GetCurrentTempo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 96 · function

```
float UHarmonixMusicEnvironmentMetronome::GetCurrentTempo() const
```

AST · строки 96–99

```
98 Возвращает CurrentTempo
```

<a id="sym-658048"></a>

## UHarmonixMusicEnvironmentMetronome::GetCurrentSpeed

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 101 · function

```
float UHarmonixMusicEnvironmentMetronome::GetCurrentSpeed() const
```

AST · строки 101–104

```
103 Возвращает CurrentSpeed
```

<a id="sym-658049"></a>

## UHarmonixMusicEnvironmentMetronome::IsMuted

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 106 · function

```
bool UHarmonixMusicEnvironmentMetronome::IsMuted() const
```

AST · строки 106–109

```
108 Возвращает bIsMuted
```

<a id="sym-658050"></a>

## UHarmonixMusicEnvironmentMetronome::GetCurrentVolume

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 112 · function

```
float UHarmonixMusicEnvironmentMetronome::GetCurrentVolume() const
```

AST · строки 112–115

```
114 Возвращает CurrentVolume
```

<a id="sym-658051"></a>

## UHarmonixMusicEnvironmentMetronome::GetCurrentPositionSeconds

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 117 · function

```
double UHarmonixMusicEnvironmentMetronome::GetCurrentPositionSeconds() const
```

AST · строки 117–120

```
119 Возвращает 0.0
```

<a id="sym-658052"></a>

## UHarmonixMusicEnvironmentMetronome::GetPositionSeconds

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 122 · function

```
float UHarmonixMusicEnvironmentMetronome::GetPositionSeconds() const
```

AST · строки 122–130

```
124 Объявляет — float TimeSeconds = (float)SecondsWhenStarted;
125 Если (MusicClockComponent)
127   Возвращает MusicClockComponent->GetPositionSeconds() < TimeSeconds ? TimeSeconds : MusicClockComponent->GetPositionSeconds()
129 Возвращает TimeSeconds
```

<a id="sym-658053"></a>

## UHarmonixMusicEnvironmentMetronome::GetPositionMusicalTime

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 132 · function

```
FMusicalTime UHarmonixMusicEnvironmentMetronome::GetPositionMusicalTime() const
```

AST · строки 132–141

```
134 Объявляет — FMusicalTime CurrentMusicalTime;
135 Если (MusicClockComponent)
137   Записывает в CurrentMusicalTime значение MusicClockComponent->GetPositionMusicalTime()
138   Возвращает MusicalTimeWhenStarted > CurrentMusicalTime ? MusicalTimeWhenStarted : CurrentMusicalTime
140 Возвращает CurrentMusicalTime
```

<a id="sym-658054"></a>

## UHarmonixMusicEnvironmentMetronome::GetPositionAbsoluteTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 143 · function

```
int32 UHarmonixMusicEnvironmentMetronome::GetPositionAbsoluteTick() const
```

AST · строки 143–150

```
145 Если (MusicClockComponent)
147   Возвращает MusicClockComponent->GetPositionAbsoluteTick()
149 Возвращает 0
```

<a id="sym-658055"></a>

## UHarmonixMusicEnvironmentMetronome::GetPositionMusicalTime

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 152 · function

```
FMusicalTime UHarmonixMusicEnvironmentMetronome::GetPositionMusicalTime(const FMusicalTime & SourceSpaceOffset) const
```

AST · строки 152–160

```
154 Объявляет — FMusicalTime MusicalTime;
155 Если (MusicClockComponent)
157   Возвращает MusicClockComponent->GetPositionMusicalTime(SourceSpaceOffset)
159 Возвращает MusicalTime
```

<a id="sym-658056"></a>

## UHarmonixMusicEnvironmentMetronome::GetPositionAbsoluteTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 162 · function

```
int32 UHarmonixMusicEnvironmentMetronome::GetPositionAbsoluteTick(const FMusicalTime & SourceSpaceOffset) const
```

AST · строки 162–169

```
164 Если (MusicClockComponent)
166   Возвращает MusicClockComponent->GetPositionAbsoluteTick(SourceSpaceOffset)
168 Возвращает 0
```

<a id="sym-658057"></a>

## UHarmonixMusicEnvironmentMetronome::Quantize

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 171 · function

```
FMusicalTime UHarmonixMusicEnvironmentMetronome::Quantize(const FMusicalTime & MusicalTime,int32 QuantizationInterval,UFrameBasedMusicMap::EQuantizeDirection Direction) const
```

AST · строки 171–181

```
173 Если (!MusicClockComponent)
175   Возвращает MusicalTime
177 Иначе
179   Возвращает MusicClockComponent->Quantize(MusicalTime, QuantizationInterval, Direction)
```

<a id="sym-658058"></a>

## UHarmonixMusicEnvironmentMetronome::BeginDestroy

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 183 · function

```
void UHarmonixMusicEnvironmentMetronome::BeginDestroy()
```

AST · строки 183–190

```
185 Если (MusicClockComponent)
187   Вызывает MusicClockComponent->Stop()
189 Вызывает UObject::BeginDestroy()
```

<a id="sym-658059"></a>

## UHarmonixMusicEnvironmentMetronome::OnMusicMapSet

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 192 · function

```
void UHarmonixMusicEnvironmentMetronome::OnMusicMapSet()
```

AST · строки 192–201

```
194 Вызывает RebuildMidiFile()
196 Если (AudioComponent)
198   Объявляет — FAudioParameter MidiFileParam(TEXT("MIDI File"), MidiFile);
199   Вызывает AudioComponent->SetParameter(MoveTemp(MidiFileParam))
```

<a id="sym-658060"></a>

## UHarmonixMusicEnvironmentMetronome::OnSetTempo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 203 · function

```
bool UHarmonixMusicEnvironmentMetronome::OnSetTempo(float Bpm)
```

AST · строки 203–219

```
205 Вызывает RebuildMidiFile()
207 Если (!AudioComponent)
209   Возвращает false
212 Объявляет — FAudioParameter MidiFileParam(TEXT("MIDI File"), MidiFile);
213 Вызывает AudioComponent->SetParameter(MoveTemp(MidiFileParam))
215 Объявляет — FAudioParameter TempoParam(TEXT("Tempo"), Bpm);
216 Вызывает AudioComponent->SetParameter(MoveTemp(TempoParam))
217 Записывает в CurrentTempo значение Bpm
218 Возвращает true
```

<a id="sym-658061"></a>

## UHarmonixMusicEnvironmentMetronome::OnSetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 221 · function

```
void UHarmonixMusicEnvironmentMetronome::OnSetSpeed(const float InSpeed)
```

AST · строки 221–231

```
223 Записывает в CurrentSpeed значение InSpeed
224 Если (!AudioComponent)
226   Завершает вызов без значения
229 Объявляет — FAudioParameter VolumeParam(TEXT("Speed"), CurrentSpeed);
230 Вызывает AudioComponent->SetParameter(MoveTemp(VolumeParam))
```

<a id="sym-658062"></a>

## UHarmonixMusicEnvironmentMetronome::OnSetVolume

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 233 · function

```
void UHarmonixMusicEnvironmentMetronome::OnSetVolume(float InVolume)
```

AST · строки 233–243

```
235 Записывает в CurrentVolume значение InVolume
236 Если (!AudioComponent)
238   Завершает вызов без значения
241 Объявляет — FAudioParameter VolumeParam(TEXT("BeepGain"), FMath::Clamp(CurrentVolume, 0.0f, 1.0f));
242 Вызывает AudioComponent->SetParameter(MoveTemp(VolumeParam))
```

<a id="sym-658063"></a>

## UHarmonixMusicEnvironmentMetronome::OnSetMuted

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 245 · function

```
void UHarmonixMusicEnvironmentMetronome::OnSetMuted(bool bInMuted)
```

AST · строки 245–255

```
247 Записывает в bIsMuted значение bInMuted
248 Если (!AudioComponent)
250   Завершает вызов без значения
253 Объявляет — FAudioParameter VolumeParam(TEXT("BeepEnabled"), !bIsMuted);
254 Вызывает AudioComponent->SetParameter(MoveTemp(VolumeParam))
```

<a id="sym-658064"></a>

## UHarmonixMusicEnvironmentMetronome::RebuildMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 258 · function

```
bool UHarmonixMusicEnvironmentMetronome::RebuildMidiFile()
```

AST · строки 258–284

```
260 Записывает в MidiFile значение NewObject<UMidiFile>(this, "MIDI File Music Map", RF_Transient)
261 Если (MusicMap)
263   Перебор — for (const FFrameBasedTimeSignaturePoint& TimeSigPoint : MusicMap->BarMap)
265     Объявляет — const int32 Num = TimeSigPoint.TimeSignature.Numerator;
266     Объявляет — const int32 Den = TimeSigPoint.TimeSignature.Denominator;
267     Вызывает MidiFile->GetSongMaps()->AddTimeSignatureAtBarIncludingCountIn(TimeSigPoint.OnBar, Num, Den)
270   Перебор — for (const FFrameBasedTempoPoint& TempoPoint : MusicMap->TempoMap)
272     Объявляет — int32 MidiTempo = TempoPoint.MicrosecondsPerQuarterNote;
273     Вызывает MidiFile->GetSongMaps()->AddTempoInfoPoint(MidiTempo, TempoPoint.OnTick)
276 Иначе
278   Вызывает MidiFile->GetSongMaps()->AddTempoInfoPoint(Harmonix::Midi::Constants::BPMToMidiTempo(CurrentTempo), 0)
279   Вызывает MidiFile->GetSongMaps()->AddTimeSignatureAtBarIncludingCountIn(0, 4, 4)
282 Вызывает MidiFile->BuildConductorTrack()
283 Возвращает true
```

<a id="sym-658065"></a>

## UHarmonixMusicEnvironmentMetronome::BuildAndStartMetasound

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 287 · function

```
bool UHarmonixMusicEnvironmentMetronome::BuildAndStartMetasound(UWorld * InWorld)
```

AST · строки 287–310

```
289 Если (!BuildMetasound())
291   Возвращает false
293 Вызывает check(SourceBuilder)
294 Записывает в AudioComponent значение NewObject<UAudioComponent>(this, "MetronomeAudio", RF_Transient)
295 Вызывает AudioComponent->SetUISound(true)
296 Вызывает SourceBuilder->Audition(this, AudioComponent, {})
298 Записывает в MusicClockComponent значение NewObject<UMusicClockComponent>(this, "MetronomeClock", RF_Transient)
299 Записывает в MusicClockComponent->MetasoundOutputName значение TEXT("MIDI Clock")
300 Вызывает MusicClockComponent->ConnectToMetasoundOnAudioComponent(AudioComponent)
301 Вызывает MusicClockComponent->Start()
303 Если (MusicMap)
305   Записывает в CurrentTempo значение MusicMap->GetInitialTempo()
308 Записывает в bMetasoundIsPlaying значение true
309 Возвращает true
```

<a id="sym-658066"></a>

## UHarmonixMusicEnvironmentMetronome::BuildMetasound

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 312 · function

```
bool UHarmonixMusicEnvironmentMetronome::BuildMetasound()
```

AST · строки 312–441

```
314 Объявляет — using namespace HarmonixMetasound::Nodes;
316 Если (UMetaSoundBuilderSubsystem* MetaSoundBuilder = GEngine->GetEngineSubsystem<UMetaSoundBuilderSubsystem>())
318   Объявляет — FMetaSoundBuilderNodeOutputHandle Out;
319   Объявляет — FMetasoundFrontendLiteral IntLiteral;
320   Объявляет — EMetaSoundBuilderResult Result;
322   Записывает в SourceBuilder значение MetaSoundBuilder->CreateSourceBuilder(HarmonixMovieSceneMetronome::BuilderName, OnPlayNodeOutput, OnFinishedNodeInput, AudioOutNodeInputs, Result, EMetaSoundOutputAudioFormat::Mono, false)
323   Вызывает MetaSoundBuilder->RegisterSourceBuilder(HarmonixMovieSceneMetronome::BuilderName, SourceBuilder)
324   Если (!ensureMsgf(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Unable to create the metasound source builder for the HarmonixMovieSceneMetronome!")))
326     Возвращает false
330   Если (!AddGraphInput(TEXT("BeepGain"), GetCurrentVolume()).IsSet())
330     Возвращает false
331   Если (!AddGraphInput(TEXT("BeepEnabled"), !IsMuted()).IsSet())
331     Возвращает false
334   Если (!AddGraphInput(TEXT("MIDI File"), nullptr).IsSet())
334     Возвращает false
336   Если (!AddGraphInput(TEXT("SeekTarget"), 0.0f).IsSet())
336     Возвращает false
337   Если (!AddGraphInputTrigger(TEXT("PlayMetronome")).IsSet())
337     Возвращает false
338   Если (!AddGraphInputTrigger(TEXT("StopMetronome")).IsSet())
338     Возвращает false
339   Если (!AddGraphInputTrigger(TEXT("PauseMetronome")).IsSet())
339     Возвращает false
340   Если (!AddGraphInputTrigger(TEXT("ContinueMetronome")).IsSet())
340     Возвращает false
341   Если (!AddGraphInput(TEXT("Speed"), GetCurrentSpeed()).IsSet())
341     Возвращает false
343   Объявляет — Metasound::FNodeClassName ClassName = {Metasound::StandardNodes::Namespace, TEXT("Trigger Delay"), TEXT("")};
344   Объявляет — FMetaSoundNodeHandle PlayTriggerDelay = SourceBuilder->AddNodeByClassName(ClassName, Result);
345   Если (!SetNodeInputDefault(PlayTriggerDelay, TEXT("Delay Time"), 0.0001f))
345     Возвращает false
346   Объявляет — FMetaSoundNodeHandle SeekTriggerDelay = SourceBuilder->AddNodeByClassName(ClassName, Result);
347   Если (!SetNodeInputDefault(SeekTriggerDelay, TEXT("Delay Time"), 0.0001f))
347     Возвращает false
349   Объявляет — FMetaSoundNodeHandle SeekTargetConverter = SourceBuilder->AddNodeByClassName(TimeMsToSeekTarget::GetClassName(), Result, TimeMsToSeekTarget::GetCurrentMajorVersion());
351   Объявляет — FMetaSoundNodeHandle TransportNode = SourceBuilder->AddNodeByClassName(TriggerToTransportNode::GetClassName(), Result, TriggerToTransportNode::GetCurrentMajorVersion());
353   Объявляет — FMetaSoundNodeHandle MidiPlayerNode = SourceBuilder->AddNodeByClassName(MidiPlayerNode::GetClassName(), Result, MidiPlayerNode::GetCurrentMajorVersion());
354   Объявляет — FMetaSoundNodeHandle ClockSourceNode = MidiPlayerNode;
356   Объявляет — FMetaSoundNodeHandle BeatSubdivision = SourceBuilder->AddNodeByClassName(MidiClockSubdivisionTriggerNode::GetClassName(), Result, MidiClockSubdivisionTriggerNode::GetCurrentMajorVersion());
358   Объявляет — FMetaSoundNodeHandle BarSubdivision = SourceBuilder->AddNodeByClassName(MidiClockSubdivisionTriggerNode::GetClassName(), Result, MidiClockSubdivisionTriggerNode::GetCurrentMajorVersion());
359   Если (!SetNodeInputDefault(BarSubdivision, MidiClockSubdivisionTriggerNode::Inputs::GridSizeUnitsName, static_cast<int32>(EMidiClockSubdivisionQuantization::Bar)))
359     Возвращает false
361   Объявляет — FMetaSoundNodeHandle OffsetBarSubdivision = SourceBuilder->AddNodeByClassName(MidiClockSubdivisionTriggerNode::GetClassName(), Result, MidiClockSubdivisionTriggerNode::GetCurrentMajorVersion());
362   Если (!SetNodeInputDefault(OffsetBarSubdivision, MidiClockSubdivisionTriggerNode::Inputs::GridSizeUnitsName, static_cast<int32>(EMidiClockSubdivisionQuantization::Bar)))
362     Возвращает false
363   Если (!SetNodeInputDefault(OffsetBarSubdivision, MidiClockSubdivisionTriggerNode::Inputs::OffsetUnitsName, static_cast<int32>(EMidiClockSubdivisionQuantization::Beat)))
363     Возвращает false
364   Если (!SetNodeInputDefault(OffsetBarSubdivision, MidiClockSubdivisionTriggerNode::Inputs::OffsetMultName, 1))
364     Возвращает false
366   Записывает в ClassName значение {Metasound::StandardNodes::Namespace, TEXT("Trigger Counter"), TEXT("")}
367   Объявляет — FMetaSoundNodeHandle TriggerCounter = SourceBuilder->AddNodeByClassName(ClassName, Result);
369   Записывает в ClassName значение { "TriggerAny", TEXT("Trigger Any (2)"), FName() }
370   Объявляет — FMetaSoundNodeHandle TriggerAny = SourceBuilder->AddNodeByClassName(ClassName, Result);
372   Записывает в ClassName значение {FName("Array"), TEXT("Get"), TEXT("Float:Array")}
373   Объявляет — FMetaSoundNodeHandle GetPitch = SourceBuilder->AddNodeByClassName(ClassName, Result);
374   Объявляет — TArray<float> Pitches;
375   Вызывает Pitches.Add(1000.0f)
376   Вызывает Pitches.Add(600.0f)
377   Если (!SetNodeInputDefault(GetPitch, TEXT("Array"), Pitches))
377     Возвращает false
379   Записывает в ClassName значение { Metasound::StandardNodes::Namespace, TEXT("Sine"), Metasound::StandardNodes::AudioVariant }
380   Объявляет — FMetaSoundNodeHandle SineOsc = SourceBuilder->AddNodeByClassName(ClassName, Result);
381   Записывает в ClassName значение { "AD Envelope", "AD Envelope", Metasound::GetMetasoundDataTypeName<Metasound::FAudioBuffer>() }
382   Объявляет — FMetaSoundNodeHandle Envelope = SourceBuilder->AddNodeByClassName(ClassName, Result);
383   Если (!SetNodeInputDefault(Envelope, TEXT("Attack Time"), 0.0001f))
383     Возвращает false
384   Если (!SetNodeInputDefault(Envelope, TEXT("Decay Time"), 0.1f))
384     Возвращает false
386   Записывает в ClassName значение { Metasound::StandardNodes::Namespace, TEXT("Multiply"), TEXT("Audio") }
387   Объявляет — FMetaSoundNodeHandle EnvelopeMultiplier = SourceBuilder->AddNodeByClassName(ClassName, Result);
389   Записывает в ClassName значение { Metasound::StandardNodes::Namespace, TEXT("Multiply"), TEXT("Audio by Float") }
390   Объявляет — FMetaSoundNodeHandle GainMultiplier = SourceBuilder->AddNodeByClassName(ClassName, Result);
392   Вызывает SourceBuilder->AddGraphOutputNode(TEXT("MIDI Clock"), Metasound::GetMetasoundDataTypeName<HarmonixMetasound::FMidiClock>(), FMetasoundFrontendLiteral(), Result)
397   Если (!ConnectGraphInputToNodeInput(TEXT("PlayMetronome"), SeekTriggerDelay, TEXT("In")))
397     Возвращает false
398   Если (!ConnectGraphInputToNodeInput(TEXT("PauseMetronome"), TransportNode, TEXT("Pause")))
398     Возвращает false
399   Если (!ConnectGraphInputToNodeInput(TEXT("ContinueMetronome"), TransportNode, TEXT("Continue")))
399     Возвращает false
400   Если (!ConnectGraphInputToNodeInput(TEXT("StopMetronome"), TransportNode, TEXT("Stop")))
400     Возвращает false
401   Если (!ConnectGraphInputToNodeInput(TEXT("BeepGain"), GainMultiplier, TEXT("AdditionalOperands")))
401     Возвращает false
402   Если (!ConnectGraphInputToNodeInput(TEXT("BeepEnabled"), SineOsc, TEXT("Enabled")))
402     Возвращает false
404   Если (!ConnectGraphInputToNodeInput(TEXT("MIDI File"), MidiPlayerNode,TEXT("MIDI File")))
404     Возвращает false
405   Если (!ConnectGraphInputToNodeInput(TEXT("Speed"), MidiPlayerNode, TEXT("Speed")))
405     Возвращает false
407   Если (!ConnectGraphInputToNodeInput(TEXT("SeekTarget"), SeekTargetConverter, TEXT("Time (Ms)")))
407     Возвращает false
410   Если (!ConnectNodes(SeekTriggerDelay, TEXT("Out"), PlayTriggerDelay, TEXT("In")))
410     Возвращает false
411   Если (!ConnectNodes(SeekTriggerDelay, TEXT("Out"), TransportNode, TEXT("Trigger Seek")))
411     Возвращает false
412   Если (!ConnectNodes(SeekTargetConverter, TEXT("Seek Target"), TransportNode, TEXT("Seek Target")))
412     Возвращает false
413   Если (!ConnectNodes(PlayTriggerDelay, TEXT("Out"), TransportNode, TEXT("Play")))
413     Возвращает false
415   Если (!ConnectNodes(TransportNode, TEXT("Transport"), ClockSourceNode, TEXT("Transport")))
415     Возвращает false
416   Если (!ConnectNodes(ClockSourceNode, TEXT("MIDI Clock"), BarSubdivision, TEXT("MIDI Clock")))
416     Возвращает false
417   Если (!ConnectNodes(ClockSourceNode, TEXT("MIDI Clock"), OffsetBarSubdivision, TEXT("MIDI Clock")))
417     Возвращает false
418   Если (!ConnectNodes(ClockSourceNode, TEXT("MIDI Clock"), BeatSubdivision, TEXT("MIDI Clock")))
418     Возвращает false
420   Если (!ConnectNodes(BeatSubdivision, TEXT("Trigger Out"), Envelope, TEXT("Trigger")))
420     Возвращает false
421   Если (!ConnectNodes(Envelope, TEXT("Out Envelope"), EnvelopeMultiplier, TEXT("PrimaryOperand")))
421     Возвращает false
422   Если (!ConnectNodes(BarSubdivision, TEXT("Trigger Out"), TriggerCounter, TEXT("Reset")))
422     Возвращает false
423   Если (!ConnectNodes(OffsetBarSubdivision, TEXT("Trigger Out"), TriggerCounter, TEXT("In")))
423     Возвращает false
424   Если (!ConnectNodes(TriggerCounter, TEXT("On Trigger"), TriggerAny, TEXT("In 0")))
424     Возвращает false
425   Если (!ConnectNodes(TriggerCounter, TEXT("On Reset"), TriggerAny, TEXT("In 1")))
425     Возвращает false
426   Если (!ConnectNodes(TriggerAny, TEXT("Out"), GetPitch, TEXT("Trigger")))
426     Возвращает false
427   Если (!ConnectNodes(TriggerCounter, TEXT("Count"), GetPitch, TEXT("Index")))
427     Возвращает false
428   Если (!ConnectNodes(GetPitch, TEXT("Element"), SineOsc, TEXT("Frequency")))
428     Возвращает false
429   Если (!ConnectNodes(SineOsc, TEXT("Audio"), EnvelopeMultiplier, TEXT("AdditionalOperands")))
429     Возвращает false
430   Если (!ConnectNodes(EnvelopeMultiplier, TEXT("Out"), GainMultiplier, TEXT("PrimaryOperand")))
430     Возвращает false
433   Если (!ConnectNodeOutputToGraphOutput(ClockSourceNode, TEXT("MIDI Clock"), TEXT("MIDI Clock")))
433     Возвращает false
435   Записывает в Out значение SourceBuilder->FindNodeOutputByName(GainMultiplier, TEXT("Out"), Result)
436   Вызывает SourceBuilder->ConnectNodes(Out, AudioOutNodeInputs[0], Result)
438   Возвращает Result == EMetaSoundBuilderResult::Succeeded
440 Возвращает false
```

<a id="sym-658067"></a>

## UHarmonixMusicEnvironmentMetronome::AddGraphInput

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 443 · function

```
FMetaSoundBuilderNodeOutputHandle UHarmonixMusicEnvironmentMetronome::AddGraphInput(const FName & InputName,UMidiFile * InMidiFile) const
```

AST · строки 443–451

```
445 Вызывает check(SourceBuilder)
446 Объявляет — EMetaSoundBuilderResult Result;
448 Объявляет — FMetasoundFrontendLiteral DefaultValue;
449 Вызывает DefaultValue.Set(InMidiFile)
450 Возвращает SourceBuilder->AddGraphInputNode(InputName, Metasound::GetMetasoundDataTypeName<HarmonixMetasound::FMidiAsset>(), DefaultValue, Result)
```

<a id="sym-658068"></a>

## UHarmonixMusicEnvironmentMetronome::AddGraphInput

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 453 · function

```
FMetaSoundBuilderNodeOutputHandle UHarmonixMusicEnvironmentMetronome::AddGraphInput(const FName & InputName,const float Value) const
```

AST · строки 453–461

```
455 Вызывает check(SourceBuilder)
456 Объявляет — EMetaSoundBuilderResult Result;
458 Объявляет — FMetasoundFrontendLiteral DefaultValue;
459 Вызывает DefaultValue.Set(Value)
460 Возвращает SourceBuilder->AddGraphInputNode(InputName, Metasound::GetMetasoundDataTypeName<float>(), DefaultValue, Result)
```

<a id="sym-658069"></a>

## UHarmonixMusicEnvironmentMetronome::AddGraphInput

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 463 · function

```
FMetaSoundBuilderNodeOutputHandle UHarmonixMusicEnvironmentMetronome::AddGraphInput(const FName & InputName,const bool Value) const
```

AST · строки 463–471

```
465 Вызывает check(SourceBuilder)
466 Объявляет — EMetaSoundBuilderResult Result;
468 Объявляет — FMetasoundFrontendLiteral DefaultValue;
469 Вызывает DefaultValue.Set(Value)
470 Возвращает SourceBuilder->AddGraphInputNode(InputName, Metasound::GetMetasoundDataTypeName<bool>(), DefaultValue, Result)
```

<a id="sym-658070"></a>

## UHarmonixMusicEnvironmentMetronome::AddGraphInputTrigger

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 473 · function

```
FMetaSoundBuilderNodeOutputHandle UHarmonixMusicEnvironmentMetronome::AddGraphInputTrigger(const FName & InputName) const
```

AST · строки 473–478

```
475 Вызывает check(SourceBuilder)
476 Объявляет — EMetaSoundBuilderResult Result;
477 Возвращает SourceBuilder->AddGraphInputNode(InputName, Metasound::GetMetasoundDataTypeName<Metasound::FTrigger>(), FMetasoundFrontendLiteral(), Result)
```

<a id="sym-658071"></a>

## UHarmonixMusicEnvironmentMetronome::SetNodeInputDefault

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 480 · function

```
bool UHarmonixMusicEnvironmentMetronome::SetNodeInputDefault(const FMetaSoundNodeHandle & Node,const FName & InputName,const int32 Value) const
```

AST · строки 480–491

```
482 Вызывает check(SourceBuilder)
483 Объявляет — EMetaSoundBuilderResult Result;
485 Объявляет — FMetaSoundBuilderNodeInputHandle In = SourceBuilder->FindNodeInputByName(Node, InputName, Result);
486 Если (Result == EMetaSoundBuilderResult::Failed)
486   Возвращает false
487 Объявляет — FMetasoundFrontendLiteral IntLiteral;
488 Вызывает IntLiteral.Set(Value)
489 Вызывает SourceBuilder->SetNodeInputDefault(In, IntLiteral, Result)
490 Возвращает Result == EMetaSoundBuilderResult::Succeeded
```

<a id="sym-658072"></a>

## UHarmonixMusicEnvironmentMetronome::SetNodeInputDefault

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 493 · function

```
bool UHarmonixMusicEnvironmentMetronome::SetNodeInputDefault(const FMetaSoundNodeHandle & Node,const FName & InputName,const float Value) const
```

AST · строки 493–504

```
495 Вызывает check(SourceBuilder)
496 Объявляет — EMetaSoundBuilderResult Result;
498 Объявляет — FMetaSoundBuilderNodeInputHandle In = SourceBuilder->FindNodeInputByName(Node, InputName, Result);
499 Если (Result == EMetaSoundBuilderResult::Failed)
499   Возвращает false
500 Объявляет — FMetasoundFrontendLiteral FloatLiteral;
501 Вызывает FloatLiteral.Set(Value)
502 Вызывает SourceBuilder->SetNodeInputDefault(In, FloatLiteral, Result)
503 Возвращает Result == EMetaSoundBuilderResult::Succeeded
```

<a id="sym-658073"></a>

## UHarmonixMusicEnvironmentMetronome::SetNodeInputDefault

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 506 · function

```
bool UHarmonixMusicEnvironmentMetronome::SetNodeInputDefault(const FMetaSoundNodeHandle & Node,const FName & InputName,const TArray<float> & Values) const
```

AST · строки 506–518

```
509 Вызывает check(SourceBuilder)
510 Объявляет — EMetaSoundBuilderResult Result;
512 Объявляет — FMetaSoundBuilderNodeInputHandle In = SourceBuilder->FindNodeInputByName(Node, InputName, Result);
513 Если (Result == EMetaSoundBuilderResult::Failed)
513   Возвращает false
514 Объявляет — FMetasoundFrontendLiteral ArrayLiteral;
515 Вызывает ArrayLiteral.Set(Values)
516 Вызывает SourceBuilder->SetNodeInputDefault(In, ArrayLiteral, Result)
517 Возвращает Result == EMetaSoundBuilderResult::Succeeded
```

<a id="sym-658074"></a>

## UHarmonixMusicEnvironmentMetronome::ConnectGraphInputToNodeInput

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 520 · function

```
bool UHarmonixMusicEnvironmentMetronome::ConnectGraphInputToNodeInput(const FName & GraphInputName,const FMetaSoundNodeHandle & Node,const FName & NodeInputName) const
```

AST · строки 520–530

```
523 Вызывает check(SourceBuilder)
524 Объявляет — EMetaSoundBuilderResult Result;
526 Объявляет — FMetaSoundBuilderNodeInputHandle NodeIn = SourceBuilder->FindNodeInputByName(Node, NodeInputName, Result);
527 Если (Result == EMetaSoundBuilderResult::Failed)
527   Возвращает false
528 Вызывает SourceBuilder->ConnectNodeInputToGraphInput(GraphInputName, NodeIn, Result)
529 Возвращает Result == EMetaSoundBuilderResult::Succeeded
```

<a id="sym-658075"></a>

## UHarmonixMusicEnvironmentMetronome::ConnectNodeOutputToGraphOutput

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 532 · function

```
bool UHarmonixMusicEnvironmentMetronome::ConnectNodeOutputToGraphOutput(const FMetaSoundNodeHandle & Node,const FName & NodeOutputName,const FName & GraphOutputName) const
```

AST · строки 532–542

```
535 Вызывает check(SourceBuilder)
536 Объявляет — EMetaSoundBuilderResult Result;
538 Объявляет — FMetaSoundBuilderNodeOutputHandle NodeOut = SourceBuilder->FindNodeOutputByName(Node, NodeOutputName, Result);
539 Если (Result == EMetaSoundBuilderResult::Failed)
539   Возвращает false
540 Вызывает SourceBuilder->ConnectNodeOutputToGraphOutput(GraphOutputName, NodeOut, Result)
541 Возвращает Result == EMetaSoundBuilderResult::Succeeded
```

<a id="sym-658076"></a>

## UHarmonixMusicEnvironmentMetronome::ConnectNodes

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.cpp, строка 544 · function

```
bool UHarmonixMusicEnvironmentMetronome::ConnectNodes(const FMetaSoundNodeHandle & SourceNode,const FName & OutName,const FMetaSoundNodeHandle & DestinationNode,const FName & InName) const
```

AST · строки 544–556

```
547 Вызывает check(SourceBuilder)
548 Объявляет — EMetaSoundBuilderResult Result;
550 Объявляет — FMetaSoundBuilderNodeOutputHandle Out = SourceBuilder->FindNodeOutputByName(SourceNode, OutName, Result);
551 Если (Result == EMetaSoundBuilderResult::Failed)
551   Возвращает false
552 Объявляет — FMetaSoundBuilderNodeInputHandle In = SourceBuilder->FindNodeInputByName(DestinationNode, InName, Result);
553 Если (Result == EMetaSoundBuilderResult::Failed)
553   Возвращает false
554 Вызывает SourceBuilder->ConnectNodes(Out, In, Result)
555 Возвращает Result == EMetaSoundBuilderResult::Succeeded
```

<a id="sym-658077"></a>

## UHarmonixMusicEnvironmentMetronome::Initialize

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 31 · prototype

```
UE_API bool UHarmonixMusicEnvironmentMetronome::Initialize(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0659.md#sym-658040)

<a id="sym-658078"></a>

## UHarmonixMusicEnvironmentMetronome::Tick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 32 · prototype

```
UE_API void UHarmonixMusicEnvironmentMetronome::Tick(float DeltaSecs)
```

[Разбор связанной реализации](symbols-0659.md#sym-658041)

<a id="sym-658079"></a>

## UHarmonixMusicEnvironmentMetronome::Start

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 33 · prototype

```
UE_API void UHarmonixMusicEnvironmentMetronome::Start(double FromSeconds=0.0)
```

[Разбор связанной реализации](symbols-0659.md#sym-658042)

<a id="sym-658080"></a>

## UHarmonixMusicEnvironmentMetronome::Seek

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 34 · prototype

```
UE_API void UHarmonixMusicEnvironmentMetronome::Seek(double ToSeconds)
```

[Разбор связанной реализации](symbols-0659.md#sym-658043)

<a id="sym-658081"></a>

## UHarmonixMusicEnvironmentMetronome::Stop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 35 · prototype

```
UE_API void UHarmonixMusicEnvironmentMetronome::Stop()
```

[Разбор связанной реализации](symbols-0659.md#sym-658044)

<a id="sym-658082"></a>

## UHarmonixMusicEnvironmentMetronome::Pause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 36 · prototype

```
UE_API void UHarmonixMusicEnvironmentMetronome::Pause()
```

[Разбор связанной реализации](symbols-0659.md#sym-658045)

<a id="sym-658083"></a>

## UHarmonixMusicEnvironmentMetronome::Resume

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 37 · prototype

```
UE_API void UHarmonixMusicEnvironmentMetronome::Resume()
```

[Разбор связанной реализации](symbols-0659.md#sym-658046)

<a id="sym-658084"></a>

## UHarmonixMusicEnvironmentMetronome::GetCurrentTempo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 39 · prototype

```
UE_API float UHarmonixMusicEnvironmentMetronome::GetCurrentTempo() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658047)

<a id="sym-658085"></a>

## UHarmonixMusicEnvironmentMetronome::GetCurrentVolume

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 40 · prototype

```
UE_API float UHarmonixMusicEnvironmentMetronome::GetCurrentVolume() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658050)

<a id="sym-658086"></a>

## UHarmonixMusicEnvironmentMetronome::GetCurrentSpeed

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 41 · prototype

```
UE_API float UHarmonixMusicEnvironmentMetronome::GetCurrentSpeed() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658048)

<a id="sym-658087"></a>

## UHarmonixMusicEnvironmentMetronome::GetCurrentPositionSeconds

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 42 · prototype

```
UE_API double UHarmonixMusicEnvironmentMetronome::GetCurrentPositionSeconds() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658051)

<a id="sym-658088"></a>

## UHarmonixMusicEnvironmentMetronome::IsMuted

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 43 · prototype

```
UE_API bool UHarmonixMusicEnvironmentMetronome::IsMuted() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658049)

<a id="sym-658089"></a>

## UHarmonixMusicEnvironmentMetronome::GetPositionSeconds

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 46 · prototype

```
UE_API float UHarmonixMusicEnvironmentMetronome::GetPositionSeconds() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658052)

Комментарий исходника

```
vvv BEGIN  IMusicEnvironmentClockSource Implementation vvv
```

<a id="sym-658090"></a>

## UHarmonixMusicEnvironmentMetronome::GetPositionMusicalTime

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 47 · prototype

```
UE_API FMusicalTime UHarmonixMusicEnvironmentMetronome::GetPositionMusicalTime() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658053)

<a id="sym-658091"></a>

## UHarmonixMusicEnvironmentMetronome::GetPositionMusicalTime

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 48 · prototype

```
UE_API FMusicalTime UHarmonixMusicEnvironmentMetronome::GetPositionMusicalTime(const FMusicalTime & SourceSpaceOffset) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658055)

<a id="sym-658092"></a>

## UHarmonixMusicEnvironmentMetronome::GetPositionAbsoluteTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 49 · prototype

```
UE_API int32 UHarmonixMusicEnvironmentMetronome::GetPositionAbsoluteTick() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658054)

<a id="sym-658093"></a>

## UHarmonixMusicEnvironmentMetronome::GetPositionAbsoluteTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 50 · prototype

```
UE_API int32 UHarmonixMusicEnvironmentMetronome::GetPositionAbsoluteTick(const FMusicalTime & SourceSpaceOffset) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658056)

<a id="sym-658094"></a>

## UHarmonixMusicEnvironmentMetronome::Quantize

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 51 · prototype

```
UE_API FMusicalTime UHarmonixMusicEnvironmentMetronome::Quantize(const FMusicalTime & MusicalTime,int32 QuantizationInterval,UFrameBasedMusicMap::EQuantizeDirection Direction=UFrameBasedMusicMap::EQuantizeDirection::Nearest) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658057)

<a id="sym-658095"></a>

## UHarmonixMusicEnvironmentMetronome::CanAuditionInEditor

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 52 · function

```
bool UHarmonixMusicEnvironmentMetronome::CanAuditionInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-658096"></a>

## UHarmonixMusicEnvironmentMetronome::BeginDestroy

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 55 · prototype

```
UE_API void UHarmonixMusicEnvironmentMetronome::BeginDestroy()
```

[Разбор связанной реализации](symbols-0659.md#sym-658058)

<a id="sym-658097"></a>

## UHarmonixMusicEnvironmentMetronome::OnMusicMapSet

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 58 · prototype

```
UE_API void UHarmonixMusicEnvironmentMetronome::OnMusicMapSet()
```

[Разбор связанной реализации](symbols-0659.md#sym-658059)

<a id="sym-658098"></a>

## UHarmonixMusicEnvironmentMetronome::OnSetTempo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 59 · prototype

```
UE_API bool UHarmonixMusicEnvironmentMetronome::OnSetTempo(float Bpm)
```

[Разбор связанной реализации](symbols-0659.md#sym-658060)

<a id="sym-658099"></a>

## UHarmonixMusicEnvironmentMetronome::OnSetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 60 · prototype

```
UE_API void UHarmonixMusicEnvironmentMetronome::OnSetSpeed(const float Speed)
```

[Разбор связанной реализации](symbols-0659.md#sym-658061)

<a id="sym-658100"></a>

## UHarmonixMusicEnvironmentMetronome::OnSetVolume

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 61 · prototype

```
UE_API void UHarmonixMusicEnvironmentMetronome::OnSetVolume(float InVolume)
```

[Разбор связанной реализации](symbols-0659.md#sym-658062)

<a id="sym-658101"></a>

## UHarmonixMusicEnvironmentMetronome::OnSetMuted

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 62 · prototype

```
UE_API void UHarmonixMusicEnvironmentMetronome::OnSetMuted(bool bNewMuted)
```

[Разбор связанной реализации](symbols-0659.md#sym-658063)

<a id="sym-658102"></a>

## UHarmonixMusicEnvironmentMetronome::BuildAndStartMetasound

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 90 · prototype

```
UE_API bool UHarmonixMusicEnvironmentMetronome::BuildAndStartMetasound(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0659.md#sym-658065)

<a id="sym-658103"></a>

## UHarmonixMusicEnvironmentMetronome::RebuildMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 91 · prototype

```
UE_API bool UHarmonixMusicEnvironmentMetronome::RebuildMidiFile()
```

[Разбор связанной реализации](symbols-0659.md#sym-658064)

<a id="sym-658104"></a>

## UHarmonixMusicEnvironmentMetronome::BuildMetasound

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 92 · prototype

```
UE_API bool UHarmonixMusicEnvironmentMetronome::BuildMetasound()
```

[Разбор связанной реализации](symbols-0659.md#sym-658066)

<a id="sym-658105"></a>

## UHarmonixMusicEnvironmentMetronome::AddGraphInput

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 93 · prototype

```
UE_API FMetaSoundBuilderNodeOutputHandle UHarmonixMusicEnvironmentMetronome::AddGraphInput(const FName & InputName,UMidiFile * MidiFile) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658067)

<a id="sym-658106"></a>

## UHarmonixMusicEnvironmentMetronome::AddGraphInput

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 94 · prototype

```
UE_API FMetaSoundBuilderNodeOutputHandle UHarmonixMusicEnvironmentMetronome::AddGraphInput(const FName & InputName,const float Value) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658068)

<a id="sym-658107"></a>

## UHarmonixMusicEnvironmentMetronome::AddGraphInput

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 95 · prototype

```
UE_API FMetaSoundBuilderNodeOutputHandle UHarmonixMusicEnvironmentMetronome::AddGraphInput(const FName & InputName,const bool Value) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658069)

<a id="sym-658108"></a>

## UHarmonixMusicEnvironmentMetronome::AddGraphInputTrigger

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 96 · prototype

```
UE_API FMetaSoundBuilderNodeOutputHandle UHarmonixMusicEnvironmentMetronome::AddGraphInputTrigger(const FName & InputName) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658070)

<a id="sym-658109"></a>

## UHarmonixMusicEnvironmentMetronome::SetNodeInputDefault

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 97 · prototype

```
UE_API bool UHarmonixMusicEnvironmentMetronome::SetNodeInputDefault(const FMetaSoundNodeHandle & Node,const FName & InputName,const int32 Value) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658071)

<a id="sym-658110"></a>

## UHarmonixMusicEnvironmentMetronome::SetNodeInputDefault

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 98 · prototype

```
UE_API bool UHarmonixMusicEnvironmentMetronome::SetNodeInputDefault(const FMetaSoundNodeHandle & Node,const FName & InputName,const float Value) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658072)

<a id="sym-658111"></a>

## UHarmonixMusicEnvironmentMetronome::SetNodeInputDefault

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 99 · prototype

```
UE_API bool UHarmonixMusicEnvironmentMetronome::SetNodeInputDefault(const FMetaSoundNodeHandle & Node,const FName & InputName,const TArray<float> & Values) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658073)

<a id="sym-658112"></a>

## UHarmonixMusicEnvironmentMetronome::ConnectGraphInputToNodeInput

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 100 · prototype

```
UE_API bool UHarmonixMusicEnvironmentMetronome::ConnectGraphInputToNodeInput(const FName & GraphInputName,const FMetaSoundNodeHandle & Node,const FName & NodeInputName) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658074)

<a id="sym-658113"></a>

## UHarmonixMusicEnvironmentMetronome::ConnectNodeOutputToGraphOutput

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 101 · prototype

```
UE_API bool UHarmonixMusicEnvironmentMetronome::ConnectNodeOutputToGraphOutput(const FMetaSoundNodeHandle & Node,const FName & NodeOutputName,const FName & GraphOutputName) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658075)

<a id="sym-658114"></a>

## UHarmonixMusicEnvironmentMetronome::ConnectNodes

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicEnvironmentSupport/HarmonixMusicEnvironmentMetronome.h, строка 102 · prototype

```
UE_API bool UHarmonixMusicEnvironmentMetronome::ConnectNodes(const FMetaSoundNodeHandle & SourceNode,const FName & OutName,const FMetaSoundNodeHandle & DestinationNode,const FName & InName) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658076)

<a id="sym-658115"></a>

## UMetasoundMusicSource::BeginDestroy

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 23 · function

```
void UMetasoundMusicSource::BeginDestroy()
```

AST · строки 23–28

```
25 Вызывает UMidiClockUpdateSubsystem::StopTrackingMusicSource(this)
26 Вызывает Disconnect()
27 Вызывает Super::BeginDestroy()
```

<a id="sym-658116"></a>

## UMetasoundMusicSource::ConnectToAudioComponent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 32 · function

```
bool UMetasoundMusicSource::ConnectToAudioComponent(UAudioComponent * InAudioComponent,FName OutputPinName)
```

AST · строки 32–41

```
34 Записывает в AudioComponentToWatch значение InAudioComponent
35 Записывает в MetasoundOutputName значение OutputPinName
37 Записывает в OnAttachedDelegate значение UMetasoundGeneratorHandle::FOnAttached::FDelegate::CreateLambda([](){})
38 Записывает в OnDetachedDelegate значение UMetasoundGeneratorHandle::FOnDetached::FDelegate::CreateLambda([](){})
40 Возвращает AttemptToConnect(InAudioComponent)
```

<a id="sym-658117"></a>

## UMetasoundMusicSource::ConnectToAudioComponent::__anon306aca860102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 37 · function

```
UMetasoundMusicSource::ConnectToAudioComponent::__anon306aca860102()
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — []
37 Пустое тело функции.
```

<a id="sym-658118"></a>

## UMetasoundMusicSource::ConnectToAudioComponent::__anon306aca860202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 38 · function

```
UMetasoundMusicSource::ConnectToAudioComponent::__anon306aca860202()
```

Лямбда AST · строки 38–38

```
38 Захват лямбды — []
38 Пустое тело функции.
```

<a id="sym-658119"></a>

## UMetasoundMusicSource::Disconnect

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 43 · function

```
void UMetasoundMusicSource::Disconnect()
```

AST · строки 43–53

```
45 Вызывает check(IsInGameThread())
46 Вызывает SetClockHistory(nullptr)
47 Вызывает DetachAllCallbacks()
48 Вызывает AudioComponentToWatch.Reset()
49 Вызывает CurrentGeneratorHandle.Reset()
50 Записывает в CachedSourceState значение Harmonix::ESourceState::Stopped
51 Вызывает CurrentPos.Reset()
52 Вызывает PrevPos.Reset()
```

<a id="sym-658120"></a>

## UMetasoundMusicSource::Start

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 59 · function

```
void UMetasoundMusicSource::Start()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-658121"></a>

## UMetasoundMusicSource::Pause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 60 · function

```
void UMetasoundMusicSource::Pause()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-658122"></a>

## UMetasoundMusicSource::Continue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 61 · function

```
void UMetasoundMusicSource::Continue()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-658123"></a>

## UMetasoundMusicSource::Stop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 62 · function

```
void UMetasoundMusicSource::Stop()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-658124"></a>

## UMetasoundMusicSource::GetSourceState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 64 · function

```
Harmonix::ESourceState UMetasoundMusicSource::GetSourceState() const
```

AST · строки 64–67

```
66 Возвращает CachedSourceState
```

<a id="sym-658125"></a>

## UMetasoundMusicSource::GetLatestSourceEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 69 · function

```
Harmonix::ESourceEvent UMetasoundMusicSource::GetLatestSourceEvent() const
```

AST · строки 69–84

```
71 Если (CachedSourceState != Harmonix::ESourceState::Running)
73   Возвращает Harmonix::ESourceEvent::None
75 Если (bLoopDetected)
77   Возвращает Harmonix::ESourceEvent::Loop
79 Если (bSeekDetected)
81   Возвращает Harmonix::ESourceEvent::Seek
83 Возвращает Harmonix::ESourceEvent::Advance
```

<a id="sym-658126"></a>

## UMetasoundMusicSource::GetCurrentSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 86 · function

```
const FMidiSongPos & UMetasoundMusicSource::GetCurrentSongPos() const
```

Границы Ctags · строки 86–89

```
88 Возвращает CurrentPos
```

<a id="sym-658127"></a>

## UMetasoundMusicSource::GetPreviousSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 91 · function

```
const FMidiSongPos & UMetasoundMusicSource::GetPreviousSongPos() const
```

Границы Ctags · строки 91–94

```
93 Возвращает PrevPos
```

<a id="sym-658128"></a>

## UMetasoundMusicSource::GetCurrentSongMapEvaluator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 96 · function

```
const ISongMapEvaluator * UMetasoundMusicSource::GetCurrentSongMapEvaluator() const
```

AST · строки 96–104

```
98 Вызывает check(IsInGameThread())
99 Если (ClockHistory && CurrentMapChain && CurrentMapChain->SongMaps)
101   Возвращает CurrentMapChain->SongMaps.Get()
103 Возвращает nullptr
```

<a id="sym-658129"></a>

## UMetasoundMusicSource::GetCurrentClockAdvanceRate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 106 · function

```
float UMetasoundMusicSource::GetCurrentClockAdvanceRate() const
```

AST · строки 106–109

```
108 Возвращает CurrentAdvanceRate
```

<a id="sym-658130"></a>

## UMetasoundMusicSource::LoopedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 111 · function

```
bool UMetasoundMusicSource::LoopedThisFrame() const
```

AST · строки 111–114

```
113 Возвращает bLoopDetected
```

<a id="sym-658131"></a>

## UMetasoundMusicSource::SeekedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 116 · function

```
bool UMetasoundMusicSource::SeekedThisFrame() const
```

AST · строки 116–119

```
118 Возвращает bSeekDetected
```

<a id="sym-658132"></a>

## UMetasoundMusicSource::IsLooping

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 121 · function

```
bool UMetasoundMusicSource::IsLooping() const
```

AST · строки 121–124

```
123 Возвращает CurrentMapChain && CurrentMapChain->LoopLengthTicks > 0
```

<a id="sym-658133"></a>

## UMetasoundMusicSource::GetLoopStartMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 126 · function

```
float UMetasoundMusicSource::GetLoopStartMs() const
```

AST · строки 126–133

```
128 Если (CurrentMapChain && CurrentMapChain->SongMaps && CurrentMapChain->LoopLengthTicks > 0)
130   Возвращает CurrentMapChain->SongMaps->TickToMs(CurrentMapChain->FirstTickInLoop)
132 Возвращает 0.f
```

<a id="sym-658134"></a>

## UMetasoundMusicSource::GetLoopLengthMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 135 · function

```
float UMetasoundMusicSource::GetLoopLengthMs() const
```

AST · строки 135–144

```
137 Если (CurrentMapChain && CurrentMapChain->SongMaps && CurrentMapChain->LoopLengthTicks > 0)
139   Объявляет — float StartMs = CurrentMapChain->SongMaps->TickToMs(CurrentMapChain->FirstTickInLoop);
140   Объявляет — float EndMs = CurrentMapChain->SongMaps->TickToMs(CurrentMapChain->FirstTickInLoop + CurrentMapChain->LoopLengthTicks);
141   Возвращает EndMs - StartMs
143 Возвращает 0.f
```

<a id="sym-658135"></a>

## UMetasoundMusicSource::TryGetAudioSourceLocation

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 146 · function

```
TOptional<FVector> UMetasoundMusicSource::TryGetAudioSourceLocation() const
```

AST · строки 146–153

```
148 Если (UAudioComponent* AudioComponent = AudioComponentToWatch.Get())
150   Возвращает AudioComponent->GetComponentLocation()
152 Возвращает {}
```

<a id="sym-658136"></a>

## UMetasoundMusicSource::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 156 · function

```
FString UMetasoundMusicSource::GetDisplayName() const
```

AST · строки 156–168

```
158 Ветка препроцессора — #if WITH_EDITORONLY_DATA
159   Если (UAudioComponent* Component = AudioComponentToWatch.Get())
161     Если (UMetaSoundSource* Source = Cast<UMetaSoundSource>(Component->GetSound()))
163       Возвращает FString::Printf(TEXT("MetasoundMusicSource: %s"), *Source->GetDisplayName().ToString())
167 Возвращает TEXT("MetasoundMusicSource")
```

<a id="sym-658137"></a>

## UMetasoundMusicSource::Update

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 173 · function

```
void UMetasoundMusicSource::Update()
```

AST · строки 173–221

```
175 Если (ensureMsgf(IsInGameThread(), TEXT("%hs called from non-game thread"), __FUNCTION__) == false)
177   Завершает вызов без значения
181 Если (AudioComponentToWatch.IsValid() && !CurrentGeneratorHandle)
183   Вызывает AttemptToConnect(AudioComponentToWatch.Get())
186 Записывает в bSeekDetected значение false
187 Записывает в bLoopDetected значение false
189 Если (!ClockHistory)
192   Записывает в CachedSourceState значение AudioComponentToWatch.IsValid() ? Harmonix::ESourceState::Preparing : Harmonix::ESourceState::Stopped
195   Завершает вызов без значения
199 Объявляет — auto Entry = ClockHistory->Positions.GetEntry(ClockHistory->Positions.GetLastWriteIndex());
200 Объявляет — bool bMetasoundIsPlaying = Entry->Item.CurrentTransportState == HarmonixMetasound::EMusicPlayerTransportState::Playing;
202 Если (bMetasoundIsPlaying)
204   Записывает в CachedSourceState значение Harmonix::ESourceState::Running
205   Записывает в PrevPos значение CurrentPos
206   Вызывает RefreshFromHistory()
208 Иначе
211   Объявляет — Harmonix::ESourceState PrevState = CachedSourceState;
212   Записывает в CachedSourceState значение Harmonix::ESourceState::Stopped
215   Если (PrevState == Harmonix::ESourceState::Running)
217     Вызывает CurrentPos.Reset()
218     Вызывает PrevPos.Reset()
```

<a id="sym-658138"></a>

## UMetasoundMusicSource::RefreshFromHistory

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 225 · function

```
void UMetasoundMusicSource::RefreshFromHistory()
```

AST · строки 225–335

```
227 Объявляет — using namespace HarmonixMetasound::Analysis;
228 Объявляет — using namespace MetasoundMusicSourceSmoothing;
230 Вызывает check(IsInGameThread())
232 Если (!SmoothedClockHistoryCursor.DataAvailable())
234   Завершает вызов без значения
237 Если (!SmoothedClockHistoryCursor.Queue)
239   Завершает вызов без значения
242 Если (!CurrentMapChain || !CurrentMapChain->SongMaps || !CurrentMapChain->IsLatest())
244   Записывает в CurrentMapChain значение ClockHistory->GetLatestMapsForConsumer()
245   Если (!CurrentMapChain || !CurrentMapChain->SongMaps)
247     Завершает вызов без значения
252 Объявляет — auto Entry = ClockHistory->Positions.GetEntry(ClockHistory->Positions.GetLastWriteIndex());
253 Объявляет — Metasound::FSampleCount LastRenderPosSampleCount = Entry->Item.SampleCount;
254 Объявляет — float SpeedAtRawRenderTime = Entry->Item.CurrentSpeed;
255 Записывает в LastTickSeen значение Entry->Item.UpToTick
256 Объявляет — bool bClockIsStopped = Entry->Item.CurrentTransportState != HarmonixMetasound::EMusicPlayerTransportState::Playing;
258 Объявляет — double CurrentWallClockSeconds = FPlatformTime::Seconds();
260 Если (RenderStartWallClockTimeSeconds == 0.0)
262   Записывает в RenderStartSampleCount значение LastRenderPosSampleCount
263   Записывает в RenderStartWallClockTimeSeconds значение CurrentWallClockSeconds - static_cast<double>(RenderStartSampleCount) / static_cast<double>(ClockHistory->SampleRate)
264   Записывает в RenderSmoothingLagSeconds значение LagSeconds
265   Вызывает ErrorTracker.Reset()
266   Записывает в LastRefreshWallClockTimeSeconds значение RenderStartWallClockTimeSeconds
269 Записывает в DeltaSecondsBetweenRefreshes значение CurrentWallClockSeconds - LastRefreshWallClockTimeSeconds
270 Записывает в LastRefreshWallClockTimeSeconds значение CurrentWallClockSeconds
272 Объявляет — double ExpectedRenderedSeconds = (CurrentWallClockSeconds - RenderStartWallClockTimeSeconds) * SyncSpeed;
273 Объявляет — double RenderedSeconds = static_cast<double>(LastRenderPosSampleCount) / static_cast<double>(ClockHistory->SampleRate);
274 Объявляет — double Error = RenderedSeconds - ExpectedRenderedSeconds;
276 Если (!bClockIsStopped)
278   Вызывает ErrorTracker.Push(Error)
280   Если (FMath::Abs(ErrorTracker.Min()) > MaxErrorSecondsBeforeJump)
282     Вызывает UE_LOG(LogMetasoundMusicSource, Verbose, TEXT("======== MASSIVE ERROR (%f) - SEEKING ==========="), static_cast<float>(Error))
283     Записывает в RenderStartSampleCount значение LastRenderPosSampleCount
284     Записывает в RenderStartWallClockTimeSeconds значение CurrentWallClockSeconds - static_cast<double>(RenderStartSampleCount) / static_cast<double>(ClockHistory->SampleRate)
285     Записывает в ExpectedRenderedSeconds значение RenderedSeconds
286     Записывает в RenderSmoothingLagSeconds значение LagSeconds
287     Вызывает ErrorTracker.Reset()
288     Записывает в Error значение 0
289     Записывает в SyncSpeed значение 1.0
292   Если (ExpectedRenderedSeconds > 0.0)
294     Обновляет SyncSpeed операцией += с kP * ErrorTracker.Min() / ExpectedRenderedSeconds
296   Записывает в SyncSpeed значение FMath::Clamp(SyncSpeed, MinSyncSpeed, MaxSyncSpeed)
299 Объявляет — Metasound::FSampleCount ExpectedRenderPosSampleCount = static_cast<Metasound::FSampleCount>(ExpectedRenderedSeconds * static_cast<double>(ClockHistory->SampleRate));
302 Объявляет — const ISongMapEvaluator* Maps = GetCurrentSongMapEvaluator();
303 Объявляет — float SpeedAtSmoothedTime = 1.f;
304 Объявляет — float SmoothedTick = Maps->MsToTick(CurrentPos.SecondsIncludingCountIn * 1000.f);
305 Объявляет — float SmoothedTempoMapTick = SmoothedState.TempoMapTick;
307 Объявляет — EHistoryFailureType Result = CalculateSmoothedTick( ExpectedRenderPosSampleCount, LastRenderPosSampleCount, SmoothedTick, SmoothedTempoMapTick, SpeedAtSmoothedTime, SmoothedClockHistoryCursor, RenderSmoothingLagSeconds);
312 Если (Result != EHistoryFailureType::None)
314   Если (LastRenderPosSampleCount > static_cast<Metasound::FSampleCount>(RenderSmoothingLagSeconds * ClockHistory->SampleRate * 2))
316     Если (RenderSmoothingLagSeconds < 0.250f)
318       Обновляет RenderSmoothingLagSeconds операцией += с 0.005f
319       Вызывает UE_LOG(LogMetasoundMusicSource, Verbose, TEXT("Bumping smoothing lag to %f"), RenderSmoothingLagSeconds)
322   Завершает вызов без значения
325 Если (SmoothedTempoMapTick != SmoothedTick && CurrentMapChain->LoopLengthTicks <= 0)
327   Вызывает UpdateSmoothedPositionForOffsetClock(SmoothedTick, SmoothedTempoMapTick)
329 Иначе
331   Вызывает UpdateSmoothedPosition(SmoothedTick, SmoothedTempoMapTick)
334 Записывает в CurrentAdvanceRate значение SpeedAtRawRenderTime
```

<a id="sym-658139"></a>

## UMetasoundMusicSource::UpdateSmoothedPosition

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 337 · function

```
void UMetasoundMusicSource::UpdateSmoothedPosition(float SmoothedTick,float SmoothedTempoMapTick)
```

AST · строки 337–345

```
339 Записывает в SmoothedState.TempoMapMs значение CurrentMapChain->SongMaps->TickToMs(SmoothedTempoMapTick)
340 Обновляет SmoothedState.TempoMapMs операцией += с RenderSmoothingLagSeconds * 1000.f
342 Записывает в SmoothedState.TempoMapTick значение CurrentMapChain->SongMaps->MsToTick(SmoothedState.TempoMapMs)
343 Записывает в CurrentPos значение CalculateSongPosForLoopingOrMonotonic( SmoothedState.TempoMapMs, SmoothedState.LocalTick, bSeekDetected, bLoopDetected)
```

<a id="sym-658140"></a>

## UMetasoundMusicSource::UpdateSmoothedPositionForOffsetClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 347 · function

```
void UMetasoundMusicSource::UpdateSmoothedPositionForOffsetClock(float SmoothedTick,float SmoothedTempoMapTick)
```

AST · строки 347–359

```
349 Объявляет — float SmoothedPositionMs = CurrentMapChain->SongMaps->TickToMs(SmoothedTick);
350 Обновляет SmoothedPositionMs операцией += с RenderSmoothingLagSeconds * 1000.f
352 Записывает в CurrentPos значение CalculateSongPosForOffsetClock( SmoothedPositionMs, SmoothedTick - SmoothedTempoMapTick, SmoothedState.LocalTick, bSeekDetected)
356 Объявляет — float SmoothedTempoMapMs = CurrentMapChain->SongMaps->TickToMs(SmoothedTempoMapTick);
357 Записывает в SmoothedState.TempoMapMs значение SmoothedTempoMapMs + (RenderSmoothingLagSeconds * 1000.f)
358 Записывает в SmoothedState.TempoMapTick значение CurrentMapChain->SongMaps->MsToTick(SmoothedState.TempoMapMs)
```

<a id="sym-658141"></a>

## UMetasoundMusicSource::CalculateSongPosForLoopingOrMonotonic

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 363 · function

```
FMidiSongPos UMetasoundMusicSource::CalculateSongPosForLoopingOrMonotonic(float AbsoluteMs,float & InOutPositionTick,bool & OutSeekDetected,bool & OutLoopDetected) const
```

AST · строки 363–405

```
366 Объявляет — FMidiSongPos OutSongPos;
367 Если (!ClockHistory || !CurrentMapChain || !CurrentMapChain->SongMaps)
369   Записывает в InOutPositionTick значение 0.f
370   Возвращает OutSongPos
373 Объявляет — float NewPositionTick = 0.f;
374 Если (CurrentMapChain->LoopLengthTicks > 0)
376   Объявляет — float DrivingTick = CurrentMapChain->SongMaps->MsToTick(AbsoluteMs);
377   Объявляет — float TickPastLoop = static_cast<float>(CurrentMapChain->FirstTickInLoop + CurrentMapChain->LoopLengthTicks);
378   Если (DrivingTick >= TickPastLoop)
380     Объявляет — float WrappedTick = FMath::Fmod(DrivingTick - CurrentMapChain->FirstTickInLoop, static_cast<float>(CurrentMapChain->LoopLengthTicks));
381     Записывает в OutLoopDetected значение (InOutPositionTick - WrappedTick) > static_cast<float>(CurrentMapChain->LoopLengthTicks - 240)
383     Вызывает OutSongPos.SetByTick(WrappedTick, *CurrentMapChain->SongMaps)
384     Записывает в OutSongPos.Tempo значение CurrentMapChain->SongMaps->GetTempoAtTick(FMath::FloorToInt32(DrivingTick))
386     Если (!OutLoopDetected)
388       Записывает в OutSeekDetected значение CheckForSeek(InOutPositionTick, WrappedTick, OutSongPos.Tempo, CurrentMapChain->SongMaps->GetTicksPerQuarterNote())
391     Записывает в InOutPositionTick значение WrappedTick
392     Возвращает OutSongPos
394   Записывает в NewPositionTick значение DrivingTick
396 Иначе
398   Записывает в NewPositionTick значение CurrentMapChain->SongMaps->MsToTick(AbsoluteMs)
401 Вызывает OutSongPos.SetByTimeAndTick(AbsoluteMs, NewPositionTick, *CurrentMapChain->SongMaps)
402 Записывает в OutSeekDetected значение CheckForSeek(InOutPositionTick, NewPositionTick, OutSongPos.Tempo, CurrentMapChain->SongMaps->GetTicksPerQuarterNote())
403 Записывает в InOutPositionTick значение NewPositionTick
404 Возвращает OutSongPos
```

<a id="sym-658142"></a>

## UMetasoundMusicSource::CalculateSongPosForOffsetClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 407 · function

```
FMidiSongPos UMetasoundMusicSource::CalculateSongPosForOffsetClock(float PositionMs,float ClockTickOffset,float & InOutPositionTick,bool & OutSeekDetected) const
```

AST · строки 407–424

```
410 Объявляет — FMidiSongPos OutSongPos;
411 Если (!ClockHistory || !CurrentMapChain || !CurrentMapChain->SongMaps)
413   Записывает в InOutPositionTick значение 0.f
414   Возвращает OutSongPos
417 Объявляет — float NewPositionTick = CurrentMapChain->SongMaps->MsToTick(PositionMs);
418 Вызывает OutSongPos.SetByTick(NewPositionTick, *CurrentMapChain->SongMaps)
419 Записывает в OutSongPos.Tempo значение CurrentMapChain->SongMaps->GetTempoAtTick(FMath::FloorToInt32(NewPositionTick - ClockTickOffset))
421 Записывает в OutSeekDetected значение CheckForSeek(InOutPositionTick, NewPositionTick, OutSongPos.Tempo, CurrentMapChain->SongMaps->GetTicksPerQuarterNote())
422 Записывает в InOutPositionTick значение NewPositionTick
423 Возвращает OutSongPos
```

<a id="sym-658143"></a>

## UMetasoundMusicSource::CheckForSeek

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 426 · function

```
bool UMetasoundMusicSource::CheckForSeek(float FirstTick,float NextTick,float CurrentTempo,int32 TicksPerQuarter) const
```

AST · строки 426–432

```
428 Объявляет — float QuartersPerSecond = CurrentTempo / 60.f;
429 Объявляет — float ExpectedDeltaQuarters = QuartersPerSecond * static_cast<float>(DeltaSecondsBetweenRefreshes);
430 Объявляет — float ExpectedDeltaTicks = ExpectedDeltaQuarters * static_cast<float>(TicksPerQuarter);
431 Возвращает FMath::Abs(ExpectedDeltaTicks - (NextTick - FirstTick)) > (ExpectedDeltaTicks * 2.f)
```

<a id="sym-658144"></a>

## UMetasoundMusicSource::CalculateSmoothedTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 436 · function

```
UMetasoundMusicSource::EHistoryFailureType UMetasoundMusicSource::CalculateSmoothedTick(Metasound::FSampleCount ExpectedRenderPosSampleCount,Metasound::FSampleCount LastRenderPosSampleCount,float & SmoothedLocalTick,float & SmoothedTempoMapTick,float & CurrentSpeed,HarmonixMetasound::Analysis::FMidiClockSongPositionHistory::FReadCursor & ReadCursor,float LookBehindSeconds)
```

AST · строки 436–493

```
443 Объявляет — using namespace HarmonixMetasound::Analysis;
445 Объявляет — Metasound::FSampleCount LookingForSampleFrame = ExpectedRenderPosSampleCount - static_cast<Metasound::FSampleCount>(LookBehindSeconds * ClockHistory->SampleRate);
447 Объявляет — int32 NumHistoryAvailable = ReadCursor.NumDataAvailable();
448 Если (LookingForSampleFrame >= LastRenderPosSampleCount && NumHistoryAvailable > 1)
450   Цикл с условием — while (ReadCursor.NumDataAvailable() > 1)
452     Вызывает ReadCursor.ConsumeNext()
454   Записывает в NumHistoryAvailable значение ReadCursor.NumDataAvailable()
457 Если (NumHistoryAvailable == 0)
459   Возвращает EHistoryFailureType::NotEnoughDataInTheHistoryRing
462 Объявляет — FMidiClockSongPositionHistory::FScopedItemPeekRef PeekNextRef = ReadCursor.PeekNext();
464 Если (NumHistoryAvailable == 1 || PeekNextRef->SampleCount > LookingForSampleFrame)
466   Записывает в SmoothedLocalTick значение static_cast<float>(PeekNextRef->UpToTick)
467   Записывает в SmoothedTempoMapTick значение static_cast<float>(PeekNextRef->TempoMapTick)
468   Записывает в CurrentSpeed значение PeekNextRef->CurrentSpeed
469   Возвращает EHistoryFailureType::None
472 Объявляет — FMidiClockSongPositionHistory::FScopedItemPeekRef PeekOneAheadRef(ReadCursor.PeekAhead(1));
473 Цикл с условием — while (PeekOneAheadRef && PeekOneAheadRef->SampleCount <= LookingForSampleFrame)
475   Вызывает ReadCursor.PeekAhead(2, PeekOneAheadRef)
476   Вызывает ReadCursor.PeekAhead(1, PeekNextRef)
477   Вызывает ReadCursor.ConsumeNext()
480 Если (!PeekOneAheadRef)
482   Возвращает EHistoryFailureType::CaughtUpToRenderPosition
485 Вызывает check(LookingForSampleFrame >= PeekNextRef->SampleCount && LookingForSampleFrame < PeekOneAheadRef->SampleCount)
487 Объявляет — float LerpAlpha = static_cast<float>(LookingForSampleFrame - PeekNextRef->SampleCount) / static_cast<float>(PeekOneAheadRef->SampleCount - PeekNextRef->SampleCount);
488 Записывает в SmoothedLocalTick значение FMath::Lerp<float>(static_cast<float>(PeekNextRef->UpToTick), static_cast<float>(PeekOneAheadRef->UpToTick), LerpAlpha)
489 Записывает в SmoothedTempoMapTick значение FMath::Lerp<float>(static_cast<float>(PeekNextRef->TempoMapTick), static_cast<float>(PeekOneAheadRef->TempoMapTick), LerpAlpha)
490 Записывает в CurrentSpeed значение PeekNextRef->CurrentSpeed
492 Возвращает EHistoryFailureType::None
```

<a id="sym-658145"></a>

## UMetasoundMusicSource::HistoryFailureTypeToString

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 495 · function

```
FString UMetasoundMusicSource::HistoryFailureTypeToString(EHistoryFailureType Error)
```

AST · строки 495–506

```
497 Выбор ветви — switch (Error)
499   Ветка EHistoryFailureType::None
499     Возвращает TEXT("None")
500   Ветка EHistoryFailureType::NotEnoughDataInTheHistoryRing
500     Возвращает TEXT("NotEnoughDataInTheHistoryRing")
501   Ветка EHistoryFailureType::NotEnoughHistory
501     Возвращает TEXT("NotEnoughHistory")
502   Ветка EHistoryFailureType::LookingForTimeInTheFutureOfWhatHasEvenRendered
502     Возвращает TEXT("LookingForTimeInTheFutureOfWhatHasEvenRendered")
503   Ветка EHistoryFailureType::CaughtUpToRenderPosition
503     Возвращает TEXT("CaughtUpToRenderPosition")
505 Возвращает TEXT("Unrecognized")
```

<a id="sym-658146"></a>

## UMetasoundMusicSource::AttemptToConnect

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 510 · function

```
bool UMetasoundMusicSource::AttemptToConnect(UAudioComponent * InAudioComponent)
```

AST · строки 510–563

```
512 Объявляет — using namespace HarmonixMetasound::Analysis;
514 Вызывает check(IsInGameThread())
515 Если (!AudioComponentToWatch.IsValid() || MetasoundOutputName.IsNone())
517   Возвращает false
520 Если (!Cast<UMetaSoundSource>(AudioComponentToWatch->GetSound()))
522   Возвращает false
525 Вызывает DetachAllCallbacks()
526 Вызывает CurrentGeneratorHandle.Reset(UMetasoundGeneratorHandle::CreateMetaSoundGeneratorHandle(AudioComponentToWatch.Get()))
527 Если (!CurrentGeneratorHandle)
529   Возвращает false
532 Объявляет — bool bWatchingOutput = CurrentGeneratorHandle->WatchOutput(MetasoundOutputName, FOnMetasoundOutputValueChangedNative::CreateLambda([](FName, const FMetaSoundOutput&) {}), FMidiSongPosVertexAnalyzer::GetAnalyzerName(), FMidiSongPosVertexAnalyzer::SongPosition.Name);
537 Если (bWatchingOutput)
539   Вызывает ensure(CurrentGeneratorHandle->TryCreateAnalyzerAddress(MetasoundOutputName, FMidiSongPosVertexAnalyzer::GetAnalyzerName(), FMidiSongPosVertexAnalyzer::SongPosition.Name, MidiSongPosAnalyzerAddress))
545 Записывает в GeneratorAttachedCallbackHandle значение CurrentGeneratorHandle->OnGeneratorHandleAttached.AddLambda([this]() { OnGeneratorAttached(); })
549 Записывает в GeneratorDetachedCallbackHandle значение CurrentGeneratorHandle->OnGeneratorHandleDetached.AddLambda([this]() { OnGeneratorDetached(); })
553 Записывает в GeneratorIOUpdatedCallbackHandle значение CurrentGeneratorHandle->OnIOUpdatedWithChanges.AddLambda([this](const TArray<Metasound::FVertexInterfaceChange>& Changes) { OnGeneratorIOUpdatedWithChanges(Changes); })
558 Объявляет — UMetasoundGeneratorHandle::FOnSetGraph::FDelegate OnSetGraph;
559 Вызывает OnSetGraph.BindLambda([this]() { OnGraphSet(); })
560 Записывает в GraphChangedCallbackHandle значение CurrentGeneratorHandle->AddGraphSetCallback(MoveTemp(OnSetGraph))
562 Возвращает true
```

<a id="sym-658147"></a>

## UMetasoundMusicSource::AttemptToConnect::__anon306aca860302

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 533 · function

```
UMetasoundMusicSource::AttemptToConnect::__anon306aca860302(FName, const FMetaSoundOutput&)
```

Лямбда AST · строки 533–533

```
533 Захват лямбды — []
533 Пустое тело функции.
```

<a id="sym-658148"></a>

## UMetasoundMusicSource::AttemptToConnect::__anon306aca860402

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 546 · function

```
UMetasoundMusicSource::AttemptToConnect::__anon306aca860402()
```

Лямбда AST · строки 546–548

```
545 Захват лямбды — [this]
547 Вызывает OnGeneratorAttached()
```

<a id="sym-658149"></a>

## UMetasoundMusicSource::AttemptToConnect::__anon306aca860502

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 550 · function

```
UMetasoundMusicSource::AttemptToConnect::__anon306aca860502()
```

Лямбда AST · строки 550–552

```
549 Захват лямбды — [this]
551 Вызывает OnGeneratorDetached()
```

<a id="sym-658150"></a>

## UMetasoundMusicSource::AttemptToConnect::__anon306aca860602

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 554 · function

```
UMetasoundMusicSource::AttemptToConnect::__anon306aca860602(const TArray<Metasound::FVertexInterfaceChange>& Changes)
```

Лямбда AST · строки 554–556

```
553 Захват лямбды — [this]
555 Вызывает OnGeneratorIOUpdatedWithChanges(Changes)
```

<a id="sym-658151"></a>

## UMetasoundMusicSource::AttemptToConnect::__anon306aca860702

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 559 · function

```
UMetasoundMusicSource::AttemptToConnect::__anon306aca860702()
```

Лямбда AST · строки 559–559

```
559 Захват лямбды — [this]
559 Вызывает OnGraphSet()
```

<a id="sym-658152"></a>

## UMetasoundMusicSource::DetachAllCallbacks

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 565 · function

```
void UMetasoundMusicSource::DetachAllCallbacks()
```

AST · строки 565–579

```
567 Если (CurrentGeneratorHandle)
569   Вызывает CurrentGeneratorHandle->OnGeneratorHandleAttached.Remove(GeneratorAttachedCallbackHandle)
570   Вызывает GeneratorAttachedCallbackHandle.Reset()
571   Вызывает CurrentGeneratorHandle->OnGeneratorHandleDetached.Remove(GeneratorDetachedCallbackHandle)
572   Вызывает GeneratorDetachedCallbackHandle.Reset()
573   Вызывает CurrentGeneratorHandle->OnIOUpdatedWithChanges.Remove(GeneratorIOUpdatedCallbackHandle)
574   Вызывает GeneratorIOUpdatedCallbackHandle.Reset()
575   Вызывает CurrentGeneratorHandle->RemoveGraphSetCallback(GraphChangedCallbackHandle)
576   Вызывает GraphChangedCallbackHandle.Reset()
578 Вызывает SetClockHistory(nullptr)
```

<a id="sym-658153"></a>

## UMetasoundMusicSource::OnGeneratorAttached

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 581 · function

```
void UMetasoundMusicSource::OnGeneratorAttached()
```

AST · строки 581–595

```
583 Записывает в UnderlyingGenerator значение CurrentGeneratorHandle->GetGenerator()
584 Вызывает SetClockHistory(UMidiClockUpdateSubsystem::GetOrCreateClockHistory(MidiSongPosAnalyzerAddress))
585 Если (!ClockHistory)
587   Вызывает UE_LOG(LogMetasoundMusicSource, Warning, TEXT("OnGeneratorAttached: Failed to create clock history for address '%s'"), *MidiSongPosAnalyzerAddress.ToString())
588   Завершает вызов без значения
590 Записывает в SmoothedClockHistoryCursor значение ClockHistory->CreateReadCursor()
593 Записывает в RenderStartSampleCount значение 0
594 Записывает в RenderStartWallClockTimeSeconds значение 0.0
```

<a id="sym-658154"></a>

## UMetasoundMusicSource::OnGraphSet

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 597 · function

```
void UMetasoundMusicSource::OnGraphSet()
```

AST · строки 597–606

```
599 Вызывает SetClockHistory(UMidiClockUpdateSubsystem::GetOrCreateClockHistory(MidiSongPosAnalyzerAddress))
600 Если (!ClockHistory)
602   Вызывает UE_LOG(LogMetasoundMusicSource, Warning, TEXT("OnGraphSet: Failed to create clock history for address '%s'"), *MidiSongPosAnalyzerAddress.ToString())
603   Завершает вызов без значения
605 Записывает в SmoothedClockHistoryCursor значение ClockHistory->CreateReadCursor()
```

<a id="sym-658155"></a>

## UMetasoundMusicSource::OnGeneratorIOUpdatedWithChanges

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 608 · function

```
void UMetasoundMusicSource::OnGeneratorIOUpdatedWithChanges(const TArray<Metasound::FVertexInterfaceChange> & VertexInterfaceChanges)
```

AST · строки 608–620

```
610 Если (!MetasoundOutputName.IsNone() && VertexInterfaceChanges.Num() > 0)
612   Вызывает SetClockHistory(UMidiClockUpdateSubsystem::GetOrCreateClockHistory(MidiSongPosAnalyzerAddress))
613   Если (!ClockHistory)
615     Вызывает UE_LOG(LogMetasoundMusicSource, Warning, TEXT("OnGeneratorIOUpdatedWithChanges: Failed to create clock history for address '%s'"), *MidiSongPosAnalyzerAddress.ToString())
616     Завершает вызов без значения
618   Записывает в SmoothedClockHistoryCursor значение ClockHistory->CreateReadCursor()
```

<a id="sym-658156"></a>

## UMetasoundMusicSource::OnGeneratorDetached

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 622 · function

```
void UMetasoundMusicSource::OnGeneratorDetached()
```

AST · строки 622–632

```
624 Объявляет — TWeakPtr<Metasound::FMetasoundGenerator> DetachingGenerator = CurrentGeneratorHandle->GetGenerator();
625 Если (DetachingGenerator != UnderlyingGenerator)
627   Завершает вызов без значения
630 Вызывает SetClockHistory(nullptr)
631 Записывает в SmoothedClockHistoryCursor значение HarmonixMetasound::Analysis::FMidiClockSongPositionHistory::FReadCursor()
```

<a id="sym-658157"></a>

## UMetasoundMusicSource::SetClockHistory

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MetasoundMusicSource.cpp, строка 634 · function

```
void UMetasoundMusicSource::SetClockHistory(const UMidiClockUpdateSubsystem::FClockHistoryPtr & NewHistory)
```

AST · строки 634–641

```
636 Если (NewHistory != ClockHistory)
638   Записывает в ClockHistory значение NewHistory
639   Записывает в CurrentMapChain значение nullptr
```

<a id="sym-658158"></a>

## UMusicSourceBlueprintLibrary::CreateMusicSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MusicSourceBlueprintLibrary.cpp, строка 7 · function

```
TScriptInterface<IMusicSource> UMusicSourceBlueprintLibrary::CreateMusicSource(UObject * Outer,const TInstancedStruct<FMusicSourceSettings> & Settings)
```

AST · строки 7–17

```
11 Если (!Outer || !Settings.IsValid())
13   Возвращает {}
16 Возвращает Settings.Get().CreateSource(Outer)
```

<a id="sym-658159"></a>

## UMusicSourceBlueprintLibrary::CreateMusicClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MusicSourceBlueprintLibrary.cpp, строка 19 · function

```
UMusicClock * UMusicSourceBlueprintLibrary::CreateMusicClock(UObject * Outer,const TScriptInterface<IMusicSource> & Source)
```

AST · строки 19–32

```
23 Если (!Outer || !Source)
25   Возвращает nullptr
28 Объявляет — UMusicClock* Clock = NewObject<UMusicClock>(Outer);
29 Вызывает Clock->SetSource(Source)
30 Вызывает UMidiClockUpdateSubsystem::TrackMusicClock(Clock)
31 Возвращает Clock
```

<a id="sym-658160"></a>

## FMusicSourceSettings::CreateSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MusicSourceSettings.cpp, строка 12 · function

```
TScriptInterface<IMusicSource> FMusicSourceSettings::CreateSource(UObject * Outer) const
```

AST · строки 12–17

```
14 Вызывает checkNoEntry()
15 Вызывает UE_LOG(LogTemp, Warning, TEXT("FMusicSourceSettings::CreateSource called on base type. Use a concrete settings subclass."))
16 Возвращает {}
```

<a id="sym-658161"></a>

## FMetasoundMusicSourceSettings::CreateSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MusicSourceSettings.cpp, строка 19 · function

```
TScriptInterface<IMusicSource> FMetasoundMusicSourceSettings::CreateSource(UObject * Outer) const
```

AST · строки 19–30

```
21 Если (!AudioComponent)
23   Возвращает {}
26 Объявляет — UMetasoundMusicSource* Source = NewObject<UMetasoundMusicSource>(Outer);
27 Вызывает Source->ConnectToAudioComponent(AudioComponent, OutputPinName)
28 Вызывает UMidiClockUpdateSubsystem::TrackMusicSource(Source)
29 Возвращает TScriptInterface<IMusicSource>(Source)
```

<a id="sym-658162"></a>

## FMidiMusicSourceSettings::CreateSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MusicSourceSettings.cpp, строка 32 · function

```
TScriptInterface<IMusicSource> FMidiMusicSourceSettings::CreateSource(UObject * Outer) const
```

AST · строки 32–44

```
34 Если (!MidiFile)
36   Возвращает {}
39 Объявляет — TSharedPtr<Harmonix::FWorldTimeSourceController> TimeSource = MakeShared<Harmonix::FWorldTimeSourceController>(Outer);
40 Объявляет — URuntimeMusicSource* Source = NewObject<URuntimeMusicSource>(Outer);
41 Вызывает Source->InitializeWithMidi(TimeSource, MidiFile)
42 Вызывает UMidiClockUpdateSubsystem::TrackMusicSource(Source)
43 Возвращает TScriptInterface<IMusicSource>(Source)
```

<a id="sym-658163"></a>

## FManualMusicSourceSettings::CreateSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MusicSourceSettings.cpp, строка 46 · function

```
TScriptInterface<IMusicSource> FManualMusicSourceSettings::CreateSource(UObject * Outer) const
```

AST · строки 46–55

```
48 Объявляет — TSharedPtr<Harmonix::FWorldTimeSourceController> TimeSource = MakeShared<Harmonix::FWorldTimeSourceController>(Outer);
49 Объявляет — URuntimeMusicSource* Source = NewObject<URuntimeMusicSource>(Outer);
50 Вызывает Source->Initialize(TimeSource, nullptr)
51 Вызывает Source->SetTempo(Tempo)
52 Вызывает Source->SetTimeSignature(TimeSigNumerator, TimeSigDenominator)
53 Вызывает UMidiClockUpdateSubsystem::TrackMusicSource(Source)
54 Возвращает TScriptInterface<IMusicSource>(Source)
```

<a id="sym-658164"></a>

## FOffsetMusicSourceSettings::CreateSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/MusicSourceSettings.cpp, строка 57 · function

```
TScriptInterface<IMusicSource> FOffsetMusicSourceSettings::CreateSource(UObject * Outer) const
```

AST · строки 57–69

```
59 Если (!ParentSource)
61   Возвращает {}
64 Объявляет — UOffsetMusicSource* Source = NewObject<UOffsetMusicSource>(Outer);
65 Вызывает Source->SetParentSource(ParentSource)
66 Вызывает Source->SetOffsetMs(OffsetMs)
67 Вызывает UMidiClockUpdateSubsystem::TrackMusicSource(Source)
68 Возвращает TScriptInterface<IMusicSource>(Source)
```

<a id="sym-658165"></a>

## UOffsetMusicSource::SetParentSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/OffsetMusicSource.cpp, строка 5 · function

```
void UOffsetMusicSource::SetParentSource(const TScriptInterface<IMusicSource> & InParentSource)
```

AST · строки 5–10

```
7 Записывает в ParentSourceObject значение InParentSource.GetObject()
8 Записывает в ParentSourceCache значение InParentSource ? Cast<IMusicSource>(InParentSource.GetObject()) : nullptr
9 Записывает в bParentHasLooped значение false
```

<a id="sym-658166"></a>

## UOffsetMusicSource::GetParentSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/OffsetMusicSource.cpp, строка 12 · function

```
TScriptInterface<IMusicSource> UOffsetMusicSource::GetParentSource() const
```

AST · строки 12–19

```
14 Если (UObject* Obj = ParentSourceObject.Get())
16   Возвращает TScriptInterface<IMusicSource>(Obj)
18 Возвращает {}
```

<a id="sym-658167"></a>

## UOffsetMusicSource::GetValidParentSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/OffsetMusicSource.cpp, строка 21 · function

```
IMusicSource * UOffsetMusicSource::GetValidParentSource() const
```

AST · строки 21–24

```
23 Возвращает ParentSourceObject.IsValid() ? ParentSourceCache : nullptr
```

<a id="sym-658168"></a>

## UOffsetMusicSource::SetOffsetMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/OffsetMusicSource.cpp, строка 26 · function

```
void UOffsetMusicSource::SetOffsetMs(float InOffsetMs)
```

Выполняет присваивание OffsetMs из InOffsetMs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в OffsetMs значение InOffsetMs
```

<a id="sym-658169"></a>

## UOffsetMusicSource::GetOffsetMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/OffsetMusicSource.cpp, строка 31 · function

```
float UOffsetMusicSource::GetOffsetMs() const
```

AST · строки 31–34

```
33 Возвращает OffsetMs
```

<a id="sym-658170"></a>

## UOffsetMusicSource::GetSourceState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/OffsetMusicSource.cpp, строка 36 · function

```
Harmonix::ESourceState UOffsetMusicSource::GetSourceState() const
```

AST · строки 36–40

```
38 Объявляет — IMusicSource* Parent = GetValidParentSource();
39 Возвращает Parent ? Parent->GetSourceState() : Harmonix::ESourceState::Stopped
```

<a id="sym-658171"></a>

## UOffsetMusicSource::GetLatestSourceEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/OffsetMusicSource.cpp, строка 42 · function

```
Harmonix::ESourceEvent UOffsetMusicSource::GetLatestSourceEvent() const
```

AST · строки 42–64

```
44 Объявляет — IMusicSource* Parent = GetValidParentSource();
45 Если (!Parent)
47   Возвращает Harmonix::ESourceEvent::None
50 Если (bLoopedThisFrame)
52   Возвращает Harmonix::ESourceEvent::Loop
54 Если (bSeekedThisFrame)
56   Возвращает Harmonix::ESourceEvent::Seek
59 Если (Parent->GetSourceState() == Harmonix::ESourceState::Running)
61   Возвращает Harmonix::ESourceEvent::Advance
63 Возвращает Harmonix::ESourceEvent::None
```

<a id="sym-658172"></a>

## UOffsetMusicSource::GetCurrentSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/OffsetMusicSource.cpp, строка 66 · function

```
const FMidiSongPos & UOffsetMusicSource::GetCurrentSongPos() const
```

Границы Ctags · строки 66–69

```
68 Возвращает CurrentPos
```

<a id="sym-658173"></a>

## UOffsetMusicSource::GetPreviousSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/OffsetMusicSource.cpp, строка 71 · function

```
const FMidiSongPos & UOffsetMusicSource::GetPreviousSongPos() const
```

Границы Ctags · строки 71–74

```
73 Возвращает PrevPos
```

<a id="sym-658174"></a>

## UOffsetMusicSource::GetCurrentSongMapEvaluator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/OffsetMusicSource.cpp, строка 76 · function

```
const ISongMapEvaluator * UOffsetMusicSource::GetCurrentSongMapEvaluator() const
```

AST · строки 76–80

```
78 Объявляет — IMusicSource* Parent = GetValidParentSource();
79 Возвращает Parent ? Parent->GetCurrentSongMapEvaluator() : nullptr
```

<a id="sym-658175"></a>

## UOffsetMusicSource::GetCurrentClockAdvanceRate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/OffsetMusicSource.cpp, строка 82 · function

```
float UOffsetMusicSource::GetCurrentClockAdvanceRate() const
```

AST · строки 82–86

```
84 Объявляет — IMusicSource* Parent = GetValidParentSource();
85 Возвращает Parent ? Parent->GetCurrentClockAdvanceRate() : 1.f
```

<a id="sym-658176"></a>

## UOffsetMusicSource::LoopedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/OffsetMusicSource.cpp, строка 88 · function

```
bool UOffsetMusicSource::LoopedThisFrame() const
```

AST · строки 88–91

```
90 Возвращает bLoopedThisFrame
```

<a id="sym-658177"></a>

## UOffsetMusicSource::SeekedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/OffsetMusicSource.cpp, строка 93 · function

```
bool UOffsetMusicSource::SeekedThisFrame() const
```

AST · строки 93–96

```
95 Возвращает bSeekedThisFrame
```

<a id="sym-658178"></a>

## UOffsetMusicSource::IsLooping

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/OffsetMusicSource.cpp, строка 98 · function

```
bool UOffsetMusicSource::IsLooping() const
```

AST · строки 98–102

```
100 Объявляет — IMusicSource* Parent = GetValidParentSource();
101 Возвращает Parent ? Parent->IsLooping() : false
```

<a id="sym-658179"></a>

## UOffsetMusicSource::GetLoopStartMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/OffsetMusicSource.cpp, строка 104 · function

```
float UOffsetMusicSource::GetLoopStartMs() const
```

AST · строки 104–108

```
106 Объявляет — IMusicSource* Parent = GetValidParentSource();
107 Возвращает Parent ? Parent->GetLoopStartMs() : 0.f
```

<a id="sym-658180"></a>

## UOffsetMusicSource::GetLoopLengthMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/OffsetMusicSource.cpp, строка 110 · function

```
float UOffsetMusicSource::GetLoopLengthMs() const
```

AST · строки 110–114

```
112 Объявляет — IMusicSource* Parent = GetValidParentSource();
113 Возвращает Parent ? Parent->GetLoopLengthMs() : 0.f
```

<a id="sym-658181"></a>

## UOffsetMusicSource::TryGetAudioSourceLocation

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/OffsetMusicSource.cpp, строка 116 · function

```
TOptional<FVector> UOffsetMusicSource::TryGetAudioSourceLocation() const
```

AST · строки 116–120

```
118 Объявляет — IMusicSource* Parent = GetValidParentSource();
119 Возвращает Parent ? Parent->TryGetAudioSourceLocation() : TOptional<FVector>{}
```

<a id="sym-658182"></a>

## UOffsetMusicSource::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/OffsetMusicSource.cpp, строка 123 · function

```
FString UOffsetMusicSource::GetDisplayName() const
```

AST · строки 123–131

```
125 Объявляет — IMusicSource* Parent = GetValidParentSource();
126 Если (Parent)
128   Возвращает FString::Printf(TEXT("OffsetMusicSource(%+.1fms): %s"), OffsetMs, *Parent->GetDisplayName())
130 Возвращает TEXT("OffsetMusicSource (no parent)")
```

<a id="sym-658183"></a>

## UOffsetMusicSource::Update

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/OffsetMusicSource.cpp, строка 134 · function

```
void UOffsetMusicSource::Update()
```

AST · строки 134–233

```
136 Объявляет — IMusicSource* Parent = GetValidParentSource();
137 Если (!Parent)
139   Если (ParentSourceCache != nullptr)
141     Записывает в ParentSourceCache значение nullptr
143   Вызывает CurrentPos.Reset()
144   Вызывает PrevPos.Reset()
145   Записывает в bLoopedThisFrame значение false
146   Записывает в bSeekedThisFrame значение false
147   Завершает вызов без значения
150 Если (Parent->GetSourceState() != Harmonix::ESourceState::Running)
152   Если (Parent->GetSourceState() == Harmonix::ESourceState::Stopped)
154     Вызывает CurrentPos.Reset()
155     Вызывает PrevPos.Reset()
157   Записывает в bLoopedThisFrame значение false
158   Записывает в bSeekedThisFrame значение false
159   Завершает вызов без значения
162 Объявляет — const ISongMapEvaluator* Maps = Parent->GetCurrentSongMapEvaluator();
163 Если (!Maps)
165   Завершает вызов без значения
168 Записывает в PrevPos значение CurrentPos
170 Объявляет — const FMidiSongPos& ParentPos = Parent->GetCurrentSongPos();
171 Объявляет — float ParentMs = ParentPos.SecondsIncludingCountIn * 1000.f;
172 Объявляет — float OffsetTimeMs = ParentMs + OffsetMs;
174 Записывает в bSeekedThisFrame значение Parent->SeekedThisFrame()
175 Записывает в bLoopedThisFrame значение false
177 Если (Parent->IsLooping())
179   Объявляет — float LoopStart = Parent->GetLoopStartMs();
180   Объявляет — float LoopLength = Parent->GetLoopLengthMs();
184   Если (bSeekedThisFrame)
186     Записывает в bParentHasLooped значение false
188   Если (Parent->LoopedThisFrame())
190     Записывает в bParentHasLooped значение true
193   Если (LoopLength > 0.f)
208     Если (bParentHasLooped || OffsetTimeMs >= LoopStart)
210       Объявляет — float RelativeMs = OffsetTimeMs - LoopStart;
211       Записывает в RelativeMs значение FMath::Fmod(RelativeMs + LoopLength, LoopLength)
212       Записывает в OffsetTimeMs значение LoopStart + RelativeMs
216     Объявляет — float PrevMs = PrevPos.SecondsIncludingCountIn * 1000.f;
217     Если (PrevMs > 0.f)
219       Объявляет — float DeltaMs = OffsetTimeMs - PrevMs;
220       Если (FMath::Abs(DeltaMs) > (LoopLength * 0.5f))
222         Записывает в bLoopedThisFrame значение true
227 Иначе
229   Записывает в bLoopedThisFrame значение Parent->LoopedThisFrame()
232 Вызывает CurrentPos.SetByTime(OffsetTimeMs, *Maps)
```

<a id="sym-658184"></a>

## URuntimeMusicSource::BeginDestroy

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 8 · function

```
void URuntimeMusicSource::BeginDestroy()
```

AST · строки 8–12

```
10 Вызывает UMidiClockUpdateSubsystem::StopTrackingMusicSource(this)
11 Вызывает Super::BeginDestroy()
```

<a id="sym-658185"></a>

## URuntimeMusicSource::Initialize

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 14 · function

```
void URuntimeMusicSource::Initialize(TSharedPtr<Harmonix::ITimeSource> InTimeSource,const ISongMapEvaluator * InSongMaps)
```

AST · строки 14–30

```
16 Записывает в TimeSource значение InTimeSource
17 Записывает в MidiFile значение nullptr
19 Вызывает DefaultMaps.EmptyAllMaps()
20 Если (InSongMaps)
22   Вызывает DefaultMaps.Copy(*InSongMaps, 0, InSongMaps->GetSongLengthData().LastTick)
24 Иначе
26   Вызывает DefaultMaps.Init(Harmonix::Midi::Constants::GTicksPerQuarterNoteInt)
27   Вызывает DefaultMaps.GetTempoMap().AddTempoInfoPoint(Harmonix::Midi::Constants::BPMToMidiTempo(120.0f), 0)
28   Вызывает DefaultMaps.GetBarMap().AddTimeSignatureAtBarIncludingCountIn(0, 4, 4)
```

<a id="sym-658186"></a>

## URuntimeMusicSource::InitializeWithMidi

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 32 · function

```
void URuntimeMusicSource::InitializeWithMidi(TSharedPtr<Harmonix::ITimeSource> InTimeSource,UMidiFile * InMidiFile)
```

AST · строки 32–36

```
34 Записывает в TimeSource значение InTimeSource
35 Записывает в MidiFile значение InMidiFile
```

<a id="sym-658187"></a>

## URuntimeMusicSource::Start

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 38 · function

```
void URuntimeMusicSource::Start()
```

AST · строки 38–44

```
40 Если (TimeSource)
42   Вызывает TimeSource->RequestStart()
```

<a id="sym-658188"></a>

## URuntimeMusicSource::Pause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 46 · function

```
void URuntimeMusicSource::Pause()
```

AST · строки 46–52

```
48 Если (TimeSource)
50   Вызывает TimeSource->RequestPause()
```

<a id="sym-658189"></a>

## URuntimeMusicSource::Continue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 54 · function

```
void URuntimeMusicSource::Continue()
```

AST · строки 54–60

```
56 Если (TimeSource)
58   Вызывает TimeSource->RequestContinue()
```

<a id="sym-658190"></a>

## URuntimeMusicSource::Stop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 62 · function

```
void URuntimeMusicSource::Stop()
```

AST · строки 62–70

```
64 Если (TimeSource)
66   Вызывает TimeSource->RequestStop()
68 Вызывает CurrentPos.Reset()
69 Вызывает PrevPos.Reset()
```

<a id="sym-658191"></a>

## URuntimeMusicSource::GetSourceState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 72 · function

```
Harmonix::ESourceState URuntimeMusicSource::GetSourceState() const
```

AST · строки 72–79

```
74 Если (TimeSource)
76   Возвращает TimeSource->GetCurrentSourceState()
78 Возвращает Harmonix::ESourceState::Stopped
```

<a id="sym-658192"></a>

## URuntimeMusicSource::GetLatestSourceEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 81 · function

```
Harmonix::ESourceEvent URuntimeMusicSource::GetLatestSourceEvent() const
```

AST · строки 81–88

```
83 Если (TimeSource)
85   Возвращает TimeSource->GetLatestSourceEvent()
87 Возвращает Harmonix::ESourceEvent::None
```

<a id="sym-658193"></a>

## URuntimeMusicSource::GetCurrentSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 90 · function

```
const FMidiSongPos & URuntimeMusicSource::GetCurrentSongPos() const
```

Границы Ctags · строки 90–93

```
92 Возвращает CurrentPos
```

<a id="sym-658194"></a>

## URuntimeMusicSource::GetPreviousSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 95 · function

```
const FMidiSongPos & URuntimeMusicSource::GetPreviousSongPos() const
```

Границы Ctags · строки 95–98

```
97 Возвращает PrevPos
```

<a id="sym-658195"></a>

## URuntimeMusicSource::GetCurrentSongMapEvaluator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 100 · function

```
const ISongMapEvaluator * URuntimeMusicSource::GetCurrentSongMapEvaluator() const
```

Возвращает результат GetMaps без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает GetMaps()
```

<a id="sym-658196"></a>

## URuntimeMusicSource::GetCurrentClockAdvanceRate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 105 · function

```
float URuntimeMusicSource::GetCurrentClockAdvanceRate() const
```

AST · строки 105–112

```
107 Если (TimeSource)
109   Возвращает TimeSource->GetSpeed()
111 Возвращает 1.0f
```

<a id="sym-658197"></a>

## URuntimeMusicSource::LoopedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 114 · function

```
bool URuntimeMusicSource::LoopedThisFrame() const
```

AST · строки 114–117

```
116 Возвращает TimeSource && TimeSource->GetLatestSourceEvent() == Harmonix::ESourceEvent::Loop
```

<a id="sym-658198"></a>

## URuntimeMusicSource::SeekedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 119 · function

```
bool URuntimeMusicSource::SeekedThisFrame() const
```

AST · строки 119–122

```
121 Возвращает TimeSource && TimeSource->GetLatestSourceEvent() == Harmonix::ESourceEvent::Seek
```

<a id="sym-658199"></a>

## URuntimeMusicSource::IsLooping

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 124 · function

```
bool URuntimeMusicSource::IsLooping() const
```

AST · строки 124–127

```
126 Возвращает LoopNumBars > 0 && CachedLoopLengthMs > 0.f
```

<a id="sym-658200"></a>

## URuntimeMusicSource::GetLoopStartMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 129 · function

```
float URuntimeMusicSource::GetLoopStartMs() const
```

AST · строки 129–132

```
131 Возвращает CachedLoopStartMs
```

<a id="sym-658201"></a>

## URuntimeMusicSource::GetLoopLengthMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 134 · function

```
float URuntimeMusicSource::GetLoopLengthMs() const
```

AST · строки 134–137

```
136 Возвращает CachedLoopLengthMs
```

<a id="sym-658202"></a>

## URuntimeMusicSource::SetLoopRegionByBars

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 139 · function

```
void URuntimeMusicSource::SetLoopRegionByBars(int32 StartBar,int32 NumBars)
```

AST · строки 139–144

```
141 Записывает в LoopStartBar значение StartBar
142 Записывает в LoopNumBars значение FMath::Max(NumBars, 0)
143 Вызывает RecomputeLoopRegionMs()
```

<a id="sym-658203"></a>

## URuntimeMusicSource::ClearLoopRegion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 146 · function

```
void URuntimeMusicSource::ClearLoopRegion()
```

AST · строки 146–152

```
148 Записывает в LoopStartBar значение 0
149 Записывает в LoopNumBars значение 0
150 Записывает в CachedLoopStartMs значение 0.f
151 Записывает в CachedLoopLengthMs значение 0.f
```

<a id="sym-658204"></a>

## URuntimeMusicSource::RecomputeLoopRegionMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 154 · function

```
void URuntimeMusicSource::RecomputeLoopRegionMs()
```

AST · строки 154–179

```
156 Если (LoopNumBars <= 0)
158   Записывает в CachedLoopStartMs значение 0.f
159   Записывает в CachedLoopLengthMs значение 0.f
160   Завершает вызов без значения
163 Объявляет — const ISongMapEvaluator* Maps = GetMaps();
164 Если (!Maps)
166   Записывает в CachedLoopStartMs значение 0.f
167   Записывает в CachedLoopLengthMs значение 0.f
168   Завершает вызов без значения
171 Объявляет — int32 EndBar = LoopStartBar + LoopNumBars;
174 Объявляет — float StartTick = Maps->BarIncludingCountInToTick(LoopStartBar);
175 Объявляет — float EndTick = Maps->BarIncludingCountInToTick(EndBar);
177 Записывает в CachedLoopStartMs значение Maps->TickToMs(StartTick)
178 Записывает в CachedLoopLengthMs значение Maps->TickToMs(EndTick) - CachedLoopStartMs
```

<a id="sym-658205"></a>

## URuntimeMusicSource::Seek

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 181 · function

```
void URuntimeMusicSource::Seek(const FMusicTimestamp & Timestamp)
```

AST · строки 181–199

```
183 Если (!TimeSource)
185   Завершает вызов без значения
188 Объявляет — const ISongMapEvaluator* Maps = GetMaps();
189 Если (!Maps)
191   Завершает вызов без значения
194 Объявляет — float Tick = Maps->MusicTimestampToTick(Timestamp);
195 Объявляет — float Ms = Maps->TickToMs(Tick);
196 Объявляет — float Seconds = Ms / 1000.f;
198 Вызывает TimeSource->RequestSeek(Seconds)
```

<a id="sym-658206"></a>

## URuntimeMusicSource::SetTempo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 201 · function

```
void URuntimeMusicSource::SetTempo(float BPM)
```

AST · строки 201–223

```
203 Если (BPM <= 0.f)
205   Завершает вызов без значения
209 Если (MidiFile.IsValid())
211   Объявляет — const ISongMapEvaluator* ExternalMaps = MidiFile->GetSongMaps();
212   Если (ExternalMaps)
214     Вызывает DefaultMaps.Copy(*ExternalMaps, 0, ExternalMaps->GetSongLengthData().LastTick)
216   Записывает в MidiFile значение nullptr
219 Вызывает DefaultMaps.EmptyTempoMap()
220 Вызывает DefaultMaps.GetTempoMap().AddTempoInfoPoint(Harmonix::Midi::Constants::BPMToMidiTempo(BPM), 0)
222 Вызывает RecomputeLoopRegionMs()
```

<a id="sym-658207"></a>

## URuntimeMusicSource::SetTimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 225 · function

```
void URuntimeMusicSource::SetTimeSignature(int32 Numerator,int32 Denominator)
```

AST · строки 225–248

```
227 Если (Numerator <= 0 || Denominator <= 0)
229   Завершает вызов без значения
233 Если (MidiFile.IsValid())
235   Объявляет — const ISongMapEvaluator* ExternalMaps = MidiFile->GetSongMaps();
236   Если (ExternalMaps)
238     Вызывает DefaultMaps.Copy(*ExternalMaps, 0, ExternalMaps->GetSongLengthData().LastTick)
240   Записывает в MidiFile значение nullptr
243 Вызывает DefaultMaps.EmptyBarMap()
244 Вызывает DefaultMaps.EmptyBeatMap()
245 Вызывает DefaultMaps.GetBarMap().AddTimeSignatureAtBarIncludingCountIn(0, Numerator, Denominator)
247 Вызывает RecomputeLoopRegionMs()
```

<a id="sym-658208"></a>

## URuntimeMusicSource::SetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 250 · function

```
void URuntimeMusicSource::SetSpeed(float Speed)
```

AST · строки 250–256

```
252 Если (TimeSource)
254   Вызывает TimeSource->RequestSetSpeed(Speed)
```

<a id="sym-658209"></a>

## URuntimeMusicSource::TryGetAudioSourceLocation

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 258 · function

```
TOptional<FVector> URuntimeMusicSource::TryGetAudioSourceLocation() const
```

AST · строки 258–265

```
260 Если (TimeSource)
262   Возвращает TimeSource->TryGetAudioSourceLocation()
264 Возвращает {}
```

<a id="sym-658210"></a>

## URuntimeMusicSource::Update

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 267 · function

```
void URuntimeMusicSource::Update()
```

AST · строки 267–305

```
269 Вызывает check(IsInGameThread())
271 Если (!TimeSource)
273   Завершает вызов без значения
276 Вызывает TimeSource->Update()
278 Если (TimeSource->GetCurrentSourceState() != Harmonix::ESourceState::Running)
280   Завершает вызов без значения
283 Объявляет — const ISongMapEvaluator* Maps = GetMaps();
284 Если (!Maps)
286   Завершает вызов без значения
289 Записывает в PrevPos значение CurrentPos
291 Объявляет — double SourceTimeSeconds = TimeSource->GetCurrentTime();
292 Объявляет — float SourceTimeMs = static_cast<float>(SourceTimeSeconds * 1000.0);
294 Если (LoopNumBars > 0 && CachedLoopLengthMs > 0.f)
296   Объявляет — float LoopEndMs = CachedLoopStartMs + CachedLoopLengthMs;
297   Если (SourceTimeMs >= LoopEndMs)
299     Объявляет — float Relative = FMath::Fmod(SourceTimeMs - CachedLoopStartMs, CachedLoopLengthMs);
300     Записывает в SourceTimeMs значение CachedLoopStartMs + Relative
304 Вызывает CurrentPos.SetByTime(SourceTimeMs, *Maps)
```

<a id="sym-658211"></a>

## URuntimeMusicSource::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 308 · function

```
FString URuntimeMusicSource::GetDisplayName() const
```

AST · строки 308–315

```
310 Если (TimeSource)
312   Возвращает FString::Printf(TEXT("RuntimeMusicSource: %s"), *TimeSource->GetDisplayName())
314 Возвращает TEXT("RuntimeMusicSource (no time source)")
```

<a id="sym-658212"></a>

## URuntimeMusicSource::GetMaps

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicSource/RuntimeMusicSource.cpp, строка 318 · function

```
const ISongMapEvaluator * URuntimeMusicSource::GetMaps() const
```

AST · строки 318–325

```
320 Если (MidiFile.IsValid())
322   Возвращает MidiFile->GetSongMaps()
324 Возвращает &DefaultMaps
```

<a id="sym-658213"></a>

## HarmonixMetasound::DelayNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DelayNode.cpp, строка 27 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(AudioLeft,CommonPinNames::Inputs::AudioLeft)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658214"></a>

## HarmonixMetasound::DelayNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DelayNode.cpp, строка 28 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(AudioRight,CommonPinNames::Inputs::AudioRight)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658215"></a>

## HarmonixMetasound::DelayNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DelayNode.cpp, строка 29 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiClock,CommonPinNames::Inputs::MidiClock)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658216"></a>

## HarmonixMetasound::DelayNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DelayNode.cpp, строка 42 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(LFOFrequency,CommonPinNames::Inputs::LFOFrequency)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658217"></a>

## HarmonixMetasound::DelayNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DelayNode.cpp, строка 51 · prototype

```
HarmonixMetasound::DelayNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS(AudioLeft,CommonPinNames::Outputs::AudioLeft)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658218"></a>

## HarmonixMetasound::DelayNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DelayNode.cpp, строка 52 · prototype

```
HarmonixMetasound::DelayNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS(AudioRight,CommonPinNames::Outputs::AudioRight)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658219"></a>

## HarmonixMetasound::DelayNode::FDelayOperator::FDelayOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DelayNode.cpp, строка 90 · function

```
HarmonixMetasound::DelayNode::FDelayOperator::FDelayOperator(const FBuildOperatorParams & Params,FInputs && Inputs,FOutputs && Outputs)
```

AST · строки 90–95

```
91 Инициализирует — : Inputs(MoveTemp(Inputs)) , Outputs(MoveTemp(Outputs))
94 Вызывает Reset(Params)
```

<a id="sym-658220"></a>

## HarmonixMetasound::DelayNode::FDelayOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DelayNode.cpp, строка 97 · function

```
const FVertexInterface & HarmonixMetasound::DelayNode::FDelayOperator::GetVertexInterface()
```

Границы Ctags · строки 97–172

```
99 Объявляет — auto InitVertexInterface = []() -> FVertexInterface { const Harmonix::Dsp::Effects::FDelay DelayForDefaults; return { FInputVertexInterface { TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::AudioLeft)), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::AudioRight)), TInputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiClock)), TInputDataVertex<FEnumTimeSyncOption>( METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::DelayTimeType), static_cast<int32>(DelayForDefaults.GetTimeSyncOption())), TInputDataVertex<float>( METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::DelayTime), DelayForDefaults.GetDelaySeconds()), TInputDataVertex<float>( METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Feedback), DelayForDefaults.GetFeedbackGain()), TInputDataVertex<float>( METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::DryLevel), DelayForDefaults.GetDryGain()), TInputDataVertex<float>( METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::WetLevel), DelayForDefaults.GetWetGain()), TInputDataVertex<bool>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::WetFilterEnabled), DelayForDefaults.GetWetFilterEnabled()), TInputDataVertex<bool>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::FeedbackFilterEnabled), DelayForDefaults.GetFeedbackFilterEnabled()), TInputDataVertex<FEnumDelayFilterType>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::FilterType), static_cast<int32>(DelayForDefaults.GetFilterType())), TInputDataVertex<float>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::FilterCutoff), DelayForDefaults.GetFilterFreq()), TInputDataVertex<float>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::FilterQ), DelayForDefaults.GetFilterQ()), TInputDataVertex<bool>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::LFOEnabled), DelayForDefaults.GetLfoEnabled()), TInputDataVertex<FEnumTimeSyncOption>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::LFOTimeType), static_cast<int32>(DelayForDefaults.GetLfoTimeSyncOption())), TInputDataVertex<float>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::LFOFrequency), DelayForDefaults.GetLfoFreq()), TInputDataVertex<float>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::LFODepth), DelayForDefaults.GetLfoDepth()), TInputDataVertex<FEnumDelayStereoType>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::StereoType), static_cast<int32>(DelayForDefaults.GetStereoType())), TInputDataVertex<float>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::StereoSpreadLeft), DelayForDefaults.GetStereoSpreadLeft()), TInputDataVertex<float>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::StereoSpreadRight), DelayForDefaults.GetStereoSpreadRight()) }, FOutputVertexInterface { TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::AudioLeft)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::AudioRight)) } }; };
169 Объявляет — static const FVertexInterface Interface = InitVertexInterface();
171 Возвращает Interface
```

<a id="sym-658221"></a>

## HarmonixMetasound::DelayNode::FDelayOperator::GetVertexInterface::__anon9162b4600102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DelayNode.cpp, строка 100 · function

```
FVertexInterface HarmonixMetasound::DelayNode::FDelayOperator::GetVertexInterface::__anon9162b4600102()
```

Лямбда AST · строки 100–167

```
99 Захват лямбды — []
101 Объявляет — const Harmonix::Dsp::Effects::FDelay DelayForDefaults;
102 Возвращает { FInputVertexInterface { TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::AudioLeft)), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::AudioRight)), TInputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiClock)), TInputDataVertex<FEnumTimeSyncOption>( METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::DelayTimeType), static_cast<int32>(DelayForDefaults.GetTimeSyncOption())), TInputDataVertex<float>( METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::DelayTime), DelayForDefaults.GetDelaySeconds()), TInputDataVertex<float>( METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Feedback), DelayForDefaults.GetFeedbackGain()), TInputDataVertex<float>( METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::DryLevel), DelayForDefaults.GetDryGain()), TInputDataVertex<float>( METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::WetLevel), DelayForDefaults.GetWetGain()), TInputDataVertex<bool>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::WetFilterEnabled), DelayForDefaults.GetWetFilterEnabled()), TInputDataVertex<bool>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::FeedbackFilterEnabled), DelayForDefaults.GetFeedbackFilterEnabled()), TInputDataVertex<FEnumDelayFilterType>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::FilterType), static_cast<int32>(DelayForDefaults.GetFilterType())), TInputDataVertex<float>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::FilterCutoff), DelayForDefaults.GetFilterFreq()), TInputDataVertex<float>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::FilterQ), DelayForDefaults.GetFilterQ()), TInputDataVertex<bool>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::LFOEnabled), DelayForDefaults.GetLfoEnabled()), TInputDataVertex<FEnumTimeSyncOption>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::LFOTimeType), static_cast<int32>(DelayForDefaults.GetLfoTimeSyncOption())), TInputDataVertex<float>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::LFOFrequency), DelayForDefaults.GetLfoFreq()), TInputDataVertex<float>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::LFODepth), DelayForDefaults.GetLfoDepth()), TInputDataVertex<FEnumDelayStereoType>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::StereoType), static_cast<int32>(DelayForDefaults.GetStereoType())), TInputDataVertex<float>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::StereoSpreadLeft), DelayForDefaults.GetStereoSpreadLeft()), TInputDataVertex<float>( METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(Inputs::StereoSpreadRight), DelayForDefaults.GetStereoSpreadRight()) }, FOutputVertexInterface { TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::AudioLeft)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::AudioRight)) } }
```

<a id="sym-658222"></a>

## HarmonixMetasound::DelayNode::FDelayOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DelayNode.cpp, строка 174 · function

```
const FNodeClassMetadata & HarmonixMetasound::DelayNode::FDelayOperator::GetNodeInfo()
```

Границы Ctags · строки 174–194

```
176 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info = FNodeClassMetadata::GetEmpty(); Info.ClassName = { HarmonixNodeNamespace, TEXT("Delay"), TEXT("") }; Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("Delay_DisplayName", "Clock-Synced Delay"); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Delays }; Info.Description = METASOUND_LOCTEXT("Delay_Description", "Delay effect with optional music clock sync."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); return Info; };
191 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
193 Возвращает Info
```

<a id="sym-658223"></a>

## HarmonixMetasound::DelayNode::FDelayOperator::GetNodeInfo::__anon9162b4600202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DelayNode.cpp, строка 177 · function

```
FNodeClassMetadata HarmonixMetasound::DelayNode::FDelayOperator::GetNodeInfo::__anon9162b4600202()
```

Лямбда AST · строки 177–189

```
176 Захват лямбды — []
178 Объявляет — FNodeClassMetadata Info = FNodeClassMetadata::GetEmpty();
179 Записывает в Info.ClassName значение { HarmonixNodeNamespace, TEXT("Delay"), TEXT("") }
180 Записывает в Info.MajorVersion значение 0
181 Записывает в Info.MinorVersion значение 1
182 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Delay_DisplayName", "Clock-Synced Delay")
183 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Delays }
184 Записывает в Info.Description значение METASOUND_LOCTEXT("Delay_Description", "Delay effect with optional music clock sync.")
185 Записывает в Info.Author значение PluginAuthor
186 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
187 Записывает в Info.DefaultInterface значение GetVertexInterface()
188 Возвращает Info
```

<a id="sym-658224"></a>

## HarmonixMetasound::DelayNode::FDelayOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DelayNode.cpp, строка 196 · function

```
TUniquePtr<IOperator> HarmonixMetasound::DelayNode::FDelayOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 196–271

```
198 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
200 Объявляет — FInputs InputReferences { InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(Inputs::AudioLeftName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(Inputs::AudioRightName, InParams.OperatorSettings), {}, InputData.GetOrCreateDefaultDataReadReference<FEnumTimeSyncOption>( Inputs::DelayTimeTypeName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( Inputs::DelayTimeName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( Inputs::FeedbackName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( Inputs::DryLevelName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( Inputs::WetLevelName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<bool>( Inputs::WetFilterEnabledName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<bool>( Inputs::FeedbackFilterEnabledName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FEnumDelayFilterType>( Inputs::FilterTypeName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( Inputs::FilterCutoffName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( Inputs::FilterQName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<bool>( Inputs::LFOEnabledName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FEnumTimeSyncOption>( Inputs::LFOTimeTypeName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( Inputs::LFOFrequencyName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( Inputs::LFODepthName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FEnumDelayStereoType>( Inputs::StereoTypeName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( Inputs::StereoSpreadLeftName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( Inputs::StereoSpreadRightName, InParams.OperatorSettings) };
259 Если (const FAnyDataReference* DataRef = InputData.FindDataReference(Inputs::MidiClockName))
261   Записывает в InputReferences.MidiClock значение DataRef->GetDataReadReference<FMidiClock>()
264 Объявляет — FOutputs OutputReferences { FAudioBufferWriteRef::CreateNew(InParams.OperatorSettings), FAudioBufferWriteRef::CreateNew(InParams.OperatorSettings) };
270 Возвращает MakeUnique<FDelayOperator>(InParams, MoveTemp(InputReferences), MoveTemp(OutputReferences))
```

<a id="sym-658225"></a>

## HarmonixMetasound::DelayNode::FDelayOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DelayNode.cpp, строка 273 · function

```
void HarmonixMetasound::DelayNode::FDelayOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 273–305

```
275 Вызывает InVertexData.BindReadVertex(Inputs::AudioLeftName, Inputs.AudioLeft)
276 Вызывает InVertexData.BindReadVertex(Inputs::AudioRightName, Inputs.AudioRight)
277 Если (Inputs.MidiClock.IsSet())
279   Вызывает InVertexData.BindReadVertex(Inputs::MidiClockName, *Inputs.MidiClock)
282   Объявляет — const FMidiClockReadRef Clock = *Inputs.MidiClock;
283   Записывает в LastTempo значение Clock->GetTempoAtStartOfBlock()
284   Записывает в LastSpeed значение Clock->GetSpeedAtStartOfBlock()
285   Вызывает Delay.SetTempo(LastTempo)
286   Вызывает Delay.SetSpeed(LastSpeed)
288 Вызывает InVertexData.BindReadVertex(Inputs::DelayTimeTypeName, Inputs.DelayTimeType)
289 Вызывает InVertexData.BindReadVertex(Inputs::DelayTimeName, Inputs.DelayTime)
290 Вызывает InVertexData.BindReadVertex(Inputs::FeedbackName, Inputs.Feedback)
291 Вызывает InVertexData.BindReadVertex(Inputs::DryLevelName, Inputs.DryLevel)
292 Вызывает InVertexData.BindReadVertex(Inputs::WetLevelName, Inputs.WetLevel)
293 Вызывает InVertexData.BindReadVertex(Inputs::WetFilterEnabledName, Inputs.WetFilterEnabled)
294 Вызывает InVertexData.BindReadVertex(Inputs::FeedbackFilterEnabledName, Inputs.FeedbackFilterEnabled)
295 Вызывает InVertexData.BindReadVertex(Inputs::FilterTypeName, Inputs.FilterType)
296 Вызывает InVertexData.BindReadVertex(Inputs::FilterCutoffName, Inputs.FilterCutoff)
297 Вызывает InVertexData.BindReadVertex(Inputs::FilterQName, Inputs.FilterQ)
298 Вызывает InVertexData.BindReadVertex(Inputs::LFOEnabledName, Inputs.LFOEnabled)
299 Вызывает InVertexData.BindReadVertex(Inputs::LFOTimeTypeName, Inputs.LFOTimeType)
300 Вызывает InVertexData.BindReadVertex(Inputs::LFOFrequencyName, Inputs.LFOFrequency)
301 Вызывает InVertexData.BindReadVertex(Inputs::LFODepthName, Inputs.LFODepth)
302 Вызывает InVertexData.BindReadVertex(Inputs::StereoTypeName, Inputs.StereoType)
303 Вызывает InVertexData.BindReadVertex(Inputs::StereoSpreadLeftName, Inputs.StereoSpreadLeft)
304 Вызывает InVertexData.BindReadVertex(Inputs::StereoSpreadRightName, Inputs.StereoSpreadRight)
```

<a id="sym-658226"></a>

## HarmonixMetasound::DelayNode::FDelayOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DelayNode.cpp, строка 307 · function

```
void HarmonixMetasound::DelayNode::FDelayOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 307–311

```
309 Вызывает InVertexData.BindReadVertex(Outputs::AudioLeftName, Outputs.AudioLeft)
310 Вызывает InVertexData.BindReadVertex(Outputs::AudioRightName, Outputs.AudioRight)
```

<a id="sym-658227"></a>

## HarmonixMetasound::DelayNode::FDelayOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DelayNode.cpp, строка 313 · function

```
void HarmonixMetasound::DelayNode::FDelayOperator::Reset(const FResetParams & Params)
```

AST · строки 313–321

```
315 Вызывает Delay.Unprepare()
316 Вызывает Delay.Prepare(Params.OperatorSettings.GetSampleRate(), Constants::NumChannels, Constants::MaxDelayTime)
317 Записывает в LastTempo значение -1
318 Записывает в LastSpeed значение -1
319 Вызывает Outputs.AudioLeft->Zero()
320 Вызывает Outputs.AudioRight->Zero()
```

<a id="sym-658228"></a>

## HarmonixMetasound::DelayNode::FDelayOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DelayNode.cpp, строка 323 · function

```
void HarmonixMetasound::DelayNode::FDelayOperator::Execute()
```

AST · строки 323–398

```
326 Вызывает Delay.SetTimeSyncOption(*Inputs.DelayTimeType)
327 Вызывает Delay.SetDelaySeconds(*Inputs.DelayTime)
328 Вызывает Delay.SetFeedbackGain(*Inputs.Feedback)
329 Вызывает Delay.SetDryGain(*Inputs.DryLevel)
330 Вызывает Delay.SetWetGain(*Inputs.WetLevel)
331 Вызывает Delay.SetWetFilterEnabled(*Inputs.WetFilterEnabled)
332 Вызывает Delay.SetFeedbackFilterEnabled(*Inputs.FeedbackFilterEnabled)
333 Вызывает Delay.SetFilterType(*Inputs.FilterType)
334 Вызывает Delay.SetFilterFreq(*Inputs.FilterCutoff)
335 Вызывает Delay.SetFilterQ(*Inputs.FilterQ)
336 Вызывает Delay.SetLfoEnabled(*Inputs.LFOEnabled)
337 Вызывает Delay.SetLfoTimeSyncOption(*Inputs.LFOTimeType)
338 Вызывает Delay.SetLfoFreq(*Inputs.LFOFrequency)
339 Вызывает Delay.SetLfoDepth(*Inputs.LFODepth)
340 Вызывает Delay.SetStereoType(*Inputs.StereoType)
341 Вызывает Delay.SetStereoSpreadLeft(*Inputs.StereoSpreadLeft)
342 Вызывает Delay.SetStereoSpreadRight(*Inputs.StereoSpreadRight)
344 Объявляет — const int32 NumSamplesInBlock = Outputs.AudioLeft->Num();
347 Если (Inputs.MidiClock.IsSet())
349   Объявляет — const FMidiClockReadRef Clock = *Inputs.MidiClock;
350   Объявляет — int32 SamplesRendered = 0;
353   Перебор — for (const FMidiClockEvent& ClockEvent : Clock->GetMidiClockEventsInBlock())
355     Объявляет — bool ShouldRenderNow = false;
357     Объявляет — const MidiClockMessageTypes::FTempoChange* AsTempoChange = ClockEvent.TryGet<MidiClockMessageTypes::FTempoChange>();
358     Объявляет — const MidiClockMessageTypes::FSpeedChange* AsSpeedChange = ClockEvent.TryGet<MidiClockMessageTypes::FSpeedChange>();
360     Если (AsTempoChange && AsTempoChange->Tempo != LastTempo)
362       Записывает в LastTempo значение AsTempoChange->Tempo
363       Записывает в ShouldRenderNow значение true
366     Если (AsSpeedChange && AsSpeedChange->Speed != LastSpeed)
368       Записывает в LastSpeed значение AsSpeedChange->Speed
369       Записывает в ShouldRenderNow значение true
372     Если (ShouldRenderNow)
375       Объявляет — const int32 SamplesToRender = ClockEvent.BlockFrameIndex - SamplesRendered;
376       Вызывает RenderSubBlock(SamplesRendered, SamplesToRender)
377       Обновляет SamplesRendered операцией += с SamplesToRender
380       Вызывает Delay.SetTempo(LastTempo)
381       Вызывает Delay.SetSpeed(LastSpeed)
386   Если (SamplesRendered < NumSamplesInBlock)
389     Объявляет — const int32 NumSamples = NumSamplesInBlock - SamplesRendered;
390     Вызывает RenderSubBlock(SamplesRendered, NumSamples)
394 Иначе
396   Вызывает RenderSubBlock(0, NumSamplesInBlock)
```

<a id="sym-658229"></a>

## HarmonixMetasound::DelayNode::FDelayOperator::RenderSubBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DelayNode.cpp, строка 401 · function

```
void HarmonixMetasound::DelayNode::FDelayOperator::RenderSubBlock(int32 StartSample,int32 NumSamples)
```

AST · строки 401–418

```
403 Вызывает check(StartSample >= 0)
404 Вызывает check(NumSamples >= 0)
406 Если (NumSamples == 0)
408   Завершает вызов без значения
412 Вызывает FMemory::Memcpy(Outputs.AudioLeft->GetData() + StartSample, Inputs.AudioLeft->GetData() + StartSample, NumSamples * sizeof(float))
413 Вызывает FMemory::Memcpy(Outputs.AudioRight->GetData() + StartSample, Inputs.AudioRight->GetData() + StartSample, NumSamples * sizeof(float))
414 Вызывает BufferView.Reset()
415 Вызывает BufferView.Emplace(Outputs.AudioLeft->GetData() + StartSample, NumSamples)
416 Вызывает BufferView.Emplace(Outputs.AudioRight->GetData() + StartSample, NumSamples)
417 Вызывает Delay.Process(BufferView)
```

<a id="sym-658230"></a>

## HarmonixMetasound::DelayNode::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DelayNode.cpp, строка 429 · prototype

```
HarmonixMetasound::DelayNode::METASOUND_REGISTER_NODE(FDelayNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-658231"></a>

## HarmonixMetasound::FDistortionOperator::FFilterSettings::FFilterSettings

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DistortionNode.cpp, строка 124 · function

```
HarmonixMetasound::FDistortionOperator::FFilterSettings::FFilterSettings(FBoolReadRef && InEnabled,FHmxBiquadFilterTypeReadRef && InFilterType,FFloatReadRef && InFreq,FFloatReadRef && InQ,FBoolReadRef && InPreClip,FDistortionFilterPassesReadRef && InPasses)
```

AST · строки 124–138

```
132 Инициализирует — : Enabled(InEnabled) , FilterType(InFilterType) , Freq(InFreq) , Q(InQ) , PreClip(InPreClip) , Passes(InPasses)
138 Пустое тело функции.
```

<a id="sym-658232"></a>

## HarmonixMetasound::FDistortionOperator::FDistortionOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DistortionNode.cpp, строка 148 · function

```
HarmonixMetasound::FDistortionOperator::FDistortionOperator(const FBuildOperatorParams & InParams,const FAudioBufferReadRef & InAudio,const FFloatReadRef & InInputGain,const FFloatReadRef & InOutputGain,const FFloatReadRef & InDryGain,const FFloatReadRef & InWetGain,const FFloatReadRef & InDCAdjust,const FDistortionTypeReadRef & InDistortionType,const FBoolReadRef & InOversample,const FFilterSettings & InFilterSettings1,const FFilterSettings & InFilterSettings2,const FFilterSettings & InFilterSettings3)
```

AST · строки 148–184

```
162 Инициализирует — : Distortion(InParams.OperatorSettings.GetSampleRate(), InParams.OperatorSettings.GetNumFramesPerBlock()) , AudioIn(InAudio) , InputGain(InInputGain) , OutputGain(InOutputGain) , DryGain(InDryGain) , WetGain(InWetGain) , DCAdjust(InDCAdjust) , DistortionType(InDistortionType) , Oversample(InOversample) , FilterSettings{ InFilterSettings1, InFilterSettings2, InFilterSettings3 } , AudioOut(FAudioBufferWriteRef::CreateNew(InParams.OperatorSettings))
174 Вызывает check(AudioOut->Num() == InParams.OperatorSettings.GetNumFramesPerBlock())
176 Записывает в SampleRate значение InParams.OperatorSettings.GetSampleRate()
177 Записывает в FramesPerBlock значение InParams.OperatorSettings.GetNumFramesPerBlock()
178 Объявляет — FDistortionSettingsV2 DistortionSettings;
179 Вызывает GetCurrentSettings(DistortionSettings)
180 Вызывает Distortion.Reset()
181 Вызывает Distortion.Setup(DistortionSettings, InParams.OperatorSettings.GetSampleRate(), InParams.OperatorSettings.GetNumFramesPerBlock(), true)
183 Вызывает Reset(InParams)
```

<a id="sym-658233"></a>

## HarmonixMetasound::FDistortionOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DistortionNode.cpp, строка 186 · function

```
const FVertexInterface & HarmonixMetasound::FDistortionOperator::GetVertexInterface()
```

Границы Ctags · строки 186–229

```
189 Ветка препроцессора — #if WITH_EDITOR
190   Операция — #define METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA_ADVANCED_DISPLAY(NAME, INDEX) METASOUND_GET_PARAM_NAME_WITH_INDEX(NAME, INDEX), FDataVertexMetadata { NAME##Tooltip, FText::Format(NAME##DisplayName, INDEX), true }
191   Ветка препроцессора — #else
192     Операция — #define METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA_ADVANCED_DISPLAY(NAME, INDEX) METASOUND_GET_PARAM_NAME_WITH_INDEX(NAME, INDEX), FDataVertexMetadata { FText::GetEmpty(), FText::GetEmpty(), true }
195 Объявляет — auto InitVertexInterface = []() -> FVertexInterface { using namespace Effects::Distortion::PinNames; const FDistortionSettingsV2 DefaultSettings; FInputVertexInterface InputInterface; InputInterface.Add(TInputDataVertex<Metasound::FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::AudioIn))); InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::InputGain), HarmonixDsp::DBToLinear(DefaultSettings.InputGainDb))); InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::OutputGain), HarmonixDsp::DBToLinear(DefaultSettings.OutputGainDb))); InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::DryGain), DefaultSettings.DryGain)); InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::WetGain), DefaultSettings.WetGain)); InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::DCAdjust), DefaultSettings.DCAdjust)); InputInterface.Add(TInputDataVertex<FEnumDistortionType>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::DistortionType), 0)); InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Oversample), DefaultSettings.Oversample)); for (int Index = 0; Index < FDistortionOperator::NumFilters; ++Index) { InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA_ADVANCED_DISPLAY(Inputs::FilterEnabled, Index), false)); InputInterface.Add(TInputDataVertex<FEnumHmxBiquadFilterType>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA_ADVANCED_DISPLAY(Inputs::FilterType, Index), 0)); InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA_ADVANCED_DISPLAY(Inputs::Freq, Index), 630.0f)); InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA_ADVANCED_DISPLAY(Inputs::Q, Index), 1.0f)); InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA_ADVANCED_DISPLAY(Inputs::PreClip, Index), false)); InputInterface.Add(TInputDataVertex<FEnumDistortionFilterPasses>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA_ADVANCED_DISPLAY(Inputs::Passes, Index), 0)); } FOutputVertexInterface OutputInterface; OutputInterface.Add(TOutputDataVertex<Metasound::FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::AudioOut))); return { InputInterface, OutputInterface }; };
227 Объявляет — static const FVertexInterface Interface = InitVertexInterface();
228 Возвращает Interface
```

<a id="sym-658234"></a>

## HarmonixMetasound::FDistortionOperator::GetVertexInterface::__anon2b1c83000102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DistortionNode.cpp, строка 196 · function

```
FVertexInterface HarmonixMetasound::FDistortionOperator::GetVertexInterface::__anon2b1c83000102()
```

Лямбда AST · строки 196–225

```
195 Захват лямбды — []
197 Объявляет — using namespace Effects::Distortion::PinNames;
198 Объявляет — const FDistortionSettingsV2 DefaultSettings;
200 Объявляет — FInputVertexInterface InputInterface;
202 Вызывает InputInterface.Add(TInputDataVertex<Metasound::FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::AudioIn)))
203 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::InputGain), HarmonixDsp::DBToLinear(DefaultSettings.InputGainDb)))
204 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::OutputGain), HarmonixDsp::DBToLinear(DefaultSettings.OutputGainDb)))
205 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::DryGain), DefaultSettings.DryGain))
206 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::WetGain), DefaultSettings.WetGain))
207 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::DCAdjust), DefaultSettings.DCAdjust))
208 Вызывает InputInterface.Add(TInputDataVertex<FEnumDistortionType>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::DistortionType), 0))
209 Вызывает InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Oversample), DefaultSettings.Oversample))
211 Цикл — for (int Index = 0; Index < FDistortionOperator::NumFilters; ++Index)
213   Вызывает InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA_ADVANCED_DISPLAY(Inputs::FilterEnabled, Index), false))
214   Вызывает InputInterface.Add(TInputDataVertex<FEnumHmxBiquadFilterType>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA_ADVANCED_DISPLAY(Inputs::FilterType, Index), 0))
215   Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA_ADVANCED_DISPLAY(Inputs::Freq, Index), 630.0f))
216   Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA_ADVANCED_DISPLAY(Inputs::Q, Index), 1.0f))
217   Вызывает InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA_ADVANCED_DISPLAY(Inputs::PreClip, Index), false))
218   Вызывает InputInterface.Add(TInputDataVertex<FEnumDistortionFilterPasses>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA_ADVANCED_DISPLAY(Inputs::Passes, Index), 0))
221 Объявляет — FOutputVertexInterface OutputInterface;
222 Вызывает OutputInterface.Add(TOutputDataVertex<Metasound::FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::AudioOut)))
224 Возвращает { InputInterface, OutputInterface }
```

<a id="sym-658235"></a>

## HarmonixMetasound::FDistortionOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DistortionNode.cpp, строка 231 · function

```
const FNodeClassMetadata & HarmonixMetasound::FDistortionOperator::GetNodeInfo()
```

Границы Ctags · строки 231–251

```
233 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { HarmonixNodeNamespace, TEXT("Distortion"), TEXT("") }; Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("Distortion_DisplayName", "Distortion"); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Dynamics }; Info.Description = METASOUND_LOCTEXT("Distortion_Description", "Distortion audio effect."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); return Info; };
248 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
250 Возвращает Info
```

<a id="sym-658236"></a>

## HarmonixMetasound::FDistortionOperator::GetNodeInfo::__anon2b1c83000202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DistortionNode.cpp, строка 234 · function

```
FNodeClassMetadata HarmonixMetasound::FDistortionOperator::GetNodeInfo::__anon2b1c83000202()
```

Лямбда AST · строки 234–246

```
233 Захват лямбды — []
235 Объявляет — FNodeClassMetadata Info;
236 Записывает в Info.ClassName значение { HarmonixNodeNamespace, TEXT("Distortion"), TEXT("") }
237 Записывает в Info.MajorVersion значение 0
238 Записывает в Info.MinorVersion значение 1
239 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Distortion_DisplayName", "Distortion")
240 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Dynamics }
241 Записывает в Info.Description значение METASOUND_LOCTEXT("Distortion_Description", "Distortion audio effect.")
242 Записывает в Info.Author значение PluginAuthor
243 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
244 Записывает в Info.DefaultInterface значение GetVertexInterface()
245 Возвращает Info
```

<a id="sym-658237"></a>

## HarmonixMetasound::FDistortionOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DistortionNode.cpp, строка 253 · function

```
TUniquePtr<IOperator> HarmonixMetasound::FDistortionOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 253–301

```
255 Объявляет — using namespace Effects::Distortion::PinNames;
257 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
259 Объявляет — FAudioBufferReadRef InAudio = InputData.GetOrCreateDefaultDataReadReference<Metasound::FAudioBuffer>( METASOUND_GET_PARAM_NAME(Inputs::AudioIn), InParams.OperatorSettings);
261 Объявляет — FFloatReadRef InInputGain = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(Inputs::InputGain), InParams.OperatorSettings);
262 Объявляет — FFloatReadRef InOutputGain = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(Inputs::OutputGain), InParams.OperatorSettings);
263 Объявляет — FFloatReadRef InWetGain = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(Inputs::WetGain), InParams.OperatorSettings);
264 Объявляет — FFloatReadRef InDryGain = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(Inputs::DryGain), InParams.OperatorSettings);
265 Объявляет — FFloatReadRef InDCAdjust = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(Inputs::DCAdjust), InParams.OperatorSettings);
266 Объявляет — FDistortionTypeReadRef InDistortionType = InputData.GetOrCreateDefaultDataReadReference<FEnumDistortionType>( METASOUND_GET_PARAM_NAME(Inputs::DistortionType), InParams.OperatorSettings);
268 Объявляет — FBoolReadRef InOversample = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(Inputs::Oversample), InParams.OperatorSettings);
270 Объявляет — auto MakeFilterSettings = [&InputData, &InParams](int Index)-> FFilterSettings { return FFilterSettings( InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME_WITH_INDEX(Inputs::FilterEnabled, Index), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FEnumHmxBiquadFilterType>(METASOUND_GET_PARAM_NAME_WITH_INDEX(Inputs::FilterType, Index), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME_WITH_INDEX(Inputs::Freq, Index), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME_WITH_INDEX(Inputs::Q, Index), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME_WITH_INDEX(Inputs::PreClip, Index), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FEnumDistortionFilterPasses>(METASOUND_GET_PARAM_NAME_WITH_INDEX(Inputs::Passes, Index), InParams.OperatorSettings) ); };
282 Объявляет — FFilterSettings FilterSettings[NumFilters] = { MakeFilterSettings(0), MakeFilterSettings(1), MakeFilterSettings(2) };
288 Возвращает MakeUnique<FDistortionOperator>( InParams, InAudio, InInputGain, InOutputGain, InDryGain, InWetGain, InDCAdjust, InDistortionType, InOversample, FilterSettings[0], FilterSettings[1], FilterSettings[2])
```

<a id="sym-658238"></a>

## HarmonixMetasound::FDistortionOperator::CreateOperator::__anon2b1c83000302

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DistortionNode.cpp, строка 271 · function

```
FFilterSettings HarmonixMetasound::FDistortionOperator::CreateOperator::__anon2b1c83000302(int Index)
```

Лямбда AST · строки 271–280

```
270 Захват лямбды — [&InputData, &InParams]
272 Возвращает FFilterSettings( InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME_WITH_INDEX(Inputs::FilterEnabled, Index), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FEnumHmxBiquadFilterType>(METASOUND_GET_PARAM_NAME_WITH_INDEX(Inputs::FilterType, Index), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME_WITH_INDEX(Inputs::Freq, Index), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME_WITH_INDEX(Inputs::Q, Index), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME_WITH_INDEX(Inputs::PreClip, Index), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FEnumDistortionFilterPasses>(METASOUND_GET_PARAM_NAME_WITH_INDEX(Inputs::Passes, Index), InParams.OperatorSettings) )
```

<a id="sym-658239"></a>

## HarmonixMetasound::FDistortionOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DistortionNode.cpp, строка 303 · function

```
void HarmonixMetasound::FDistortionOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 303–327

```
305 Объявляет — using namespace Distortion::PinNames;
306 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::AudioIn), AudioIn)
307 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::InputGain), InputGain)
308 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::OutputGain), OutputGain)
309 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::DryGain), DryGain)
310 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::WetGain), WetGain)
311 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::DCAdjust), DCAdjust)
312 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::DistortionType), DistortionType)
313 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Oversample), Oversample)
315 Цикл — for (int Index = 0; Index < NumFilters; ++Index)
317   Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME_WITH_INDEX(Inputs::FilterEnabled, Index), FilterSettings[Index].Enabled)
318   Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME_WITH_INDEX(Inputs::FilterType, Index), FilterSettings[Index].FilterType)
319   Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME_WITH_INDEX(Inputs::Freq, Index), FilterSettings[Index].Freq)
320   Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME_WITH_INDEX(Inputs::Q, Index), FilterSettings[Index].Q)
321   Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME_WITH_INDEX(Inputs::PreClip, Index), FilterSettings[Index].PreClip)
322   Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME_WITH_INDEX(Inputs::Passes, Index), FilterSettings[Index].Passes)
325 Вызывает InputBufferView.Reset()
326 Вызывает InputBufferView.Emplace(*AudioIn)
```

<a id="sym-658240"></a>

## HarmonixMetasound::FDistortionOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DistortionNode.cpp, строка 329 · function

```
void HarmonixMetasound::FDistortionOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 329–337

```
331 Объявляет — using namespace Effects::Distortion::PinNames;
332 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::AudioOut), AudioOut)
334 Вызывает OutputBufferView.Reset()
335 Вызывает OutputBufferView.Emplace(*AudioOut)
336 Вызывает AudioOut->Zero()
```

<a id="sym-658241"></a>

## HarmonixMetasound::FDistortionOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DistortionNode.cpp, строка 339 · function

```
void HarmonixMetasound::FDistortionOperator::Reset(const FResetParams & Params)
```

AST · строки 339–354

```
341 Записывает в SampleRate значение Params.OperatorSettings.GetSampleRate()
342 Записывает в FramesPerBlock значение Params.OperatorSettings.GetNumFramesPerBlock()
344 Объявляет — FDistortionSettingsV2 DistortionSettings;
345 Вызывает GetCurrentSettings(DistortionSettings)
346 Вызывает Distortion.Reset()
347 Вызывает Distortion.Setup(DistortionSettings, SampleRate, FramesPerBlock, true)
349 Вызывает InputBufferView.Reset()
350 Вызывает InputBufferView.Emplace(*AudioIn)
351 Вызывает OutputBufferView.Reset()
352 Вызывает OutputBufferView.Emplace(*AudioOut)
353 Вызывает AudioOut->Zero()
```

<a id="sym-658242"></a>

## HarmonixMetasound::FDistortionOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DistortionNode.cpp, строка 356 · function

```
void HarmonixMetasound::FDistortionOperator::Execute()
```

AST · строки 356–384

```
358 Объявляет — FDistortionSettingsV2 DistortionSettings;
359 Вызывает GetCurrentSettings(DistortionSettings)
361 Вызывает Distortion.SetInputGain(*InputGain)
362 Вызывает Distortion.SetOutputGain(*OutputGain)
363 Вызывает Distortion.SetWetGain(*WetGain)
364 Вызывает Distortion.SetDryGain(*DryGain)
365 Вызывает Distortion.SetDCOffset(*DCAdjust)
366 Вызывает Distortion.SetType(*DistortionType)
367 Вызывает Distortion.SetOversample(*Oversample, FramesPerBlock)
369 Цикл — for (int32 Index = 0; Index < NumFilters; ++Index)
371   Объявляет — FDistortionFilterSettings Settings;
372   Записывает в Settings.Filter.Type значение *(FilterSettings[Index].FilterType)
373   Записывает в Settings.Filter.Freq значение *(FilterSettings[Index].Freq)
374   Записывает в Settings.Filter.Q значение *(FilterSettings[Index].Q)
375   Записывает в Settings.FilterPreClip значение *(FilterSettings[Index].PreClip)
376   Объявляет — Effects::Distortion::EFilterPasses FilterPasses = *(FilterSettings[Index].Passes);
377   Записывает в Settings.NumPasses значение static_cast<int32>(FilterPasses)
378   Записывает в Settings.Filter.IsEnabled значение *(FilterSettings[Index].Enabled)
380   Вызывает Distortion.SetupFilter(Index, Settings)
383 Вызывает Distortion.Process(InputBufferView, OutputBufferView)
```

<a id="sym-658243"></a>

## HarmonixMetasound::FDistortionOperator::GetCurrentSettings

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DistortionNode.cpp, строка 409 · function

```
void HarmonixMetasound::FDistortionOperator::GetCurrentSettings(FDistortionSettingsV2 & OutSettings)
```

AST · строки 409–429

```
411 Записывает в OutSettings.InputGainDb значение HarmonixDsp::LinearToDB(*InputGain)
412 Записывает в OutSettings.OutputGainDb значение HarmonixDsp::LinearToDB(*OutputGain)
413 Записывает в OutSettings.WetGain значение *WetGain
414 Записывает в OutSettings.DryGain значение *DryGain
415 Записывает в OutSettings.DCAdjust значение *DCAdjust
416 Записывает в OutSettings.Type значение *DistortionType
417 Записывает в OutSettings.Oversample значение *Oversample
419 Цикл — for (int32 Index = 0; Index < NumFilters; ++Index)
421   Записывает в OutSettings.Filters[Index].Filter.Type значение *(FilterSettings[Index].FilterType)
422   Записывает в OutSettings.Filters[Index].Filter.Freq значение *(FilterSettings[Index].Freq)
423   Записывает в OutSettings.Filters[Index].Filter.Q значение *(FilterSettings[Index].Q)
424   Записывает в OutSettings.Filters[Index].FilterPreClip значение *(FilterSettings[Index].PreClip)
425   Объявляет — Effects::Distortion::EFilterPasses FilterPasses = *(FilterSettings[Index].Passes);
426   Записывает в OutSettings.Filters[Index].NumPasses значение static_cast<int32>(FilterPasses)
427   Записывает в OutSettings.Filters[Index].Filter.IsEnabled значение *(FilterSettings[Index].Enabled)
```

<a id="sym-658244"></a>

## HarmonixMetasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DistortionNode.cpp, строка 433 · prototype

```
HarmonixMetasound::METASOUND_REGISTER_NODE(FDistortionNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-658245"></a>

## HarmonixMetasound::Nodes::DjFilter::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DjFilterNode.cpp, строка 20 · function

```
const Metasound::FNodeClassName & HarmonixMetasound::Nodes::DjFilter::GetClassName()
```

Границы Ctags · строки 20–29

```
22 Объявляет — static Metasound::FNodeClassName ClassName { HarmonixNodeNamespace, "DjFilter", "" };
28 Возвращает ClassName
```

<a id="sym-658246"></a>

## HarmonixMetasound::Nodes::DjFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DjFilterNode.cpp, строка 33 · prototype

```
HarmonixMetasound::Nodes::DjFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS(AudioMono,CommonPinNames::Inputs::AudioMono)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658247"></a>

## HarmonixMetasound::Nodes::DjFilter::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DjFilterNode.cpp, строка 45 · prototype

```
HarmonixMetasound::Nodes::DjFilter::Outputs::DEFINE_METASOUND_PARAM_ALIAS(AudioMono,CommonPinNames::Outputs::AudioMono)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658248"></a>

## HarmonixMetasound::Nodes::DjFilter::FOp::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DjFilterNode.cpp, строка 51 · function

```
const Metasound::FVertexInterface & HarmonixMetasound::Nodes::DjFilter::FOp::GetVertexInterface()
```

Границы Ctags · строки 51–79

```
53 Объявляет — auto InitVertexInterface = []() -> Metasound::FVertexInterface { using namespace Metasound; const Harmonix::Dsp::Effects::FDjFilter FilterForDefaults{ 0 }; return { FInputVertexInterface { TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::AudioMono)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Amount), FilterForDefaults.Amount.Default), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Resonance), FilterForDefaults.Resonance.Default), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::LowPassMinFrequency), FilterForDefaults.LowPassMinFrequency.Default), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::LowPassMaxFrequency), FilterForDefaults.LowPassMaxFrequency.Default), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::HighPassMinFrequency), FilterForDefaults.HighPassMinFrequency.Default), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::HighPassMaxFrequency), FilterForDefaults.HighPassMaxFrequency.Default), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::DeadZoneSize), FilterForDefaults.DeadZoneSize.Default), }, Metasound::FOutputVertexInterface { TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::AudioMono)) } }; };
77 Объявляет — static const Metasound::FVertexInterface Interface = InitVertexInterface();
78 Возвращает Interface
```

<a id="sym-658249"></a>

## HarmonixMetasound::Nodes::DjFilter::FOp::GetVertexInterface::__anonc9b652a50102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DjFilterNode.cpp, строка 54 · function

```
Metasound::FVertexInterface HarmonixMetasound::Nodes::DjFilter::FOp::GetVertexInterface::__anonc9b652a50102()
```

Лямбда AST · строки 54–75

```
53 Захват лямбды — []
55 Объявляет — using namespace Metasound;
56 Объявляет — const Harmonix::Dsp::Effects::FDjFilter FilterForDefaults{ 0 };
58 Возвращает { FInputVertexInterface { TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::AudioMono)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Amount), FilterForDefaults.Amount.Default), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Resonance), FilterForDefaults.Resonance.Default), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::LowPassMinFrequency), FilterForDefaults.LowPassMinFrequency.Default), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::LowPassMaxFrequency), FilterForDefaults.LowPassMaxFrequency.Default), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::HighPassMinFrequency), FilterForDefaults.HighPassMinFrequency.Default), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::HighPassMaxFrequency), FilterForDefaults.HighPassMaxFrequency.Default), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::DeadZoneSize), FilterForDefaults.DeadZoneSize.Default), }, Metasound::FOutputVertexInterface { TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::AudioMono)) } }
```

<a id="sym-658250"></a>

## HarmonixMetasound::Nodes::DjFilter::FOp::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DjFilterNode.cpp, строка 81 · function

```
const Metasound::FNodeClassMetadata & HarmonixMetasound::Nodes::DjFilter::FOp::GetNodeInfo()
```

Границы Ctags · строки 81–101

```
83 Объявляет — auto InitNodeInfo = []() -> Metasound::FNodeClassMetadata { Metasound::FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("DjFilter_DisplayName", "DJ Filter"); Info.Description = METASOUND_LOCTEXT("DjFilter_Description", "A filter that cross-fades between a low-pass filter, the dry signal, and a high-pass filter on one knob."); Info.Author = Metasound::PluginAuthor; Info.PromptIfMissing = Metasound::PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, Metasound::NodeCategories::Filters }; return Info; };
98 Объявляет — static const Metasound::FNodeClassMetadata Info = InitNodeInfo();
100 Возвращает Info
```

<a id="sym-658251"></a>

## HarmonixMetasound::Nodes::DjFilter::FOp::GetNodeInfo::__anonc9b652a50202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DjFilterNode.cpp, строка 84 · function

```
Metasound::FNodeClassMetadata HarmonixMetasound::Nodes::DjFilter::FOp::GetNodeInfo::__anonc9b652a50202()
```

Лямбда AST · строки 84–96

```
83 Захват лямбды — []
85 Объявляет — Metasound::FNodeClassMetadata Info;
86 Записывает в Info.ClassName значение GetClassName()
87 Записывает в Info.MajorVersion значение 0
88 Записывает в Info.MinorVersion значение 1
89 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("DjFilter_DisplayName", "DJ Filter")
90 Записывает в Info.Description значение METASOUND_LOCTEXT("DjFilter_Description", "A filter that cross-fades between a low-pass filter, the dry signal, and a high-pass filter on one knob.")
91 Записывает в Info.Author значение Metasound::PluginAuthor
92 Записывает в Info.PromptIfMissing значение Metasound::PluginNodeMissingPrompt
93 Записывает в Info.DefaultInterface значение GetVertexInterface()
94 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, Metasound::NodeCategories::Filters }
95 Возвращает Info
```

<a id="sym-658252"></a>

## HarmonixMetasound::Nodes::DjFilter::FOp::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DjFilterNode.cpp, строка 120 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::DjFilter::FOp::CreateOperator(const Metasound::FBuildOperatorParams & InParams,Metasound::FBuildResults & OutResults)
```

AST · строки 120–159

```
122 Объявляет — const Metasound::FOperatorSettings& OperatorSettings = InParams.OperatorSettings;
123 Объявляет — const Metasound::FInputVertexInterfaceData& InputData = InParams.InputData;
125 Объявляет — FInputs Inputs { InputData.GetOrCreateDefaultDataReadReference<Metasound::FAudioBuffer>( Inputs::AudioMonoName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( Inputs::AmountName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( Inputs::ResonanceName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( Inputs::LowPassMinFrequencyName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( Inputs::LowPassMaxFrequencyName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( Inputs::HighPassMinFrequencyName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( Inputs::HighPassMaxFrequencyName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( Inputs::DeadZoneSizeName, OperatorSettings) };
153 Объявляет — FOutputs Outputs { Metasound::FAudioBufferWriteRef::CreateNew(OperatorSettings) };
158 Возвращает MakeUnique<FOp>(InParams, MoveTemp(Inputs), MoveTemp(Outputs))
```

<a id="sym-658253"></a>

## HarmonixMetasound::Nodes::DjFilter::FOp::FOp

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DjFilterNode.cpp, строка 161 · function

```
HarmonixMetasound::Nodes::DjFilter::FOp::FOp(const Metasound::FBuildOperatorParams & Params,FInputs && InInputs,FOutputs && InOutputs)
```

AST · строки 161–167

```
162 Инициализирует — : Inputs(MoveTemp(InInputs)) , Outputs(MoveTemp(InOutputs)) , Filter(Params.OperatorSettings.GetSampleRate())
166 Вызывает Reset(Params)
```

<a id="sym-658254"></a>

## HarmonixMetasound::Nodes::DjFilter::FOp::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DjFilterNode.cpp, строка 169 · function

```
void HarmonixMetasound::Nodes::DjFilter::FOp::BindInputs(Metasound::FInputVertexInterfaceData & InVertexData)
```

AST · строки 169–179

```
171 Вызывает InVertexData.BindReadVertex(Inputs::AudioMonoName, Inputs.Audio)
172 Вызывает InVertexData.BindReadVertex(Inputs::AmountName, Inputs.Amount)
173 Вызывает InVertexData.BindReadVertex(Inputs::ResonanceName, Inputs.Resonance)
174 Вызывает InVertexData.BindReadVertex(Inputs::LowPassMinFrequencyName, Inputs.LowPassMinFreq)
175 Вызывает InVertexData.BindReadVertex(Inputs::LowPassMaxFrequencyName, Inputs.LowPassMaxFreq)
176 Вызывает InVertexData.BindReadVertex(Inputs::HighPassMinFrequencyName, Inputs.HighPassMinFreq)
177 Вызывает InVertexData.BindReadVertex(Inputs::HighPassMaxFrequencyName, Inputs.HighPassMaxFreq)
178 Вызывает InVertexData.BindReadVertex(Inputs::DeadZoneSizeName, Inputs.DeadZoneSize)
```

<a id="sym-658255"></a>

## HarmonixMetasound::Nodes::DjFilter::FOp::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DjFilterNode.cpp, строка 181 · function

```
void HarmonixMetasound::Nodes::DjFilter::FOp::BindOutputs(Metasound::FOutputVertexInterfaceData & InVertexData)
```

Передаёт управление InVertexData.BindReadVertex с аргументами Outputs::AudioMonoName, Outputs.Audio. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает InVertexData.BindReadVertex(Outputs::AudioMonoName, Outputs.Audio)
```

<a id="sym-658256"></a>

## HarmonixMetasound::Nodes::DjFilter::FOp::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DjFilterNode.cpp, строка 186 · function

```
void HarmonixMetasound::Nodes::DjFilter::FOp::Reset(const FResetParams & ResetParams)
```

AST · строки 186–190

```
188 Вызывает Outputs.Audio->Zero()
189 Вызывает Filter.Reset(ResetParams.OperatorSettings.GetSampleRate())
```

<a id="sym-658257"></a>

## HarmonixMetasound::Nodes::DjFilter::FOp::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DjFilterNode.cpp, строка 192 · function

```
void HarmonixMetasound::Nodes::DjFilter::FOp::Execute()
```

AST · строки 192–202

```
194 Записывает в Filter.Amount значение *Inputs.Amount
195 Записывает в Filter.Resonance значение *Inputs.Resonance
196 Записывает в Filter.LowPassMinFrequency значение *Inputs.LowPassMinFreq
197 Записывает в Filter.LowPassMaxFrequency значение *Inputs.LowPassMaxFreq
198 Записывает в Filter.HighPassMinFrequency значение *Inputs.HighPassMinFreq
199 Записывает в Filter.HighPassMaxFrequency значение *Inputs.HighPassMaxFreq
200 Записывает в Filter.DeadZoneSize значение *Inputs.DeadZoneSize
201 Вызывает Filter.Process(*Inputs.Audio, *Outputs.Audio)
```

<a id="sym-658258"></a>

## HarmonixMetasound::Nodes::DjFilter::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/DjFilterNode.cpp, строка 211 · prototype

```
HarmonixMetasound::Nodes::DjFilter::METASOUND_REGISTER_NODE(FDjFilterNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-658259"></a>

## HarmonixMetasound::AudioAnalysis::FFTAnalyzer::PinNames::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FFTAnalyzerNode.cpp, строка 37 · prototype

```
HarmonixMetasound::AudioAnalysis::FFTAnalyzer::PinNames::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Enable,CommonPinNames::Inputs::Enable)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658260"></a>

## HarmonixMetasound::FFFTAnalyzerOperator::FFFTAnalyzerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FFTAnalyzerNode.cpp, строка 72 · function

```
HarmonixMetasound::FFFTAnalyzerOperator::FFFTAnalyzerOperator(const FBuildOperatorParams & CreateOperatorParams,FInputs && Inputs)
```

AST · строки 72–78

```
73 Инициализирует — : Inputs(MoveTemp(Inputs)) , FFTAnalyzer(CreateOperatorParams.OperatorSettings.GetSampleRate()) , ResultsOut(FHarmonixFFTAnalyzerResultsWriteRef::CreateNew())
77 Вызывает Reset(CreateOperatorParams)
```

<a id="sym-658261"></a>

## HarmonixMetasound::FFFTAnalyzerOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FFTAnalyzerNode.cpp, строка 80 · function

```
const FVertexInterface & HarmonixMetasound::FFFTAnalyzerOperator::GetVertexInterface()
```

Границы Ctags · строки 80–107

```
82 Объявляет — auto InitVertexInterface = []() -> FVertexInterface { using namespace AudioAnalysis::FFTAnalyzer::PinNames; const FHarmonixFFTAnalyzerSettings DefaultSettings; FInputVertexInterface InputInterface; InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true)); InputInterface.Add(TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Audio))); InputInterface.Add(TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::FFTSize), DefaultSettings.FFTSize)); InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MinFrequencyHz), DefaultSettings.MinFrequencyHz)); InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MaxFrequencyHz), DefaultSettings.MaxFrequencyHz)); InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MelScaleBinning), DefaultSettings.MelScaleBinning)); InputInterface.Add(TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::NumResultBins), DefaultSettings.NumResultBins)); InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::RiseMs), DefaultSettings.OutputSettings.RiseMs)); InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::FallMs), DefaultSettings.OutputSettings.FallMs)); FOutputVertexInterface OutputInterface; OutputInterface.Add(TOutputDataVertex<FHarmonixFFTAnalyzerResults>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::Results))); return { InputInterface, OutputInterface }; };
105 Объявляет — static const FVertexInterface Interface = InitVertexInterface();
106 Возвращает Interface
```

<a id="sym-658262"></a>

## HarmonixMetasound::FFFTAnalyzerOperator::GetVertexInterface::__anon01e5f6d70102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FFTAnalyzerNode.cpp, строка 83 · function

```
FVertexInterface HarmonixMetasound::FFFTAnalyzerOperator::GetVertexInterface::__anon01e5f6d70102()
```

Лямбда AST · строки 83–103

```
82 Захват лямбды — []
84 Объявляет — using namespace AudioAnalysis::FFTAnalyzer::PinNames;
85 Объявляет — const FHarmonixFFTAnalyzerSettings DefaultSettings;
87 Объявляет — FInputVertexInterface InputInterface;
89 Вызывает InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true))
90 Вызывает InputInterface.Add(TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Audio)))
91 Вызывает InputInterface.Add(TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::FFTSize), DefaultSettings.FFTSize))
92 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MinFrequencyHz), DefaultSettings.MinFrequencyHz))
93 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MaxFrequencyHz), DefaultSettings.MaxFrequencyHz))
94 Вызывает InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MelScaleBinning), DefaultSettings.MelScaleBinning))
95 Вызывает InputInterface.Add(TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::NumResultBins), DefaultSettings.NumResultBins))
96 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::RiseMs), DefaultSettings.OutputSettings.RiseMs))
97 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::FallMs), DefaultSettings.OutputSettings.FallMs))
99 Объявляет — FOutputVertexInterface OutputInterface;
100 Вызывает OutputInterface.Add(TOutputDataVertex<FHarmonixFFTAnalyzerResults>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::Results)))
102 Возвращает { InputInterface, OutputInterface }
```

<a id="sym-658263"></a>

## HarmonixMetasound::FFFTAnalyzerOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FFTAnalyzerNode.cpp, строка 109 · function

```
const FNodeClassMetadata & HarmonixMetasound::FFFTAnalyzerOperator::GetNodeInfo()
```

Границы Ctags · строки 109–129

```
111 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { HarmonixNodeNamespace, TEXT("FFT Analyzer"), TEXT("") }; Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("FFTAnalyzer_DisplayName", "FFT Analyzer"); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, MetasoundNodeCategories::Analysis }; Info.Description = METASOUND_LOCTEXT("FFTAnalyzer_Description", "Fast Fourier Transform Analysis."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); return Info; };
126 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
128 Возвращает Info
```

<a id="sym-658264"></a>

## HarmonixMetasound::FFFTAnalyzerOperator::GetNodeInfo::__anon01e5f6d70202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FFTAnalyzerNode.cpp, строка 112 · function

```
FNodeClassMetadata HarmonixMetasound::FFFTAnalyzerOperator::GetNodeInfo::__anon01e5f6d70202()
```

Лямбда AST · строки 112–124

```
111 Захват лямбды — []
113 Объявляет — FNodeClassMetadata Info;
114 Записывает в Info.ClassName значение { HarmonixNodeNamespace, TEXT("FFT Analyzer"), TEXT("") }
115 Записывает в Info.MajorVersion значение 0
116 Записывает в Info.MinorVersion значение 1
117 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("FFTAnalyzer_DisplayName", "FFT Analyzer")
118 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, MetasoundNodeCategories::Analysis }
119 Записывает в Info.Description значение METASOUND_LOCTEXT("FFTAnalyzer_Description", "Fast Fourier Transform Analysis.")
120 Записывает в Info.Author значение PluginAuthor
121 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
122 Записывает в Info.DefaultInterface значение GetVertexInterface()
123 Возвращает Info
```

<a id="sym-658265"></a>

## HarmonixMetasound::FFFTAnalyzerOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FFTAnalyzerNode.cpp, строка 131 · function

```
TUniquePtr<IOperator> HarmonixMetasound::FFFTAnalyzerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 131–160

```
133 Объявляет — using namespace AudioAnalysis::FFTAnalyzer::PinNames;
135 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
137 Объявляет — FInputs Inputs { InputData.GetOrCreateDefaultDataReadReference<bool>( Inputs::EnableName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>( METASOUND_GET_PARAM_NAME(Inputs::Audio), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<int32>( METASOUND_GET_PARAM_NAME(Inputs::FFTSize), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( METASOUND_GET_PARAM_NAME(Inputs::MinFrequencyHz), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( METASOUND_GET_PARAM_NAME(Inputs::MaxFrequencyHz), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<bool>( METASOUND_GET_PARAM_NAME(Inputs::MelScaleBinning), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<int32>( METASOUND_GET_PARAM_NAME(Inputs::NumResultBins), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( METASOUND_GET_PARAM_NAME(Inputs::RiseMs), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( METASOUND_GET_PARAM_NAME(Inputs::FallMs), InParams.OperatorSettings) };
159 Возвращает MakeUnique<FFFTAnalyzerOperator>(InParams, MoveTemp(Inputs))
```

<a id="sym-658266"></a>

## HarmonixMetasound::FFFTAnalyzerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FFTAnalyzerNode.cpp, строка 162 · function

```
void HarmonixMetasound::FFFTAnalyzerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 162–174

```
164 Объявляет — using namespace AudioAnalysis::FFTAnalyzer::PinNames;
165 Вызывает InVertexData.BindReadVertex(Inputs::EnableName, Inputs.Enable)
166 Вызывает InVertexData.BindReadVertex(Inputs::AudioName, Inputs.Audio)
167 Вызывает InVertexData.BindReadVertex(Inputs::FFTSizeName, Inputs.FFTSize)
168 Вызывает InVertexData.BindReadVertex(Inputs::MinFrequencyHzName, Inputs.MinFrequencyHz)
169 Вызывает InVertexData.BindReadVertex(Inputs::MaxFrequencyHzName, Inputs.MaxFrequencyHz)
170 Вызывает InVertexData.BindReadVertex(Inputs::MelScaleBinningName, Inputs.MelScaleBinning)
171 Вызывает InVertexData.BindReadVertex(Inputs::NumResultBinsName, Inputs.NumResultBins)
172 Вызывает InVertexData.BindReadVertex(Inputs::RiseMsName, Inputs.RiseMs)
173 Вызывает InVertexData.BindReadVertex(Inputs::FallMsName, Inputs.FallMs)
```

<a id="sym-658267"></a>

## HarmonixMetasound::FFFTAnalyzerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FFTAnalyzerNode.cpp, строка 176 · function

```
void HarmonixMetasound::FFFTAnalyzerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 176–180

```
178 Объявляет — using namespace AudioAnalysis::FFTAnalyzer::PinNames;
179 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::Results), ResultsOut)
```

<a id="sym-658268"></a>

## HarmonixMetasound::FFFTAnalyzerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FFTAnalyzerNode.cpp, строка 182 · function

```
void HarmonixMetasound::FFFTAnalyzerOperator::Reset(const FResetParams & Params)
```

AST · строки 182–190

```
184 Записывает в SampleRate значение Params.OperatorSettings.GetSampleRate()
185 Записывает в FramesPerBlock значение Params.OperatorSettings.GetNumFramesPerBlock()
187 Вызывает FFTAnalyzer.Reset()
189 Вызывает ResultsOut->Spectrum.Reset()
```

<a id="sym-658269"></a>

## HarmonixMetasound::FFFTAnalyzerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FFTAnalyzerNode.cpp, строка 192 · function

```
void HarmonixMetasound::FFFTAnalyzerOperator::Execute()
```

AST · строки 192–207

```
194 Если (!*Inputs.Enable)
197   Если (ResultsOut->Spectrum.Num() > 0)
199     Вызывает ResultsOut->Spectrum.Reset()
202   Завершает вызов без значения
205 Вызывает RefreshParams()
206 Вызывает FFTAnalyzer.Process(*Inputs.Audio, *ResultsOut)
```

<a id="sym-658270"></a>

## HarmonixMetasound::FFFTAnalyzerOperator::RefreshParams

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FFTAnalyzerNode.cpp, строка 210 · function

```
void HarmonixMetasound::FFFTAnalyzerOperator::RefreshParams()
```

AST · строки 210–254

```
212 Объявляет — bool SomethingChanged = false;
214 Если (FFTSettings.FFTSize != *Inputs.FFTSize)
216   Записывает в FFTSettings.FFTSize значение *Inputs.FFTSize
217   Записывает в SomethingChanged значение true
219 Если (FFTSettings.MinFrequencyHz != *Inputs.MinFrequencyHz)
221   Записывает в FFTSettings.MinFrequencyHz значение *Inputs.MinFrequencyHz
222   Записывает в SomethingChanged значение true
224 Если (FFTSettings.MaxFrequencyHz != *Inputs.MaxFrequencyHz)
226   Записывает в FFTSettings.MaxFrequencyHz значение *Inputs.MaxFrequencyHz
227   Записывает в SomethingChanged значение true
229 Если (FFTSettings.MelScaleBinning != *Inputs.MelScaleBinning)
231   Записывает в FFTSettings.MelScaleBinning значение *Inputs.MelScaleBinning
232   Записывает в SomethingChanged значение true
234 Если (FFTSettings.NumResultBins != *Inputs.NumResultBins)
236   Записывает в FFTSettings.NumResultBins значение *Inputs.NumResultBins
237   Записывает в SomethingChanged значение true
239 Если (FFTSettings.OutputSettings.RiseMs != *Inputs.RiseMs)
241   Записывает в FFTSettings.OutputSettings.RiseMs значение *Inputs.RiseMs
242   Записывает в SomethingChanged значение true
244 Если (FFTSettings.OutputSettings.FallMs != *Inputs.FallMs)
246   Записывает в FFTSettings.OutputSettings.FallMs значение *Inputs.FallMs
247   Записывает в SomethingChanged значение true
250 Если (SomethingChanged)
252   Вызывает FFTAnalyzer.SetSettings(FFTSettings)
```

<a id="sym-658271"></a>

## HarmonixMetasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FFTAnalyzerNode.cpp, строка 269 · prototype

```
HarmonixMetasound::METASOUND_REGISTER_NODE(FFFTAnalyzerNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-658272"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFusionSamplerPlayer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-658273"></a>

## HarmonixMetasound::FFusionSamplerOperatorBase::FConstructionArgs::FConstructionArgs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 82 · function

```
HarmonixMetasound::FFusionSamplerOperatorBase::FConstructionArgs::FConstructionArgs(const FBuildOperatorParams & InParams,EAudioBufferChannelLayout OutputChannelLayout)
```

AST · строки 82–101

```
83 Инициализирует — : Params(InParams) , InSettings(& InParams.OperatorSettings) , InEnabled(InParams.InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(CommonPinNames::Inputs::Enable), InParams.OperatorSettings)) , InMidiStream(InParams.InputData.GetOrCreateDefaultDataReadReference<FMidiStream>(METASOUND_GET_PARAM_NAME(CommonPinNames::Inputs::MidiStream), InParams.OperatorSettings)) , InTrackNumber(InParams.InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(FusionSamplerNodePinNames::MidiTrackNumber), InParams.OperatorSettings)) , InTransposition(InParams.InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(CommonPinNames::Inputs::Transposition), InParams.OperatorSettings)) , InLfo0RateOverride(InParams.InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(FusionSamplerNodePinNames::Lfo0FrequencyOverride), InParams.OperatorSettings)) , InLfo0DepthOverride(InParams.InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(FusionSamplerNodePinNames::Lfo0DepthOverride), InParams.OperatorSettings)) , InLfo1RateOverride(InParams.InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(FusionSamplerNodePinNames::Lfo1FrequencyOverride), InParams.OperatorSettings)) , InLfo1DepthOverride(InParams.InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(FusionSamplerNodePinNames::Lfo1DepthOverride), InParams.OperatorSettings)) , InFineTuneCents(InParams.InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(FusionSamplerNodePinNames::FineTuneCents), InParams.OperatorSettings)) , InPatch(InParams.InputData.GetOrCreateDefaultDataReadReference<FFusionPatchAsset>(METASOUND_GET_PARAM_NAME(CommonPinNames::Inputs::SynthPatch), InParams.OperatorSettings)) , InClockSpeedToPitch(InParams.InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(CommonPinNames::Inputs::ClockSpeedToPitch), InParams.OperatorSettings)) , InMTRenderingEnable(InParams.InputData.GetOrCreateDefaultValue<bool>(METASOUND_GET_PARAM_NAME(FusionSamplerNodePinNames::EnableMTFusion), InParams.OperatorSettings)) , InVoicePoolName(InParams.InputData.GetOrCreateDefaultValue<FString>(METASOUND_GET_PARAM_NAME(FusionSamplerNodePinNames::VoicePoolName), InParams.OperatorSettings)) , InUsePitchShifters(InParams.InputData.GetOrCreateDefaultValue<bool>(METASOUND_GET_PARAM_NAME(FusionSamplerNodePinNames::UsePitchShifters), InParams.OperatorSettings)) , InOutputChannelLayout(OutputChannelLayout)
100 Пустое тело функции.
```

<a id="sym-658274"></a>

## HarmonixMetasound::FFusionSamplerOperatorBase::GetInputVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 104 · function

```
const FInputVertexInterface & HarmonixMetasound::FFusionSamplerOperatorBase::GetInputVertexInterface()
```

Границы Ctags · строки 104–126

```
106 Объявляет — using namespace CommonPinNames;
108 Объявляет — static const FInputVertexInterface InputInterface = FInputVertexInterface( TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiStream)), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(FusionSamplerNodePinNames::MidiTrackNumber), 1), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Transposition), 0), TInputDataVertex<FFusionPatchAsset>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::SynthPatch)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(FusionSamplerNodePinNames::Lfo0FrequencyOverride), 0.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(FusionSamplerNodePinNames::Lfo0DepthOverride), -1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(FusionSamplerNodePinNames::Lfo1FrequencyOverride), 0.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(FusionSamplerNodePinNames::Lfo1DepthOverride), -1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(FusionSamplerNodePinNames::FineTuneCents), -1200.0f), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::ClockSpeedToPitch), true), TInputConstructorVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(FusionSamplerNodePinNames::EnableMTFusion), false), TInputConstructorVertex<FString>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(FusionSamplerNodePinNames::VoicePoolName), FString(TEXT(""))), TInputConstructorVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(FusionSamplerNodePinNames::UsePitchShifters), false) );
125 Возвращает InputInterface
```

<a id="sym-658275"></a>

## HarmonixMetasound::FFusionSamplerOperatorBase::FFusionSamplerOperatorBase

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 128 · function

```
HarmonixMetasound::FFusionSamplerOperatorBase::FFusionSamplerOperatorBase(const FConstructionArgs & Args)
```

AST · строки 128–150

```
129 Инициализирует — : FFusionSampler(Args.Params.OperatorSettings.GetSampleRate(), Args.InUsePitchShifters) , SyncLinkOutPin(FFusionSyncLinkWriteRef::CreateNew()) , EnableInPin(Args.InEnabled) , MidiStreamInPin(Args.InMidiStream) , TrackNumberInPin(Args.InTrackNumber) , TranspositionInPin(Args.InTransposition) , Lfo0RateInPin(Args.InLfo0RateOverride) , Lfo0DepthInPin(Args.InLfo0DepthOverride) , Lfo1RateInPin(Args.InLfo1RateOverride) , Lfo1DepthInPin(Args.InLfo1DepthOverride) , FineTuneCentsInPin(Args.InFineTuneCents) , PatchInPin(Args.InPatch) , ClockSpeedAffectsPitchInPin(Args.InClockSpeedToPitch) , EnableMTRenderingInPin(Args.InMTRenderingEnable) , VoicePoolName(Args.InVoicePoolName) , UsePitchShifters(Args.InUsePitchShifters) , CostReporter(Args.Params.GraphRenderCost ? Args.Params.GraphRenderCost->AddNode(Args.Params.Node.GetInstanceID(), Args.Params.Environment) : FNodeRenderCost{}) , OutputChannelLayout(Args.InOutputChannelLayout)
148 Вызывает Reset(Args.Params)
149 Вызывает Init()
```

<a id="sym-658276"></a>

## HarmonixMetasound::FFusionSamplerOperatorBase::~FFusionSamplerOperatorBase

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 152 · function

```
HarmonixMetasound::FFusionSamplerOperatorBase::~FFusionSamplerOperatorBase()
```

Передаёт управление SyncLinkOutPin->Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает SyncLinkOutPin->Reset()
```

<a id="sym-658277"></a>

## HarmonixMetasound::FFusionSamplerOperatorBase::Init

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 157 · function

```
void HarmonixMetasound::FFusionSamplerOperatorBase::Init()
```

AST · строки 157–162

```
159 Вызывает SetTicksPerQuarterNote(MidiStreamInPin->GetTicksPerQuarterNote())
160 Вызывает SetPatchAndOverrides(PatchInPin->GetRenderable())
161 Вызывает SetRawTransposition(*TranspositionInPin)
```

<a id="sym-658278"></a>

## HarmonixMetasound::FFusionSamplerOperatorBase::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 164 · function

```
void HarmonixMetasound::FFusionSamplerOperatorBase::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 164–182

```
166 Объявляет — using namespace CommonPinNames;
167 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Enable), EnableInPin)
168 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::MidiStream), MidiStreamInPin)
169 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(FusionSamplerNodePinNames::MidiTrackNumber), TrackNumberInPin)
170 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Transposition), TranspositionInPin)
171 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(FusionSamplerNodePinNames::Lfo0FrequencyOverride), Lfo0RateInPin)
172 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(FusionSamplerNodePinNames::Lfo0DepthOverride), Lfo0DepthInPin)
173 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(FusionSamplerNodePinNames::Lfo1FrequencyOverride), Lfo1RateInPin)
174 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(FusionSamplerNodePinNames::Lfo1DepthOverride), Lfo1DepthInPin)
175 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(FusionSamplerNodePinNames::FineTuneCents), FineTuneCentsInPin)
176 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::SynthPatch), PatchInPin)
177 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::ClockSpeedToPitch), ClockSpeedAffectsPitchInPin)
178 Вызывает InVertexData.SetValue(METASOUND_GET_PARAM_NAME(FusionSamplerNodePinNames::EnableMTFusion), EnableMTRenderingInPin)
179 Вызывает InVertexData.SetValue(METASOUND_GET_PARAM_NAME(FusionSamplerNodePinNames::VoicePoolName), VoicePoolName)
180 Вызывает InVertexData.SetValue(METASOUND_GET_PARAM_NAME(FusionSamplerNodePinNames::UsePitchShifters), UsePitchShifters)
181 Вызывает Init()
```

<a id="sym-658279"></a>

## HarmonixMetasound::FFusionSamplerOperatorBase::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 184 · function

```
void HarmonixMetasound::FFusionSamplerOperatorBase::Reset(const FResetParams & Params)
```

AST · строки 184–196

```
186 Вызывает SyncLinkOutPin->Reset()
188 Вызывает Prepare(Params.OperatorSettings.GetSampleRate(), OutputChannelLayout, AudioRendering::kFramesPerRenderBuffer, true)
189 Вызывает BusBuffer.SetNumValidFrames(0)
190 Вызывает ResidualBuffer.SetNumValidFrames(0)
191 Записывает в FramesPerBlock значение Params.OperatorSettings.GetNumFramesPerBlock()
192 Вызывает ResetInstrumentState()
193 Вызывает SetSampleRate(Params.OperatorSettings.GetSampleRate())
195 Вызывает SetVoicePool(FFusionVoicePool::GetNamedPool(FName(VoicePoolName), Params.OperatorSettings.GetSampleRate()), false)
```

<a id="sym-658280"></a>

## HarmonixMetasound::FFusionSamplerOperatorBase::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 198 · prototype

```
void HarmonixMetasound::FFusionSamplerOperatorBase::Execute()
```

Реализация для этой записи пока не установлена.

<a id="sym-658281"></a>

## HarmonixMetasound::FFusionSamplerOperatorBase::DoRender

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 199 · prototype

```
void HarmonixMetasound::FFusionSamplerOperatorBase::DoRender()
```

[Разбор связанной реализации](symbols-0659.md#sym-658313)

<a id="sym-658282"></a>

## HarmonixMetasound::FFusionSamplerOperatorBase::PostExecute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 200 · prototype

```
void HarmonixMetasound::FFusionSamplerOperatorBase::PostExecute()
```

[Разбор связанной реализации](symbols-0659.md#sym-658314)

<a id="sym-658283"></a>

## HarmonixMetasound::FFusionSamplerOperatorBase::ResetInternal

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 203 · prototype

```
void HarmonixMetasound::FFusionSamplerOperatorBase::ResetInternal(const FResetParams & Params)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-658284"></a>

## HarmonixMetasound::FFusionSamplerOperatorBase::ZeroOutput

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 204 · prototype

```
void HarmonixMetasound::FFusionSamplerOperatorBase::ZeroOutput()
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-658285"></a>

## HarmonixMetasound::FFusionSamplerOperatorBase::CopyFramesToOutput

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 205 · prototype

```
int32 HarmonixMetasound::FFusionSamplerOperatorBase::CopyFramesToOutput(int32 OutputOffset,const TAudioBuffer<float> & InputBuffer,int32 NumFrames)
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-658286"></a>

## HarmonixMetasound::FFusionSamplerOperatorBase::SetupOutputAlias

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 206 · prototype

```
void HarmonixMetasound::FFusionSamplerOperatorBase::SetupOutputAlias(TAudioBuffer<float> & AliasBuffer,int32 Offset)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-658287"></a>

## HarmonixMetasound::FFusionSamplerOperatorBase::SetPatchAndOverrides

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 244 · function

```
void HarmonixMetasound::FFusionSamplerOperatorBase::SetPatchAndOverrides(FFusionPatchDataProxy::NodePtr NewPatch)
```

AST · строки 244–254

```
246 Вызывает KillAllVoices()
247 Вызывает ResetInstrumentState()
248 Вызывает ResetPatchRelatedState()
250 Вызывает SetPatch(NewPatch)
251 Записывает в FusionPatchDataPtr значение NewPatch
253 Вызывает UpdatePatchOverrides()
```

<a id="sym-658288"></a>

## HarmonixMetasound::FFusionSamplerOperatorBase::UpdatePatchOverrides

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 256 · function

```
void HarmonixMetasound::FFusionSamplerOperatorBase::UpdatePatchOverrides()
```

AST · строки 256–305

```
258 Операция — static_assert(FFusionPatchSettings::kNumLfos == 2);
260 Объявляет — using namespace Harmonix::Midi::Constants;
262 Если (*Lfo0RateInPin > 0.0f)
264   Вызывает SetController(EControllerID::LFO0Frequency, *Lfo0RateInPin)
266 Иначе
266   Если (FusionPatchDataPtr)
268     Вызывает SetController(EControllerID::LFO0Frequency, FusionPatchDataPtr->GetSettings().Lfo[0].Freq)
270 Если (*Lfo0DepthInPin >= 0.0f)
272   Вызывает SetController(EControllerID::LFO0Depth, *Lfo0DepthInPin)
274 Иначе
274   Если (FusionPatchDataPtr)
276     Вызывает SetController(EControllerID::LFO0Depth, FusionPatchDataPtr->GetSettings().Lfo[0].Depth)
278 Если (*Lfo1RateInPin > 0.0f)
280   Вызывает SetController(EControllerID::LFO1Frequency, *Lfo1RateInPin)
282 Иначе
282   Если (FusionPatchDataPtr)
284     Вызывает SetController(EControllerID::LFO1Frequency, FusionPatchDataPtr->GetSettings().Lfo[1].Freq)
286 Если (*Lfo1DepthInPin >= 0.0f)
288   Вызывает SetController(EControllerID::LFO1Depth, *Lfo1DepthInPin)
290 Иначе
290   Если (FusionPatchDataPtr)
292     Вызывает SetController(EControllerID::LFO1Depth, FusionPatchDataPtr->GetSettings().Lfo[1].Depth)
295 Объявляет — float FineTuneCentsTotal = 0;
296 Если (*FineTuneCentsInPin > -1200.0f && *FineTuneCentsInPin < 1200.0f)
298   Обновляет FineTuneCentsTotal операцией += с *FineTuneCentsInPin
300 Если (FusionPatchDataPtr)
302   Обновляет FineTuneCentsTotal операцией += с FusionPatchDataPtr->GetSettings().FineTuneCents
304 Вызывает SetFineTuneCents(FineTuneCentsTotal)
```

<a id="sym-658289"></a>

## HarmonixMetasound::FFusionSamplerOperatorBase::CheckForUpdatedFusionPatchData

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 307 · function

```
void HarmonixMetasound::FFusionSamplerOperatorBase::CheckForUpdatedFusionPatchData()
```

AST · строки 307–332

```
309 Объявляет — using namespace Harmonix;
311 Объявляет — FFusionPatchDataProxy::NodePtr Tester = PatchInPin->GetRenderable();
312 Если (Tester != FusionPatchDataPtr)
314   Вызывает SetPatchAndOverrides(Tester)
315   Завершает вызов без значения
319 Если (FusionPatchDataPtr)
325   Объявляет — TRefCountedAudioRenderableWithQueuedChanges<FFusionPatchData>* PatchData = FusionPatchDataPtr;
326   Если (PatchData->HasUpdate())
328     Вызывает UE_LOGF(LogFusionSamplerPlayer, Log, "Has update, resetting fusion patch data.")
329     Вызывает SetPatchAndOverrides(PatchData->GetUpdate())
```

<a id="sym-658290"></a>

## HarmonixMetasound::FFusionSamplerOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 344 · function

```
const FNodeClassMetadata & HarmonixMetasound::FFusionSamplerOperator::GetNodeInfo()
```

Границы Ctags · строки 344–364

```
346 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { HarmonixNodeNamespace, GetMetasoundClassName(), TEXT("") }; Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = GetDisplayName(); Info.Description = METASOUND_LOCTEXT("FusionSamplerNode_Description", "Renders incoming MIDI stream using the Fusion Sampler configured with the specified patch."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Generators }; return Info; };
361 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
363 Возвращает Info
```

<a id="sym-658291"></a>

## HarmonixMetasound::FFusionSamplerOperator::GetNodeInfo::__anonbcd815b90102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 347 · function

```
FNodeClassMetadata HarmonixMetasound::FFusionSamplerOperator::GetNodeInfo::__anonbcd815b90102()
```

Лямбда AST · строки 347–359

```
346 Захват лямбды — []
348 Объявляет — FNodeClassMetadata Info;
349 Записывает в Info.ClassName значение { HarmonixNodeNamespace, GetMetasoundClassName(), TEXT("") }
350 Записывает в Info.MajorVersion значение 0
351 Записывает в Info.MinorVersion значение 1
352 Записывает в Info.DisplayName значение GetDisplayName()
353 Записывает в Info.Description значение METASOUND_LOCTEXT("FusionSamplerNode_Description", "Renders incoming MIDI stream using the Fusion Sampler configured with the specified patch.")
354 Записывает в Info.Author значение PluginAuthor
355 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
356 Записывает в Info.DefaultInterface значение GetVertexInterface()
357 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Generators }
358 Возвращает Info
```

<a id="sym-658292"></a>

## HarmonixMetasound::FFusionSamplerOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 366 · prototype

```
const FVertexInterface & HarmonixMetasound::FFusionSamplerOperator::GetVertexInterface()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0659.md#sym-658302) · [вариант 2](symbols-0659.md#sym-658306)

<a id="sym-658293"></a>

## HarmonixMetasound::FFusionSamplerOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 368 · function

```
TUniquePtr<IOperator> HarmonixMetasound::FFusionSamplerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 368–384

```
370 Объявляет — EAudioBufferChannelLayout OutputChannelLayout = EAudioBufferChannelLayout::Raw;
371 Если (NUM_CHANNELS == 1)
373   Записывает в OutputChannelLayout значение EAudioBufferChannelLayout::Mono
375 Если (NUM_CHANNELS == 2)
377   Записывает в OutputChannelLayout значение EAudioBufferChannelLayout::Stereo
379 Вызывает check (OutputChannelLayout != EAudioBufferChannelLayout::Raw)
381 Объявляет — const TNodeFacade<FFusionSamplerOperator<NUM_CHANNELS>>& PlayerNode = static_cast<const TNodeFacade<FFusionSamplerOperator<NUM_CHANNELS>>&>(InParams.Node);
382 Объявляет — FFusionSamplerOperatorBase::FConstructionArgs ConstructionArgs(InParams, OutputChannelLayout);
383 Возвращает MakeUnique<FFusionSamplerOperator<NUM_CHANNELS>>(ConstructionArgs)
```

<a id="sym-658294"></a>

## HarmonixMetasound::FFusionSamplerOperator::FFusionSamplerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 386 · function

```
HarmonixMetasound::FFusionSamplerOperator::FFusionSamplerOperator(const FFusionSamplerOperatorBase::FConstructionArgs & Args)
```

AST · строки 386–393

```
387 Инициализирует — : FFusionSamplerOperatorBase(Args)
389 Цикл — for (int32 i = 0; i < NUM_CHANNELS; ++i)
391   Вызывает AudioOuts.Add(FAudioBufferWriteRef::CreateNew(*Args.InSettings))
```

<a id="sym-658295"></a>

## HarmonixMetasound::FFusionSamplerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 395 · prototype

```
void HarmonixMetasound::FFusionSamplerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0659.md#sym-658305) · [вариант 2](symbols-0659.md#sym-658309)

<a id="sym-658296"></a>

## HarmonixMetasound::FFusionSamplerOperator::ResetInternal

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 398 · function

```
void HarmonixMetasound::FFusionSamplerOperator::ResetInternal(const FResetParams & Params)
```

Передаёт управление ZeroOutput без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 398–401

```
400 Вызывает ZeroOutput()
```

<a id="sym-658297"></a>

## HarmonixMetasound::FFusionSamplerOperator::ZeroOutput

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 403 · function

```
void HarmonixMetasound::FFusionSamplerOperator::ZeroOutput()
```

AST · строки 403–409

```
405 Цикл — for (int32 i = 0; i < NUM_CHANNELS; ++i)
407   Вызывает AudioOuts[i]->Zero()
```

<a id="sym-658298"></a>

## HarmonixMetasound::FFusionSamplerOperator::CopyFramesToOutput

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 411 · function

```
int32 HarmonixMetasound::FFusionSamplerOperator::CopyFramesToOutput(int32 OutputOffset,const TAudioBuffer<float> & InputBuffer,int32 NumFrames)
```

AST · строки 411–422

```
413 Объявляет — int32 CopyFrames = FMath::Min(InputBuffer.GetNumValidFrames(), NumFrames);
414 Объявляет — int32 CopySizeBytes = sizeof(float) * CopyFrames;
415 Цикл — for (int32 i = 0; i < NUM_CHANNELS; ++i)
417   Вызывает check(CopyFrames <= AudioOuts[i]->Num() - OutputOffset)
418   Объявляет — const float* SourceSamples = InputBuffer.GetRawChannelData(i);
419   Вызывает FMemory::Memcpy(AudioOuts[i]->GetData() + OutputOffset, SourceSamples, CopySizeBytes)
421 Возвращает CopyFrames
```

<a id="sym-658299"></a>

## HarmonixMetasound::FFusionSamplerOperator::SetupOutputAlias

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 424 · function

```
void HarmonixMetasound::FFusionSamplerOperator::SetupOutputAlias(TAudioBuffer<float> & AliasBuffer,int32 Offset)
```

AST · строки 424–432

```
426 Объявляет — float* ChannelDataPtrs[NUM_CHANNELS];
427 Цикл — for (int32 i = 0; i < NUM_CHANNELS; ++i)
429   Записывает в ChannelDataPtrs[i] значение AudioOuts[i]->GetData() + Offset
431 Вызывает AliasBuffer.AliasChannelDataPointers(FAudioBufferConfig(NUM_CHANNELS, AudioRendering::kFramesPerRenderBuffer), ChannelDataPtrs)
```

<a id="sym-658300"></a>

## HarmonixMetasound::FFusionSamplerOperator::GetMetasoundClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 438 · prototype

```
const FName & HarmonixMetasound::FFusionSamplerOperator::GetMetasoundClassName()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0659.md#sym-658303) · [вариант 2](symbols-0659.md#sym-658307)

<a id="sym-658301"></a>

## HarmonixMetasound::FFusionSamplerOperator::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 439 · prototype

```
const FText & HarmonixMetasound::FFusionSamplerOperator::GetDisplayName()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0659.md#sym-658304) · [вариант 2](symbols-0659.md#sym-658308)

<a id="sym-658302"></a>

## HarmonixMetasound::FFusionSamplerOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 448 · function

```
const FVertexInterface & HarmonixMetasound::FFusionSamplerOperator::GetVertexInterface()
```

Границы Ctags · строки 448–459

```
450 Объявляет — using namespace CommonPinNames;
451 Объявляет — static const FVertexInterface Interface( FFusionSamplerOperatorBase::GetInputVertexInterface(), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::AudioMono)), TOutputDataVertex<FFusionSyncLink>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(FusionSamplerNodePinNames::RenderSync)) ) );
458 Возвращает Interface
```

<a id="sym-658303"></a>

## HarmonixMetasound::FFusionSamplerOperator::GetMetasoundClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 462 · function

```
const FName & HarmonixMetasound::FFusionSamplerOperator::GetMetasoundClassName()
```

Границы Ctags · строки 462–466

```
464 Объявляет — static const FName MyName(TEXT("FusionSampler"));
465 Возвращает MyName
```

<a id="sym-658304"></a>

## HarmonixMetasound::FFusionSamplerOperator::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 468 · function

```
const FText & HarmonixMetasound::FFusionSamplerOperator::GetDisplayName()
```

Границы Ctags · строки 468–472

```
470 Объявляет — static const FText MyText(METASOUND_LOCTEXT("FusionSamplerNode_DisplayName", "Fusion Sampler"));
471 Возвращает MyText
```

<a id="sym-658305"></a>

## HarmonixMetasound::FFusionSamplerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 474 · function

```
void HarmonixMetasound::FFusionSamplerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 474–479

```
476 Объявляет — using namespace CommonPinNames;
477 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::AudioMono), AudioOuts[0])
478 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(FusionSamplerNodePinNames::RenderSync), SyncLinkOutPin)
```

<a id="sym-658306"></a>

## HarmonixMetasound::FFusionSamplerOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 487 · function

```
const FVertexInterface & HarmonixMetasound::FFusionSamplerOperator::GetVertexInterface()
```

Границы Ctags · строки 487–499

```
489 Объявляет — using namespace CommonPinNames;
490 Объявляет — static const FVertexInterface Interface( FFusionSamplerOperatorBase::GetInputVertexInterface(), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::AudioLeft)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::AudioRight)), TOutputDataVertex<FFusionSyncLink>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(FusionSamplerNodePinNames::RenderSync)) ) );
498 Возвращает Interface
```

<a id="sym-658307"></a>

## HarmonixMetasound::FFusionSamplerOperator::GetMetasoundClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 501 · function

```
const FName & HarmonixMetasound::FFusionSamplerOperator::GetMetasoundClassName()
```

Границы Ctags · строки 501–505

```
503 Объявляет — static const FName MyName(TEXT("FusionSamplerStereo"));
504 Возвращает MyName
```

<a id="sym-658308"></a>

## HarmonixMetasound::FFusionSamplerOperator::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 507 · function

```
const FText & HarmonixMetasound::FFusionSamplerOperator::GetDisplayName()
```

Границы Ctags · строки 507–511

```
509 Объявляет — static const FText MyText(METASOUND_LOCTEXT("FusionSamplerNodeStereo_DisplayName", "Fusion Sampler Stereo"));
510 Возвращает MyText
```

<a id="sym-658309"></a>

## HarmonixMetasound::FFusionSamplerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 513 · function

```
void HarmonixMetasound::FFusionSamplerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 513–519

```
515 Объявляет — using namespace CommonPinNames;
516 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::AudioLeft), AudioOuts[0])
517 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::AudioRight), AudioOuts[1])
518 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(FusionSamplerNodePinNames::RenderSync), SyncLinkOutPin)
```

<a id="sym-658310"></a>

## HarmonixMetasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 531 · function

```
FFusionSamplerNodeMono HarmonixMetasound::METASOUND_REGISTER_NODE(FFusionSamplerNodeStereo)
```

Границы Ctags · строки 531–593

```
540 Вызывает StuckNoteGuard.UnstickNotes(*MidiStreamInPin, [this](const FMidiStreamEvent& Event) { NoteOff(Event.GetVoiceId(), Event.MidiMessage.GetStdData1(), Event.MidiMessage.GetStdChannel()); })
545 Если (EnableMTRenderingInPin)
547   Если (!SyncLinkOutPin->GetTask().IsCompleted())
549     Вызывает UE_LOGF(LogFusionSamplerPlayer, Warning, "FusionSamplerOperator is running multi-threaded, and the Execute method was called again before the last render was complete!")
551   Вызывает SyncLinkOutPin->Reset()
554 Если (!*EnableInPin)
556   Если (MadeAudioLastFrame)
558     Вызывает KillAllVoices()
559     Записывает в MadeAudioLastFrame значение false
561   Вызывает ZeroOutput()
562   Завершает вызов без значения
565 Объявляет — int32 TrackIndex = *TrackNumberInPin;
566 Если (TrackIndex != CurrentTrackNumber)
568   Вызывает AllNotesOff()
569   Записывает в CurrentTrackNumber значение TrackIndex
572 Вызывает CheckForUpdatedFusionPatchData()
573 Вызывает UpdatePatchOverrides()
575 Вызывает SetRawTransposition(*TranspositionInPin)
577 Записывает в MidiClock значение MidiStreamInPin->GetClock()
579 Если (EnableMTRenderingInPin && !bDisableMultithreadedRender)
581   Вызывает SyncLinkOutPin->KickAsyncRender([this]() { TRACE_CPUPROFILER_EVENT_SCOPE_STR("FusionAsyncRender"); DoRender(); CostReporter.SetRenderCost(GetNumVoicesInUse()); })
588 Иначе
590   Вызывает DoRender()
591   Вызывает CostReporter.SetRenderCost(GetNumVoicesInUse())
```

<a id="sym-658311"></a>

## HarmonixMetasound::METASOUND_REGISTER_NODE::__anonbcd815b90202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 541 · function

```
HarmonixMetasound::METASOUND_REGISTER_NODE::__anonbcd815b90202(const FMidiStreamEvent& Event)
```

Лямбда AST · строки 541–543

```
540 Захват лямбды — [this]
542 Вызывает NoteOff(Event.GetVoiceId(), Event.MidiMessage.GetStdData1(), Event.MidiMessage.GetStdChannel())
```

<a id="sym-658312"></a>

## HarmonixMetasound::METASOUND_REGISTER_NODE::__anonbcd815b90302

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 582 · function

```
HarmonixMetasound::METASOUND_REGISTER_NODE::__anonbcd815b90302()
```

Лямбда AST · строки 582–586

```
581 Захват лямбды — [this]
583 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FusionAsyncRender")
584 Вызывает DoRender()
585 Вызывает CostReporter.SetRenderCost(GetNumVoicesInUse())
```

<a id="sym-658313"></a>

## HarmonixMetasound::FFusionSamplerOperatorBase::DoRender

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 595 · function

```
void HarmonixMetasound::FFusionSamplerOperatorBase::DoRender()
```

AST · строки 595–719

```
597 Объявляет — int32 FramesRequired = FramesPerBlock;
598 Объявляет — int32 CurrentBlockFrameIndex = 0;
600 Записывает в MadeAudioLastFrame значение false
602 Если (ResidualBuffer.GetNumValidFrames() > 0)
605   Объявляет — int32 NumFramesCopied = CopyFramesToOutput(CurrentBlockFrameIndex, ResidualBuffer, FramesRequired);
606   Вызывает ResidualBuffer.AdvanceAliasedDataPointers(NumFramesCopied)
608   Обновляет FramesRequired операцией -= с NumFramesCopied
609   Обновляет CurrentBlockFrameIndex операцией += с NumFramesCopied
610   Записывает в MadeAudioLastFrame значение true
613 Объявляет — TAudioBuffer<float> AliasedOutputBuffer;
614 Вызывает SetupOutputAlias(AliasedOutputBuffer, CurrentBlockFrameIndex)
617 Объявляет — const TArray<FMidiStreamEvent>& MidiEvents = MidiStreamInPin->GetEventsInBlock();
618 Объявляет — auto MidiEventIterator = MidiEvents.begin();
620 Цикл с условием — while (FramesRequired > 0)
622   Цикл с условием — while (MidiEventIterator != MidiEvents.end())
624     Если ((*MidiEventIterator).BlockSampleFrameIndex <= CurrentBlockFrameIndex)
626       Объявляет — const FMidiMsg& MidiMessage = (*MidiEventIterator).MidiMessage;
627       Если (MidiMessage.IsStd() && (CurrentTrackNumber == 0 || (*MidiEventIterator).TrackIndex == CurrentTrackNumber))
633         Вызывает HandleMidiMessage( (*MidiEventIterator).GetVoiceId(), MidiMessage.GetStdStatus(), MidiMessage.GetStdData1(), MidiMessage.GetStdData2(), (*MidiEventIterator).AuthoredMidiTick, (*MidiEventIterator).CurrentMidiTick, 0.0f)
642       Иначе
642         Если (MidiMessage.IsAllNotesOff())
644           Вызывает AllNotesOff()
646         Иначе
646           Если (MidiMessage.IsAllNotesKill())
648             Вызывает KillAllVoices()
650       Операция — ++MidiEventIterator
652     Иначе
654       Выходит из ближайшего цикла или switch — break;
658   Если (MidiClock.IsValid())
660     Объявляет — const float ClockSpeed = MidiClock->GetSpeedAtBlockSampleFrame(CurrentBlockFrameIndex);
661     Вызывает SetSpeed(ClockSpeed, !(*ClockSpeedAffectsPitchInPin))
662     Объявляет — const float ClockTempo = MidiClock->GetTempoAtBlockSampleFrame(CurrentBlockFrameIndex);
663     Вызывает SetTempo(ClockTempo)
669     Объявляет — const int32 Tick = MidiClock->GetNextMidiTickToProcess();
670     Объявляет — const ISongMapEvaluator& ClocksMap = MidiClock->GetSongMapEvaluator();
671     Объявляет — const float MidiQuarterNote = (float)Tick / (float)ClocksMap.GetTicksPerQuarterNote();
672     Вызывает SetQuarterNote(MidiQuarterNote)
675   Если (FramesRequired > AudioRendering::kFramesPerRenderBuffer)
678     Вызывает Process(SliceIndex++, 0, AliasedOutputBuffer)
679     Записывает в MadeAudioLastFrame значение MadeAudioLastFrame || !AliasedOutputBuffer.GetIsSilent()
680     Вызывает AliasedOutputBuffer.IncrementChannelDataPointers(AudioRendering::kFramesPerRenderBuffer)
681     Обновляет FramesRequired операцией -= с AudioRendering::kFramesPerRenderBuffer
682     Обновляет CurrentBlockFrameIndex операцией += с AudioRendering::kFramesPerRenderBuffer
684   Иначе
687     Вызывает BusBuffer.SetNumValidFrames(AudioRendering::kFramesPerRenderBuffer)
688     Вызывает Process(SliceIndex++, 0, BusBuffer)
689     Записывает в MadeAudioLastFrame значение MadeAudioLastFrame || !BusBuffer.GetIsSilent()
691     Объявляет — int32 CopiedFrames = CopyFramesToOutput(CurrentBlockFrameIndex, BusBuffer, FramesRequired);
694     Вызывает ResidualBuffer.Alias(BusBuffer, CopiedFrames)
696     Обновляет FramesRequired операцией -= с CopiedFrames
697     Обновляет CurrentBlockFrameIndex операцией += с CopiedFrames
703 Цикл с условием — while (MidiEventIterator != MidiEvents.end())
705   Объявляет — const FMidiMsg& MidiMessage = (*MidiEventIterator).MidiMessage;
706   Если (MidiMessage.IsStd() && (CurrentTrackNumber == 0 || (*MidiEventIterator).TrackIndex == CurrentTrackNumber))
708     Вызывает HandleMidiMessage( (*MidiEventIterator).GetVoiceId(), MidiMessage.GetStdStatus(), MidiMessage.GetStdData1(), MidiMessage.GetStdData2(), (*MidiEventIterator).AuthoredMidiTick, (*MidiEventIterator).CurrentMidiTick, 0.0f)
717   Операция — ++MidiEventIterator
```

<a id="sym-658314"></a>

## HarmonixMetasound::FFusionSamplerOperatorBase::PostExecute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/FusionSamplerNode.cpp, строка 720 · function

```
void HarmonixMetasound::FFusionSamplerOperatorBase::PostExecute()
```

AST · строки 720–728

```
722 Если (EnableMTRenderingInPin)
726   Вызывает SyncLinkOutPin->PostExecute()
```

<a id="sym-658315"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMetronomeNode,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-658316"></a>

## HarmonixMetasound::Nodes::MetronomeNode::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 26 · function

```
const FNodeClassName & HarmonixMetasound::Nodes::MetronomeNode::GetClassName()
```

Границы Ctags · строки 26–30

```
28 Объявляет — static const FNodeClassName ClassName { HarmonixNodeNamespace, TEXT("Metronome"), TEXT("") };
29 Возвращает ClassName
```

<a id="sym-658317"></a>

## HarmonixMetasound::Nodes::MetronomeNode::GetCurrentMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 32 · function

```
int32 HarmonixMetasound::Nodes::MetronomeNode::GetCurrentMajorVersion()
```

AST · строки 32–35

```
34 Возвращает 0
```

<a id="sym-658318"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 47 · prototype

```
const FNodeClassMetadata & HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperator::GetNodeInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-658319"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 48 · prototype

```
const FVertexInterface & HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0659.md#sym-658333)

<a id="sym-658320"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 49 · prototype

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0659.md#sym-658334)

<a id="sym-658321"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperator::FMetronomeOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 51 · prototype

```
HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperator::FMetronomeOperator(const FBuildOperatorParams & InParams,const FMusicTransportEventStreamReadRef & InTransport,const bool InLoop,const int32 InLoopLengthBars,const FInt32ReadRef & InTimSigNumerator,const FInt32ReadRef & InTimeSigDenominator,const FFloatReadRef & InTempo,const FFloatReadRef & InSpeedMultiplier,const int32 InSeekPrerollBars)
```

[Разбор связанной реализации](symbols-0659.md#sym-658336)

<a id="sym-658322"></a>

## HarmonixMetasound::Nodes::MetronomeNode::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 63 · function

```
HarmonixMetasound::Nodes::MetronomeNode::METASOUND_REGISTER_NODE(FMetronomeNode) const
```

Границы Ctags · строки 63–86

```
67 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = GetCurrentMajorVersion(); Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("MetronomeNode_DisplayName", "Metronome MIDI Clock Generator"); Info.Description = METASOUND_LOCTEXT("MetronomeNode_Description", "Provides a MIDI clock at the specified tempo and speed."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
83 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
85 Возвращает Info
```

<a id="sym-658323"></a>

## HarmonixMetasound::Nodes::MetronomeNode::METASOUND_REGISTER_NODE::__anon95edece70102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 68 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::MetronomeNode::METASOUND_REGISTER_NODE::__anon95edece70102()
```

Лямбда AST · строки 68–81

```
67 Захват лямбды — []
69 Объявляет — FNodeClassMetadata Info;
70 Записывает в Info.ClassName значение GetClassName()
71 Записывает в Info.MajorVersion значение GetCurrentMajorVersion()
72 Записывает в Info.MinorVersion значение 1
73 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MetronomeNode_DisplayName", "Metronome MIDI Clock Generator")
74 Записывает в Info.Description значение METASOUND_LOCTEXT("MetronomeNode_Description", "Provides a MIDI clock at the specified tempo and speed.")
75 Записывает в Info.Author значение PluginAuthor
76 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
77 Записывает в Info.DefaultInterface значение GetVertexInterface()
78 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
80 Возвращает Info
```

<a id="sym-658324"></a>

## HarmonixMetasound::Nodes::MetronomeNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 90 · prototype

```
HarmonixMetasound::Nodes::MetronomeNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Transport,CommonPinNames::Inputs::Transport)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658325"></a>

## HarmonixMetasound::Nodes::MetronomeNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 91 · prototype

```
HarmonixMetasound::Nodes::MetronomeNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Loop,CommonPinNames::Inputs::Loop)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658326"></a>

## HarmonixMetasound::Nodes::MetronomeNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 92 · prototype

```
HarmonixMetasound::Nodes::MetronomeNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(LoopLengthBars,CommonPinNames::Inputs::LoopLengthBars)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658327"></a>

## HarmonixMetasound::Nodes::MetronomeNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 93 · prototype

```
HarmonixMetasound::Nodes::MetronomeNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(TimeSigNumerator,CommonPinNames::Inputs::TimeSigNumerator)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658328"></a>

## HarmonixMetasound::Nodes::MetronomeNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 94 · prototype

```
HarmonixMetasound::Nodes::MetronomeNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(TimeSigDenominator,CommonPinNames::Inputs::TimeSigDenominator)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658329"></a>

## HarmonixMetasound::Nodes::MetronomeNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 95 · prototype

```
HarmonixMetasound::Nodes::MetronomeNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Tempo,CommonPinNames::Inputs::Tempo)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658330"></a>

## HarmonixMetasound::Nodes::MetronomeNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 96 · prototype

```
HarmonixMetasound::Nodes::MetronomeNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Speed,CommonPinNames::Inputs::Speed)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658331"></a>

## HarmonixMetasound::Nodes::MetronomeNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 97 · prototype

```
HarmonixMetasound::Nodes::MetronomeNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(PrerollBars,CommonPinNames::Inputs::PrerollBars)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658332"></a>

## HarmonixMetasound::Nodes::MetronomeNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 102 · prototype

```
HarmonixMetasound::Nodes::MetronomeNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS(MidiClock,CommonPinNames::Outputs::MidiClock)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658333"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 105 · function

```
const FVertexInterface & HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperator::GetVertexInterface()
```

Границы Ctags · строки 105–124

```
107 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FMusicTransportEventStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Transport)), TInputConstructorVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Loop), false), TInputConstructorVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::LoopLengthBars), 4), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::TimeSigNumerator), 4), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::TimeSigDenominator), 4), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Tempo), 120.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Speed), 1.0f), TInputConstructorVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::PrerollBars), 8) ), FOutputVertexInterface( TOutputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::MidiClock)) ) );
123 Возвращает Interface
```

<a id="sym-658334"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 126 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 126–143

```
128 Объявляет — const FMetronomeNode& TempoClockNode = static_cast<const FMetronomeNode&>(InParams.Node);
130 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
131 Объявляет — const FOperatorSettings& Settings = InParams.OperatorSettings;
133 Объявляет — FMusicTransportEventStreamReadRef InTransport = InputData.GetOrCreateDefaultDataReadReference<FMusicTransportEventStream>(METASOUND_GET_PARAM_NAME(Inputs::Transport), Settings);
134 Объявляет — bool InLoop = InputData.GetOrCreateDefaultValue<bool>(METASOUND_GET_PARAM_NAME(Inputs::Loop), Settings);
135 Объявляет — int32 InLoopLengthBars = InputData.GetOrCreateDefaultValue<int32>(METASOUND_GET_PARAM_NAME(Inputs::LoopLengthBars), Settings);
136 Объявляет — FInt32ReadRef InTimeSigNumerator = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(Inputs::TimeSigNumerator), Settings);
137 Объявляет — FInt32ReadRef InTimeSigDenominator = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(Inputs::TimeSigDenominator), Settings);
138 Объявляет — FFloatReadRef InTempo = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(Inputs::Tempo), Settings);
139 Объявляет — FFloatReadRef InSpeed = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(Inputs::Speed), Settings);
140 Объявляет — int32 InPreRollBars = InputData.GetOrCreateDefaultValue<int32>(METASOUND_GET_PARAM_NAME(Inputs::PrerollBars), Settings);
142 Возвращает MakeUnique<FMetronomeOperator>(InParams, InTransport, InLoop, InLoopLengthBars, InTimeSigNumerator, InTimeSigDenominator, InTempo, InSpeed, InPreRollBars)
```

<a id="sym-658335"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::FMetronomeOperatorBase

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 145 · function

```
HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::FMetronomeOperatorBase(const FBuildOperatorParams & InParams,const FMusicTransportEventStreamReadRef & InTransport,const bool InLoop,const int32 InLoopLengthBars,const FInt32ReadRef & InTimSigNumerator,const FInt32ReadRef & InTimeSigDenominator,const FFloatReadRef & InTempo,const FFloatReadRef & InSpeedMultiplier,const int32 InPreRollBars)
```

AST · строки 145–173

```
154 Инициализирует — : FMusicTransportControllable(EMusicPlayerTransportState::Prepared) , TransportInPin(InTransport) , LoopInPin(InLoop) , LoopLengthBarsInPin(InLoopLengthBars) , TimeSigNumInPin(InTimSigNumerator) , TimeSigDenomInPin(InTimeSigDenominator) , TempoInPin(InTempo) , SpeedMultInPin(InSpeedMultiplier) , SeekPreRollBarsInPin(InPreRollBars) , MidiClockOutPin(FMidiClockWriteRef::CreateNew(InParams.OperatorSettings)) , MonotonicallyIncreasingClock(MakeShared<FMidiClock, ESPMode::NotThreadSafe>(InParams.OperatorSettings)) , BlockSize(InParams.OperatorSettings.GetNumFramesPerBlock()) , SampleRate(InParams.OperatorSettings.GetSampleRate())
168 Записывает в CurrentTempo значение GetInputTempoClamped()
169 Записывает в CurrentTimeSigNum значение GetInputTimeSigNumeratorClamped()
170 Записывает в CurrentTimeSigDenom значение GetInputTimeSigDenominatorClamped()
171 Вызывает Reset(InParams)
172 Вызывает Init()
```

<a id="sym-658336"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperator::FMetronomeOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 175 · function

```
HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperator::FMetronomeOperator(const FBuildOperatorParams & InParams,const FMusicTransportEventStreamReadRef & InTransport,const bool InLoop,const int32 InLoopLengthBars,const FInt32ReadRef & InTimSigNumerator,const FInt32ReadRef & InTimeSigDenominator,const FFloatReadRef & InTempo,const FFloatReadRef & InSpeedMultiplier,const int32 InSeekPrerollBars)
```

AST · строки 175–186

```
184 Инициализирует — : FMetronomeOperatorBase(InParams, InTransport, InLoop, InLoopLengthBars, InTimSigNumerator, InTimeSigDenominator, InTempo, InSpeedMultiplier, InSeekPrerollBars)
185 Пустое тело функции.
```

<a id="sym-658337"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 188 · function

```
void HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 188–200

```
190 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Transport), TransportInPin)
191 Вызывает InVertexData.SetValue(METASOUND_GET_PARAM_NAME(Inputs::Loop), LoopInPin)
192 Вызывает InVertexData.SetValue(METASOUND_GET_PARAM_NAME(Inputs::LoopLengthBars), LoopLengthBarsInPin)
193 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::TimeSigNumerator), TimeSigNumInPin)
194 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::TimeSigDenominator), TimeSigDenomInPin)
195 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Tempo), TempoInPin)
196 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Speed), SpeedMultInPin)
197 Вызывает InVertexData.SetValue(METASOUND_GET_PARAM_NAME(Inputs::PrerollBars), SeekPreRollBarsInPin)
199 Вызывает Init()
```

<a id="sym-658338"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 202 · function

```
void HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 202–205

```
204 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::MidiClock), MidiClockOutPin)
```

<a id="sym-658339"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 207 · function

```
void HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::Reset(const FResetParams & Params)
```

AST · строки 207–218

```
209 Вызывает MidiClockOutPin->Reset(Params.OperatorSettings)
210 Записывает в BlockSize значение Params.OperatorSettings.GetNumFramesPerBlock()
211 Записывает в SampleRate значение Params.OperatorSettings.GetSampleRate()
212 Записывает в LastProcessedClockTick значение -1
213 Записывает в NextClockTickToProcess значение 0
214 Записывает в CurrentTempo значение GetInputTempoClamped()
215 Записывает в CurrentTimeSigNum значение GetInputTimeSigNumeratorClamped()
216 Записывает в CurrentTimeSigDenom значение GetInputTimeSigDenominatorClamped()
217 Вызывает Init()
```

<a id="sym-658340"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::Init

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 220 · function

```
void HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::Init()
```

AST · строки 220–254

```
222 Записывает в bClocksArePreparedForExecute значение false
223 Вызывает PrepareClocksForExecute()
225 Вызывает MonotonicallyIncreasingClock->SetSpeed(0, 1.0f)
226 Вызывает MidiClockOutPin->SetSpeed(0, 1.0f)
227 Если (LoopInPin)
229   Вызывает MidiClockOutPin->SetDrivingClock(MonotonicallyIncreasingClock)
232 Вызывает BuildSongMaps()
234 Объявляет — FTransportInitFn InitFn = [this](EMusicPlayerTransportState CurrentState) { FMidiClock& DrivingMidiClock = GetDrivingMidiClock(); switch (CurrentState) { case EMusicPlayerTransportState::Starting: MidiClockOutPin->SeekTo(0, 0, 0); if (LoopInPin) { MonotonicallyIncreasingClock->SeekTo(0, 0, 0); } break; } const EMusicPlayerTransportState NextState = GetNextTransportState(CurrentState); HandleTransportChange(0, NextState); return NextState; };
253 Вызывает FMusicTransportControllable::Init(*TransportInPin, MoveTemp(InitFn))
```

<a id="sym-658341"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::Init::__anon95edece70202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 235 · function

```
HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::Init::__anon95edece70202(EMusicPlayerTransportState CurrentState)
```

Лямбда AST · строки 235–251

```
234 Захват лямбды — [this]
236 Объявляет — FMidiClock& DrivingMidiClock = GetDrivingMidiClock();
237 Выбор ветви — switch (CurrentState)
239   Ветка EMusicPlayerTransportState::Starting
240     Вызывает MidiClockOutPin->SeekTo(0, 0, 0)
241     Если (LoopInPin)
243       Вызывает MonotonicallyIncreasingClock->SeekTo(0, 0, 0)
245     Выходит из ближайшего цикла или switch — break;
248 Объявляет — const EMusicPlayerTransportState NextState = GetNextTransportState(CurrentState);
249 Вызывает HandleTransportChange(0, NextState)
250 Возвращает NextState
```

<a id="sym-658342"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 256 · function

```
void HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::Execute()
```

AST · строки 256–325

```
258 Вызывает PrepareClocksForExecute()
260 Объявляет — FMidiClock& DrivingMidiClock = GetDrivingMidiClock();
262 Если (*SpeedMultInPin != DrivingMidiClock.GetSpeedAtEndOfBlock())
264   Вызывает DrivingMidiClock.SetSpeed(0, *SpeedMultInPin)
269 Объявляет — int32 ClockTick = DrivingMidiClock.GetLastProcessedMidiTick();
270 Если ((ClockTick >= 0 && ClockTick > LastProcessedClockTick) || bSkipMetronomeLastProcessedClockTickCheck)
272   Вызывает UpdateMidi()
273   Записывает в LastProcessedClockTick значение ClockTick
276 Объявляет — TransportSpanPostProcessor HandleMidiClockEvents = [this, &DrivingMidiClock](int32 StartFrameIndex, int32 EndFrameIndex, EMusicPlayerTransportState CurrentState) { int32 NumFrames = EndFrameIndex - StartFrameIndex; HandleTransportChange(StartFrameIndex, CurrentState); DrivingMidiClock.SetSpeed(StartFrameIndex, *SpeedMultInPin); if (CurrentState == EMusicPlayerTransportState::Playing || CurrentState == EMusicPlayerTransportState::Continuing) { DrivingMidiClock.Advance(StartFrameIndex, NumFrames); } };
287 Объявляет — TransportSpanProcessor TransportHandler = [this, &DrivingMidiClock](int32 StartFrameIndex, int32 EndFrameIndex, EMusicPlayerTransportState CurrentState) { switch (CurrentState) { case EMusicPlayerTransportState::Starting: // Play from the beginning if we haven't received a seek call while we were stopped... if (!ReceivedSeekWhileStopped()) { BuildSongMaps(true); LastProcessedClockTick = -1; NextClockTickToProcess = 0; } if (!ReceivedSeekWhileStopped()) { DrivingMidiClock.SeekTo(StartFrameIndex, 0, 0); } return EMusicPlayerTransportState::Playing; case EMusicPlayerTransportState::Seeking: BuildSongMaps(false); DrivingMidiClock.SeekTo(StartFrameIndex, TransportInPin->GetNextSeekDestination()); LastProcessedClockTick = DrivingMidiClock.GetLastProcessedMidiTick(); NextClockTickToProcess = DrivingMidiClock.GetNextMidiTickToProcess(); // Here we will return that we want to be in the same state we were in before this request to // seek since we can seek "instantaneously"... return GetTransportState(); } return GetNextTransportState(CurrentState); };
317 Вызывает ExecuteTransportSpans(TransportInPin, BlockSize, TransportHandler, HandleMidiClockEvents)
319 Если (MidiClockOutPin->HasPersistentLoop())
321   Вызывает MidiClockOutPin->Advance(*MonotonicallyIncreasingClock, 0, BlockSize)
324 Вызывает MarkClocksAsExecuted()
```

<a id="sym-658343"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::Execute::__anon95edece70302

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 277 · function

```
HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::Execute::__anon95edece70302(int32 StartFrameIndex, int32 EndFrameIndex, EMusicPlayerTransportState CurrentState)
```

Лямбда AST · строки 277–285

```
276 Захват лямбды — [this, &DrivingMidiClock]
278 Объявляет — int32 NumFrames = EndFrameIndex - StartFrameIndex;
279 Вызывает HandleTransportChange(StartFrameIndex, CurrentState)
280 Вызывает DrivingMidiClock.SetSpeed(StartFrameIndex, *SpeedMultInPin)
281 Если (CurrentState == EMusicPlayerTransportState::Playing || CurrentState == EMusicPlayerTransportState::Continuing)
283   Вызывает DrivingMidiClock.Advance(StartFrameIndex, NumFrames)
```

<a id="sym-658344"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::Execute::__anon95edece70402

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 288 · function

```
HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::Execute::__anon95edece70402(int32 StartFrameIndex, int32 EndFrameIndex, EMusicPlayerTransportState CurrentState)
```

Лямбда AST · строки 288–316

```
287 Захват лямбды — [this, &DrivingMidiClock]
289 Выбор ветви — switch (CurrentState)
291   Ветка EMusicPlayerTransportState::Starting
293     Если (!ReceivedSeekWhileStopped())
295       Вызывает BuildSongMaps(true)
296       Записывает в LastProcessedClockTick значение -1
297       Записывает в NextClockTickToProcess значение 0
299     Если (!ReceivedSeekWhileStopped())
301       Вызывает DrivingMidiClock.SeekTo(StartFrameIndex, 0, 0)
303     Возвращает EMusicPlayerTransportState::Playing
305   Ветка EMusicPlayerTransportState::Seeking
306     Вызывает BuildSongMaps(false)
307     Вызывает DrivingMidiClock.SeekTo(StartFrameIndex, TransportInPin->GetNextSeekDestination())
308     Записывает в LastProcessedClockTick значение DrivingMidiClock.GetLastProcessedMidiTick()
309     Записывает в NextClockTickToProcess значение DrivingMidiClock.GetNextMidiTickToProcess()
312     Возвращает GetTransportState()
315 Возвращает GetNextTransportState(CurrentState)
```

<a id="sym-658345"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::GetInputTempoClamped

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 327 · function

```
float HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::GetInputTempoClamped() const
```

Возвращает результат FMath::Clamp с аргументами *TempoInPin, kMinTempoBpm, kMaxTempoBpm. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает FMath::Clamp(*TempoInPin, kMinTempoBpm, kMaxTempoBpm)
```

<a id="sym-658346"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::GetInputTimeSigNumeratorClamped

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 332 · function

```
int32 HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::GetInputTimeSigNumeratorClamped() const
```

AST · строки 332–335

```
334 Возвращает FMath::Clamp(*TimeSigNumInPin, kMinTimeSigNumerator, kMaxTimeSigNumerator)
334 Операция — ;
```

<a id="sym-658347"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::GetInputTimeSigDenominatorClamped

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 337 · function

```
int32 HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::GetInputTimeSigDenominatorClamped() const
```

Возвращает результат FMath::Clamp с аргументами *TimeSigDenomInPin, kMinTimeSigDenominator, kMaxTimeSigDenominator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает FMath::Clamp(*TimeSigDenomInPin, kMinTimeSigDenominator, kMaxTimeSigDenominator)
```

<a id="sym-658348"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::BuildSongMaps

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 342 · function

```
void HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::BuildSongMaps(bool ResetToStart)
```

AST · строки 342–370

```
345 Записывает в CurrentTempo значение GetInputTempoClamped()
346 Записывает в CurrentTimeSigNum значение GetInputTimeSigNumeratorClamped()
347 Записывает в CurrentTimeSigDenom значение GetInputTimeSigDenominatorClamped()
348 Записывает в SongMaps значение MakeShared<FSongMaps>(CurrentTempo, CurrentTimeSigNum, CurrentTimeSigDenom)
350 Если (LoopInPin)
352   Вызывает MonotonicallyIncreasingClock->AttachToSongMapEvaluator(SongMaps, ResetToStart)
356   Объявляет — TSharedPtr<FSongMaps> SongMapsOut = MakeShared<FSongMaps>(120.0f, CurrentTimeSigNum, CurrentTimeSigDenom);
357   Вызывает MidiClockOutPin->AttachToSongMapEvaluator(SongMapsOut, ResetToStart)
359   Объявляет — int32 LoopEndTick = SongMapsOut->BarIncludingCountInToTick(FMath::Max(LoopLengthBarsInPin, 1));
361   Вызывает MidiClockOutPin->SetupPersistentLoop(0, LoopEndTick)
363 Иначе
367   Вызывает MidiClockOutPin->AttachToSongMapEvaluator(SongMaps)
368   Вызывает MidiClockOutPin->ClearPersistentLoop()
```

<a id="sym-658349"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::UpdateMidi

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 372 · function

```
void HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::UpdateMidi()
```

AST с фрагментами · строки 372–412

```
374 Объявляет — bool HasMidiChanges = false;
375 Объявляет — float NewTempo = GetInputTempoClamped();
376 Если (!FMath::IsNearlyEqual(CurrentTempo, NewTempo))
378   Вызывает AddTempoChangeForMidi(NewTempo)
379   Записывает в HasMidiChanges значение true
380 Операция — ;
382 Объявляет — int32 InTimeSigNum = GetInputTimeSigNumeratorClamped();
383 Объявляет — int32 InTimeSigDenom = GetInputTimeSigDenominatorClamped();
384 Если (InTimeSigNum != CurrentTimeSigNum || InTimeSigDenom != CurrentTimeSigDenom)
386   Записывает в CurrentTimeSigNum значение InTimeSigNum
387   Записывает в CurrentTimeSigDenom значение InTimeSigDenom
388   Если (IsEffectivelyStopped() || !MidiClockOutPin->HasPersistentLoop())
390     Вызывает HandleTimeSigChangeForMidi(InTimeSigNum, InTimeSigDenom)
391     Записывает в HasMidiChanges значение true
393   Иначе
395     Вызывает UE_LOGF(LogMetronomeNode, Warning, "Changing Time Sig. on looping metronome not supported." "Changing time signature will require changing loop length which is currently not supported.")
400 Если (HasMidiChanges)
404   Если (LoopInPin)
406     Вызывает MonotonicallyIncreasingClock->SongMapsChanged()
410   Вызывает MidiClockOutPin->SongMapsChanged()
```

<a id="sym-658350"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::AddTempoChangeForMidi

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 414 · function

```
void HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::AddTempoChangeForMidi(float InTempoBPM)
```

AST · строки 414–419

```
416 Записывает в CurrentTempo значение InTempoBPM
417 Объявляет — int32 AtTick = GetDrivingMidiClock().GetNextMidiTickToProcess();
418 Вызывает SongMaps->AddTempoChange(AtTick, CurrentTempo)
```

<a id="sym-658351"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::HandleTimeSigChangeForMidi

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 421 · function

```
void HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::HandleTimeSigChangeForMidi(int32 InTimeSigNum,int32 InTimeSigDenom)
```

AST · строки 421–444

```
423 Записывает в CurrentTimeSigNum значение InTimeSigNum
424 Записывает в CurrentTimeSigDenom значение InTimeSigDenom
425 Объявляет — int32 AtTick = GetDrivingMidiClock().GetNextMidiTickToProcess();
427 Объявляет — int32 AtBar = FMath::CeilToInt32(SongMaps->GetBarIncludingCountInAtTick(AtTick));
428 Объявляет — int32 NumTimeSigPoints = SongMaps->GetNumTimeSignatureChanges();
432 Объявляет — FTimeSignaturePoint* Point = SongMaps->GetMutableTimeSignaturePoint(NumTimeSigPoints - 1);
433 Вызывает check(Point)
434 Если (Point->BarIndex == AtBar)
437   Записывает в Point->TimeSignature.Numerator значение InTimeSigNum
438   Записывает в Point->TimeSignature.Denominator значение InTimeSigDenom
440 Иначе
442   Вызывает SongMaps->AddTimeSigChange(AtTick, CurrentTimeSigNum, CurrentTimeSigDenom)
```

<a id="sym-658352"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::HandleTransportChange

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 446 · function

```
void HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::HandleTransportChange(int32 StartFrameIndex,EMusicPlayerTransportState NewTransportState)
```

AST · строки 446–449

```
448 Вызывает GetDrivingMidiClock().SetTransportState(StartFrameIndex, NewTransportState)
```

<a id="sym-658353"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::PrepareClocksForExecute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 451 · function

```
void HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::PrepareClocksForExecute()
```

AST · строки 451–467

```
453 Если (bClocksArePreparedForExecute)
455   Завершает вызов без значения
458 Вызывает MidiClockOutPin->PrepareBlock()
460 Если (LoopInPin)
462   Вызывает MonotonicallyIncreasingClock->PrepareBlock()
465 Записывает в bClocksArePreparedForExecute значение true
```

<a id="sym-658354"></a>

## HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::MarkClocksAsExecuted

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MetronomeNode.cpp, строка 469 · function

```
void HarmonixMetasound::Nodes::MetronomeNode::FMetronomeOperatorBase::MarkClocksAsExecuted()
```

Выполняет присваивание bClocksArePreparedForExecute из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 469–472

```
471 Записывает в bClocksArePreparedForExecute значение false
```

<a id="sym-658355"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 25 · function

```
const FNodeClassName & HarmonixMetasound::Nodes::MidiCCTriggerNode::GetClassName()
```

Границы Ctags · строки 25–34

```
27 Объявляет — static const FNodeClassName ClassName { HarmonixNodeNamespace, TEXT("MidiCCTrigger"), "" };
33 Возвращает ClassName
```

<a id="sym-658356"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::GetCurrentMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 36 · function

```
int32 HarmonixMetasound::Nodes::MidiCCTriggerNode::GetCurrentMajorVersion()
```

AST · строки 36–39

```
38 Возвращает 1
```

<a id="sym-658357"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 43 · prototype

```
HarmonixMetasound::Nodes::MidiCCTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Enable,CommonPinNames::Inputs::Enable)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658358"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 44 · prototype

```
HarmonixMetasound::Nodes::MidiCCTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiStream,CommonPinNames::Inputs::MidiStream)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658359"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::Inputs::DECLARE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 48 · prototype

```
HarmonixMetasound::Nodes::MidiCCTriggerNode::Inputs::DECLARE_METASOUND_PARAM_ALIAS(MidiTrackNumber)
```

[Одноимённые определения макроса](macros.md#macro-332)

Комментарий исходника

```
Removed in V1
```

<a id="sym-658360"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 49 · prototype

```
HarmonixMetasound::Nodes::MidiCCTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiTrackNumber,CommonPinNames::Inputs::MidiTrackNumber)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658361"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::Inputs::DECLARE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 50 · prototype

```
HarmonixMetasound::Nodes::MidiCCTriggerNode::Inputs::DECLARE_METASOUND_PARAM_ALIAS(MidiChannelNumber)
```

[Одноимённые определения макроса](macros.md#macro-332)

<a id="sym-658362"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 51 · prototype

```
HarmonixMetasound::Nodes::MidiCCTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiChannelNumber,CommonPinNames::Inputs::MidiChannelNumber)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658363"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::Outputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 59 · prototype

```
HarmonixMetasound::Nodes::MidiCCTriggerNode::Outputs::DECLARE_METASOUND_PARAM_EXTERN(OutputTrigger)
```

[Одноимённые определения макроса](macros.md#macro-333)

Комментарий исходника

```
Removed in V1
```

<a id="sym-658364"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::Outputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 61 · prototype

```
HarmonixMetasound::Nodes::MidiCCTriggerNode::Outputs::DECLARE_METASOUND_PARAM_EXTERN(OutputControlNumber)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-658365"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::Outputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 63 · prototype

```
HarmonixMetasound::Nodes::MidiCCTriggerNode::Outputs::DECLARE_METASOUND_PARAM_EXTERN(OutputControlChangeValueFloat)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-658366"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V1::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 82 · function

```
const FVertexInterface & HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V1::GetVertexInterface()
```

Границы Ctags · строки 82–106

```
84 Объявляет — const auto MakeInterface = []() -> FVertexInterface { using namespace Metasound; return { FInputVertexInterface { TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiStream)), TInputDataVertex<FEnumStdMidiControllerID>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::InputMidiControllerID)) }, FOutputVertexInterface { TOutputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::OutputControlChangeValueInt32)) } }; };
103 Объявляет — static const FVertexInterface Interface = MakeInterface();
105 Возвращает Interface
```

<a id="sym-658367"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V1::GetVertexInterface::__anonbce1d8ae0102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 85 · function

```
FVertexInterface HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V1::GetVertexInterface::__anonbce1d8ae0102()
```

Лямбда AST · строки 85–101

```
84 Захват лямбды — []
86 Объявляет — using namespace Metasound;
88 Возвращает { FInputVertexInterface { TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiStream)), TInputDataVertex<FEnumStdMidiControllerID>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::InputMidiControllerID)) }, FOutputVertexInterface { TOutputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::OutputControlChangeValueInt32)) } }
```

<a id="sym-658368"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V1::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 108 · function

```
const FNodeClassMetadata & HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V1::GetNodeInfo()
```

Границы Ctags · строки 108–128

```
110 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("MidiCCTriggerNode_V1_DisplayName", "MIDI CC Trigger"); Info.Description = METASOUND_LOCTEXT("MidiCCTriggerNode_V1_Description", "Find a MIDI Control Change message in a MIDI stream and output the value."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
125 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
127 Возвращает Info
```

<a id="sym-658369"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V1::GetNodeInfo::__anonbce1d8ae0202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 111 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V1::GetNodeInfo::__anonbce1d8ae0202()
```

Лямбда AST · строки 111–123

```
110 Захват лямбды — []
112 Объявляет — FNodeClassMetadata Info;
113 Записывает в Info.ClassName значение GetClassName()
114 Записывает в Info.MajorVersion значение 1
115 Записывает в Info.MinorVersion значение 0
116 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MidiCCTriggerNode_V1_DisplayName", "MIDI CC Trigger")
117 Записывает в Info.Description значение METASOUND_LOCTEXT("MidiCCTriggerNode_V1_Description", "Find a MIDI Control Change message in a MIDI stream and output the value.")
118 Записывает в Info.Author значение PluginAuthor
119 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
120 Записывает в Info.DefaultInterface значение GetVertexInterface()
121 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
122 Возвращает Info
```

<a id="sym-658370"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V1::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 130 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V1::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 130–148

```
132 Объявляет — const FOperatorSettings& OperatorSettings = InParams.OperatorSettings;
133 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
135 Объявляет — FInputs Inputs { InputData.GetOrCreateDefaultDataReadReference<bool>(Inputs::EnableName,OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FMidiStream>(Inputs::MidiStreamName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FEnumStdMidiControllerID>(Inputs::InputMidiControllerIDName, OperatorSettings) };
142 Объявляет — FOutputs Outputs { FInt32WriteRef::CreateNew(0) };
147 Возвращает MakeUnique<FMidiCCTriggerOperator_V1>(InParams, MoveTemp(Inputs), MoveTemp(Outputs))
```

<a id="sym-658371"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V1::FMidiCCTriggerOperator_V1

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 150 · function

```
HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V1::FMidiCCTriggerOperator_V1(const FBuildOperatorParams & Params,FInputs && InInputs,FOutputs && InOutputs)
```

AST · строки 150–155

```
151 Инициализирует — : Inputs(MoveTemp(InInputs)) , Outputs(MoveTemp(InOutputs))
154 Вызывает Reset(Params)
```

<a id="sym-658372"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V1::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 157 · function

```
void HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V1::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 157–162

```
159 Вызывает InVertexData.BindReadVertex(Inputs::EnableName, Inputs.Enable)
160 Вызывает InVertexData.BindReadVertex(Inputs::MidiStreamName, Inputs.MidiStream)
161 Вызывает InVertexData.BindReadVertex(Inputs::InputMidiControllerIDName, Inputs.ControllerID)
```

<a id="sym-658373"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V1::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 164 · function

```
void HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V1::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

Передаёт управление InVertexData.BindReadVertex с аргументами Outputs::OutputControlChangeValueInt32Name, Outputs.ControlChangeValueInt32. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает InVertexData.BindReadVertex(Outputs::OutputControlChangeValueInt32Name, Outputs.ControlChangeValueInt32)
```

<a id="sym-658374"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V1::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 169 · function

```
void HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V1::Reset(const FResetParams & ResetParams)
```

AST · строки 169–172

```
171 Записывает в *Outputs.ControlChangeValueInt32 значение 0
```

<a id="sym-658375"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V1::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 174 · function

```
void HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V1::Execute()
```

AST · строки 174–196

```
176 Если (!*Inputs.Enable)
178   Завершает вызов без значения
181 Объявляет — const TArray<FMidiStreamEvent>& MidiEvents = Inputs.MidiStream->GetEventsInBlock();
182 Перебор — for (const FMidiStreamEvent& Event : MidiEvents)
184   Если (!Event.MidiMessage.IsControlChange())
186     Переходит к следующей итерации — continue;
189   Если (Event.MidiMessage.GetStdData1() != static_cast<uint8>(Inputs.ControllerID->Get()))
191     Переходит к следующей итерации — continue;
194   Записывает в *Outputs.ControlChangeValueInt32 значение static_cast<int32>(Event.MidiMessage.GetStdData2())
```

<a id="sym-658376"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 204 · prototype

```
HarmonixMetasound::Nodes::MidiCCTriggerNode::METASOUND_REGISTER_NODE(FMidiCCTriggerNode_V1)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-658377"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V0::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 225 · function

```
const FVertexInterface & HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V0::GetVertexInterface()
```

Границы Ctags · строки 225–253

```
227 Объявляет — const auto MakeInterface = []() -> FVertexInterface { using namespace Metasound; return { FInputVertexInterface { TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiTrackNumber), 1), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiChannelNumber), 1), TInputDataVertex<FEnumStdMidiControllerID>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::InputMidiControllerID)), TInputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiStream)) }, FOutputVertexInterface { TOutputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::OutputControlChangeValueInt32)), TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::OutputControlChangeValueFloat)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::OutputTrigger)) } }; };
250 Объявляет — static const FVertexInterface Interface = MakeInterface();
252 Возвращает Interface
```

<a id="sym-658378"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V0::GetVertexInterface::__anonbce1d8ae0302

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 228 · function

```
FVertexInterface HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V0::GetVertexInterface::__anonbce1d8ae0302()
```

Лямбда AST · строки 228–248

```
227 Захват лямбды — []
229 Объявляет — using namespace Metasound;
231 Возвращает { FInputVertexInterface { TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiTrackNumber), 1), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiChannelNumber), 1), TInputDataVertex<FEnumStdMidiControllerID>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::InputMidiControllerID)), TInputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiStream)) }, FOutputVertexInterface { TOutputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::OutputControlChangeValueInt32)), TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::OutputControlChangeValueFloat)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::OutputTrigger)) } }
```

<a id="sym-658379"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V0::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 255 · function

```
const FNodeClassMetadata & HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V0::GetNodeInfo()
```

Границы Ctags · строки 255–276

```
257 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("MIDICCTriggerNode_DisplayName", "MIDI CC Trigger"); Info.Description = METASOUND_LOCTEXT("MIDICCTriggerNode_Description", "Find the MIDI CC messages in a MIDI stream and output them as triggers, floats, ints by the specified MIDI track, MIDI channel, and MIDI Controller ID."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Music); EnumAddFlags(Info.AccessFlags, ENodeClassAccessFlags::Deprecated); return Info; };
273 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
275 Возвращает Info
```

<a id="sym-658380"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V0::GetNodeInfo::__anonbce1d8ae0402

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 258 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V0::GetNodeInfo::__anonbce1d8ae0402()
```

Лямбда AST · строки 258–271

```
257 Захват лямбды — []
259 Объявляет — FNodeClassMetadata Info;
260 Записывает в Info.ClassName значение GetClassName()
261 Записывает в Info.MajorVersion значение 0
262 Записывает в Info.MinorVersion значение 1
263 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MIDICCTriggerNode_DisplayName", "MIDI CC Trigger")
264 Записывает в Info.Description значение METASOUND_LOCTEXT("MIDICCTriggerNode_Description", "Find the MIDI CC messages in a MIDI stream and output them as triggers, floats, ints by the specified MIDI track, MIDI channel, and MIDI Controller ID.")
265 Записывает в Info.Author значение PluginAuthor
266 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
267 Записывает в Info.DefaultInterface значение GetVertexInterface()
268 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Music)
269 Вызывает EnumAddFlags(Info.AccessFlags, ENodeClassAccessFlags::Deprecated)
270 Возвращает Info
```

<a id="sym-658381"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V0::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 278 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V0::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 278–298

```
280 Объявляет — const FOperatorSettings& OperatorSettings = InParams.OperatorSettings;
281 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
283 Объявляет — FInputs Inputs { InputData.GetOrCreateDefaultDataReadReference<bool>(Inputs::EnableName,OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<int32>(Inputs::MidiTrackNumberName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<int32>(Inputs::MidiChannelNumberName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FEnumStdMidiControllerID>(Inputs::InputMidiControllerIDName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FMidiStream>(Inputs::MidiStreamName, OperatorSettings) };
292 Объявляет — FOutputs Outputs { FInt32WriteRef::CreateNew(0), FFloatWriteRef::CreateNew(0.0f), FTriggerWriteRef::CreateNew(InParams.OperatorSettings) };
297 Возвращает MakeUnique<FMidiCCTriggerOperator_V0>(InParams, MoveTemp(Inputs), MoveTemp(Outputs))
```

<a id="sym-658382"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V0::FMidiCCTriggerOperator_V0

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 300 · function

```
HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V0::FMidiCCTriggerOperator_V0(const Metasound::FBuildOperatorParams & Params,FInputs && InInputs,FOutputs && InOutputs)
```

AST · строки 300–305

```
301 Инициализирует — : Inputs(MoveTemp(InInputs)) , Outputs(MoveTemp(InOutputs))
304 Вызывает Reset(Params)
```

<a id="sym-658383"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V0::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 307 · function

```
void HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V0::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 307–314

```
309 Вызывает InVertexData.BindReadVertex(Inputs::EnableName, Inputs.Enable)
310 Вызывает InVertexData.BindReadVertex(Inputs::MidiTrackNumberName, Inputs.TrackNumber)
311 Вызывает InVertexData.BindReadVertex(Inputs::MidiChannelNumberName, Inputs.ChannelNumber)
312 Вызывает InVertexData.BindReadVertex(Inputs::InputMidiControllerIDName, Inputs.ControllerID)
313 Вызывает InVertexData.BindReadVertex(Inputs::MidiStreamName, Inputs.MidiStream)
```

<a id="sym-658384"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V0::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 316 · function

```
void HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V0::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 316–321

```
318 Вызывает InVertexData.BindReadVertex(Outputs::OutputControlChangeValueInt32Name, Outputs.ControlChangeValueInt32)
319 Вызывает InVertexData.BindReadVertex(Outputs::OutputControlChangeValueFloatName, Outputs.ControlChangeValueFloat)
320 Вызывает InVertexData.BindReadVertex(Outputs::OutputTriggerName, Outputs.TriggerOut)
```

<a id="sym-658385"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V0::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 323 · function

```
void HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V0::Reset(const FResetParams & ResetParams)
```

AST · строки 323–328

```
325 Вызывает Outputs.TriggerOut->Reset()
326 Записывает в *Outputs.ControlChangeValueInt32 значение 0
327 Записывает в *Outputs.ControlChangeValueFloat значение 0.0f
```

<a id="sym-658386"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V0::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 330 · function

```
void HarmonixMetasound::Nodes::MidiCCTriggerNode::FMidiCCTriggerOperator_V0::Execute()
```

AST · строки 330–372

```
332 Вызывает Outputs.TriggerOut->AdvanceBlock()
335 Записывает в *Outputs.ControlChangeValueInt32 значение 0
336 Записывает в *Outputs.ControlChangeValueFloat значение 0.0f
338 Если (!*Inputs.Enable)
340   Завершает вызов без значения
343 Объявляет — const TArray<FMidiStreamEvent>& MidiEvents = Inputs.MidiStream->GetEventsInBlock();
344 Перебор — for (const FMidiStreamEvent& Event : MidiEvents)
346   Если (!Event.MidiMessage.IsStd())
348     Переходит к следующей итерации — continue;
351   Если (Event.TrackIndex != *Inputs.TrackNumber || !Event.MidiMessage.IsControlChange() || Event.MidiMessage.GetStdChannel() + 1 != *Inputs.ChannelNumber)
355     Переходит к следующей итерации — continue;
358   Объявляет — EStdMidiControllerID InCCID = (*Inputs.ControllerID);
360   Если (Event.MidiMessage.GetStdData1() == static_cast<uint8>(InCCID))
363     Записывает в *Outputs.ControlChangeValueInt32 значение (int32)Event.MidiMessage.GetStdData2()
366     Записывает в *Outputs.ControlChangeValueFloat значение (float)Event.MidiMessage.GetStdData2() / 127.0f
368     Вызывает Outputs.TriggerOut->TriggerFrame(Event.BlockSampleFrameIndex)
```

<a id="sym-658387"></a>

## HarmonixMetasound::Nodes::MidiCCTriggerNode::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiCCTriggerNode.cpp, строка 379 · prototype

```
HarmonixMetasound::Nodes::MidiCCTriggerNode::METASOUND_REGISTER_NODE(FMidiCCTriggerNode_V0)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-658388"></a>

## HarmonixMetasound::Nodes::MidiChannelFilter::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiChannelFilterNode.cpp, строка 17 · function

```
Metasound::FNodeClassName HarmonixMetasound::Nodes::MidiChannelFilter::GetClassName()
```

AST · строки 17–20

```
19 Возвращает { HarmonixNodeNamespace, TEXT("MidiChannelFilterNode"), ""}
```

<a id="sym-658389"></a>

## HarmonixMetasound::Nodes::MidiChannelFilter::GetCurrentMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiChannelFilterNode.cpp, строка 22 · function

```
int32 HarmonixMetasound::Nodes::MidiChannelFilter::GetCurrentMajorVersion()
```

AST · строки 22–25

```
24 Возвращает 0
```

<a id="sym-658390"></a>

## HarmonixMetasound::Nodes::MidiChannelFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiChannelFilterNode.cpp, строка 29 · prototype

```
HarmonixMetasound::Nodes::MidiChannelFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Enable,CommonPinNames::Inputs::Enable)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658391"></a>

## HarmonixMetasound::Nodes::MidiChannelFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiChannelFilterNode.cpp, строка 30 · prototype

```
HarmonixMetasound::Nodes::MidiChannelFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiStream,CommonPinNames::Inputs::MidiStream)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658392"></a>

## HarmonixMetasound::Nodes::MidiChannelFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiChannelFilterNode.cpp, строка 31 · prototype

```
HarmonixMetasound::Nodes::MidiChannelFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Channel,CommonPinNames::Inputs::MidiChannelNumber)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658393"></a>

## HarmonixMetasound::Nodes::MidiChannelFilter::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiChannelFilterNode.cpp, строка 36 · prototype

```
HarmonixMetasound::Nodes::MidiChannelFilter::Outputs::DEFINE_METASOUND_PARAM_ALIAS(MidiStream,CommonPinNames::Outputs::MidiStream)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658394"></a>

## HarmonixMetasound::Nodes::MidiChannelFilter::FMidiChannelFilterOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiChannelFilterNode.cpp, строка 42 · function

```
const Metasound::FVertexInterface & HarmonixMetasound::Nodes::MidiChannelFilter::FMidiChannelFilterOperator::GetVertexInterface()
```

Границы Ctags · строки 42–64

```
44 Объявляет — auto InitVertexInterface = []() -> Metasound::FVertexInterface { using namespace Metasound; return { FInputVertexInterface { TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiStream)), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Channel), 0) }, FOutputVertexInterface { TOutputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::MidiStream)) } }; };
62 Объявляет — static const Metasound::FVertexInterface Interface = InitVertexInterface();
63 Возвращает Interface
```

<a id="sym-658395"></a>

## HarmonixMetasound::Nodes::MidiChannelFilter::FMidiChannelFilterOperator::GetVertexInterface::__anona6dd06d30102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiChannelFilterNode.cpp, строка 45 · function

```
Metasound::FVertexInterface HarmonixMetasound::Nodes::MidiChannelFilter::FMidiChannelFilterOperator::GetVertexInterface::__anona6dd06d30102()
```

Лямбда AST · строки 45–60

```
44 Захват лямбды — []
46 Объявляет — using namespace Metasound;
48 Возвращает { FInputVertexInterface { TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiStream)), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Channel), 0) }, FOutputVertexInterface { TOutputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::MidiStream)) } }
```

<a id="sym-658396"></a>

## HarmonixMetasound::Nodes::MidiChannelFilter::FMidiChannelFilterOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiChannelFilterNode.cpp, строка 66 · function

```
const Metasound::FNodeClassMetadata & HarmonixMetasound::Nodes::MidiChannelFilter::FMidiChannelFilterOperator::GetNodeInfo()
```

Границы Ctags · строки 66–86

```
68 Объявляет — auto InitNodeInfo = []() -> Metasound::FNodeClassMetadata { Metasound::FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("MidiChannelFilterNode_DisplayName", "MIDI Channel Filter"); Info.Description = METASOUND_LOCTEXT("MidiChannelFilterNode_Description", "Passes through MIDI events on the specified channel (or all channels)"); Info.Author = Metasound::PluginAuthor; Info.PromptIfMissing = Metasound::PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, Metasound::NodeCategories::Music }; return Info; };
83 Объявляет — static const Metasound::FNodeClassMetadata Info = InitNodeInfo();
85 Возвращает Info
```

<a id="sym-658397"></a>

## HarmonixMetasound::Nodes::MidiChannelFilter::FMidiChannelFilterOperator::GetNodeInfo::__anona6dd06d30202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiChannelFilterNode.cpp, строка 69 · function

```
Metasound::FNodeClassMetadata HarmonixMetasound::Nodes::MidiChannelFilter::FMidiChannelFilterOperator::GetNodeInfo::__anona6dd06d30202()
```

Лямбда AST · строки 69–81

```
68 Захват лямбды — []
70 Объявляет — Metasound::FNodeClassMetadata Info;
71 Записывает в Info.ClassName значение GetClassName()
72 Записывает в Info.MajorVersion значение 0
73 Записывает в Info.MinorVersion значение 1
74 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MidiChannelFilterNode_DisplayName", "MIDI Channel Filter")
75 Записывает в Info.Description значение METASOUND_LOCTEXT("MidiChannelFilterNode_Description", "Passes through MIDI events on the specified channel (or all channels)")
76 Записывает в Info.Author значение Metasound::PluginAuthor
77 Записывает в Info.PromptIfMissing значение Metasound::PluginNodeMissingPrompt
78 Записывает в Info.DefaultInterface значение GetVertexInterface()
79 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, Metasound::NodeCategories::Music }
80 Возвращает Info
```

<a id="sym-658398"></a>

## HarmonixMetasound::Nodes::MidiChannelFilter::FMidiChannelFilterOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiChannelFilterNode.cpp, строка 100 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::MidiChannelFilter::FMidiChannelFilterOperator::CreateOperator(const Metasound::FBuildOperatorParams & InParams,Metasound::FBuildResults & OutResults)
```

AST · строки 100–118

```
102 Объявляет — const Metasound::FOperatorSettings& OperatorSettings = InParams.OperatorSettings;
103 Объявляет — const Metasound::FInputVertexInterfaceData& InputData = InParams.InputData;
105 Объявляет — FInputs Inputs { InputData.GetOrCreateDefaultDataReadReference<bool>(Inputs::EnableName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FMidiStream>(Inputs::MidiStreamName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<int32>(Inputs::ChannelName, OperatorSettings) };
112 Объявляет — FOutputs Outputs { FMidiStreamWriteRef::CreateNew() };
117 Возвращает MakeUnique<FMidiChannelFilterOperator>(InParams, MoveTemp(Inputs), MoveTemp(Outputs))
```

<a id="sym-658399"></a>

## HarmonixMetasound::Nodes::MidiChannelFilter::FMidiChannelFilterOperator::FMidiChannelFilterOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiChannelFilterNode.cpp, строка 120 · function

```
HarmonixMetasound::Nodes::MidiChannelFilter::FMidiChannelFilterOperator::FMidiChannelFilterOperator(const Metasound::FBuildOperatorParams & Params,FInputs && InInputs,FOutputs && InOutputs)
```

AST · строки 120–125

```
121 Инициализирует — : Inputs(MoveTemp(InInputs)) , Outputs(MoveTemp(InOutputs))
124 Вызывает Reset(Params)
```

<a id="sym-658400"></a>

## HarmonixMetasound::Nodes::MidiChannelFilter::FMidiChannelFilterOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiChannelFilterNode.cpp, строка 127 · function

```
void HarmonixMetasound::Nodes::MidiChannelFilter::FMidiChannelFilterOperator::BindInputs(Metasound::FInputVertexInterfaceData & InVertexData)
```

AST · строки 127–132

```
129 Вызывает InVertexData.BindReadVertex(Inputs::EnableName, Inputs.Enabled)
130 Вызывает InVertexData.BindReadVertex(Inputs::MidiStreamName, Inputs.MidiStream)
131 Вызывает InVertexData.BindReadVertex(Inputs::ChannelName, Inputs.Channel)
```

<a id="sym-658401"></a>

## HarmonixMetasound::Nodes::MidiChannelFilter::FMidiChannelFilterOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiChannelFilterNode.cpp, строка 134 · function

```
void HarmonixMetasound::Nodes::MidiChannelFilter::FMidiChannelFilterOperator::BindOutputs(Metasound::FOutputVertexInterfaceData & InVertexData)
```

Передаёт управление InVertexData.BindReadVertex с аргументами Outputs::MidiStreamName, Outputs.MidiStream. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает InVertexData.BindReadVertex(Outputs::MidiStreamName, Outputs.MidiStream)
```

<a id="sym-658402"></a>

## HarmonixMetasound::Nodes::MidiChannelFilter::FMidiChannelFilterOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiChannelFilterNode.cpp, строка 139 · function

```
void HarmonixMetasound::Nodes::MidiChannelFilter::FMidiChannelFilterOperator::Reset(const FResetParams &)
```

Выполняет присваивание LastChannelValue из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–142

```
141 Записывает в LastChannelValue значение -1
```

<a id="sym-658403"></a>

## HarmonixMetasound::Nodes::MidiChannelFilter::FMidiChannelFilterOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiChannelFilterNode.cpp, строка 144 · function

```
void HarmonixMetasound::Nodes::MidiChannelFilter::FMidiChannelFilterOperator::Execute()
```

AST · строки 144–162

```
146 Если (const int32 ClampedInputChannel = FMath::Clamp(*Inputs.Channel, 0, 16); ClampedInputChannel != LastChannelValue)
149   Вызывает Filter.SetChannelEnabled(0, false)
151   Вызывает Filter.SetChannelEnabled(ClampedInputChannel, true)
153   Записывает в LastChannelValue значение ClampedInputChannel
156 Вызывает Outputs.MidiStream->PrepareBlock()
158 Если (*Inputs.Enabled)
160   Вызывает Filter.Process(*Inputs.MidiStream, *Outputs.MidiStream)
```

<a id="sym-658404"></a>

## HarmonixMetasound::Nodes::MidiClockOffset::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockOffsetNode.cpp, строка 26 · function

```
FNodeClassName HarmonixMetasound::Nodes::MidiClockOffset::GetClassName()
```

AST · строки 26–29

```
28 Возвращает { HarmonixNodeNamespace, TEXT("MidiClockOffsetNode"), ""}
```

<a id="sym-658405"></a>

## HarmonixMetasound::Nodes::MidiClockOffset::GetCurrentMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockOffsetNode.cpp, строка 31 · function

```
int32 HarmonixMetasound::Nodes::MidiClockOffset::GetCurrentMajorVersion()
```

AST · строки 31–34

```
33 Возвращает 0
```

<a id="sym-658406"></a>

## HarmonixMetasound::Nodes::MidiClockOffset::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockOffsetNode.cpp, строка 41 · prototype

```
HarmonixMetasound::Nodes::MidiClockOffset::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiClock,CommonPinNames::Inputs::MidiClock)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658407"></a>

## HarmonixMetasound::Nodes::MidiClockOffset::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockOffsetNode.cpp, строка 46 · prototype

```
HarmonixMetasound::Nodes::MidiClockOffset::Outputs::DEFINE_METASOUND_PARAM_ALIAS(MidiClock,CommonPinNames::Outputs::MidiClock)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658408"></a>

## HarmonixMetasound::Nodes::MidiClockOffset::FMidiClockOffsetOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockOffsetNode.cpp, строка 52 · function

```
const FNodeClassMetadata & HarmonixMetasound::Nodes::MidiClockOffset::FMidiClockOffsetOperator::GetNodeInfo()
```

Границы Ctags · строки 52–72

```
54 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = GetCurrentMajorVersion(); Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("MIDIClockFollower_DisplayName", "MIDI Clock Offset"); Info.Description = METASOUND_LOCTEXT("MIDIClockFollower_Description", "Offset the incoming clock by some combination of Bars, Beats, and Milliseconds."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
70 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
71 Возвращает Info
```

<a id="sym-658409"></a>

## HarmonixMetasound::Nodes::MidiClockOffset::FMidiClockOffsetOperator::GetNodeInfo::__anon59140ba70102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockOffsetNode.cpp, строка 55 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::MidiClockOffset::FMidiClockOffsetOperator::GetNodeInfo::__anon59140ba70102()
```

Лямбда AST · строки 55–68

```
54 Захват лямбды — []
56 Объявляет — FNodeClassMetadata Info;
57 Записывает в Info.ClassName значение GetClassName()
58 Записывает в Info.MajorVersion значение GetCurrentMajorVersion()
59 Записывает в Info.MinorVersion значение 1
60 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MIDIClockFollower_DisplayName", "MIDI Clock Offset")
61 Записывает в Info.Description значение METASOUND_LOCTEXT("MIDIClockFollower_Description", "Offset the incoming clock by some combination of Bars, Beats, and Milliseconds.")
62 Записывает в Info.Author значение PluginAuthor
63 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
64 Записывает в Info.DefaultInterface значение GetVertexInterface()
65 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
67 Возвращает Info
```

<a id="sym-658410"></a>

## HarmonixMetasound::Nodes::MidiClockOffset::FMidiClockOffsetOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockOffsetNode.cpp, строка 74 · function

```
const FVertexInterface & HarmonixMetasound::Nodes::MidiClockOffset::FMidiClockOffsetOperator::GetVertexInterface()
```

Границы Ctags · строки 74–89

```
76 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiClock)), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::OffsetBars), 0), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::OffsetBeats), 0.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::OffsetMs), 0.0f) ), FOutputVertexInterface( TOutputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::MidiClock)) ) );
88 Возвращает Interface
```

<a id="sym-658411"></a>

## HarmonixMetasound::Nodes::MidiClockOffset::FMidiClockOffsetOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockOffsetNode.cpp, строка 91 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::MidiClockOffset::FMidiClockOffsetOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 91–100

```
93 Объявляет — const FOperatorSettings& Settings = InParams.OperatorSettings;
94 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
95 Объявляет — FMidiClockReadRef InMidiClock = InputData.GetOrCreateDefaultDataReadReference<FMidiClock>(METASOUND_GET_PARAM_NAME(Inputs::MidiClock), Settings);
96 Объявляет — FInt32ReadRef InOffsetBars = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(Inputs::OffsetBars), Settings);
97 Объявляет — FFloatReadRef InOffsetBeats = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(Inputs::OffsetBeats), Settings);
98 Объявляет — FFloatReadRef InOffsetMs = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(Inputs::OffsetMs), Settings);
99 Возвращает MakeUnique<FMidiClockOffsetOperator>(InParams.OperatorSettings, InMidiClock, InOffsetBars, InOffsetBeats, InOffsetMs)
```

<a id="sym-658412"></a>

## HarmonixMetasound::Nodes::MidiClockOffset::FMidiClockOffsetOperator::FMidiClockOffsetOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockOffsetNode.cpp, строка 102 · function

```
HarmonixMetasound::Nodes::MidiClockOffset::FMidiClockOffsetOperator::FMidiClockOffsetOperator(const FOperatorSettings & InSettings,const FMidiClockReadRef & InMidiClock,const FInt32ReadRef & InOffsetBars,const FFloatReadRef & InOffsetBeats,const FFloatReadRef & InOffsetMs)
```

AST · строки 102–115

```
103 Инициализирует — : FMusicTransportControllable(EMusicPlayerTransportState::Prepared) , MidiClockIn(InMidiClock) , OffsetBarsInPin(InOffsetBars) , OffsetBeatsInPin(InOffsetBeats) , OffsetMsInPin(InOffsetMs) , MidiClockOut(FMidiClockWriteRef::CreateNew(InSettings)) , BlockSize(InSettings.GetNumFramesPerBlock())
111 Объявляет — TSharedPtr<FSongMaps> SongMaps = MakeShared<FSongMaps>(120.0f, 4, 4);
112 Вызывает MidiClockOut->AttachToSongMapEvaluator(SongMaps, true)
113 Вызывает MidiClockOut->SetDrivingClock(MidiClockIn->AsShared().ToSharedPtr())
114 Записывает в bClockOutNeedsPrepare значение false
```

<a id="sym-658413"></a>

## HarmonixMetasound::Nodes::MidiClockOffset::FMidiClockOffsetOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockOffsetNode.cpp, строка 117 · function

```
void HarmonixMetasound::Nodes::MidiClockOffset::FMidiClockOffsetOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 117–124

```
119 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::MidiClock), MidiClockIn)
120 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::OffsetBars), OffsetBarsInPin)
121 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::OffsetBeats), OffsetBeatsInPin)
122 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::OffsetMs), OffsetMsInPin)
123 Вызывает MidiClockOut->SetDrivingClock(MidiClockIn->AsShared().ToSharedPtr())
```

<a id="sym-658414"></a>

## HarmonixMetasound::Nodes::MidiClockOffset::FMidiClockOffsetOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockOffsetNode.cpp, строка 126 · function

```
void HarmonixMetasound::Nodes::MidiClockOffset::FMidiClockOffsetOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 126–129

```
128 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::MidiClock), MidiClockOut)
```

<a id="sym-658415"></a>

## HarmonixMetasound::Nodes::MidiClockOffset::FMidiClockOffsetOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockOffsetNode.cpp, строка 131 · function

```
void HarmonixMetasound::Nodes::MidiClockOffset::FMidiClockOffsetOperator::Reset(const FResetParams & Params)
```

AST · строки 131–142

```
133 Записывает в BlockSize значение Params.OperatorSettings.GetNumFramesPerBlock()
134 Записывает в CurrentBlockSpanStart значение 0
135 Вызывает MidiClockOut->SeekTo(0,0,0)
136 Вызывает MidiClockOut->SetTransportState(0, EMusicPlayerTransportState::Playing)
137 Записывает в bClockOutNeedsPrepare значение false
139 Записывает в PrevOffsetBars значение 0
140 Записывает в PrevOffsetBeats значение 0.0f
141 Записывает в PrevOffsetMs значение 0.0f
```

<a id="sym-658416"></a>

## HarmonixMetasound::Nodes::MidiClockOffset::FMidiClockOffsetOperator::GetTickWithOffset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockOffsetNode.cpp, строка 144 · function

```
int32 HarmonixMetasound::Nodes::MidiClockOffset::FMidiClockOffsetOperator::GetTickWithOffset(int32 InTick,int32 OffsetBars,float OffsetBeats,float OffsetMs)
```

AST · строки 144–167

```
146 Объявляет — int32 OffsetTick = InTick;
147 Если (!FMath::IsNearlyZero(OffsetBeats) || OffsetBars != 0)
149   Объявляет — int32 BeatsPerBar = 0;
150   Объявляет — FMusicTimestamp OffsetTimestamp = MidiClockIn->GetSongMapEvaluator().TickToMusicTimestamp(InTick, &BeatsPerBar);
151   Если (BeatsPerBar != 0)
153     Объявляет — float Beats = ((OffsetTimestamp.Bar - 1) * BeatsPerBar) + (OffsetTimestamp.Beat - 1);
154     Обновляет Beats операцией += с OffsetBars * BeatsPerBar + OffsetBeats
155     Записывает в OffsetTimestamp.Bar значение 1 + FMath::Floor(Beats / BeatsPerBar)
156     Записывает в OffsetTimestamp.Beat значение 1 + FMath::Fmod(BeatsPerBar + FMath::Fmod(Beats, BeatsPerBar), BeatsPerBar)
157     Записывает в OffsetTick значение MidiClockIn->GetSongMapEvaluator().MusicTimestampToTick(OffsetTimestamp)
160 Если (!FMath::IsNearlyZero(OffsetMs))
162   Объявляет — const float Ms = MidiClockIn->GetSongMapEvaluator().TickToMs(OffsetTick);
163   Записывает в OffsetTick значение MidiClockIn->GetSongMapEvaluator().MsToTick(OffsetMs + Ms)
166 Возвращает OffsetTick
```

<a id="sym-658417"></a>

## HarmonixMetasound::Nodes::MidiClockOffset::FMidiClockOffsetOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockOffsetNode.cpp, строка 169 · function

```
void HarmonixMetasound::Nodes::MidiClockOffset::FMidiClockOffsetOperator::Execute()
```

AST · строки 169–251

```
171 Объявляет — using namespace MidiClockMessageTypes;
173 Объявляет — float OffsetMs = *OffsetMsInPin;
174 Объявляет — int32 OffsetBars = *OffsetBarsInPin;
175 Объявляет — float OffsetBeats = *OffsetBeatsInPin;
180 Если (bClockOutNeedsPrepare)
182   Вызывает MidiClockOut->PrepareBlock()
185 Если (MidiClockIn->GetSongMapsChangedInBlock())
187   Вызывает MidiClockOut->SongMapsChanged()
191 Записывает в bClockOutNeedsPrepare значение true
193 Объявляет — const TArray<FMidiClockEvent>& MidiClockEvents = MidiClockIn->GetMidiClockEventsInBlock();
194 Цикл — for (int32 EventIndex = 0; EventIndex < MidiClockEvents.Num(); ++EventIndex)
196   Объявляет — const FMidiClockEvent& Event = MidiClockEvents[EventIndex];
197   Если (const FSeek* AsSeek = Event.TryGet<FSeek>())
199     Объявляет — const int32 NewNextTick = GetTickWithOffset(AsSeek->NewNextTick, OffsetBars, OffsetBeats, OffsetMs);
200     Вызывает MidiClockOut->SeekTo(Event.BlockFrameIndex, NewNextTick, AsSeek->TempoMapTick)
202   Иначе
202     Если (const FLoop* AsLoop = Event.TryGet<FLoop>())
204       Объявляет — const int32 FirstTickInLoop = GetTickWithOffset(AsLoop->FirstTickInLoop, OffsetBars, OffsetBeats, OffsetMs);
205       Объявляет — const int32 LastTickAfterLoop = GetTickWithOffset(AsLoop->FirstTickInLoop + AsLoop->LengthInTicks, OffsetBars, OffsetBeats, OffsetMs);
206       Вызывает MidiClockOut->AdvanceToTick(Event.BlockFrameIndex, LastTickAfterLoop, AsLoop->TempoMapTick)
207       Вызывает MidiClockOut->AddTransientLoop(Event.BlockFrameIndex, FirstTickInLoop, LastTickAfterLoop - FirstTickInLoop)
209     Иначе
209       Если (const FAdvance* AsAdvance = Event.TryGet<FAdvance>())
211         Объявляет — bool bOffsetChanged = !FMath::IsNearlyEqual(PrevOffsetMs, OffsetMs) || !FMath::IsNearlyEqual(PrevOffsetBeats, OffsetBeats) || PrevOffsetBars != OffsetBars;
213         Если (bOffsetChanged)
215           Записывает в PrevOffsetMs значение OffsetMs
216           Записывает в PrevOffsetBars значение OffsetBars
217           Записывает в PrevOffsetBeats значение OffsetBeats
219         Объявляет — const int32 FirstickToProcess = GetTickWithOffset(AsAdvance->FirstTickToProcess, OffsetBars, OffsetBeats, OffsetMs);
222         Если (bOffsetChanged || (!bAdvancedSinceTransportChange && FirstickToProcess != MidiClockOut->GetNextMidiTickToProcess()))
224           Вызывает MidiClockOut->SeekTo(Event.BlockFrameIndex, FirstickToProcess, AsAdvance->TempoMapTick)
226         Объявляет — const int32 ProcessUpToTick = GetTickWithOffset(AsAdvance->FirstTickToProcess + AsAdvance->NumberOfTicksToProcess, OffsetBars, OffsetBeats, OffsetMs);
227         Вызывает MidiClockOut->AdvanceToTick(Event.BlockFrameIndex, ProcessUpToTick, AsAdvance->TempoMapTick)
228         Записывает в bAdvancedSinceTransportChange значение true
230       Иначе
230         Если (const MidiClockMessageTypes::FTempoChange* AsTempoChange = Event.TryGet<MidiClockMessageTypes::FTempoChange>())
232           Вызывает MidiClockOut->SetTempo(Event.BlockFrameIndex, MidiClockOut->GetNextMidiTickToProcess(), AsTempoChange->Tempo, AsTempoChange->TempoMapTick)
234         Иначе
234           Если (const MidiClockMessageTypes::FTimeSignatureChange* AsTimeSigChange = Event.TryGet<MidiClockMessageTypes::FTimeSignatureChange>())
236             Вызывает MidiClockOut->SetTimeSignature(Event.BlockFrameIndex, MidiClockOut->GetNextMidiTickToProcess(), AsTimeSigChange->TimeSignature, AsTimeSigChange->TempoMapTick)
238           Иначе
238             Если (const MidiClockMessageTypes::FSpeedChange* AsSpeedChange = Event.TryGet<MidiClockMessageTypes::FSpeedChange>())
240               Вызывает MidiClockOut->SetSpeed(Event.BlockFrameIndex, AsSpeedChange->Speed)
242             Иначе
242               Если (const FTransportChange* AsTransportChange = Event.TryGet<FTransportChange>())
244                 Записывает в CurrentTransportState значение AsTransportChange->TransportState
248                 Записывает в bAdvancedSinceTransportChange значение false
```

<a id="sym-658418"></a>

## HarmonixMetasound::FMidiClockStateOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockStateNode.cpp, строка 25 · prototype

```
const FNodeClassMetadata & HarmonixMetasound::FMidiClockStateOperator::GetNodeInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-658419"></a>

## HarmonixMetasound::FMidiClockStateOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockStateNode.cpp, строка 26 · prototype

```
const FVertexInterface & HarmonixMetasound::FMidiClockStateOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0659.md#sym-658428)

<a id="sym-658420"></a>

## HarmonixMetasound::FMidiClockStateOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockStateNode.cpp, строка 27 · prototype

```
TUniquePtr<IOperator> HarmonixMetasound::FMidiClockStateOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0659.md#sym-658429)

<a id="sym-658421"></a>

## HarmonixMetasound::FMidiClockStateOperator::FMidiClockStateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockStateNode.cpp, строка 29 · prototype

```
HarmonixMetasound::FMidiClockStateOperator::FMidiClockStateOperator(const FBuildOperatorParams & InParams,const FBoolReadRef & InEnabled,const FMidiClockReadRef & InMidiClock)
```

[Разбор связанной реализации](symbols-0659.md#sym-658430)

<a id="sym-658422"></a>

## HarmonixMetasound::FMidiClockStateOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockStateNode.cpp, строка 35 · prototype

```
void HarmonixMetasound::FMidiClockStateOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658432)

<a id="sym-658423"></a>

## HarmonixMetasound::FMidiClockStateOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockStateNode.cpp, строка 37 · prototype

```
void HarmonixMetasound::FMidiClockStateOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658433)

<a id="sym-658424"></a>

## HarmonixMetasound::FMidiClockStateOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockStateNode.cpp, строка 39 · prototype

```
void HarmonixMetasound::FMidiClockStateOperator::Reset(const FResetParams & ResetParams)
```

[Разбор связанной реализации](symbols-0659.md#sym-658434)

<a id="sym-658425"></a>

## HarmonixMetasound::FMidiClockStateOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockStateNode.cpp, строка 41 · prototype

```
void HarmonixMetasound::FMidiClockStateOperator::Execute()
```

[Разбор связанной реализации](symbols-0659.md#sym-658435)

<a id="sym-658426"></a>

## HarmonixMetasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockStateNode.cpp, строка 66 · function

```
HarmonixMetasound::METASOUND_REGISTER_NODE(FMidiClockStateNode) const
```

Границы Ctags · строки 66–88

```
70 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { HarmonixNodeNamespace, TEXT("MidiClockState"), TEXT("")}; Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("MidiClockStateNode_DisplayName", "MIDI Clock State"); Info.Description = METASOUND_LOCTEXT("MidiClockStateNode_Description", "Provides the current tempo, current speed, and current position of the attached MIDI clock."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
85 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
87 Возвращает Info
```

<a id="sym-658427"></a>

## HarmonixMetasound::METASOUND_REGISTER_NODE::__anon9b6297e10102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockStateNode.cpp, строка 71 · function

```
FNodeClassMetadata HarmonixMetasound::METASOUND_REGISTER_NODE::__anon9b6297e10102()
```

Лямбда AST · строки 71–83

```
70 Захват лямбды — []
72 Объявляет — FNodeClassMetadata Info;
73 Записывает в Info.ClassName значение { HarmonixNodeNamespace, TEXT("MidiClockState"), TEXT("")}
74 Записывает в Info.MajorVersion значение 0
75 Записывает в Info.MinorVersion значение 1
76 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MidiClockStateNode_DisplayName", "MIDI Clock State")
77 Записывает в Info.Description значение METASOUND_LOCTEXT("MidiClockStateNode_Description", "Provides the current tempo, current speed, and current position of the attached MIDI clock.")
78 Записывает в Info.Author значение PluginAuthor
79 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
80 Записывает в Info.DefaultInterface значение GetVertexInterface()
81 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
82 Возвращает Info
```

<a id="sym-658428"></a>

## HarmonixMetasound::FMidiClockStateOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockStateNode.cpp, строка 95 · function

```
const FVertexInterface & HarmonixMetasound::FMidiClockStateOperator::GetVertexInterface()
```

Границы Ctags · строки 95–119

```
97 Объявляет — using namespace MidiClockStatePinNames;
98 Объявляет — using namespace CommonPinNames;
100 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiClock)) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(TempoChangedTriggerOutput)), TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::Tempo)), TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::Speed)), TOutputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::TimeSigNumerator)), TOutputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::TimeSigDenominator)), TOutputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::MusicTimespanBar)), TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::MusicTimespanBeat)), TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::SecsPerQuarter)), TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::SecsPerBeat)) ) );
118 Возвращает Interface
```

<a id="sym-658429"></a>

## HarmonixMetasound::FMidiClockStateOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockStateNode.cpp, строка 121 · function

```
TUniquePtr<IOperator> HarmonixMetasound::FMidiClockStateOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 121–133

```
123 Объявляет — using namespace MidiClockStatePinNames;
124 Объявляет — using namespace CommonPinNames;
126 Объявляет — const FMidiClockStateNode& TheNode = static_cast<const FMidiClockStateNode&>(InParams.Node);
128 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
129 Объявляет — FMidiClockReadRef InMidiClock = InputData.GetOrCreateDefaultDataReadReference<FMidiClock>(METASOUND_GET_PARAM_NAME(Inputs::MidiClock), InParams.OperatorSettings);
130 Объявляет — FBoolReadRef InEnabled = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(Inputs::Enable), InParams.OperatorSettings);
132 Возвращает MakeUnique<FMidiClockStateOperator>(InParams, InEnabled, InMidiClock)
```

<a id="sym-658430"></a>

## HarmonixMetasound::FMidiClockStateOperator::FMidiClockStateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockStateNode.cpp, строка 135 · function

```
HarmonixMetasound::FMidiClockStateOperator::FMidiClockStateOperator(const FBuildOperatorParams & InParams,const FBoolReadRef & InEnabled,const FMidiClockReadRef & InMidiClock)
```

AST · строки 135–151

```
138 Инициализирует — : MidiClockInPin(InMidiClock) , EnableInPin(InEnabled) , TempoOrSpeedChangedTriggerOutPin(FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , CurrentTempoOutPin(FFloatWriteRef::CreateNew()) , CurrentSpeedOutPin(FFloatWriteRef::CreateNew()) , CurrentSecondsPerQuarterNoteOutPin(FFloatWriteRef::CreateNew()) , CurrentSecondsPerBeatOutPin(FFloatWriteRef::CreateNew()) , CurrentBarOutPin(FInt32WriteRef::CreateNew()) , CurrentBeatOutPin(FFloatWriteRef::CreateNew()) , CurrentTimeSigNumOutPin(FInt32WriteRef::CreateNew()) , CurrentTimeSigDenomOutPin(FInt32WriteRef::CreateNew())
150 Вызывает Reset(InParams)
```

<a id="sym-658431"></a>

## HarmonixMetasound::FMidiClockStateOperator::~FMidiClockStateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockStateNode.cpp, строка 153 · function

```
HarmonixMetasound::FMidiClockStateOperator::~FMidiClockStateOperator()
```

AST · строки 153–155

```
154 Пустое тело функции.
```

<a id="sym-658432"></a>

## HarmonixMetasound::FMidiClockStateOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockStateNode.cpp, строка 157 · function

```
void HarmonixMetasound::FMidiClockStateOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 157–164

```
159 Объявляет — using namespace MidiClockStatePinNames;
160 Объявляет — using namespace CommonPinNames;
162 Вызывает InVertexData.BindReadVertex(Inputs::EnableName, EnableInPin)
163 Вызывает InVertexData.BindReadVertex(Inputs::MidiClockName, MidiClockInPin)
```

<a id="sym-658433"></a>

## HarmonixMetasound::FMidiClockStateOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockStateNode.cpp, строка 166 · function

```
void HarmonixMetasound::FMidiClockStateOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 166–181

```
169 Объявляет — using namespace MidiClockStatePinNames;
170 Объявляет — using namespace CommonPinNames;
172 Вызывает InVertexData.BindReadVertex(TempoChangedTriggerOutputName, TempoOrSpeedChangedTriggerOutPin)
173 Вызывает InVertexData.BindReadVertex(Outputs::TempoName, CurrentTempoOutPin)
174 Вызывает InVertexData.BindReadVertex(Outputs::SpeedName, CurrentSpeedOutPin)
175 Вызывает InVertexData.BindReadVertex(Outputs::MusicTimespanBarName, CurrentBarOutPin)
176 Вызывает InVertexData.BindReadVertex(Outputs::MusicTimespanBeatName, CurrentBeatOutPin)
177 Вызывает InVertexData.BindReadVertex(Outputs::TimeSigNumeratorName, CurrentTimeSigNumOutPin)
178 Вызывает InVertexData.BindReadVertex(Outputs::TimeSigDenominatorName, CurrentTimeSigDenomOutPin)
179 Вызывает InVertexData.BindReadVertex(Outputs::SecsPerQuarterName, CurrentSecondsPerQuarterNoteOutPin)
180 Вызывает InVertexData.BindReadVertex(Outputs::SecsPerBeatName, CurrentSecondsPerBeatOutPin)
```

<a id="sym-658434"></a>

## HarmonixMetasound::FMidiClockStateOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockStateNode.cpp, строка 183 · function

```
void HarmonixMetasound::FMidiClockStateOperator::Reset(const FResetParams & ResetParams)
```

AST · строки 183–196

```
185 Вызывает TempoOrSpeedChangedTriggerOutPin->Reset()
186 Записывает в *CurrentTempoOutPin значение kTinyTempoSpeed
187 Записывает в *CurrentSpeedOutPin значение 1.0f
188 Записывает в *CurrentBarOutPin значение 1
189 Записывает в *CurrentBeatOutPin значение 1.0f
190 Записывает в *CurrentTimeSigNumOutPin значение 4
191 Записывает в *CurrentTimeSigDenomOutPin значение 4
192 Записывает в *CurrentSecondsPerQuarterNoteOutPin значение std::numeric_limits<float>::max()
193 Записывает в *CurrentSecondsPerBeatOutPin значение std::numeric_limits<float>::max()
195 Записывает в LastMidiTick значение -1
```

<a id="sym-658435"></a>

## HarmonixMetasound::FMidiClockStateOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockStateNode.cpp, строка 198 · function

```
void HarmonixMetasound::FMidiClockStateOperator::Execute()
```

AST · строки 198–247

```
200 Вызывает TempoOrSpeedChangedTriggerOutPin->AdvanceBlock()
202 Если (!*EnableInPin)
204   Завершает вызов без значения
207 Объявляет — const int32 NextTick = MidiClockInPin->GetNextMidiTickToProcess();
209 Объявляет — bool HasTempoSpeedOrTimeSigChange = false;
210 Если (MidiClockInPin->GetTempoAtEndOfBlock() != *CurrentTempoOutPin)
212   Записывает в HasTempoSpeedOrTimeSigChange значение true
213   Записывает в *CurrentTempoOutPin значение FMath::Max(kTinyTempoSpeed, MidiClockInPin->GetTempoAtEndOfBlock())
215 Если (MidiClockInPin->GetSpeedAtEndOfBlock() != *CurrentSpeedOutPin)
217   Записывает в HasTempoSpeedOrTimeSigChange значение true
218   Записывает в *CurrentSpeedOutPin значение FMath::Max(kTinyTempoSpeed, MidiClockInPin->GetSpeedAtEndOfBlock())
221 Объявляет — const ISongMapEvaluator& Map = MidiClockInPin->GetSongMapEvaluator();
222 Объявляет — const FTimeSignature* TimeSignature = Map.GetTimeSignatureAtTick(NextTick);
223 Если (ensure(TimeSignature))
225   Если (TimeSignature->Numerator != *CurrentTimeSigNumOutPin || TimeSignature->Denominator != *CurrentTimeSigDenomOutPin)
227     Записывает в HasTempoSpeedOrTimeSigChange значение true
228     Записывает в *CurrentTimeSigNumOutPin значение TimeSignature->Numerator
229     Записывает в *CurrentTimeSigDenomOutPin значение FMath::Max(1, TimeSignature->Denominator)
232   Если (NextTick != LastMidiTick)
234     Записывает в LastMidiTick значение NextTick
235     Объявляет — FMusicTimestamp CurrentTimestamp = Map.TickToMusicTimestamp(NextTick);
236     Записывает в *CurrentBarOutPin значение CurrentTimestamp.Bar
237     Записывает в *CurrentBeatOutPin значение CurrentTimestamp.Beat
241 Если (HasTempoSpeedOrTimeSigChange)
243   Вызывает TempoOrSpeedChangedTriggerOutPin->TriggerFrame(0)
244   Записывает в *CurrentSecondsPerQuarterNoteOutPin значение 1.0f / (*CurrentTempoOutPin) * 60.0f / (*CurrentSpeedOutPin)
245   Записывает в *CurrentSecondsPerBeatOutPin значение (*CurrentSecondsPerQuarterNoteOutPin) * 4.0f / ((float)*CurrentTimeSigDenomOutPin)
```

<a id="sym-658436"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 29 · function

```
const FNodeClassName & HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::GetClassName()
```

Границы Ctags · строки 29–33

```
31 Объявляет — static const FNodeClassName ClassName { HarmonixNodeNamespace, "MidiClockSubdivisionTrigger", "" };
32 Возвращает ClassName
```

<a id="sym-658437"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::GetCurrentMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 35 · function

```
int32 HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::GetCurrentMajorVersion()
```

AST · строки 35–38

```
37 Возвращает 0
```

<a id="sym-658438"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 43 · prototype

```
const FNodeClassMetadata & HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::GetNodeInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-658439"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 44 · prototype

```
const FVertexInterface & HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0659.md#sym-658454)

<a id="sym-658440"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 45 · prototype

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0659.md#sym-658455)

<a id="sym-658441"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::FMidiClockSubdivisionTriggerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 47 · prototype

```
HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::FMidiClockSubdivisionTriggerOperator(const FBuildOperatorParams & InParams,const FBoolReadRef & InEnabled,const FMidiClockReadRef & InMidiClock,const FInt32ReadRef & InGridSizeMult,const FEnumMidiClockSubdivisionQuantizationReadRef & InGridUnits,const FInt32ReadRef & InOffsetMult,const FEnumMidiClockSubdivisionQuantizationReadRef & InOffsetUnits)
```

[Разбор связанной реализации](symbols-0659.md#sym-658456)

<a id="sym-658442"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 56 · prototype

```
void HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658458)

<a id="sym-658443"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 57 · prototype

```
void HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658459)

<a id="sym-658444"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 59 · prototype

```
void HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::Reset(const FResetParams & ResetParams)
```

[Разбор связанной реализации](symbols-0659.md#sym-658460)

<a id="sym-658445"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 61 · prototype

```
void HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::Execute()
```

[Разбор связанной реализации](symbols-0659.md#sym-658461)

<a id="sym-658446"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 80 · function

```
HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::METASOUND_REGISTER_NODE(FMidiClockSubdivisionTriggerNode) const
```

Границы Ctags · строки 80–102

```
84 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = GetCurrentMajorVersion(); Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("MIDIClockSubdivisionTriggerNode_DisplayName", "MIDI Clock Subdivision Trigger"); Info.Description = METASOUND_LOCTEXT("MIDIClockSubdivisionTriggerNode_Description", "Watches a MIDI clock and outputs triggers at musical subdivisions."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
99 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
101 Возвращает Info
```

<a id="sym-658447"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::METASOUND_REGISTER_NODE::__anon4fd154230102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 85 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::METASOUND_REGISTER_NODE::__anon4fd154230102()
```

Лямбда AST · строки 85–97

```
84 Захват лямбды — []
86 Объявляет — FNodeClassMetadata Info;
87 Записывает в Info.ClassName значение GetClassName()
88 Записывает в Info.MajorVersion значение GetCurrentMajorVersion()
89 Записывает в Info.MinorVersion значение 1
90 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MIDIClockSubdivisionTriggerNode_DisplayName", "MIDI Clock Subdivision Trigger")
91 Записывает в Info.Description значение METASOUND_LOCTEXT("MIDIClockSubdivisionTriggerNode_Description", "Watches a MIDI clock and outputs triggers at musical subdivisions.")
92 Записывает в Info.Author значение PluginAuthor
93 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
94 Записывает в Info.DefaultInterface значение GetVertexInterface()
95 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
96 Возвращает Info
```

<a id="sym-658448"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 106 · prototype

```
HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiClock,CommonPinNames::Inputs::MidiClock)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658449"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 107 · prototype

```
HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Enable,CommonPinNames::Inputs::Enable)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658450"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 108 · prototype

```
HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(GridSizeUnits,CommonPinNames::Inputs::GridSizeUnits)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658451"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 109 · prototype

```
HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(GridSizeMult,CommonPinNames::Inputs::GridSizeMult)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658452"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 110 · prototype

```
HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(OffsetUnits,CommonPinNames::Inputs::OffsetUnits)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658453"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 111 · prototype

```
HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(OffsetMult,CommonPinNames::Inputs::OffsetMult)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658454"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 119 · function

```
const FVertexInterface & HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::GetVertexInterface()
```

Границы Ctags · строки 119–136

```
121 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiClock)), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<FEnumMidiClockSubdivisionQuantizationType>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::GridSizeUnits), (int32)EMidiClockSubdivisionQuantization::Beat), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::GridSizeMult), 1), TInputDataVertex<FEnumMidiClockSubdivisionQuantizationType>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::OffsetUnits), (int32)EMidiClockSubdivisionQuantization::Beat), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::OffsetMult), 0) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::TriggerOutput)) ) );
135 Возвращает Interface
```

<a id="sym-658455"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 138 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 138–157

```
140 Объявляет — const FMidiClockSubdivisionTriggerNode& TheNode = static_cast<const FMidiClockSubdivisionTriggerNode&>(InParams.Node);
142 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
143 Объявляет — FMidiClockReadRef InMidiClock = InputData.GetOrCreateDefaultDataReadReference<FMidiClock>(METASOUND_GET_PARAM_NAME(Inputs::MidiClock), InParams.OperatorSettings);
144 Объявляет — FBoolReadRef InEnabled = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(Inputs::Enable), InParams.OperatorSettings);
145 Объявляет — FEnumMidiClockSubdivisionQuantizationReadRef InGridSizeUnits = InputData.GetOrCreateDefaultDataReadReference<FEnumMidiClockSubdivisionQuantizationType>(METASOUND_GET_PARAM_NAME(Inputs::GridSizeUnits), InParams.OperatorSettings);
146 Объявляет — FInt32ReadRef InGridSizeMult = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(Inputs::GridSizeMult), InParams.OperatorSettings);
147 Объявляет — FEnumMidiClockSubdivisionQuantizationReadRef InOffsetUnits = InputData.GetOrCreateDefaultDataReadReference<FEnumMidiClockSubdivisionQuantizationType>(METASOUND_GET_PARAM_NAME(Inputs::OffsetUnits), InParams.OperatorSettings);
148 Объявляет — FInt32ReadRef InOffsetMult = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(Inputs::OffsetMult), InParams.OperatorSettings);
150 Возвращает MakeUnique<FMidiClockSubdivisionTriggerOperator>(InParams, InEnabled, InMidiClock, InGridSizeMult, InGridSizeUnits, InOffsetMult, InOffsetUnits)
```

<a id="sym-658456"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::FMidiClockSubdivisionTriggerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 159 · function

```
HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::FMidiClockSubdivisionTriggerOperator(const FBuildOperatorParams & InParams,const FBoolReadRef & InEnabled,const FMidiClockReadRef & InMidiClock,const FInt32ReadRef & InGridSizeMult,const FEnumMidiClockSubdivisionQuantizationReadRef & InGridUnits,const FInt32ReadRef & InOffsetMult,const FEnumMidiClockSubdivisionQuantizationReadRef & InOffsetUnits)
```

AST · строки 159–175

```
166 Инициализирует — : MidiClockInPin(InMidiClock) , EnableInPin(InEnabled) , GridSizeMultInPin(InGridSizeMult) , GridSizeUnitsInPin(InGridUnits) , GridOffsetMultInPin(InOffsetMult) , GridOffsetUnitsInPin(InOffsetUnits) , TriggerOutPin(FTriggerWriteRef::CreateNew(InParams.OperatorSettings))
174 Вызывает Reset(InParams)
```

<a id="sym-658457"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::~FMidiClockSubdivisionTriggerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 177 · function

```
HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::~FMidiClockSubdivisionTriggerOperator()
```

AST · строки 177–179

```
178 Пустое тело функции.
```

<a id="sym-658458"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 181 · function

```
void HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 181–191

```
183 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Enable), EnableInPin)
184 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::MidiClock), MidiClockInPin)
185 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::GridSizeMult), GridSizeMultInPin)
186 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::GridSizeUnits), GridSizeUnitsInPin)
187 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::OffsetMult), GridOffsetMultInPin)
188 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::OffsetUnits), GridOffsetUnitsInPin)
190 Вызывает PulseGenerator.Reset()
```

<a id="sym-658459"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 193 · function

```
void HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 193–196

```
195 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::TriggerOutput), TriggerOutPin)
```

<a id="sym-658460"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 198 · function

```
void HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::Reset(const FResetParams & ResetParams)
```

AST · строки 198–203

```
200 Вызывает TriggerOutPin->Reset()
202 Вызывает PulseGenerator.Reset()
```

<a id="sym-658461"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 205 · function

```
void HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::Execute()
```

AST · строки 205–226

```
208 Вызывает PulseGenerator.Enable(*EnableInPin)
209 Вызывает PulseGenerator.SetInterval({ *GridSizeUnitsInPin, *GridOffsetUnitsInPin, static_cast<uint16>(*GridSizeMultInPin), static_cast<uint16>(*GridOffsetMultInPin) })
216 Вызывает TriggerOutPin->AdvanceBlock()
217 Вызывает PulseGenerator.Process(*MidiClockInPin, [this](const Harmonix::Midi::Ops::FPulseGenerator::FPulseInfo& Pulse) { if (*EnableInPin) { TriggerOutPin->TriggerFrame(Pulse.BlockFrameIndex); } }, [](const Harmonix::Midi::Ops::FPulseGenerator::FPulseInfo&) {})
```

<a id="sym-658462"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::Execute::__anon4fd154230202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 219 · function

```
HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::Execute::__anon4fd154230202(const Harmonix::Midi::Ops::FPulseGenerator::FPulseInfo& Pulse)
```

Лямбда AST · строки 219–224

```
218 Захват лямбды — [this]
220 Если (*EnableInPin)
222   Вызывает TriggerOutPin->TriggerFrame(Pulse.BlockFrameIndex)
```

<a id="sym-658463"></a>

## HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::Execute::__anon4fd154230302

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockSubdivisionTriggerNode.cpp, строка 225 · function

```
HarmonixMetasound::Nodes::MidiClockSubdivisionTriggerNode::FMidiClockSubdivisionTriggerOperator::Execute::__anon4fd154230302(const Harmonix::Midi::Ops::FPulseGenerator::FPulseInfo&)
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — []
225 Пустое тело функции.
```

<a id="sym-658464"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockTimestampTriggerNode.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMidiClockTimestampTrigger,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-658465"></a>

## HarmonixMetasound::FMidiClockTimestampTriggerOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockTimestampTriggerNode.cpp, строка 33 · prototype

```
const FNodeClassMetadata & HarmonixMetasound::FMidiClockTimestampTriggerOperator::GetNodeInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-658466"></a>

## HarmonixMetasound::FMidiClockTimestampTriggerOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockTimestampTriggerNode.cpp, строка 34 · prototype

```
const FVertexInterface & HarmonixMetasound::FMidiClockTimestampTriggerOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0659.md#sym-658476)

<a id="sym-658467"></a>

## HarmonixMetasound::FMidiClockTimestampTriggerOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockTimestampTriggerNode.cpp, строка 35 · prototype

```
TUniquePtr<IOperator> HarmonixMetasound::FMidiClockTimestampTriggerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0659.md#sym-658477)

<a id="sym-658468"></a>

## HarmonixMetasound::FMidiClockTimestampTriggerOperator::FMidiClockTimestampTriggerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockTimestampTriggerNode.cpp, строка 37 · prototype

```
HarmonixMetasound::FMidiClockTimestampTriggerOperator::FMidiClockTimestampTriggerOperator(const FBuildOperatorParams & InParams,const FBoolReadRef & InEnabled,const FMidiClockReadRef & InMidiClock,const FMusicTimestampReadRef & InTimestamp,const FEnumMidiClockSubdivisionQuantizationReadRef & InQuanitizationUnit,const FBoolReadRef & InTriggerDuringSeek)
```

[Разбор связанной реализации](symbols-0659.md#sym-658478)

<a id="sym-658469"></a>

## HarmonixMetasound::FMidiClockTimestampTriggerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockTimestampTriggerNode.cpp, строка 45 · prototype

```
void HarmonixMetasound::FMidiClockTimestampTriggerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658480)

<a id="sym-658470"></a>

## HarmonixMetasound::FMidiClockTimestampTriggerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockTimestampTriggerNode.cpp, строка 46 · prototype

```
void HarmonixMetasound::FMidiClockTimestampTriggerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658481)

<a id="sym-658471"></a>

## HarmonixMetasound::FMidiClockTimestampTriggerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockTimestampTriggerNode.cpp, строка 48 · prototype

```
void HarmonixMetasound::FMidiClockTimestampTriggerOperator::Reset(const FResetParams & ResetParams)
```

[Разбор связанной реализации](symbols-0659.md#sym-658482)

<a id="sym-658472"></a>

## HarmonixMetasound::FMidiClockTimestampTriggerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockTimestampTriggerNode.cpp, строка 50 · prototype

```
void HarmonixMetasound::FMidiClockTimestampTriggerOperator::Execute()
```

[Разбор связанной реализации](symbols-0659.md#sym-658484)

<a id="sym-658473"></a>

## HarmonixMetasound::FMidiClockTimestampTriggerOperator::CalculateTriggerTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockTimestampTriggerNode.cpp, строка 69 · prototype

```
void HarmonixMetasound::FMidiClockTimestampTriggerOperator::CalculateTriggerTick()
```

[Разбор связанной реализации](symbols-0659.md#sym-658483)

<a id="sym-658474"></a>

## HarmonixMetasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockTimestampTriggerNode.cpp, строка 73 · function

```
HarmonixMetasound::METASOUND_REGISTER_NODE(FMidiClockTimestampTriggerNode) const
```

Границы Ctags · строки 73–95

```
77 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { HarmonixNodeNamespace, TEXT("MidiClockTimestampTrigger"), TEXT("")}; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("MIDIClockTimestampTriggerNode_DisplayName", "MIDI Clock Timestamp Trigger"); Info.Description = METASOUND_LOCTEXT("MIDIClockTimestampTriggerNode_Description", "Watches a MIDI clock and outputs a trigger at the specified musical timestamp. The floating point beat can optionally be quantized to a musical subdivision."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
92 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
94 Возвращает Info
```

<a id="sym-658475"></a>

## HarmonixMetasound::METASOUND_REGISTER_NODE::__anon347d78e80102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockTimestampTriggerNode.cpp, строка 78 · function

```
FNodeClassMetadata HarmonixMetasound::METASOUND_REGISTER_NODE::__anon347d78e80102()
```

Лямбда AST · строки 78–90

```
77 Захват лямбды — []
79 Объявляет — FNodeClassMetadata Info;
80 Записывает в Info.ClassName значение { HarmonixNodeNamespace, TEXT("MidiClockTimestampTrigger"), TEXT("")}
81 Записывает в Info.MajorVersion значение 1
82 Записывает в Info.MinorVersion значение 0
83 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MIDIClockTimestampTriggerNode_DisplayName", "MIDI Clock Timestamp Trigger")
84 Записывает в Info.Description значение METASOUND_LOCTEXT("MIDIClockTimestampTriggerNode_Description", "Watches a MIDI clock and outputs a trigger at the specified musical timestamp. The floating point beat can optionally be quantized to a musical subdivision.")
85 Записывает в Info.Author значение PluginAuthor
86 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
87 Записывает в Info.DefaultInterface значение GetVertexInterface()
88 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
89 Возвращает Info
```

<a id="sym-658476"></a>

## HarmonixMetasound::FMidiClockTimestampTriggerOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockTimestampTriggerNode.cpp, строка 103 · function

```
const FVertexInterface & HarmonixMetasound::FMidiClockTimestampTriggerOperator::GetVertexInterface()
```

Границы Ctags · строки 103–122

```
105 Объявляет — using namespace MidiClockTimestampTriggerPinNames;
106 Объявляет — using namespace CommonPinNames;
108 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiClock)), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<FMusicTimestamp>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Timestamp)), TInputDataVertex<FEnumMidiClockSubdivisionQuantizationType>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::QuantizationUnit), (int32)EMidiClockSubdivisionQuantization::None), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(TriggerDuringSeek), false) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(TriggerOutput)) ) );
121 Возвращает Interface
```

<a id="sym-658477"></a>

## HarmonixMetasound::FMidiClockTimestampTriggerOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockTimestampTriggerNode.cpp, строка 124 · function

```
TUniquePtr<IOperator> HarmonixMetasound::FMidiClockTimestampTriggerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 124–144

```
126 Объявляет — using namespace MidiClockTimestampTriggerPinNames;
127 Объявляет — using namespace CommonPinNames;
129 Объявляет — const FMidiClockTimestampTriggerNode& TheNode = static_cast<const FMidiClockTimestampTriggerNode&>(InParams.Node);
131 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
132 Объявляет — FMidiClockReadRef InMidiClock = InputData.GetOrCreateDefaultDataReadReference<FMidiClock>(METASOUND_GET_PARAM_NAME(Inputs::MidiClock), InParams.OperatorSettings);
133 Объявляет — FBoolReadRef InEnabled = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(Inputs::Enable), InParams.OperatorSettings);
134 Объявляет — FMusicTimestampReadRef InTimestamp = InputData.GetOrCreateDefaultDataReadReference<FMusicTimestamp>(METASOUND_GET_PARAM_NAME(Inputs::Timestamp), InParams.OperatorSettings);
135 Объявляет — FEnumMidiClockSubdivisionQuantizationReadRef InQuantizeUnits = InputData.GetOrCreateDefaultDataReadReference<FEnumMidiClockSubdivisionQuantizationType>(METASOUND_GET_PARAM_NAME(Inputs::QuantizationUnit), InParams.OperatorSettings);
136 Объявляет — FBoolReadRef InTriggerDuringSeek = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(TriggerDuringSeek), InParams.OperatorSettings);
138 Возвращает MakeUnique<FMidiClockTimestampTriggerOperator>(InParams, InEnabled, InMidiClock, InTimestamp, InQuantizeUnits, InTriggerDuringSeek)
```

<a id="sym-658478"></a>

## HarmonixMetasound::FMidiClockTimestampTriggerOperator::FMidiClockTimestampTriggerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockTimestampTriggerNode.cpp, строка 146 · function

```
HarmonixMetasound::FMidiClockTimestampTriggerOperator::FMidiClockTimestampTriggerOperator(const FBuildOperatorParams & InParams,const FBoolReadRef & InEnabled,const FMidiClockReadRef & InMidiClock,const FMusicTimestampReadRef & InTimestamp,const FEnumMidiClockSubdivisionQuantizationReadRef & InQuanitizationUnit,const FBoolReadRef & InTriggerDuringSeek)
```

AST · строки 146–161

```
153 Инициализирует — : MidiClockInPin(InMidiClock) , EnableInPin(InEnabled) , TimestampInPin(InTimestamp) , QuantizeUnitInPin(InQuanitizationUnit) , TriggerDuringSeekInPin(InTriggerDuringSeek) , TriggerOutPin(FTriggerWriteRef::CreateNew(InParams.OperatorSettings))
160 Вызывает Reset(InParams)
```

<a id="sym-658479"></a>

## HarmonixMetasound::FMidiClockTimestampTriggerOperator::~FMidiClockTimestampTriggerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockTimestampTriggerNode.cpp, строка 163 · function

```
HarmonixMetasound::FMidiClockTimestampTriggerOperator::~FMidiClockTimestampTriggerOperator()
```

AST · строки 163–165

```
164 Пустое тело функции.
```

<a id="sym-658480"></a>

## HarmonixMetasound::FMidiClockTimestampTriggerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockTimestampTriggerNode.cpp, строка 167 · function

```
void HarmonixMetasound::FMidiClockTimestampTriggerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 167–177

```
169 Объявляет — using namespace CommonPinNames;
170 Объявляет — using namespace MidiClockTimestampTriggerPinNames;
172 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Enable), EnableInPin)
173 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::MidiClock), MidiClockInPin)
174 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Timestamp), TimestampInPin)
175 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::QuantizationUnit), QuantizeUnitInPin)
176 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(TriggerDuringSeek), TriggerDuringSeekInPin)
```

<a id="sym-658481"></a>

## HarmonixMetasound::FMidiClockTimestampTriggerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockTimestampTriggerNode.cpp, строка 179 · function

```
void HarmonixMetasound::FMidiClockTimestampTriggerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 179–182

```
181 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(MidiClockTimestampTriggerPinNames::TriggerOutput), TriggerOutPin)
```

<a id="sym-658482"></a>

## HarmonixMetasound::FMidiClockTimestampTriggerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockTimestampTriggerNode.cpp, строка 184 · function

```
void HarmonixMetasound::FMidiClockTimestampTriggerOperator::Reset(const FResetParams & ResetParams)
```

AST · строки 184–192

```
186 Вызывает TriggerOutPin->Reset()
188 Записывает в CurrentTimestamp значение *TimestampInPin
190 Записывает в TriggerTick значение 0
191 Вызывает CalculateTriggerTick()
```

<a id="sym-658483"></a>

## HarmonixMetasound::FMidiClockTimestampTriggerOperator::CalculateTriggerTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockTimestampTriggerNode.cpp, строка 194 · function

```
void HarmonixMetasound::FMidiClockTimestampTriggerOperator::CalculateTriggerTick()
```

AST · строки 194–198

```
196 Объявляет — const ISongMapEvaluator& Map = MidiClockInPin->GetSongMapEvaluator();
197 Записывает в TriggerTick значение Map.CalculateMidiTick(CurrentTimestamp, Quantize)
```

<a id="sym-658484"></a>

## HarmonixMetasound::FMidiClockTimestampTriggerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiClockTimestampTriggerNode.cpp, строка 200 · function

```
void HarmonixMetasound::FMidiClockTimestampTriggerOperator::Execute()
```

AST · строки 200–238

```
202 Вызывает TriggerOutPin->AdvanceBlock()
205 Если (CurrentTimestamp != *TimestampInPin || Quantize != *QuantizeUnitInPin)
207   Записывает в CurrentTimestamp значение *TimestampInPin
208   Записывает в Quantize значение *QuantizeUnitInPin
209   Вызывает CalculateTriggerTick()
212 Если (*EnableInPin)
214   Перебор — for (const FMidiClockEvent& ClockEvent : MidiClockInPin->GetMidiClockEventsInBlock())
216     Объявляет — using namespace MidiClockMessageTypes;
218     Объявляет — bool ShouldTrigger = false;
220     Если (const FAdvance* AsAdvance = ClockEvent.TryGet<FAdvance>())
222       Записывает в ShouldTrigger значение AsAdvance->FirstTickToProcess <= TriggerTick && TriggerTick <= AsAdvance->LastTickToProcess()
224     Иначе
224       Если (const FSeek* AsSeekTo = ClockEvent.TryGet<FSeek>())
226         Если (*TriggerDuringSeekInPin)
228           Записывает в ShouldTrigger значение AsSeekTo->LastTickProcessedBeforeSeek < TriggerTick && AsSeekTo->NewNextTick > TriggerTick
232     Если (ShouldTrigger)
234       Вызывает TriggerOutPin->TriggerFrame(ClockEvent.BlockFrameIndex)
```

<a id="sym-658485"></a>

## HarmonixMetasound::Nodes::MidiNoteFilter::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteFilterNode.cpp, строка 17 · function

```
Metasound::FNodeClassName HarmonixMetasound::Nodes::MidiNoteFilter::GetClassName()
```

AST · строки 17–20

```
19 Возвращает { HarmonixNodeNamespace, TEXT("MidiNoteFilterNode"), ""}
```

<a id="sym-658486"></a>

## HarmonixMetasound::Nodes::MidiNoteFilter::GetCurrentMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteFilterNode.cpp, строка 22 · function

```
int32 HarmonixMetasound::Nodes::MidiNoteFilter::GetCurrentMajorVersion()
```

AST · строки 22–25

```
24 Возвращает 0
```

<a id="sym-658487"></a>

## HarmonixMetasound::Nodes::MidiNoteFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteFilterNode.cpp, строка 29 · prototype

```
HarmonixMetasound::Nodes::MidiNoteFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Enable,CommonPinNames::Inputs::Enable)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658488"></a>

## HarmonixMetasound::Nodes::MidiNoteFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteFilterNode.cpp, строка 30 · prototype

```
HarmonixMetasound::Nodes::MidiNoteFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiStream,CommonPinNames::Inputs::MidiStream)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658489"></a>

## HarmonixMetasound::Nodes::MidiNoteFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteFilterNode.cpp, строка 31 · prototype

```
HarmonixMetasound::Nodes::MidiNoteFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MinNoteNumber,CommonPinNames::Inputs::MinMidiNote)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658490"></a>

## HarmonixMetasound::Nodes::MidiNoteFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteFilterNode.cpp, строка 32 · prototype

```
HarmonixMetasound::Nodes::MidiNoteFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MaxNoteNumber,CommonPinNames::Inputs::MaxMidiNote)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658491"></a>

## HarmonixMetasound::Nodes::MidiNoteFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteFilterNode.cpp, строка 33 · prototype

```
HarmonixMetasound::Nodes::MidiNoteFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MinVelocity,CommonPinNames::Inputs::MinMidiVelocity)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658492"></a>

## HarmonixMetasound::Nodes::MidiNoteFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteFilterNode.cpp, строка 34 · prototype

```
HarmonixMetasound::Nodes::MidiNoteFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MaxVelocity,CommonPinNames::Inputs::MaxMidiVelocity)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658493"></a>

## HarmonixMetasound::Nodes::MidiNoteFilter::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteFilterNode.cpp, строка 40 · prototype

```
HarmonixMetasound::Nodes::MidiNoteFilter::Outputs::DEFINE_METASOUND_PARAM_ALIAS(MidiStream,CommonPinNames::Outputs::MidiStream)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658494"></a>

## HarmonixMetasound::Nodes::MidiNoteFilter::FMidiNoteFilterOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteFilterNode.cpp, строка 46 · function

```
const Metasound::FVertexInterface & HarmonixMetasound::Nodes::MidiNoteFilter::FMidiNoteFilterOperator::GetVertexInterface()
```

Границы Ctags · строки 46–74

```
48 Объявляет — auto InitVertexInterface = []() -> Metasound::FVertexInterface { using namespace Metasound; const Harmonix::Midi::Ops::FMidiNoteFilter FilterForDefaults; return { FInputVertexInterface { TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiStream)), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MinNoteNumber), static_cast<int32>(FilterForDefaults.MinNoteNumber.Get())), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MaxNoteNumber), static_cast<int32>(FilterForDefaults.MaxNoteNumber.Get())), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MinVelocity), static_cast<int32>(FilterForDefaults.MinVelocity.Get())), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MaxVelocity), static_cast<int32>(FilterForDefaults.MaxVelocity.Get())), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::IncludeOtherEvents), FilterForDefaults.IncludeOtherEvents.Get()), }, FOutputVertexInterface { TOutputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::MidiStream)) } }; };
72 Объявляет — static const Metasound::FVertexInterface Interface = InitVertexInterface();
73 Возвращает Interface
```

<a id="sym-658495"></a>

## HarmonixMetasound::Nodes::MidiNoteFilter::FMidiNoteFilterOperator::GetVertexInterface::__anon60588ff00102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteFilterNode.cpp, строка 49 · function

```
Metasound::FVertexInterface HarmonixMetasound::Nodes::MidiNoteFilter::FMidiNoteFilterOperator::GetVertexInterface::__anon60588ff00102()
```

Лямбда AST · строки 49–70

```
48 Захват лямбды — []
50 Объявляет — using namespace Metasound;
52 Объявляет — const Harmonix::Midi::Ops::FMidiNoteFilter FilterForDefaults;
54 Возвращает { FInputVertexInterface { TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiStream)), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MinNoteNumber), static_cast<int32>(FilterForDefaults.MinNoteNumber.Get())), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MaxNoteNumber), static_cast<int32>(FilterForDefaults.MaxNoteNumber.Get())), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MinVelocity), static_cast<int32>(FilterForDefaults.MinVelocity.Get())), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MaxVelocity), static_cast<int32>(FilterForDefaults.MaxVelocity.Get())), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::IncludeOtherEvents), FilterForDefaults.IncludeOtherEvents.Get()), }, FOutputVertexInterface { TOutputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::MidiStream)) } }
```

<a id="sym-658496"></a>

## HarmonixMetasound::Nodes::MidiNoteFilter::FMidiNoteFilterOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteFilterNode.cpp, строка 76 · function

```
const Metasound::FNodeClassMetadata & HarmonixMetasound::Nodes::MidiNoteFilter::FMidiNoteFilterOperator::GetNodeInfo()
```

Границы Ctags · строки 76–96

```
78 Объявляет — auto InitNodeInfo = []() -> Metasound::FNodeClassMetadata { Metasound::FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("MidiNoteFilterNode_DisplayName", "MIDI Note Filter"); Info.Description = METASOUND_LOCTEXT("MidiNoteFilterNode_Description", "Passes through MIDI notes based on note number and velocity"); Info.Author = Metasound::PluginAuthor; Info.PromptIfMissing = Metasound::PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, Metasound::NodeCategories::Music }; return Info; };
93 Объявляет — static const Metasound::FNodeClassMetadata Info = InitNodeInfo();
95 Возвращает Info
```

<a id="sym-658497"></a>

## HarmonixMetasound::Nodes::MidiNoteFilter::FMidiNoteFilterOperator::GetNodeInfo::__anon60588ff00202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteFilterNode.cpp, строка 79 · function

```
Metasound::FNodeClassMetadata HarmonixMetasound::Nodes::MidiNoteFilter::FMidiNoteFilterOperator::GetNodeInfo::__anon60588ff00202()
```

Лямбда AST · строки 79–91

```
78 Захват лямбды — []
80 Объявляет — Metasound::FNodeClassMetadata Info;
81 Записывает в Info.ClassName значение GetClassName()
82 Записывает в Info.MajorVersion значение 0
83 Записывает в Info.MinorVersion значение 1
84 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MidiNoteFilterNode_DisplayName", "MIDI Note Filter")
85 Записывает в Info.Description значение METASOUND_LOCTEXT("MidiNoteFilterNode_Description", "Passes through MIDI notes based on note number and velocity")
86 Записывает в Info.Author значение Metasound::PluginAuthor
87 Записывает в Info.PromptIfMissing значение Metasound::PluginNodeMissingPrompt
88 Записывает в Info.DefaultInterface значение GetVertexInterface()
89 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, Metasound::NodeCategories::Music }
90 Возвращает Info
```

<a id="sym-658498"></a>

## HarmonixMetasound::Nodes::MidiNoteFilter::FMidiNoteFilterOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteFilterNode.cpp, строка 114 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::MidiNoteFilter::FMidiNoteFilterOperator::CreateOperator(const Metasound::FBuildOperatorParams & InParams,Metasound::FBuildResults & OutResults)
```

AST · строки 114–136

```
116 Объявляет — const Metasound::FOperatorSettings& OperatorSettings = InParams.OperatorSettings;
117 Объявляет — const Metasound::FInputVertexInterfaceData& InputData = InParams.InputData;
119 Объявляет — FInputs Inputs { InputData.GetOrCreateDefaultDataReadReference<bool>(Inputs::EnableName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FMidiStream>(Inputs::MidiStreamName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<int32>(Inputs::MinNoteNumberName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<int32>(Inputs::MaxNoteNumberName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<int32>(Inputs::MinVelocityName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<int32>(Inputs::MaxVelocityName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<bool>(Inputs::IncludeOtherEventsName, OperatorSettings) };
130 Объявляет — FOutputs Outputs { FMidiStreamWriteRef::CreateNew() };
135 Возвращает MakeUnique<FMidiNoteFilterOperator>(InParams, MoveTemp(Inputs), MoveTemp(Outputs))
```

<a id="sym-658499"></a>

## HarmonixMetasound::Nodes::MidiNoteFilter::FMidiNoteFilterOperator::FMidiNoteFilterOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteFilterNode.cpp, строка 138 · function

```
HarmonixMetasound::Nodes::MidiNoteFilter::FMidiNoteFilterOperator::FMidiNoteFilterOperator(const Metasound::FBuildOperatorParams & Params,FInputs && InInputs,FOutputs && InOutputs)
```

AST · строки 138–143

```
139 Инициализирует — : Inputs(MoveTemp(InInputs)) , Outputs(MoveTemp(InOutputs))
142 Вызывает Reset(Params)
```

<a id="sym-658500"></a>

## HarmonixMetasound::Nodes::MidiNoteFilter::FMidiNoteFilterOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteFilterNode.cpp, строка 145 · function

```
void HarmonixMetasound::Nodes::MidiNoteFilter::FMidiNoteFilterOperator::BindInputs(Metasound::FInputVertexInterfaceData & InVertexData)
```

AST · строки 145–154

```
147 Вызывает InVertexData.BindReadVertex(Inputs::EnableName, Inputs.Enabled)
148 Вызывает InVertexData.BindReadVertex(Inputs::MidiStreamName, Inputs.MidiStream)
149 Вызывает InVertexData.BindReadVertex(Inputs::MinNoteNumberName, Inputs.MinNoteNumber)
150 Вызывает InVertexData.BindReadVertex(Inputs::MaxNoteNumberName, Inputs.MaxNoteNumber)
151 Вызывает InVertexData.BindReadVertex(Inputs::MinVelocityName, Inputs.MinVelocity)
152 Вызывает InVertexData.BindReadVertex(Inputs::MaxVelocityName, Inputs.MaxVelocity)
153 Вызывает InVertexData.BindReadVertex(Inputs::IncludeOtherEventsName, Inputs.IncludeOtherEvents)
```

<a id="sym-658501"></a>

## HarmonixMetasound::Nodes::MidiNoteFilter::FMidiNoteFilterOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteFilterNode.cpp, строка 156 · function

```
void HarmonixMetasound::Nodes::MidiNoteFilter::FMidiNoteFilterOperator::BindOutputs(Metasound::FOutputVertexInterfaceData & InVertexData)
```

Передаёт управление InVertexData.BindReadVertex с аргументами Outputs::MidiStreamName, Outputs.MidiStream. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает InVertexData.BindReadVertex(Outputs::MidiStreamName, Outputs.MidiStream)
```

<a id="sym-658502"></a>

## HarmonixMetasound::Nodes::MidiNoteFilter::FMidiNoteFilterOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteFilterNode.cpp, строка 161 · function

```
void HarmonixMetasound::Nodes::MidiNoteFilter::FMidiNoteFilterOperator::Reset(const FResetParams &)
```

AST · строки 161–163

```
162 Пустое тело функции.
```

<a id="sym-658503"></a>

## HarmonixMetasound::Nodes::MidiNoteFilter::FMidiNoteFilterOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteFilterNode.cpp, строка 165 · function

```
void HarmonixMetasound::Nodes::MidiNoteFilter::FMidiNoteFilterOperator::Execute()
```

AST · строки 165–179

```
167 Записывает в Filter.MinNoteNumber значение *Inputs.MinNoteNumber
168 Записывает в Filter.MaxNoteNumber значение *Inputs.MaxNoteNumber
169 Записывает в Filter.MinVelocity значение *Inputs.MinVelocity
170 Записывает в Filter.MaxVelocity значение *Inputs.MaxVelocity
171 Вызывает Filter.IncludeOtherEvents.Set(*Inputs.IncludeOtherEvents)
173 Вызывает Outputs.MidiStream->PrepareBlock()
175 Если (*Inputs.Enabled)
177   Вызывает Filter.Process(*Inputs.MidiStream, *Outputs.MidiStream)
```

<a id="sym-658504"></a>

## HarmonixMetasound::Nodes::MidiNoteGeneratorNode::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteGeneratorNode.cpp, строка 25 · function

```
const FNodeClassName & HarmonixMetasound::Nodes::MidiNoteGeneratorNode::GetClassName()
```

Границы Ctags · строки 25–29

```
27 Объявляет — static const FNodeClassName ClassName{ HarmonixNodeNamespace, TEXT("MidiNoteGenerator"), TEXT("")};
28 Возвращает ClassName
```

<a id="sym-658505"></a>

## HarmonixMetasound::Nodes::MidiNoteGeneratorNode::GetCurrentMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteGeneratorNode.cpp, строка 31 · function

```
int32 HarmonixMetasound::Nodes::MidiNoteGeneratorNode::GetCurrentMajorVersion()
```

AST · строки 31–34

```
33 Возвращает 1
```

<a id="sym-658506"></a>

## HarmonixMetasound::Nodes::MidiNoteGeneratorNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteGeneratorNode.cpp, строка 38 · prototype

```
HarmonixMetasound::Nodes::MidiNoteGeneratorNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiClock,CommonPinNames::Inputs::MidiClock)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658507"></a>

## HarmonixMetasound::Nodes::MidiNoteGeneratorNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteGeneratorNode.cpp, строка 39 · prototype

```
HarmonixMetasound::Nodes::MidiNoteGeneratorNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiChannelNumber,CommonPinNames::Inputs::MidiChannelNumber)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658508"></a>

## HarmonixMetasound::Nodes::MidiNoteGeneratorNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteGeneratorNode.cpp, строка 44 · prototype

```
HarmonixMetasound::Nodes::MidiNoteGeneratorNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS(MidiStream,CommonPinNames::Outputs::MidiStream)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658509"></a>

## HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteGeneratorNode.cpp, строка 66 · function

```
const FNodeClassMetadata & HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::GetNodeInfo()
```

Границы Ctags · строки 66–86

```
68 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("MIDINoteGenerator_DisplayName", "MIDI Note Generator"); Info.Description = METASOUND_LOCTEXT("MIDINoteGenerator_Description", "Generator MIDI Note On/Off events base on input trigger"); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
83 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
85 Возвращает Info
```

<a id="sym-658510"></a>

## HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::GetNodeInfo::__anon655cd8310102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteGeneratorNode.cpp, строка 69 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::GetNodeInfo::__anon655cd8310102()
```

Лямбда AST · строки 69–81

```
68 Захват лямбды — []
70 Объявляет — FNodeClassMetadata Info;
71 Записывает в Info.ClassName значение GetClassName()
72 Записывает в Info.MajorVersion значение 1
73 Записывает в Info.MinorVersion значение 0
74 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MIDINoteGenerator_DisplayName", "MIDI Note Generator")
75 Записывает в Info.Description значение METASOUND_LOCTEXT("MIDINoteGenerator_Description", "Generator MIDI Note On/Off events base on input trigger")
76 Записывает в Info.Author значение PluginAuthor
77 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
78 Записывает в Info.DefaultInterface значение GetVertexInterface()
79 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
80 Возвращает Info
```

<a id="sym-658511"></a>

## HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteGeneratorNode.cpp, строка 88 · function

```
const FVertexInterface & HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::GetVertexInterface()
```

Границы Ctags · строки 88–106

```
90 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiClock)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::TriggerNote)), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::TrackNumber), 1), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiChannelNumber), 1), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiNote), 60), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiVelocity), 127), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::NoteOffDelay)) ), FOutputVertexInterface( TOutputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::MidiStream)) ) );
105 Возвращает Interface
```

<a id="sym-658512"></a>

## HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteGeneratorNode.cpp, строка 108 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults &)
```

AST · строки 108–130

```
110 Объявляет — using namespace CommonPinNames;
112 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
113 Объявляет — FInputs Inputs { InputData.GetOrCreateDefaultDataReadReference<FMidiClock>(METASOUND_GET_PARAM_NAME(Inputs::MidiClock), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(Inputs::TriggerNote), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(Inputs::TrackNumber), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(Inputs::MidiChannelNumber), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(Inputs::MidiNote), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(Inputs::MidiVelocity), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(Inputs::NoteOffDelay), InParams.OperatorSettings), };
124 Объявляет — FOutputs Outputs { FMidiStreamWriteRef::CreateNew() };
129 Возвращает MakeUnique<FMidiNoteGeneratorOperator>(InParams, MoveTemp(Inputs), MoveTemp(Outputs))
```

<a id="sym-658513"></a>

## HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::FMidiNoteGeneratorOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteGeneratorNode.cpp, строка 132 · function

```
HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::FMidiNoteGeneratorOperator(const FBuildOperatorParams & InParams,FInputs && InInputs,FOutputs && InOutputs)
```

AST · строки 132–139

```
133 Инициализирует — : Inputs(MoveTemp(InInputs)) , Outputs(MoveTemp(InOutputs)) , FramesPerBlock(InParams.OperatorSettings.GetNumFramesPerBlock()) , SampleRate(InParams.OperatorSettings.GetSampleRate())
137 Пустое тело функции.
```

<a id="sym-658514"></a>

## HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteGeneratorNode.cpp, строка 141 · function

```
void HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 141–150

```
143 Вызывает InVertexData.BindReadVertex(Inputs::MidiClockName, Inputs.MidiClock)
144 Вызывает InVertexData.BindReadVertex(Inputs::TriggerNoteName, Inputs.NoteOnTrigger)
145 Вызывает InVertexData.BindReadVertex(Inputs::TrackNumberName, Inputs.TrackNumber)
146 Вызывает InVertexData.BindReadVertex(Inputs::MidiChannelNumberName, Inputs.ChannelNumber)
147 Вызывает InVertexData.BindReadVertex(Inputs::MidiNoteName, Inputs.MidiNote)
148 Вызывает InVertexData.BindReadVertex(Inputs::MidiVelocityName, Inputs.MidiVelocity)
149 Вызывает InVertexData.BindReadVertex(Inputs::NoteOffDelayName, Inputs.NoteOffDelay)
```

<a id="sym-658515"></a>

## HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteGeneratorNode.cpp, строка 152 · function

```
void HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

Передаёт управление InVertexData.BindReadVertex с аргументами Outputs::MidiStreamName, Outputs.MidiStream. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает InVertexData.BindReadVertex(Outputs::MidiStreamName, Outputs.MidiStream)
```

<a id="sym-658516"></a>

## HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteGeneratorNode.cpp, строка 157 · function

```
void HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление MidiNoteTriggerCounters.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает MidiNoteTriggerCounters.Reset()
```

<a id="sym-658517"></a>

## HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteGeneratorNode.cpp, строка 162 · function

```
void HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::Execute()
```

AST · строки 162–215

```
164 Вызывает Outputs.MidiStream->PrepareBlock()
166 Объявляет — int32 TrackNumber = *Inputs.TrackNumber;
167 Цикл — for (int32 Idx = MidiNoteTriggerCounters.Num() - 1; Idx >= 0; --Idx)
169   Объявляет — FMidiNoteTriggerCounter& Counter = MidiNoteTriggerCounters[Idx];
170   Если (Counter.SampleCount < FramesPerBlock)
172     Объявляет — uint8 Channel;
173     Объявляет — uint8 MidiNote;
174     Вызывает Counter.MidiVoiceId.GetChannelAndNote(Channel, MidiNote)
175     Объявляет — FMidiMsg Msg = FMidiMsg::CreateNoteOff(Channel, MidiNote);
176     Объявляет — int32 EventTick = Inputs.MidiClock->GetNextTickToProcessAtBlockFrame(Counter.SampleCount);
177     Объявляет — FMidiStreamEvent MidiStreamEvent = FMidiStreamEvent(&MidiVoiceIdGenerator, Msg);
178     Записывает в MidiStreamEvent.BlockSampleFrameIndex значение Counter.SampleCount
179     Записывает в MidiStreamEvent.AuthoredMidiTick значение EventTick
180     Записывает в MidiStreamEvent.CurrentMidiTick значение EventTick
181     Записывает в MidiStreamEvent.TrackIndex значение TrackNumber
182     Вызывает Outputs.MidiStream->InsertMidiEvent(MidiStreamEvent)
183     Вызывает MidiNoteTriggerCounters.RemoveAtSwap(Idx)
185   Иначе
187     Обновляет Counter.SampleCount операцией -= с FramesPerBlock
191 Объявляет — int32 Channel = *Inputs.ChannelNumber;
192 Объявляет — int32 MidiNote = FMath::Clamp(*Inputs.MidiNote, Harmonix::Midi::Constants::GMinNote, Harmonix::Midi::Constants::GMaxNote);
193 Объявляет — int32 MidiVelocity = FMath::Clamp(*Inputs.MidiVelocity, Harmonix::Midi::Constants::GMinVelocity, Harmonix::Midi::Constants::GMaxVelocity);
194 Вызывает Inputs.NoteOnTrigger->ExecuteBlock([](int32, int32){}, [this, MidiNote, MidiVelocity, Channel, TrackNumber](int32 StartFrame, int32 EndFrame) { int32 EventTick = Inputs.MidiClock->GetNextTickToProcessAtBlockFrame(StartFrame); FMidiMsg Msg = FMidiMsg::CreateNoteOn(Channel, MidiNote, MidiVelocity); FMidiStreamEvent MidiStreamEvent = FMidiStreamEvent(&MidiVoiceIdGenerator, Msg); FMidiVoiceId MidiVoiceId = MidiStreamEvent.GetVoiceId(); MidiStreamEvent.BlockSampleFrameIndex = StartFrame; MidiStreamEvent.AuthoredMidiTick = EventTick; MidiStreamEvent.CurrentMidiTick = EventTick; MidiStreamEvent.TrackIndex = TrackNumber; Outputs.MidiStream->InsertMidiEvent(MidiStreamEvent); MidiNoteTriggerCounters.RemoveAll([MidiVoiceId](const FMidiNoteTriggerCounter& Counter) { return Counter.MidiVoiceId == MidiVoiceId; }); float NoteOffDelay = FMath::Max(*Inputs.NoteOffDelay, 0.01f); if (NoteOffDelay >= 0.0f) { FSampleCount SampleCount = StartFrame + NoteOffDelay * SampleRate; MidiNoteTriggerCounters.Add({ MidiVoiceId, SampleCount }); } })
```

<a id="sym-658518"></a>

## HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::Execute::__anon655cd8310202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteGeneratorNode.cpp, строка 194 · function

```
HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::Execute::__anon655cd8310202(int32, int32)
```

Лямбда AST · строки 194–194

```
194 Захват лямбды — []
194 Пустое тело функции.
```

<a id="sym-658519"></a>

## HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::Execute::__anon655cd8310302

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteGeneratorNode.cpp, строка 195 · function

```
HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::Execute::__anon655cd8310302(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 195–214

```
194 Захват лямбды — [this, MidiNote, MidiVelocity, Channel, TrackNumber]
196 Объявляет — int32 EventTick = Inputs.MidiClock->GetNextTickToProcessAtBlockFrame(StartFrame);
197 Объявляет — FMidiMsg Msg = FMidiMsg::CreateNoteOn(Channel, MidiNote, MidiVelocity);
198 Объявляет — FMidiStreamEvent MidiStreamEvent = FMidiStreamEvent(&MidiVoiceIdGenerator, Msg);
199 Объявляет — FMidiVoiceId MidiVoiceId = MidiStreamEvent.GetVoiceId();
200 Записывает в MidiStreamEvent.BlockSampleFrameIndex значение StartFrame
201 Записывает в MidiStreamEvent.AuthoredMidiTick значение EventTick
202 Записывает в MidiStreamEvent.CurrentMidiTick значение EventTick
203 Записывает в MidiStreamEvent.TrackIndex значение TrackNumber
204 Вызывает Outputs.MidiStream->InsertMidiEvent(MidiStreamEvent)
206 Вызывает MidiNoteTriggerCounters.RemoveAll([MidiVoiceId](const FMidiNoteTriggerCounter& Counter) { return Counter.MidiVoiceId == MidiVoiceId; })
208 Объявляет — float NoteOffDelay = FMath::Max(*Inputs.NoteOffDelay, 0.01f);
209 Если (NoteOffDelay >= 0.0f)
211   Объявляет — FSampleCount SampleCount = StartFrame + NoteOffDelay * SampleRate;
212   Вызывает MidiNoteTriggerCounters.Add({ MidiVoiceId, SampleCount })
```

<a id="sym-658520"></a>

## HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::Execute::__anon655cd8310302::__anon655cd8310402

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteGeneratorNode.cpp, строка 206 · function

```
HarmonixMetasound::Nodes::MidiNoteGeneratorNode::FMidiNoteGeneratorOperator::Execute::__anon655cd8310302::__anon655cd8310402(const FMidiNoteTriggerCounter& Counter)
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — [MidiVoiceId]
206 Возвращает Counter.MidiVoiceId == MidiVoiceId
```

<a id="sym-658521"></a>

## HarmonixMetasound::Nodes::MidiNoteGeneratorNode::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteGeneratorNode.cpp, строка 237 · prototype

```
HarmonixMetasound::Nodes::MidiNoteGeneratorNode::METASOUND_REGISTER_NODE(FMidiNoteGeneratorNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-658522"></a>

## HarmonixMetasound::Nodes::MidiNoteTriggerNode::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteTriggerNode.cpp, строка 25 · function

```
const FNodeClassName & HarmonixMetasound::Nodes::MidiNoteTriggerNode::GetClassName()
```

Границы Ctags · строки 25–29

```
27 Объявляет — static const FNodeClassName ClassName{ HarmonixNodeNamespace, TEXT("MidiNoteTrigger"), TEXT("")};
28 Возвращает ClassName
```

<a id="sym-658523"></a>

## HarmonixMetasound::Nodes::MidiNoteTriggerNode::GetCurrentMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteTriggerNode.cpp, строка 31 · function

```
int32 HarmonixMetasound::Nodes::MidiNoteTriggerNode::GetCurrentMajorVersion()
```

AST · строки 31–34

```
33 Возвращает 1
```

<a id="sym-658524"></a>

## HarmonixMetasound::Nodes::MidiNoteTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteTriggerNode.cpp, строка 38 · prototype

```
HarmonixMetasound::Nodes::MidiNoteTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Enable,CommonPinNames::Inputs::Enable)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658525"></a>

## HarmonixMetasound::Nodes::MidiNoteTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteTriggerNode.cpp, строка 39 · prototype

```
HarmonixMetasound::Nodes::MidiNoteTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiStream,CommonPinNames::Inputs::MidiStream)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658526"></a>

## HarmonixMetasound::Nodes::MidiNoteTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteTriggerNode.cpp, строка 44 · prototype

```
HarmonixMetasound::Nodes::MidiNoteTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS(NoteOnTrigger,CommonPinNames::Outputs::NoteOn)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658527"></a>

## HarmonixMetasound::Nodes::MidiNoteTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteTriggerNode.cpp, строка 45 · prototype

```
HarmonixMetasound::Nodes::MidiNoteTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS(NoteOffTrigger,CommonPinNames::Outputs::NoteOff)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658528"></a>

## HarmonixMetasound::Nodes::MidiNoteTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteTriggerNode.cpp, строка 46 · prototype

```
HarmonixMetasound::Nodes::MidiNoteTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS(MidiNoteNumber,CommonPinNames::Outputs::MidiNoteNumber)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658529"></a>

## HarmonixMetasound::Nodes::MidiNoteTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteTriggerNode.cpp, строка 47 · prototype

```
HarmonixMetasound::Nodes::MidiNoteTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS(MidiVelocity,CommonPinNames::Outputs::MidiVelocity)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658530"></a>

## HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteTriggerNode.cpp, строка 53 · function

```
const FNodeClassMetadata & HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::GetNodeInfo()
```

Границы Ctags · строки 53–73

```
55 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("MIDINoteTriggerNodeV1_DisplayName", "MIDI Note Trigger"); Info.Description = METASOUND_LOCTEXT("MIDINoteTriggerNodeV1_Description", "Outputs triggers and info for incoming MIDI notes."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
70 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
72 Возвращает Info
```

<a id="sym-658531"></a>

## HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::GetNodeInfo::__anon1780aa1e0102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteTriggerNode.cpp, строка 56 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::GetNodeInfo::__anon1780aa1e0102()
```

Лямбда AST · строки 56–68

```
55 Захват лямбды — []
57 Объявляет — FNodeClassMetadata Info;
58 Записывает в Info.ClassName значение GetClassName()
59 Записывает в Info.MajorVersion значение 1
60 Записывает в Info.MinorVersion значение 0
61 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MIDINoteTriggerNodeV1_DisplayName", "MIDI Note Trigger")
62 Записывает в Info.Description значение METASOUND_LOCTEXT("MIDINoteTriggerNodeV1_Description", "Outputs triggers and info for incoming MIDI notes.")
63 Записывает в Info.Author значение PluginAuthor
64 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
65 Записывает в Info.DefaultInterface значение GetVertexInterface()
66 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
67 Возвращает Info
```

<a id="sym-658532"></a>

## HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteTriggerNode.cpp, строка 75 · function

```
const FVertexInterface & HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::GetVertexInterface()
```

Границы Ctags · строки 75–91

```
77 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiStream)) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::NoteOnTrigger)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::NoteOffTrigger)), TOutputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::MidiNoteNumber)), TOutputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::MidiVelocity)) ) );
90 Возвращает Interface
```

<a id="sym-658533"></a>

## HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteTriggerNode.cpp, строка 93 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults &)
```

AST · строки 93–102

```
95 Объявляет — using namespace CommonPinNames;
97 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
98 Объявляет — FBoolReadRef InEnabled = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(Inputs::Enable), InParams.OperatorSettings);
99 Объявляет — FMidiStreamReadRef InMidiStream = InputData.GetOrCreateDefaultDataReadReference<FMidiStream>(METASOUND_GET_PARAM_NAME(Inputs::MidiStream), InParams.OperatorSettings);
101 Возвращает MakeUnique<FMidiNoteTriggerOperator_V1>(InParams, MoveTemp(InEnabled), MoveTemp(InMidiStream))
```

<a id="sym-658534"></a>

## HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::FMidiNoteTriggerOperator_V1

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteTriggerNode.cpp, строка 104 · function

```
HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::FMidiNoteTriggerOperator_V1(const FBuildOperatorParams & InParams,FBoolReadRef && InEnabled,FMidiStreamReadRef && InMidiStream)
```

AST · строки 104–113

```
105 Инициализирует — : EnableInPin(MoveTemp(InEnabled)) , MidiStreamInPin(MoveTemp(InMidiStream)) , NoteOnOutPin(FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , NoteOffOutPin(FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , NoteNumOutPin(FInt32WriteRef::CreateNew(0)) , VelOutPin(FInt32WriteRef::CreateNew(0))
112 Вызывает Reset(InParams)
```

<a id="sym-658535"></a>

## HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteTriggerNode.cpp, строка 115 · function

```
void HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 115–121

```
117 Объявляет — using namespace CommonPinNames;
119 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Enable), EnableInPin)
120 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::MidiStream), MidiStreamInPin)
```

<a id="sym-658536"></a>

## HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteTriggerNode.cpp, строка 123 · function

```
void HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 123–131

```
125 Объявляет — using namespace CommonPinNames;
127 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(CommonPinNames::Outputs::NoteOn), NoteOnOutPin)
128 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(CommonPinNames::Outputs::NoteOff), NoteOffOutPin)
129 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::MidiNoteNumber), NoteNumOutPin)
130 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::MidiVelocity), VelOutPin)
```

<a id="sym-658537"></a>

## HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteTriggerNode.cpp, строка 133 · function

```
void HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::Reset(const FResetParams &)
```

AST · строки 133–141

```
135 Вызывает NoteOnOutPin->Reset()
136 Вызывает NoteOffOutPin->Reset()
137 Записывает в *NoteNumOutPin значение 0
138 Записывает в *VelOutPin значение 0
139 Записывает в SoundingNote значение -1
140 Записывает в PlayingId значение FMidiVoiceId::None()
```

<a id="sym-658538"></a>

## HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteTriggerNode.cpp, строка 143 · function

```
void HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::Execute()
```

AST · строки 143–216

```
145 Вызывает NoteOnOutPin->AdvanceBlock()
146 Вызывает NoteOffOutPin->AdvanceBlock()
148 Объявляет — int32 NoteOffTriggerFrame = -1;
150 Вызывает StuckNoteGuard.UnstickNotes(*MidiStreamInPin, [this, &NoteOffTriggerFrame](const FMidiStreamEvent& Event) { TriggerNoteOff(0); NoteOffTriggerFrame = 0; })
156 Если (!*EnableInPin)
158   Если (SoundingNote >= 0)
160     Вызывает TriggerNoteOff(0)
162   Завершает вызов без значения
166 Если (SoundingNote >= 0)
168   Объявляет — const TSharedPtr<const FMidiClock, ESPMode::NotThreadSafe> Clock = MidiStreamInPin->GetClock();
169   Если (Clock.IsValid() && Clock->GetTransportStateAtEndOfBlock() != EMusicPlayerTransportState::Playing)
171     Вызывает TriggerNoteOff(0)
172     Завершает вызов без значения
176 Перебор — for (const FMidiStreamEvent& Event : MidiStreamInPin->GetEventsInBlock())
178   Если (Event.MidiMessage.IsNoteOn())
180     Если (SoundingNote > -1)
183       Вызывает TriggerNoteOff(Event.BlockSampleFrameIndex)
184       Записывает в NoteOffTriggerFrame значение Event.BlockSampleFrameIndex
188     Записывает в PlayingId значение Event.GetVoiceId()
189     Записывает в *VelOutPin значение Event.MidiMessage.GetStdData2()
190     Записывает в *NoteNumOutPin значение Event.MidiMessage.GetStdData1()
191     Вызывает NoteOnOutPin->TriggerFrame(NoteOffTriggerFrame == Event.BlockSampleFrameIndex ? NoteOffTriggerFrame + 1 : Event.BlockSampleFrameIndex)
192     Записывает в SoundingNote значение Event.MidiMessage.GetStdData1()
194   Иначе
194     Если (Event.MidiMessage.IsNoteOff())
196       Если (Event.GetVoiceId() == PlayingId)
198         Вызывает TriggerNoteOff(Event.BlockSampleFrameIndex)
199         Записывает в NoteOffTriggerFrame значение Event.BlockSampleFrameIndex
200         Записывает в PlayingId значение FMidiVoiceId::None()
201         Записывает в SoundingNote значение -1
204     Иначе
204       Если (Event.MidiMessage.IsAllNotesOff() || Event.MidiMessage.IsAllNotesKill())
206         Если (SoundingNote > -1)
209           Вызывает TriggerNoteOff(Event.BlockSampleFrameIndex)
210           Записывает в NoteOffTriggerFrame значение Event.BlockSampleFrameIndex
211           Записывает в PlayingId значение FMidiVoiceId::None()
212           Записывает в SoundingNote значение -1
```

<a id="sym-658539"></a>

## HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::Execute::__anon1780aa1e0202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteTriggerNode.cpp, строка 151 · function

```
HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::Execute::__anon1780aa1e0202(const FMidiStreamEvent& Event)
```

Лямбда AST · строки 151–154

```
150 Захват лямбды — [this, &NoteOffTriggerFrame]
152 Вызывает TriggerNoteOff(0)
153 Записывает в NoteOffTriggerFrame значение 0
```

<a id="sym-658540"></a>

## HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::TriggerNoteOff

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiNoteTriggerNode.cpp, строка 219 · function

```
void HarmonixMetasound::Nodes::MidiNoteTriggerNode::FMidiNoteTriggerOperator_V1::TriggerNoteOff(int32 BlockSampleFrameIndex)
```

AST · строки 219–225

```
221 Записывает в *VelOutPin значение 0
222 Вызывает NoteOffOutPin->TriggerFrame(BlockSampleFrameIndex)
223 Записывает в SoundingNote значение -1
224 Записывает в PlayingId значение FMidiVoiceId::None()
```

<a id="sym-658541"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 29 · function

```
const FNodeClassName & HarmonixMetasound::Nodes::MidiPlayerNode::GetClassName()
```

Границы Ctags · строки 29–33

```
31 Объявляет — static const FNodeClassName ClassName { HarmonixNodeNamespace, TEXT("MIDIPlayer"), TEXT("") };
32 Возвращает ClassName
```

<a id="sym-658542"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::GetCurrentMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 35 · function

```
int32 HarmonixMetasound::Nodes::MidiPlayerNode::GetCurrentMajorVersion()
```

AST · строки 35–38

```
37 Возвращает 0
```

<a id="sym-658543"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 42 · prototype

```
HarmonixMetasound::Nodes::MidiPlayerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiFileAsset,CommonPinNames::Inputs::MidiFileAsset)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658544"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 43 · prototype

```
HarmonixMetasound::Nodes::MidiPlayerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Transport,CommonPinNames::Inputs::Transport)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658545"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 44 · prototype

```
HarmonixMetasound::Nodes::MidiPlayerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiClock,CommonPinNames::Inputs::MidiClock)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658546"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 45 · prototype

```
HarmonixMetasound::Nodes::MidiPlayerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Loop,CommonPinNames::Inputs::Loop)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658547"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 46 · prototype

```
HarmonixMetasound::Nodes::MidiPlayerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Speed,CommonPinNames::Inputs::Speed)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658548"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 47 · prototype

```
HarmonixMetasound::Nodes::MidiPlayerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(PrerollBars,CommonPinNames::Inputs::PrerollBars)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658549"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 54 · prototype

```
HarmonixMetasound::Nodes::MidiPlayerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS(MidiStream,CommonPinNames::Outputs::MidiStream)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658550"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 55 · prototype

```
HarmonixMetasound::Nodes::MidiPlayerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS(MidiClock,CommonPinNames::Outputs::MidiClock)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658551"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 61 · prototype

```
const FNodeClassMetadata & HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::GetNodeInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-658552"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 62 · prototype

```
const FVertexInterface & HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0659.md#sym-658584)

<a id="sym-658553"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 63 · prototype

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0659.md#sym-658585)

<a id="sym-658554"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::FMidiPlayerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 65 · prototype

```
HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::FMidiPlayerOperator(const FOperatorSettings & InSettings,const FMidiAssetReadRef & InMidiAsset,const FMusicTransportEventStreamReadRef & InTransport,const FBoolReadRef & InLoop,const FFloatReadRef & InSpeedMultiplier,const int32 InPrerollBars,const bool bInKillVoicesOnSeek,const bool bInKillVoicesOnMidiChange)
```

[Разбор связанной реализации](symbols-0659.md#sym-658586)

<a id="sym-658555"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 74 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658607)

<a id="sym-658556"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 75 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658608)

<a id="sym-658557"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 77 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::Reset(const FResetParams & Params)
```

[Разбор связанной реализации](symbols-0659.md#sym-658609)

<a id="sym-658558"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 78 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::Execute()
```

[Разбор связанной реализации](symbols-0659.md#sym-658597)

<a id="sym-658559"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::IsPlaying

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 79 · prototype

```
bool HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::IsPlaying() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658598)

<a id="sym-658560"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::OnMidiMessage

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 82 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::OnMidiMessage(int32 TrackIndex,int32 Tick,uint8 Status,uint8 Data1,uint8 Data2,bool bIsPreroll)
```

[Разбор связанной реализации](symbols-0659.md#sym-658610)

Комментарий исходника

```
~ BEGIN FMidiCursor::FReceiver Overrides
```

<a id="sym-658561"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::OnTempo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 83 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::OnTempo(int32 TrackIndex,int32 Tick,int32 Tempo,bool bIsPreroll)
```

[Разбор связанной реализации](symbols-0659.md#sym-658611)

<a id="sym-658562"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::OnText

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 84 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::OnText(int32 TrackIndex,int32 Tick,int32 TextIndex,const FString & Str,uint8 Type,bool bIsPreroll)
```

[Разбор связанной реализации](symbols-0659.md#sym-658612)

<a id="sym-658563"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::OnPreRollNoteOn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 85 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::OnPreRollNoteOn(int32 TrackIndex,int32 EventTick,int32 CurrentTick,float PreRollMs,uint8 Status,uint8 Data1,uint8 Data2)
```

[Разбор связанной реализации](symbols-0659.md#sym-658613)

<a id="sym-658564"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::SetupNewMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 110 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::SetupNewMidiFile(const FMidiFileProxyPtr & NewMidi)
```

[Разбор связанной реализации](symbols-0659.md#sym-658614)

<a id="sym-658565"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::InitTransportIfNeeded

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 112 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::InitTransportIfNeeded()
```

AST · строки 112–119

```
114 Если (NeedsTransportInit)
116   Вызывает InitTransportImpl()
117   Записывает в NeedsTransportInit значение false
```

<a id="sym-658566"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::InitTransportImpl

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 120 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::InitTransportImpl()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-658567"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::RenderMidiForClockEvents

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 122 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::RenderMidiForClockEvents()
```

[Разбор связанной реализации](symbols-0659.md#sym-658615)

<a id="sym-658568"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::SendAllNotesOff

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 123 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::SendAllNotesOff(int32 BlockFrameIndex,int32 Tick)
```

[Разбор связанной реализации](symbols-0659.md#sym-658616)

<a id="sym-658569"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::GetInputClockSpeedClamped

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 125 · function

```
float HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::GetInputClockSpeedClamped() const
```

Возвращает результат FMath::Clamp с аргументами *SpeedMultInPin, kMinClockSpeed, kMaxClockSpeed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает FMath::Clamp(*SpeedMultInPin, kMinClockSpeed, kMaxClockSpeed)
```

<a id="sym-658570"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::FExternallyClockedMidiPlayerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 134 · prototype

```
HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::FExternallyClockedMidiPlayerOperator(const FOperatorSettings & InSettings,const FMidiAssetReadRef & InMidiAsset,const FMusicTransportEventStreamReadRef & InTransport,const FMidiClockReadRef & InMidiClock,const FBoolReadRef & InLoop,const FFloatReadRef & InSpeedMultiplier,const int32 InPrerollBars,const bool bInKillVoicesOnSeek,const bool bInKillVoicesOnMidiChange)
```

[Разбор связанной реализации](symbols-0659.md#sym-658587)

<a id="sym-658571"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 144 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658590)

<a id="sym-658572"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 145 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658591)

<a id="sym-658573"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 147 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::Reset(const FResetParams & Params)
```

[Разбор связанной реализации](symbols-0659.md#sym-658592)

<a id="sym-658574"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 149 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::Execute()
```

[Разбор связанной реализации](symbols-0659.md#sym-658599)

<a id="sym-658575"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::InitTransportImpl

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 152 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::InitTransportImpl()
```

[Разбор связанной реализации](symbols-0659.md#sym-658602)

<a id="sym-658576"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::FSelfClockedMidiPlayerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 161 · prototype

```
HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::FSelfClockedMidiPlayerOperator(const FOperatorSettings & InSettings,const FMidiAssetReadRef & InMidiAsset,const FMusicTransportEventStreamReadRef & InTransport,const FBoolReadRef & InLoop,const FFloatReadRef & InSpeedMultiplier,const int32 InPrerollBars,const bool bInKillVoicesOnSeek,const bool bInKillVoicesOnMidiChange)
```

[Разбор связанной реализации](symbols-0659.md#sym-658588)

<a id="sym-658577"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 170 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::Reset(const FResetParams & Params)
```

[Разбор связанной реализации](symbols-0659.md#sym-658589)

<a id="sym-658578"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 172 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::Execute()
```

[Разбор связанной реализации](symbols-0659.md#sym-658604)

<a id="sym-658579"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 174 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658593)

<a id="sym-658580"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 175 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658594)

<a id="sym-658581"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::InitTransportImpl

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 178 · prototype

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::InitTransportImpl()
```

[Разбор связанной реализации](symbols-0659.md#sym-658595)

<a id="sym-658582"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 182 · function

```
HarmonixMetasound::Nodes::MidiPlayerNode::METASOUND_REGISTER_NODE(FMidiPlayerNode) const
```

Границы Ctags · строки 182–205

```
186 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = GetCurrentMajorVersion(); Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("MIDIPlayerNode_DisplayName", "MIDI Player"); Info.Description = METASOUND_LOCTEXT("MIDIPlayerNode_Description", "Plays a standard MIDI file."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
202 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
204 Возвращает Info
```

<a id="sym-658583"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::METASOUND_REGISTER_NODE::__anon22f711c10102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 187 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::MidiPlayerNode::METASOUND_REGISTER_NODE::__anon22f711c10102()
```

Лямбда AST · строки 187–200

```
186 Захват лямбды — []
188 Объявляет — FNodeClassMetadata Info;
189 Записывает в Info.ClassName значение GetClassName()
190 Записывает в Info.MajorVersion значение GetCurrentMajorVersion()
191 Записывает в Info.MinorVersion значение 1
192 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MIDIPlayerNode_DisplayName", "MIDI Player")
193 Записывает в Info.Description значение METASOUND_LOCTEXT("MIDIPlayerNode_Description", "Plays a standard MIDI file.")
194 Записывает в Info.Author значение PluginAuthor
195 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
196 Записывает в Info.DefaultInterface значение GetVertexInterface()
197 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
199 Возвращает Info
```

<a id="sym-658584"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 207 · function

```
const FVertexInterface & HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::GetVertexInterface()
```

Границы Ctags · строки 207–227

```
209 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FMidiAsset>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiFileAsset)), TInputDataVertex<FMusicTransportEventStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Transport)), TInputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiClock)), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Loop), false), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Speed), 1.0f), TInputConstructorVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::PrerollBars), 8), TInputConstructorVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::KillVoicesOnSeek), false), TInputConstructorVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::KillVoicesOnMidiChange), false) ), FOutputVertexInterface( TOutputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::MidiStream)), TOutputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::MidiClock)) ) );
226 Возвращает Interface
```

<a id="sym-658585"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 229 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 229–251

```
231 Объявляет — const FMidiPlayerNode& MidiPlayerNode = static_cast<const FMidiPlayerNode&>(InParams.Node);
233 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
235 Объявляет — const FOperatorSettings& Settings = InParams.OperatorSettings;
237 Объявляет — FMidiAssetReadRef InMidiAsset = InputData.GetOrCreateDefaultDataReadReference<FMidiAsset>(METASOUND_GET_PARAM_NAME(Inputs::MidiFileAsset), Settings);
238 Объявляет — FMusicTransportEventStreamReadRef InTransport = InputData.GetOrCreateDefaultDataReadReference<FMusicTransportEventStream>(METASOUND_GET_PARAM_NAME(Inputs::Transport), Settings);
239 Объявляет — FBoolReadRef InLoop = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(Inputs::Loop), Settings);
240 Объявляет — FFloatReadRef InSpeed = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(Inputs::Speed), Settings);
241 Объявляет — int32 InPrerollBars = InputData.GetOrCreateDefaultValue<int32>(METASOUND_GET_PARAM_NAME(Inputs::PrerollBars), Settings);
242 Объявляет — bool bInKillVoicesOnSeek = InputData.GetOrCreateDefaultValue<bool>(METASOUND_GET_PARAM_NAME(Inputs::KillVoicesOnSeek), Settings);
243 Объявляет — bool bInKillVoicesOnMidiChange = InputData.GetOrCreateDefaultValue<bool>(METASOUND_GET_PARAM_NAME(Inputs::KillVoicesOnMidiChange), Settings);
244 Если (InputData.IsVertexBound(METASOUND_GET_PARAM_NAME(Inputs::MidiClock)))
246   Объявляет — FMidiClockReadRef InMidiClock = InputData.GetOrCreateDefaultDataReadReference<FMidiClock>(METASOUND_GET_PARAM_NAME(Inputs::MidiClock), Settings);
247   Возвращает MakeUnique<FExternallyClockedMidiPlayerOperator>(InParams.OperatorSettings, InMidiAsset, InTransport, InMidiClock, InLoop, InSpeed, InPrerollBars, bInKillVoicesOnSeek, bInKillVoicesOnMidiChange)
250 Возвращает MakeUnique<FSelfClockedMidiPlayerOperator>(InParams.OperatorSettings, InMidiAsset, InTransport, InLoop, InSpeed, InPrerollBars, bInKillVoicesOnSeek, bInKillVoicesOnMidiChange)
```

<a id="sym-658586"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::FMidiPlayerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 253 · function

```
HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::FMidiPlayerOperator(const FOperatorSettings & InSettings,const FMidiAssetReadRef & InMidiAsset,const FMusicTransportEventStreamReadRef & InTransport,const FBoolReadRef & InLoop,const FFloatReadRef & InSpeed,const int32 InPrerollBars,const bool bInKillVoicesOnSeek,const bool bInKillVoicesOnMidiChange)
```

AST · строки 253–274

```
261 Инициализирует — : FMusicTransportControllable(EMusicPlayerTransportState::Prepared) , MidiAssetInPin(InMidiAsset) , TransportInPin(InTransport) , LoopInPin(InLoop) , SpeedMultInPin(InSpeed) , PrerollBars(InPrerollBars) , bKillVoicesOnSeek(bInKillVoicesOnSeek) , bKillVoicesOnMidiChange(bInKillVoicesOnMidiChange) , MidiOutPin(FMidiStreamWriteRef::CreateNew()) , MidiClockOut(FMidiClockWriteRef::CreateNew(InSettings)) , BlockSize(InSettings.GetNumFramesPerBlock())
273 Вызывает MidiOutPin->SetClock(*MidiClockOut)
```

<a id="sym-658587"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::FExternallyClockedMidiPlayerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 276 · function

```
HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::FExternallyClockedMidiPlayerOperator(const FOperatorSettings & InSettings,const FMidiAssetReadRef & InMidiAsset,const FMusicTransportEventStreamReadRef & InTransport,const FMidiClockReadRef & InMidiClock,const FBoolReadRef & InLoop,const FFloatReadRef & InSpeedMultiplier,const int32 InPrerollBars,const bool bInKillVoicesOnSeek,const bool bInKillVoicesOnMidiChange)
```

AST · строки 276–289

```
285 Инициализирует — : FMidiPlayerOperator(InSettings, InMidiAsset, InTransport, InLoop, InSpeedMultiplier, InPrerollBars, bInKillVoicesOnSeek, bInKillVoicesOnMidiChange) , MidiClockIn(InMidiClock)
288 Вызывает MidiClockOut->SetDrivingClock(MidiClockIn->AsShared().ToSharedPtr())
```

<a id="sym-658588"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::FSelfClockedMidiPlayerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 291 · function

```
HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::FSelfClockedMidiPlayerOperator(const FOperatorSettings & InSettings,const FMidiAssetReadRef & InMidiAsset,const FMusicTransportEventStreamReadRef & InTransport,const FBoolReadRef & InLoop,const FFloatReadRef & InSpeedMultiplier,int32 InPrerollBars,const bool bInKillVoicesOnSeek,const bool bInKillVoicesOnMidiChange)
```

AST · строки 291–300

```
299 Инициализирует — : FMidiPlayerOperator(InSettings, InMidiAsset, InTransport, InLoop, InSpeedMultiplier, InPrerollBars, bInKillVoicesOnSeek, bInKillVoicesOnMidiChange)
300 Пустое тело функции.
```

<a id="sym-658589"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 302 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::Reset(const FResetParams & Params)
```

Передаёт управление FMidiPlayerOperator::Reset с аргументами Params. Сам вызов записан как отдельная инструкция.

AST · строки 302–305

```
304 Вызывает FMidiPlayerOperator::Reset(Params)
```

<a id="sym-658590"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 307 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 307–312

```
309 Вызывает FMidiPlayerOperator::BindInputs(InVertexData)
310 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::MidiClock), MidiClockIn)
311 Вызывает MidiClockOut->SetDrivingClock(MidiClockIn->AsShared().ToSharedPtr())
```

<a id="sym-658591"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 314 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

Передаёт управление FMidiPlayerOperator::BindOutputs с аргументами InVertexData. Сам вызов записан как отдельная инструкция.

AST · строки 314–317

```
316 Вызывает FMidiPlayerOperator::BindOutputs(InVertexData)
```

<a id="sym-658592"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 319 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::Reset(const FResetParams & Params)
```

AST · строки 319–323

```
321 Вызывает FMidiPlayerOperator::Reset(Params)
322 Вызывает MidiClockOut->SetDrivingClock(MidiClockIn->AsShared().ToSharedPtr())
```

<a id="sym-658593"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 325 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

Передаёт управление FMidiPlayerOperator::BindInputs с аргументами InVertexData. Сам вызов записан как отдельная инструкция.

AST · строки 325–328

```
327 Вызывает FMidiPlayerOperator::BindInputs(InVertexData)
```

<a id="sym-658594"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 330 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

Передаёт управление FMidiPlayerOperator::BindOutputs с аргументами InVertexData. Сам вызов записан как отдельная инструкция.

AST · строки 330–333

```
332 Вызывает FMidiPlayerOperator::BindOutputs(InVertexData)
```

<a id="sym-658595"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::InitTransportImpl

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 335 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::InitTransportImpl()
```

AST · строки 335–375

```
338 Объявляет — FTransportInitFn InitFn = [this](EMusicPlayerTransportState CurrentState) { switch (CurrentState) { case EMusicPlayerTransportState::Invalid: case EMusicPlayerTransportState::Preparing: case EMusicPlayerTransportState::Prepared: case EMusicPlayerTransportState::Stopping: case EMusicPlayerTransportState::Killing: MidiClockOut->SetTransportState(0, EMusicPlayerTransportState::Prepared); return EMusicPlayerTransportState::Prepared; case EMusicPlayerTransportState::Starting: case EMusicPlayerTransportState::Playing: case EMusicPlayerTransportState::Continuing: MidiClockOut->SetTransportState(0, EMusicPlayerTransportState::Playing); if (!ReceivedSeekWhileStopped()) { MidiClockOut->SeekTo(0, 0, 0); } return EMusicPlayerTransportState::Playing; case EMusicPlayerTransportState::Seeking: // seeking is omitted from init, shouldn't happen checkNoEntry(); return EMusicPlayerTransportState::Invalid; case EMusicPlayerTransportState::Pausing: case EMusicPlayerTransportState::Paused: MidiClockOut->SetTransportState(0, EMusicPlayerTransportState::Paused); return EMusicPlayerTransportState::Paused; default: checkNoEntry(); return EMusicPlayerTransportState::Invalid; } };
374 Вызывает Init(*TransportInPin, MoveTemp(InitFn))
```

<a id="sym-658596"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::InitTransportImpl::__anon22f711c10202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 339 · function

```
HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::InitTransportImpl::__anon22f711c10202(EMusicPlayerTransportState CurrentState)
```

Лямбда AST · строки 339–373

```
338 Захват лямбды — [this]
340 Выбор ветви — switch (CurrentState)
342   Ветка EMusicPlayerTransportState::Invalid
343   Ветка EMusicPlayerTransportState::Preparing
344   Ветка EMusicPlayerTransportState::Prepared
345   Ветка EMusicPlayerTransportState::Stopping
346   Ветка EMusicPlayerTransportState::Killing
347     Вызывает MidiClockOut->SetTransportState(0, EMusicPlayerTransportState::Prepared)
348     Возвращает EMusicPlayerTransportState::Prepared
350   Ветка EMusicPlayerTransportState::Starting
351   Ветка EMusicPlayerTransportState::Playing
352   Ветка EMusicPlayerTransportState::Continuing
353     Вызывает MidiClockOut->SetTransportState(0, EMusicPlayerTransportState::Playing)
354     Если (!ReceivedSeekWhileStopped())
356       Вызывает MidiClockOut->SeekTo(0, 0, 0)
358     Возвращает EMusicPlayerTransportState::Playing
360   Ветка EMusicPlayerTransportState::Seeking
361     Вызывает checkNoEntry()
362     Возвращает EMusicPlayerTransportState::Invalid
364   Ветка EMusicPlayerTransportState::Pausing
365   Ветка EMusicPlayerTransportState::Paused
366     Вызывает MidiClockOut->SetTransportState(0, EMusicPlayerTransportState::Paused)
367     Возвращает EMusicPlayerTransportState::Paused
369   Ветка default
370     Вызывает checkNoEntry()
371     Возвращает EMusicPlayerTransportState::Invalid
```

<a id="sym-658597"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 377 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::Execute()
```

AST · строки 377–390

```
379 Вызывает MidiOutPin->PrepareBlock()
380 Записывает в CurrentRenderBlockFrame значение 0
382 Вызывает MidiClockOut->PrepareBlock()
384 Если (MidiClockOut->HasPersistentLoop() != *LoopInPin || CurrentMidiFile != MidiAssetInPin->GetMidiProxy())
386   Вызывает SetupNewMidiFile(MidiAssetInPin->GetMidiProxy())
389 Вызывает InitTransportIfNeeded()
```

<a id="sym-658598"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::IsPlaying

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 392 · function

```
bool HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::IsPlaying() const
```

AST · строки 392–397

```
394 Возвращает GetTransportState() == EMusicPlayerTransportState::Playing || GetTransportState() == EMusicPlayerTransportState::Starting || GetTransportState() == EMusicPlayerTransportState::Continuing
```

<a id="sym-658599"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 399 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::Execute()
```

AST · строки 399–445

```
401 Вызывает FMidiPlayerOperator::Execute()
403 Если (MidiClockIn->GetSongMapsChangedInBlock())
405   Вызывает MidiClockOut->SongMapsChanged()
408 Объявляет — TransportSpanPostProcessor HandleMidiClockEventsInBlock = [this](int32 StartFrameIndex, int32 EndFrameIndex, EMusicPlayerTransportState CurrentState) { // clock should always process in post processor int32 NumFrames = EndFrameIndex - StartFrameIndex; MidiClockOut->SetTransportState(StartFrameIndex, CurrentState); if (CurrentState == EMusicPlayerTransportState::Playing || CurrentState == EMusicPlayerTransportState::Continuing) { MidiClockOut->SetSpeed(StartFrameIndex, GetInputClockSpeedClamped()); MidiClockOut->Advance(*MidiClockIn, StartFrameIndex, NumFrames); } };
420 Объявляет — TransportSpanProcessor TransportHandler = [&](int32 StartFrameIndex, int32 EndFrameIndex, EMusicPlayerTransportState CurrentState) { switch (CurrentState) { case EMusicPlayerTransportState::Starting: if (!ReceivedSeekWhileStopped()) { MidiClockOut->SeekTo(StartFrameIndex, 0, MidiClockIn->GetNextTickToProcessAtBlockFrame(StartFrameIndex)); } break; case EMusicPlayerTransportState::Stopping: { FMidiStreamEvent MidiEvent(this, FMidiMsg::CreateAllNotesOff()); MidiEvent.BlockSampleFrameIndex = StartFrameIndex; MidiEvent.AuthoredMidiTick = MidiCursor.GetNextTick(); MidiEvent.CurrentMidiTick = MidiCursor.GetNextTick(); MidiEvent.TrackIndex = 0; MidiOutPin->AddMidiEvent(MidiEvent); } break; } return GetNextTransportState(CurrentState); };
443 Вызывает ExecuteTransportSpans(TransportInPin, BlockSize, TransportHandler, HandleMidiClockEventsInBlock)
444 Вызывает RenderMidiForClockEvents()
```

<a id="sym-658600"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::Execute::__anon22f711c10302

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 409 · function

```
HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::Execute::__anon22f711c10302(int32 StartFrameIndex, int32 EndFrameIndex, EMusicPlayerTransportState CurrentState)
```

Лямбда AST · строки 409–418

```
408 Захват лямбды — [this]
411 Объявляет — int32 NumFrames = EndFrameIndex - StartFrameIndex;
412 Вызывает MidiClockOut->SetTransportState(StartFrameIndex, CurrentState)
413 Если (CurrentState == EMusicPlayerTransportState::Playing || CurrentState == EMusicPlayerTransportState::Continuing)
415   Вызывает MidiClockOut->SetSpeed(StartFrameIndex, GetInputClockSpeedClamped())
416   Вызывает MidiClockOut->Advance(*MidiClockIn, StartFrameIndex, NumFrames)
```

<a id="sym-658601"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::Execute::__anon22f711c10402

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 421 · function

```
HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::Execute::__anon22f711c10402(int32 StartFrameIndex, int32 EndFrameIndex, EMusicPlayerTransportState CurrentState)
```

Лямбда AST · строки 421–442

```
420 Захват лямбды — [&]
422 Выбор ветви — switch (CurrentState)
424   Ветка EMusicPlayerTransportState::Starting
425     Если (!ReceivedSeekWhileStopped())
427       Вызывает MidiClockOut->SeekTo(StartFrameIndex, 0, MidiClockIn->GetNextTickToProcessAtBlockFrame(StartFrameIndex))
429     Выходит из ближайшего цикла или switch — break;
430   Ветка EMusicPlayerTransportState::Stopping
432     Объявляет — FMidiStreamEvent MidiEvent(this, FMidiMsg::CreateAllNotesOff());
433     Записывает в MidiEvent.BlockSampleFrameIndex значение StartFrameIndex
434     Записывает в MidiEvent.AuthoredMidiTick значение MidiCursor.GetNextTick()
435     Записывает в MidiEvent.CurrentMidiTick значение MidiCursor.GetNextTick()
436     Записывает в MidiEvent.TrackIndex значение 0
437     Вызывает MidiOutPin->AddMidiEvent(MidiEvent)
439     Выходит из ближайшего цикла или switch — break;
441 Возвращает GetNextTransportState(CurrentState)
```

<a id="sym-658602"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::InitTransportImpl

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 447 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::InitTransportImpl()
```

AST · строки 447–463

```
451 Объявляет — FTransportInitFn InitFn = [this](EMusicPlayerTransportState CurrentState) { switch (CurrentState) { case EMusicPlayerTransportState::Seeking: // seeking is omitted from init, shouldn't happen checkNoEntry(); return EMusicPlayerTransportState::Invalid; } return GetNextTransportState(CurrentState); };
462 Вызывает Init(*TransportInPin, MoveTemp(InitFn))
```

<a id="sym-658603"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::InitTransportImpl::__anon22f711c10502

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 452 · function

```
HarmonixMetasound::Nodes::MidiPlayerNode::FExternallyClockedMidiPlayerOperator::InitTransportImpl::__anon22f711c10502(EMusicPlayerTransportState CurrentState)
```

Лямбда AST · строки 452–461

```
451 Захват лямбды — [this]
453 Выбор ветви — switch (CurrentState)
455   Ветка EMusicPlayerTransportState::Seeking
456     Вызывает checkNoEntry()
457     Возвращает EMusicPlayerTransportState::Invalid
460 Возвращает GetNextTransportState(CurrentState)
```

<a id="sym-658604"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 465 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::Execute()
```

AST · строки 465–501

```
467 Вызывает FMidiPlayerOperator::Execute()
469 Вызывает MidiClockOut->SetSpeed(0, GetInputClockSpeedClamped())
471 Объявляет — TransportSpanPostProcessor MidiClockTransportHandler = [&](int32 StartFrameIndex, int32 EndFrameIndex, EMusicPlayerTransportState CurrentState) { int32 NumFrames = EndFrameIndex - StartFrameIndex; MidiClockOut->SetTransportState(StartFrameIndex, CurrentState); switch (CurrentState) { case EMusicPlayerTransportState::Playing: case EMusicPlayerTransportState::Continuing: MidiClockOut->Advance(StartFrameIndex, NumFrames); } };
483 Объявляет — TransportSpanProcessor TransportHandler = [this](int32 StartFrameIndex, int32 EndFrameIndex, EMusicPlayerTransportState CurrentState) { switch (CurrentState) { case EMusicPlayerTransportState::Starting: if (!ReceivedSeekWhileStopped()) { MidiClockOut->SeekTo(StartFrameIndex, 0, 0); } break; case EMusicPlayerTransportState::Seeking: MidiClockOut->SeekTo(StartFrameIndex, TransportInPin->GetNextSeekDestination()); break; } return GetNextTransportState(CurrentState); };
499 Вызывает ExecuteTransportSpans(TransportInPin, BlockSize, TransportHandler, MidiClockTransportHandler)
500 Вызывает RenderMidiForClockEvents()
```

<a id="sym-658605"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::Execute::__anon22f711c10602

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 472 · function

```
HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::Execute::__anon22f711c10602(int32 StartFrameIndex, int32 EndFrameIndex, EMusicPlayerTransportState CurrentState)
```

Лямбда AST · строки 472–481

```
471 Захват лямбды — [&]
473 Объявляет — int32 NumFrames = EndFrameIndex - StartFrameIndex;
474 Вызывает MidiClockOut->SetTransportState(StartFrameIndex, CurrentState)
475 Выбор ветви — switch (CurrentState)
477   Ветка EMusicPlayerTransportState::Playing
478   Ветка EMusicPlayerTransportState::Continuing
479     Вызывает MidiClockOut->Advance(StartFrameIndex, NumFrames)
```

<a id="sym-658606"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::Execute::__anon22f711c10702

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 484 · function

```
HarmonixMetasound::Nodes::MidiPlayerNode::FSelfClockedMidiPlayerOperator::Execute::__anon22f711c10702(int32 StartFrameIndex, int32 EndFrameIndex, EMusicPlayerTransportState CurrentState)
```

Лямбда AST · строки 484–498

```
483 Захват лямбды — [this]
485 Выбор ветви — switch (CurrentState)
487   Ветка EMusicPlayerTransportState::Starting
488     Если (!ReceivedSeekWhileStopped())
490       Вызывает MidiClockOut->SeekTo(StartFrameIndex, 0, 0)
492     Выходит из ближайшего цикла или switch — break;
493   Ветка EMusicPlayerTransportState::Seeking
494     Вызывает MidiClockOut->SeekTo(StartFrameIndex, TransportInPin->GetNextSeekDestination())
495     Выходит из ближайшего цикла или switch — break;
497 Возвращает GetNextTransportState(CurrentState)
```

<a id="sym-658607"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 503 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 503–514

```
505 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::MidiFileAsset), MidiAssetInPin)
506 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Transport), TransportInPin)
507 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Loop), LoopInPin)
508 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Speed), SpeedMultInPin)
509 Вызывает InVertexData.SetValue(METASOUND_GET_PARAM_NAME(Inputs::PrerollBars), PrerollBars)
510 Вызывает InVertexData.SetValue(METASOUND_GET_PARAM_NAME(Inputs::KillVoicesOnSeek), bKillVoicesOnSeek)
511 Вызывает InVertexData.SetValue(METASOUND_GET_PARAM_NAME(Inputs::KillVoicesOnMidiChange), bKillVoicesOnMidiChange)
513 Записывает в NeedsTransportInit значение true
```

<a id="sym-658608"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 516 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 516–522

```
518 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::MidiStream), MidiOutPin)
519 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::MidiClock), MidiClockOut)
521 Записывает в NeedsTransportInit значение true
```

<a id="sym-658609"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 524 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::Reset(const FResetParams & Params)
```

AST · строки 524–535

```
526 Записывает в BlockSize значение Params.OperatorSettings.GetNumFramesPerBlock()
527 Записывает в CurrentBlockSpanStart значение 0
528 Записывает в CurrentRenderBlockFrame значение 0
529 Записывает в CurrentMidiFile значение nullptr
531 Вызывает MidiOutPin->SetClock(*MidiClockOut)
532 Вызывает MidiClockOut->Reset(Params.OperatorSettings)
534 Записывает в NeedsTransportInit значение true
```

<a id="sym-658610"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::OnMidiMessage

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 537 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::OnMidiMessage(int32 TrackIndex,int32 Tick,uint8 Status,uint8 Data1,uint8 Data2,bool bIsPreroll)
```

AST · строки 537–548

```
539 Если (IsPlaying())
541   Объявляет — FMidiStreamEvent MidiEvent(this, FMidiMsg(Status, Data1, Data2));
542   Записывает в MidiEvent.BlockSampleFrameIndex значение CurrentRenderBlockFrame
543   Записывает в MidiEvent.AuthoredMidiTick значение Tick
544   Записывает в MidiEvent.CurrentMidiTick значение Tick
545   Записывает в MidiEvent.TrackIndex значение TrackIndex
546   Вызывает MidiOutPin->AddMidiEvent(MidiEvent)
```

<a id="sym-658611"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::OnTempo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 550 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::OnTempo(int32 TrackIndex,int32 Tick,int32 tempo,bool bIsPreroll)
```

AST · строки 550–561

```
552 Если (IsPlaying())
554   Объявляет — FMidiStreamEvent MidiEvent(this, FMidiMsg((int32)tempo));
555   Записывает в MidiEvent.BlockSampleFrameIndex значение CurrentRenderBlockFrame
556   Записывает в MidiEvent.AuthoredMidiTick значение Tick
557   Записывает в MidiEvent.CurrentMidiTick значение Tick
558   Записывает в MidiEvent.TrackIndex значение TrackIndex
559   Вызывает MidiOutPin->AddMidiEvent(MidiEvent)
```

<a id="sym-658612"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::OnText

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 563 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::OnText(int32 TrackIndex,int32 Tick,int32 TextIndex,const FString & Str,uint8 Type,bool bIsPreroll)
```

AST · строки 563–574

```
565 Если (!bIsPreroll && IsPlaying())
567   Объявляет — FMidiStreamEvent MidiEvent(this, FMidiMsg::CreateText(TextIndex, Type));
568   Записывает в MidiEvent.BlockSampleFrameIndex значение CurrentRenderBlockFrame
569   Записывает в MidiEvent.AuthoredMidiTick значение Tick
570   Записывает в MidiEvent.CurrentMidiTick значение Tick
571   Записывает в MidiEvent.TrackIndex значение TrackIndex
572   Вызывает MidiOutPin->AddMidiEvent(MidiEvent)
```

<a id="sym-658613"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::OnPreRollNoteOn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 576 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::OnPreRollNoteOn(int32 TrackIndex,int32 EventTick,int32 InCurrentTick,float InPrerollMs,uint8 InStatus,uint8 Data1,uint8 Data2)
```

AST · строки 576–587

```
578 Если (IsPlaying())
580   Объявляет — FMidiStreamEvent MidiEvent(this, FMidiMsg(InStatus, Data1, Data2));
581   Записывает в MidiEvent.BlockSampleFrameIndex значение CurrentRenderBlockFrame
582   Записывает в MidiEvent.AuthoredMidiTick значение EventTick
583   Записывает в MidiEvent.CurrentMidiTick значение InCurrentTick
584   Записывает в MidiEvent.TrackIndex значение TrackIndex
585   Вызывает MidiOutPin->AddMidiEvent(MidiEvent)
```

<a id="sym-658614"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::SetupNewMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 589 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::SetupNewMidiFile(const FMidiFileProxyPtr & NewMidi)
```

AST · строки 589–647

```
591 Записывает в CurrentMidiFile значение NewMidi
592 Вызывает MidiOutPin->SetMidiFile(CurrentMidiFile)
594 Объявляет — FMidiStreamEvent MidiEvent(this, bKillVoicesOnMidiChange ? FMidiMsg::CreateAllNotesKill() : FMidiMsg::CreateAllNotesOff());
595 Записывает в MidiEvent.BlockSampleFrameIndex значение 0
596 Записывает в MidiEvent.AuthoredMidiTick значение 0
597 Записывает в MidiEvent.CurrentMidiTick значение 0
598 Записывает в MidiEvent.TrackIndex значение 0
599 Вызывает MidiOutPin->InsertMidiEvent(MidiEvent)
601 Если (CurrentMidiFile.IsValid())
603   Вызывает MidiClockOut->AttachToSongMapEvaluator(CurrentMidiFile->GetMidiFile(), !IsPlaying())
604   Вызывает MidiCursor.Prepare(CurrentMidiFile->GetMidiFile())
605   Вызывает MidiOutPin->SetTicksPerQuarterNote(CurrentMidiFile->GetMidiFile()->TicksPerQuarterNote)
606   Если (*LoopInPin)
608     Объявляет — const FSongLengthData& SongLengthData = CurrentMidiFile->GetMidiFile()->SongMaps.GetSongLengthData();
609     Объявляет — int32 LoopStartTick = 0;
610     Объявляет — int32 LoopEndTick = SongLengthData.LengthTicks;
613     Объявляет — const ISongMapEvaluator& SongMap = CurrentMidiFile->GetMidiFile()->SongMaps;
614     Объявляет — int32 LoopStartBarIndex = FMath::RoundToInt32(SongMap.TickToFractionalBarIncludingCountIn(LoopStartTick));
615     Объявляет — int32 LoopEndBarIndex = FMath::RoundToInt32(SongMap.TickToFractionalBarIncludingCountIn(LoopEndTick));
618     Если (LoopEndBarIndex <= LoopStartBarIndex)
620       Записывает в LoopEndBarIndex значение LoopStartBarIndex + 1
622     Записывает в LoopStartTick значение SongMap.BarIncludingCountInToTick(LoopStartBarIndex)
623     Записывает в LoopEndTick значение SongMap.BarIncludingCountInToTick(LoopEndBarIndex)
625     Вызывает MidiClockOut->SetupPersistentLoop(LoopStartTick, LoopEndTick - LoopStartTick)
629     Объявляет — int32 NewTick = MidiClockOut->WrapTickIfLooping(MidiClockOut->GetNextMidiTickToProcess());
634     Вызывает MidiClockOut->SeekTo(0, NewTick, 0)
636   Иначе
638     Вызывает MidiClockOut->ClearPersistentLoop()
640   Вызывает MidiCursor.SeekToNextTick(MidiClockOut->GetNextMidiTickToProcess(), PrerollBars, this)
642 Иначе
644   Вызывает MidiClockOut->AttachToSongMapEvaluator(nullptr, !IsPlaying())
645   Вызывает MidiCursor.Prepare(nullptr)
```

<a id="sym-658615"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::RenderMidiForClockEvents

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 649 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::RenderMidiForClockEvents()
```

AST · строки 649–672

```
651 Объявляет — const TArray<FMidiClockEvent>& ClockEvents = MidiClockOut->GetMidiClockEventsInBlock();
652 Перебор — for (const FMidiClockEvent& Event : ClockEvents)
654   Записывает в CurrentRenderBlockFrame значение Event.BlockFrameIndex
655   Если (auto AsAdvance = Event.TryGet<MidiClockMessageTypes::FAdvance>())
657     Вызывает MidiCursor.Process(AsAdvance->FirstTickToProcess, AsAdvance->LastTickToProcess(), *this)
659   Иначе
659     Если (auto AsSeekTo = Event.TryGet<MidiClockMessageTypes::FSeek>())
661       Вызывает SendAllNotesOff(Event.BlockFrameIndex, AsSeekTo->NewNextTick)
662       Вызывает MidiCursor.SeekToNextTick(AsSeekTo->NewNextTick, PrerollBars, this)
664     Иначе
664       Если (auto AsLoop = Event.TryGet<MidiClockMessageTypes::FLoop>())
668         Вызывает SendAllNotesOff(Event.BlockFrameIndex, AsLoop->FirstTickInLoop)
669         Вызывает MidiCursor.SeekToNextTick(AsLoop->FirstTickInLoop)
```

<a id="sym-658616"></a>

## HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::SendAllNotesOff

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPlayerNode.cpp, строка 674 · function

```
void HarmonixMetasound::Nodes::MidiPlayerNode::FMidiPlayerOperator::SendAllNotesOff(int32 BlockFrameIndex,int32 Tick)
```

AST · строки 674–682

```
676 Объявляет — FMidiStreamEvent MidiEvent(this, bKillVoicesOnSeek ? FMidiMsg::CreateAllNotesKill() : FMidiMsg::CreateAllNotesOff());
677 Записывает в MidiEvent.BlockSampleFrameIndex значение BlockFrameIndex
678 Записывает в MidiEvent.AuthoredMidiTick значение Tick
679 Записывает в MidiEvent.CurrentMidiTick значение Tick
680 Записывает в MidiEvent.TrackIndex значение 0
681 Вызывает MidiOutPin->AddMidiEvent(MidiEvent)
```

<a id="sym-658617"></a>

## HarmonixMetasound::Nodes::MidiPulseGeneratorNode::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPulseGeneratorNode.cpp, строка 17 · function

```
const Metasound::FNodeClassName & HarmonixMetasound::Nodes::MidiPulseGeneratorNode::GetClassName()
```

Границы Ctags · строки 17–21

```
19 Объявляет — static const Metasound::FNodeClassName ClassName { HarmonixNodeNamespace, "MidiPulseGenerator", "" };
20 Возвращает ClassName
```

<a id="sym-658618"></a>

## HarmonixMetasound::Nodes::MidiPulseGeneratorNode::GetCurrentMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPulseGeneratorNode.cpp, строка 23 · function

```
int32 HarmonixMetasound::Nodes::MidiPulseGeneratorNode::GetCurrentMajorVersion()
```

AST · строки 23–26

```
25 Возвращает 0
```

<a id="sym-658619"></a>

## HarmonixMetasound::Nodes::MidiPulseGeneratorNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPulseGeneratorNode.cpp, строка 30 · prototype

```
HarmonixMetasound::Nodes::MidiPulseGeneratorNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiClock,CommonPinNames::Inputs::MidiClock)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658620"></a>

## HarmonixMetasound::Nodes::MidiPulseGeneratorNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPulseGeneratorNode.cpp, строка 31 · prototype

```
HarmonixMetasound::Nodes::MidiPulseGeneratorNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Enable,CommonPinNames::Inputs::Enable)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658621"></a>

## HarmonixMetasound::Nodes::MidiPulseGeneratorNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPulseGeneratorNode.cpp, строка 37 · prototype

```
HarmonixMetasound::Nodes::MidiPulseGeneratorNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiTrack,CommonPinNames::Inputs::MidiTrackNumber)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658622"></a>

## HarmonixMetasound::Nodes::MidiPulseGeneratorNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPulseGeneratorNode.cpp, строка 38 · prototype

```
HarmonixMetasound::Nodes::MidiPulseGeneratorNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiChannel,CommonPinNames::Inputs::MidiChannelNumber)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658623"></a>

## HarmonixMetasound::Nodes::MidiPulseGeneratorNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPulseGeneratorNode.cpp, строка 45 · prototype

```
HarmonixMetasound::Nodes::MidiPulseGeneratorNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS(MidiStream,CommonPinNames::Outputs::MidiStream)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658624"></a>

## HarmonixMetasound::Nodes::MidiPulseGeneratorNode::FMidiPulseGeneratorOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPulseGeneratorNode.cpp, строка 51 · function

```
const Metasound::FNodeClassMetadata & HarmonixMetasound::Nodes::MidiPulseGeneratorNode::FMidiPulseGeneratorOperator::GetNodeInfo()
```

Границы Ctags · строки 51–73

```
53 Объявляет — using namespace Metasound;
55 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("MidiPulseGeneratorNode_DisplayName", "MIDI Pulse Generator"); Info.Description = METASOUND_LOCTEXT("MidiPulseGeneratorNode_Description", "Outputs a repeated MIDI note at the specified musical time interval"); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
70 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
72 Возвращает Info
```

<a id="sym-658625"></a>

## HarmonixMetasound::Nodes::MidiPulseGeneratorNode::FMidiPulseGeneratorOperator::GetNodeInfo::__anon94ec02640102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPulseGeneratorNode.cpp, строка 56 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::MidiPulseGeneratorNode::FMidiPulseGeneratorOperator::GetNodeInfo::__anon94ec02640102()
```

Лямбда AST · строки 56–68

```
55 Захват лямбды — []
57 Объявляет — FNodeClassMetadata Info;
58 Записывает в Info.ClassName значение GetClassName()
59 Записывает в Info.MajorVersion значение 0
60 Записывает в Info.MinorVersion значение 1
61 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MidiPulseGeneratorNode_DisplayName", "MIDI Pulse Generator")
62 Записывает в Info.Description значение METASOUND_LOCTEXT("MidiPulseGeneratorNode_Description", "Outputs a repeated MIDI note at the specified musical time interval")
63 Записывает в Info.Author значение PluginAuthor
64 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
65 Записывает в Info.DefaultInterface значение GetVertexInterface()
66 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
67 Возвращает Info
```

<a id="sym-658626"></a>

## HarmonixMetasound::Nodes::MidiPulseGeneratorNode::FMidiPulseGeneratorOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPulseGeneratorNode.cpp, строка 75 · function

```
const Metasound::FVertexInterface & HarmonixMetasound::Nodes::MidiPulseGeneratorNode::FMidiPulseGeneratorOperator::GetVertexInterface()
```

Границы Ctags · строки 75–112

```
77 Объявляет — using namespace Metasound;
79 Объявляет — static const Harmonix::Midi::Ops::FMidiPulseGenerator PulseGeneratorForDefaults;
80 Объявляет — const auto DefaultInterval = PulseGeneratorForDefaults.GetInterval();
82 Объявляет — static const FVertexInterface Interface { FInputVertexInterface { TInputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiClock)), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::DutyCycle), 1.0f), TInputDataVertex<FEnumMidiClockSubdivisionQuantizationType>( METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Interval), static_cast<int32>(DefaultInterval.Interval)), TInputDataVertex<int32>( METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::IntervalMultiplier), static_cast<int32>(DefaultInterval.IntervalMultiplier)), TInputDataVertex<FEnumMidiClockSubdivisionQuantizationType>( METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Offset), static_cast<int32>(DefaultInterval.Offset)), TInputDataVertex<int32>( METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::OffsetMultiplier), static_cast<int32>(DefaultInterval.OffsetMultiplier)), TInputDataVertex<int32>( METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiTrack), static_cast<int32>(PulseGeneratorForDefaults.Track)), TInputDataVertex<int32>( METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiChannel), static_cast<int32>(PulseGeneratorForDefaults.Channel)), TInputDataVertex<int32>( METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiNoteNumber), static_cast<int32>(PulseGeneratorForDefaults.NoteNumber)), TInputDataVertex<int32>( METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiVelocity), static_cast<int32>(PulseGeneratorForDefaults.Velocity)) }, FOutputVertexInterface { TOutputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::MidiStream)) } };
111 Возвращает Interface
```

<a id="sym-658627"></a>

## HarmonixMetasound::Nodes::MidiPulseGeneratorNode::FMidiPulseGeneratorOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPulseGeneratorNode.cpp, строка 134 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::MidiPulseGeneratorNode::FMidiPulseGeneratorOperator::CreateOperator(const Metasound::FBuildOperatorParams & InParams,Metasound::FBuildResults & OutResults)
```

AST · строки 134–159

```
136 Объявляет — FInputs Inputs { InParams.InputData.GetOrCreateDefaultDataReadReference<FMidiClock>(Inputs::MidiClockName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<bool>(Inputs::EnableName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<float>(Inputs::DutyCycleName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<Metasound::FEnumMidiClockSubdivisionQuantizationType>( Inputs::IntervalName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<int32>(Inputs::IntervalMultiplierName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<Metasound::FEnumMidiClockSubdivisionQuantizationType>( Inputs::OffsetName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<int32>(Inputs::OffsetMultiplierName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<int32>(Inputs::MidiTrackName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<int32>(Inputs::MidiChannelName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<int32>(Inputs::MidiNoteNumberName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<int32>(Inputs::MidiVelocityName, InParams.OperatorSettings), };
153 Объявляет — FOutputs Outputs { FMidiStreamWriteRef::CreateNew() };
158 Возвращает MakeUnique<FMidiPulseGeneratorOperator>(InParams, MoveTemp(Inputs), MoveTemp(Outputs))
```

<a id="sym-658628"></a>

## HarmonixMetasound::Nodes::MidiPulseGeneratorNode::FMidiPulseGeneratorOperator::FMidiPulseGeneratorOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPulseGeneratorNode.cpp, строка 161 · function

```
HarmonixMetasound::Nodes::MidiPulseGeneratorNode::FMidiPulseGeneratorOperator::FMidiPulseGeneratorOperator(const Metasound::FBuildOperatorParams & InParams,FInputs && InInputs,FOutputs && InOutputs)
```

AST · строки 161–166

```
162 Инициализирует — : Inputs(MoveTemp(InInputs)) , Outputs(MoveTemp(InOutputs))
165 Вызывает Reset(InParams)
```

<a id="sym-658629"></a>

## HarmonixMetasound::Nodes::MidiPulseGeneratorNode::FMidiPulseGeneratorOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPulseGeneratorNode.cpp, строка 168 · function

```
void HarmonixMetasound::Nodes::MidiPulseGeneratorNode::FMidiPulseGeneratorOperator::Reset(const FResetParams &)
```

AST · строки 168–172

```
170 Вызывает PulseGenerator.Reset()
171 Вызывает ApplyParameters()
```

<a id="sym-658630"></a>

## HarmonixMetasound::Nodes::MidiPulseGeneratorNode::FMidiPulseGeneratorOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPulseGeneratorNode.cpp, строка 174 · function

```
void HarmonixMetasound::Nodes::MidiPulseGeneratorNode::FMidiPulseGeneratorOperator::BindInputs(Metasound::FInputVertexInterfaceData & InVertexData)
```

AST · строки 174–190

```
176 Вызывает InVertexData.BindReadVertex(Inputs::MidiClockName, Inputs.Clock)
177 Вызывает InVertexData.BindReadVertex(Inputs::EnableName, Inputs.Enable)
178 Вызывает InVertexData.BindReadVertex(Inputs::DutyCycleName, Inputs.DutyCycle)
179 Вызывает InVertexData.BindReadVertex(Inputs::IntervalName, Inputs.Interval)
180 Вызывает InVertexData.BindReadVertex(Inputs::IntervalMultiplierName, Inputs.IntervalMultiplier)
181 Вызывает InVertexData.BindReadVertex(Inputs::OffsetName, Inputs.Offset)
182 Вызывает InVertexData.BindReadVertex(Inputs::OffsetMultiplierName, Inputs.OffsetMultiplier)
183 Вызывает InVertexData.BindReadVertex(Inputs::MidiTrackName, Inputs.Track)
184 Вызывает InVertexData.BindReadVertex(Inputs::MidiChannelName, Inputs.Channel)
185 Вызывает InVertexData.BindReadVertex(Inputs::MidiNoteNumberName, Inputs.NoteNumber)
186 Вызывает InVertexData.BindReadVertex(Inputs::MidiVelocityName, Inputs.Velocity)
188 Вызывает PulseGenerator.Reset()
189 Вызывает ApplyParameters()
```

<a id="sym-658631"></a>

## HarmonixMetasound::Nodes::MidiPulseGeneratorNode::FMidiPulseGeneratorOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPulseGeneratorNode.cpp, строка 192 · function

```
void HarmonixMetasound::Nodes::MidiPulseGeneratorNode::FMidiPulseGeneratorOperator::BindOutputs(Metasound::FOutputVertexInterfaceData & InVertexData)
```

Передаёт управление InVertexData.BindReadVertex с аргументами Outputs::MidiStreamName, Outputs.MidiStream. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает InVertexData.BindReadVertex(Outputs::MidiStreamName, Outputs.MidiStream)
```

<a id="sym-658632"></a>

## HarmonixMetasound::Nodes::MidiPulseGeneratorNode::FMidiPulseGeneratorOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPulseGeneratorNode.cpp, строка 197 · function

```
void HarmonixMetasound::Nodes::MidiPulseGeneratorNode::FMidiPulseGeneratorOperator::Execute()
```

AST · строки 197–202

```
199 Вызывает ApplyParameters()
201 Вызывает PulseGenerator.Process(*Inputs.Clock, *Outputs.MidiStream)
```

<a id="sym-658633"></a>

## HarmonixMetasound::Nodes::MidiPulseGeneratorNode::FMidiPulseGeneratorOperator::ApplyParameters

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiPulseGeneratorNode.cpp, строка 204 · function

```
void HarmonixMetasound::Nodes::MidiPulseGeneratorNode::FMidiPulseGeneratorOperator::ApplyParameters()
```

AST · строки 204–219

```
206 Вызывает PulseGenerator.Enable(*Inputs.Enable)
207 Записывает в PulseGenerator.Track значение *Inputs.Track
208 Записывает в PulseGenerator.Channel значение *Inputs.Channel
209 Записывает в PulseGenerator.NoteNumber значение *Inputs.NoteNumber
210 Записывает в PulseGenerator.Velocity значение *Inputs.Velocity
211 Вызывает PulseGenerator.SetInterval( { *Inputs.Interval, *Inputs.Offset, static_cast<uint16>(*Inputs.IntervalMultiplier), static_cast<uint16>(*Inputs.OffsetMultiplier) })
218 Вызывает PulseGenerator.SetDutyCycle(*Inputs.DutyCycle)
```

<a id="sym-658634"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiQuantizeTriggerNode.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHarmonixMetasoundMidiQuantizeTriggerNode,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-658635"></a>

## HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiQuantizeTriggerNode.cpp, строка 24 · prototype

```
HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiClock,CommonPinNames::Inputs::MidiClock)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658636"></a>

## HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiQuantizeTriggerNode.cpp, строка 35 · function

```
const FNodeClassName & HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::GetClassName()
```

Границы Ctags · строки 35–39

```
37 Объявляет — static const FNodeClassName ClassName { HarmonixNodeNamespace, "MidiQuantizeTriggerNode", "" };
38 Возвращает ClassName
```

<a id="sym-658637"></a>

## HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::GetCurrentMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiQuantizeTriggerNode.cpp, строка 41 · function

```
int32 HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::GetCurrentMajorVersion()
```

AST · строки 41–44

```
43 Возвращает 0
```

<a id="sym-658638"></a>

## HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::FMidiQuantizeTriggerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiQuantizeTriggerNode.cpp, строка 63 · function

```
HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::FMidiQuantizeTriggerOperator(const FBuildOperatorParams & InParams,FInputs && InInputs,FOutputs && InOutputs)
```

AST · строки 63–67

```
64 Инициализирует — : Inputs(MoveTemp(InInputs)), Outputs(MoveTemp(InOutputs))
66 Вызывает PulseGenerator.Enable(true)
```

<a id="sym-658639"></a>

## HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiQuantizeTriggerNode.cpp, строка 69 · function

```
const FNodeClassMetadata & HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::GetNodeInfo()
```

Границы Ctags · строки 69–88

```
71 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = GetCurrentMajorVersion(); Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("MidiQuantizeTriggerNode_DisplayName", "MIDI Quantize/Delay Trigger Node"); Info.Description = METASOUND_LOCTEXT("MidiQuantizeTriggernode_Description", "Quantize an input trigger to a musical subdivision. Will delay the trigger to the next best subdivision or immediately play if it's close enough to the last subdivision based on the given tolerance."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.Keywords = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
86 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
87 Возвращает Info
```

<a id="sym-658640"></a>

## HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::GetNodeInfo::__anon20b11cb90102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiQuantizeTriggerNode.cpp, строка 72 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::GetNodeInfo::__anon20b11cb90102()
```

Лямбда AST · строки 72–84

```
71 Захват лямбды — []
73 Объявляет — FNodeClassMetadata Info;
74 Записывает в Info.ClassName значение GetClassName()
75 Записывает в Info.MajorVersion значение GetCurrentMajorVersion()
76 Записывает в Info.MinorVersion значение 1
77 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MidiQuantizeTriggerNode_DisplayName", "MIDI Quantize/Delay Trigger Node")
78 Записывает в Info.Description значение METASOUND_LOCTEXT("MidiQuantizeTriggernode_Description", "Quantize an input trigger to a musical subdivision. Will delay the trigger to the next best subdivision or immediately play if it's close enough to the last subdivision based on the given tolerance.")
79 Записывает в Info.Author значение PluginAuthor
80 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
81 Записывает в Info.DefaultInterface значение GetVertexInterface()
82 Записывает в Info.Keywords значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
83 Возвращает Info
```

<a id="sym-658641"></a>

## HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiQuantizeTriggerNode.cpp, строка 90 · function

```
const FVertexInterface & HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::GetVertexInterface()
```

Границы Ctags · строки 90–114

```
92 Объявляет — using namespace Metasound;
94 Объявляет — auto CreateVertexInterface = []() -> FVertexInterface { FInputVertexInterface InputVertexInterface { TInputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiClock)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::TriggerInput)), TInputDataVertex<FEnumMidiClockSubdivisionQuantizationType>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Quantization), (int32)EMidiClockSubdivisionQuantization::Beat), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Tolerance), 0.1f) }; FOutputVertexInterface OutputVertexInterface { TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::TriggerOutput)) }; return FVertexInterface(InputVertexInterface, OutputVertexInterface); };
112 Объявляет — static FVertexInterface VertexInterface = CreateVertexInterface();
113 Возвращает VertexInterface
```

<a id="sym-658642"></a>

## HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::GetVertexInterface::__anon20b11cb90202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiQuantizeTriggerNode.cpp, строка 95 · function

```
FVertexInterface HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::GetVertexInterface::__anon20b11cb90202()
```

Лямбда AST · строки 95–110

```
94 Захват лямбды — []
96 Объявляет — FInputVertexInterface InputVertexInterface { TInputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiClock)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::TriggerInput)), TInputDataVertex<FEnumMidiClockSubdivisionQuantizationType>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Quantization), (int32)EMidiClockSubdivisionQuantization::Beat), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Tolerance), 0.1f) };
104 Объявляет — FOutputVertexInterface OutputVertexInterface { TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::TriggerOutput)) };
109 Возвращает FVertexInterface(InputVertexInterface, OutputVertexInterface)
```

<a id="sym-658643"></a>

## HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiQuantizeTriggerNode.cpp, строка 116 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 116–134

```
118 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
120 Объявляет — FInputs Inputs { InputData.GetOrCreateDefaultDataReadReference<FMidiClock>(Inputs::MidiClockName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FTrigger>(Inputs::TriggerInputName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FEnumMidiClockSubdivisionQuantizationType>(Inputs::QuantizationName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>(Inputs::ToleranceName, InParams.OperatorSettings), };
128 Объявляет — FOutputs Outputs { FTriggerWriteRef::CreateNew(InParams.OperatorSettings) };
133 Возвращает MakeUnique<FMidiQuantizeTriggerOperator>(InParams, MoveTemp(Inputs), MoveTemp(Outputs))
```

<a id="sym-658644"></a>

## HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiQuantizeTriggerNode.cpp, строка 136 · function

```
void HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 136–142

```
138 Вызывает InVertexData.BindReadVertex(Inputs::MidiClockName, Inputs.MidiClock)
139 Вызывает InVertexData.BindReadVertex(Inputs::TriggerInputName, Inputs.Trigger)
140 Вызывает InVertexData.BindReadVertex(Inputs::QuantizationName, Inputs.Quantization)
141 Вызывает InVertexData.BindReadVertex(Inputs::ToleranceName, Inputs.Tolerance)
```

<a id="sym-658645"></a>

## HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiQuantizeTriggerNode.cpp, строка 144 · function

```
void HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

Передаёт управление InVertexData.BindReadVertex с аргументами Outputs::TriggerOutputName, Outputs.Trigger. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает InVertexData.BindReadVertex(Outputs::TriggerOutputName, Outputs.Trigger)
```

<a id="sym-658646"></a>

## HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiQuantizeTriggerNode.cpp, строка 149 · function

```
void HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::Reset(const FResetParams & Params)
```

AST · строки 149–156

```
151 Вызывает Outputs.Trigger->Reset()
152 Вызывает PulseGenerator.Reset()
153 Записывает в bCanTriggerImmediate значение true
154 Записывает в bTriggerOnSubdivision значение false
155 Вызывает PulseGenerator.Reset()
```

<a id="sym-658647"></a>

## HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiQuantizeTriggerNode.cpp, строка 158 · function

```
void HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::Execute()
```

AST · строки 158–245

```
160 Объявляет — using namespace HarmonixMetasound;
161 Объявляет — using namespace HarmonixMetasound::MidiClockMessageTypes;
162 Объявляет — using namespace Harmonix::Midi::Ops;
164 Вызывает Outputs.Trigger->AdvanceBlock()
165 Вызывает PulseGenerator.SetInterval({ *Inputs.Quantization, *Inputs.Quantization, 1, 0 })
172 Объявляет — const float Tolerance = FMath::Clamp(*Inputs.Tolerance, 0.0f, 1.0f);
173 Вызывает Inputs.Trigger->ExecuteBlock( [](int32, int32) {}, [this, &Tolerance](int32 StartFrame, int32 EndFrame) { // we can ignore triggers if we have already cued up a trigger for the next subdivision // AND we can't trigger anything immediately
					if (bTriggerOnSubdivision && !bCanTriggerImmediate)
					{
						return;
					}
					
					int32 TickAtFrame = Inputs.MidiClock->GetNextTickToProcessAtBlockFrame(StartFrame);
					const ISongMapEvaluator& SongMaps = Inputs.MidiClock->GetSongMapEvaluator();

					int32 LowerTick = 0;
					int32 UpperTick = 0;
					SongMaps.GetTicksForNearestSubdivision(TickAtFrame, *Inputs.Quantization, LowerTick, UpperTick);
					int32 NearestTick =  ((TickAtFrame - LowerTick) < (UpperTick - TickAtFrame)) ? LowerTick : UpperTick;

					// invalid tick range
					if (LowerTick >= UpperTick)
					{
						return;
					}
					
					if (NearestTick >= TickAtFrame)
					{
						// the nearest tick is in the future, so we can cue it up to trigger with the subdivision trigger node
						// we also know at this point we can't trigger anything immediately anymore bTriggerOnSubdivision = true; bCanTriggerImmediate = false; } else if (UpperTick > TickAtFrame) { if (!bCanTriggerImmediate) { bTriggerOnSubdivision = true; } else { // the nearest tick is in the past, and the upper tick is in the future... // see if the tick is within our tolerance float PctInInterval = 2.0f * static_cast<float>(TickAtFrame - LowerTick) / static_cast<float>(UpperTick - LowerTick); if (PctInInterval <= Tolerance) { Outputs.Trigger->TriggerFrame(StartFrame); } else { // otherwise, cue it up for the future bTriggerOnSubdivision = true; } // prevent other immediate triggers from happening until the next subdivision bCanTriggerImmediate = false; } } })
231 Вызывает PulseGenerator.Process(*Inputs.MidiClock, [this](const FPulseGenerator::FPulseInfo& Pulse) { if (bTriggerOnSubdivision) { Outputs.Trigger->TriggerFrame(Pulse.BlockFrameIndex); } // if we triggered this subdivision, don't allow immediate triggers to happen // since it would be for the same subdivision bCanTriggerImmediate = !bTriggerOnSubdivision; bTriggerOnSubdivision = false; }, [](const FPulseGenerator::FPulseInfo&) {})
```

<a id="sym-658648"></a>

## HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::Execute::__anon20b11cb90302

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiQuantizeTriggerNode.cpp, строка 174 · function

```
HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::Execute::__anon20b11cb90302(int32, int32)
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — []
174 Пустое тело функции.
```

<a id="sym-658649"></a>

## HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::Execute::__anon20b11cb90402

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiQuantizeTriggerNode.cpp, строка 176 · function

```
HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::Execute::__anon20b11cb90402(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 176–229

```
175 Захват лямбды — [this, &Tolerance]
179 Если (bTriggerOnSubdivision && !bCanTriggerImmediate)
181   Завершает вызов без значения
184 Объявляет — int32 TickAtFrame = Inputs.MidiClock->GetNextTickToProcessAtBlockFrame(StartFrame);
185 Объявляет — const ISongMapEvaluator& SongMaps = Inputs.MidiClock->GetSongMapEvaluator();
187 Объявляет — int32 LowerTick = 0;
188 Объявляет — int32 UpperTick = 0;
189 Вызывает SongMaps.GetTicksForNearestSubdivision(TickAtFrame, *Inputs.Quantization, LowerTick, UpperTick)
190 Объявляет — int32 NearestTick = ((TickAtFrame - LowerTick) < (UpperTick - TickAtFrame)) ? LowerTick : UpperTick;
193 Если (LowerTick >= UpperTick)
195   Завершает вызов без значения
198 Если (NearestTick >= TickAtFrame)
202   Записывает в bTriggerOnSubdivision значение true
203   Записывает в bCanTriggerImmediate значение false
205 Иначе
205   Если (UpperTick > TickAtFrame)
207     Если (!bCanTriggerImmediate)
209       Записывает в bTriggerOnSubdivision значение true
211     Иначе
215       Объявляет — float PctInInterval = 2.0f * static_cast<float>(TickAtFrame - LowerTick) / static_cast<float>(UpperTick - LowerTick);
216       Если (PctInInterval <= Tolerance)
218         Вызывает Outputs.Trigger->TriggerFrame(StartFrame)
220       Иначе
223         Записывает в bTriggerOnSubdivision значение true
226       Записывает в bCanTriggerImmediate значение false
```

<a id="sym-658650"></a>

## HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::Execute::__anon20b11cb90502

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiQuantizeTriggerNode.cpp, строка 233 · function

```
HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::Execute::__anon20b11cb90502(const FPulseGenerator::FPulseInfo& Pulse)
```

Лямбда AST · строки 233–243

```
232 Захват лямбды — [this]
234 Если (bTriggerOnSubdivision)
236   Вызывает Outputs.Trigger->TriggerFrame(Pulse.BlockFrameIndex)
241 Записывает в bCanTriggerImmediate значение !bTriggerOnSubdivision
242 Записывает в bTriggerOnSubdivision значение false
```

<a id="sym-658651"></a>

## HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::Execute::__anon20b11cb90602

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiQuantizeTriggerNode.cpp, строка 244 · function

```
HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::FMidiQuantizeTriggerOperator::Execute::__anon20b11cb90602(const FPulseGenerator::FPulseInfo&)
```

Лямбда AST · строки 244–244

```
244 Захват лямбды — []
244 Пустое тело функции.
```

<a id="sym-658652"></a>

## HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiQuantizeTriggerNode.cpp, строка 261 · prototype

```
HarmonixMetasound::Nodes::MidiQuantizeTriggerNode::METASOUND_REGISTER_NODE(FMidiQuantizeTriggerNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-658653"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamLoggerNode.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMIDIStreamLogger,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-658654"></a>

## HarmonixMetasound::FMidiStreamLoggerOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamLoggerNode.cpp, строка 26 · prototype

```
const FNodeClassMetadata & HarmonixMetasound::FMidiStreamLoggerOperator::GetNodeInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-658655"></a>

## HarmonixMetasound::FMidiStreamLoggerOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamLoggerNode.cpp, строка 27 · prototype

```
const FVertexInterface & HarmonixMetasound::FMidiStreamLoggerOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0659.md#sym-658665)

<a id="sym-658656"></a>

## HarmonixMetasound::FMidiStreamLoggerOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamLoggerNode.cpp, строка 28 · prototype

```
TUniquePtr<IOperator> HarmonixMetasound::FMidiStreamLoggerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0659.md#sym-658666)

<a id="sym-658657"></a>

## HarmonixMetasound::FMidiStreamLoggerOperator::FMidiStreamLoggerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamLoggerNode.cpp, строка 30 · prototype

```
HarmonixMetasound::FMidiStreamLoggerOperator::FMidiStreamLoggerOperator(const FBuildOperatorParams & InParams,const FBoolReadRef & InEnabled,const FMidiStreamReadRef & InMidiStream)
```

[Разбор связанной реализации](symbols-0659.md#sym-658667)

<a id="sym-658658"></a>

## HarmonixMetasound::FMidiStreamLoggerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamLoggerNode.cpp, строка 34 · prototype

```
void HarmonixMetasound::FMidiStreamLoggerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658668)

<a id="sym-658659"></a>

## HarmonixMetasound::FMidiStreamLoggerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamLoggerNode.cpp, строка 35 · prototype

```
void HarmonixMetasound::FMidiStreamLoggerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658669)

<a id="sym-658660"></a>

## HarmonixMetasound::FMidiStreamLoggerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamLoggerNode.cpp, строка 37 · prototype

```
void HarmonixMetasound::FMidiStreamLoggerOperator::Reset(const FResetParams & ResetParams)
```

[Разбор связанной реализации](symbols-0659.md#sym-658670)

<a id="sym-658661"></a>

## HarmonixMetasound::FMidiStreamLoggerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamLoggerNode.cpp, строка 39 · prototype

```
void HarmonixMetasound::FMidiStreamLoggerOperator::Execute()
```

[Разбор связанной реализации](symbols-0659.md#sym-658671)

<a id="sym-658662"></a>

## HarmonixMetasound::FMidiStreamLoggerOperator::DumpMidiEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamLoggerNode.cpp, строка 47 · prototype

```
void HarmonixMetasound::FMidiStreamLoggerOperator::DumpMidiEvent(const FMidiStreamEvent & MidiEvent)
```

[Разбор связанной реализации](symbols-0659.md#sym-658672)

Комментарий исходника

```
** DATA
```

<a id="sym-658663"></a>

## HarmonixMetasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamLoggerNode.cpp, строка 51 · function

```
HarmonixMetasound::METASOUND_REGISTER_NODE(FMidiStreamLoggerNode) const
```

Границы Ctags · строки 51–73

```
55 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { HarmonixNodeNamespace, TEXT("MIDIStreamLogger"), TEXT("")}; Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("MIDIStreamLoggerNode_DisplayName", "MIDI Logger"); Info.Description = METASOUND_LOCTEXT("MIDIStreamLoggerNode_Description", "Receives MIDI messages and writes them to the log."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music, NodeCategories::Debug }; return Info; };
70 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
72 Возвращает Info
```

<a id="sym-658664"></a>

## HarmonixMetasound::METASOUND_REGISTER_NODE::__anone2d60ca00102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamLoggerNode.cpp, строка 56 · function

```
FNodeClassMetadata HarmonixMetasound::METASOUND_REGISTER_NODE::__anone2d60ca00102()
```

Лямбда AST · строки 56–68

```
55 Захват лямбды — []
57 Объявляет — FNodeClassMetadata Info;
58 Записывает в Info.ClassName значение { HarmonixNodeNamespace, TEXT("MIDIStreamLogger"), TEXT("")}
59 Записывает в Info.MajorVersion значение 0
60 Записывает в Info.MinorVersion значение 1
61 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MIDIStreamLoggerNode_DisplayName", "MIDI Logger")
62 Записывает в Info.Description значение METASOUND_LOCTEXT("MIDIStreamLoggerNode_Description", "Receives MIDI messages and writes them to the log.")
63 Записывает в Info.Author значение PluginAuthor
64 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
65 Записывает в Info.DefaultInterface значение GetVertexInterface()
66 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music, NodeCategories::Debug }
67 Возвращает Info
```

<a id="sym-658665"></a>

## HarmonixMetasound::FMidiStreamLoggerOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamLoggerNode.cpp, строка 75 · function

```
const FVertexInterface & HarmonixMetasound::FMidiStreamLoggerOperator::GetVertexInterface()
```

Границы Ctags · строки 75–88

```
77 Объявляет — using namespace CommonPinNames;
79 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiStream)) ), FOutputVertexInterface() );
87 Возвращает Interface
```

<a id="sym-658666"></a>

## HarmonixMetasound::FMidiStreamLoggerOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamLoggerNode.cpp, строка 90 · function

```
TUniquePtr<IOperator> HarmonixMetasound::FMidiStreamLoggerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 90–101

```
92 Объявляет — using namespace CommonPinNames;
94 Объявляет — const FMidiStreamLoggerNode& LoggerNode = static_cast<const FMidiStreamLoggerNode&>(InParams.Node);
96 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
97 Объявляет — FBoolReadRef InEnabled = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(Inputs::Enable), InParams.OperatorSettings);
98 Объявляет — FMidiStreamReadRef InMidiStream = InputData.GetOrCreateDefaultDataReadReference<FMidiStream>(METASOUND_GET_PARAM_NAME(Inputs::MidiStream), InParams.OperatorSettings);
100 Возвращает MakeUnique<FMidiStreamLoggerOperator>(InParams, InEnabled, InMidiStream)
```

<a id="sym-658667"></a>

## HarmonixMetasound::FMidiStreamLoggerOperator::FMidiStreamLoggerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamLoggerNode.cpp, строка 103 · function

```
HarmonixMetasound::FMidiStreamLoggerOperator::FMidiStreamLoggerOperator(const FBuildOperatorParams & InParams,const FBoolReadRef & InEnabled,const FMidiStreamReadRef & InMidiStream)
```

AST · строки 103–111

```
107 Инициализирует — : EnableInPin(InEnabled) , MidiStreamInPin(InMidiStream)
110 Вызывает Reset(InParams)
```

<a id="sym-658668"></a>

## HarmonixMetasound::FMidiStreamLoggerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamLoggerNode.cpp, строка 113 · function

```
void HarmonixMetasound::FMidiStreamLoggerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 113–119

```
115 Объявляет — using namespace CommonPinNames;
117 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Enable), EnableInPin)
118 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::MidiStream), MidiStreamInPin)
```

<a id="sym-658669"></a>

## HarmonixMetasound::FMidiStreamLoggerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamLoggerNode.cpp, строка 121 · function

```
void HarmonixMetasound::FMidiStreamLoggerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 121–123

```
122 Пустое тело функции.
```

<a id="sym-658670"></a>

## HarmonixMetasound::FMidiStreamLoggerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamLoggerNode.cpp, строка 125 · function

```
void HarmonixMetasound::FMidiStreamLoggerOperator::Reset(const FResetParams & ResetParams)
```

AST · строки 125–127

```
126 Пустое тело функции.
```

<a id="sym-658671"></a>

## HarmonixMetasound::FMidiStreamLoggerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamLoggerNode.cpp, строка 129 · function

```
void HarmonixMetasound::FMidiStreamLoggerOperator::Execute()
```

AST · строки 129–140

```
131 Если (!*EnableInPin)
133   Завершает вызов без значения
136 Перебор — for (const FMidiStreamEvent& Event : MidiStreamInPin->GetEventsInBlock())
138   Вызывает DumpMidiEvent(Event)
```

<a id="sym-658672"></a>

## HarmonixMetasound::FMidiStreamLoggerOperator::DumpMidiEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamLoggerNode.cpp, строка 142 · function

```
void HarmonixMetasound::FMidiStreamLoggerOperator::DumpMidiEvent(const FMidiStreamEvent & MidiEvent)
```

AST · строки 142–150

```
144 Вызывает UE_LOGF(LogMIDIStreamLogger, Log, "[%d] Track: %d, Auth Tick %d, Render Tick %d, Message: %ls", MidiEvent.BlockSampleFrameIndex, MidiEvent.TrackIndex, MidiEvent.AuthoredMidiTick, MidiEvent.CurrentMidiTick, *FMidiMsg::ToString(MidiEvent.MidiMessage))
```

<a id="sym-658673"></a>

## HarmonixMetasound::FMidiStreamMergeOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamMergeNode.cpp, строка 24 · prototype

```
const FNodeClassMetadata & HarmonixMetasound::FMidiStreamMergeOperator::GetNodeInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-658674"></a>

## HarmonixMetasound::FMidiStreamMergeOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamMergeNode.cpp, строка 25 · prototype

```
const FVertexInterface & HarmonixMetasound::FMidiStreamMergeOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0659.md#sym-658683)

<a id="sym-658675"></a>

## HarmonixMetasound::FMidiStreamMergeOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamMergeNode.cpp, строка 26 · prototype

```
TUniquePtr<IOperator> HarmonixMetasound::FMidiStreamMergeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0659.md#sym-658684)

<a id="sym-658676"></a>

## HarmonixMetasound::FMidiStreamMergeOperator::FMidiStreamMergeOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamMergeNode.cpp, строка 28 · prototype

```
HarmonixMetasound::FMidiStreamMergeOperator::FMidiStreamMergeOperator(const FBuildOperatorParams & InParams,const FMidiStreamReadRef & InMidiStreamA,const FMidiStreamReadRef & InMidiStreamB)
```

[Разбор связанной реализации](symbols-0659.md#sym-658685)

<a id="sym-658677"></a>

## HarmonixMetasound::FMidiStreamMergeOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamMergeNode.cpp, строка 32 · prototype

```
void HarmonixMetasound::FMidiStreamMergeOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658686)

<a id="sym-658678"></a>

## HarmonixMetasound::FMidiStreamMergeOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamMergeNode.cpp, строка 33 · prototype

```
void HarmonixMetasound::FMidiStreamMergeOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658687)

<a id="sym-658679"></a>

## HarmonixMetasound::FMidiStreamMergeOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamMergeNode.cpp, строка 35 · prototype

```
void HarmonixMetasound::FMidiStreamMergeOperator::Reset(const FResetParams & ResetParams)
```

[Разбор связанной реализации](symbols-0659.md#sym-658688)

<a id="sym-658680"></a>

## HarmonixMetasound::FMidiStreamMergeOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamMergeNode.cpp, строка 37 · prototype

```
void HarmonixMetasound::FMidiStreamMergeOperator::Execute()
```

[Разбор связанной реализации](symbols-0659.md#sym-658689)

<a id="sym-658681"></a>

## HarmonixMetasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamMergeNode.cpp, строка 49 · function

```
HarmonixMetasound::METASOUND_REGISTER_NODE(FMidiStreamMergeNode) const
```

Границы Ctags · строки 49–71

```
53 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { HarmonixNodeNamespace, TEXT("MidiStreamMerge"), TEXT("")}; Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("MIDIStreamMergeNode_DisplayName", "MIDI Merge"); Info.Description = METASOUND_LOCTEXT("MIDIStreamMergeNode_Description", "Combines two MIDI streams into a single stream."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
68 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
70 Возвращает Info
```

<a id="sym-658682"></a>

## HarmonixMetasound::METASOUND_REGISTER_NODE::__anonf7526cd00102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamMergeNode.cpp, строка 54 · function

```
FNodeClassMetadata HarmonixMetasound::METASOUND_REGISTER_NODE::__anonf7526cd00102()
```

Лямбда AST · строки 54–66

```
53 Захват лямбды — []
55 Объявляет — FNodeClassMetadata Info;
56 Записывает в Info.ClassName значение { HarmonixNodeNamespace, TEXT("MidiStreamMerge"), TEXT("")}
57 Записывает в Info.MajorVersion значение 0
58 Записывает в Info.MinorVersion значение 1
59 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MIDIStreamMergeNode_DisplayName", "MIDI Merge")
60 Записывает в Info.Description значение METASOUND_LOCTEXT("MIDIStreamMergeNode_Description", "Combines two MIDI streams into a single stream.")
61 Записывает в Info.Author значение PluginAuthor
62 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
63 Записывает в Info.DefaultInterface значение GetVertexInterface()
64 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
65 Возвращает Info
```

<a id="sym-658683"></a>

## HarmonixMetasound::FMidiStreamMergeOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamMergeNode.cpp, строка 79 · function

```
const FVertexInterface & HarmonixMetasound::FMidiStreamMergeOperator::GetVertexInterface()
```

Границы Ctags · строки 79–95

```
81 Объявляет — using namespace CommonPinNames;
82 Объявляет — using namespace MergePinNames;
84 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputMidiStreamA)), TInputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputMidiStreamB)) ), FOutputVertexInterface( TOutputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::MidiStream)) ) );
94 Возвращает Interface
```

<a id="sym-658684"></a>

## HarmonixMetasound::FMidiStreamMergeOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamMergeNode.cpp, строка 97 · function

```
TUniquePtr<IOperator> HarmonixMetasound::FMidiStreamMergeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 97–108

```
99 Объявляет — using namespace MergePinNames;
101 Объявляет — const FMidiStreamMergeNode& LoggerNode = static_cast<const FMidiStreamMergeNode&>(InParams.Node);
103 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
104 Объявляет — FMidiStreamReadRef InMidiStreamA = InputData.GetOrCreateDefaultDataReadReference<FMidiStream>(METASOUND_GET_PARAM_NAME(InputMidiStreamA), InParams.OperatorSettings);
105 Объявляет — FMidiStreamReadRef InMidiStreamB = InputData.GetOrCreateDefaultDataReadReference<FMidiStream>(METASOUND_GET_PARAM_NAME(InputMidiStreamB), InParams.OperatorSettings);
107 Возвращает MakeUnique<FMidiStreamMergeOperator>(InParams, InMidiStreamA, InMidiStreamB)
```

<a id="sym-658685"></a>

## HarmonixMetasound::FMidiStreamMergeOperator::FMidiStreamMergeOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamMergeNode.cpp, строка 110 · function

```
HarmonixMetasound::FMidiStreamMergeOperator::FMidiStreamMergeOperator(const FBuildOperatorParams & InParams,const FMidiStreamReadRef & InMidiStreamA,const FMidiStreamReadRef & InMidiStreamB)
```

AST · строки 110–118

```
113 Инициализирует — : MidiStreamAInPin(InMidiStreamA) , MidiStreamBInPin(InMidiStreamB) , MidiStreamOutPin(FMidiStreamWriteRef::CreateNew())
117 Вызывает Reset(InParams)
```

<a id="sym-658686"></a>

## HarmonixMetasound::FMidiStreamMergeOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamMergeNode.cpp, строка 120 · function

```
void HarmonixMetasound::FMidiStreamMergeOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 120–126

```
122 Объявляет — using namespace MergePinNames;
124 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputMidiStreamA), MidiStreamAInPin)
125 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputMidiStreamB), MidiStreamBInPin)
```

<a id="sym-658687"></a>

## HarmonixMetasound::FMidiStreamMergeOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamMergeNode.cpp, строка 128 · function

```
void HarmonixMetasound::FMidiStreamMergeOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 128–133

```
130 Объявляет — using namespace CommonPinNames;
132 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::MidiStream), MidiStreamOutPin)
```

<a id="sym-658688"></a>

## HarmonixMetasound::FMidiStreamMergeOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamMergeNode.cpp, строка 135 · function

```
void HarmonixMetasound::FMidiStreamMergeOperator::Reset(const FResetParams &)
```

AST · строки 135–137

```
136 Пустое тело функции.
```

<a id="sym-658689"></a>

## HarmonixMetasound::FMidiStreamMergeOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamMergeNode.cpp, строка 139 · function

```
void HarmonixMetasound::FMidiStreamMergeOperator::Execute()
```

AST · строки 139–143

```
141 Вызывает MidiStreamOutPin->PrepareBlock()
142 Вызывает FMidiStream::Merge(*MidiStreamAInPin, *MidiStreamBInPin, *MidiStreamOutPin)
```

<a id="sym-658690"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMIDIStreamSelect,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-658691"></a>

## HarmonixMetasound::FMidiStreamSelectOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 27 · prototype

```
const FNodeClassMetadata & HarmonixMetasound::FMidiStreamSelectOperator::GetNodeInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-658692"></a>

## HarmonixMetasound::FMidiStreamSelectOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 28 · prototype

```
const FVertexInterface & HarmonixMetasound::FMidiStreamSelectOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0659.md#sym-658703)

<a id="sym-658693"></a>

## HarmonixMetasound::FMidiStreamSelectOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 29 · prototype

```
TUniquePtr<IOperator> HarmonixMetasound::FMidiStreamSelectOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0659.md#sym-658704)

<a id="sym-658694"></a>

## HarmonixMetasound::FMidiStreamSelectOperator::FMidiStreamSelectOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 31 · prototype

```
HarmonixMetasound::FMidiStreamSelectOperator::FMidiStreamSelectOperator(const FBuildOperatorParams & InParams,const FMidiStreamReadRef & InMidiStreamA,const FMidiStreamReadRef & InMidiStreamB,const FInt32ReadRef & InStreamIndex,const FBoolReadRef & InImmediateNoteOff,const FBoolReadRef & InCopyInactiveNoteOffs)
```

[Разбор связанной реализации](symbols-0659.md#sym-658705)

<a id="sym-658695"></a>

## HarmonixMetasound::FMidiStreamSelectOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 38 · prototype

```
void HarmonixMetasound::FMidiStreamSelectOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658706)

<a id="sym-658696"></a>

## HarmonixMetasound::FMidiStreamSelectOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 39 · prototype

```
void HarmonixMetasound::FMidiStreamSelectOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658707)

<a id="sym-658697"></a>

## HarmonixMetasound::FMidiStreamSelectOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 41 · prototype

```
void HarmonixMetasound::FMidiStreamSelectOperator::Execute()
```

[Разбор связанной реализации](symbols-0659.md#sym-658708)

<a id="sym-658698"></a>

## HarmonixMetasound::FMidiStreamSelectOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 42 · prototype

```
void HarmonixMetasound::FMidiStreamSelectOperator::Reset(const FResetParams & ResetParams)
```

[Разбор связанной реализации](symbols-0659.md#sym-658713)

<a id="sym-658699"></a>

## HarmonixMetasound::FMidiStreamSelectOperator::CopyFromSelectedStream

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 59 · prototype

```
void HarmonixMetasound::FMidiStreamSelectOperator::CopyFromSelectedStream(int32 SelectedStreamIndex)
```

[Разбор связанной реализации](symbols-0659.md#sym-658709)

<a id="sym-658700"></a>

## HarmonixMetasound::FMidiStreamSelectOperator::MergeOrCreateNoteOffsForDeselectedStream

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 60 · prototype

```
void HarmonixMetasound::FMidiStreamSelectOperator::MergeOrCreateNoteOffsForDeselectedStream(int32 SelectedStreamIndex)
```

[Разбор связанной реализации](symbols-0659.md#sym-658711)

<a id="sym-658701"></a>

## HarmonixMetasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 64 · function

```
HarmonixMetasound::METASOUND_REGISTER_NODE(FMidiStreamSelectNode) const
```

Границы Ctags · строки 64–86

```
68 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { HarmonixNodeNamespace, TEXT("MidiStreamSelect"), TEXT("") }; Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("MIDIStreamSelectNode_DisplayName", "MIDI Select"); Info.Description = METASOUND_LOCTEXT("MIDIStreamSelectNode_Description", "Copies the output of one of the inputs to the output."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
83 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
85 Возвращает Info
```

<a id="sym-658702"></a>

## HarmonixMetasound::METASOUND_REGISTER_NODE::__anon32cc69200102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 69 · function

```
FNodeClassMetadata HarmonixMetasound::METASOUND_REGISTER_NODE::__anon32cc69200102()
```

Лямбда AST · строки 69–81

```
68 Захват лямбды — []
70 Объявляет — FNodeClassMetadata Info;
71 Записывает в Info.ClassName значение { HarmonixNodeNamespace, TEXT("MidiStreamSelect"), TEXT("") }
72 Записывает в Info.MajorVersion значение 0
73 Записывает в Info.MinorVersion значение 1
74 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MIDIStreamSelectNode_DisplayName", "MIDI Select")
75 Записывает в Info.Description значение METASOUND_LOCTEXT("MIDIStreamSelectNode_Description", "Copies the output of one of the inputs to the output.")
76 Записывает в Info.Author значение PluginAuthor
77 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
78 Записывает в Info.DefaultInterface значение GetVertexInterface()
79 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
80 Возвращает Info
```

<a id="sym-658703"></a>

## HarmonixMetasound::FMidiStreamSelectOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 97 · function

```
const FVertexInterface & HarmonixMetasound::FMidiStreamSelectOperator::GetVertexInterface()
```

Границы Ctags · строки 97–116

```
99 Объявляет — using namespace CommonPinNames;
100 Объявляет — using namespace SelectPinNames;
102 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputMidiStreamA)), TInputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputMidiStreamB)), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputStreamIndex)), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputImmediateNoteOff), true), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputCopyInactiveNoteOffs), true) ), FOutputVertexInterface( TOutputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::MidiStream)) ) );
115 Возвращает Interface
```

<a id="sym-658704"></a>

## HarmonixMetasound::FMidiStreamSelectOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 118 · function

```
TUniquePtr<IOperator> HarmonixMetasound::FMidiStreamSelectOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 118–132

```
120 Объявляет — using namespace SelectPinNames;
122 Объявляет — const FMidiStreamSelectNode& LoggerNode = static_cast<const FMidiStreamSelectNode&>(InParams.Node);
124 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
125 Объявляет — FMidiStreamReadRef InMidiStreamA = InputData.GetOrCreateDefaultDataReadReference<FMidiStream>(METASOUND_GET_PARAM_NAME(InputMidiStreamA), InParams.OperatorSettings);
126 Объявляет — FMidiStreamReadRef InMidiStreamB = InputData.GetOrCreateDefaultDataReadReference<FMidiStream>(METASOUND_GET_PARAM_NAME(InputMidiStreamB), InParams.OperatorSettings);
127 Объявляет — FInt32ReadRef InStreamIndex = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputStreamIndex), InParams.OperatorSettings);
128 Объявляет — FBoolReadRef InImmediateNoteOff = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputImmediateNoteOff), InParams.OperatorSettings);
129 Объявляет — FBoolReadRef InCopyInactiveNoteOffs = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputCopyInactiveNoteOffs), InParams.OperatorSettings);
131 Возвращает MakeUnique<FMidiStreamSelectOperator>(InParams, InMidiStreamA, InMidiStreamB, InStreamIndex, InImmediateNoteOff, InCopyInactiveNoteOffs)
```

<a id="sym-658705"></a>

## HarmonixMetasound::FMidiStreamSelectOperator::FMidiStreamSelectOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 134 · function

```
HarmonixMetasound::FMidiStreamSelectOperator::FMidiStreamSelectOperator(const FBuildOperatorParams & InParams,const FMidiStreamReadRef & InMidiStreamA,const FMidiStreamReadRef & InMidiStreamB,const FInt32ReadRef & InStreamIndex,const FBoolReadRef & InImmediateNoteOff,const FBoolReadRef & InCopyInactiveNoteOffs)
```

AST · строки 134–148

```
140 Инициализирует — : MidiStreamAInPin(InMidiStreamA) , MidiStreamBInPin(InMidiStreamB) , StreamIndexInPin(InStreamIndex) , ImmediateNoteOffInPin(InImmediateNoteOff) , CopyInactiveNoteOffsInPin(InCopyInactiveNoteOffs) , MidiStreamOutPin(FMidiStreamWriteRef::CreateNew())
147 Вызывает Reset(InParams)
```

<a id="sym-658706"></a>

## HarmonixMetasound::FMidiStreamSelectOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 150 · function

```
void HarmonixMetasound::FMidiStreamSelectOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 150–159

```
152 Объявляет — using namespace SelectPinNames;
154 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputMidiStreamA), MidiStreamAInPin)
155 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputMidiStreamB), MidiStreamBInPin)
156 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputStreamIndex), StreamIndexInPin)
157 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputImmediateNoteOff), ImmediateNoteOffInPin)
158 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputCopyInactiveNoteOffs), CopyInactiveNoteOffsInPin)
```

<a id="sym-658707"></a>

## HarmonixMetasound::FMidiStreamSelectOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 161 · function

```
void HarmonixMetasound::FMidiStreamSelectOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 161–166

```
163 Объявляет — using namespace CommonPinNames;
165 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::MidiStream), MidiStreamOutPin)
```

<a id="sym-658708"></a>

## HarmonixMetasound::FMidiStreamSelectOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 168 · function

```
void HarmonixMetasound::FMidiStreamSelectOperator::Execute()
```

AST · строки 168–183

```
170 Вызывает MidiStreamOutPin->PrepareBlock()
172 Если (*StreamIndexInPin > 1 || *StreamIndexInPin < 0)
174   Завершает вызов без значения
177 Объявляет — int32 NewCurrentStreamIndex = *StreamIndexInPin;
179 Вызывает CopyFromSelectedStream(NewCurrentStreamIndex)
180 Вызывает MergeOrCreateNoteOffsForDeselectedStream(NewCurrentStreamIndex)
182 Записывает в CurrentStreamIndex значение NewCurrentStreamIndex
```

<a id="sym-658709"></a>

## HarmonixMetasound::FMidiStreamSelectOperator::CopyFromSelectedStream

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 185 · function

```
void HarmonixMetasound::FMidiStreamSelectOperator::CopyFromSelectedStream(int32 SelectedStreamIndex)
```

AST · строки 185–206

```
187 Объявляет — const FMidiStreamReadRef SourceStream = SelectedStreamIndex == 0 ? MidiStreamAInPin : MidiStreamBInPin;
190 Вызывает FMidiStream::Copy( *SourceStream, *MidiStreamOutPin, [this](const FMidiStreamEvent& Event) { if (Event.MidiMessage.IsNoteOn()) { PlayingVoices.Add(Event.GetVoiceId()); } else if (Event.MidiMessage.IsNoteOff()) { PlayingVoices.Remove(Event.GetVoiceId()); } return true; })
```

<a id="sym-658710"></a>

## HarmonixMetasound::FMidiStreamSelectOperator::CopyFromSelectedStream::__anon32cc69200202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 194 · function

```
HarmonixMetasound::FMidiStreamSelectOperator::CopyFromSelectedStream::__anon32cc69200202(const FMidiStreamEvent& Event)
```

Лямбда AST · строки 194–205

```
193 Захват лямбды — [this]
195 Если (Event.MidiMessage.IsNoteOn())
197   Вызывает PlayingVoices.Add(Event.GetVoiceId())
199 Иначе
199   Если (Event.MidiMessage.IsNoteOff())
201     Вызывает PlayingVoices.Remove(Event.GetVoiceId())
204 Возвращает true
```

<a id="sym-658711"></a>

## HarmonixMetasound::FMidiStreamSelectOperator::MergeOrCreateNoteOffsForDeselectedStream

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 208 · function

```
void HarmonixMetasound::FMidiStreamSelectOperator::MergeOrCreateNoteOffsForDeselectedStream(int32 SelectedStreamIndex)
```

AST · строки 208–249

```
210 Объявляет — FMidiStreamReadRef InactiveStream = SelectedStreamIndex == 0 ? MidiStreamBInPin : MidiStreamAInPin;
212 Если (*ImmediateNoteOffInPin)
215   Если (CurrentStreamIndex != SelectedStreamIndex && !PlayingVoices.IsEmpty())
217     Перебор — for (FMidiVoiceId VoiceId : PlayingVoices)
219       Объявляет — uint8 MidiCh;
220       Объявляет — uint8 MidiNote;
221       Вызывает VoiceId.GetChannelAndNote(MidiCh, MidiNote)
222       Объявляет — FMidiStreamEvent MidiEvent(VoiceId, FMidiMsg::CreateNoteOff(MidiCh, MidiNote));
223       Записывает в MidiEvent.BlockSampleFrameIndex значение 0
224       Записывает в MidiEvent.AuthoredMidiTick значение 0
225       Записывает в MidiEvent.CurrentMidiTick значение 0
226       Записывает в MidiEvent.TrackIndex значение 1
227       Вызывает MidiStreamOutPin->InsertNoteOffEventOrCancelPendingNoteOn(MidiEvent)
229     Вызывает PlayingVoices.Empty()
232 Иначе
232   Если (*CopyInactiveNoteOffsInPin)
235     Вызывает FMidiStream::Merge( *InactiveStream, *MidiStreamOutPin, [this](const FMidiStreamEvent& Event) { if (Event.MidiMessage.IsNoteOff() && PlayingVoices.Contains(Event.GetVoiceId())) { PlayingVoices.Remove(Event.GetVoiceId()); return true; } return false; })
```

<a id="sym-658712"></a>

## HarmonixMetasound::FMidiStreamSelectOperator::MergeOrCreateNoteOffsForDeselectedStream::__anon32cc69200302

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 239 · function

```
HarmonixMetasound::FMidiStreamSelectOperator::MergeOrCreateNoteOffsForDeselectedStream::__anon32cc69200302(const FMidiStreamEvent& Event)
```

Лямбда AST · строки 239–247

```
238 Захват лямбды — [this]
240 Если (Event.MidiMessage.IsNoteOff() && PlayingVoices.Contains(Event.GetVoiceId()))
242   Вызывает PlayingVoices.Remove(Event.GetVoiceId())
243   Возвращает true
246 Возвращает false
```

<a id="sym-658713"></a>

## HarmonixMetasound::FMidiStreamSelectOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamSelectNode.cpp, строка 251 · function

```
void HarmonixMetasound::FMidiStreamSelectOperator::Reset(const FResetParams & ResetParams)
```

AST · строки 251–258

```
253 Записывает в CurrentStreamIndex значение -1
254 Вызывает PlayingVoices.Empty()
256 Вызывает MidiStreamOutPin->PrepareBlock()
257 Вызывает MidiStreamOutPin->ResetClock()
```

<a id="sym-658714"></a>

## HarmonixMetasound::Nodes::MidiTrackFilter::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTrackFilterNode.cpp, строка 23 · function

```
const FNodeClassName & HarmonixMetasound::Nodes::MidiTrackFilter::GetClassName()
```

Границы Ctags · строки 23–32

```
25 Объявляет — static FNodeClassName ClassName { HarmonixNodeNamespace, "MidiStreamTrackFilter", "" };
31 Возвращает ClassName
```

<a id="sym-658715"></a>

## HarmonixMetasound::Nodes::MidiTrackFilter::GetCurrentMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTrackFilterNode.cpp, строка 34 · function

```
int32 HarmonixMetasound::Nodes::MidiTrackFilter::GetCurrentMajorVersion()
```

AST · строки 34–37

```
36 Возвращает 1
```

<a id="sym-658716"></a>

## HarmonixMetasound::Nodes::MidiTrackFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTrackFilterNode.cpp, строка 41 · prototype

```
HarmonixMetasound::Nodes::MidiTrackFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Enable,CommonPinNames::Inputs::Enable)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658717"></a>

## HarmonixMetasound::Nodes::MidiTrackFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTrackFilterNode.cpp, строка 42 · prototype

```
HarmonixMetasound::Nodes::MidiTrackFilter::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiStream,CommonPinNames::Inputs::MidiStream)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658718"></a>

## HarmonixMetasound::Nodes::MidiTrackFilter::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTrackFilterNode.cpp, строка 50 · prototype

```
HarmonixMetasound::Nodes::MidiTrackFilter::Outputs::DEFINE_METASOUND_PARAM_ALIAS(MidiStream,CommonPinNames::Outputs::MidiStream)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658719"></a>

## HarmonixMetasound::Nodes::MidiTrackFilter::FMidiStreamTrackFilterOperator_V1::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTrackFilterNode.cpp, строка 56 · function

```
const FNodeClassMetadata & HarmonixMetasound::Nodes::MidiTrackFilter::FMidiStreamTrackFilterOperator_V1::GetNodeInfo()
```

Границы Ctags · строки 56–76

```
58 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("MIDIStreamTrackFilterNodeV1_DisplayName", "MIDI Stream Track Filter"); Info.Description = METASOUND_LOCTEXT("MIDIStreamTrackFilterNodeV1_Description", "Duplicates the incoming MIDI stream to its output after filtering tracks from the input MIDI Stream"); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
73 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
75 Возвращает Info
```

<a id="sym-658720"></a>

## HarmonixMetasound::Nodes::MidiTrackFilter::FMidiStreamTrackFilterOperator_V1::GetNodeInfo::__anon2f648ebb0102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTrackFilterNode.cpp, строка 59 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::MidiTrackFilter::FMidiStreamTrackFilterOperator_V1::GetNodeInfo::__anon2f648ebb0102()
```

Лямбда AST · строки 59–71

```
58 Захват лямбды — []
60 Объявляет — FNodeClassMetadata Info;
61 Записывает в Info.ClassName значение GetClassName()
62 Записывает в Info.MajorVersion значение 1
63 Записывает в Info.MinorVersion значение 0
64 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MIDIStreamTrackFilterNodeV1_DisplayName", "MIDI Stream Track Filter")
65 Записывает в Info.Description значение METASOUND_LOCTEXT("MIDIStreamTrackFilterNodeV1_Description", "Duplicates the incoming MIDI stream to its output after filtering tracks from the input MIDI Stream")
66 Записывает в Info.Author значение PluginAuthor
67 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
68 Записывает в Info.DefaultInterface значение GetVertexInterface()
69 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
70 Возвращает Info
```

<a id="sym-658721"></a>

## HarmonixMetasound::Nodes::MidiTrackFilter::FMidiStreamTrackFilterOperator_V1::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTrackFilterNode.cpp, строка 78 · function

```
const FVertexInterface & HarmonixMetasound::Nodes::MidiTrackFilter::FMidiStreamTrackFilterOperator_V1::GetVertexInterface()
```

Границы Ctags · строки 78–94

```
80 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiStream)), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MinTrackIndex), 0), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MaxTrackIndex), 0), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::IncludeConductorTrack), false) ), FOutputVertexInterface( TOutputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::MidiStream)) ) );
93 Возвращает Interface
```

<a id="sym-658722"></a>

## HarmonixMetasound::Nodes::MidiTrackFilter::FMidiStreamTrackFilterOperator_V1::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTrackFilterNode.cpp, строка 110 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::MidiTrackFilter::FMidiStreamTrackFilterOperator_V1::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 110–129

```
112 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
114 Объявляет — FInputs Inputs { InputData.GetOrCreateDefaultDataReadReference<bool>(Inputs::EnableName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FMidiStream>(Inputs::MidiStreamName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<int32>(Inputs::MinTrackIndexName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<int32>(Inputs::MaxTrackIndexName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<bool>(Inputs::IncludeConductorTrackName, InParams.OperatorSettings) };
123 Объявляет — FOutputs Outputs { FMidiStreamWriteRef::CreateNew() };
128 Возвращает MakeUnique<FMidiStreamTrackFilterOperator_V1>(InParams, MoveTemp(Inputs), MoveTemp(Outputs))
```

<a id="sym-658723"></a>

## HarmonixMetasound::Nodes::MidiTrackFilter::FMidiStreamTrackFilterOperator_V1::FMidiStreamTrackFilterOperator_V1

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTrackFilterNode.cpp, строка 131 · function

```
HarmonixMetasound::Nodes::MidiTrackFilter::FMidiStreamTrackFilterOperator_V1::FMidiStreamTrackFilterOperator_V1(const FBuildOperatorParams & InParams,FInputs && InInputs,FOutputs && InOutputs)
```

AST · строки 131–136

```
132 Инициализирует — : Inputs(MoveTemp(InInputs)) , Outputs(MoveTemp(InOutputs))
135 Вызывает Reset(InParams)
```

<a id="sym-658724"></a>

## HarmonixMetasound::Nodes::MidiTrackFilter::FMidiStreamTrackFilterOperator_V1::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTrackFilterNode.cpp, строка 139 · function

```
void HarmonixMetasound::Nodes::MidiTrackFilter::FMidiStreamTrackFilterOperator_V1::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 139–146

```
141 Вызывает InVertexData.BindReadVertex(Inputs::EnableName, Inputs.Enabled)
142 Вызывает InVertexData.BindReadVertex(Inputs::MidiStreamName, Inputs.MidiStream)
143 Вызывает InVertexData.BindReadVertex(Inputs::MinTrackIndexName, Inputs.MinTrackIndex)
144 Вызывает InVertexData.BindReadVertex(Inputs::MaxTrackIndexName, Inputs.MaxTrackIndex)
145 Вызывает InVertexData.BindReadVertex(Inputs::IncludeConductorTrackName, Inputs.IncludeConductorTrack)
```

<a id="sym-658725"></a>

## HarmonixMetasound::Nodes::MidiTrackFilter::FMidiStreamTrackFilterOperator_V1::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTrackFilterNode.cpp, строка 148 · function

```
void HarmonixMetasound::Nodes::MidiTrackFilter::FMidiStreamTrackFilterOperator_V1::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

Передаёт управление InVertexData.BindReadVertex с аргументами Outputs::MidiStreamName, Outputs.MidiStream. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает InVertexData.BindReadVertex(Outputs::MidiStreamName, Outputs.MidiStream)
```

<a id="sym-658726"></a>

## HarmonixMetasound::Nodes::MidiTrackFilter::FMidiStreamTrackFilterOperator_V1::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTrackFilterNode.cpp, строка 153 · function

```
void HarmonixMetasound::Nodes::MidiTrackFilter::FMidiStreamTrackFilterOperator_V1::Reset(const FResetParams &)
```

AST · строки 153–155

```
154 Пустое тело функции.
```

<a id="sym-658727"></a>

## HarmonixMetasound::Nodes::MidiTrackFilter::FMidiStreamTrackFilterOperator_V1::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTrackFilterNode.cpp, строка 157 · function

```
void HarmonixMetasound::Nodes::MidiTrackFilter::FMidiStreamTrackFilterOperator_V1::Execute()
```

AST · строки 157–167

```
159 Вызывает Filter.SetTrackRange(*Inputs.MinTrackIndex, *Inputs.MaxTrackIndex, *Inputs.IncludeConductorTrack)
161 Вызывает Outputs.MidiStream->PrepareBlock()
163 Если (*Inputs.Enabled)
165   Вызывает Filter.Process(*Inputs.MidiStream, *Outputs.MidiStream)
```

<a id="sym-658728"></a>

## HarmonixMetasound::Nodes::MidiNoteTranspose::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTransposerNode.cpp, строка 23 · function

```
const FNodeClassName & HarmonixMetasound::Nodes::MidiNoteTranspose::GetClassName()
```

Границы Ctags · строки 23–27

```
25 Объявляет — static const FNodeClassName ClassName{ HarmonixNodeNamespace, TEXT("MidiStreamTransposer"), TEXT("") };
26 Возвращает ClassName
```

<a id="sym-658729"></a>

## HarmonixMetasound::Nodes::MidiNoteTranspose::GetCurrentMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTransposerNode.cpp, строка 29 · function

```
int32 HarmonixMetasound::Nodes::MidiNoteTranspose::GetCurrentMajorVersion()
```

AST · строки 29–32

```
31 Возвращает 1
```

<a id="sym-658730"></a>

## HarmonixMetasound::Nodes::MidiNoteTranspose::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTransposerNode.cpp, строка 36 · prototype

```
HarmonixMetasound::Nodes::MidiNoteTranspose::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Enable,CommonPinNames::Inputs::Enable)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658731"></a>

## HarmonixMetasound::Nodes::MidiNoteTranspose::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTransposerNode.cpp, строка 37 · prototype

```
HarmonixMetasound::Nodes::MidiNoteTranspose::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiStream,CommonPinNames::Inputs::MidiStream)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658732"></a>

## HarmonixMetasound::Nodes::MidiNoteTranspose::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTransposerNode.cpp, строка 38 · prototype

```
HarmonixMetasound::Nodes::MidiNoteTranspose::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Transposition,CommonPinNames::Inputs::Transposition)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658733"></a>

## HarmonixMetasound::Nodes::MidiNoteTranspose::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTransposerNode.cpp, строка 43 · prototype

```
HarmonixMetasound::Nodes::MidiNoteTranspose::Outputs::DEFINE_METASOUND_PARAM_ALIAS(MidiStream,CommonPinNames::Outputs::MidiStream)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658734"></a>

## HarmonixMetasound::Nodes::MidiNoteTranspose::FMidiNoteTransposeOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTransposerNode.cpp, строка 49 · function

```
const FNodeClassMetadata & HarmonixMetasound::Nodes::MidiNoteTranspose::FMidiNoteTransposeOperator::GetNodeInfo()
```

Границы Ctags · строки 49–69

```
51 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { HarmonixNodeNamespace, TEXT("MidiStreamTransposer"), TEXT("")}; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("MIDINoteTransposeNode_DisplayName", "MIDI Note Transpose"); Info.Description = METASOUND_LOCTEXT("MIDINoteTransposeNode_Description", "Duplicates the incoming MIDI stream to its output with the note on/off messages transposed by the specified number of semitones."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
66 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
68 Возвращает Info
```

<a id="sym-658735"></a>

## HarmonixMetasound::Nodes::MidiNoteTranspose::FMidiNoteTransposeOperator::GetNodeInfo::__anon927ddeb10102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTransposerNode.cpp, строка 52 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::MidiNoteTranspose::FMidiNoteTransposeOperator::GetNodeInfo::__anon927ddeb10102()
```

Лямбда AST · строки 52–64

```
51 Захват лямбды — []
53 Объявляет — FNodeClassMetadata Info;
54 Записывает в Info.ClassName значение { HarmonixNodeNamespace, TEXT("MidiStreamTransposer"), TEXT("")}
55 Записывает в Info.MajorVersion значение 1
56 Записывает в Info.MinorVersion значение 0
57 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MIDINoteTransposeNode_DisplayName", "MIDI Note Transpose")
58 Записывает в Info.Description значение METASOUND_LOCTEXT("MIDINoteTransposeNode_Description", "Duplicates the incoming MIDI stream to its output with the note on/off messages transposed by the specified number of semitones.")
59 Записывает в Info.Author значение PluginAuthor
60 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
61 Записывает в Info.DefaultInterface значение GetVertexInterface()
62 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
63 Возвращает Info
```

<a id="sym-658736"></a>

## HarmonixMetasound::Nodes::MidiNoteTranspose::FMidiNoteTransposeOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTransposerNode.cpp, строка 71 · function

```
const FVertexInterface & HarmonixMetasound::Nodes::MidiNoteTranspose::FMidiNoteTransposeOperator::GetVertexInterface()
```

Границы Ctags · строки 71–85

```
73 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiStream)), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Transposition), 0) ), FOutputVertexInterface( TOutputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::MidiStream)) ) );
84 Возвращает Interface
```

<a id="sym-658737"></a>

## HarmonixMetasound::Nodes::MidiNoteTranspose::FMidiNoteTransposeOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTransposerNode.cpp, строка 99 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::MidiNoteTranspose::FMidiNoteTransposeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 99–116

```
101 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
103 Объявляет — FInputs Inputs { InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(Inputs::Enable), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FMidiStream>(METASOUND_GET_PARAM_NAME(Inputs::MidiStream), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(Inputs::Transposition), InParams.OperatorSettings) };
110 Объявляет — FOutputs Outputs { FMidiStreamWriteRef::CreateNew() };
115 Возвращает MakeUnique<FMidiNoteTransposeOperator>(InParams, MoveTemp(Inputs), MoveTemp(Outputs))
```

<a id="sym-658738"></a>

## HarmonixMetasound::Nodes::MidiNoteTranspose::FMidiNoteTransposeOperator::FMidiNoteTransposeOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTransposerNode.cpp, строка 118 · function

```
HarmonixMetasound::Nodes::MidiNoteTranspose::FMidiNoteTransposeOperator::FMidiNoteTransposeOperator(const FBuildOperatorParams & InParams,FInputs && InInputs,FOutputs && InOutputs)
```

AST · строки 118–123

```
119 Инициализирует — : Inputs(MoveTemp(InInputs)) , Outputs(MoveTemp(InOutputs))
122 Вызывает Reset(InParams)
```

<a id="sym-658739"></a>

## HarmonixMetasound::Nodes::MidiNoteTranspose::FMidiNoteTransposeOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTransposerNode.cpp, строка 125 · function

```
void HarmonixMetasound::Nodes::MidiNoteTranspose::FMidiNoteTransposeOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 125–130

```
127 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Enable), Inputs.Enabled)
128 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::MidiStream), Inputs.MidiStream)
129 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Transposition), Inputs.Transposition)
```

<a id="sym-658740"></a>

## HarmonixMetasound::Nodes::MidiNoteTranspose::FMidiNoteTransposeOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTransposerNode.cpp, строка 132 · function

```
void HarmonixMetasound::Nodes::MidiNoteTranspose::FMidiNoteTransposeOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 132–135

```
134 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::MidiStream), Outputs.MidiStream)
```

<a id="sym-658741"></a>

## HarmonixMetasound::Nodes::MidiNoteTranspose::FMidiNoteTransposeOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTransposerNode.cpp, строка 137 · function

```
void HarmonixMetasound::Nodes::MidiNoteTranspose::FMidiNoteTransposeOperator::Reset(const FResetParams &)
```

AST · строки 137–139

```
138 Пустое тело функции.
```

<a id="sym-658742"></a>

## HarmonixMetasound::Nodes::MidiNoteTranspose::FMidiNoteTransposeOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTransposerNode.cpp, строка 141 · function

```
void HarmonixMetasound::Nodes::MidiNoteTranspose::FMidiNoteTransposeOperator::Execute()
```

AST · строки 141–165

```
143 Вызывает Outputs.MidiStream->PrepareBlock()
145 Если (!*Inputs.Enabled)
147   Завершает вызов без значения
150 Объявляет — const int32 Transposition = *Inputs.Transposition;
152 Объявляет — const auto Transformer = [Transposition](const FMidiStreamEvent& InEvent) -> FMidiStreamEvent { FMidiStreamEvent NewEvent = InEvent; if (NewEvent.MidiMessage.IsNoteOn() || NewEvent.MidiMessage.IsNoteOff()) { NewEvent.MidiMessage.Data1 = FMath::Clamp(NewEvent.MidiMessage.Data1 + Transposition, 0, 127); } return NewEvent; };
164 Вызывает FMidiStream::Copy(*Inputs.MidiStream, *Outputs.MidiStream, FMidiStream::NoOpFilter, Transformer)
```

<a id="sym-658743"></a>

## HarmonixMetasound::Nodes::MidiNoteTranspose::FMidiNoteTransposeOperator::Execute::__anon927ddeb10202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamTransposerNode.cpp, строка 153 · function

```
FMidiStreamEvent HarmonixMetasound::Nodes::MidiNoteTranspose::FMidiNoteTransposeOperator::Execute::__anon927ddeb10202(const FMidiStreamEvent& InEvent)
```

Лямбда AST · строки 153–162

```
152 Захват лямбды — [Transposition]
154 Объявляет — FMidiStreamEvent NewEvent = InEvent;
156 Если (NewEvent.MidiMessage.IsNoteOn() || NewEvent.MidiMessage.IsNoteOff())
158   Записывает в NewEvent.MidiMessage.Data1 значение FMath::Clamp(NewEvent.MidiMessage.Data1 + Transposition, 0, 127)
161 Возвращает NewEvent
```

<a id="sym-658744"></a>

## HarmonixMetasound::Nodes::MidiStreamWriter::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamWriterNode.cpp, строка 25 · function

```
const FNodeClassName & HarmonixMetasound::Nodes::MidiStreamWriter::GetClassName()
```

Границы Ctags · строки 25–34

```
27 Объявляет — static FNodeClassName ClassName { HarmonixNodeNamespace, "MIDIStreamWriter", "" };
33 Возвращает ClassName
```

<a id="sym-658745"></a>

## HarmonixMetasound::Nodes::MidiStreamWriter::GetCurrentMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamWriterNode.cpp, строка 36 · function

```
int32 HarmonixMetasound::Nodes::MidiStreamWriter::GetCurrentMajorVersion()
```

AST · строки 36–39

```
38 Возвращает 0
```

<a id="sym-658746"></a>

## HarmonixMetasound::Nodes::MidiStreamWriter::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamWriterNode.cpp, строка 43 · prototype

```
HarmonixMetasound::Nodes::MidiStreamWriter::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Enable,CommonPinNames::Inputs::Enable)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658747"></a>

## HarmonixMetasound::Nodes::MidiStreamWriter::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamWriterNode.cpp, строка 44 · prototype

```
HarmonixMetasound::Nodes::MidiStreamWriter::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiStream,CommonPinNames::Inputs::MidiStream)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658748"></a>

## HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamWriterNode.cpp, строка 51 · function

```
const FNodeClassMetadata & HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::GetNodeInfo()
```

Границы Ctags · строки 51–72

```
53 Объявляет — using namespace HarmonixMetasound;
54 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = GetCurrentMajorVersion(); Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("MidiStreamWriterNode_DisplayName", "MIDI Writer"); Info.Description = METASOUND_LOCTEXT("MidiStreamWriterNode_Description", "Writes the input midi stream to a standard midi file"); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music}; return Info; };
70 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
71 Возвращает Info
```

<a id="sym-658749"></a>

## HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::GetNodeInfo::__anon8451921d0102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamWriterNode.cpp, строка 55 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::GetNodeInfo::__anon8451921d0102()
```

Лямбда AST · строки 55–68

```
54 Захват лямбды — []
56 Объявляет — FNodeClassMetadata Info;
57 Записывает в Info.ClassName значение GetClassName()
58 Записывает в Info.MajorVersion значение GetCurrentMajorVersion()
59 Записывает в Info.MinorVersion значение 1
60 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MidiStreamWriterNode_DisplayName", "MIDI Writer")
61 Записывает в Info.Description значение METASOUND_LOCTEXT("MidiStreamWriterNode_Description", "Writes the input midi stream to a standard midi file")
62 Записывает в Info.Author значение PluginAuthor
63 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
64 Записывает в Info.DefaultInterface значение GetVertexInterface()
65 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music}
67 Возвращает Info
```

<a id="sym-658750"></a>

## HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamWriterNode.cpp, строка 74 · function

```
const FVertexInterface & HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::GetVertexInterface()
```

Границы Ctags · строки 74–85

```
76 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<FString>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::FilenamePrefix)), TInputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiStream)) ), FOutputVertexInterface() );
84 Возвращает Interface
```

<a id="sym-658751"></a>

## HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamWriterNode.cpp, строка 87 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 87–96

```
89 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
91 Объявляет — FBoolReadRef InEnabled = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(Inputs::Enable), InParams.OperatorSettings);
92 Объявляет — FStringReadRef InFilenamePrefix = InputData.GetOrCreateDefaultDataReadReference<FString>(METASOUND_GET_PARAM_NAME(Inputs::FilenamePrefix), InParams.OperatorSettings);
93 Объявляет — FMidiStreamReadRef InMidiStream = InputData.GetOrCreateDefaultDataReadReference<FMidiStream>(METASOUND_GET_PARAM_NAME(Inputs::MidiStream), InParams.OperatorSettings);
95 Возвращает MakeUnique<FMidiStreamWriterOperator>(InParams, InEnabled, InFilenamePrefix, InMidiStream)
```

<a id="sym-658752"></a>

## HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::FMidiStreamWriterOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamWriterNode.cpp, строка 98 · function

```
HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::FMidiStreamWriterOperator(const FBuildOperatorParams & InParams,const FBoolReadRef & InEnable,const FStringReadRef & InFilenamePrefix,const FMidiStreamReadRef & InMidiStream)
```

AST · строки 98–104

```
99 Инициализирует — : EnableInPin(InEnable) , FilenamePrefixInPin(InFilenamePrefix) , MidiStreamInPin(InMidiStream)
103 Вызывает Reset(InParams)
```

<a id="sym-658753"></a>

## HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamWriterNode.cpp, строка 106 · function

```
void HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 106–111

```
108 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Enable), EnableInPin)
109 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::FilenamePrefix), FilenamePrefixInPin)
110 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::MidiStream), MidiStreamInPin)
```

<a id="sym-658754"></a>

## HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamWriterNode.cpp, строка 113 · function

```
void HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 113–116

```
114 Пустое тело функции.
```

<a id="sym-658755"></a>

## HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamWriterNode.cpp, строка 118 · function

```
void HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::Reset(const FResetParams & ResetParams)
```

Передаёт управление MidiStreamWriter.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает MidiStreamWriter.Reset()
```

<a id="sym-658756"></a>

## HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamWriterNode.cpp, строка 123 · function

```
void HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::Execute()
```

AST · строки 123–130

```
125 Вызывает SetEnabled(*EnableInPin)
126 Если (bEnabled && MidiStreamWriter.IsValid() && MidiStreamInPin->GetClock())
128   Вызывает MidiStreamWriter->Process(*MidiStreamInPin)
```

<a id="sym-658757"></a>

## HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::SetEnabled

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamWriterNode.cpp, строка 134 · function

```
void HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::SetEnabled(bool NewEnabled)
```

AST · строки 134–150

```
137 Если (!bEnabled && NewEnabled)
139   Объявляет — const FString Filepath = GetMidiCaptureDir() / GenerateTimestampedFilename(*FilenamePrefixInPin);
140   Объявляет — TUniquePtr<FArchive> Archive = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*Filepath, IO_WRITE));
141   Записывает в MidiStreamWriter значение MakeUnique<Harmonix::Midi::Ops::FMidiStreamWriter>(MoveTemp(Archive))
145 Иначе
145   Если (bEnabled && !NewEnabled)
147     Вызывает MidiStreamWriter.Reset()
149 Записывает в bEnabled значение NewEnabled
```

<a id="sym-658758"></a>

## HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::GetMidiCaptureDir

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamWriterNode.cpp, строка 152 · function

```
FString HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::GetMidiCaptureDir()
```

AST · строки 152–156

```
154 Объявляет — static const FString MidiCaptureDir = FPaths::AudioCaptureDir() / TEXT("../MIDICaptures");
155 Возвращает MidiCaptureDir
```

<a id="sym-658759"></a>

## HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::GenerateTimestampedFilename

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamWriterNode.cpp, строка 158 · function

```
FString HarmonixMetasound::Nodes::MidiStreamWriter::FMidiStreamWriterOperator::GenerateTimestampedFilename(const FString & BaseName)
```

AST · строки 158–164

```
160 Объявляет — static const FString Separator = TEXT("_");
161 Объявляет — static const FString Extension = TEXT(".midi");
162 Объявляет — const FString FileID = FDateTime::Now().ToString(TEXT("%Y%m%d_%H%M%S"));
163 Возвращает BaseName + Separator + FileID + Extension
```

<a id="sym-658760"></a>

## HarmonixMetasound::Nodes::MidiStreamWriter::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiStreamWriterNode.cpp, строка 177 · prototype

```
HarmonixMetasound::Nodes::MidiStreamWriter::METASOUND_REGISTER_NODE(FMidiStreamWriterNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-658761"></a>

## HarmonixMetasound::FMidiTextTriggerOperator_V1::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiTextTriggerNode.cpp, строка 31 · function

```
const FNodeClassMetadata & HarmonixMetasound::FMidiTextTriggerOperator_V1::GetNodeInfo()
```

Границы Ctags · строки 31–51

```
33 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { HarmonixNodeNamespace, TEXT("MidiTextTrigger"), TEXT("")}; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("MIDITextTriggerNode_DisplayName", "MIDI Text Trigger"); Info.Description = METASOUND_LOCTEXT("MIDITextTriggerNode_Description", "Receives a MIDI stream, filters for the desired messages, and outputs triggers."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
48 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
50 Возвращает Info
```

<a id="sym-658762"></a>

## HarmonixMetasound::FMidiTextTriggerOperator_V1::GetNodeInfo::__anonf2467a8d0102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiTextTriggerNode.cpp, строка 34 · function

```
FNodeClassMetadata HarmonixMetasound::FMidiTextTriggerOperator_V1::GetNodeInfo::__anonf2467a8d0102()
```

Лямбда AST · строки 34–46

```
33 Захват лямбды — []
35 Объявляет — FNodeClassMetadata Info;
36 Записывает в Info.ClassName значение { HarmonixNodeNamespace, TEXT("MidiTextTrigger"), TEXT("")}
37 Записывает в Info.MajorVersion значение 1
38 Записывает в Info.MinorVersion значение 0
39 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MIDITextTriggerNode_DisplayName", "MIDI Text Trigger")
40 Записывает в Info.Description значение METASOUND_LOCTEXT("MIDITextTriggerNode_Description", "Receives a MIDI stream, filters for the desired messages, and outputs triggers.")
41 Записывает в Info.Author значение PluginAuthor
42 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
43 Записывает в Info.DefaultInterface значение GetVertexInterface()
44 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
45 Возвращает Info
```

<a id="sym-658763"></a>

## HarmonixMetasound::FMidiTextTriggerOperator_V1::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiTextTriggerNode.cpp, строка 53 · function

```
const FVertexInterface & HarmonixMetasound::FMidiTextTriggerOperator_V1::GetVertexInterface()
```

Границы Ctags · строки 53–70

```
55 Объявляет — using namespace MidiTextTriggerPinNames;
56 Объявляет — using namespace CommonPinNames;
58 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiStream)), TInputDataVertex<FString>(METASOUND_GET_PARAM_NAME_AND_METADATA(TextInput)) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(TriggerOutput)) ) );
69 Возвращает Interface
```

<a id="sym-658764"></a>

## HarmonixMetasound::FMidiTextTriggerOperator_V1::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiTextTriggerNode.cpp, строка 72 · function

```
TUniquePtr<IOperator> HarmonixMetasound::FMidiTextTriggerOperator_V1::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 72–83

```
74 Объявляет — using namespace MidiTextTriggerPinNames;
75 Объявляет — using namespace CommonPinNames;
77 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
78 Объявляет — FBoolReadRef InEnabled = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(Inputs::Enable), InParams.OperatorSettings);
79 Объявляет — FMidiStreamReadRef InMidiStream = InputData.GetOrCreateDefaultDataReadReference<FMidiStream>(METASOUND_GET_PARAM_NAME(Inputs::MidiStream), InParams.OperatorSettings);
80 Объявляет — FStringReadRef InText = InputData.GetOrCreateDefaultDataReadReference<FString>(METASOUND_GET_PARAM_NAME(TextInput), InParams.OperatorSettings);
82 Возвращает MakeUnique<FMidiTextTriggerOperator_V1>(InParams, InEnabled, InMidiStream, InText)
```

<a id="sym-658765"></a>

## HarmonixMetasound::FMidiTextTriggerOperator_V1::FMidiTextTriggerOperator_V1

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiTextTriggerNode.cpp, строка 85 · function

```
HarmonixMetasound::FMidiTextTriggerOperator_V1::FMidiTextTriggerOperator_V1(const FBuildOperatorParams & InParams,const FBoolReadRef & InEnabled,const FMidiStreamReadRef & InMidiStream,const FStringReadRef & InText)
```

AST · строки 85–96

```
90 Инициализирует — : EnableInPin(InEnabled) , MidiStreamInPin(InMidiStream) , TextInPin(InText) , TriggerOutPin(FTriggerWriteRef::CreateNew(InParams.OperatorSettings))
95 Вызывает Reset(InParams)
```

<a id="sym-658766"></a>

## HarmonixMetasound::FMidiTextTriggerOperator_V1::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiTextTriggerNode.cpp, строка 98 · function

```
void HarmonixMetasound::FMidiTextTriggerOperator_V1::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 98–105

```
100 Объявляет — using namespace MidiTextTriggerPinNames;
101 Объявляет — using namespace CommonPinNames;
102 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Enable), EnableInPin)
103 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::MidiStream), MidiStreamInPin)
104 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(TextInput), TextInPin)
```

<a id="sym-658767"></a>

## HarmonixMetasound::FMidiTextTriggerOperator_V1::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiTextTriggerNode.cpp, строка 107 · function

```
void HarmonixMetasound::FMidiTextTriggerOperator_V1::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 107–112

```
109 Объявляет — using namespace MidiTextTriggerPinNames;
110 Объявляет — using namespace CommonPinNames;
111 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(TriggerOutput), TriggerOutPin)
```

<a id="sym-658768"></a>

## HarmonixMetasound::FMidiTextTriggerOperator_V1::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiTextTriggerNode.cpp, строка 114 · function

```
void HarmonixMetasound::FMidiTextTriggerOperator_V1::Reset(const FResetParams &)
```

Передаёт управление TriggerOutPin->Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает TriggerOutPin->Reset()
```

<a id="sym-658769"></a>

## HarmonixMetasound::FMidiTextTriggerOperator_V1::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MidiTextTriggerNode.cpp, строка 119 · function

```
void HarmonixMetasound::FMidiTextTriggerOperator_V1::Execute()
```

AST · строки 119–143

```
121 Вызывает TriggerOutPin->AdvanceBlock()
123 Если (!*EnableInPin)
125   Завершает вызов без значения
128 Объявляет — const TArray<FMidiStreamEvent>& MidiEvents = MidiStreamInPin->GetEventsInBlock();
129 Перебор — for (auto& Event : MidiEvents)
131   Если (!Event.MidiMessage.IsText())
133     Переходит к следующей итерации — continue;
136   Объявляет — const int32 TrackIndex = Event.TrackIndex;
137   Объявляет — const FString* EventString = MidiStreamInPin->GetMidiTrackText(TrackIndex, Event.MidiMessage.GetTextIndex());
138   Если (EventString && EventString->Compare(*TextInPin) == 0)
140     Вызывает TriggerOutPin->TriggerFrame(Event.BlockSampleFrameIndex)
```

<a id="sym-658770"></a>

## HarmonixMetasound::Nodes::MorphingLFO::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 23 · prototype

```
HarmonixMetasound::Nodes::MorphingLFO::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiClock,CommonPinNames::Inputs::MidiClock)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658771"></a>

## HarmonixMetasound::Nodes::MorphingLFO::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 24 · prototype

```
HarmonixMetasound::Nodes::MorphingLFO::Inputs::DEFINE_METASOUND_PARAM_ALIAS(LFOSyncType,CommonPinNames::Inputs::LFOSyncType)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658772"></a>

## HarmonixMetasound::Nodes::MorphingLFO::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 25 · prototype

```
HarmonixMetasound::Nodes::MorphingLFO::Inputs::DEFINE_METASOUND_PARAM_ALIAS(LFOFrequency,CommonPinNames::Inputs::LFOFrequency)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658773"></a>

## HarmonixMetasound::Nodes::MorphingLFO::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 26 · prototype

```
HarmonixMetasound::Nodes::MorphingLFO::Inputs::DEFINE_METASOUND_PARAM_ALIAS(LFOInvert,CommonPinNames::Inputs::LFOInvert)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658774"></a>

## HarmonixMetasound::Nodes::MorphingLFO::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 27 · prototype

```
HarmonixMetasound::Nodes::MorphingLFO::Inputs::DEFINE_METASOUND_PARAM_ALIAS(LFOShape,CommonPinNames::Inputs::LFOShape)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658775"></a>

## HarmonixMetasound::Nodes::MorphingLFO::TOp::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 39 · function

```
const FVertexInterface & HarmonixMetasound::Nodes::MorphingLFO::TOp::GetVertexInterface()
```

Границы Ctags · строки 39–66

```
41 Объявляет — auto InitVertexInterface = []() -> FVertexInterface { const Harmonix::Dsp::Modulators::FMorphingLFO LFOForDefaults{ 0 }; return { FInputVertexInterface { TInputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiClock)), TInputDataVertex<FEnumTimeSyncOption>( METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::LFOSyncType), static_cast<int32>(LFOForDefaults.SyncType.Get())), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::LFOFrequency), LFOForDefaults.Frequency.Get()), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::LFOInvert), LFOForDefaults.Invert.Get()), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::LFOShape), LFOForDefaults.Shape.Get()) }, FOutputVertexInterface { TOutputDataVertex<OutputDataType>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::LFO)) } }; };
63 Объявляет — static const FVertexInterface Interface = InitVertexInterface();
65 Возвращает Interface
```

<a id="sym-658776"></a>

## HarmonixMetasound::Nodes::MorphingLFO::TOp::GetVertexInterface::__anon509813760102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 42 · function

```
FVertexInterface HarmonixMetasound::Nodes::MorphingLFO::TOp::GetVertexInterface::__anon509813760102()
```

Лямбда AST · строки 42–61

```
41 Захват лямбды — []
43 Объявляет — const Harmonix::Dsp::Modulators::FMorphingLFO LFOForDefaults{ 0 };
45 Возвращает { FInputVertexInterface { TInputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiClock)), TInputDataVertex<FEnumTimeSyncOption>( METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::LFOSyncType), static_cast<int32>(LFOForDefaults.SyncType.Get())), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::LFOFrequency), LFOForDefaults.Frequency.Get()), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::LFOInvert), LFOForDefaults.Invert.Get()), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::LFOShape), LFOForDefaults.Shape.Get()) }, FOutputVertexInterface { TOutputDataVertex<OutputDataType>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::LFO)) } }
```

<a id="sym-658777"></a>

## HarmonixMetasound::Nodes::MorphingLFO::TOp::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 68 · function

```
const FNodeClassMetadata & HarmonixMetasound::Nodes::MorphingLFO::TOp::GetNodeInfo()
```

Границы Ctags · строки 68–91

```
70 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = GetClassName<OutputDataType>(); Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT_FORMAT( "MorphingLFO_DisplayName", "Morphing LFO ({0})", GetMetasoundDataTypeDisplayText<OutputDataType>()); Info.Description = METASOUND_LOCTEXT("MorphingLFO_Description", "Morphing, clock-syncable LFO."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, MetasoundNodeCategories::Modulation }; return Info; };
88 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
90 Возвращает Info
```

<a id="sym-658778"></a>

## HarmonixMetasound::Nodes::MorphingLFO::TOp::GetNodeInfo::__anon509813760202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 71 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::MorphingLFO::TOp::GetNodeInfo::__anon509813760202()
```

Лямбда AST · строки 71–86

```
70 Захват лямбды — []
72 Объявляет — FNodeClassMetadata Info;
73 Записывает в Info.ClassName значение GetClassName<OutputDataType>()
74 Записывает в Info.MajorVersion значение 0
75 Записывает в Info.MinorVersion значение 1
76 Записывает в Info.DisplayName значение METASOUND_LOCTEXT_FORMAT( "MorphingLFO_DisplayName", "Morphing LFO ({0})", GetMetasoundDataTypeDisplayText<OutputDataType>())
80 Записывает в Info.Description значение METASOUND_LOCTEXT("MorphingLFO_Description", "Morphing, clock-syncable LFO.")
81 Записывает в Info.Author значение PluginAuthor
82 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
83 Записывает в Info.DefaultInterface значение GetVertexInterface()
84 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, MetasoundNodeCategories::Modulation }
85 Возвращает Info
```

<a id="sym-658779"></a>

## HarmonixMetasound::Nodes::MorphingLFO::TOp::TOp

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 107 · function

```
HarmonixMetasound::Nodes::MorphingLFO::TOp::TOp(const FBuildOperatorParams & Params,FInputs && InInputs,FOutputs && InOutputs)
```

AST · строки 107–113

```
108 Инициализирует — : Inputs(MoveTemp(InInputs)) , Outputs(MoveTemp(InOutputs)) , LFO(Params.OperatorSettings.GetSampleRate())
112 Вызывает Reset(Params)
```

<a id="sym-658780"></a>

## HarmonixMetasound::Nodes::MorphingLFO::TOp::CreateOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 115 · prototype

```
FOutputs HarmonixMetasound::Nodes::MorphingLFO::TOp::CreateOutputs(const FOperatorSettings & OperatorSettings)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0659.md#sym-658788) · [вариант 2](symbols-0659.md#sym-658791)

<a id="sym-658781"></a>

## HarmonixMetasound::Nodes::MorphingLFO::TOp::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 117 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::MorphingLFO::TOp::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 117–145

```
119 Объявляет — const FOperatorSettings& OperatorSettings = InParams.OperatorSettings;
120 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
121 Объявляет — FInputs Inputs { {}, InputData.GetOrCreateDefaultDataReadReference<FEnumTimeSyncOption>( Inputs::LFOSyncTypeName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( Inputs::LFOFrequencyName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<bool>( Inputs::LFOInvertName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>( Inputs::LFOShapeName, OperatorSettings) };
139 Если (const FAnyDataReference* DataRef = InputData.FindDataReference(Inputs::MidiClockName))
141   Записывает в Inputs.MidiClock значение DataRef->GetDataReadReference<FMidiClock>()
144 Возвращает MakeUnique<TOp>(InParams, MoveTemp(Inputs), CreateOutputs(InParams.OperatorSettings))
```

<a id="sym-658782"></a>

## HarmonixMetasound::Nodes::MorphingLFO::TOp::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 147 · function

```
void HarmonixMetasound::Nodes::MorphingLFO::TOp::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 147–157

```
149 Если (Inputs.MidiClock.IsSet())
151   Вызывает InVertexData.BindReadVertex(Inputs::MidiClockName, *Inputs.MidiClock)
153 Вызывает InVertexData.BindReadVertex(Inputs::LFOSyncTypeName, Inputs.SyncType)
154 Вызывает InVertexData.BindReadVertex(Inputs::LFOFrequencyName, Inputs.Frequency)
155 Вызывает InVertexData.BindReadVertex(Inputs::LFOInvertName, Inputs.Invert)
156 Вызывает InVertexData.BindReadVertex(Inputs::LFOShapeName, Inputs.Shape)
```

<a id="sym-658783"></a>

## HarmonixMetasound::Nodes::MorphingLFO::TOp::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 159 · function

```
void HarmonixMetasound::Nodes::MorphingLFO::TOp::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

Передаёт управление InVertexData.BindReadVertex с аргументами Outputs::LFOName, Outputs.LFO. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает InVertexData.BindReadVertex(Outputs::LFOName, Outputs.LFO)
```

<a id="sym-658784"></a>

## HarmonixMetasound::Nodes::MorphingLFO::TOp::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 164 · function

```
void HarmonixMetasound::Nodes::MorphingLFO::TOp::Reset(const IOperator::FResetParams & ResetParams)
```

AST · строки 164–171

```
166 Записывает в NumFramesPerBlock значение ResetParams.OperatorSettings.GetNumFramesPerBlock()
167 Записывает в LastTempo значение 120
168 Записывает в LastSpeed значение 1
169 Вызывает LFO.Reset(ResetParams.OperatorSettings.GetSampleRate())
170 Вызывает ResetImpl(ResetParams)
```

<a id="sym-658785"></a>

## HarmonixMetasound::Nodes::MorphingLFO::TOp::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 173 · function

```
void HarmonixMetasound::Nodes::MorphingLFO::TOp::Execute()
```

AST · строки 173–219

```
175 Записывает в LFO.SyncType значение *Inputs.SyncType
176 Записывает в LFO.Frequency значение *Inputs.Frequency
177 Записывает в LFO.Shape значение *Inputs.Shape
178 Записывает в LFO.Invert значение *Inputs.Invert
181 Если (Inputs.MidiClock.IsSet())
183   Объявляет — const FMidiClockReadRef Clock = *Inputs.MidiClock;
184   Объявляет — int32 SamplesRendered = 0;
187   Цикл — for (int SampleIdx = 0; SampleIdx < NumFramesPerBlock; ++SampleIdx)
189     Объявляет — const float Tempo = Clock->GetTempoAtBlockSampleFrame(SampleIdx);
190     Объявляет — const float Speed = Clock->GetSpeedAtBlockSampleFrame(SampleIdx);
193     Если (Tempo != LastTempo || Speed != LastSpeed)
196       Объявляет — const int32 SamplesToRender = SampleIdx - SamplesRendered;
197       Вызывает ExecuteSubBlock(SamplesRendered, SamplesToRender)
198       Обновляет SamplesRendered операцией += с SamplesToRender
201       Записывает в LastTempo значение Tempo
202       Записывает в LastSpeed значение Speed
207   Если (SamplesRendered < NumFramesPerBlock)
210     Объявляет — const int32 NumSamples = NumFramesPerBlock - SamplesRendered;
211     Вызывает ExecuteSubBlock(SamplesRendered, NumSamples)
215 Иначе
217   Вызывает ExecuteSubBlock(0, NumFramesPerBlock)
```

<a id="sym-658786"></a>

## HarmonixMetasound::Nodes::MorphingLFO::TOp::ResetImpl

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 222 · prototype

```
void HarmonixMetasound::Nodes::MorphingLFO::TOp::ResetImpl(const IOperator::FResetParams & ResetParams)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0659.md#sym-658789) · [вариант 2](symbols-0659.md#sym-658792)

Употребления имени в той же области · [строка 170](symbols-0659.md#sym-658784)

<a id="sym-658787"></a>

## HarmonixMetasound::Nodes::MorphingLFO::TOp::ExecuteSubBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 224 · prototype

```
void HarmonixMetasound::Nodes::MorphingLFO::TOp::ExecuteSubBlock(const int32 StartSample,const int32 NumSamples)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0659.md#sym-658790) · [вариант 2](symbols-0659.md#sym-658793)

Употребления имени в той же области · [строка 197](symbols-0659.md#sym-658785)

<a id="sym-658788"></a>

## HarmonixMetasound::Nodes::MorphingLFO::TOp::CreateOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 235 · function

```
TOp<float>::FOutputs HarmonixMetasound::Nodes::MorphingLFO::TOp::CreateOutputs(const FOperatorSettings & OperatorSettings)
```

AST · строки 235–238

```
237 Возвращает { FFloatWriteRef::CreateNew() }
```

<a id="sym-658789"></a>

## HarmonixMetasound::Nodes::MorphingLFO::TOp::ResetImpl

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 241 · function

```
void HarmonixMetasound::Nodes::MorphingLFO::TOp::ResetImpl(const IOperator::FResetParams & ResetParams)
```

AST · строки 241–244

```
243 Записывает в *Outputs.LFO значение 0
```

<a id="sym-658790"></a>

## HarmonixMetasound::Nodes::MorphingLFO::TOp::ExecuteSubBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 247 · function

```
void HarmonixMetasound::Nodes::MorphingLFO::TOp::ExecuteSubBlock(const int32 StartSample,const int32 NumSamples)
```

AST · строки 247–272

```
249 Вызывает check(nullptr != Outputs.LFO.Get())
251 Если (Inputs.MidiClock.IsSet())
253   Объявляет — Harmonix::Dsp::Modulators::FMorphingLFO::FMusicTimingInfo MusicTimingInfo;
254   Записывает в MusicTimingInfo.Tempo значение LastTempo
255   Записывает в MusicTimingInfo.Speed значение LastSpeed
256   Записывает в MusicTimingInfo.Timestamp значение (*Inputs.MidiClock)->GetMusicTimestampAtBlockOffset(StartSample)
257   Объявляет — const FTimeSignature* TimeSigPtr = (*Inputs.MidiClock)->GetSongMapEvaluator().GetTimeSignatureAtBar(MusicTimingInfo.Timestamp.Bar);
258   Если (!TimeSigPtr)
260     Записывает в MusicTimingInfo.TimeSignature значение FTimeSignature(4, 4)
262   Иначе
264     Записывает в MusicTimingInfo.TimeSignature значение *TimeSigPtr
266   Вызывает LFO.Advance(NumSamples, *Outputs.LFO.Get(), &MusicTimingInfo)
268 Иначе
270   Вызывает LFO.Advance(NumSamples, *Outputs.LFO.Get())
```

<a id="sym-658791"></a>

## HarmonixMetasound::Nodes::MorphingLFO::TOp::CreateOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 275 · function

```
TOp<FAudioBuffer>::FOutputs HarmonixMetasound::Nodes::MorphingLFO::TOp::CreateOutputs(const FOperatorSettings & OperatorSettings)
```

AST · строки 275–278

```
277 Возвращает { FAudioBufferWriteRef::CreateNew(OperatorSettings) }
```

<a id="sym-658792"></a>

## HarmonixMetasound::Nodes::MorphingLFO::TOp::ResetImpl

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 281 · function

```
void HarmonixMetasound::Nodes::MorphingLFO::TOp::ResetImpl(const IOperator::FResetParams & ResetParams)
```

Передаёт управление Outputs.LFO->Zero без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает Outputs.LFO->Zero()
```

<a id="sym-658793"></a>

## HarmonixMetasound::Nodes::MorphingLFO::TOp::ExecuteSubBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 287 · function

```
void HarmonixMetasound::Nodes::MorphingLFO::TOp::ExecuteSubBlock(const int32 StartSample,const int32 NumSamples)
```

AST · строки 287–314

```
289 Вызывает check(nullptr != Outputs.LFO.Get())
291 Объявляет — float* Output = Outputs.LFO->GetData() + StartSample;
293 Если (Inputs.MidiClock.IsSet())
295   Объявляет — Harmonix::Dsp::Modulators::FMorphingLFO::FMusicTimingInfo MusicTimingInfo;
296   Записывает в MusicTimingInfo.Tempo значение LastTempo
297   Записывает в MusicTimingInfo.Speed значение LastSpeed
298   Записывает в MusicTimingInfo.Timestamp значение (*Inputs.MidiClock)->GetMusicTimestampAtBlockOffset(StartSample)
299   Объявляет — const FTimeSignature* TimeSigPtr = (*Inputs.MidiClock)->GetSongMapEvaluator().GetTimeSignatureAtBar(MusicTimingInfo.Timestamp.Bar);
300   Если (!TimeSigPtr)
302     Записывает в MusicTimingInfo.TimeSignature значение FTimeSignature(4, 4)
304   Иначе
306     Записывает в MusicTimingInfo.TimeSignature значение *TimeSigPtr
308   Вызывает LFO.Advance(Output, NumSamples, &MusicTimingInfo)
310 Иначе
312   Вызывает LFO.Advance(Output, NumSamples)
```

<a id="sym-658794"></a>

## HarmonixMetasound::Nodes::MorphingLFO::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 317 · prototype

```
HarmonixMetasound::Nodes::MorphingLFO::METASOUND_REGISTER_NODE(FMorphingLFOFloatNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-658795"></a>

## HarmonixMetasound::Nodes::MorphingLFO::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MorphingLfoNode.cpp, строка 319 · prototype

```
HarmonixMetasound::Nodes::MorphingLFO::METASOUND_REGISTER_NODE(FMorphingLFOAudioNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-658796"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultiThreadedFusionSynchronizerNode.cpp, строка 19 · prototype

```
HarmonixMetasound::FFusionSyncLink,"Fusion Sync Link" DEFINE_LOG_CATEGORY(LogFusionAsync)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-658797"></a>

## HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultiThreadedFusionSynchronizerNode.cpp, строка 85 · function

```
const FNodeClassMetadata & HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::GetNodeInfo()
```

Границы Ctags · строки 85–105

```
87 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { HarmonixNodeNamespace, GetMetasoundClassName(), TEXT("") }; Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = GetDisplayName(); Info.Description = METASOUND_LOCTEXT("FusionSynchronizerNode_Description", "Allows a set of Fusion Sampler Nodes' Execute functions to run in parallel."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Generators }; return Info; };
102 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
104 Возвращает Info
```

<a id="sym-658798"></a>

## HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::GetNodeInfo::__anonbf8197bf0102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultiThreadedFusionSynchronizerNode.cpp, строка 88 · function

```
FNodeClassMetadata HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::GetNodeInfo::__anonbf8197bf0102()
```

Лямбда AST · строки 88–100

```
87 Захват лямбды — []
89 Объявляет — FNodeClassMetadata Info;
90 Записывает в Info.ClassName значение { HarmonixNodeNamespace, GetMetasoundClassName(), TEXT("") }
91 Записывает в Info.MajorVersion значение 0
92 Записывает в Info.MinorVersion значение 1
93 Записывает в Info.DisplayName значение GetDisplayName()
94 Записывает в Info.Description значение METASOUND_LOCTEXT("FusionSynchronizerNode_Description", "Allows a set of Fusion Sampler Nodes' Execute functions to run in parallel.")
95 Записывает в Info.Author значение PluginAuthor
96 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
97 Записывает в Info.DefaultInterface значение GetVertexInterface()
98 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Generators }
99 Возвращает Info
```

<a id="sym-658799"></a>

## HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::GetMetasoundClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultiThreadedFusionSynchronizerNode.cpp, строка 107 · function

```
const FName & HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::GetMetasoundClassName()
```

Границы Ctags · строки 107–117

```
109 Если (NUM_CHANNELS == 1)
111   Возвращает FusionSyncNode::Names[NUM_SAMPLERS - 1].MonoClassName
113 Иначе
115   Возвращает FusionSyncNode::Names[NUM_SAMPLERS-1].StereoClassName
```

<a id="sym-658800"></a>

## HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultiThreadedFusionSynchronizerNode.cpp, строка 119 · function

```
const FText & HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::GetDisplayName()
```

Границы Ctags · строки 119–130

```
121 Если (NUM_CHANNELS == 1)
123   Возвращает FusionSyncNode::Names[NUM_SAMPLERS-1].MonoDisplayName
125 Иначе
127   Возвращает FusionSyncNode::Names[NUM_SAMPLERS - 1].StereoDisplayName
```

<a id="sym-658801"></a>

## HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::MakeInputVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultiThreadedFusionSynchronizerNode.cpp, строка 132 · function

```
FInputVertexInterface HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::MakeInputVertexInterface()
```

AST · строки 132–150

```
134 Объявляет — FInputVertexInterface Interface;
135 Цикл — for (int32 SamplerIndex = 0; SamplerIndex < NUM_SAMPLERS; ++SamplerIndex)
137   Объявляет — const FusionSyncNode::FNameSet& PinNameSet = FusionSyncNode::Names[SamplerIndex];
138   Если (NUM_CHANNELS == 1)
140     Вызывает Interface.Add(TInputDataVertex<FAudioBuffer>(PinNameSet.AudioInMono.Name, {PinNameSet.AudioInMono.TooTip, PinNameSet.AudioInMono.DisplayName}))
142   Иначе
144     Вызывает Interface.Add(TInputDataVertex<FAudioBuffer>(PinNameSet.AudioInLeft.Name, {PinNameSet.AudioInLeft.TooTip, PinNameSet.AudioInLeft.DisplayName}))
145     Вызывает Interface.Add(TInputDataVertex<FAudioBuffer>(PinNameSet.AudioInRight.Name, {PinNameSet.AudioInRight.TooTip, PinNameSet.AudioInRight.DisplayName}))
147   Вызывает Interface.Add(TInputDataVertex<FFusionSyncLink>(PinNameSet.SyncIn.Name, {PinNameSet.SyncIn.TooTip, PinNameSet.SyncIn.DisplayName}))
149 Возвращает Interface
```

<a id="sym-658802"></a>

## HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::MakeOutputVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultiThreadedFusionSynchronizerNode.cpp, строка 152 · function

```
FOutputVertexInterface HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::MakeOutputVertexInterface()
```

AST · строки 152–169

```
154 Объявляет — FOutputVertexInterface Interface;
155 Цикл — for (int32 SamplerIndex = 0; SamplerIndex < NUM_SAMPLERS; ++SamplerIndex)
157   Объявляет — const FusionSyncNode::FNameSet& PinNameSet = FusionSyncNode::Names[SamplerIndex];
158   Если (NUM_CHANNELS == 1)
160     Вызывает Interface.Add(TOutputDataVertex<FAudioBuffer>(PinNameSet.AudioOutMono.Name, {PinNameSet.AudioOutMono.TooTip, PinNameSet.AudioOutMono.DisplayName}))
162   Иначе
164     Вызывает Interface.Add(TOutputDataVertex<FAudioBuffer>(PinNameSet.AudioOutLeft.Name, {PinNameSet.AudioOutLeft.TooTip, PinNameSet.AudioOutLeft.DisplayName}))
165     Вызывает Interface.Add(TOutputDataVertex<FAudioBuffer>(PinNameSet.AudioOutRight.Name, {PinNameSet.AudioOutRight.TooTip, PinNameSet.AudioOutRight.DisplayName}))
168 Возвращает Interface
```

<a id="sym-658803"></a>

## HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultiThreadedFusionSynchronizerNode.cpp, строка 171 · function

```
const FVertexInterface & HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::GetVertexInterface()
```

Границы Ctags · строки 171–175

```
173 Объявляет — static const FVertexInterface Interface(MakeInputVertexInterface(), MakeOutputVertexInterface());
174 Возвращает Interface
```

<a id="sym-658804"></a>

## HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultiThreadedFusionSynchronizerNode.cpp, строка 177 · function

```
TUniquePtr<IOperator> HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 177–181

```
179 Объявляет — FConstructionArgs ConstructionArgs(InParams);
180 Возвращает MakeUnique<TMultiThreadedFusionSynchronizerOperator<NUM_SAMPLERS,NUM_CHANNELS>>(ConstructionArgs)
```

<a id="sym-658805"></a>

## HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::FConstructionArgs::FConstructionArgs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultiThreadedFusionSynchronizerNode.cpp, строка 194 · function

```
HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::FConstructionArgs::FConstructionArgs(const FBuildOperatorParams & InParams)
```

AST · строки 194–224

```
195 Инициализирует — : InSettings(&InParams.OperatorSettings)
197 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
198 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < NUM_SAMPLERS; ++InstanceIndex)
200   Если (NUM_CHANNELS == 1)
202     Объявляет — SamplerInstanceInRefs InRef { { InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(FusionSyncNode::Names[InstanceIndex].AudioInMono.Name, InParams.OperatorSettings) }, InputData.GetOrCreateDefaultDataReadReference<FFusionSyncLink>(FusionSyncNode::Names[InstanceIndex].SyncIn.Name, InParams.OperatorSettings) };
209     Вызывает InRefs.Add(MoveTemp(InRef))
211   Иначе
213     Объявляет — SamplerInstanceInRefs InRef { { InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(FusionSyncNode::Names[InstanceIndex].AudioInLeft.Name, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(FusionSyncNode::Names[InstanceIndex].AudioInRight.Name, InParams.OperatorSettings) }, InputData.GetOrCreateDefaultDataReadReference<FFusionSyncLink>(FusionSyncNode::Names[InstanceIndex].SyncIn.Name, InParams.OperatorSettings) };
221     Вызывает InRefs.Add(MoveTemp(InRef))
```

<a id="sym-658806"></a>

## HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::TMultiThreadedFusionSynchronizerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultiThreadedFusionSynchronizerNode.cpp, строка 227 · function

```
HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::TMultiThreadedFusionSynchronizerOperator(const FConstructionArgs & InArgs)
```

AST · строки 227–234

```
229 Вызывает RenderTasks.Reserve(NUM_SAMPLERS)
230 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < NUM_SAMPLERS; ++InstanceIndex)
232   Вызывает IO.Add(InArgs.InRefs[InstanceIndex])
```

<a id="sym-658807"></a>

## HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultiThreadedFusionSynchronizerNode.cpp, строка 236 · function

```
void HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 236–253

```
238 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < NUM_SAMPLERS; ++InstanceIndex)
240   Вызывает InVertexData.BindReadVertex(FusionSyncNode::Names[InstanceIndex].SyncIn.Name, IO[InstanceIndex].Sync)
241   Если (NUM_CHANNELS == 1)
243     Вызывает InVertexData.BindReadVertex(FusionSyncNode::Names[InstanceIndex].AudioInMono.Name, IO[InstanceIndex].AudioInput[0])
245   Иначе
247     Вызывает InVertexData.BindReadVertex(FusionSyncNode::Names[InstanceIndex].AudioInLeft.Name, IO[InstanceIndex].AudioInput[0])
248     Вызывает InVertexData.BindReadVertex(FusionSyncNode::Names[InstanceIndex].AudioInRight.Name, IO[InstanceIndex].AudioInput[1])
```

<a id="sym-658808"></a>

## HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultiThreadedFusionSynchronizerNode.cpp, строка 255 · function

```
void HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 255–269

```
257 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < NUM_SAMPLERS; ++InstanceIndex)
259   Если (NUM_CHANNELS == 1)
261     Вызывает InVertexData.BindReadVertex(FusionSyncNode::Names[InstanceIndex].AudioOutMono.Name, IO[InstanceIndex].AudioInput[0])
263   Иначе
265     Вызывает InVertexData.BindReadVertex(FusionSyncNode::Names[InstanceIndex].AudioOutLeft.Name, IO[InstanceIndex].AudioInput[0])
266     Вызывает InVertexData.BindReadVertex(FusionSyncNode::Names[InstanceIndex].AudioOutRight.Name, IO[InstanceIndex].AudioInput[1])
```

<a id="sym-658809"></a>

## HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultiThreadedFusionSynchronizerNode.cpp, строка 271 · function

```
void HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::Reset(const IOperator::FResetParams & Params)
```

Передаёт управление RenderTasks.Empty с аргументами NUM_SAMPLERS. Сам вызов записан как отдельная инструкция.

AST · строки 271–274

```
273 Вызывает RenderTasks.Empty(NUM_SAMPLERS)
```

<a id="sym-658810"></a>

## HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultiThreadedFusionSynchronizerNode.cpp, строка 276 · function

```
void HarmonixMetasound::TMultiThreadedFusionSynchronizerOperator::Execute()
```

AST · строки 276–284

```
278 Вызывает RenderTasks.Empty(NUM_SAMPLERS)
279 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < NUM_SAMPLERS; ++InstanceIndex)
281   Вызывает RenderTasks.Add(IO[InstanceIndex].Sync->GetTask())
283 Вызывает UE::Tasks::Wait(RenderTasks)
```

<a id="sym-658811"></a>

## HarmonixMetasound::Nodes::MultibandAnalyzer::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultibandAnalyzerNode.cpp, строка 22 · function

```
const Metasound::FNodeClassName & HarmonixMetasound::Nodes::MultibandAnalyzer::GetClassName()
```

Границы Ctags · строки 22–31

```
24 Объявляет — static const Metasound::FNodeClassName ClassName { HarmonixNodeNamespace, TEXT("MultibandAnalyzer"), "" };
30 Возвращает ClassName
```

<a id="sym-658812"></a>

## HarmonixMetasound::Nodes::MultibandAnalyzer::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultibandAnalyzerNode.cpp, строка 36 · prototype

```
HarmonixMetasound::Nodes::MultibandAnalyzer::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Enable,CommonPinNames::Inputs::Enable)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658813"></a>

## HarmonixMetasound::Nodes::MultibandAnalyzer::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultibandAnalyzerNode.cpp, строка 37 · prototype

```
HarmonixMetasound::Nodes::MultibandAnalyzer::Inputs::DEFINE_METASOUND_PARAM_ALIAS(AudioMono,CommonPinNames::Inputs::AudioMono)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658814"></a>

## HarmonixMetasound::Nodes::MultibandAnalyzer::FCheapBandSplitter::FCheapBandSplitter

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultibandAnalyzerNode.cpp, строка 57 · function

```
HarmonixMetasound::Nodes::MultibandAnalyzer::FCheapBandSplitter::FCheapBandSplitter(const float SampleRate,const TArray<float> & CrossoverFrequencies)
```

AST · строки 57–123

```
59 Объявляет — const int32 NumBands = CrossoverFrequencies.Num() + 1;
60 Вызывает check(NumBands >= 2)
63 Объявляет — const float FilterBandwidth = Audio::GetBandwidthFromQ(Audio::ConvertToLinear(-3.0f));
65 Вызывает BandFilters.AddDefaulted(NumBands)
67 Цикл — for (int32 BandIdx = 0; BandIdx < NumBands; ++BandIdx)
70   Если (BandIdx == 0)
72     Вызывает BandFilters[BandIdx].Filters.AddDefaulted(1)
74     Объявляет — const float LowpassCutoff = CrossoverFrequencies[BandIdx];
76     Вызывает BandFilters[BandIdx].Filters[0].Init( SampleRate, NumChannels, Audio::EBiquadFilter::ButterworthLowPass, LowpassCutoff, FilterBandwidth)
85   Иначе
85     Если (BandIdx == NumBands - 1)
87       Вызывает BandFilters[BandIdx].Filters.AddDefaulted(1)
89       Объявляет — const float HighpassCutoff = CrossoverFrequencies[BandIdx - 1];
91       Вызывает BandFilters[BandIdx].Filters[0].Init( SampleRate, NumChannels, Audio::EBiquadFilter::ButterworthHighPass, HighpassCutoff, FilterBandwidth)
100     Иначе
102       Вызывает BandFilters[BandIdx].Filters.AddDefaulted(2)
104       Объявляет — const float LowpassCutoff = CrossoverFrequencies[BandIdx];
106       Вызывает BandFilters[BandIdx].Filters[0].Init( SampleRate, NumChannels, Audio::EBiquadFilter::ButterworthLowPass, LowpassCutoff, FilterBandwidth)
113       Объявляет — const float HighpassCutoff = CrossoverFrequencies[BandIdx - 1];
115       Вызывает BandFilters[BandIdx].Filters[1].Init( SampleRate, NumChannels, Audio::EBiquadFilter::ButterworthHighPass, HighpassCutoff, FilterBandwidth)
```

<a id="sym-658815"></a>

## HarmonixMetasound::Nodes::MultibandAnalyzer::FCheapBandSplitter::Process

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultibandAnalyzerNode.cpp, строка 125 · function

```
void HarmonixMetasound::Nodes::MultibandAnalyzer::FCheapBandSplitter::Process(const Metasound::FAudioBuffer & InBufferMono,TArray<Audio::FAlignedFloatBuffer> & OutBuffers)
```

AST · строки 125–164

```
127 Объявляет — const int32 NumBands = BandFilters.Num();
128 Вызывает check(NumBands >= 2)
129 Вызывает check(OutBuffers.Num() == NumBands)
131 Объявляет — const int32 NumFrames = InBufferMono.Num();
132 Вызывает WorkBuffer.SetNumUninitialized(NumFrames)
134 Объявляет — const float* InData = InBufferMono.GetData();
136 Цикл — for (int32 BandIdx = 0; BandIdx < NumBands; ++BandIdx)
138   Вызывает check(OutBuffers[BandIdx].Num() == NumFrames)
141   Если (BandIdx == 0 || BandIdx == NumBands - 1)
143     Объявляет — float* OutData = OutBuffers[BandIdx].GetData();
144     Вызывает check(BandFilters[BandIdx].Filters.Num() == 1)
145     Вызывает BandFilters[BandIdx].Filters[0].ProcessAudio(InData, NumFrames, OutData)
147   Иначе
150     Объявляет — float* WorkData = WorkBuffer.GetData();
151     Вызывает FMemory::Memcpy(WorkData, InData, NumFrames * sizeof(float))
154     Перебор — for (Audio::FBiquadFilter& Filter : BandFilters[BandIdx].Filters)
156       Вызывает Filter.ProcessAudio(WorkData, NumFrames, WorkData)
160     Объявляет — float* OutData = OutBuffers[BandIdx].GetData();
161     Вызывает FMemory::Memcpy(OutData, WorkData, NumFrames * sizeof(float))
```

<a id="sym-658816"></a>

## HarmonixMetasound::Nodes::MultibandAnalyzer::FOp::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultibandAnalyzerNode.cpp, строка 195 · function

```
const Metasound::FVertexInterface & HarmonixMetasound::Nodes::MultibandAnalyzer::FOp::GetVertexInterface()
```

Границы Ctags · строки 195–225

```
197 Объявляет — const auto MakeInterface = []() -> Metasound::FVertexInterface { using namespace Metasound; const FSettings DefaultSettings; return { FInputVertexInterface { TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), DefaultSettings.Enable), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::AudioMono)), TInputConstructorVertex<TArray<float>>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::CrossoverFrequencies), DefaultSettings.CrossoverFrequencies), TInputConstructorVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::ApplySmoothing), DefaultSettings.ApplySmoothing), TInputConstructorVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::AttackTime), static_cast<float>(DefaultSettings.AttackTime.GetSeconds())), TInputConstructorVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::ReleaseTime),static_cast<float>(DefaultSettings.ReleaseTime.GetSeconds())), TInputConstructorVertex<FEnumEnvelopePeakMode>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::PeakMode), static_cast<int32>(DefaultSettings.PeakMode)) }, FOutputVertexInterface { TOutputDataVertex<TArray<float>>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::BandLevels)) } }; };
222 Объявляет — static const Metasound::FVertexInterface Interface = MakeInterface();
224 Возвращает Interface
```

<a id="sym-658817"></a>

## HarmonixMetasound::Nodes::MultibandAnalyzer::FOp::GetVertexInterface::__anon64e2bef70102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultibandAnalyzerNode.cpp, строка 198 · function

```
Metasound::FVertexInterface HarmonixMetasound::Nodes::MultibandAnalyzer::FOp::GetVertexInterface::__anon64e2bef70102()
```

Лямбда AST · строки 198–220

```
197 Захват лямбды — []
199 Объявляет — using namespace Metasound;
201 Объявляет — const FSettings DefaultSettings;
203 Возвращает { FInputVertexInterface { TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), DefaultSettings.Enable), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::AudioMono)), TInputConstructorVertex<TArray<float>>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::CrossoverFrequencies), DefaultSettings.CrossoverFrequencies), TInputConstructorVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::ApplySmoothing), DefaultSettings.ApplySmoothing), TInputConstructorVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::AttackTime), static_cast<float>(DefaultSettings.AttackTime.GetSeconds())), TInputConstructorVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::ReleaseTime),static_cast<float>(DefaultSettings.ReleaseTime.GetSeconds())), TInputConstructorVertex<FEnumEnvelopePeakMode>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::PeakMode), static_cast<int32>(DefaultSettings.PeakMode)) }, FOutputVertexInterface { TOutputDataVertex<TArray<float>>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::BandLevels)) } }
```

<a id="sym-658818"></a>

## HarmonixMetasound::Nodes::MultibandAnalyzer::FOp::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultibandAnalyzerNode.cpp, строка 227 · function

```
const Metasound::FNodeClassMetadata & HarmonixMetasound::Nodes::MultibandAnalyzer::FOp::GetNodeInfo()
```

Границы Ctags · строки 227–248

```
229 Объявляет — auto InitNodeInfo = []() -> Metasound::FNodeClassMetadata { Metasound::FNodeClassMetadata Info; Info.ClassName = { HarmonixNodeNamespace, TEXT("MultibandAnalyzer"), TEXT("") }; Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("MultibandAnalyzer_DisplayName", "Multiband Analyzer"); Info.Description = METASOUND_LOCTEXT("MultibandAnalyzer_Description", "Reports levels in frequency bands for an audio signal."); Info.Author = Metasound::PluginAuthor; Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, MetasoundNodeCategories::Analysis }; Info.PromptIfMissing = Metasound::PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); return Info; };
245 Объявляет — static const Metasound::FNodeClassMetadata Info = InitNodeInfo();
247 Возвращает Info
```

<a id="sym-658819"></a>

## HarmonixMetasound::Nodes::MultibandAnalyzer::FOp::GetNodeInfo::__anon64e2bef70202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultibandAnalyzerNode.cpp, строка 230 · function

```
Metasound::FNodeClassMetadata HarmonixMetasound::Nodes::MultibandAnalyzer::FOp::GetNodeInfo::__anon64e2bef70202()
```

Лямбда AST · строки 230–243

```
229 Захват лямбды — []
231 Объявляет — Metasound::FNodeClassMetadata Info;
232 Записывает в Info.ClassName значение { HarmonixNodeNamespace, TEXT("MultibandAnalyzer"), TEXT("") }
233 Записывает в Info.MajorVersion значение 0
234 Записывает в Info.MinorVersion значение 1
235 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MultibandAnalyzer_DisplayName", "Multiband Analyzer")
236 Записывает в Info.Description значение METASOUND_LOCTEXT("MultibandAnalyzer_Description", "Reports levels in frequency bands for an audio signal.")
237 Записывает в Info.Author значение Metasound::PluginAuthor
238 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, MetasoundNodeCategories::Analysis }
239 Записывает в Info.PromptIfMissing значение Metasound::PluginNodeMissingPrompt
240 Записывает в Info.DefaultInterface значение GetVertexInterface()
242 Возвращает Info
```

<a id="sym-658820"></a>

## HarmonixMetasound::Nodes::MultibandAnalyzer::FOp::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultibandAnalyzerNode.cpp, строка 250 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::MultibandAnalyzer::FOp::CreateOperator(const Metasound::FBuildOperatorParams & InParams,Metasound::FBuildResults & OutResults)
```

AST · строки 250–269

```
252 Объявляет — FInputs Inputs { InParams.InputData.GetOrCreateDefaultDataReadReference<bool>(Inputs::EnableName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<Metasound::FAudioBuffer>(Inputs::AudioMonoName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultValue<TArray<float>>(Inputs::CrossoverFrequenciesName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultValue<bool>(Inputs::ApplySmoothingName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultValue<Metasound::FTime>(Inputs::AttackTimeName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultValue<Metasound::FTime>(Inputs::ReleaseTimeName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultValue<Metasound::FEnumEnvelopePeakMode>(Inputs::PeakModeName, InParams.OperatorSettings) };
263 Объявляет — FOutputs Outputs { Metasound::TDataWriteReference<TArray<float>>::CreateNew() };
268 Возвращает MakeUnique<FOp>(InParams, MoveTemp(Inputs), MoveTemp(Outputs))
```

<a id="sym-658821"></a>

## HarmonixMetasound::Nodes::MultibandAnalyzer::FOp::FOp

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultibandAnalyzerNode.cpp, строка 271 · function

```
HarmonixMetasound::Nodes::MultibandAnalyzer::FOp::FOp(const Metasound::FBuildOperatorParams & BuildParams,FInputs && InInputs,FOutputs && InOutputs)
```

AST · строки 271–277

```
272 Инициализирует — : Inputs(MoveTemp(InInputs)) , Outputs(MoveTemp(InOutputs)) , BandSplitter(BuildParams.OperatorSettings.GetSampleRate(), Inputs.CrossoverFrequencies)
276 Вызывает Reset(BuildParams)
```

<a id="sym-658822"></a>

## HarmonixMetasound::Nodes::MultibandAnalyzer::FOp::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultibandAnalyzerNode.cpp, строка 279 · function

```
void HarmonixMetasound::Nodes::MultibandAnalyzer::FOp::BindInputs(Metasound::FInputVertexInterfaceData & InVertexData)
```

AST · строки 279–288

```
281 Вызывает InVertexData.BindReadVertex(Inputs::EnableName, Inputs.Enable)
282 Вызывает InVertexData.BindReadVertex(Inputs::AudioMonoName, Inputs.Audio)
283 Вызывает InVertexData.SetValue(Inputs::CrossoverFrequenciesName, Inputs.CrossoverFrequencies)
284 Вызывает InVertexData.SetValue(Inputs::ApplySmoothingName, Inputs.ApplySmoothing)
285 Вызывает InVertexData.SetValue(Inputs::AttackTimeName, Inputs.AttackTime)
286 Вызывает InVertexData.SetValue(Inputs::ReleaseTimeName, Inputs.ReleaseTime)
287 Вызывает InVertexData.SetValue(Inputs::PeakModeName, Metasound::FEnumEnvelopePeakMode(Inputs.PeakMode))
```

<a id="sym-658823"></a>

## HarmonixMetasound::Nodes::MultibandAnalyzer::FOp::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultibandAnalyzerNode.cpp, строка 290 · function

```
void HarmonixMetasound::Nodes::MultibandAnalyzer::FOp::BindOutputs(Metasound::FOutputVertexInterfaceData & InVertexData)
```

Передаёт управление InVertexData.BindReadVertex с аргументами Outputs::BandLevelsName, Outputs.BandLevels. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает InVertexData.BindReadVertex(Outputs::BandLevelsName, Outputs.BandLevels)
```

<a id="sym-658824"></a>

## HarmonixMetasound::Nodes::MultibandAnalyzer::FOp::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultibandAnalyzerNode.cpp, строка 295 · function

```
void HarmonixMetasound::Nodes::MultibandAnalyzer::FOp::Reset(const FResetParams & ResetParams)
```

AST · строки 295–339

```
297 Объявляет — const int32 NumBands = Inputs.CrossoverFrequencies.Num() + 1;
300 Вызывает EnvelopeFollowers.Reset()
301 Если (Inputs.ApplySmoothing)
303   Объявляет — Audio::FEnvelopeFollowerInitParams InitParams;
304   Записывает в InitParams.NumChannels значение NumChannels
305   Записывает в InitParams.SampleRate значение ResetParams.OperatorSettings.GetSampleRate()
306   Записывает в InitParams.AttackTimeMsec значение Metasound::FTime::ToMilliseconds(Inputs.AttackTime)
307   Записывает в InitParams.ReleaseTimeMsec значение Metasound::FTime::ToMilliseconds(Inputs.ReleaseTime)
309   Выбор ветви — switch (Inputs.PeakMode)
311     Ветка Metasound::EEnvelopePeakMode::Peak
312       Записывает в InitParams.Mode значение Audio::EPeakMode::Type::Peak
313       Выходит из ближайшего цикла или switch — break;
314     Ветка Metasound::EEnvelopePeakMode::MeanSquared
315       Записывает в InitParams.Mode значение Audio::EPeakMode::Type::MeanSquared
316       Выходит из ближайшего цикла или switch — break;
317     Ветка Metasound::EEnvelopePeakMode::RootMeanSquared
318       Записывает в InitParams.Mode значение Audio::EPeakMode::Type::RootMeanSquared
319       Выходит из ближайшего цикла или switch — break;
320     Ветка default
321       Вызывает checkNoEntry()
322       Выходит из ближайшего цикла или switch — break;
325   Цикл — for (int32 i = 0; i < NumBands; ++i)
327     Вызывает EnvelopeFollowers.Emplace(InitParams)
332 Вызывает BandBuffers.Empty()
333 Вызывает BandBuffers.AddDefaulted(NumBands)
336 Вызывает Outputs.BandLevels->Reset()
337 Вызывает Outputs.BandLevels->SetNumZeroed(NumBands)
338 Записывает в BypassedOutputValid значение true
```

<a id="sym-658825"></a>

## HarmonixMetasound::Nodes::MultibandAnalyzer::FOp::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultibandAnalyzerNode.cpp, строка 341 · function

```
void HarmonixMetasound::Nodes::MultibandAnalyzer::FOp::Execute()
```

AST · строки 341–383

```
343 Объявляет — const int32 NumFrames = Inputs.Audio->Num();
345 Если (!*Inputs.Enable)
347   Если (!BypassedOutputValid)
349     Объявляет — const int32 NumBands = Inputs.CrossoverFrequencies.Num() + 1;
350     Вызывает Outputs.BandLevels->Reset()
351     Вызывает Outputs.BandLevels->SetNumZeroed(NumBands)
352     Записывает в BypassedOutputValid значение true
354   Завершает вызов без значения
356 Записывает в BypassedOutputValid значение false
359 Перебор — for (Audio::FAlignedFloatBuffer& Buffer : BandBuffers)
361   Вызывает Buffer.SetNumUninitialized(NumFrames)
364 Вызывает BandSplitter.Process(*Inputs.Audio, BandBuffers)
367 Если (Inputs.ApplySmoothing)
369   Цикл — for (int32 i = 0; i < EnvelopeFollowers.Num(); ++i)
371     Вызывает EnvelopeFollowers[i].ProcessAudio(BandBuffers[i].GetData(), NumFrames)
372     Записывает в (*Outputs.BandLevels)[i] значение EnvelopeFollowers[i].GetEnvelopeValues()[0]
376 Иначе
378   Цикл — for (int32 i = 0; i < BandBuffers.Num(); ++i)
380     Записывает в (*Outputs.BandLevels)[i] значение Audio::ArrayMaxAbsValue(BandBuffers[i])
```

<a id="sym-658826"></a>

## HarmonixMetasound::Nodes::MultibandAnalyzer::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MultibandAnalyzerNode.cpp, строка 395 · prototype

```
HarmonixMetasound::Nodes::MultibandAnalyzer::METASOUND_REGISTER_NODE(FMultibandAnalyzerNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-658827"></a>

## HarmonixMetasound::Nodes::BarBeatToSeekTarget::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 21 · function

```
const FNodeClassName & HarmonixMetasound::Nodes::BarBeatToSeekTarget::GetClassName()
```

Границы Ctags · строки 21–25

```
23 Объявляет — static const FNodeClassName ClassName { HarmonixNodeNamespace, TEXT("BarBeatToSeekTarget"), TEXT("") };
24 Возвращает ClassName
```

<a id="sym-658828"></a>

## HarmonixMetasound::Nodes::BarBeatToSeekTarget::GetCurrentMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 27 · function

```
int32 HarmonixMetasound::Nodes::BarBeatToSeekTarget::GetCurrentMajorVersion()
```

AST · строки 27–30

```
29 Возвращает 0
```

<a id="sym-658829"></a>

## HarmonixMetasound::Nodes::BarBeatToSeekTarget::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 34 · prototype

```
HarmonixMetasound::Nodes::BarBeatToSeekTarget::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Bar,CommonPinNames::Inputs::Bar)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658830"></a>

## HarmonixMetasound::Nodes::BarBeatToSeekTarget::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 35 · prototype

```
HarmonixMetasound::Nodes::BarBeatToSeekTarget::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Beat,CommonPinNames::Inputs::FloatBeat)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658831"></a>

## HarmonixMetasound::Nodes::BarBeatToSeekTarget::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 40 · prototype

```
HarmonixMetasound::Nodes::BarBeatToSeekTarget::Outputs::DEFINE_METASOUND_PARAM_ALIAS(SeekTarget,CommonPinNames::Outputs::SeekTarget)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658832"></a>

## HarmonixMetasound::Nodes::BarBeatToSeekTarget::FBarBeatToSeekTargetOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 46 · function

```
const FNodeClassMetadata & HarmonixMetasound::Nodes::BarBeatToSeekTarget::FBarBeatToSeekTargetOperator::GetNodeInfo()
```

Границы Ctags · строки 46–66

```
48 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = GetCurrentMajorVersion(); Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("BarBeatToSeekTarget_DisplayName", "Bar & Beat To Seek Target"); Info.Description = METASOUND_LOCTEXT("BarBeatToSeekTarget_Description", "Build a Seek Target from a Bar and Beat."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
63 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
65 Возвращает Info
```

<a id="sym-658833"></a>

## HarmonixMetasound::Nodes::BarBeatToSeekTarget::FBarBeatToSeekTargetOperator::GetNodeInfo::__anon126056c20102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 49 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::BarBeatToSeekTarget::FBarBeatToSeekTargetOperator::GetNodeInfo::__anon126056c20102()
```

Лямбда AST · строки 49–61

```
48 Захват лямбды — []
50 Объявляет — FNodeClassMetadata Info;
51 Записывает в Info.ClassName значение GetClassName()
52 Записывает в Info.MajorVersion значение GetCurrentMajorVersion()
53 Записывает в Info.MinorVersion значение 1
54 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("BarBeatToSeekTarget_DisplayName", "Bar & Beat To Seek Target")
55 Записывает в Info.Description значение METASOUND_LOCTEXT("BarBeatToSeekTarget_Description", "Build a Seek Target from a Bar and Beat.")
56 Записывает в Info.Author значение PluginAuthor
57 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
58 Записывает в Info.DefaultInterface значение GetVertexInterface()
59 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
60 Возвращает Info
```

<a id="sym-658834"></a>

## HarmonixMetasound::Nodes::BarBeatToSeekTarget::FBarBeatToSeekTargetOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 68 · function

```
const FVertexInterface & HarmonixMetasound::Nodes::BarBeatToSeekTarget::FBarBeatToSeekTargetOperator::GetVertexInterface()
```

Границы Ctags · строки 68–81

```
70 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Bar), 1), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Beat), 1.0f) ), FOutputVertexInterface( TOutputDataVertex<FMusicSeekTarget>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::SeekTarget)) ) );
80 Возвращает Interface
```

<a id="sym-658835"></a>

## HarmonixMetasound::Nodes::BarBeatToSeekTarget::FBarBeatToSeekTargetOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 83 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::BarBeatToSeekTarget::FBarBeatToSeekTargetOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 83–90

```
85 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
86 Объявляет — FInt32ReadRef InBar = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(Inputs::Bar), InParams.OperatorSettings);
87 Объявляет — FFloatReadRef InBeat = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(Inputs::Beat), InParams.OperatorSettings);
89 Возвращает MakeUnique<FBarBeatToSeekTargetOperator>(InParams, InBar, InBeat)
```

<a id="sym-658836"></a>

## HarmonixMetasound::Nodes::BarBeatToSeekTarget::FBarBeatToSeekTargetOperator::FBarBeatToSeekTargetOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 92 · function

```
HarmonixMetasound::Nodes::BarBeatToSeekTarget::FBarBeatToSeekTargetOperator::FBarBeatToSeekTargetOperator(const FBuildOperatorParams & InParams,const FInt32ReadRef & InBar,const FFloatReadRef & InBeat)
```

AST · строки 92–102

```
97 Инициализирует — : Bar(InBar) , FloatBeat(InBeat) , SeekTargetOutPin(FMusicSeekTargetWriteRef::CreateNew())
101 Вызывает Reset(InParams)
```

<a id="sym-658837"></a>

## HarmonixMetasound::Nodes::BarBeatToSeekTarget::FBarBeatToSeekTargetOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 104 · function

```
void HarmonixMetasound::Nodes::BarBeatToSeekTarget::FBarBeatToSeekTargetOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 104–108

```
106 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Bar), Bar)
107 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Beat), FloatBeat)
```

<a id="sym-658838"></a>

## HarmonixMetasound::Nodes::BarBeatToSeekTarget::FBarBeatToSeekTargetOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 110 · function

```
void HarmonixMetasound::Nodes::BarBeatToSeekTarget::FBarBeatToSeekTargetOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 110–113

```
112 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::SeekTarget), SeekTargetOutPin)
```

<a id="sym-658839"></a>

## HarmonixMetasound::Nodes::BarBeatToSeekTarget::FBarBeatToSeekTargetOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 115 · function

```
void HarmonixMetasound::Nodes::BarBeatToSeekTarget::FBarBeatToSeekTargetOperator::Reset(const FResetParams & ResetParams)
```

AST · строки 115–119

```
117 Записывает в SeekTargetOutPin->Type значение ESeekPointType::BarBeat
118 Записывает в SeekTargetOutPin->BarBeat значение FMusicTimestamp(1, 1.0f)
```

<a id="sym-658840"></a>

## HarmonixMetasound::Nodes::BarBeatToSeekTarget::FBarBeatToSeekTargetOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 121 · function

```
void HarmonixMetasound::Nodes::BarBeatToSeekTarget::FBarBeatToSeekTargetOperator::Execute()
```

AST · строки 121–126

```
123 Записывает в SeekTargetOutPin->Type значение ESeekPointType::BarBeat
124 Записывает в SeekTargetOutPin->BarBeat.Bar значение *Bar
125 Записывает в SeekTargetOutPin->BarBeat.Beat значение *FloatBeat
```

<a id="sym-658841"></a>

## HarmonixMetasound::Nodes::BarBeatToSeekTarget::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 135 · prototype

```
HarmonixMetasound::Nodes::BarBeatToSeekTarget::METASOUND_REGISTER_NODE(FBarBeatToSeekTargetNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-658842"></a>

## HarmonixMetasound::Nodes::TimeMsToSeekTarget::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 142 · function

```
const FNodeClassName & HarmonixMetasound::Nodes::TimeMsToSeekTarget::GetClassName()
```

Границы Ctags · строки 142–146

```
144 Объявляет — static const FNodeClassName ClassName { HarmonixNodeNamespace, TEXT("TimeMsToSeekTarget"), TEXT("") };
145 Возвращает ClassName
```

<a id="sym-658843"></a>

## HarmonixMetasound::Nodes::TimeMsToSeekTarget::GetCurrentMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 148 · function

```
int32 HarmonixMetasound::Nodes::TimeMsToSeekTarget::GetCurrentMajorVersion()
```

AST · строки 148–151

```
150 Возвращает 0
```

<a id="sym-658844"></a>

## HarmonixMetasound::Nodes::TimeMsToSeekTarget::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 160 · prototype

```
HarmonixMetasound::Nodes::TimeMsToSeekTarget::Outputs::DEFINE_METASOUND_PARAM_ALIAS(SeekTarget,CommonPinNames::Outputs::SeekTarget)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658845"></a>

## HarmonixMetasound::Nodes::TimeMsToSeekTarget::FTimeMsToSeekTargetOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 166 · function

```
const FNodeClassMetadata & HarmonixMetasound::Nodes::TimeMsToSeekTarget::FTimeMsToSeekTargetOperator::GetNodeInfo()
```

Границы Ctags · строки 166–186

```
168 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = GetCurrentMajorVersion(); Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("TimeMsToSeekTarget_DisplayName", "Time (Ms) To Seek Target"); Info.Description = METASOUND_LOCTEXT("TimeMsToSeekTarget_Description", "Build a Seek Target from Time in Milliseconds."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Music); return Info; };
183 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
185 Возвращает Info
```

<a id="sym-658846"></a>

## HarmonixMetasound::Nodes::TimeMsToSeekTarget::FTimeMsToSeekTargetOperator::GetNodeInfo::__anon126056c20202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 169 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::TimeMsToSeekTarget::FTimeMsToSeekTargetOperator::GetNodeInfo::__anon126056c20202()
```

Лямбда AST · строки 169–181

```
168 Захват лямбды — []
170 Объявляет — FNodeClassMetadata Info;
171 Записывает в Info.ClassName значение GetClassName()
172 Записывает в Info.MajorVersion значение GetCurrentMajorVersion()
173 Записывает в Info.MinorVersion значение 1
174 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("TimeMsToSeekTarget_DisplayName", "Time (Ms) To Seek Target")
175 Записывает в Info.Description значение METASOUND_LOCTEXT("TimeMsToSeekTarget_Description", "Build a Seek Target from Time in Milliseconds.")
176 Записывает в Info.Author значение PluginAuthor
177 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
178 Записывает в Info.DefaultInterface значение GetVertexInterface()
179 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Music)
180 Возвращает Info
```

<a id="sym-658847"></a>

## HarmonixMetasound::Nodes::TimeMsToSeekTarget::FTimeMsToSeekTargetOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 188 · function

```
const FVertexInterface & HarmonixMetasound::Nodes::TimeMsToSeekTarget::FTimeMsToSeekTargetOperator::GetVertexInterface()
```

Границы Ctags · строки 188–200

```
190 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::TimeMs), 0.0f) ), FOutputVertexInterface( TOutputDataVertex<FMusicSeekTarget>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::SeekTarget)) ) );
199 Возвращает Interface
```

<a id="sym-658848"></a>

## HarmonixMetasound::Nodes::TimeMsToSeekTarget::FTimeMsToSeekTargetOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 202 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::TimeMsToSeekTarget::FTimeMsToSeekTargetOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 202–208

```
204 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
205 Объявляет — FFloatReadRef InTimeMs = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(Inputs::TimeMs), InParams.OperatorSettings);
207 Возвращает MakeUnique<FTimeMsToSeekTargetOperator>(InParams, InTimeMs)
```

<a id="sym-658849"></a>

## HarmonixMetasound::Nodes::TimeMsToSeekTarget::FTimeMsToSeekTargetOperator::FTimeMsToSeekTargetOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 210 · function

```
HarmonixMetasound::Nodes::TimeMsToSeekTarget::FTimeMsToSeekTargetOperator::FTimeMsToSeekTargetOperator(const FBuildOperatorParams & InParams,const FFloatReadRef & InTimeMs)
```

AST · строки 210–218

```
214 Инициализирует — : TimeMsInPin(InTimeMs) , SeekTargetOutPin(FMusicSeekTargetWriteRef::CreateNew())
217 Вызывает Reset(InParams)
```

<a id="sym-658850"></a>

## HarmonixMetasound::Nodes::TimeMsToSeekTarget::FTimeMsToSeekTargetOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 220 · function

```
void HarmonixMetasound::Nodes::TimeMsToSeekTarget::FTimeMsToSeekTargetOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 220–223

```
222 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::TimeMs), TimeMsInPin)
```

<a id="sym-658851"></a>

## HarmonixMetasound::Nodes::TimeMsToSeekTarget::FTimeMsToSeekTargetOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 225 · function

```
void HarmonixMetasound::Nodes::TimeMsToSeekTarget::FTimeMsToSeekTargetOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 225–228

```
227 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::SeekTarget), SeekTargetOutPin)
```

<a id="sym-658852"></a>

## HarmonixMetasound::Nodes::TimeMsToSeekTarget::FTimeMsToSeekTargetOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 230 · function

```
void HarmonixMetasound::Nodes::TimeMsToSeekTarget::FTimeMsToSeekTargetOperator::Reset(const FResetParams & ResetParams)
```

AST · строки 230–234

```
232 Записывает в SeekTargetOutPin->Type значение ESeekPointType::Millisecond
233 Записывает в SeekTargetOutPin->Ms значение 0.0f
```

<a id="sym-658853"></a>

## HarmonixMetasound::Nodes::TimeMsToSeekTarget::FTimeMsToSeekTargetOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 236 · function

```
void HarmonixMetasound::Nodes::TimeMsToSeekTarget::FTimeMsToSeekTargetOperator::Execute()
```

AST · строки 236–240

```
238 Записывает в SeekTargetOutPin->Type значение ESeekPointType::Millisecond
239 Записывает в SeekTargetOutPin->Ms значение *TimeMsInPin
```

<a id="sym-658854"></a>

## HarmonixMetasound::Nodes::TimeMsToSeekTarget::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 248 · prototype

```
HarmonixMetasound::Nodes::TimeMsToSeekTarget::METASOUND_REGISTER_NODE(FTimeMsToSeekTargetNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-658855"></a>

## HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 255 · function

```
const FNodeClassName & HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::GetClassName()
```

Границы Ctags · строки 255–259

```
257 Объявляет — static const FNodeClassName ClassName { HarmonixNodeNamespace, TEXT("MusicTimestampToSeekTarget"), TEXT("") };
258 Возвращает ClassName
```

<a id="sym-658856"></a>

## HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::GetMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 261 · function

```
int32 HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::GetMajorVersion()
```

AST · строки 261–264

```
263 Возвращает 0
```

<a id="sym-658857"></a>

## HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 273 · prototype

```
HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::Outputs::DEFINE_METASOUND_PARAM_ALIAS(SeekTarget,CommonPinNames::Outputs::SeekTarget)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658858"></a>

## HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::FMusicTimestampToSeekTargetOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 279 · function

```
const FNodeClassMetadata & HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::FMusicTimestampToSeekTargetOperator::GetNodeInfo()
```

Границы Ctags · строки 279–299

```
281 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = GetMajorVersion(); Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("MusicTimestampToSeekTarget_DisplayName", "Music Timestamp to Seek Target"); Info.Description = METASOUND_LOCTEXT("MusicTimestampToSeekTarget_Description", "Build a Seek Target from a Music Timestamp."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = {MetasoundNodeCategories::Harmonix, NodeCategories::Music}; return Info; };
296 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
298 Возвращает Info
```

<a id="sym-658859"></a>

## HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::FMusicTimestampToSeekTargetOperator::GetNodeInfo::__anon126056c20302

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 282 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::FMusicTimestampToSeekTargetOperator::GetNodeInfo::__anon126056c20302()
```

Лямбда AST · строки 282–294

```
281 Захват лямбды — []
283 Объявляет — FNodeClassMetadata Info;
284 Записывает в Info.ClassName значение GetClassName()
285 Записывает в Info.MajorVersion значение GetMajorVersion()
286 Записывает в Info.MinorVersion значение 1
287 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MusicTimestampToSeekTarget_DisplayName", "Music Timestamp to Seek Target")
288 Записывает в Info.Description значение METASOUND_LOCTEXT("MusicTimestampToSeekTarget_Description", "Build a Seek Target from a Music Timestamp.")
289 Записывает в Info.Author значение PluginAuthor
290 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
291 Записывает в Info.DefaultInterface значение GetVertexInterface()
292 Записывает в Info.CategoryHierarchy значение {MetasoundNodeCategories::Harmonix, NodeCategories::Music}
293 Возвращает Info
```

<a id="sym-658860"></a>

## HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::FMusicTimestampToSeekTargetOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 301 · function

```
const FVertexInterface & HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::FMusicTimestampToSeekTargetOperator::GetVertexInterface()
```

Границы Ctags · строки 301–313

```
303 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FMusicTimestamp>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MusicTimestamp)) ), FOutputVertexInterface( TOutputDataVertex<FMusicSeekTarget>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::SeekTarget)) ) );
312 Возвращает Interface
```

<a id="sym-658861"></a>

## HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::FMusicTimestampToSeekTargetOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 315 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::FMusicTimestampToSeekTargetOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 315–321

```
317 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
318 Объявляет — FMusicTimestampReadRef InMusicTimestamp = InputData.GetOrCreateDefaultDataReadReference<FMusicTimestamp>(METASOUND_GET_PARAM_NAME(Inputs::MusicTimestamp), InParams.OperatorSettings);
320 Возвращает MakeUnique<FMusicTimestampToSeekTargetOperator>(InParams, InMusicTimestamp)
```

<a id="sym-658862"></a>

## HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::FMusicTimestampToSeekTargetOperator::FMusicTimestampToSeekTargetOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 323 · function

```
HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::FMusicTimestampToSeekTargetOperator::FMusicTimestampToSeekTargetOperator(const FBuildOperatorParams & InParams,const FMusicTimestampReadRef & InMusicTimestamp)
```

AST · строки 323–331

```
327 Инициализирует — : MusicTimestampInPin(InMusicTimestamp) , SeekTargetOutPin(FMusicSeekTargetWriteRef::CreateNew())
330 Вызывает Reset(InParams)
```

<a id="sym-658863"></a>

## HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::FMusicTimestampToSeekTargetOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 333 · function

```
void HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::FMusicTimestampToSeekTargetOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 333–336

```
335 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::MusicTimestamp), MusicTimestampInPin)
```

<a id="sym-658864"></a>

## HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::FMusicTimestampToSeekTargetOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 338 · function

```
void HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::FMusicTimestampToSeekTargetOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 338–341

```
340 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::SeekTarget), SeekTargetOutPin)
```

<a id="sym-658865"></a>

## HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::FMusicTimestampToSeekTargetOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 343 · function

```
void HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::FMusicTimestampToSeekTargetOperator::Reset(const FResetParams & ResetParams)
```

AST · строки 343–347

```
345 Записывает в SeekTargetOutPin->Type значение ESeekPointType::BarBeat
346 Записывает в SeekTargetOutPin->BarBeat значение FMusicTimestamp(1, 1.0f)
```

<a id="sym-658866"></a>

## HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::FMusicTimestampToSeekTargetOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 349 · function

```
void HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::FMusicTimestampToSeekTargetOperator::Execute()
```

AST · строки 349–353

```
351 Записывает в SeekTargetOutPin->Type значение ESeekPointType::BarBeat
352 Записывает в SeekTargetOutPin->BarBeat значение *MusicTimestampInPin
```

<a id="sym-658867"></a>

## HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicSeekTargetBuilder.cpp, строка 361 · prototype

```
HarmonixMetasound::Nodes::MusicTimestampToSeekTarget::METASOUND_REGISTER_NODE(FMusicTimestampToSeekTargetNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-658868"></a>

## HarmonixMetasound::FMusicTimestampBuilderOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicTimestampBuilder.cpp, строка 28 · prototype

```
const FNodeClassMetadata & HarmonixMetasound::FMusicTimestampBuilderOperator::GetNodeInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-658869"></a>

## HarmonixMetasound::FMusicTimestampBuilderOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicTimestampBuilder.cpp, строка 29 · prototype

```
const FVertexInterface & HarmonixMetasound::FMusicTimestampBuilderOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0659.md#sym-658878)

<a id="sym-658870"></a>

## HarmonixMetasound::FMusicTimestampBuilderOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicTimestampBuilder.cpp, строка 30 · prototype

```
TUniquePtr<IOperator> HarmonixMetasound::FMusicTimestampBuilderOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0659.md#sym-658879)

<a id="sym-658871"></a>

## HarmonixMetasound::FMusicTimestampBuilderOperator::FMusicTimestampBuilderOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicTimestampBuilder.cpp, строка 32 · prototype

```
HarmonixMetasound::FMusicTimestampBuilderOperator::FMusicTimestampBuilderOperator(const FBuildOperatorParams & InParams,const FInt32ReadRef & InBar,const FFloatReadRef & InBeat)
```

[Разбор связанной реализации](symbols-0659.md#sym-658880)

<a id="sym-658872"></a>

## HarmonixMetasound::FMusicTimestampBuilderOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicTimestampBuilder.cpp, строка 37 · prototype

```
void HarmonixMetasound::FMusicTimestampBuilderOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658881)

<a id="sym-658873"></a>

## HarmonixMetasound::FMusicTimestampBuilderOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicTimestampBuilder.cpp, строка 38 · prototype

```
void HarmonixMetasound::FMusicTimestampBuilderOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658882)

<a id="sym-658874"></a>

## HarmonixMetasound::FMusicTimestampBuilderOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicTimestampBuilder.cpp, строка 40 · prototype

```
void HarmonixMetasound::FMusicTimestampBuilderOperator::Reset(const FResetParams & ResetParams)
```

[Разбор связанной реализации](symbols-0659.md#sym-658883)

<a id="sym-658875"></a>

## HarmonixMetasound::FMusicTimestampBuilderOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicTimestampBuilder.cpp, строка 42 · prototype

```
void HarmonixMetasound::FMusicTimestampBuilderOperator::Execute()
```

[Разбор связанной реализации](symbols-0659.md#sym-658884)

<a id="sym-658876"></a>

## HarmonixMetasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicTimestampBuilder.cpp, строка 54 · function

```
HarmonixMetasound::METASOUND_REGISTER_NODE(FMusicTimestampBuilderNode) const
```

Границы Ctags · строки 54–76

```
58 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { HarmonixNodeNamespace, TEXT("MusicTimestampBuilder"), TEXT("") }; Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("MusicTimestampBuilderNode_DisplayName", "Music Timestamp Builder"); Info.Description = METASOUND_LOCTEXT("MusicTimestampBuilderNode_Description", "Combines the input Bar and Beat into a single Music Timestamp structure."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
73 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
75 Возвращает Info
```

<a id="sym-658877"></a>

## HarmonixMetasound::METASOUND_REGISTER_NODE::__anon392e54870102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicTimestampBuilder.cpp, строка 59 · function

```
FNodeClassMetadata HarmonixMetasound::METASOUND_REGISTER_NODE::__anon392e54870102()
```

Лямбда AST · строки 59–71

```
58 Захват лямбды — []
60 Объявляет — FNodeClassMetadata Info;
61 Записывает в Info.ClassName значение { HarmonixNodeNamespace, TEXT("MusicTimestampBuilder"), TEXT("") }
62 Записывает в Info.MajorVersion значение 0
63 Записывает в Info.MinorVersion значение 1
64 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MusicTimestampBuilderNode_DisplayName", "Music Timestamp Builder")
65 Записывает в Info.Description значение METASOUND_LOCTEXT("MusicTimestampBuilderNode_Description", "Combines the input Bar and Beat into a single Music Timestamp structure.")
66 Записывает в Info.Author значение PluginAuthor
67 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
68 Записывает в Info.DefaultInterface значение GetVertexInterface()
69 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
70 Возвращает Info
```

<a id="sym-658878"></a>

## HarmonixMetasound::FMusicTimestampBuilderOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicTimestampBuilder.cpp, строка 78 · function

```
const FVertexInterface & HarmonixMetasound::FMusicTimestampBuilderOperator::GetVertexInterface()
```

Границы Ctags · строки 78–93

```
80 Объявляет — using namespace CommonPinNames;
82 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Bar), 1), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::FloatBeat), 1.0f) ), FOutputVertexInterface( TOutputDataVertex<FMusicTimestamp>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::MusicTimestamp)) ) );
92 Возвращает Interface
```

<a id="sym-658879"></a>

## HarmonixMetasound::FMusicTimestampBuilderOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicTimestampBuilder.cpp, строка 95 · function

```
TUniquePtr<IOperator> HarmonixMetasound::FMusicTimestampBuilderOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 95–104

```
97 Объявляет — using namespace CommonPinNames;
99 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
100 Объявляет — FInt32ReadRef InBar = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(Inputs::Bar), InParams.OperatorSettings);
101 Объявляет — FFloatReadRef InBeat = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(Inputs::FloatBeat), InParams.OperatorSettings);
103 Возвращает MakeUnique<FMusicTimestampBuilderOperator>(InParams, InBar, InBeat)
```

<a id="sym-658880"></a>

## HarmonixMetasound::FMusicTimestampBuilderOperator::FMusicTimestampBuilderOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicTimestampBuilder.cpp, строка 106 · function

```
HarmonixMetasound::FMusicTimestampBuilderOperator::FMusicTimestampBuilderOperator(const FBuildOperatorParams & InParams,const FInt32ReadRef & InBar,const FFloatReadRef & InBeat)
```

AST · строки 106–115

```
110 Инициализирует — : BarInPin(InBar) , BeatInPin(InBeat) , MusicTimeStampOutPin(FMusicTimestampWriteRef::CreateNew())
114 Вызывает Reset(InParams)
```

<a id="sym-658881"></a>

## HarmonixMetasound::FMusicTimestampBuilderOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicTimestampBuilder.cpp, строка 117 · function

```
void HarmonixMetasound::FMusicTimestampBuilderOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 117–123

```
119 Объявляет — using namespace CommonPinNames;
121 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Bar), BarInPin)
122 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::FloatBeat), BeatInPin)
```

<a id="sym-658882"></a>

## HarmonixMetasound::FMusicTimestampBuilderOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicTimestampBuilder.cpp, строка 125 · function

```
void HarmonixMetasound::FMusicTimestampBuilderOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 125–130

```
127 Объявляет — using namespace CommonPinNames;
129 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::MusicTimestamp), MusicTimeStampOutPin)
```

<a id="sym-658883"></a>

## HarmonixMetasound::FMusicTimestampBuilderOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicTimestampBuilder.cpp, строка 132 · function

```
void HarmonixMetasound::FMusicTimestampBuilderOperator::Reset(const FResetParams & ResetParams)
```

Передаёт управление MusicTimeStampOutPin->Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает MusicTimeStampOutPin->Reset()
```

<a id="sym-658884"></a>

## HarmonixMetasound::FMusicTimestampBuilderOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/MusicTimestampBuilder.cpp, строка 137 · function

```
void HarmonixMetasound::FMusicTimestampBuilderOperator::Execute()
```

AST · строки 137–141

```
139 Записывает в MusicTimeStampOutPin->Bar значение *BarInPin
140 Записывает в MusicTimeStampOutPin->Beat значение *BeatInPin
```

<a id="sym-658885"></a>

## HarmonixMetasound::Nodes::Peak::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/PeakNode.cpp, строка 20 · function

```
const Metasound::FNodeClassName & HarmonixMetasound::Nodes::Peak::GetClassName()
```

Границы Ctags · строки 20–29

```
22 Объявляет — static Metasound::FNodeClassName ClassName { HarmonixNodeNamespace, "Peak", "" };
28 Возвращает ClassName
```

<a id="sym-658886"></a>

## HarmonixMetasound::Nodes::Peak::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/PeakNode.cpp, строка 33 · prototype

```
HarmonixMetasound::Nodes::Peak::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Enable,CommonPinNames::Inputs::Enable)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658887"></a>

## HarmonixMetasound::Nodes::Peak::FOp::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/PeakNode.cpp, строка 45 · function

```
const Metasound::FVertexInterface & HarmonixMetasound::Nodes::Peak::FOp::GetVertexInterface()
```

Границы Ctags · строки 45–66

```
47 Объявляет — auto InitVertexInterface = []() -> Metasound::FVertexInterface { using namespace Metasound; return { FInputVertexInterface { TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::AudioMono)) }, Metasound::FOutputVertexInterface { TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::Peak)) } }; };
64 Объявляет — static const Metasound::FVertexInterface Interface = InitVertexInterface();
65 Возвращает Interface
```

<a id="sym-658888"></a>

## HarmonixMetasound::Nodes::Peak::FOp::GetVertexInterface::__anonc433ab120102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/PeakNode.cpp, строка 48 · function

```
Metasound::FVertexInterface HarmonixMetasound::Nodes::Peak::FOp::GetVertexInterface::__anonc433ab120102()
```

Лямбда AST · строки 48–62

```
47 Захват лямбды — []
49 Объявляет — using namespace Metasound;
51 Возвращает { FInputVertexInterface { TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::AudioMono)) }, Metasound::FOutputVertexInterface { TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::Peak)) } }
```

<a id="sym-658889"></a>

## HarmonixMetasound::Nodes::Peak::FOp::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/PeakNode.cpp, строка 68 · function

```
const Metasound::FNodeClassMetadata & HarmonixMetasound::Nodes::Peak::FOp::GetNodeInfo()
```

Границы Ctags · строки 68–88

```
70 Объявляет — auto InitNodeInfo = []() -> Metasound::FNodeClassMetadata { Metasound::FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("Peak_DisplayName", "Peak"); Info.Description = METASOUND_LOCTEXT("Peak_Description", "Reports the peak for an audio signal"); Info.Author = Metasound::PluginAuthor; Info.PromptIfMissing = Metasound::PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, MetasoundNodeCategories::Analysis }; return Info; };
85 Объявляет — static const Metasound::FNodeClassMetadata Info = InitNodeInfo();
87 Возвращает Info
```

<a id="sym-658890"></a>

## HarmonixMetasound::Nodes::Peak::FOp::GetNodeInfo::__anonc433ab120202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/PeakNode.cpp, строка 71 · function

```
Metasound::FNodeClassMetadata HarmonixMetasound::Nodes::Peak::FOp::GetNodeInfo::__anonc433ab120202()
```

Лямбда AST · строки 71–83

```
70 Захват лямбды — []
72 Объявляет — Metasound::FNodeClassMetadata Info;
73 Записывает в Info.ClassName значение GetClassName()
74 Записывает в Info.MajorVersion значение 0
75 Записывает в Info.MinorVersion значение 1
76 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Peak_DisplayName", "Peak")
77 Записывает в Info.Description значение METASOUND_LOCTEXT("Peak_Description", "Reports the peak for an audio signal")
78 Записывает в Info.Author значение Metasound::PluginAuthor
79 Записывает в Info.PromptIfMissing значение Metasound::PluginNodeMissingPrompt
80 Записывает в Info.DefaultInterface значение GetVertexInterface()
81 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, MetasoundNodeCategories::Analysis }
82 Возвращает Info
```

<a id="sym-658891"></a>

## HarmonixMetasound::Nodes::Peak::FOp::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/PeakNode.cpp, строка 101 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::Peak::FOp::CreateOperator(const Metasound::FBuildOperatorParams & InParams,Metasound::FBuildResults & OutResults)
```

AST · строки 101–119

```
103 Объявляет — FInputs Inputs { InParams.InputData.GetOrCreateDefaultDataReadReference<Metasound::FAudioBuffer>( Inputs::AudioMonoName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<bool>( Inputs::EnableName, InParams.OperatorSettings) };
113 Объявляет — FOutputs Outputs { Metasound::FFloatWriteRef::CreateNew() };
118 Возвращает MakeUnique<FOp>(InParams, MoveTemp(Inputs), MoveTemp(Outputs))
```

<a id="sym-658892"></a>

## HarmonixMetasound::Nodes::Peak::FOp::FOp

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/PeakNode.cpp, строка 121 · function

```
HarmonixMetasound::Nodes::Peak::FOp::FOp(const Metasound::FBuildOperatorParams & Params,FInputs && InInputs,FOutputs && InOutputs)
```

AST · строки 121–126

```
122 Инициализирует — : Inputs(MoveTemp(InInputs)) , Outputs(MoveTemp(InOutputs))
125 Вызывает Reset(Params)
```

<a id="sym-658893"></a>

## HarmonixMetasound::Nodes::Peak::FOp::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/PeakNode.cpp, строка 128 · function

```
void HarmonixMetasound::Nodes::Peak::FOp::BindInputs(Metasound::FInputVertexInterfaceData & InVertexData)
```

AST · строки 128–134

```
130 Вызывает InVertexData.BindReadVertex(Inputs::AudioMonoName, Inputs.Audio)
131 Вызывает InVertexData.BindReadVertex(Inputs::EnableName, Inputs.Enable)
133 Вызывает UpdatePeak()
```

<a id="sym-658894"></a>

## HarmonixMetasound::Nodes::Peak::FOp::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/PeakNode.cpp, строка 136 · function

```
void HarmonixMetasound::Nodes::Peak::FOp::BindOutputs(Metasound::FOutputVertexInterfaceData & InVertexData)
```

Передаёт управление InVertexData.BindReadVertex с аргументами Outputs::PeakName, Outputs.Peak. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает InVertexData.BindReadVertex(Outputs::PeakName, Outputs.Peak)
```

<a id="sym-658895"></a>

## HarmonixMetasound::Nodes::Peak::FOp::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/PeakNode.cpp, строка 141 · function

```
void HarmonixMetasound::Nodes::Peak::FOp::Reset(const FResetParams &)
```

AST · строки 141–144

```
143 Записывает в *Outputs.Peak значение 0.0f
```

<a id="sym-658896"></a>

## HarmonixMetasound::Nodes::Peak::FOp::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/PeakNode.cpp, строка 146 · function

```
void HarmonixMetasound::Nodes::Peak::FOp::Execute()
```

Передаёт управление UpdatePeak без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает UpdatePeak()
```

<a id="sym-658897"></a>

## HarmonixMetasound::Nodes::Peak::FOp::UpdatePeak

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/PeakNode.cpp, строка 152 · function

```
void HarmonixMetasound::Nodes::Peak::FOp::UpdatePeak()
```

AST · строки 152–162

```
154 Если (*Inputs.Enable)
156   Записывает в *Outputs.Peak значение Audio::ArrayMaxAbsValue(*Inputs.Audio)
158 Иначе
160   Записывает в *Outputs.Peak значение 0.0f
```

<a id="sym-658898"></a>

## HarmonixMetasound::Nodes::Peak::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/PeakNode.cpp, строка 169 · prototype

```
HarmonixMetasound::Nodes::Peak::METASOUND_REGISTER_NODE(FPeakNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-658899"></a>

## HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SecsUntilMusicTimestampNode.cpp, строка 26 · function

```
const FNodeClassName & HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::GetClassName()
```

Границы Ctags · строки 26–35

```
28 Объявляет — static const FNodeClassName ClassName { HarmonixNodeNamespace, TEXT("TimeUntilMusicTimestampNode"), "" };
34 Возвращает ClassName
```

<a id="sym-658900"></a>

## HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::GetCurrentMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SecsUntilMusicTimestampNode.cpp, строка 37 · function

```
int32 HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::GetCurrentMajorVersion()
```

AST · строки 37–40

```
39 Возвращает 1
```

<a id="sym-658901"></a>

## HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SecsUntilMusicTimestampNode.cpp, строка 44 · prototype

```
HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Enable,CommonPinNames::Inputs::Enable)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658902"></a>

## HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SecsUntilMusicTimestampNode.cpp, строка 45 · prototype

```
HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiClock,CommonPinNames::Inputs::MidiClock)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658903"></a>

## HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SecsUntilMusicTimestampNode.cpp, строка 46 · prototype

```
HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Timestamp,CommonPinNames::Inputs::Timestamp)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658904"></a>

## HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::FOp::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SecsUntilMusicTimestampNode.cpp, строка 69 · function

```
const FVertexInterface & HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::FOp::GetVertexInterface()
```

Границы Ctags · строки 69–93

```
71 Объявляет — const auto MakeInterface = []() -> FVertexInterface { using namespace Metasound; return { FInputVertexInterface { TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiClock)), TInputDataVertex<FMusicTimestamp>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Timestamp)) }, FOutputVertexInterface { TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::SecsUntilTimestamp)) } }; };
90 Объявляет — static const FVertexInterface Interface = MakeInterface();
92 Возвращает Interface
```

<a id="sym-658905"></a>

## HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::FOp::GetVertexInterface::__anon2efb39200102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SecsUntilMusicTimestampNode.cpp, строка 72 · function

```
FVertexInterface HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::FOp::GetVertexInterface::__anon2efb39200102()
```

Лямбда AST · строки 72–88

```
71 Захват лямбды — []
73 Объявляет — using namespace Metasound;
75 Возвращает { FInputVertexInterface { TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enable), true), TInputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiClock)), TInputDataVertex<FMusicTimestamp>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Timestamp)) }, FOutputVertexInterface { TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::SecsUntilTimestamp)) } }
```

<a id="sym-658906"></a>

## HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::FOp::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SecsUntilMusicTimestampNode.cpp, строка 95 · function

```
const FNodeClassMetadata & HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::FOp::GetNodeInfo()
```

Границы Ctags · строки 95–115

```
97 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("SecsUntilMusicTimestampNode_DisplayName", "Seconds Until Music Timestamp"); Info.Description = METASOUND_LOCTEXT("SecsUntilMusicTimestampNode_Description", "Given a MIDI Clock and a Music Timestamp, calculates the number of seconds until that timestamp is reached. NOTE: It DOES take the clock's speed into account."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
112 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
114 Возвращает Info
```

<a id="sym-658907"></a>

## HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::FOp::GetNodeInfo::__anon2efb39200202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SecsUntilMusicTimestampNode.cpp, строка 98 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::FOp::GetNodeInfo::__anon2efb39200202()
```

Лямбда AST · строки 98–110

```
97 Захват лямбды — []
99 Объявляет — FNodeClassMetadata Info;
100 Записывает в Info.ClassName значение GetClassName()
101 Записывает в Info.MajorVersion значение 1
102 Записывает в Info.MinorVersion значение 0
103 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("SecsUntilMusicTimestampNode_DisplayName", "Seconds Until Music Timestamp")
104 Записывает в Info.Description значение METASOUND_LOCTEXT("SecsUntilMusicTimestampNode_Description", "Given a MIDI Clock and a Music Timestamp, calculates the number of seconds until that timestamp is reached. NOTE: It DOES take the clock's speed into account.")
105 Записывает в Info.Author значение PluginAuthor
106 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
107 Записывает в Info.DefaultInterface значение GetVertexInterface()
108 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
109 Возвращает Info
```

<a id="sym-658908"></a>

## HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::FOp::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SecsUntilMusicTimestampNode.cpp, строка 117 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::FOp::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 117–137

```
119 Объявляет — const FOperatorSettings& OperatorSettings = InParams.OperatorSettings;
120 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
122 Объявляет — bool bClockIsBound = InputData.IsVertexBound(Inputs::MidiClockName);
124 Объявляет — FInputs Inputs { InputData.GetOrCreateDefaultDataReadReference<bool>(Inputs::EnableName,OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FMidiClock>(Inputs::MidiClockName, OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FMusicTimestamp>(Inputs::TimestampName, OperatorSettings) };
131 Объявляет — FOutputs Outputs { FFloatWriteRef::CreateNew(Never) };
136 Возвращает MakeUnique<FOp>(InParams, MoveTemp(Inputs), bClockIsBound, MoveTemp(Outputs))
```

<a id="sym-658909"></a>

## HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::FOp::FOp

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SecsUntilMusicTimestampNode.cpp, строка 139 · function

```
HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::FOp::FOp(const FBuildOperatorParams & Params,FInputs && InInputs,bool bClockIsBoundIn,FOutputs && InOutputs)
```

AST · строки 139–145

```
140 Инициализирует — : Inputs(MoveTemp(InInputs)) , Outputs(MoveTemp(InOutputs)) , bClockIsBound(bClockIsBoundIn)
144 Вызывает Reset(Params)
```

<a id="sym-658910"></a>

## HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::FOp::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SecsUntilMusicTimestampNode.cpp, строка 147 · function

```
void HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::FOp::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 147–158

```
150 Записывает в bClockIsBound значение InVertexData.IsVertexBound(Inputs::MidiClockName)
152 Вызывает InVertexData.BindReadVertex(Inputs::EnableName, Inputs.Enable)
153 Вызывает InVertexData.BindReadVertex(Inputs::MidiClockName, Inputs.MidiClock)
154 Вызывает InVertexData.BindReadVertex(Inputs::TimestampName, Inputs.Timestamp)
157 Записывает в MsOfTimestamp значение Never
```

<a id="sym-658911"></a>

## HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::FOp::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SecsUntilMusicTimestampNode.cpp, строка 160 · function

```
void HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::FOp::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

Передаёт управление InVertexData.BindReadVertex с аргументами Outputs::SecsUntilTimestampName, Outputs.SecsUntilTimestamp. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает InVertexData.BindReadVertex(Outputs::SecsUntilTimestampName, Outputs.SecsUntilTimestamp)
```

<a id="sym-658912"></a>

## HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::FOp::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SecsUntilMusicTimestampNode.cpp, строка 165 · function

```
void HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::FOp::Reset(const FResetParams & ResetParams)
```

AST · строки 165–168

```
167 Записывает в *Outputs.SecsUntilTimestamp значение std::numeric_limits<float>::max()
```

<a id="sym-658913"></a>

## HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::FOp::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SecsUntilMusicTimestampNode.cpp, строка 170 · function

```
void HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::FOp::Execute()
```

AST · строки 170–197

```
172 Если (!*Inputs.Enable || !bClockIsBound)
174   Записывает в *Outputs.SecsUntilTimestamp значение Never
175   Завершает вызов без значения
178 Объявляет — const ISongMapEvaluator& SongMaps = Inputs.MidiClock->GetSongMapEvaluator();
180 Если (MsOfTimestamp == Never || *Inputs.Timestamp != CurrentTimestamp || Inputs.MidiClock->GetSongMapsChangedInBlock())
182   Объявляет — int32 Tick = SongMaps.MusicTimestampToTick(*Inputs.Timestamp);
183   Записывает в MsOfTimestamp значение SongMaps.TickToMs((float)Tick)
186 Объявляет — float Speed = Inputs.MidiClock->GetSpeedAtStartOfBlock();
187 Если (FMath::IsNearlyZero(Speed))
189   Записывает в *Outputs.SecsUntilTimestamp значение Never
190   Завершает вызов без значения
193 Объявляет — const int32 SongTick = Inputs.MidiClock->GetNextMidiTickToProcess();
194 Объявляет — float SongPosMs = SongMaps.TickToMs((float)SongTick);
196 Записывает в *Outputs.SecsUntilTimestamp значение ((MsOfTimestamp - SongPosMs) / 1000.0f) / Speed
```

<a id="sym-658914"></a>

## HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SecsUntilMusicTimestampNode.cpp, строка 210 · prototype

```
HarmonixMetasound::Nodes::SecsUntilMusicTimestampNode::METASOUND_REGISTER_NODE(FSecsUntilMusicTimestampNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-658915"></a>

## HarmonixMetasound::SimpleSamplerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SimpleSamplerNode.cpp, строка 30 · prototype

```
HarmonixMetasound::SimpleSamplerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Enabled,CommonPinNames::Inputs::Enable)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658916"></a>

## HarmonixMetasound::SimpleSamplerNode::CreateVertexNames

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SimpleSamplerNode.cpp, строка 47 · function

```
TArray<FVertexName> HarmonixMetasound::SimpleSamplerNode::CreateVertexNames(const TCHAR * Prefix,int32 NumChannels)
```

AST · строки 47–61

```
49 Объявляет — TStringBuilder<32> NameStr;
50 Объявляет — TArray<FVertexName> Names;
51 Вызывает Names.AddUninitialized(NumChannels)
53 Цикл — for (int ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
55   Операция — NameStr << Prefix << ChannelIndex
56   Записывает в Names[ChannelIndex] значение *NameStr
57   Вызывает NameStr.Reset()
60 Возвращает Names
```

<a id="sym-658917"></a>

## HarmonixMetasound::SimpleSamplerNode::GetAudioInputDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SimpleSamplerNode.cpp, строка 67 · function

```
const FText HarmonixMetasound::SimpleSamplerNode::GetAudioInputDisplayName(uint32 ChannelIndex)
```

Возвращает результат METASOUND_LOCTEXT_FORMAT с аргументами "AudioInputDisplayName", "In {0}", ChannelIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает METASOUND_LOCTEXT_FORMAT("AudioInputDisplayName", "In {0}", ChannelIndex)
```

<a id="sym-658918"></a>

## HarmonixMetasound::SimpleSamplerNode::GetAudioOutputDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SimpleSamplerNode.cpp, строка 72 · function

```
const FText HarmonixMetasound::SimpleSamplerNode::GetAudioOutputDisplayName(uint32 ChannelIndex)
```

Возвращает результат METASOUND_LOCTEXT_FORMAT с аргументами "AudioOutputDisplayName", "Out {0}", ChannelIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает METASOUND_LOCTEXT_FORMAT("AudioOutputDisplayName", "Out {0}", ChannelIndex)
```

<a id="sym-658919"></a>

## HarmonixMetasound::SimpleSamplerNode::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SimpleSamplerNode.cpp, строка 78 · function

```
FVertexInterface HarmonixMetasound::SimpleSamplerNode::GetVertexInterface(int32 NumChannels)
```

AST · строки 78–128

```
80 Объявляет — using namespace HarmonixMetasound::SimpleSamplerNode;
82 Объявляет — FInputVertexInterface InputInterface;
83 Объявляет — FOutputVertexInterface OutputInterface;
85 Вызывает InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enabled)))
86 Вызывает InputInterface.Add(TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Capture)))
87 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::CaptureDuration)))
88 Вызывает InputInterface.Add(TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Play)))
89 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::PlayDuration)))
90 Вызывает InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Reverse)))
91 Вызывает InputInterface.Add(TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Reset)))
93 Вызывает OutputInterface.Add(TOutputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::InputAudioInUse)))
95 Вызывает check (InputInterface.Num() == Inputs::kNumNonAudioInputs)
96 Вызывает check (NumChannels <= kMaxChannels)
98 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
100   Ветка препроцессора — #if WITH_EDITOR
101     Объявляет — const FDataVertexMetadata AudioInputMetadata { METASOUND_LOCTEXT("AudioInputDescription", "Audio Input"), GetAudioInputDisplayName(ChannelIndex) };
106     Ветка препроцессора — #else
107       Объявляет — const FDataVertexMetadata AudioInputMetadata;
109   Вызывает InputInterface.Add(TInputDataVertex<FAudioBuffer>(AudioInputNames[ChannelIndex], AudioInputMetadata))
111   Ветка препроцессора — #if WITH_EDITOR
112     Объявляет — const FDataVertexMetadata AudioOutputMetadata { METASOUND_LOCTEXT("AudioOutputDescription", "Audio Output"), GetAudioOutputDisplayName(ChannelIndex) };
117     Ветка препроцессора — #else
118       Объявляет — const FDataVertexMetadata AudioOutputMetadata;
120   Вызывает OutputInterface.Add(TOutputDataVertex<FAudioBuffer>(AudioOutputNames[ChannelIndex], AudioOutputMetadata))
123 Возвращает FVertexInterface { MoveTemp(InputInterface), MoveTemp(OutputInterface) }
```

<a id="sym-658920"></a>

## HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::FSimpleSamplerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SimpleSamplerNode.cpp, строка 151 · function

```
HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::FSimpleSamplerOperator(const FBuildOperatorParams & Params,FInputs && Inputs,FOutputs && Outputs)
```

AST · строки 151–158

```
152 Инициализирует — : Inputs(MoveTemp(Inputs)) , Outputs(MoveTemp(Outputs))
155 Объявляет — TSharedPtr<const FSimpleSamplerNodeOperatorData> InOperatorData = StaticCastSharedPtr<const FSimpleSamplerNodeOperatorData>(Params.Node.GetOperatorData());
156 Записывает в MaxCaptureSeconds значение InOperatorData ? FMath::Min(InOperatorData->MaxCaptureSeconds, kMaxSampleSeconds) : 5.0f
157 Вызывает Reset(Params)
```

<a id="sym-658921"></a>

## HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SimpleSamplerNode.cpp, строка 160 · function

```
const FNodeClassMetadata & HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::GetNodeInfo()
```

Границы Ctags · строки 160–180

```
162 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info = FNodeClassMetadata::GetEmpty(); Info.ClassName = { HarmonixNodeNamespace, TEXT("SimpleSampler"), TEXT("") }; Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("SimpleSampler_DisplayName", "Simple Sampler"); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix }; Info.Description = METASOUND_LOCTEXT("SimpleSampler_Description", "Allows you to capture a buffer of incoming audio and then trigger its playback."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(1); return Info; };
177 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
179 Возвращает Info
```

<a id="sym-658922"></a>

## HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::GetNodeInfo::__anon7fbb302f0102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SimpleSamplerNode.cpp, строка 163 · function

```
FNodeClassMetadata HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::GetNodeInfo::__anon7fbb302f0102()
```

Лямбда AST · строки 163–175

```
162 Захват лямбды — []
164 Объявляет — FNodeClassMetadata Info = FNodeClassMetadata::GetEmpty();
165 Записывает в Info.ClassName значение { HarmonixNodeNamespace, TEXT("SimpleSampler"), TEXT("") }
166 Записывает в Info.MajorVersion значение 0
167 Записывает в Info.MinorVersion значение 1
168 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("SimpleSampler_DisplayName", "Simple Sampler")
169 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix }
170 Записывает в Info.Description значение METASOUND_LOCTEXT("SimpleSampler_Description", "Allows you to capture a buffer of incoming audio and then trigger its playback.")
171 Записывает в Info.Author значение PluginAuthor
172 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
173 Записывает в Info.DefaultInterface значение GetVertexInterface(1)
174 Возвращает Info
```

<a id="sym-658923"></a>

## HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SimpleSamplerNode.cpp, строка 182 · function

```
TUniquePtr<IOperator> HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 182–217

```
184 Объявляет — const FVertexInterface& NodeInterface = InParams.Node.GetVertexInterface();
185 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
187 Объявляет — TArray<FAudioBufferReadRef> AudioInputs;
188 Объявляет — TArray<FAudioBufferWriteRef> AudioOutputs;
189 Объявляет — int32 NumAudioChannels = NodeInterface.GetInputInterface().Num() - Inputs::kNumNonAudioInputs;
190 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumAudioChannels; ++ChannelIndex)
192   Вызывает AudioInputs.Emplace(InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(AudioInputNames[ChannelIndex], InParams.OperatorSettings))
193   Вызывает AudioOutputs.Emplace(TDataWriteReferenceFactory<FAudioBuffer>::CreateExplicitArgs(InParams.OperatorSettings))
196 Объявляет — FInputs Inputs { InputData.GetOrCreateDefaultDataReadReference<bool>(Inputs::EnabledName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FTrigger>(Inputs::CaptureName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>(Inputs::CaptureDurationName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FTrigger>(Inputs::PlayName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>(Inputs::PlayDurationName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<bool>(Inputs::ReverseName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FTrigger>(Inputs::ResetName, InParams.OperatorSettings), MoveTemp(AudioInputs) };
207 Объявляет — FOutputs Outputs { FBoolWriteRef::CreateNew(), MoveTemp(AudioOutputs) };
212 Возвращает MakeUnique<FSimpleSamplerOperator>( InParams, MoveTemp(Inputs), MoveTemp(Outputs) )
```

<a id="sym-658924"></a>

## HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SimpleSamplerNode.cpp, строка 219 · function

```
void HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 219–232

```
221 Вызывает InVertexData.BindReadVertex(Inputs::EnabledName, Inputs.Enabled)
222 Вызывает InVertexData.BindReadVertex(Inputs::CaptureName, Inputs.Capture)
223 Вызывает InVertexData.BindReadVertex(Inputs::CaptureDurationName, Inputs.CaptureDuration)
224 Вызывает InVertexData.BindReadVertex(Inputs::PlayName, Inputs.Play)
225 Вызывает InVertexData.BindReadVertex(Inputs::PlayDurationName, Inputs.PlayDuration)
226 Вызывает InVertexData.BindReadVertex(Inputs::ReverseName, Inputs.Reverse)
227 Вызывает InVertexData.BindReadVertex(Inputs::ResetName, Inputs.Reset)
228 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Inputs.AudioInputs.Num(); ++ChannelIndex)
230   Вызывает InVertexData.BindReadVertex(AudioInputNames[ChannelIndex], Inputs.AudioInputs[ChannelIndex])
```

<a id="sym-658925"></a>

## HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SimpleSamplerNode.cpp, строка 234 · function

```
void HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 234–241

```
236 Вызывает InVertexData.BindReadVertex(Outputs::InputAudioInUseName, Outputs.InputAudioInUse)
237 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Outputs.AudioOutputs.Num(); ++ChannelIndex)
239   Вызывает InVertexData.BindReadVertex(AudioOutputNames[ChannelIndex], Outputs.AudioOutputs[ChannelIndex])
```

<a id="sym-658926"></a>

## HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SimpleSamplerNode.cpp, строка 243 · function

```
void HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::Reset(const FResetParams & Params)
```

AST · строки 243–257

```
245 Объявляет — int32 NumFrames = FMath::CeilToInt32(Params.OperatorSettings.GetSampleRate() * MaxCaptureSeconds);
246 Вызывает CaptureBuffer.Configure(Inputs.AudioInputs.Num(), NumFrames, EAudioBufferCleanupMode::Delete, Params.OperatorSettings.GetSampleRate(), false)
247 Вызывает CaptureBuffer.SetNumValidFrames(0)
248 Вызывает CaptureBuffer.SetNumValidChannels(Inputs.AudioInputs.Num())
249 Записывает в bCurrentlyPlaying значение bCurrentlyCapturing = bFullyCaptured = false
250 Записывает в bPlayingReverse значение bHavePlayedThisCapture = false
251 Записывает в CaptureLengthFrames значение PlayLengthFrames = NextPlayFrame = 0
252 Записывает в *Outputs.InputAudioInUse значение false
253 Перебор — for (FAudioBufferWriteRef& Out : Outputs.AudioOutputs)
255   Вызывает Out->Zero()
```

<a id="sym-658927"></a>

## HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::BulkOutput

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SimpleSamplerNode.cpp, строка 265 · function

```
void HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::BulkOutput(EInputOrSilence Mode,int32 StartFrameIndexInBlock=0,int32 NumFrames=-1)
```

AST · строки 265–298

```
267 Записывает в StartFrameIndexInBlock значение FMath::Max(StartFrameIndexInBlock, 0)
269 Если (NumFrames == -1)
271   Записывает в NumFrames значение Outputs.AudioOutputs[0]->Num() - StartFrameIndexInBlock
273 Иначе
275   Записывает в NumFrames значение FMath::Min(NumFrames, Outputs.AudioOutputs[0]->Num() - StartFrameIndexInBlock)
278 Если (NumFrames <= 0)
280   Завершает вызов без значения
283 Если (Mode == EInputOrSilence::Input)
285   Записывает в *Outputs.InputAudioInUse значение true
286   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Outputs.AudioOutputs.Num(); ++ChannelIndex)
288     Вызывает FMemory::Memcpy(Outputs.AudioOutputs[ChannelIndex]->GetData() + StartFrameIndexInBlock, Inputs.AudioInputs[ChannelIndex]->GetData() + StartFrameIndexInBlock, sizeof(float) * NumFrames)
291 Иначе
293   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Outputs.AudioOutputs.Num(); ++ChannelIndex)
295     Вызывает FMemory::Memset(Outputs.AudioOutputs[ChannelIndex]->GetData() + StartFrameIndexInBlock, 0, sizeof(float) * NumFrames)
```

<a id="sym-658928"></a>

## HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SimpleSamplerNode.cpp, строка 300 · function

```
void HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::Execute()
```

AST · строки 300–413

```
302 Объявляет — bool Holding = Inputs.Capture->IsTriggeredInBlock() || CaptureBuffer.GetNumValidFrames() > 0;
303 Если (!*Inputs.Enabled || !Holding)
305   Вызывает BulkOutput(EInputOrSilence::Input)
306   Завершает вызов без значения
309 Объявляет — float CaptureDurationSec = FMath::Clamp(*Inputs.CaptureDuration, 0.0f, kMaxSampleSeconds);
310 Записывает в CaptureLengthFrames значение FMath::Clamp(FMath::CeilToInt32(CaptureDurationSec * CaptureBuffer.GetMaxConfig().GetSampleRate()), 0, CaptureBuffer.GetMaxNumFrames())
311 Если (CaptureLengthFrames <= CaptureBuffer.GetNumValidFrames())
314   Вызывает CaptureBuffer.SetNumValidFrames(CaptureLengthFrames)
316   Записывает в bCurrentlyCapturing значение false
317   Записывает в bFullyCaptured значение true
318   Записывает в *Outputs.InputAudioInUse значение false
321 Объявляет — bool bRenderedOutput = false;
323 Если (Inputs.Capture->IsTriggeredInBlock() || bCurrentlyCapturing)
325   Записывает в bFullyCaptured значение false
329   Записывает в bRenderedOutput значение DoCapture(Inputs.Play->Last())
332   Записывает в *Outputs.InputAudioInUse значение !bFullyCaptured
335 Если (Inputs.Play->IsTriggeredInBlock() || bCurrentlyPlaying)
337   Записывает в bHavePlayedThisCapture значение true
339   Если (Inputs.Play->IsTriggeredInBlock())
341     Объявляет — int32 NewPlayPosition = Inputs.Play->Last();
344     Если (bCurrentlyPlaying)
346       Записывает в NewPlayPosition значение FMath::Max(Inputs.Play->Last(), kNumFadeFrames)
347       Вызывает DoPlay(0, NewPlayPosition, true)
348       Записывает в bRenderedOutput значение true
350     Иначе
353       Если (bFullyCaptured && NewPlayPosition > 0)
355         Вызывает BulkOutput(EInputOrSilence::Silence, 0, NewPlayPosition)
360     Объявляет — float PlayDurationSec = FMath::Clamp(*Inputs.PlayDuration, 0.0f, kMaxSampleSeconds);
361     Записывает в PlayLengthFrames значение FMath::Clamp(FMath::CeilToInt32(PlayDurationSec * CaptureBuffer.GetMaxConfig().GetSampleRate()), 0, CaptureLengthFrames)
363     Если (*Inputs.Reverse)
366       Если (CaptureBuffer.GetNumValidFrames() >= PlayLengthFrames)
368         Записывает в bPlayingReverse значение true
370       Иначе
373         Объявляет — int32 ErrorFrames = PlayLengthFrames - CaptureBuffer.GetNumValidFrames();
374         Записывает в bPlayingReverse значение ErrorFrames < (CaptureBuffer.GetMaxConfig().GetSampleRate() * 2 / 1000)
375         Если (bPlayingReverse)
377           Записывает в PlayLengthFrames значение CaptureBuffer.GetNumValidFrames()
381     Иначе
383       Записывает в bPlayingReverse значение false
387     Записывает в bCurrentlyPlaying значение false
388     Записывает в NextPlayFrame значение 0
389     Объявляет — int32 NumSamplesToRenderThisBlock = Outputs.AudioOutputs[0]->Num() - NewPlayPosition;
392     Записывает в bRenderedOutput значение DoPlay(NewPlayPosition, NumSamplesToRenderThisBlock) || bRenderedOutput
394   Иначе
396     Записывает в bRenderedOutput значение DoPlay(0, Outputs.AudioOutputs[0]->Num())
401 Если (!bRenderedOutput && (bFullyCaptured || bHavePlayedThisCapture))
403   Перебор — for (FAudioBufferWriteRef& Out : Outputs.AudioOutputs)
405     Вызывает Out->Zero()
409 Если (Inputs.Reset->IsTriggeredInBlock())
411   Вызывает ResetCaptureAndPlayback(Inputs.Reset->First())
```

<a id="sym-658929"></a>

## HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::ResetCaptureAndPlayback

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SimpleSamplerNode.cpp, строка 420 · function

```
void HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::ResetCaptureAndPlayback(int32 FromFrame)
```

AST · строки 420–442

```
422 Записывает в bCurrentlyPlaying значение bCurrentlyCapturing = bFullyCaptured = bHavePlayedThisCapture = false
423 Записывает в NextPlayFrame значение 0
424 Вызывает CaptureBuffer.SetNumValidFrames(0)
426 Если (Outputs.AudioOutputs[0]->Num() - FromFrame < kNumFadeFrames)
428   Записывает в FromFrame значение Outputs.AudioOutputs[0]->Num() - kNumFadeFrames
431 Вызывает BulkOutput(EInputOrSilence::Input, FromFrame)
433 Объявляет — float Fade = 0.0f;
434 Цикл — for (int32 FadeFrame = 0; FadeFrame < kNumFadeFrames; ++FadeFrame)
436   Записывает в Fade значение float(FadeFrame) / float(kNumFadeFrames)
437   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Outputs.AudioOutputs.Num(); ++ChannelIndex)
439     Обновляет *(Outputs.AudioOutputs[ChannelIndex]->GetData() + FromFrame + FadeFrame) операцией *= с Fade
```

<a id="sym-658930"></a>

## HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::DoPlay

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SimpleSamplerNode.cpp, строка 455 · function

```
bool HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::DoPlay(int32 DestinationFrame,int32 NumFrames,bool bForceFade=false)
```

AST · строки 455–539

```
457 Объявляет — int32 FramesWriteableInOutput = NumFrames;
458 Объявляет — int32 FramesAvailableToPlay = PlayLengthFrames - NextPlayFrame;
459 Объявляет — int32 FramesToPlay = FMath::Min(FramesWriteableInOutput, FramesAvailableToPlay);
461 Если (FramesToPlay > 0)
463   Записывает в bCurrentlyPlaying значение true
464   Если (!bPlayingReverse)
466     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < CaptureBuffer.GetNumValidChannels(); ++ChannelIndex)
468       Вызывает FMemory::Memcpy(Outputs.AudioOutputs[ChannelIndex]->GetData() + DestinationFrame, CaptureBuffer.GetValidChannelData(ChannelIndex) + NextPlayFrame, FramesToPlay * sizeof(float))
471   Иначе
473     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < CaptureBuffer.GetNumValidChannels(); ++ChannelIndex)
475       Объявляет — float* CapturedData = CaptureBuffer.GetValidChannelData(ChannelIndex);
476       Объявляет — float* DestinationAddress = Outputs.AudioOutputs[ChannelIndex]->GetData() + DestinationFrame;
477       Цикл — for (int32 SourceIndex = PlayLengthFrames - NextPlayFrame - 1, FrameCount = 0; FrameCount < FramesToPlay; ++FrameCount, --SourceIndex)
479         Записывает в *(DestinationAddress + FrameCount) значение CapturedData[SourceIndex]
484   Если (NextPlayFrame < kNumFadeFrames)
486     Объявляет — int32 FadeFrames = FMath::Min(kNumFadeFrames, FramesToPlay);
487     Объявляет — float CurrentFade = float(NextPlayFrame) / float(kNumFadeFrames);
488     Объявляет — static float constexpr FadeInc = 1.0f/float(kNumFadeFrames);
489     Цикл — for (int32 FrameIndex = DestinationFrame; FrameIndex < DestinationFrame + FadeFrames; ++FrameIndex)
491       Цикл — for (int32 ChannelIndex = 0; ChannelIndex < CaptureBuffer.GetNumValidChannels(); ++ChannelIndex)
493         Обновляет Outputs.AudioOutputs[ChannelIndex]->GetData()[FrameIndex] операцией *= с CurrentFade
495       Обновляет CurrentFade операцией += с FadeInc
499   Если ((NextPlayFrame + FramesToPlay) > (PlayLengthFrames - kNumFadeFrames) || bForceFade)
501     Объявляет — int32 RenderedLastFrame = NextPlayFrame + FramesToPlay;
502     Объявляет — int32 FramesRemainingToRender = bForceFade ? 0 : PlayLengthFrames - RenderedLastFrame;
503     Объявляет — int32 NumFadeFrames = bForceFade ? FMath::Min(FramesToPlay, kNumFadeFrames) : kNumFadeFrames;
504     Объявляет — int32 MaxFramesToFade = NumFadeFrames - FramesRemainingToRender;
505     Объявляет — float CurrentFade = FMath::Min(1.0f, float(FramesRemainingToRender) / float(NumFadeFrames));
506     Объявляет — float FadeInc = 1.0f / float(NumFadeFrames);
507     Объявляет — int32 FadeAtIndex = DestinationFrame + FramesToPlay - 1;
508     Цикл — for (int32 FadeIndex = 0; FadeIndex < MaxFramesToFade; ++FadeIndex)
510       Цикл — for (int32 ChannelIndex = 0; ChannelIndex < CaptureBuffer.GetNumValidChannels(); ++ChannelIndex)
512         Обновляет Outputs.AudioOutputs[ChannelIndex]->GetData()[FadeAtIndex] операцией *= с CurrentFade
514       Операция — --FadeAtIndex
515       Записывает в CurrentFade значение FMath::Clamp(CurrentFade + FadeInc, 0.0f, 1.0f)
518   Обновляет NextPlayFrame операцией += с FramesToPlay
519   Записывает в bCurrentlyPlaying значение NextPlayFrame < PlayLengthFrames
521 Иначе
523   Записывает в NextPlayFrame значение 0
524   Записывает в bCurrentlyPlaying значение false
528 Если (!bCurrentlyPlaying)
530   Объявляет — int32 SilentFrameIndex = DestinationFrame + FramesToPlay;
531   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < CaptureBuffer.GetNumValidChannels(); ++ChannelIndex)
533     Объявляет — int32 NumSilentFrames = Outputs.AudioOutputs[ChannelIndex]->Num() - SilentFrameIndex;
534     Вызывает FMemory::Memset(Outputs.AudioOutputs[ChannelIndex]->GetData() + SilentFrameIndex, 0, NumSilentFrames * sizeof(float))
538 Возвращает true
```

<a id="sym-658931"></a>

## HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::DoCapture

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SimpleSamplerNode.cpp, строка 547 · function

```
bool HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerOperator::DoCapture(int32 FirstFrameOfPlay)
```

AST · строки 547–644

```
549 Объявляет — int32 LastCaptureTriggerBlockIndex = Inputs.Capture->Last();
550 Вызывает check (bCurrentlyCapturing || LastCaptureTriggerBlockIndex > -1)
552 Объявляет — int32 FirstFrameInBlockToCapture = 0;
553 Если (LastCaptureTriggerBlockIndex != -1)
556   Вызывает CaptureBuffer.SetNumValidFrames(0)
557   Записывает в FirstFrameInBlockToCapture значение LastCaptureTriggerBlockIndex
558   Записывает в bCurrentlyCapturing значение true
561 Объявляет — int32 FramesAvailableAtInput = Inputs.AudioInputs[0]->Num() - FirstFrameInBlockToCapture;
562 Объявляет — int32 FramesWriteableInBuffer = CaptureLengthFrames - CaptureBuffer.GetNumValidFrames();
563 Объявляет — int32 NumFramesToCapture = FMath::Min(FramesAvailableAtInput, FramesWriteableInBuffer);
565 Если (NumFramesToCapture < 1)
567   Записывает в bCurrentlyCapturing значение false
568   Записывает в bFullyCaptured значение true
569   Возвращает false
572 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < CaptureBuffer.GetNumValidChannels(); ++ChannelIndex)
574   Вызывает FMemory::Memcpy(CaptureBuffer.GetValidChannelData(ChannelIndex) + CaptureBuffer.GetNumValidFrames(), Inputs.AudioInputs[ChannelIndex]->GetData() + FirstFrameInBlockToCapture, NumFramesToCapture * sizeof(float))
577 Вызывает CaptureBuffer.SetNumValidFrames(CaptureBuffer.GetNumValidFrames() + NumFramesToCapture)
579 Если (CaptureBuffer.GetNumValidFrames() == CaptureBuffer.GetMaxNumFrames())
581   Записывает в bCurrentlyCapturing значение false
582   Записывает в bFullyCaptured значение true
586 Если (!bCurrentlyPlaying && !bHavePlayedThisCapture)
588   Если (FirstFrameOfPlay > -1)
591     Записывает в FirstFrameOfPlay значение FMath::Max(FirstFrameOfPlay, kNumFadeFrames)
592     Объявляет — int32 FrameToFinish = FMath::Min(FirstFrameOfPlay, FirstFrameInBlockToCapture + NumFramesToCapture);
593     Вызывает BulkOutput(EInputOrSilence::Input, 0, FrameToFinish)
596     Объявляет — float CurrentFade = 0.0f;
597     Объявляет — float FadeInc = 1.0f/float(kNumFadeFrames);
598     Объявляет — int32 FadeAtIndex = FrameToFinish - 1;
599     Цикл — for (int32 FadeIndex = 0; FadeIndex < kNumFadeFrames; ++FadeIndex)
601       Цикл — for (int32 ChannelIndex = 0; ChannelIndex < CaptureBuffer.GetNumValidChannels(); ++ChannelIndex)
603         Обновляет Outputs.AudioOutputs[ChannelIndex]->GetData()[FadeAtIndex] операцией *= с CurrentFade
605       Операция — --FadeAtIndex
606       Записывает в CurrentFade значение FMath::Clamp(CurrentFade + FadeInc, 0.0f, 1.0f)
609   Иначе
613     Если (NumFramesToCapture >= kNumFadeFrames)
615       Вызывает BulkOutput(EInputOrSilence::Input, 0, FirstFrameInBlockToCapture + NumFramesToCapture)
616       Вызывает BulkOutput(EInputOrSilence::Silence, FirstFrameInBlockToCapture + NumFramesToCapture)
620       Если (CaptureBuffer.GetNumValidFrames() >= (CaptureLengthFrames - kNumFadeFrames))
622         Объявляет — float CurrentFade = 0.0f;
623         Объявляет — float FadeInc = 1.0f/float(kNumFadeFrames);
624         Объявляет — int32 FadeAtIndex = FirstFrameInBlockToCapture + NumFramesToCapture - 1;
625         Цикл — for (int32 FadeIndex = 0; FadeIndex < kNumFadeFrames; ++FadeIndex)
627           Цикл — for (int32 ChannelIndex = 0; ChannelIndex < CaptureBuffer.GetNumValidChannels(); ++ChannelIndex)
629             Обновляет Outputs.AudioOutputs[ChannelIndex]->GetData()[FadeAtIndex] операцией *= с CurrentFade
631           Операция — --FadeAtIndex
632           Записывает в CurrentFade значение FMath::Clamp(CurrentFade + FadeInc, 0.0f, 1.0f)
636     Иначе
638       Вызывает BulkOutput(EInputOrSilence::Silence)
641   Возвращает true
643 Возвращает false
```

<a id="sym-658932"></a>

## HarmonixMetasound::SimpleSamplerNode::METASOUND_REGISTER_NODE_AND_CONFIGURATION

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SimpleSamplerNode.cpp, строка 662 · prototype

```
HarmonixMetasound::SimpleSamplerNode::METASOUND_REGISTER_NODE_AND_CONFIGURATION(FSimpleSamplerNode,FHarmonixSimpleSamplerNodeConfiguration)
```

[Одноимённые определения макроса](macros.md#macro-1544)

<a id="sym-658933"></a>

## FHarmonixSimpleSamplerNodeConfiguration::OverrideDefaultInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SimpleSamplerNode.cpp, строка 665 · function

```
TInstancedStruct<FMetasoundFrontendClassInterface> FHarmonixSimpleSamplerNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

AST · строки 665–668

```
667 Возвращает TInstancedStruct<FMetasoundFrontendClassInterface>::Make(FMetasoundFrontendClassInterface::GenerateClassInterface(HarmonixMetasound::SimpleSamplerNode::GetVertexInterface(NumChannels)))
```

<a id="sym-658934"></a>

## FHarmonixSimpleSamplerNodeConfiguration::GetOperatorData

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/SimpleSamplerNode.cpp, строка 670 · function

```
TSharedPtr<const Metasound::IOperatorData> FHarmonixSimpleSamplerNodeConfiguration::GetOperatorData() const
```

AST · строки 670–673

```
672 Возвращает MakeShared<HarmonixMetasound::SimpleSamplerNode::FSimpleSamplerNodeOperatorData>(MaxCaptureSeconds)
```

<a id="sym-658935"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogStepSequencePlayer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-658936"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 35 · function

```
const Metasound::FNodeClassName & HarmonixMetasound::Nodes::StepSequencePlayer::GetClassName()
```

Границы Ctags · строки 35–44

```
37 Объявляет — static Metasound::FNodeClassName ClassName { HarmonixNodeNamespace, "StepSequencePlayer", "" };
43 Возвращает ClassName
```

<a id="sym-658937"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::GetCurrentMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 46 · function

```
int32 HarmonixMetasound::Nodes::StepSequencePlayer::GetCurrentMajorVersion()
```

AST · строки 46–49

```
48 Возвращает 0
```

<a id="sym-658938"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 62 · prototype

```
const FNodeClassMetadata & HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::GetNodeInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-658939"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 63 · prototype

```
const FVertexInterface & HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0659.md#sym-658968)

<a id="sym-658940"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 64 · prototype

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0659.md#sym-658969)

<a id="sym-658941"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::FStepSequencePlayerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 66 · prototype

```
HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::FStepSequencePlayerOperator(const FBuildOperatorParams & InParams,const FMidiStepSequenceAssetReadRef & InSequenceAsset,const FMusicTransportEventStreamReadRef & InTransport,const FMidiClockReadRef & InMidiClockSource,const FFloatReadRef & InSpeedMultiplier,const FFloatReadRef & InVelocityMultiplier,const FFloatReadRef & InMaxColumns,const FFloatReadRef & InAdditionalOctaves,const FFloatReadRef & InStepSizeQuarterNotes,const FFloatReadRef & InActivePage,const FBoolReadRef & InAutoPage,const FBoolReadRef & InAutoPagePlaysBlankPages,const FBoolReadRef & InLoop,const FBoolReadRef & InEnabled)
```

[Разбор связанной реализации](symbols-0659.md#sym-658970)

<a id="sym-658942"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 83 · prototype

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658972)

<a id="sym-658943"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 84 · prototype

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0659.md#sym-658973)

<a id="sym-658944"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 85 · prototype

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::Reset(const FResetParams & ResetParams)
```

[Разбор связанной реализации](symbols-0659.md#sym-658974)

<a id="sym-658945"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 86 · prototype

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::Execute()
```

[Разбор связанной реализации](symbols-0659.md#sym-658975)

<a id="sym-658946"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::Init

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 89 · prototype

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::Init()
```

[Разбор связанной реализации](symbols-0659.md#sym-658978)

<a id="sym-658947"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::InitSequenceTable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 90 · prototype

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::InitSequenceTable()
```

[Разбор связанной реализации](symbols-0659.md#sym-658980)

<a id="sym-658948"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::CheckForUpdatedSequenceTable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 128 · prototype

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::CheckForUpdatedSequenceTable()
```

[Разбор связанной реализации](symbols-0659.md#sym-658990)

<a id="sym-658949"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::ResizeCellStatesForTable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 129 · prototype

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::ResizeCellStatesForTable()
```

[Разбор связанной реализации](symbols-0659.md#sym-658991)

<a id="sym-658950"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::AllNotesOff

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 130 · prototype

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::AllNotesOff(int32 AtFrameIndex,int32 AbsMidiTick,bool ResetCellIndex)
```

[Разбор связанной реализации](symbols-0659.md#sym-658992)

<a id="sym-658951"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::CalculateAutoPageIndex

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 131 · prototype

```
int32 HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::CalculateAutoPageIndex(int32 CurTick,int32 TableTickLength,bool bRound) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658984)

<a id="sym-658952"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::CalculatePagesProgressed

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 132 · prototype

```
int32 HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::CalculatePagesProgressed(const int FromTick,const int ToTick,int32 TableTickLength,const bool bRound) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658983)

<a id="sym-658953"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::CalculatePageProperties

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 133 · prototype

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::CalculatePageProperties(const FStepSequencePage & Page,int32 MaxColumns,float StepSizeQuarterNotes,int32 & OutColumns,int32 & OutTicksPerCell,int32 & OutTableTickLength) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658985)

<a id="sym-658954"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::RebaseSequenceStartTickForLoop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 134 · prototype

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::RebaseSequenceStartTickForLoop(const int32 CurTick,const int32 TableTickLength)
```

[Разбор связанной реализации](symbols-0659.md#sym-658986)

<a id="sym-658955"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::EnsureCurrentPageIndexIsValid

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 135 · prototype

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::EnsureCurrentPageIndexIsValid()
```

[Разбор связанной реализации](symbols-0659.md#sym-658987)

<a id="sym-658956"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::IsPlaying

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 136 · prototype

```
bool HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::IsPlaying() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658988)

<a id="sym-658957"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::SeekToTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 140 · prototype

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::SeekToTick(int32 BlockFrameIndex,int32 Tick)
```

[Разбор связанной реализации](symbols-0659.md#sym-658981)

<a id="sym-658958"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::SeekThruTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 141 · prototype

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::SeekThruTick(int32 BlockFrameIndex,int32 Tick)
```

[Разбор связанной реализации](symbols-0659.md#sym-658982)

<a id="sym-658959"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::AdvanceThruTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 142 · prototype

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::AdvanceThruTick(int32 BlockFrameIndex,int32 Tick)
```

[Разбор связанной реализации](symbols-0659.md#sym-658989)

<a id="sym-658960"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 147 · function

```
HarmonixMetasound::Nodes::StepSequencePlayer::METASOUND_REGISTER_NODE(FStepSequencePlayerNode) const
```

Границы Ctags · строки 147–170

```
151 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = GetCurrentMajorVersion(); Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("StepSequencePlayerNode_DisplayName", "Step Sequence Player"); Info.Description = METASOUND_LOCTEXT("StepSequencePlayerNode_Description", "Plays a Step Sequence Asset."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
167 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
169 Возвращает Info
```

<a id="sym-658961"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::METASOUND_REGISTER_NODE::__anon4601b2f30102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 152 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::StepSequencePlayer::METASOUND_REGISTER_NODE::__anon4601b2f30102()
```

Лямбда AST · строки 152–165

```
151 Захват лямбды — []
153 Объявляет — FNodeClassMetadata Info;
154 Записывает в Info.ClassName значение GetClassName()
155 Записывает в Info.MajorVersion значение GetCurrentMajorVersion()
156 Записывает в Info.MinorVersion значение 1
157 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("StepSequencePlayerNode_DisplayName", "Step Sequence Player")
158 Записывает в Info.Description значение METASOUND_LOCTEXT("StepSequencePlayerNode_Description", "Plays a Step Sequence Asset.")
159 Записывает в Info.Author значение PluginAuthor
160 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
161 Записывает в Info.DefaultInterface значение GetVertexInterface()
162 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
164 Возвращает Info
```

<a id="sym-658962"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 182 · prototype

```
HarmonixMetasound::Nodes::StepSequencePlayer::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Transport,CommonPinNames::Inputs::Transport)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658963"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 183 · prototype

```
HarmonixMetasound::Nodes::StepSequencePlayer::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiClock,CommonPinNames::Inputs::MidiClock)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658964"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 184 · prototype

```
HarmonixMetasound::Nodes::StepSequencePlayer::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Speed,CommonPinNames::Inputs::Speed)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658965"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 185 · prototype

```
HarmonixMetasound::Nodes::StepSequencePlayer::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Loop,CommonPinNames::Inputs::Loop)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658966"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 186 · prototype

```
HarmonixMetasound::Nodes::StepSequencePlayer::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Enabled,CommonPinNames::Inputs::Enable)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658967"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 191 · prototype

```
HarmonixMetasound::Nodes::StepSequencePlayer::Outputs::DEFINE_METASOUND_PARAM_ALIAS(MidiStream,CommonPinNames::Outputs::MidiStream)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658968"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 194 · function

```
const FVertexInterface & HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::GetVertexInterface()
```

Границы Ctags · строки 194–218

```
197 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FMidiStepSequenceAsset>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::SequenceAsset)), TInputDataVertex<FMusicTransportEventStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Transport)), TInputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiClock)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Speed), 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::VelocityMultiplier), 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MaxColumns), 64.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::AdditionalOctaves), 0), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::StepSizeQuarterNotes), 0.25f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::ActivePage), 0), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::AutoPage), false), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::AutoPagePlaysBlankPages), true), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Loop), true), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enabled), true) ), FOutputVertexInterface( TOutputDataVertex<FMidiStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::MidiStream)) ) );
217 Возвращает Interface
```

<a id="sym-658969"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 220 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 220–240

```
222 Объявляет — const FStepSequencePlayerNode& PlayerNode = static_cast<const FStepSequencePlayerNode&>(InParams.Node);
224 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
226 Объявляет — FMidiStepSequenceAssetReadRef InSequenceAsset = InputData.GetOrCreateDefaultDataReadReference<FMidiStepSequenceAsset>(METASOUND_GET_PARAM_NAME(Inputs::SequenceAsset), InParams.OperatorSettings);
227 Объявляет — FMusicTransportEventStreamReadRef InTransport = InputData.GetOrCreateDefaultDataReadReference<FMusicTransportEventStream>(METASOUND_GET_PARAM_NAME(Inputs::Transport), InParams.OperatorSettings);
228 Объявляет — FFloatReadRef InSpeed = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(Inputs::Speed), InParams.OperatorSettings);
229 Объявляет — FFloatReadRef InVelocityMult = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(Inputs::VelocityMultiplier), InParams.OperatorSettings);
230 Объявляет — FMidiClockReadRef InMidiClock = InputData.GetOrCreateDefaultDataReadReference<FMidiClock>(METASOUND_GET_PARAM_NAME(Inputs::MidiClock), InParams.OperatorSettings);
231 Объявляет — FFloatReadRef InMaxColumns = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(Inputs::MaxColumns), InParams.OperatorSettings);
232 Объявляет — FFloatReadRef InAdditionalOctaves = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(Inputs::AdditionalOctaves), InParams.OperatorSettings);
233 Объявляет — FFloatReadRef InStepSize = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(Inputs::StepSizeQuarterNotes), InParams.OperatorSettings);
234 Объявляет — FFloatReadRef InActivePage = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(Inputs::ActivePage), InParams.OperatorSettings);
235 Объявляет — FBoolReadRef InAutoPage = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(Inputs::AutoPage), InParams.OperatorSettings);
236 Объявляет — FBoolReadRef InAutoPagePlaysBlankPages = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(Inputs::AutoPagePlaysBlankPages), InParams.OperatorSettings);
237 Объявляет — FBoolReadRef InLoop = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(Inputs::Loop), InParams.OperatorSettings);
238 Объявляет — FBoolReadRef InEnabled = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(Inputs::Enabled), InParams.OperatorSettings);
239 Возвращает MakeUnique<FStepSequencePlayerOperator>(InParams, InSequenceAsset, InTransport, InMidiClock, InSpeed, InVelocityMult, InMaxColumns, InAdditionalOctaves, InStepSize, InActivePage, InAutoPage, InAutoPagePlaysBlankPages, InLoop, InEnabled)
```

<a id="sym-658970"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::FStepSequencePlayerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 242 · function

```
HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::FStepSequencePlayerOperator(const FBuildOperatorParams & InParams,const FMidiStepSequenceAssetReadRef & InSequenceAsset,const FMusicTransportEventStreamReadRef & InTransport,const FMidiClockReadRef & InMidiClockSource,const FFloatReadRef & InSpeedMultiplier,const FFloatReadRef & InVelocityMultiplier,const FFloatReadRef & InMaxColumns,const FFloatReadRef & InAdditionalOctaves,const FFloatReadRef & InStepSizeQuarterNotes,const FFloatReadRef & InActivePage,const FBoolReadRef & InAutoPage,const FBoolReadRef & InAutoPagePlaysBlankPages,const FBoolReadRef & InLoop,const FBoolReadRef & InEnabled)
```

AST · строки 242–274

```
256 Инициализирует — : FMusicTransportControllable(EMusicPlayerTransportState::Prepared) , SequenceAssetInPin(InSequenceAsset) , TransportInPin(InTransport) , SpeedMultInPin(InSpeedMultiplier) , VelocityMultInPin(InVelocityMultiplier) , MidiClockInPin(InMidiClockSource) , MaxColumnsInPin(InMaxColumns) , AdditionalOctavesInPin(InAdditionalOctaves) , StepSizeQuarterNotesInPin(InStepSizeQuarterNotes) , ActivePageInPin(InActivePage) , AutoPageInPin(InAutoPage) , AutoPagePlaysBlankPagesInPin(InAutoPagePlaysBlankPages) , LoopInPin(InLoop) , EnabledInPin(InEnabled) , MidiOutPin(FMidiStreamWriteRef::CreateNew())
272 Вызывает Reset(InParams)
273 Вызывает Init()
```

<a id="sym-658971"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::~FStepSequencePlayerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 276 · function

```
HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::~FStepSequencePlayerOperator()
```

AST · строки 276–278

```
277 Пустое тело функции.
```

<a id="sym-658972"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 280 · function

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 280–297

```
282 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::SequenceAsset), SequenceAssetInPin)
283 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Transport), TransportInPin)
284 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::MidiClock), MidiClockInPin)
285 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Speed), SpeedMultInPin)
286 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::VelocityMultiplier), VelocityMultInPin)
287 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::MaxColumns), MaxColumnsInPin)
288 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::AdditionalOctaves), AdditionalOctavesInPin)
289 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::StepSizeQuarterNotes), StepSizeQuarterNotesInPin)
290 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::ActivePage), ActivePageInPin)
291 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::AutoPage), AutoPageInPin)
292 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::AutoPagePlaysBlankPages), AutoPagePlaysBlankPagesInPin)
293 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Loop), LoopInPin)
294 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Enabled), EnabledInPin)
296 Вызывает Init()
```

<a id="sym-658973"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 299 · function

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 299–303

```
301 Объявляет — using namespace CommonPinNames;
302 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::MidiStream), MidiOutPin)
```

<a id="sym-658974"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 305 · function

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::Reset(const FResetParams & ResetParams)
```

AST · строки 305–321

```
307 Записывает в BlockSize значение ResetParams.OperatorSettings.GetNumFramesPerBlock()
308 Записывает в CurrentBlockSpanStart значение 0
309 Записывает в CurrentPageIndex значение -1
310 Записывает в CurrentCellIndex значение -1
311 Записывает в ProcessedThruTick значение -1
312 Записывает в SequenceStartTick значение -1
313 Записывает в bAutoPage значение false
314 Записывает в bPreviousAutoPage значение false
315 Записывает в bAutoPagePlaysBlankPages значение false
316 Записывает в bLoop значение true
317 Записывает в bNeedsRebase значение false
318 Записывает в PlayState значение EStepSequencePlayerState::NotPlaying
319 Вызывает CurrentCellNotes.Reset()
320 Вызывает CurrentTransposedNotes.Reset()
```

<a id="sym-658975"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 323 · function

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::Execute()
```

AST · строки 323–424

```
325 Вызывает MidiOutPin->PrepareBlock()
327 Вызывает CheckForUpdatedSequenceTable()
331 Если (!SequenceTable)
333   Если (CurrentCellNotes.Num() > 0)
335     Вызывает AllNotesOff(0, MidiClockInPin->GetLastProcessedMidiTick(), true)
336     Вызывает CurrentCellNotes.Empty()
337     Вызывает CurrentTransposedNotes.Empty()
339   Завершает вызов без значения
344 Записывает в CurrentStepSkipIndex значение SequenceTable->StepSkipIndex
346 Объявляет — TransportSpanPostProcessor ClockEventHandler = [&](int32 StartFrameIndex, int32 EndFrameIndex, EMusicPlayerTransportState State) { using namespace MidiClockMessageTypes; switch (State) { case EMusicPlayerTransportState::Playing: case EMusicPlayerTransportState::Continuing: for (const FMidiClockEvent& Event : MidiClockInPin->GetMidiClockEventsInBlock()) { if (Event.BlockFrameIndex >= EndFrameIndex) { break; } if (Event.BlockFrameIndex >= StartFrameIndex) { if (const FAdvance* AsAdvance = Event.TryGet<FAdvance>()) { AdvanceThruTick(Event.BlockFrameIndex, AsAdvance->LastTickToProcess()); } else if (const FSeek* AsSeekTo = Event.TryGet<FSeek>()) { SeekToTick(Event.BlockFrameIndex, AsSeekTo->NewNextTick); } else if (const FLoop* AsLoop = Event.TryGet<FLoop>()) { SeekToTick(Event.BlockFrameIndex, AsLoop->FirstTickInLoop); } } } } };
380 Объявляет — TransportSpanProcessor TransportHandler = [&](int32 StartFrameIndex, int32 EndFrameIndex, EMusicPlayerTransportState CurrentState) { CurrentBlockSpanStart = StartFrameIndex; switch (CurrentState) { case EMusicPlayerTransportState::Invalid: case EMusicPlayerTransportState::Preparing: return EMusicPlayerTransportState::Prepared; case EMusicPlayerTransportState::Prepared: return CurrentState; case EMusicPlayerTransportState::Starting: return EMusicPlayerTransportState::Playing; case EMusicPlayerTransportState::Playing: return EMusicPlayerTransportState::Playing; case EMusicPlayerTransportState::Seeking: return GetTransportState(); case EMusicPlayerTransportState::Continuing: return EMusicPlayerTransportState::Playing; case EMusicPlayerTransportState::Pausing: return EMusicPlayerTransportState::Paused; case EMusicPlayerTransportState::Paused: return EMusicPlayerTransportState::Paused; case EMusicPlayerTransportState::Stopping: AllNotesOff(StartFrameIndex, MidiClockInPin->GetLastProcessedMidiTick(), true); return EMusicPlayerTransportState::Prepared; case EMusicPlayerTransportState::Killing: AllNotesOff(StartFrameIndex, MidiClockInPin->GetLastProcessedMidiTick(), true); return EMusicPlayerTransportState::Prepared; default: checkNoEntry(); return EMusicPlayerTransportState::Invalid; } };
423 Вызывает ExecuteTransportSpans(TransportInPin, BlockSize, TransportHandler, ClockEventHandler)
```

<a id="sym-658976"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::Execute::__anon4601b2f30202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 347 · function

```
HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::Execute::__anon4601b2f30202(int32 StartFrameIndex, int32 EndFrameIndex, EMusicPlayerTransportState State)
```

Лямбда AST · строки 347–378

```
346 Захват лямбды — [&]
348 Объявляет — using namespace MidiClockMessageTypes;
350 Выбор ветви — switch (State)
352   Ветка EMusicPlayerTransportState::Playing
353   Ветка EMusicPlayerTransportState::Continuing
354     Перебор — for (const FMidiClockEvent& Event : MidiClockInPin->GetMidiClockEventsInBlock())
356       Если (Event.BlockFrameIndex >= EndFrameIndex)
358         Выходит из ближайшего цикла или switch — break;
361       Если (Event.BlockFrameIndex >= StartFrameIndex)
363         Если (const FAdvance* AsAdvance = Event.TryGet<FAdvance>())
365           Вызывает AdvanceThruTick(Event.BlockFrameIndex, AsAdvance->LastTickToProcess())
367         Иначе
367           Если (const FSeek* AsSeekTo = Event.TryGet<FSeek>())
369             Вызывает SeekToTick(Event.BlockFrameIndex, AsSeekTo->NewNextTick)
371           Иначе
371             Если (const FLoop* AsLoop = Event.TryGet<FLoop>())
373               Вызывает SeekToTick(Event.BlockFrameIndex, AsLoop->FirstTickInLoop)
```

<a id="sym-658977"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::Execute::__anon4601b2f30302

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 381 · function

```
HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::Execute::__anon4601b2f30302(int32 StartFrameIndex, int32 EndFrameIndex, EMusicPlayerTransportState CurrentState)
```

Лямбда AST · строки 381–422

```
380 Захват лямбды — [&]
382 Записывает в CurrentBlockSpanStart значение StartFrameIndex
383 Выбор ветви — switch (CurrentState)
385   Ветка EMusicPlayerTransportState::Invalid
386   Ветка EMusicPlayerTransportState::Preparing
387     Возвращает EMusicPlayerTransportState::Prepared
389   Ветка EMusicPlayerTransportState::Prepared
390     Возвращает CurrentState
392   Ветка EMusicPlayerTransportState::Starting
393     Возвращает EMusicPlayerTransportState::Playing
395   Ветка EMusicPlayerTransportState::Playing
396     Возвращает EMusicPlayerTransportState::Playing
398   Ветка EMusicPlayerTransportState::Seeking
399     Возвращает GetTransportState()
401   Ветка EMusicPlayerTransportState::Continuing
402     Возвращает EMusicPlayerTransportState::Playing
404   Ветка EMusicPlayerTransportState::Pausing
405     Возвращает EMusicPlayerTransportState::Paused
407   Ветка EMusicPlayerTransportState::Paused
408     Возвращает EMusicPlayerTransportState::Paused
410   Ветка EMusicPlayerTransportState::Stopping
411     Вызывает AllNotesOff(StartFrameIndex, MidiClockInPin->GetLastProcessedMidiTick(), true)
412     Возвращает EMusicPlayerTransportState::Prepared
414   Ветка EMusicPlayerTransportState::Killing
415     Вызывает AllNotesOff(StartFrameIndex, MidiClockInPin->GetLastProcessedMidiTick(), true)
416     Возвращает EMusicPlayerTransportState::Prepared
418   Ветка default
419     Вызывает checkNoEntry()
420     Возвращает EMusicPlayerTransportState::Invalid
```

<a id="sym-658978"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::Init

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 426 · function

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::Init()
```

AST · строки 426–477

```
428 Вызывает MidiOutPin->SetClock(*MidiClockInPin)
429 Вызывает MidiOutPin->PrepareBlock()
431 Вызывает InitSequenceTable()
433 Объявляет — FTransportInitFn InitFn = [this](EMusicPlayerTransportState CurrentState) { CurrentBlockSpanStart = 0; switch (CurrentState) { case EMusicPlayerTransportState::Invalid: case EMusicPlayerTransportState::Preparing: return EMusicPlayerTransportState::Prepared; case EMusicPlayerTransportState::Prepared: return CurrentState; case EMusicPlayerTransportState::Starting: return EMusicPlayerTransportState::Playing; case EMusicPlayerTransportState::Playing: return EMusicPlayerTransportState::Playing; case EMusicPlayerTransportState::Seeking: return GetTransportState(); case EMusicPlayerTransportState::Continuing: return EMusicPlayerTransportState::Playing; case EMusicPlayerTransportState::Pausing: return EMusicPlayerTransportState::Paused; case EMusicPlayerTransportState::Paused: return EMusicPlayerTransportState::Paused; case EMusicPlayerTransportState::Stopping: AllNotesOff(0, MidiClockInPin->GetLastProcessedMidiTick(), true); return EMusicPlayerTransportState::Prepared; case EMusicPlayerTransportState::Killing: AllNotesOff(0, MidiClockInPin->GetLastProcessedMidiTick(), true); return EMusicPlayerTransportState::Prepared; default: checkNoEntry(); return EMusicPlayerTransportState::Invalid; } };
476 Вызывает FMusicTransportControllable::Init(*TransportInPin, MoveTemp(InitFn))
```

<a id="sym-658979"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::Init::__anon4601b2f30402

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 434 · function

```
HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::Init::__anon4601b2f30402(EMusicPlayerTransportState CurrentState)
```

Лямбда AST · строки 434–475

```
433 Захват лямбды — [this]
435 Записывает в CurrentBlockSpanStart значение 0
436 Выбор ветви — switch (CurrentState)
438   Ветка EMusicPlayerTransportState::Invalid
439   Ветка EMusicPlayerTransportState::Preparing
440     Возвращает EMusicPlayerTransportState::Prepared
442   Ветка EMusicPlayerTransportState::Prepared
443     Возвращает CurrentState
445   Ветка EMusicPlayerTransportState::Starting
446     Возвращает EMusicPlayerTransportState::Playing
448   Ветка EMusicPlayerTransportState::Playing
449     Возвращает EMusicPlayerTransportState::Playing
451   Ветка EMusicPlayerTransportState::Seeking
452     Возвращает GetTransportState()
454   Ветка EMusicPlayerTransportState::Continuing
455     Возвращает EMusicPlayerTransportState::Playing
457   Ветка EMusicPlayerTransportState::Pausing
458     Возвращает EMusicPlayerTransportState::Paused
460   Ветка EMusicPlayerTransportState::Paused
461     Возвращает EMusicPlayerTransportState::Paused
463   Ветка EMusicPlayerTransportState::Stopping
464     Вызывает AllNotesOff(0, MidiClockInPin->GetLastProcessedMidiTick(), true)
465     Возвращает EMusicPlayerTransportState::Prepared
467   Ветка EMusicPlayerTransportState::Killing
468     Вызывает AllNotesOff(0, MidiClockInPin->GetLastProcessedMidiTick(), true)
469     Возвращает EMusicPlayerTransportState::Prepared
471   Ветка default
472     Вызывает checkNoEntry()
473     Возвращает EMusicPlayerTransportState::Invalid
```

<a id="sym-658980"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::InitSequenceTable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 479 · function

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::InitSequenceTable()
```

AST · строки 479–494

```
481 Записывает в SequenceTable значение SequenceAssetInPin->GetRenderable()
482 Если (SequenceTable)
484   Вызывает ResizeCellStatesForTable()
485   Вызывает UE_LOGF(LogStepSequencePlayer, Verbose, "Got a Sequence: %d pages, %d rows, %d columns", SequenceTable->Pages.Num(), SequenceTable->Pages.IsEmpty() ? 0 : SequenceTable->Pages[0].Rows.Num(), SequenceTable->Pages.IsEmpty() || SequenceTable->Pages[0].Rows.IsEmpty() ? 0 : SequenceTable->Pages[0].Rows[0].Cells.Num())
490 Иначе
492   Вызывает UE_LOGF(LogStepSequencePlayer, Verbose, "No Sequence Provided!")
```

<a id="sym-658981"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::SeekToTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 496 · function

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::SeekToTick(int32 BlockFrameIndex,int32 Tick)
```

Передаёт управление SeekThruTick с аргументами BlockFrameIndex, Tick-1. Сам вызов записан как отдельная инструкция.

AST · строки 496–499

```
498 Вызывает SeekThruTick(BlockFrameIndex, Tick-1)
```

<a id="sym-658982"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::SeekThruTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 501 · function

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::SeekThruTick(int32 BlockFrameIndex,int32 Tick)
```

AST · строки 501–506

```
503 Записывает в ProcessedThruTick значение FMath::Max(-1, Tick)
504 Записывает в bNeedsRebase значение true
505 Вызывает AllNotesOff(BlockFrameIndex, Tick, true)
```

<a id="sym-658983"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::CalculatePagesProgressed

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 508 · function

```
int32 HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::CalculatePagesProgressed(const int FromTick,const int ToTick,int32 TableTickLength,const bool bRound) const
```

AST · строки 508–512

```
510 Объявляет — const float PagesProgressed = (static_cast<float>(ToTick - FromTick) / static_cast<float>(TableTickLength));
511 Возвращает bRound ? FMath::RoundToInt32(PagesProgressed) : FMath::FloorToInt32(PagesProgressed)
```

<a id="sym-658984"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::CalculateAutoPageIndex

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 514 · function

```
int32 HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::CalculateAutoPageIndex(int32 CurTick,int32 TableTickLength,bool bRound) const
```

AST · строки 514–527

```
516 Объявляет — const int32 PagesProgressed = CalculatePagesProgressed(SequenceStartTick, CurTick, TableTickLength, bRound);
517 Объявляет — int32 TargetPageIndex = SequenceTable->CalculateAutoPageIndex(PagesProgressed, bAutoPagePlaysBlankPages, bLoop);
519 Если (TargetPageIndex != INDEX_NONE && !SequenceTable->Pages.IsValidIndex(TargetPageIndex))
521   Записывает в TargetPageIndex значение 0
525 Операция — ++TargetPageIndex
526 Возвращает TargetPageIndex
```

<a id="sym-658985"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::CalculatePageProperties

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 529 · function

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::CalculatePageProperties(const FStepSequencePage & Page,int32 MaxColumns,float StepSizeQuarterNotes,int32 & OutColumns,int32 & OutTicksPerCell,int32 & OutTableTickLength) const
```

AST · строки 529–546

```
531 Записывает в OutColumns значение FMath::Min(Page.Rows[0].Cells.Num(), (MaxColumns < 1 ? 1 : MaxColumns))
533 Объявляет — int32 LengthColumns = OutColumns;
537 Если (CurrentStepSkipIndex > 0)
539   Обновляет LengthColumns операцией -= с LengthColumns / CurrentStepSkipIndex
540   Записывает в LengthColumns значение FMath::Max(LengthColumns, 1)
544 Записывает в OutTicksPerCell значение FMath::Max(StepSizeQuarterNotes, 0.0416666f) * Midi::Constants::GTicksPerQuarterNote
545 Записывает в OutTableTickLength значение OutTicksPerCell * LengthColumns
```

<a id="sym-658986"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::RebaseSequenceStartTickForLoop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 548 · function

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::RebaseSequenceStartTickForLoop(const int32 CurTick,const int32 TableTickLength)
```

AST · строки 548–566

```
550 Если (CurTick == INDEX_NONE)
552   Записывает в SequenceStartTick значение 0
553   Записывает в CurrentPageIndex значение -1
554   Записывает в bNeedsRebase значение false
555   Завершает вызов без значения
558 Объявляет — const int32 PagesProgressed = CalculatePagesProgressed(0, CurTick, TableTickLength, false);
559 Объявляет — const int32 TickInPage = TableTickLength == 0 ? 0 : CurTick % TableTickLength;
560 Объявляет — const int32 NumValidPages = bAutoPage ? SequenceTable->CalculateNumValidPages(bAutoPagePlaysBlankPages) : 1;
561 Объявляет — const int32 PagesSinceStart = NumValidPages == 0 ? 0 : PagesProgressed % NumValidPages;
563 Записывает в SequenceStartTick значение CurTick - (PagesSinceStart * TableTickLength) - TickInPage
564 Записывает в CurrentPageIndex значение CalculateAutoPageIndex(CurTick, TableTickLength, false)
565 Записывает в bNeedsRebase значение false
```

<a id="sym-658987"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::EnsureCurrentPageIndexIsValid

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 568 · function

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::EnsureCurrentPageIndexIsValid()
```

AST · строки 568–585

```
570 Если (bAutoPage)
573   Записывает в CurrentPageIndex значение FMath::Abs(CurrentPageIndex)
574   Если (CurrentPageIndex == 0)
578     Записывает в CurrentPageIndex значение SequenceTable->GetFirstValidPage(bAutoPagePlaysBlankPages) + 1
581 Иначе
583   Записывает в CurrentPageIndex значение FMath::Clamp((int32)*ActivePageInPin, 1, SequenceTable->Pages.Num())
```

<a id="sym-658988"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::IsPlaying

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 587 · function

```
bool HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::IsPlaying() const
```

AST · строки 587–590

```
589 Возвращает PlayState == EStepSequencePlayerState::PlayingLooping || PlayState == EStepSequencePlayerState::PlayingOneShot
```

<a id="sym-658989"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::AdvanceThruTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 592 · function

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::AdvanceThruTick(int32 BlockFrameIndex,int32 Tick)
```

AST · строки 592–863

```
594 Если (!SequenceTable || SequenceTable->Pages.IsEmpty())
596   Завершает вызов без значения
600 Объявляет — const int32 CurrentMaxColumns = *MaxColumnsInPin;
601 Объявляет — const int32 AdditionalOctaveNotes = (int32)*AdditionalOctavesInPin * 12;
602 Объявляет — const float CurrentStepSizeQuarterNotes = *StepSizeQuarterNotesInPin;
603 Объявляет — const float CurrentVelocityMultiplierValue = *VelocityMultInPin;
605 Если (CurrentMaxColumns < 1)
608   Завершает вызов без значения
611 Если (!bAutoPage && *AutoPageInPin)
613   Записывает в bNeedsRebase значение true
616 Записывает в bAutoPage значение *AutoPageInPin
617 Записывает в bAutoPagePlaysBlankPages значение *AutoPagePlaysBlankPagesInPin
619 Вызывает EnsureCurrentPageIndexIsValid()
620 Если (!SequenceTable->Pages.IsValidIndex(CurrentPageIndex - 1))
623   Завершает вызов без значения
625 Объявляет — FStepSequencePage* CurrentPage = &(SequenceTable->Pages[CurrentPageIndex - 1]);
628 Объявляет — int32 Columns;
629 Объявляет — int32 TicksPerCell;
630 Объявляет — int32 TableTickLength;
631 Вызывает CalculatePageProperties(*CurrentPage, CurrentMaxColumns, CurrentStepSizeQuarterNotes, Columns, TicksPerCell, TableTickLength)
633 Объявляет — EStepSequencePlayerState LastPlayState = PlayState;
636 Если (*EnabledInPin && PlayState == EStepSequencePlayerState::NotPlaying)
638   Записывает в PlayState значение bLoop ? EStepSequencePlayerState::PlayingLooping : EStepSequencePlayerState::PlayingOneShot
641 Иначе
641   Если (!*EnabledInPin && PlayState != EStepSequencePlayerState::NotPlaying)
643     Записывает в PlayState значение EStepSequencePlayerState::NotPlaying
647 Если (*LoopInPin != bLoop)
649   Записывает в bLoop значение *LoopInPin
651   Если (!bLoop && PlayState == EStepSequencePlayerState::PlayingLooping)
653     Записывает в PlayState значение EStepSequencePlayerState::PlayingOneShot
655   Иначе
655     Если (bLoop && (PlayState == EStepSequencePlayerState::PlayingLooping || PlayState == EStepSequencePlayerState::Finished))
657       Записывает в PlayState значение EStepSequencePlayerState::PlayingLooping
661 Если (LastPlayState != PlayState)
663   Выбор ветви — switch (PlayState)
665     Ветка EStepSequencePlayerState::PlayingLooping
668       Записывает в bNeedsRebase значение true
669       Выходит из ближайшего цикла или switch — break;
671     Ветка EStepSequencePlayerState::PlayingOneShot
673       Объявляет — int32 TickInCell = (ProcessedThruTick % TicksPerCell);
678       Если (TickInCell < TicksPerCell / 16)
680         Обновляет ProcessedThruTick операцией -= с TickInCell
681         Записывает в TickInCell значение 0
685       Записывает в SequenceStartTick значение ProcessedThruTick + (TickInCell > 0 ? TicksPerCell - TickInCell : 0)
686       Если (bAutoPage)
689         Записывает в CurrentPageIndex значение SequenceTable->GetFirstValidPage(bAutoPagePlaysBlankPages) + 1
691       Выходит из ближайшего цикла или switch — break;
693     Ветка EStepSequencePlayerState::Finished
694     Ветка EStepSequencePlayerState::NotPlaying
695     Ветка default
700       Вызывает AllNotesOff(BlockFrameIndex, Tick, true)
701       Выходит из ближайшего цикла или switch — break;
706 Если (bNeedsRebase)
708   Если (PlayState == EStepSequencePlayerState::PlayingLooping)
710     Вызывает RebaseSequenceStartTickForLoop(ProcessedThruTick, TableTickLength)
712     Вызывает EnsureCurrentPageIndexIsValid()
713     Если (!SequenceTable->Pages.IsValidIndex(CurrentPageIndex - 1))
716       Завершает вызов без значения
718     Записывает в CurrentPage значение &(SequenceTable->Pages[CurrentPageIndex - 1])
722   Иначе
724     Записывает в bNeedsRebase значение false
728 Записывает в ProcessedThruTick значение FMath::Max(-1, ProcessedThruTick)
730 Цикл с условием — while (ProcessedThruTick < Tick)
732   Операция — ProcessedThruTick++
734   Если (!IsPlaying() || ProcessedThruTick < SequenceStartTick)
737     Переходит к следующей итерации — continue;
740   Объявляет — int32 EffectiveTickForLoopPosition = ProcessedThruTick;
742   Если (!bLoop)
745     Обновляет EffectiveTickForLoopPosition операцией -= с SequenceStartTick
747     Если ((bAutoPage && CurrentPageIndex == 0) || (!bAutoPage && EffectiveTickForLoopPosition >= TableTickLength))
749       Записывает в PlayState значение EStepSequencePlayerState::Finished
750       Переходит к следующей итерации — continue;
754   Объявляет — const int32 TickInTable = (TableTickLength == 0) ? 0 : EffectiveTickForLoopPosition % TableTickLength;
755   Объявляет — int32 CellInRow = TickInTable / TicksPerCell;
756   Объявляет — const int32 TickInCell = TickInTable - (CellInRow * TicksPerCell);
757   Объявляет — int32 SkippedIndex = CurrentStepSkipIndex - 1;
758   Объявляет — const bool bFirstTickInCell = (TickInTable % TicksPerCell) == 0;
760   Если (CurrentStepSkipIndex >= 2)
763     Обновляет CellInRow операцией += с CellInRow / SkippedIndex
766   Если (TickInCell >= TicksPerCell - 1)
768     Объявляет — int32 NextCellInRow = (CellInRow + 1) % Columns;
770     Если (CurrentStepSkipIndex >= 2 && NextCellInRow % SkippedIndex == 0)
773       Записывает в NextCellInRow значение (NextCellInRow + 1) % Columns
776     Если (bAutoPage && (NextCellInRow == 0 || bAutoPage != bPreviousAutoPage))
778       Записывает в CurrentPageIndex значение CalculateAutoPageIndex(ProcessedThruTick, TableTickLength, true)
780       Если (CurrentPageIndex == 0)
783         Записывает в PlayState значение EStepSequencePlayerState::Finished
784         Переходит к следующей итерации — continue;
786       Иначе
786         Если (!SequenceTable->Pages.IsValidIndex(CurrentPageIndex - 1))
789           Завершает вызов без значения
792       Записывает в CurrentPage значение &(SequenceTable->Pages[CurrentPageIndex - 1])
793       Вызывает CalculatePageProperties(*CurrentPage, CurrentMaxColumns, CurrentStepSizeQuarterNotes, Columns, TicksPerCell, TableTickLength)
795     Записывает в bPreviousAutoPage значение bAutoPage
797     Цикл — for (int32 NoteIdx = 0; NoteIdx < CurrentPage->Rows.Num(); ++NoteIdx)
799       Если (CurrentCellNotes[NoteIdx])
806         Если (!CurrentPage->Rows[NoteIdx].Cells[NextCellInRow].bEnabled && CurrentPage->Rows[NoteIdx].Cells[NextCellInRow].bContinuation)
808           Переходит к следующей итерации — continue;
812         Объявляет — FMidiStreamEvent MidiEvent(CurrentCellNotes[NoteIdx].GetGeneratorId(), FMidiMsg::CreateNoteOff(MidiChannel, NoteIdx));
813         Записывает в MidiEvent.MidiMessage.Data1 значение CurrentTransposedNotes[NoteIdx]
814         Записывает в MidiEvent.BlockSampleFrameIndex значение BlockFrameIndex
815         Записывает в MidiEvent.AuthoredMidiTick значение ProcessedThruTick
816         Записывает в MidiEvent.CurrentMidiTick значение ProcessedThruTick
817         Записывает в MidiEvent.TrackIndex значение 1
818         Вызывает MidiOutPin->AddNoteOffEventOrCancelPendingNoteOn(MidiEvent)
819         Вызывает UE_LOGF(LogStepSequencePlayer, Verbose, "0x%x Note-Off %d at %d", (uint32)(size_t)this, SequenceTable->Notes[NoteIdx].NoteNumber + AdditionalOctaveNotes, BlockFrameIndex)
820         Записывает в CurrentCellNotes[NoteIdx] значение FMidiVoiceId::None()
821         Записывает в CurrentTransposedNotes[NoteIdx] значение 0u
826   Если (CellInRow != CurrentCellIndex || (CurrentMaxColumns == 1 && bFirstTickInCell))
828     Цикл — for (int32 NoteIdx = 0; NoteIdx < CurrentPage->Rows.Num(); ++NoteIdx)
830       Если (CurrentPage->Rows[NoteIdx].bRowEnabled && CurrentPage->Rows[NoteIdx].Cells[CellInRow].bEnabled)
832         Если (!CurrentCellNotes[NoteIdx])
836           Объявляет — FMidiStreamEvent MidiEvent(this, FMidiMsg::CreateNoteOn(MidiChannel, NoteIdx, SequenceTable->Notes[NoteIdx].Velocity));
838           Объявляет — int32 OriginalNote = SequenceTable->Notes[NoteIdx].NoteNumber;
839           Объявляет — int32 TransposedNote = FMath::Clamp(OriginalNote + AdditionalOctaveNotes, 0, 127);
840           Записывает в MidiEvent.MidiMessage.Data1 значение TransposedNote
841           Объявляет — float NoteOnVelocity = FMath::Clamp(static_cast<float>(SequenceTable->Notes[NoteIdx].Velocity) * CurrentVelocityMultiplierValue, 0.0f, 127.0f);
842           Вызывает MidiEvent.MidiMessage.SetNoteOnVelocity(static_cast<uint8>(NoteOnVelocity))
843           Записывает в MidiEvent.BlockSampleFrameIndex значение BlockFrameIndex
844           Записывает в MidiEvent.AuthoredMidiTick значение ProcessedThruTick
845           Записывает в MidiEvent.CurrentMidiTick значение ProcessedThruTick
846           Записывает в MidiEvent.TrackIndex значение 1
847           Вызывает MidiOutPin->AddMidiEvent(MidiEvent)
848           Вызывает UE_LOGF(LogStepSequencePlayer, Verbose, "0x%x Note-On %d at %d", (uint32)(size_t)this, SequenceTable->Notes[NoteIdx].NoteNumber + AdditionalOctaveNotes, BlockFrameIndex)
849           Записывает в CurrentCellNotes[NoteIdx] значение MidiEvent.GetVoiceId()
850           Записывает в CurrentTransposedNotes[NoteIdx] значение TransposedNote
854     Записывает в CurrentCellIndex значение CellInRow
858 Если (PlayState == EStepSequencePlayerState::Finished && LastPlayState != PlayState)
861   Вызывает AllNotesOff(BlockFrameIndex, Tick, true)
```

<a id="sym-658990"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::CheckForUpdatedSequenceTable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 865 · function

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::CheckForUpdatedSequenceTable()
```

AST · строки 865–887

```
867 Объявляет — FStepSequenceTableProxy::NodePtr Tester = SequenceAssetInPin->GetRenderable();
868 Если (Tester != SequenceTable)
870   Вызывает InitSequenceTable()
871   Завершает вызов без значения
874 Если (SequenceTable)
876   Объявляет — TRefCountedAudioRenderableWithQueuedChanges<FStepSequenceTable>* Table = SequenceTable;
877   Если (Table->HasUpdate())
879     Записывает в SequenceTable значение Table->GetUpdate()
880     Вызывает ResizeCellStatesForTable()
881     Вызывает UE_LOGF(LogStepSequencePlayer, Verbose, "Got a NEW Sequence: %d pages, %d rows, %d columns", SequenceTable->Pages.Num(), SequenceTable->Pages.IsEmpty() ? 0 : SequenceTable->Pages[0].Rows.Num(), SequenceTable->Pages.IsEmpty() || SequenceTable->Pages[0].Rows.IsEmpty() ? 0 : SequenceTable->Pages[0].Rows[0].Cells.Num())
```

<a id="sym-658991"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::ResizeCellStatesForTable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 889 · function

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::ResizeCellStatesForTable()
```

AST · строки 889–923

```
891 Если (!SequenceTable || SequenceTable->Notes.Num() == 0)
893   Завершает вызов без значения
896 Если (SequenceTable->Notes.Num() < CurrentCellNotes.Num())
899   Цикл — for (int32 NoteIdx = SequenceTable->Notes.Num(); NoteIdx < CurrentCellNotes.Num(); ++NoteIdx)
901     Если (CurrentCellNotes[NoteIdx])
903       Объявляет — FMidiStreamEvent MidiEvent(CurrentCellNotes[NoteIdx].GetGeneratorId(), FMidiMsg::CreateNoteOff(MidiChannel, NoteIdx));
904       Записывает в MidiEvent.BlockSampleFrameIndex значение CurrentBlockSpanStart
905       Записывает в MidiEvent.AuthoredMidiTick значение 0
906       Записывает в MidiEvent.CurrentMidiTick значение 0
907       Записывает в MidiEvent.TrackIndex значение 1
908       Вызывает UE_LOGF(LogStepSequencePlayer, Verbose, "0x%x Note-Off %d (during resize)", (uint32)(size_t)this, NoteIdx)
909       Вызывает MidiOutPin->AddMidiEvent(MidiEvent)
912   Вызывает CurrentCellNotes.SetNum(SequenceTable->Notes.Num())
913   Вызывает CurrentTransposedNotes.SetNum(SequenceTable->Notes.Num())
915 Иначе
917   Цикл с условием — while (CurrentCellNotes.Num() < SequenceTable->Notes.Num())
919     Вызывает CurrentCellNotes.Add(FMidiVoiceId())
920     Вызывает CurrentTransposedNotes.Add(0u)
```

<a id="sym-658992"></a>

## HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::AllNotesOff

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StepSequencePlayerNode.cpp, строка 925 · function

```
void HarmonixMetasound::Nodes::StepSequencePlayer::FStepSequencePlayerOperator::AllNotesOff(int32 AtFrameIndex,int32 AbsMidiTick,bool ResetCellIndex)
```

AST · строки 925–946

```
927 Цикл — for (int NoteIdx = 0; NoteIdx < CurrentCellNotes.Num(); ++NoteIdx)
929   Если (CurrentCellNotes[NoteIdx])
931     Объявляет — FMidiStreamEvent MidiEvent(CurrentCellNotes[NoteIdx].GetGeneratorId(), FMidiMsg::CreateNoteOff(MidiChannel, NoteIdx));
932     Записывает в MidiEvent.BlockSampleFrameIndex значение AtFrameIndex
933     Записывает в MidiEvent.AuthoredMidiTick значение AbsMidiTick
934     Записывает в MidiEvent.CurrentMidiTick значение AbsMidiTick
935     Записывает в MidiEvent.TrackIndex значение 1
936     Вызывает MidiOutPin->AddMidiEvent(MidiEvent)
937     Вызывает UE_LOGF(LogStepSequencePlayer, Verbose, "0x%x Note-Off %d (during all notes off)", (uint32)(size_t)this, NoteIdx)
938     Записывает в CurrentCellNotes[NoteIdx] значение FMidiVoiceId::None()
939     Записывает в CurrentTransposedNotes[NoteIdx] значение 0u
942 Если (ResetCellIndex)
944   Записывает в CurrentCellIndex значение -1
```

<a id="sym-658993"></a>

## HarmonixMetasound::StutterControllerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterControllerNode.cpp, строка 25 · prototype

```
HarmonixMetasound::StutterControllerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiClock,CommonPinNames::Inputs::MidiClock)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-658994"></a>

## HarmonixMetasound::StutterControllerNode::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterControllerNode.cpp, строка 44 · function

```
FVertexInterface HarmonixMetasound::StutterControllerNode::GetVertexInterface()
```

AST · строки 44–69

```
46 Объявляет — FInputVertexInterface InputInterface;
47 Объявляет — FOutputVertexInterface OutputInterface;
49 Вызывает InputInterface.Add(TInputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiClock)))
50 Вызывает InputInterface.Add(TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Start)))
51 Вызывает InputInterface.Add(TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Stop)))
52 Вызывает InputInterface.Add(TInputDataVertex<FEnumMidiClockSubdivisionQuantizationType>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::CaptureDuration)))
53 Вызывает InputInterface.Add(TInputDataVertex<FEnumMidiClockSubdivisionQuantizationType>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Spacing)))
54 Вызывает InputInterface.Add(TInputDataVertex<FEnumMidiClockSubdivisionQuantizationType>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::AudibleDuration)))
55 Вызывает InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Reverse)))
57 Вызывает OutputInterface.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::Capture)))
58 Вызывает OutputInterface.Add(TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::CaptureDuration)))
59 Вызывает OutputInterface.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::Play)))
60 Вызывает OutputInterface.Add(TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::PlayDuration)))
61 Вызывает OutputInterface.Add(TOutputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::Reverse)))
62 Вызывает OutputInterface.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::Reset)))
64 Возвращает FVertexInterface { MoveTemp(InputInterface), MoveTemp(OutputInterface) }
```

<a id="sym-658995"></a>

## HarmonixMetasound::StutterControllerNode::FStutterControllerOperator::FStutterControllerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterControllerNode.cpp, строка 95 · function

```
HarmonixMetasound::StutterControllerNode::FStutterControllerOperator::FStutterControllerOperator(const FBuildOperatorParams & Params,FInputs && Inputs,FOutputs && Outputs)
```

AST · строки 95–100

```
96 Инициализирует — : Inputs(MoveTemp(Inputs)) , Outputs(MoveTemp(Outputs))
99 Вызывает Reset(Params)
```

<a id="sym-658996"></a>

## HarmonixMetasound::StutterControllerNode::FStutterControllerOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterControllerNode.cpp, строка 102 · function

```
const FNodeClassMetadata & HarmonixMetasound::StutterControllerNode::FStutterControllerOperator::GetNodeInfo()
```

Границы Ctags · строки 102–122

```
104 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info = FNodeClassMetadata::GetEmpty(); Info.ClassName = { HarmonixNodeNamespace, TEXT("StutterController"), TEXT("") }; Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("StutterController_DisplayName", "Stutter Controller"); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix }; Info.Description = METASOUND_LOCTEXT("StutterController_Description", "Generate triggers based on the given settings and uses it to control a Simple Sampler node to create a stutter edit effect."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); return Info; };
119 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
121 Возвращает Info
```

<a id="sym-658997"></a>

## HarmonixMetasound::StutterControllerNode::FStutterControllerOperator::GetNodeInfo::__anona78f66300102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterControllerNode.cpp, строка 105 · function

```
FNodeClassMetadata HarmonixMetasound::StutterControllerNode::FStutterControllerOperator::GetNodeInfo::__anona78f66300102()
```

Лямбда AST · строки 105–117

```
104 Захват лямбды — []
106 Объявляет — FNodeClassMetadata Info = FNodeClassMetadata::GetEmpty();
107 Записывает в Info.ClassName значение { HarmonixNodeNamespace, TEXT("StutterController"), TEXT("") }
108 Записывает в Info.MajorVersion значение 0
109 Записывает в Info.MinorVersion значение 1
110 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("StutterController_DisplayName", "Stutter Controller")
111 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix }
112 Записывает в Info.Description значение METASOUND_LOCTEXT("StutterController_Description", "Generate triggers based on the given settings and uses it to control a Simple Sampler node to create a stutter edit effect.")
113 Записывает в Info.Author значение PluginAuthor
114 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
115 Записывает в Info.DefaultInterface значение GetVertexInterface()
116 Возвращает Info
```

<a id="sym-658998"></a>

## HarmonixMetasound::StutterControllerNode::FStutterControllerOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterControllerNode.cpp, строка 124 · function

```
TUniquePtr<IOperator> HarmonixMetasound::StutterControllerNode::FStutterControllerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 124–152

```
126 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
128 Объявляет — FInputs Inputs { InputData.GetOrCreateDefaultDataReadReference<FMidiClock>(Inputs::MidiClockName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FTrigger>(Inputs::StartName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FTrigger>(Inputs::StopName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FEnumMidiClockSubdivisionQuantizationType>(Inputs::CaptureDurationName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FEnumMidiClockSubdivisionQuantizationType>(Inputs::SpacingName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FEnumMidiClockSubdivisionQuantizationType>(Inputs::AudibleDurationName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<bool>(Inputs::ReverseName, InParams.OperatorSettings) };
138 Объявляет — FOutputs Outputs { FTriggerWriteRef::CreateNew(InParams.OperatorSettings), FFloatWriteRef::CreateNew(), FTriggerWriteRef::CreateNew(InParams.OperatorSettings), FFloatWriteRef::CreateNew(), FBoolWriteRef::CreateNew(), FTriggerWriteRef::CreateNew(InParams.OperatorSettings), };
147 Возвращает MakeUnique<FStutterControllerOperator>( InParams, MoveTemp(Inputs), MoveTemp(Outputs) )
```

<a id="sym-658999"></a>

## HarmonixMetasound::StutterControllerNode::FStutterControllerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterControllerNode.cpp, строка 154 · function

```
void HarmonixMetasound::StutterControllerNode::FStutterControllerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 154–163

```
156 Вызывает InVertexData.BindReadVertex(Inputs::MidiClockName, Inputs.MidiClock)
157 Вызывает InVertexData.BindReadVertex(Inputs::StartName, Inputs.Start)
158 Вызывает InVertexData.BindReadVertex(Inputs::StopName, Inputs.Stop)
159 Вызывает InVertexData.BindReadVertex(Inputs::CaptureDurationName, Inputs.CaptureDuration)
160 Вызывает InVertexData.BindReadVertex(Inputs::SpacingName, Inputs.Spacing)
161 Вызывает InVertexData.BindReadVertex(Inputs::AudibleDurationName, Inputs.AudibleDuration)
162 Вызывает InVertexData.BindReadVertex(Inputs::ReverseName, Inputs.Reverse)
```

<a id="sym-659000"></a>

## HarmonixMetasound::StutterControllerNode::FStutterControllerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterControllerNode.cpp, строка 165 · function

```
void HarmonixMetasound::StutterControllerNode::FStutterControllerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 165–173

```
167 Вызывает InVertexData.BindReadVertex(Outputs::CaptureName, Outputs.Capture)
168 Вызывает InVertexData.BindReadVertex(Outputs::CaptureDurationName, Outputs.CaptureDuration)
169 Вызывает InVertexData.BindReadVertex(Outputs::PlayName, Outputs.Play)
170 Вызывает InVertexData.BindReadVertex(Outputs::PlayDurationName, Outputs.PlayDuration)
171 Вызывает InVertexData.BindReadVertex(Outputs::ReverseName, Outputs.Reverse)
172 Вызывает InVertexData.BindReadVertex(Outputs::ResetName, Outputs.Reset)
```

