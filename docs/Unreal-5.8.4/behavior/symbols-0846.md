# Записи 845001–846000

[По модулям](README.md) · [Предыдущий том](symbols-0845.md) · [Следующий том](symbols-0847.md)

<a id="sym-845001"></a>

## AAvaSequencePlaybackActor::ContinueSequencesByTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 210 · function

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::ContinueSequencesByTag(const FAvaTagHandle & InTagHandle,bool bInExactMatch)
```

AST · строки 210–224

```
212 Объявляет — TArray<UAvaSequencePlayer*> SequencePlayers;
214 Объявляет — const TArray<UAvaSequence*> SequencesToContinue = GetSequencesByTag(InTagHandle, bInExactMatch);
215 Перебор — for (UAvaSequence* Sequence : SequencesToContinue)
217   Если (UAvaSequencePlayer* Player = ContinueSequence(Sequence))
219     Вызывает SequencePlayers.Add(Player)
223 Возвращает SequencePlayers
```

<a id="sym-845002"></a>

## AAvaSequencePlaybackActor::PauseSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 226 · function

```
void AAvaSequencePlaybackActor::PauseSequence(UAvaSequence * InSequence)
```

AST · строки 226–232

```
228 Если (UAvaSequencePlayer* const Player = GetSequencePlayer(InSequence))
230   Вызывает Player->Pause()
```

<a id="sym-845003"></a>

## AAvaSequencePlaybackActor::PauseSequencesByLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 234 · function

```
void AAvaSequencePlaybackActor::PauseSequencesByLabel(FName InSequenceLabel)
```

Передаёт управление PauseSequencesByLabels с аргументами { InSequenceLabel }. Сам вызов записан как отдельная инструкция.

AST · строки 234–237

```
236 Вызывает PauseSequencesByLabels({ InSequenceLabel })
```

<a id="sym-845004"></a>

## AAvaSequencePlaybackActor::PauseSequencesByLabels

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 239 · function

```
void AAvaSequencePlaybackActor::PauseSequencesByLabels(const TArray<FName> & InSequenceLabels)
```

AST · строки 239–246

```
241 Объявляет — const TArray<UAvaSequencePlayer*> SequencePlayers = GetSequencePlayersByLabels(InSequenceLabels);
242 Перебор — for (UAvaSequencePlayer* SequencePlayer : SequencePlayers)
244   Вызывает SequencePlayer->Pause()
```

<a id="sym-845005"></a>

## AAvaSequencePlaybackActor::PauseSequencesByTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 248 · function

```
void AAvaSequencePlaybackActor::PauseSequencesByTag(const FAvaTagHandle & InTagHandle,bool bInExactMatch)
```

AST · строки 248–255

```
250 Объявляет — const TArray<UAvaSequencePlayer*> SequencePlayers = GetSequencePlayersByTag(InTagHandle, bInExactMatch);
251 Перебор — for (UAvaSequencePlayer* SequencePlayer : SequencePlayers)
253   Вызывает SequencePlayer->Pause()
```

<a id="sym-845006"></a>

## AAvaSequencePlaybackActor::ContinueSequencesByLabels

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 257 · function

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::ContinueSequencesByLabels(const TArray<FName> & InSequenceLabels)
```

AST · строки 257–269

```
259 Объявляет — TArray<UAvaSequencePlayer*> SequencePlayers;
260 Вызывает SequencePlayers.Reserve(InSequenceLabels.Num())
262 Объявляет — const TArray<UAvaSequence*> SequencesToContinue = GetSequencesByLabel(InSequenceLabels);
263 Перебор — for (UAvaSequence* Sequence : SequencesToContinue)
265   Вызывает SequencePlayers.Add(ContinueSequence(Sequence))
268 Возвращает SequencePlayers
```

<a id="sym-845007"></a>

## AAvaSequencePlaybackActor::StopSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 271 · function

```
void AAvaSequencePlaybackActor::StopSequence(UAvaSequence * InSequence)
```

AST · строки 271–277

```
273 Если (UAvaSequencePlayer* const Player = GetSequencePlayer(InSequence))
275   Вызывает Player->Stop()
```

<a id="sym-845008"></a>

## AAvaSequencePlaybackActor::StopSequencesByLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 279 · function

```
void AAvaSequencePlaybackActor::StopSequencesByLabel(FName InSequenceLabel)
```

Передаёт управление StopSequencesByLabels с аргументами { InSequenceLabel }. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает StopSequencesByLabels({ InSequenceLabel })
```

<a id="sym-845009"></a>

## AAvaSequencePlaybackActor::StopSequencesByLabels

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 284 · function

```
void AAvaSequencePlaybackActor::StopSequencesByLabels(const TArray<FName> & InSequenceLabels)
```

AST · строки 284–291

```
286 Объявляет — const TArray<UAvaSequencePlayer*> SequencePlayers = GetSequencePlayersByLabels(InSequenceLabels);
287 Перебор — for (UAvaSequencePlayer* SequencePlayer : SequencePlayers)
289   Вызывает SequencePlayer->Stop()
```

<a id="sym-845010"></a>

## AAvaSequencePlaybackActor::StopSequencesByTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 293 · function

```
void AAvaSequencePlaybackActor::StopSequencesByTag(const FAvaTagHandle & InTagHandle,bool bInExactMatch)
```

AST · строки 293–300

```
295 Объявляет — const TArray<UAvaSequencePlayer*> SequencePlayers = GetSequencePlayersByTag(InTagHandle, bInExactMatch);
296 Перебор — for (UAvaSequencePlayer* SequencePlayer : SequencePlayers)
298   Вызывает SequencePlayer->Stop()
```

<a id="sym-845011"></a>

## AAvaSequencePlaybackActor::UpdateCameraCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 302 · function

```
void AAvaSequencePlaybackActor::UpdateCameraCut(const UE::MovieScene::FOnCameraCutUpdatedParams & InCameraCutParams)
```

Передаёт управление OnCameraCut.Broadcast с аргументами InCameraCutParams.ViewTarget, InCameraCutParams.bIsJumpCut. Сам вызов записан как отдельная инструкция.

AST · строки 302–305

```
304 Вызывает OnCameraCut.Broadcast(InCameraCutParams.ViewTarget, InCameraCutParams.bIsJumpCut)
```

<a id="sym-845012"></a>

## AAvaSequencePlaybackActor::OnSequenceFinished

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 307 · function

```
void AAvaSequencePlaybackActor::OnSequenceFinished(UAvaSequencePlayer * InPlayer,UAvaSequence * InSequence)
```

AST · строки 307–313

```
309 Если (ActiveSequencePlayers.Remove(InPlayer) > 0)
311   Вызывает StoppedSequencePlayers.Add(InPlayer)
```

<a id="sym-845013"></a>

## AAvaSequencePlaybackActor::GetAllSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 315 · function

```
const TArray<UAvaSequence * > & AAvaSequencePlaybackActor::GetAllSequences() const
```

Границы Ctags · строки 315–340

```
317 Объявляет — IAvaSequenceProvider* SequenceProviderInterface = SequenceProvider.GetInterface();
319 Если (!SequenceProviderInterface)
321   Вызывает UE_LOGF(LogAvaSequencePlayback, Warning , "Failed to get any sequences by name. Sequence Provider is invalid in playback actor %ls" , *GetName())
325   Объявляет — static const TArray<UAvaSequence*> EmptySequences;
326   Возвращает EmptySequences
329 Объявляет — const TArray<TObjectPtr<UAvaSequence>>& AllSequences = SequenceProviderInterface->GetSequences();
331 Если (AllSequences.IsEmpty())
333   Вызывает UE_LOGF(LogAvaSequencePlayback, Warning , "Failed to get sequences. Sequence Provider '%ls' returned an empty list of playable sequences" , *SequenceProviderInterface->GetSequenceProviderDebugName().ToString())
336   Возвращает AllSequences
339 Возвращает AllSequences
```

<a id="sym-845014"></a>

## AAvaSequencePlaybackActor::GetSequencesByLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 342 · function

```
TArray<UAvaSequence * > AAvaSequencePlaybackActor::GetSequencesByLabel(TConstArrayView<FName> InSequenceLabels) const
```

AST · строки 342–387

```
344 Если (InSequenceLabels.IsEmpty())
346   Вызывает UE_LOGF(LogAvaSequencePlayback, Verbose , "Input Sequence Names Array was empty in playback actor %ls" , *GetName())
349   Возвращает TArray<UAvaSequence*>()
352 Объявляет — const TArray<UAvaSequence*>& AllSequences = GetAllSequences();
353 Если (AllSequences.IsEmpty())
355   Возвращает TArray<UAvaSequence*>()
358 Объявляет — TMap<FName, TArray<UAvaSequence*>> SequenceLabelMap;
359 Вызывает SequenceLabelMap.Reserve(AllSequences.Num())
361 Перебор — for (UAvaSequence* Sequence : AllSequences)
363   Если (Sequence)
365     Вызывает SequenceLabelMap.FindOrAdd(Sequence->GetLabel()).Add(Sequence)
369 Объявляет — TArray<UAvaSequence*> OutSequences;
370 Вызывает OutSequences.Reserve(InSequenceLabels.Num())
372 Перебор — for (FName SequenceLabel : InSequenceLabels)
374   Если (TArray<UAvaSequence*>* FoundSequences = SequenceLabelMap.Find(SequenceLabel))
376     Вызывает OutSequences.Append(*FoundSequences)
378   Иначе
380     Вызывает UE_LOGF(LogAvaSequencePlayback, Warning , "Failed to find '%ls', as a valid sequence with such label could not be found in the Sequence Provider list of playable sequences." , *SequenceLabel.ToString())
386 Возвращает OutSequences
```

<a id="sym-845015"></a>

## AAvaSequencePlaybackActor::GetSequencesByTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 389 · function

```
TArray<UAvaSequence * > AAvaSequencePlaybackActor::GetSequencesByTag(const FAvaTagHandle & InTagHandle,bool bInExactMatch) const
```

AST · строки 389–433

```
391 Если (!InTagHandle.IsValid())
393   Вызывает UE_LOGF(LogAvaSequencePlayback, Verbose , "Input Tag was empty in playback actor %ls" , *GetName())
396   Возвращает TArray<UAvaSequence*>()
399 Объявляет — const TArray<UAvaSequence*>& AllSequences = GetAllSequences();
400 Если (AllSequences.IsEmpty())
402   Возвращает TArray<UAvaSequence*>()
406 Объявляет — TArray<UAvaSequence*> OutSequences;
407 Вызывает OutSequences.Reserve(AllSequences.Num())
409 Перебор — for (UAvaSequence* Sequence : AllSequences)
411   Если (!Sequence)
413     Переходит к следующей итерации — continue;
416   Объявляет — bool bTagMatches;
417   Если (bInExactMatch)
419     Записывает в bTagMatches значение Sequence->GetSequenceTag().MatchesExact(InTagHandle)
421   Иначе
423     Записывает в bTagMatches значение Sequence->GetSequenceTag().Overlaps(InTagHandle)
426   Если (bTagMatches)
428     Вызывает OutSequences.Add(Sequence)
432 Возвращает OutSequences
```

<a id="sym-845016"></a>

## AAvaSequencePlaybackActor::BP_PlayScheduledSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 435 · function

```
void AAvaSequencePlaybackActor::BP_PlayScheduledSequences()
```

Передаёт управление PlayScheduledSequences без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 435–438

```
437 Вызывает PlayScheduledSequences()
```

<a id="sym-845017"></a>

## AAvaSequencePlaybackActor::GetPlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 440 · function

```
UObject * AAvaSequencePlaybackActor::GetPlaybackContext() const
```

Возвращает результат GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–443

```
442 Возвращает GetWorld()
```

<a id="sym-845018"></a>

## AAvaSequencePlaybackActor::CreateDirectorInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 445 · function

```
UObject * AAvaSequencePlaybackActor::CreateDirectorInstance(IMovieScenePlayer & InPlayer,FMovieSceneSequenceID InSequenceID)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 445–448

```
447 Возвращает this
```

<a id="sym-845019"></a>

## AAvaSequencePlaybackActor::GetSequencePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 450 · function

```
UAvaSequencePlayer * AAvaSequencePlaybackActor::GetSequencePlayer(const UAvaSequence * InSequence) const
```

AST · строки 450–466

```
452 Если (!InSequence)
454   Возвращает nullptr
457 Перебор — for (UAvaSequencePlayer* ActivePlayer : ActiveSequencePlayers)
459   Если (ActivePlayer && ActivePlayer->GetSequence() == InSequence)
461     Возвращает ActivePlayer
465 Возвращает nullptr
```

<a id="sym-845020"></a>

## AAvaSequencePlaybackActor::GetSequencePlayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 468 · function

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::GetSequencePlayers(TConstArrayView<const UAvaSequence * > InSequences) const
```

AST · строки 468–482

```
470 Объявляет — TArray<UAvaSequencePlayer*> SequencePlayers;
471 Вызывает SequencePlayers.Reserve(InSequences.Num())
473 Перебор — for (UAvaSequencePlayer* SequencePlayer : ActiveSequencePlayers)
475   Если (SequencePlayer && InSequences.Contains(SequencePlayer->GetSequence()))
477     Вызывает SequencePlayers.Add(SequencePlayer)
481 Возвращает SequencePlayers
```

<a id="sym-845021"></a>

## AAvaSequencePlaybackActor::GetSequencePlayersByLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 484 · function

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::GetSequencePlayersByLabel(FName InSequenceLabel) const
```

Возвращает результат GetSequencePlayersByLabels с аргументами { InSequenceLabel }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–487

```
486 Возвращает GetSequencePlayersByLabels({ InSequenceLabel })
```

<a id="sym-845022"></a>

## AAvaSequencePlaybackActor::GetSequencePlayersByTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 489 · function

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::GetSequencePlayersByTag(const FAvaTagHandle & InTagHandle,bool bInExactMatch) const
```

AST · строки 489–492

```
491 Возвращает GetSequencePlayers(GetSequencesByTag(InTagHandle, bInExactMatch))
```

<a id="sym-845023"></a>

## AAvaSequencePlaybackActor::GetAllSequencePlayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 494 · function

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::GetAllSequencePlayers() const
```

AST · строки 494–506

```
496 Объявляет — TArray<UAvaSequencePlayer*> SequencePlayers;
497 Вызывает SequencePlayers.Reserve(ActiveSequencePlayers.Num())
498 Перебор — for (UAvaSequencePlayer* SequencePlayer : ActiveSequencePlayers)
500   Если (SequencePlayer)
502     Вызывает SequencePlayers.Add(SequencePlayer)
505 Возвращает SequencePlayers
```

<a id="sym-845024"></a>

## AAvaSequencePlaybackActor::HasActiveSequencePlayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 508 · function

```
bool AAvaSequencePlaybackActor::HasActiveSequencePlayers() const
```

AST · строки 508–511

```
510 Возвращает !ActiveSequencePlayers.IsEmpty()
```

<a id="sym-845025"></a>

## AAvaSequencePlaybackActor::GetSequencePlayersByLabels

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 513 · function

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::GetSequencePlayersByLabels(const TArray<FName> & InSequenceLabels) const
```

AST · строки 513–516

```
515 Возвращает GetSequencePlayers(GetSequencesByLabel(InSequenceLabels))
```

<a id="sym-845026"></a>

## AAvaSequencePlaybackActor::GetOrAddSequencePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 518 · function

```
UAvaSequencePlayer * AAvaSequencePlaybackActor::GetOrAddSequencePlayer(UAvaSequence * InSequence)
```

AST · строки 518–536

```
520 Если (InSequence && !bStoppingAllSequences)
522   Вызывает RegisterPlaybackObject()
524   Объявляет — UAvaSequencePlayer* PlayerToGet = GetSequencePlayer(InSequence);
526   Если (!PlayerToGet)
528     Записывает в PlayerToGet значение NewObject<UAvaSequencePlayer>(this, NAME_None, RF_Transient)
529     Вызывает ActiveSequencePlayers.Add(PlayerToGet)
530     Вызывает PlayerToGet->InitSequence(InSequence, this, GetLevel(), FLevelSequenceCameraSettings())
533   Возвращает PlayerToGet
535 Возвращает nullptr
```

<a id="sym-845027"></a>

## AAvaSequencePlaybackActor::RegisterPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 538 · function

```
void AAvaSequencePlaybackActor::RegisterPlaybackObject()
```

AST · строки 538–544

```
540 Если (UAvaSequenceSubsystem* SequenceSubsystem = UAvaSequenceSubsystem::Get(this))
542   Вызывает SequenceSubsystem->AddPlaybackObject(this)
```

<a id="sym-845028"></a>

## AAvaSequencePlaybackActor::UnregisterPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 546 · function

```
void AAvaSequencePlaybackActor::UnregisterPlaybackObject()
```

AST · строки 546–554

```
548 Если (UAvaSequenceSubsystem* SequenceSubsystem = UAvaSequenceSubsystem::Get(this))
550   Вызывает SequenceSubsystem->RemovePlaybackObject(this)
553 Вызывает CleanupPlayers()
```

<a id="sym-845029"></a>

## AAvaSequencePlaybackActor::OnWorldCleanup

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 556 · function

```
void AAvaSequencePlaybackActor::OnWorldCleanup(UWorld * InWorld,bool bInSessionEnded,bool bInCleanupResources)
```

AST · строки 556–563

```
558 Если (bInCleanupResources && GetWorld() == InWorld)
561   Вызывает CleanupPlayers()
```

<a id="sym-845030"></a>

## AAvaSequencePlaybackActor::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 565 · function

```
void AAvaSequencePlaybackActor::BeginDestroy()
```

AST · строки 565–574

```
567 Вызывает Super::BeginDestroy()
569 Вызывает UAvaSequencePlayer::OnSequenceFinished().Remove(OnSequenceFinishedDelegate)
570 Вызывает OnSequenceFinishedDelegate.Reset()
572 Вызывает FWorldDelegates::OnWorldCleanup.Remove(OnWorldCleanupDelegate)
573 Вызывает OnWorldCleanupDelegate.Reset()
```

<a id="sym-845031"></a>

## AAvaSequencePlaybackActor::EndPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 576 · function

```
void AAvaSequencePlaybackActor::EndPlay(const EEndPlayReason::Type InEndPlayReason)
```

AST · строки 576–580

```
578 Вызывает Super::EndPlay(InEndPlayReason)
579 Вызывает UnregisterPlaybackObject()
```

<a id="sym-845032"></a>

## AAvaSequencePlaybackActor::AAvaSequencePlaybackActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 22 · prototype

```
AAvaSequencePlaybackActor::AAvaSequencePlaybackActor()
```

[Разбор связанной реализации](symbols-0845.md#sym-844988)

<a id="sym-845033"></a>

## AAvaSequencePlaybackActor::SetSequenceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 24 · prototype

```
void AAvaSequencePlaybackActor::SetSequenceProvider(IAvaSequenceProvider & InSequenceProvider)
```

[Разбор связанной реализации](symbols-0845.md#sym-844989)

<a id="sym-845034"></a>

## AAvaSequencePlaybackActor::ToUObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 28 · function

```
UObject * AAvaSequencePlaybackActor::ToUObject()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 28–28

```
28 Возвращает this
```

<a id="sym-845035"></a>

## AAvaSequencePlaybackActor::GetPlaybackLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 29 · function

```
ULevel * AAvaSequencePlaybackActor::GetPlaybackLevel() const
```

Возвращает результат GetLevel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает GetLevel()
```

<a id="sym-845036"></a>

## AAvaSequencePlaybackActor::CleanupPlayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 30 · prototype

```
void AAvaSequencePlaybackActor::CleanupPlayers()
```

[Разбор связанной реализации](symbols-0845.md#sym-844990)

<a id="sym-845037"></a>

## AAvaSequencePlaybackActor::PlaySequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 31 · prototype

```
UAvaSequencePlayer * AAvaSequencePlaybackActor::PlaySequence(UAvaSequence * InSequence,const FAvaSequencePlayParams & InPlaySettings=FAvaSequencePlayParams ())
```

[Разбор связанной реализации](symbols-0845.md#sym-844991)

<a id="sym-845038"></a>

## AAvaSequencePlaybackActor::PreviewFrame

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 32 · prototype

```
UAvaSequencePlayer * AAvaSequencePlaybackActor::PreviewFrame(UAvaSequence * InSequence)
```

[Разбор связанной реализации](symbols-0845.md#sym-844992)

<a id="sym-845039"></a>

## AAvaSequencePlaybackActor::PlaySequenceBySoftReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 33 · prototype

```
UAvaSequencePlayer * AAvaSequencePlaybackActor::PlaySequenceBySoftReference(TSoftObjectPtr<UAvaSequence> InSequence,const FAvaSequencePlayParams & InPlaySettings)
```

[Разбор связанной реализации](symbols-0845.md#sym-844993)

<a id="sym-845040"></a>

## AAvaSequencePlaybackActor::PlaySequencesByLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 34 · prototype

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::PlaySequencesByLabel(FName InSequenceLabel,const FAvaSequencePlayParams & InPlaySettings)
```

[Разбор связанной реализации](symbols-0845.md#sym-844994)

<a id="sym-845041"></a>

## AAvaSequencePlaybackActor::PlaySequencesBySoftReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 35 · prototype

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::PlaySequencesBySoftReference(const TArray<TSoftObjectPtr<UAvaSequence>> & InSequences,const FAvaSequencePlayParams & InPlaySettings)
```

[Разбор связанной реализации](symbols-0845.md#sym-844995)

<a id="sym-845042"></a>

## AAvaSequencePlaybackActor::PlaySequencesByLabels

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 36 · prototype

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::PlaySequencesByLabels(const TArray<FName> & InSequenceLabels,const FAvaSequencePlayParams & InPlaySettings)
```

[Разбор связанной реализации](symbols-0845.md#sym-844997)

<a id="sym-845043"></a>

## AAvaSequencePlaybackActor::PlaySequencesByTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 37 · prototype

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::PlaySequencesByTag(const FAvaTagHandle & InTagHandle,bool bInExactMatch,const FAvaSequencePlayParams & InPlaySettings)
```

[Разбор связанной реализации](symbols-0845.md#sym-844996)

<a id="sym-845044"></a>

## AAvaSequencePlaybackActor::PlayScheduledSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 38 · prototype

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::PlayScheduledSequences()
```

[Разбор связанной реализации](symbols-0845.md#sym-844998)

<a id="sym-845045"></a>

## AAvaSequencePlaybackActor::ContinueSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 39 · prototype

```
UAvaSequencePlayer * AAvaSequencePlaybackActor::ContinueSequence(UAvaSequence * InSequence)
```

[Разбор связанной реализации](symbols-0845.md#sym-844999)

<a id="sym-845046"></a>

## AAvaSequencePlaybackActor::ContinueSequencesByLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 40 · prototype

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::ContinueSequencesByLabel(FName InSequenceLabel)
```

[Разбор связанной реализации](symbols-0845.md#sym-845000)

<a id="sym-845047"></a>

## AAvaSequencePlaybackActor::ContinueSequencesByLabels

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 41 · prototype

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::ContinueSequencesByLabels(const TArray<FName> & InSequenceLabels)
```

[Разбор связанной реализации](symbols-0846.md#sym-845006)

<a id="sym-845048"></a>

## AAvaSequencePlaybackActor::ContinueSequencesByTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 42 · prototype

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::ContinueSequencesByTag(const FAvaTagHandle & InTagHandle,bool bInExactMatch)
```

[Разбор связанной реализации](symbols-0846.md#sym-845001)

<a id="sym-845049"></a>

## AAvaSequencePlaybackActor::PauseSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 43 · prototype

```
void AAvaSequencePlaybackActor::PauseSequence(UAvaSequence * InSequence)
```

[Разбор связанной реализации](symbols-0846.md#sym-845002)

<a id="sym-845050"></a>

## AAvaSequencePlaybackActor::PauseSequencesByLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 44 · prototype

```
void AAvaSequencePlaybackActor::PauseSequencesByLabel(FName InSequenceLabel)
```

[Разбор связанной реализации](symbols-0846.md#sym-845003)

<a id="sym-845051"></a>

## AAvaSequencePlaybackActor::PauseSequencesByLabels

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 45 · prototype

```
void AAvaSequencePlaybackActor::PauseSequencesByLabels(const TArray<FName> & InSequenceLabels)
```

[Разбор связанной реализации](symbols-0846.md#sym-845004)

<a id="sym-845052"></a>

## AAvaSequencePlaybackActor::PauseSequencesByTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 46 · prototype

```
void AAvaSequencePlaybackActor::PauseSequencesByTag(const FAvaTagHandle & InTagHandle,bool bInExactMatch)
```

[Разбор связанной реализации](symbols-0846.md#sym-845005)

<a id="sym-845053"></a>

## AAvaSequencePlaybackActor::StopSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 47 · prototype

```
void AAvaSequencePlaybackActor::StopSequence(UAvaSequence * InSequence)
```

[Разбор связанной реализации](symbols-0846.md#sym-845007)

<a id="sym-845054"></a>

## AAvaSequencePlaybackActor::StopSequencesByLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 48 · prototype

```
void AAvaSequencePlaybackActor::StopSequencesByLabel(FName InSequenceLabel)
```

[Разбор связанной реализации](symbols-0846.md#sym-845008)

<a id="sym-845055"></a>

## AAvaSequencePlaybackActor::StopSequencesByLabels

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 49 · prototype

```
void AAvaSequencePlaybackActor::StopSequencesByLabels(const TArray<FName> & InSequenceLabels)
```

[Разбор связанной реализации](symbols-0846.md#sym-845009)

<a id="sym-845056"></a>

## AAvaSequencePlaybackActor::StopSequencesByTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 50 · prototype

```
void AAvaSequencePlaybackActor::StopSequencesByTag(const FAvaTagHandle & InTagHandle,bool bInExactMatch)
```

[Разбор связанной реализации](symbols-0846.md#sym-845010)

<a id="sym-845057"></a>

## AAvaSequencePlaybackActor::GetPlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 51 · prototype

```
UObject * AAvaSequencePlaybackActor::GetPlaybackContext() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845017)

<a id="sym-845058"></a>

## AAvaSequencePlaybackActor::GetSequencePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 52 · prototype

```
UAvaSequencePlayer * AAvaSequencePlaybackActor::GetSequencePlayer(const UAvaSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845019)

<a id="sym-845059"></a>

## AAvaSequencePlaybackActor::GetSequencePlayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 53 · prototype

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::GetSequencePlayers(TConstArrayView<const UAvaSequence * > InSequences) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845020)

<a id="sym-845060"></a>

## AAvaSequencePlaybackActor::GetSequencePlayersByLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 54 · prototype

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::GetSequencePlayersByLabel(FName InSequenceLabel) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845021)

<a id="sym-845061"></a>

## AAvaSequencePlaybackActor::GetSequencePlayersByLabels

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 55 · prototype

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::GetSequencePlayersByLabels(const TArray<FName> & InSequenceLabels) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845025)

<a id="sym-845062"></a>

## AAvaSequencePlaybackActor::GetSequencePlayersByTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 56 · prototype

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::GetSequencePlayersByTag(const FAvaTagHandle & InTagHandle,bool bInExactMatch) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845022)

<a id="sym-845063"></a>

## AAvaSequencePlaybackActor::GetAllSequencePlayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 57 · prototype

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::GetAllSequencePlayers() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845023)

<a id="sym-845064"></a>

## AAvaSequencePlaybackActor::HasActiveSequencePlayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 58 · prototype

```
bool AAvaSequencePlaybackActor::HasActiveSequencePlayers() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845024)

<a id="sym-845065"></a>

## AAvaSequencePlaybackActor::UpdateCameraCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 59 · prototype

```
void AAvaSequencePlaybackActor::UpdateCameraCut(const UE::MovieScene::FOnCameraCutUpdatedParams & InCameraCutParams)
```

[Разбор связанной реализации](symbols-0846.md#sym-845011)

<a id="sym-845066"></a>

## AAvaSequencePlaybackActor::CreateDirectorInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 60 · prototype

```
UObject * AAvaSequencePlaybackActor::CreateDirectorInstance(IMovieScenePlayer & InPlayer,FMovieSceneSequenceID InSequenceID)
```

[Разбор связанной реализации](symbols-0846.md#sym-845018)

<a id="sym-845067"></a>

## AAvaSequencePlaybackActor::GetOnCameraCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 61 · function

```
FOnCameraCut & AAvaSequencePlaybackActor::GetOnCameraCut()
```

Границы Ctags · строки 61–61

```
61 Возвращает OnCameraCut
```

<a id="sym-845068"></a>

## AAvaSequencePlaybackActor::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 65 · prototype

```
void AAvaSequencePlaybackActor::BeginDestroy()
```

[Разбор связанной реализации](symbols-0846.md#sym-845030)

Комментарий исходника

```
~ Begin AActor
```

<a id="sym-845069"></a>

## AAvaSequencePlaybackActor::EndPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 66 · prototype

```
void AAvaSequencePlaybackActor::EndPlay(const EEndPlayReason::Type InEndPlayReason)
```

[Разбор связанной реализации](symbols-0846.md#sym-845031)

<a id="sym-845070"></a>

## AAvaSequencePlaybackActor::IsSelectable

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 68 · function

```
bool AAvaSequencePlaybackActor::IsSelectable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-845071"></a>

## AAvaSequencePlaybackActor::SupportsExternalPackaging

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 69 · function

```
bool AAvaSequencePlaybackActor::SupportsExternalPackaging() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-845072"></a>

## AAvaSequencePlaybackActor::GetOrAddSequencePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 73 · prototype

```
UAvaSequencePlayer * AAvaSequencePlaybackActor::GetOrAddSequencePlayer(UAvaSequence * InSequence)
```

[Разбор связанной реализации](symbols-0846.md#sym-845026)

<a id="sym-845073"></a>

## AAvaSequencePlaybackActor::RegisterPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 76 · prototype

```
void AAvaSequencePlaybackActor::RegisterPlaybackObject()
```

[Разбор связанной реализации](symbols-0846.md#sym-845027)

Комментарий исходника

```
Registers this Playback Object to the World's Sequence Tick Manager
```

<a id="sym-845074"></a>

## AAvaSequencePlaybackActor::UnregisterPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 79 · prototype

```
void AAvaSequencePlaybackActor::UnregisterPlaybackObject()
```

[Разбор связанной реализации](symbols-0846.md#sym-845028)

Комментарий исходника

```
Unregisters this Playback Object from the World's Sequence Tick Manager
```

<a id="sym-845075"></a>

## AAvaSequencePlaybackActor::OnWorldCleanup

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 82 · prototype

```
void AAvaSequencePlaybackActor::OnWorldCleanup(UWorld * InWorld,bool bInSessionEnded,bool bInCleanupResources)
```

[Разбор связанной реализации](symbols-0846.md#sym-845029)

Комментарий исходника

```
Called when on FWorldDelegates::OnWorldCleanup
```

<a id="sym-845076"></a>

## AAvaSequencePlaybackActor::OnSequenceFinished

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 84 · prototype

```
void AAvaSequencePlaybackActor::OnSequenceFinished(UAvaSequencePlayer * InPlayer,UAvaSequence * InSequence)
```

[Разбор связанной реализации](symbols-0846.md#sym-845012)

<a id="sym-845077"></a>

## AAvaSequencePlaybackActor::GetAllSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 87 · prototype

```
const TArray<UAvaSequence * > & AAvaSequencePlaybackActor::GetAllSequences() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845013)

<a id="sym-845078"></a>

## AAvaSequencePlaybackActor::GetSequencesByLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 89 · prototype

```
TArray<UAvaSequence * > AAvaSequencePlaybackActor::GetSequencesByLabel(TConstArrayView<FName> InSequenceLabels) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845014)

<a id="sym-845079"></a>

## AAvaSequencePlaybackActor::GetSequencesByTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 91 · prototype

```
TArray<UAvaSequence * > AAvaSequencePlaybackActor::GetSequencesByTag(const FAvaTagHandle & InTagHandle,bool bInExactMatch) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845015)

<a id="sym-845080"></a>

## AAvaSequencePlaybackActor::BP_PlayScheduledSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.h, строка 94 · prototype

```
void AAvaSequencePlaybackActor::BP_PlayScheduledSequences()
```

[Разбор связанной реализации](symbols-0846.md#sym-845016)

<a id="sym-845081"></a>

## FAvaSequencePlaybackContext::FAvaSequencePlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.cpp, строка 15 · function

```
FAvaSequencePlaybackContext::FAvaSequencePlaybackContext(UAvaSequence & InSequence,IAvaSequencePlaybackObject * InPlaybackObject)
```

AST · строки 15–19

```
16 Инициализирует — : SequenceWeak(&InSequence) , PlaybackObjectWeak(InPlaybackObject)
18 Пустое тело функции.
```

<a id="sym-845082"></a>

## FAvaSequencePlaybackContext::Resolve

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.cpp, строка 21 · function

```
void FAvaSequencePlaybackContext::Resolve(const FAvaSequencePlayerVariant & InPlayerVariant,const FFrameTime & InDeltaFrameTime)
```

AST · строки 21–67

```
23 Записывает в Player значение InPlayerVariant.Get()
24 Записывает в DeltaFrameTime значение InDeltaFrameTime
25 Вызывает SequencePlayer.Reset()
26 Ветка препроцессора — #if WITH_EDITOR
27   Вызывает EditorSequencer.Reset()
30 Записывает в LastJumpedFrame значение JumpedFrame
31 Вызывает JumpedFrame.Reset()
34 Если (UAvaSequencePlayer* const MotionDesignPlayer = InPlayerVariant.TryGet<UAvaSequencePlayer>())
36   Записывает в SequencePlayer значение MotionDesignPlayer
37   Записывает в bPlayingForwards значение !MotionDesignPlayer->IsReversed()
39 Ветка препроцессора — #if WITH_EDITOR
41   Вложенное определение — else if (ISequencer* Sequencer = InPlayerVariant.TryGet<ISequencer>())
48   Вызывает ensure(SequencePlayer.IsValid() || EditorSequencer.IsValid())
51 Если (LastJumpedFrame.IsSet() && GetPlaybackStatus() == EMovieScenePlayerStatus::Jumping)
53   Вызывает Continue()
57 Если (bShouldRunChildren)
59   Перебор — for (const TWeakPtr<IAvaSequencePlaybackContext>& ChildWeak : ChildrenWeak)
61     Если (TSharedPtr<IAvaSequencePlaybackContext> Child = ChildWeak.Pin())
63       Вызывает Child->ResolveFromParent(*this)
```

<a id="sym-845083"></a>

## FAvaSequencePlaybackContext::ResolveFromParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.cpp, строка 69 · function

```
void FAvaSequencePlaybackContext::ResolveFromParent(const IAvaSequencePlaybackContext & InParent)
```

AST · строки 69–87

```
72 Записывает в bShouldRunChildren значение true
74 Объявляет — IAvaSequencePlaybackObject* const PlaybackObject = GetPlaybackObject();
75 Объявляет — UAvaSequence* const Sequence = GetSequence();
77 Если (!PlaybackObject || !Sequence)
79   Завершает вызов без значения
83 Если (UAvaSequencePlayer* const ActivePlayer = PlaybackObject->GetSequencePlayer(Sequence))
85   Вызывает Resolve(ActivePlayer, InParent.GetDeltaFrameTime())
```

<a id="sym-845084"></a>

## FAvaSequencePlaybackContext::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.cpp, строка 89 · function

```
IAvaSequencePlaybackObject * FAvaSequencePlaybackContext::GetPlaybackObject() const
```

Возвращает результат PlaybackObjectWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает PlaybackObjectWeak.Get()
```

<a id="sym-845085"></a>

## FAvaSequencePlaybackContext::GetGlobalTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.cpp, строка 94 · function

```
FFrameTime FAvaSequencePlaybackContext::GetGlobalTime() const
```

AST · строки 94–108

```
96 Ветка препроцессора — #if WITH_EDITOR
97   Если (TSharedPtr<ISequencer> Sequencer = EditorSequencer.Pin())
99     Возвращает Sequencer->GetGlobalTime().Time
102 Если (SequencePlayer.IsValid())
104   Возвращает SequencePlayer->GetGlobalTime().Time
107 Возвращает 0
```

<a id="sym-845086"></a>

## FAvaSequencePlaybackContext::GetPlaybackStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.cpp, строка 110 · function

```
EMovieScenePlayerStatus::Type FAvaSequencePlaybackContext::GetPlaybackStatus() const
```

AST · строки 110–117

```
112 Если (Player)
114   Возвращает Player->GetPlaybackStatus()
116 Возвращает EMovieScenePlayerStatus::MAX
```

<a id="sym-845087"></a>

## FAvaSequencePlaybackContext::GetPlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.cpp, строка 119 · function

```
IMovieScenePlayer * FAvaSequencePlaybackContext::GetPlayer() const
```

AST · строки 119–122

```
121 Возвращает Player
```

<a id="sym-845088"></a>

## FAvaSequencePlaybackContext::Pause

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.cpp, строка 124 · function

```
void FAvaSequencePlaybackContext::Pause()
```

AST с фрагментами · строки 124–141

```
126 Ветка препроцессора — #if WITH_EDITOR
127   Если (TSharedPtr<ISequencer> Sequencer = EditorSequencer.Pin())
130     Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Paused)
131     Вызывает Sequencer->ForceEvaluate()
133   Фрагмент с неоднозначным синтаксисом — else
135 Если (SequencePlayer.IsValid())
137   Вызывает SequencePlayer->Pause()
140 Вызывает RunChildren(&IAvaSequencePlaybackContext::Pause)
```

<a id="sym-845089"></a>

## FAvaSequencePlaybackContext::Continue

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.cpp, строка 143 · function

```
void FAvaSequencePlaybackContext::Continue()
```

AST с фрагментами · строки 143–161

```
145 Ветка препроцессора — #if WITH_EDITOR
146   Если (TSharedPtr<ISequencer> Sequencer = EditorSequencer.Pin())
148     Объявляет — const float PlaybackSpeed = FMath::Abs(Sequencer->GetPlaybackSpeed());
149     Вызывает Sequencer->SetPlaybackSpeed(bPlayingForwards ? +PlaybackSpeed : -PlaybackSpeed)
150     Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
152   Фрагмент с неоднозначным синтаксисом — else
154 Если (SequencePlayer.IsValid())
156   Вызывает SequencePlayer->ContinueSequence()
160 Вызывает RunChildren(&IAvaSequencePlaybackContext::Continue)
```

<a id="sym-845090"></a>

## FAvaSequencePlaybackContext::Reverse

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.cpp, строка 163 · function

```
void FAvaSequencePlaybackContext::Reverse()
```

AST с фрагментами · строки 163–180

```
165 Ветка препроцессора — #if WITH_EDITOR
166   Если (TSharedPtr<ISequencer> Sequencer = EditorSequencer.Pin())
168     Объявляет — const float PlaybackSpeed = Sequencer->GetPlaybackSpeed();
169     Вызывает Sequencer->SetPlaybackSpeed(PlaybackSpeed * -1.f)
170     Записывает в bPlayingForwards значение Sequencer->GetPlaybackSpeed() >= 0.f
172   Фрагмент с неоднозначным синтаксисом — else
174 Если (SequencePlayer.IsValid())
176   Вызывает SequencePlayer->ChangePlaybackDirection()
177   Записывает в bPlayingForwards значение !SequencePlayer->IsReversed()
179 Вызывает RunChildren(&IAvaSequencePlaybackContext::Reverse)
```

<a id="sym-845091"></a>

## FAvaSequencePlaybackContext::JumpTo

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.cpp, строка 182 · function

```
void FAvaSequencePlaybackContext::JumpTo(const FFrameTime & InFrameTime,bool bInEvaluateJumpedFrames)
```

AST с фрагментами · строки 182–199

```
184 Ветка препроцессора — #if WITH_EDITOR
185   Если (TSharedPtr<ISequencer> Sequencer = EditorSequencer.Pin())
187     Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Jumping)
188     Вызывает Sequencer->SetGlobalTime(InFrameTime, bInEvaluateJumpedFrames)
190   Фрагмент с неоднозначным синтаксисом — else
192 Если (SequencePlayer.IsValid())
194   Вызывает SequencePlayer->JumpTo(InFrameTime, bInEvaluateJumpedFrames)
197 Записывает в JumpedFrame значение InFrameTime
198 Вызывает RunChildren(&IAvaSequencePlaybackContext::JumpTo, InFrameTime, bInEvaluateJumpedFrames)
```

<a id="sym-845092"></a>

## FAvaSequencePlaybackContext::JumpToSelf

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.cpp, строка 201 · function

```
void FAvaSequencePlaybackContext::JumpToSelf()
```

AST · строки 201–219

```
204 Объявляет — constexpr bool bEvaluateJumpedFrames = true;
207 Объявляет — TOptional<FFrameTime> PrevJumpedFrame = JumpedFrame;
209 Объявляет — FFrameTime TargetFrame = GetMarkedFrame().FrameNumber;
212 Обновляет TargetFrame операцией += с bPlayingForwards ? -FFrameTime(0, static_cast<float>(UE::AvaSequence::SmallSubFrame)) : FFrameTime(0, static_cast<float>(UE::AvaSequence::SmallSubFrame))
216 Вызывает JumpTo(TargetFrame, bEvaluateJumpedFrames)
218 Записывает в JumpedFrame значение PrevJumpedFrame
```

<a id="sym-845093"></a>

## FAvaSequencePlaybackContext::UpdateMarkedFrame

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.cpp, строка 221 · function

```
void FAvaSequencePlaybackContext::UpdateMarkedFrame(const FMovieSceneMarkedFrame & InMarkedFrame)
```

AST · строки 221–243

```
223 Записывает в MarkedFrame значение InMarkedFrame
225 Объявляет — const FAvaMark& Mark = GetMark();
226 Если (Mark.GetLabel().IsEmpty())
228   Записывает в bShouldRunChildren значение false
229   Завершает вызов без значения
232 Записывает в bShouldRunChildren значение !Mark.bIsLocalMark
234 Если (bPendingChildrenRefresh)
236   Записывает в bPendingChildrenRefresh значение false
239   Объявляет — TArray<TSharedRef<IAvaSequencePlaybackContext>> ChildContexts = GatherChildContexts();
240   Вызывает ChildrenWeak.Empty(ChildContexts.Num())
241   Вызывает ChildrenWeak.Append(ChildContexts)
```

<a id="sym-845094"></a>

## FAvaSequencePlaybackContext::GatherChildContexts

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.cpp, строка 245 · function

```
TArray<TSharedRef<IAvaSequencePlaybackContext>> FAvaSequencePlaybackContext::GatherChildContexts() const
```

AST · строки 245–270

```
247 Объявляет — TArray<TSharedRef<IAvaSequencePlaybackContext>> OutContexts;
249 Объявляет — UAvaSequence* const Sequence = GetSequence();
250 Объявляет — IAvaSequencePlaybackObject* const PlaybackObject = GetPlaybackObject();
252 Если (!Sequence || !PlaybackObject)
254   Возвращает OutContexts
257 Объявляет — const TArray<TWeakObjectPtr<UAvaSequence>>& ChildSequences = Sequence->GetChildren();
258 Вызывает OutContexts.Reserve(ChildSequences.Num())
260 Перебор — for (const TWeakObjectPtr<UAvaSequence>& ChildSequence: ChildSequences)
262   Объявляет — UAvaSequencePlayer* const ChildPlayer = PlaybackObject->GetSequencePlayer(ChildSequence.Get());
263   Если (ChildPlayer && ChildPlayer->GetSequenceController())
265     Вызывает OutContexts.Add(ChildPlayer->GetSequenceController()->GetPlaybackContext())
269 Возвращает OutContexts
```

<a id="sym-845095"></a>

## FAvaSequencePlaybackContext::RequestRefreshChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.cpp, строка 272 · function

```
void FAvaSequencePlaybackContext::RequestRefreshChildren()
```

Выполняет присваивание bPendingChildrenRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 272–275

```
274 Записывает в bPendingChildrenRefresh значение true
```

<a id="sym-845096"></a>

## FAvaSequencePlaybackContext::GetAllMarks

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.cpp, строка 277 · function

```
const TSet<FAvaMark> & FAvaSequencePlaybackContext::GetAllMarks() const
```

Границы Ctags · строки 277–285

```
279 Если (UAvaSequence* const Sequence = GetSequence())
281   Возвращает Sequence->GetMarks()
283 Объявляет — static const TSet<FAvaMark> EmptySet;
284 Возвращает EmptySet
```

<a id="sym-845097"></a>

## FAvaSequencePlaybackContext::GetChildrenInContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.cpp, строка 287 · function

```
TConstArrayView<TWeakPtr<IAvaSequencePlaybackContext>> FAvaSequencePlaybackContext::GetChildrenInContext() const
```

AST · строки 287–294

```
289 Если (bShouldRunChildren)
291   Возвращает ChildrenWeak
293 Возвращает {}
```

<a id="sym-845098"></a>

## FAvaSequencePlaybackContext::GetMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.cpp, строка 296 · function

```
const FAvaMark & FAvaSequencePlaybackContext::GetMark() const
```

Границы Ctags · строки 296–307

```
298 Если (UAvaSequence* const Sequence = GetSequence())
300   Если (const FAvaMark* const FoundMark = Sequence->GetMarks().Find(MarkedFrame))
302     Возвращает *FoundMark
305 Объявляет — static const FAvaMark InvalidMark;
306 Возвращает InvalidMark
```

<a id="sym-845099"></a>

## FAvaSequencePlaybackContext::FAvaSequencePlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 38 · prototype

```
FAvaSequencePlaybackContext::FAvaSequencePlaybackContext(UAvaSequence & InSequence,IAvaSequencePlaybackObject * InPlaybackObject)
```

[Разбор связанной реализации](symbols-0846.md#sym-845081)

<a id="sym-845100"></a>

## FAvaSequencePlaybackContext::~FAvaSequencePlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 40 · prototype

```
FAvaSequencePlaybackContext::~FAvaSequencePlaybackContext()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-845101"></a>

## FAvaSequencePlaybackContext::Resolve

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 42 · prototype

```
void FAvaSequencePlaybackContext::Resolve(const FAvaSequencePlayerVariant & InPlayerVariant,const FFrameTime & InDeltaFrameTime)
```

[Разбор связанной реализации](symbols-0846.md#sym-845082)

<a id="sym-845102"></a>

## FAvaSequencePlaybackContext::GetSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 44 · function

```
UAvaSequence * FAvaSequencePlaybackContext::GetSequence() const
```

Возвращает результат SequenceWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает SequenceWeak.Get()
```

<a id="sym-845103"></a>

## FAvaSequencePlaybackContext::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 46 · prototype

```
IAvaSequencePlaybackObject * FAvaSequencePlaybackContext::GetPlaybackObject() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845084)

<a id="sym-845104"></a>

## FAvaSequencePlaybackContext::GetPlaybackStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 48 · prototype

```
EMovieScenePlayerStatus::Type FAvaSequencePlaybackContext::GetPlaybackStatus() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845086)

<a id="sym-845105"></a>

## FAvaSequencePlaybackContext::GetPlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 50 · prototype

```
IMovieScenePlayer * FAvaSequencePlaybackContext::GetPlayer() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845087)

<a id="sym-845106"></a>

## FAvaSequencePlaybackContext::GetLastJumpedFrame

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 53 · function

```
TOptional<FFrameTime> FAvaSequencePlaybackContext::GetLastJumpedFrame() const
```

AST · строки 53–53

```
53 Возвращает LastJumpedFrame
```

<a id="sym-845107"></a>

## FAvaSequencePlaybackContext::UpdateMarkedFrame

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 55 · prototype

```
void FAvaSequencePlaybackContext::UpdateMarkedFrame(const FMovieSceneMarkedFrame & InMarkedFrame)
```

[Разбор связанной реализации](symbols-0846.md#sym-845093)

<a id="sym-845108"></a>

## FAvaSequencePlaybackContext::GatherChildContexts

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 57 · prototype

```
TArray<TSharedRef<IAvaSequencePlaybackContext>> FAvaSequencePlaybackContext::GatherChildContexts() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845094)

<a id="sym-845109"></a>

## FAvaSequencePlaybackContext::RequestRefreshChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 59 · prototype

```
void FAvaSequencePlaybackContext::RequestRefreshChildren()
```

[Разбор связанной реализации](symbols-0846.md#sym-845095)

<a id="sym-845110"></a>

## FAvaSequencePlaybackContext::GetGlobalTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 62 · prototype

```
FFrameTime FAvaSequencePlaybackContext::GetGlobalTime() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845085)

Комментарий исходника

```
~ Begin IAvaSequencePlaybackContext
```

<a id="sym-845111"></a>

## FAvaSequencePlaybackContext::GetDeltaFrameTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 63 · function

```
FFrameTime FAvaSequencePlaybackContext::GetDeltaFrameTime() const
```

AST · строки 63–63

```
63 Возвращает DeltaFrameTime
```

<a id="sym-845112"></a>

## FAvaSequencePlaybackContext::IsPlayingForwards

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 64 · function

```
bool FAvaSequencePlaybackContext::IsPlayingForwards() const
```

AST · строки 64–64

```
64 Возвращает bPlayingForwards
```

<a id="sym-845113"></a>

## FAvaSequencePlaybackContext::Pause

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 65 · prototype

```
void FAvaSequencePlaybackContext::Pause()
```

[Разбор связанной реализации](symbols-0846.md#sym-845088)

<a id="sym-845114"></a>

## FAvaSequencePlaybackContext::Continue

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 66 · prototype

```
void FAvaSequencePlaybackContext::Continue()
```

[Разбор связанной реализации](symbols-0846.md#sym-845089)

<a id="sym-845115"></a>

## FAvaSequencePlaybackContext::Reverse

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 67 · prototype

```
void FAvaSequencePlaybackContext::Reverse()
```

[Разбор связанной реализации](symbols-0846.md#sym-845090)

<a id="sym-845116"></a>

## FAvaSequencePlaybackContext::JumpTo

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 68 · prototype

```
void FAvaSequencePlaybackContext::JumpTo(const FFrameTime & InFrameTime,bool bInEvaluateJumpedFrames)
```

[Разбор связанной реализации](symbols-0846.md#sym-845091)

<a id="sym-845117"></a>

## FAvaSequencePlaybackContext::JumpToSelf

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 69 · prototype

```
void FAvaSequencePlaybackContext::JumpToSelf()
```

[Разбор связанной реализации](symbols-0846.md#sym-845092)

<a id="sym-845118"></a>

## FAvaSequencePlaybackContext::GetMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 70 · prototype

```
const FAvaMark & FAvaSequencePlaybackContext::GetMark() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845098)

<a id="sym-845119"></a>

## FAvaSequencePlaybackContext::GetAllMarks

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 71 · prototype

```
const TSet<FAvaMark> & FAvaSequencePlaybackContext::GetAllMarks() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845096)

<a id="sym-845120"></a>

## FAvaSequencePlaybackContext::GetMarkedFrame

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 72 · function

```
const FMovieSceneMarkedFrame & FAvaSequencePlaybackContext::GetMarkedFrame() const
```

Границы Ctags · строки 72–72

```
72 Возвращает MarkedFrame
```

<a id="sym-845121"></a>

## FAvaSequencePlaybackContext::GetTicker

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 73 · function

```
FTSTicker & FAvaSequencePlaybackContext::GetTicker()
```

Границы Ctags · строки 73–73

```
73 Возвращает Ticker
```

<a id="sym-845122"></a>

## FAvaSequencePlaybackContext::GetChildrenInContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 74 · prototype

```
TConstArrayView<TWeakPtr<IAvaSequencePlaybackContext>> FAvaSequencePlaybackContext::GetChildrenInContext() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845097)

<a id="sym-845123"></a>

## FAvaSequencePlaybackContext::ResolveFromParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 75 · prototype

```
void FAvaSequencePlaybackContext::ResolveFromParent(const IAvaSequencePlaybackContext & InParent)
```

[Разбор связанной реализации](symbols-0846.md#sym-845083)

<a id="sym-845124"></a>

## FAvaSequencePlaybackContext::RunChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackContext.h, строка 81 · function

```
void FAvaSequencePlaybackContext::RunChildren(Func && InFunc,Params &&...InParams)
```

AST · строки 81–96

```
83 Если (bShouldRunChildren)
85   Объявляет — TArray<TWeakPtr<IAvaSequencePlaybackContext>> ContextsToRun = ChildrenWeak;
87   Цикл с условием — while (!ContextsToRun.IsEmpty())
89     Если (TSharedPtr<IAvaSequencePlaybackContext> Child = ContextsToRun.Pop().Pin())
91       Вызывает (*Child.*InFunc)(Forward<Params>(InParams)...)
92       Вызывает ContextsToRun.Append(Child->GetChildrenInContext())
```

<a id="sym-845125"></a>

## UAvaSequencePlayer::UAvaSequencePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlayer.cpp, строка 17 · function

```
UAvaSequencePlayer::UAvaSequencePlayer(const FObjectInitializer & InObjectInitializer)
```

AST · строки 17–26

```
18 Инициализирует — : ULevelSequencePlayer(InObjectInitializer)
20 Если (!IsTemplate())
22   Вызывает OnNativeFinished.BindUObject(this, &UAvaSequencePlayer::NotifySequenceFinished)
24   Вызывает OnPause.AddDynamic(this, &UAvaSequencePlayer::NotifySequencePaused)
```

<a id="sym-845126"></a>

## UAvaSequencePlayer::InitSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlayer.cpp, строка 28 · function

```
void UAvaSequencePlayer::InitSequence(UAvaSequence * InSequence,IAvaSequencePlaybackObject * InPlaybackObject,ULevel * InLevel,const FLevelSequenceCameraSettings & InCameraSettings)
```

AST · строки 28–35

```
30 Вызывает check(InSequence)
31 Вызывает Super::Initialize(InSequence, InLevel, InCameraSettings)
32 Записывает в SequenceController значение UAvaSequenceSubsystem::CreateSequenceController(*InSequence, InPlaybackObject)
33 Записывает в PlaybackObjectWeak значение InPlaybackObject
34 Записывает в PlaybackLevelWeak значение InLevel
```

<a id="sym-845127"></a>

## UAvaSequencePlayer::GetAvaSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlayer.cpp, строка 37 · function

```
UAvaSequence * UAvaSequencePlayer::GetAvaSequence() const
```

AST · строки 37–40

```
39 Возвращает Cast<UAvaSequence>(Sequence)
```

<a id="sym-845128"></a>

## UAvaSequencePlayer::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlayer.cpp, строка 42 · function

```
IAvaSequencePlaybackObject * UAvaSequencePlayer::GetPlaybackObject() const
```

Возвращает результат PlaybackObjectWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает PlaybackObjectWeak.Get()
```

<a id="sym-845129"></a>

## UAvaSequencePlayer::GetGlobalTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlayer.cpp, строка 47 · function

```
FQualifiedFrameTime UAvaSequencePlayer::GetGlobalTime() const
```

AST · строки 47–51

```
49 Объявляет — FFrameTime RootTime = ConvertFrameTime(PlayPosition.GetCurrentPosition(), PlayPosition.GetInputRate(), PlayPosition.GetOutputRate());
50 Возвращает FQualifiedFrameTime(RootTime, PlayPosition.GetOutputRate())
```

<a id="sym-845130"></a>

## UAvaSequencePlayer::SetPlaySettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlayer.cpp, строка 53 · function

```
void UAvaSequencePlayer::SetPlaySettings(const FAvaSequencePlayParams & InPlaySettings)
```

AST · строки 53–95

```
55 Объявляет — UAvaSequence* PlaybackSequence = Cast<UAvaSequence>(Sequence);
56 Если (!PlaybackSequence)
58   Завершает вызов без значения
61 Объявляет — UMovieScene* MovieScene = PlaybackSequence->GetMovieScene();
62 Если (!MovieScene)
64   Завершает вызов без значения
67 Записывает в bReversePlayback значение InPlaySettings.PlayMode == EAvaSequencePlayMode::Reverse
69 Объявляет — const double TotalDuration = MovieScene->GetTickResolution().AsSeconds(MovieScene->GetPlaybackRange().Size<FFrameNumber>());
70 Объявляет — double StartTimeSeconds = InPlaySettings.Start.ToSeconds(*PlaybackSequence, *MovieScene, 0.0);
71 Объявляет — double EndTimeSeconds = InPlaySettings.End.ToSeconds(*PlaybackSequence, *MovieScene, TotalDuration);
74 Записывает в StartTimeSeconds значение FMath::Min(StartTimeSeconds, EndTimeSeconds)
75 Записывает в EndTimeSeconds значение FMath::Max(StartTimeSeconds, EndTimeSeconds)
77 Объявляет — double DurationSeconds = FMath::Abs(EndTimeSeconds - StartTimeSeconds);
80 Записывает в DurationSeconds значение FMath::Max(DurationSeconds, PlayPosition.GetInputRate().AsSeconds(FFrameNumber(1)))
82 Если (bReversePlayback)
84   Записывает в StartTimeSeconds значение EndTimeSeconds - DurationSeconds
87 Вызывает SetTimeRange(StartTimeSeconds, DurationSeconds)
89 Записывает в PlaybackSettings значение FMovieSceneSequencePlaybackSettings()
90 Записывает в PlaybackSettings.PlayRate значение InPlaySettings.AdvancedSettings.PlaybackSpeed
91 Записывает в PlaybackSettings.LoopCount.Value значение InPlaySettings.AdvancedSettings.LoopCount
92 Записывает в PlaybackSettings.FinishCompletionStateOverride значение InPlaySettings.AdvancedSettings.bRestoreState ? EMovieSceneCompletionModeOverride::ForceRestoreState : EMovieSceneCompletionModeOverride::ForceKeepState
```

<a id="sym-845131"></a>

## UAvaSequencePlayer::PlaySequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlayer.cpp, строка 97 · function

```
void UAvaSequencePlayer::PlaySequence()
```

AST · строки 97–107

```
99 Если (NeedsQueueLatentAction())
101   Вызывает QueueLatentAction(FMovieSceneSequenceLatentActionDelegate::CreateUObject(this, &UAvaSequencePlayer::PlaySequence))
102   Завершает вызов без значения
105 Вызывает PlayPosition.Reset(StartTime)
106 Вызывает PlayInternal()
```

<a id="sym-845132"></a>

## UAvaSequencePlayer::ContinueSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlayer.cpp, строка 109 · function

```
void UAvaSequencePlayer::ContinueSequence()
```

AST · строки 109–118

```
111 Если (NeedsQueueLatentAction())
113   Вызывает QueueLatentAction(FMovieSceneSequenceLatentActionDelegate::CreateUObject(this, &UAvaSequencePlayer::ContinueSequence))
114   Завершает вызов без значения
117 Вызывает PlayInternal()
```

<a id="sym-845133"></a>

## UAvaSequencePlayer::JumpTo

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlayer.cpp, строка 120 · function

```
void UAvaSequencePlayer::JumpTo(FFrameTime InJumpToFrame,bool bInEvaluate)
```

AST · строки 120–138

```
122 Если (NeedsQueueLatentAction())
124   Вызывает QueueLatentAction(FMovieSceneSequenceLatentActionDelegate::CreateUObject(this, &UAvaSequencePlayer::JumpTo, InJumpToFrame, bInEvaluate))
125   Завершает вызов без значения
128 Записывает в InJumpToFrame значение ConvertFrameTime(InJumpToFrame, GetTickResolution(), GetDisplayRate())
130 Если (bInEvaluate)
132   Объявляет — constexpr bool bHasJumped = true;
133   Вызывает UpdateTimeCursorPosition(InJumpToFrame, EUpdatePositionMethod::Jump, bHasJumped)
136 Вызывает PlayPosition.JumpTo(InJumpToFrame)
137 Вызывает TimeController->Reset(GetCurrentTime())
```

<a id="sym-845134"></a>

## UAvaSequencePlayer::GetTickResolution

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlayer.cpp, строка 140 · function

```
FFrameRate UAvaSequencePlayer::GetTickResolution() const
```

AST · строки 140–143

```
142 Возвращает Sequence && Sequence->GetMovieScene() ? Sequence->GetMovieScene()->GetTickResolution() : FFrameRate()
```

<a id="sym-845135"></a>

## UAvaSequencePlayer::Cleanup

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlayer.cpp, строка 145 · function

```
void UAvaSequencePlayer::Cleanup()
```

AST · строки 145–152

```
147 Если (ensureAlwaysMsgf(!IsEvaluating(), TEXT("Calling UAvaSequencePlayer::Cleanup while still evaluating is not allowed!")))
149   Вызывает Stop()
150   Вызывает TearDown()
```

<a id="sym-845136"></a>

## UAvaSequencePlayer::OnStartedPlaying

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlayer.cpp, строка 154 · function

```
void UAvaSequencePlayer::OnStartedPlaying()
```

AST · строки 154–158

```
156 Вызывает Super::OnStartedPlaying()
157 Вызывает NotifySequenceStarted()
```

<a id="sym-845137"></a>

## UAvaSequencePlayer::OnStopped

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlayer.cpp, строка 160 · function

```
void UAvaSequencePlayer::OnStopped()
```

AST · строки 160–170

```
162 Вызывает Super::OnStopped()
165 Вызывает NotifySequenceFinished()
169 Вызывает QueueLatentAction(FMovieSceneSequenceLatentActionDelegate::CreateUObject(this, &UAvaSequencePlayer::Cleanup))
```

<a id="sym-845138"></a>

## UAvaSequencePlayer::TickFromSequenceTickManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlayer.cpp, строка 172 · function

```
void UAvaSequencePlayer::TickFromSequenceTickManager(float InDeltaSeconds,FMovieSceneEntitySystemRunner * InRunner)
```

AST · строки 172–180

```
174 Если (ensure(SequenceController.IsValid()))
176   Объявляет — const FFrameTime DeltaFrameTime = CalculateDeltaFrameTime(InDeltaSeconds);
177   Вызывает SequenceController->Tick(FAvaSequencePlayerVariant(this), DeltaFrameTime, InDeltaSeconds)
179 Вызывает Super::TickFromSequenceTickManager(InDeltaSeconds, InRunner)
```

<a id="sym-845139"></a>

## UAvaSequencePlayer::OnCameraCutUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlayer.cpp, строка 182 · function

```
void UAvaSequencePlayer::OnCameraCutUpdated(const UE::MovieScene::FOnCameraCutUpdatedParams & InCameraCutParams)
```

AST · строки 182–190

```
184 Вызывает Super::OnCameraCutUpdated(InCameraCutParams)
186 Если (IAvaSequencePlaybackObject* const PlaybackObject = GetPlaybackObject())
188   Вызывает PlaybackObject->UpdateCameraCut(InCameraCutParams)
```

<a id="sym-845140"></a>

## UAvaSequencePlayer::CalculateDeltaFrameTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlayer.cpp, строка 192 · function

```
FFrameTime UAvaSequencePlayer::CalculateDeltaFrameTime(float InDeltaSeconds) const
```

AST · строки 192–199

```
194 Если (IsReversed())
196   Обновляет InDeltaSeconds операцией *= с -1.0
198 Возвращает InDeltaSeconds * GetPlayRate() * GetTickResolution()
```

<a id="sym-845141"></a>

## UAvaSequencePlayer::NotifySequenceStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlayer.cpp, строка 201 · function

```
void UAvaSequencePlayer::NotifySequenceStarted()
```

AST · строки 201–204

```
203 Вызывает OnSequenceStartedDelegate.Broadcast(this, GetAvaSequence())
```

<a id="sym-845142"></a>

## UAvaSequencePlayer::NotifySequencePaused

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlayer.cpp, строка 206 · function

```
void UAvaSequencePlayer::NotifySequencePaused()
```

AST · строки 206–209

```
208 Вызывает OnSequencePausedDelegate.Broadcast(this, GetAvaSequence())
```

<a id="sym-845143"></a>

## UAvaSequencePlayer::NotifySequenceFinished

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlayer.cpp, строка 211 · function

```
void UAvaSequencePlayer::NotifySequenceFinished()
```

AST · строки 211–214

```
213 Вызывает OnSequenceFinishedDelegate.Broadcast(this, GetAvaSequence())
```

<a id="sym-845144"></a>

## FAvaSequenceTime::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceShared.cpp, строка 7 · function

```
bool FAvaSequenceTime::Serialize(FArchive & Ar)
```

AST · строки 7–33

```
9 Вызывает Ar.UsingCustomVersion(FAvaSequenceVersion::GUID)
11 Объявляет — UScriptStruct* ScriptStruct = FAvaSequenceTime::StaticStruct();
12 Вызывает ScriptStruct->SerializeTaggedProperties(Ar, reinterpret_cast<uint8*>(this), ScriptStruct, nullptr)
14 Если (Ar.IsLoading() && Ar.CustomVer(FAvaSequenceVersion::GUID) < FAvaSequenceVersion::SequenceTimeConstraintOption)
16   Выбор ветви — switch (TimeType)
18     Ветка EAvaSequenceTimeType::Frame
19       Записывает в bHasTimeConstraint значение Frame >= 0
20       Выходит из ближайшего цикла или switch — break;
22     Ветка EAvaSequenceTimeType::Seconds
23       Записывает в bHasTimeConstraint значение Seconds >= 0.0
24       Выходит из ближайшего цикла или switch — break;
26     Ветка EAvaSequenceTimeType::Mark
27       Записывает в bHasTimeConstraint значение !MarkLabel.IsEmpty()
28       Выходит из ближайшего цикла или switch — break;
32 Возвращает true
```

<a id="sym-845145"></a>

## FAvaSequenceTime::ToSeconds

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceShared.cpp, строка 35 · function

```
double FAvaSequenceTime::ToSeconds(const UAvaSequence & InSequence,const UMovieScene & InMovieScene,double InDefaultTime) const
```

AST · строки 35–61

```
37 Если (!bHasTimeConstraint)
39   Возвращает InDefaultTime
42 Выбор ветви — switch (TimeType)
44   Ветка EAvaSequenceTimeType::Frame
45     Возвращает InMovieScene.GetDisplayRate().AsSeconds(FFrameTime(Frame, SubFrame))
47   Ветка EAvaSequenceTimeType::Seconds
48     Возвращает Seconds
50   Ветка EAvaSequenceTimeType::Mark
52     Объявляет — FAvaMark Mark;
53     Если (InSequence.GetMark(MarkLabel, Mark) && !Mark.Frames.IsEmpty())
55       Возвращает InMovieScene.GetTickResolution().AsSeconds(Mark.Frames[0])
60 Возвращает InDefaultTime
```

<a id="sym-845146"></a>

## UAvaSequenceSubsystem::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceSubsystem.cpp, строка 24 · function

```
UAvaSequenceSubsystem * UAvaSequenceSubsystem::Get(UObject * InPlaybackContext)
```

AST · строки 24–38

```
26 Если (!IsValid(InPlaybackContext))
28   Возвращает nullptr
31 Объявляет — UWorld* const World = InPlaybackContext->GetWorld();
32 Если (!IsValid(World))
34   Возвращает nullptr
37 Возвращает World->GetSubsystem<UAvaSequenceSubsystem>()
```

<a id="sym-845147"></a>

## UAvaSequenceSubsystem::CreateSequenceController

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceSubsystem.cpp, строка 40 · function

```
TSharedRef<IAvaSequenceController> UAvaSequenceSubsystem::CreateSequenceController(UAvaSequence & InSequence,IAvaSequencePlaybackObject * InPlaybackObject)
```

AST · строки 40–43

```
42 Возвращает MakeShared<FAvaSequenceController>(InSequence, InPlaybackObject)
```

<a id="sym-845148"></a>

## UAvaSequenceSubsystem::FindOrCreatePlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceSubsystem.cpp, строка 45 · function

```
IAvaSequencePlaybackObject * UAvaSequenceSubsystem::FindOrCreatePlaybackObject(ULevel * InLevel,IAvaSequenceProvider & InSequenceProvider)
```

AST · строки 45–75

```
47 Если (!EnsureLevelIsAppropriate(InLevel))
49   Возвращает nullptr
52 Если (IAvaSequencePlaybackObject* ExistingPlaybackObject = FindPlaybackObject(InLevel))
55   Если (AAvaSequencePlaybackActor* ExistingPlaybackActor = Cast<AAvaSequencePlaybackActor>(ExistingPlaybackObject))
57     Вызывает ExistingPlaybackActor->SetSequenceProvider(InSequenceProvider)
60   Возвращает ExistingPlaybackObject
64 Объявляет — FActorSpawnParameters SpawnParameters;
65 Записывает в SpawnParameters.OverrideLevel значение InLevel
66 Ветка препроцессора — #if WITH_EDITOR
67   Записывает в SpawnParameters.bHideFromSceneOutliner значение true
70 Объявляет — AAvaSequencePlaybackActor* PlaybackActor = InLevel->OwningWorld->SpawnActor<AAvaSequencePlaybackActor>(SpawnParameters);
71 Вызывает check(PlaybackActor)
73 Вызывает PlaybackActor->SetSequenceProvider(InSequenceProvider)
74 Возвращает PlaybackActor
```

<a id="sym-845149"></a>

## UAvaSequenceSubsystem::FindPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceSubsystem.cpp, строка 77 · function

```
IAvaSequencePlaybackObject * UAvaSequenceSubsystem::FindPlaybackObject(ULevel * InLevel) const
```

AST · строки 77–101

```
79 Если (!EnsureLevelIsAppropriate(InLevel))
81   Возвращает nullptr
85 Объявляет — AAvaSequencePlaybackActor* PlaybackActor;
86 Если (InLevel->Actors.FindItemByClass(&PlaybackActor))
88   Возвращает PlaybackActor
91 Перебор — for (const TWeakInterfacePtr<IAvaSequencePlaybackObject>& PlaybackObjectWeak : PlaybackObjects)
93   Объявляет — IAvaSequencePlaybackObject* PlaybackObject = PlaybackObjectWeak.Get();
94   Если (PlaybackObject && PlaybackObject->GetPlaybackLevel() == InLevel)
96     Возвращает PlaybackObject
100 Возвращает nullptr
```

<a id="sym-845150"></a>

## UAvaSequenceSubsystem::AddPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceSubsystem.cpp, строка 103 · function

```
void UAvaSequenceSubsystem::AddPlaybackObject(IAvaSequencePlaybackObject * InPlaybackObject)
```

Передаёт управление PlaybackObjects.AddUnique с аргументами InPlaybackObject. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает PlaybackObjects.AddUnique(InPlaybackObject)
```

<a id="sym-845151"></a>

## UAvaSequenceSubsystem::RemovePlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceSubsystem.cpp, строка 108 · function

```
void UAvaSequenceSubsystem::RemovePlaybackObject(IAvaSequencePlaybackObject * InPlaybackObject)
```

Передаёт управление PlaybackObjects.Remove с аргументами InPlaybackObject. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает PlaybackObjects.Remove(InPlaybackObject)
```

<a id="sym-845152"></a>

## UAvaSequenceSubsystem::FindSequenceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceSubsystem.cpp, строка 113 · function

```
IAvaSequenceProvider * UAvaSequenceSubsystem::FindSequenceProvider(const ULevel * InLevel) const
```

AST · строки 113–120

```
115 Если (const TWeakInterfacePtr<IAvaSequenceProvider>* SequenceProvider = SequenceProviders.Find(InLevel))
117   Возвращает SequenceProvider->Get()
119 Возвращает nullptr
```

<a id="sym-845153"></a>

## UAvaSequenceSubsystem::RegisterSequenceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceSubsystem.cpp, строка 122 · function

```
void UAvaSequenceSubsystem::RegisterSequenceProvider(const ULevel * InLevel,IAvaSequenceProvider * InSequenceProvider)
```

AST · строки 122–125

```
124 Записывает в SequenceProviders.FindOrAdd(InLevel) значение InSequenceProvider
```

<a id="sym-845154"></a>

## UAvaSequenceSubsystem::UnregisterSequenceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceSubsystem.cpp, строка 127 · function

```
bool UAvaSequenceSubsystem::UnregisterSequenceProvider(const ULevel * InLevel,IAvaSequenceProvider * InSequenceProvider)
```

AST · строки 127–138

```
129 Если (TWeakInterfacePtr<IAvaSequenceProvider>* SequenceProvider = SequenceProviders.Find(InLevel))
131   Если (*SequenceProvider == InSequenceProvider)
133     Вызывает SequenceProviders.Remove(InLevel)
134     Возвращает true
137 Возвращает false
```

<a id="sym-845155"></a>

## UAvaSequenceSubsystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceSubsystem.cpp, строка 140 · function

```
bool UAvaSequenceSubsystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

AST · строки 140–144

```
142 Объявляет — const bool bDisallowedWorld = UE::AvaSequence::Private::GUnsupportedWorlds.Contains(InWorldType);
143 Возвращает !bDisallowedWorld
```

<a id="sym-845156"></a>

## UAvaSequenceSubsystem::EnsureLevelIsAppropriate

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceSubsystem.cpp, строка 146 · function

```
bool UAvaSequenceSubsystem::EnsureLevelIsAppropriate(ULevel * & InLevel) const
```

AST · строки 146–162

```
148 Объявляет — UWorld* const World = GetWorld();
149 Если (!World)
151   Возвращает false
155 Если (!InLevel)
157   Записывает в InLevel значение World->PersistentLevel
161 Возвращает InLevel && ensureAlways(InLevel->OwningWorld == World)
```

<a id="sym-845157"></a>

## FAvaSequenceVersion::FAvaSequenceVersion

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceVersion.h, строка 10 · prototype

```
FAvaSequenceVersion::FAvaSequenceVersion()
```

Явное объявление · строки 10–10

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-845158"></a>

## UAvaSequenceDirector::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Director/AvaSequenceDirector.cpp, строка 10 · function

```
TScriptInterface<IAvaSequencePlaybackObject> UAvaSequenceDirector::GetPlaybackObject() const
```

AST · строки 10–20

```
12 Если (PlaybackObjectInterfaceWeak.IsValid())
14   Возвращает PlaybackObjectInterfaceWeak.ToScriptInterface()
18 Вызывает const_cast<UAvaSequenceDirector*>(this)->UpdatePlaybackObject()
19 Возвращает PlaybackObjectInterfaceWeak.ToScriptInterface()
```

<a id="sym-845159"></a>

## UAvaSequenceDirector::UpdatePlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Director/AvaSequenceDirector.cpp, строка 22 · function

```
void UAvaSequenceDirector::UpdatePlaybackObject()
```

AST · строки 22–34

```
24 Объявляет — UAvaSequencePlayer* SequencePlayer = SequencePlayerWeak.Get();
25 Если (!SequencePlayer)
27   Завершает вызов без значения
30 Если (IAvaSequencePlaybackObject* PlaybackObjectInterface = SequencePlayer->GetPlaybackObject())
32   Записывает в PlaybackObjectInterfaceWeak значение PlaybackObjectInterface
```

<a id="sym-845160"></a>

## UAvaSequenceDirector::UpdateProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Director/AvaSequenceDirector.cpp, строка 36 · function

```
void UAvaSequenceDirector::UpdateProperties()
```

AST · строки 36–42

```
38 Если (UAvaSequenceDirectorGeneratedClass* GeneratedClass = Cast<UAvaSequenceDirectorGeneratedClass>(GetClass()))
40   Вызывает GeneratedClass->UpdateProperties(this)
```

<a id="sym-845161"></a>

## UAvaSequenceDirector::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Director/AvaSequenceDirector.cpp, строка 44 · function

```
void UAvaSequenceDirector::PostLoad()
```

AST · строки 44–48

```
46 Вызывает Super::PostLoad()
47 Вызывает UpdateProperties()
```

<a id="sym-845162"></a>

## UAvaSequenceDirector::PostDuplicate

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Director/AvaSequenceDirector.cpp, строка 50 · function

```
void UAvaSequenceDirector::PostDuplicate(EDuplicateMode::Type InDuplicateMode)
```

AST · строки 50–54

```
52 Вызывает Super::PostDuplicate(InDuplicateMode)
53 Вызывает UpdateProperties()
```

<a id="sym-845163"></a>

## UAvaSequenceDirector::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Director/AvaSequenceDirector.cpp, строка 56 · function

```
void UAvaSequenceDirector::Initialize(IMovieScenePlayer & InPlayer,IAvaSequenceProvider * InSequenceProvider)
```

AST · строки 56–85

```
58 Объявляет — UAvaSequencePlayer* SequencePlayer = Cast<UAvaSequencePlayer>(InPlayer.AsUObject());
59 Записывает в SequencePlayerWeak значение SequencePlayer
61 Объявляет — IAvaSequencePlaybackObject* NewPlaybackObject = nullptr;
63 Если (SequencePlayer)
65   Записывает в NewPlaybackObject значение SequencePlayer->GetPlaybackObject()
67 Иначе
67   Если (InSequenceProvider)
69     Если (UAvaSequenceSubsystem* SequenceSubsystem = UAvaSequenceSubsystem::Get(InPlayer.GetPlaybackContext()))
71       Записывает в NewPlaybackObject значение SequenceSubsystem->FindOrCreatePlaybackObject(nullptr, *InSequenceProvider)
75 Если (NewPlaybackObject)
77   Записывает в PlaybackObjectInterfaceWeak значение NewPlaybackObject
79 Иначе
81   Записывает в PlaybackObjectInterfaceWeak значение nullptr
84 Вызывает UpdateProperties()
```

<a id="sym-845164"></a>

## UAvaSequenceDirector::PlaySequencesByLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Director/AvaSequenceDirector.cpp, строка 87 · function

```
void UAvaSequenceDirector::PlaySequencesByLabel(FName InSequenceLabel,FAvaSequencePlayParams InPlaySettings)
```

AST · строки 87–93

```
89 Если (IAvaSequencePlaybackObject* PlaybackObjectInterface = GetPlaybackObject().GetInterface())
91   Вызывает PlaybackObjectInterface->PlaySequencesByLabel(InSequenceLabel, MoveTemp(InPlaySettings))
```

<a id="sym-845165"></a>

## UAvaSequenceDirector::PlayScheduledSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Director/AvaSequenceDirector.cpp, строка 95 · function

```
void UAvaSequenceDirector::PlayScheduledSequences()
```

AST · строки 95–101

```
97 Если (IAvaSequencePlaybackObject* PlaybackObjectInterface = GetPlaybackObject().GetInterface())
99   Вызывает PlaybackObjectInterface->PlayScheduledSequences()
```

<a id="sym-845166"></a>

## UAvaSequenceDirectorBlueprint::GetSequenceInfos

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Director/AvaSequenceDirectorBlueprint.cpp, строка 7 · function

```
TConstArrayView<FAvaSequenceInfo> UAvaSequenceDirectorBlueprint::GetSequenceInfos()
```

AST · строки 7–11

```
9 Вызывает UpdateSequenceInfos()
10 Возвращает SequenceInfos
```

<a id="sym-845167"></a>

## UAvaSequenceDirectorBlueprint::GetBlueprintClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Director/AvaSequenceDirectorBlueprint.cpp, строка 14 · function

```
UClass * UAvaSequenceDirectorBlueprint::GetBlueprintClass() const
```

Возвращает результат UAvaSequenceDirectorGeneratedClass::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает UAvaSequenceDirectorGeneratedClass::StaticClass()
```

<a id="sym-845168"></a>

## UAvaSequenceDirectorBlueprint::GetReparentingRules

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Director/AvaSequenceDirectorBlueprint.cpp, строка 19 · function

```
void UAvaSequenceDirectorBlueprint::GetReparentingRules(TSet<const UClass * > & OutAllowedChildrenOfClasses,TSet<const UClass * > & OutDisallowedChildrenOfClasses) const
```

AST · строки 19–22

```
21 Вызывает OutAllowedChildrenOfClasses.Add(UAvaSequenceDirectorBlueprint::StaticClass())
```

<a id="sym-845169"></a>

## UAvaSequenceDirectorBlueprint::UpdateSequenceInfos

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Director/AvaSequenceDirectorBlueprint.cpp, строка 25 · function

```
void UAvaSequenceDirectorBlueprint::UpdateSequenceInfos()
```

AST · строки 25–61

```
27 Объявляет — UAvaSequence* OwningSequence = GetTypedOuter<UAvaSequence>();
28 Если (!OwningSequence)
30   Завершает вызов без значения
33 Объявляет — IAvaSequenceProvider* SequenceProvider = OwningSequence->GetSequenceProvider();
34 Если (!SequenceProvider)
36   Завершает вызов без значения
40 Объявляет — UObject* SequenceProviderObject = SequenceProvider->ToUObject();
41 Если (SequenceProviderObject && !SequenceProviderObject->HasAllFlags(RF_LoadCompleted))
43   Завершает вызов без значения
46 Объявляет — const TArray<TObjectPtr<UAvaSequence>>& Sequences = SequenceProvider->GetSequences();
47 Вызывает SequenceInfos.Empty(Sequences.Num())
49 Перебор — for (UAvaSequence* Sequence : ReverseIterate(Sequences))
51   Если (!IsValid(Sequence))
53     Переходит к следующей итерации — continue;
56   Объявляет — FAvaSequenceInfo Info;
57   Записывает в Info.SequenceName значение Sequence->GetFName()
58   Записывает в Info.Sequence значение Sequence
59   Вызывает SequenceInfos.Add(MoveTemp(Info))
```

<a id="sym-845170"></a>

## UAvaSequenceDirectorGeneratedClass::UpdateProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Director/AvaSequenceDirectorGeneratedClass.cpp, строка 7 · function

```
void UAvaSequenceDirectorGeneratedClass::UpdateProperties(UAvaSequenceDirector * InDirector)
```

AST · строки 7–35

```
9 Если (!InDirector)
11   Завершает вызов без значения
14 Объявляет — TMap<FName, FSoftObjectProperty*> PropertyMap;
16 Перебор — for (FSoftObjectProperty* Property : TFieldRange<FSoftObjectProperty>(this))
18   Вызывает check(Property)
20   Вызывает ensureMsgf(!PropertyMap.Contains(Property->GetFName()) , TEXT("There are properties with the same name: '%s'"), *Property->GetName())
23   Вызывает PropertyMap.Add(Property->GetFName(), Property)
26 Перебор — for (const FAvaSequenceInfo& Info : SequenceInfos)
29   Если (FSoftObjectProperty* const* Property = PropertyMap.Find(Info.SequenceName))
31     Вызывает check(*Property)
32     Вызывает (*Property)->SetObjectPropertyValue_InContainer(InDirector, Info.Sequence.Get())
```

<a id="sym-845171"></a>

## FAvaMark::FAvaMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMark.cpp, строка 6 · function

```
FAvaMark::FAvaMark(const FMovieSceneMarkedFrame & InMarkedFrame)
```

AST · строки 6–10

```
7 Инициализирует — : Label(InMarkedFrame.Label) , Frames({InMarkedFrame.FrameNumber.Value})
9 Пустое тело функции.
```

<a id="sym-845172"></a>

## FAvaMark::FAvaMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMark.cpp, строка 12 · function

```
FAvaMark::FAvaMark(const FString & InLabel)
```

AST · строки 12–15

```
13 Инициализирует — : Label(InLabel)
14 Пустое тело функции.
```

<a id="sym-845173"></a>

## FAvaMark::FAvaMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMark.cpp, строка 17 · function

```
FAvaMark::FAvaMark(const FStringView & InLabel)
```

AST · строки 17–20

```
18 Инициализирует — : Label(InLabel)
19 Пустое тело функции.
```

<a id="sym-845174"></a>

## FAvaMark::CopyFromMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMark.cpp, строка 22 · function

```
void FAvaMark::CopyFromMark(const FAvaMark & InOther)
```

AST · строки 22–31

```
24 Объявляет — FString OriginalLabel = MoveTemp(Label);
25 Объявляет — TArray<int32> OriginalFrames = MoveTemp(Frames);
27 Записывает в *this значение InOther
29 Записывает в Label значение MoveTemp(OriginalLabel)
30 Записывает в Frames значение MoveTemp(OriginalFrames)
```

<a id="sym-845175"></a>

## FAvaMarkRole_Jump::Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMarkRole_Jump.cpp, строка 7 · function

```
EAvaMarkRoleReply FAvaMarkRole_Jump::Execute()
```

AST · строки 7–88

```
9 Объявляет — const TSet<FAvaMark> Marks = Context->GetAllMarks();
10 Объявляет — const FAvaMark& SourceMark = Context->GetMark();
12 Объявляет — const FAvaMark* const Mark = Marks.Find(SourceMark.JumpLabel);
14 Если (!Mark)
16   Возвращает EAvaMarkRoleReply::NotExecuted
19 Объявляет — int32 NextFrameIndex = INDEX_NONE;
20 Объявляет — int32 MinDeltaFrame = TNumericLimits<int32>::Max();
22 Объявляет — EAvaMarkDirection CheckDirection = EAvaMarkDirection::Both;
24 Выбор ветви — switch (SourceMark.SearchDirection)
26   Ветка EAvaMarkSearchDirection::All
27     Записывает в CheckDirection значение EAvaMarkDirection::Both
28     Выходит из ближайшего цикла или switch — break;
30   Ветка EAvaMarkSearchDirection::SameDirection
31     Записывает в CheckDirection значение Context->IsPlayingForwards() ? EAvaMarkDirection::Forwards : EAvaMarkDirection::Backwards
34     Выходит из ближайшего цикла или switch — break;
36   Ветка EAvaMarkSearchDirection::OppositeDirection
37     Записывает в CheckDirection значение Context->IsPlayingForwards() ? EAvaMarkDirection::Backwards : EAvaMarkDirection::Forwards
40     Выходит из ближайшего цикла или switch — break;
42   Ветка EAvaMarkSearchDirection::AbsoluteForwards
43     Записывает в CheckDirection значение EAvaMarkDirection::Forwards
44     Выходит из ближайшего цикла или switch — break;
46   Ветка EAvaMarkSearchDirection::AbsoluteBackwards
47     Записывает в CheckDirection значение EAvaMarkDirection::Backwards
48     Выходит из ближайшего цикла или switch — break;
52 Объявляет — const TArray<int32>& Frames = Mark->Frames;
55 Цикл — for (int32 Index = 0; Index < Frames.Num(); ++Index)
57   Объявляет — int32 DeltaFrame = Frames[Index] - Context->GetMarkedFrame().FrameNumber.Value;
59   Если (CheckDirection == EAvaMarkDirection::Forwards && DeltaFrame < 0)
61     Переходит к следующей итерации — continue;
64   Если (CheckDirection == EAvaMarkDirection::Backwards && DeltaFrame > 0)
66     Переходит к следующей итерации — continue;
69   Записывает в DeltaFrame значение FMath::Abs(DeltaFrame)
72   Если (DeltaFrame != 0 && DeltaFrame < MinDeltaFrame)
74     Записывает в MinDeltaFrame значение DeltaFrame
75     Записывает в NextFrameIndex значение Index
79 Если (NextFrameIndex != INDEX_NONE)
81   Объявляет — constexpr bool bEvaluateJumpedFrames = false;
82   Вызывает Context->JumpToSelf()
83   Вызывает Context->JumpTo(Frames[NextFrameIndex], bEvaluateJumpedFrames)
84   Возвращает EAvaMarkRoleReply::Executed
87 Возвращает EAvaMarkRoleReply::NotExecuted
```

<a id="sym-845176"></a>

## FAvaMarkRole_Jump::~FAvaMarkRole_Jump

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMarkRole_Jump.h, строка 10 · prototype

```
FAvaMarkRole_Jump::~FAvaMarkRole_Jump()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-845177"></a>

## FAvaMarkRole_Jump::GetRole

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMarkRole_Jump.h, строка 13 · function

```
EAvaMarkRole FAvaMarkRole_Jump::GetRole() const
```

AST · строки 13–13

```
13 Возвращает EAvaMarkRole::Jump
```

<a id="sym-845178"></a>

## FAvaMarkRole_Jump::Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMarkRole_Jump.h, строка 14 · prototype

```
EAvaMarkRoleReply FAvaMarkRole_Jump::Execute()
```

[Разбор связанной реализации](symbols-0846.md#sym-845175)

<a id="sym-845179"></a>

## FAvaMarkRole_Pause::~FAvaMarkRole_Pause

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMarkRole_Pause.cpp, строка 5 · function

```
FAvaMarkRole_Pause::~FAvaMarkRole_Pause()
```

Передаёт управление FAvaMarkRole_Pause::Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5–8

```
7 Вызывает FAvaMarkRole_Pause::Reset()
```

<a id="sym-845180"></a>

## FAvaMarkRole_Pause::Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMarkRole_Pause.cpp, строка 10 · function

```
EAvaMarkRoleReply FAvaMarkRole_Pause::Execute()
```

AST · строки 10–29

```
12 Объявляет — const FAvaMark& Mark = Context->GetMark();
13 Если (Mark.PauseTime > 0.f)
15   Вызывает Reset()
17   Вызывает Context->JumpToSelf()
18   Вызывает Context->Pause()
20   Записывает в TickerHandle значение Context->GetTicker().AddTicker(FTickerDelegate::CreateSP(this, &FAvaMarkRole_Pause::Unpause) , Mark.PauseTime)
23   Записывает в PauseStartFrame значение Context->GetGlobalTime().FrameNumber
25   Возвращает EAvaMarkRoleReply::Executed
28 Возвращает EAvaMarkRoleReply::NotExecuted
```

<a id="sym-845181"></a>

## FAvaMarkRole_Pause::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMarkRole_Pause.cpp, строка 31 · function

```
void FAvaMarkRole_Pause::Reset()
```

AST · строки 31–38

```
33 Если (TickerHandle.IsValid() && Context.IsValid())
35   Вызывает Context->GetTicker().RemoveTicker(TickerHandle)
36   Вызывает TickerHandle.Reset()
```

<a id="sym-845182"></a>

## FAvaMarkRole_Pause::Unpause

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMarkRole_Pause.cpp, строка 40 · function

```
bool FAvaMarkRole_Pause::Unpause(float DeltaTime)
```

AST · строки 40–48

```
42 Если (Context->GetGlobalTime().FrameNumber == PauseStartFrame)
44   Вызывает Context->Continue()
46 Вызывает Reset()
47 Возвращает true
```

<a id="sym-845183"></a>

## FAvaMarkRole_Pause::GetRole

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMarkRole_Pause.h, строка 15 · function

```
EAvaMarkRole FAvaMarkRole_Pause::GetRole() const
```

AST · строки 15–15

```
15 Возвращает EAvaMarkRole::Pause
```

<a id="sym-845184"></a>

## FAvaMarkRole_Pause::Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMarkRole_Pause.h, строка 16 · prototype

```
EAvaMarkRoleReply FAvaMarkRole_Pause::Execute()
```

[Разбор связанной реализации](symbols-0846.md#sym-845180)

<a id="sym-845185"></a>

## FAvaMarkRole_Pause::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMarkRole_Pause.h, строка 17 · prototype

```
void FAvaMarkRole_Pause::Reset()
```

[Разбор связанной реализации](symbols-0846.md#sym-845181)

<a id="sym-845186"></a>

## FAvaMarkRole_Pause::Unpause

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMarkRole_Pause.h, строка 21 · prototype

```
bool FAvaMarkRole_Pause::Unpause(float DeltaTime)
```

[Разбор связанной реализации](symbols-0846.md#sym-845182)

<a id="sym-845187"></a>

## FAvaMarkRole_Reverse::Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMarkRole_Reverse.cpp, строка 5 · function

```
EAvaMarkRoleReply FAvaMarkRole_Reverse::Execute()
```

AST · строки 5–11

```
7 Вызывает Context->JumpToSelf()
8 Вызывает Context->Reverse()
9 Вызывает Context->Continue()
10 Возвращает EAvaMarkRoleReply::Executed
```

<a id="sym-845188"></a>

## FAvaMarkRole_Reverse::~FAvaMarkRole_Reverse

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMarkRole_Reverse.h, строка 10 · prototype

```
FAvaMarkRole_Reverse::~FAvaMarkRole_Reverse()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-845189"></a>

## FAvaMarkRole_Reverse::GetRole

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMarkRole_Reverse.h, строка 13 · function

```
EAvaMarkRole FAvaMarkRole_Reverse::GetRole() const
```

AST · строки 13–13

```
13 Возвращает EAvaMarkRole::Reverse
```

<a id="sym-845190"></a>

## FAvaMarkRole_Reverse::Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMarkRole_Reverse.h, строка 14 · prototype

```
EAvaMarkRoleReply FAvaMarkRole_Reverse::Execute()
```

[Разбор связанной реализации](symbols-0846.md#sym-845187)

<a id="sym-845191"></a>

## FAvaMarkRole_Stop::Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMarkRole_Stop.cpp, строка 6 · function

```
EAvaMarkRoleReply FAvaMarkRole_Stop::Execute()
```

AST · строки 6–11

```
8 Вызывает Context->JumpToSelf()
9 Вызывает Context->Pause()
10 Возвращает EAvaMarkRoleReply::Executed
```

<a id="sym-845192"></a>

## FAvaMarkRole_Stop::~FAvaMarkRole_Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMarkRole_Stop.h, строка 10 · prototype

```
FAvaMarkRole_Stop::~FAvaMarkRole_Stop()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-845193"></a>

## FAvaMarkRole_Stop::GetRole

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMarkRole_Stop.h, строка 13 · function

```
EAvaMarkRole FAvaMarkRole_Stop::GetRole() const
```

AST · строки 13–13

```
13 Возвращает EAvaMarkRole::Stop
```

<a id="sym-845194"></a>

## FAvaMarkRole_Stop::Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Marks/AvaMarkRole_Stop.h, строка 14 · prototype

```
EAvaMarkRoleReply FAvaMarkRole_Stop::Execute()
```

[Разбор связанной реализации](symbols-0846.md#sym-845191)

<a id="sym-845195"></a>

## FAvaTransitionContinueSequenceTask::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionContinueSequenceTask.cpp, строка 10 · function

```
FText FAvaTransitionContinueSequenceTask::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

AST · строки 10–24

```
12 Объявляет — const FInstanceDataType& InstanceData = InInstanceDataView.Get<FInstanceDataType>();
14 Объявляет — TArray<FText> AdditionalArgs;
15 Вызывает AdditionalArgs.Reserve(1)
16 Вызывает AdditionalArgs.Add(UEnum::GetDisplayValueAsText(InstanceData.WaitType))
18 Объявляет — const FText SequenceQueryText = GetSequenceQueryText(InstanceData, InFormatting);
19 Объявляет — const FText AddOnText = FText::Format(INVTEXT("( {0} )"), FText::Join(FText::FromString(TEXT(" | ")), AdditionalArgs));
21 Возвращает InFormatting == EStateTreeNodeFormatting::RichText ? FText::Format(LOCTEXT("DescRich", "Continue {0} <s>{1}</>"), SequenceQueryText, AddOnText) : FText::Format(LOCTEXT("Desc", "Continue {0} {1}"), SequenceQueryText, AddOnText)
```

<a id="sym-845196"></a>

## FAvaTransitionContinueSequenceTask::ExecuteSequenceTask

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionContinueSequenceTask.cpp, строка 27 · function

```
TArray<UAvaSequencePlayer * > FAvaTransitionContinueSequenceTask::ExecuteSequenceTask(FStateTreeExecutionContext & InContext) const
```

AST · строки 27–48

```
29 Объявляет — IAvaSequencePlaybackObject* PlaybackObject = GetPlaybackObject(InContext);
30 Если (!PlaybackObject)
32   Возвращает TArray<UAvaSequencePlayer*>()
35 Объявляет — const FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
37 Выбор ветви — switch (InstanceData.QueryType)
39   Ветка EAvaTransitionSequenceQueryType::Name
40     Возвращает PlaybackObject->ContinueSequencesByLabel(InstanceData.SequenceName)
42   Ветка EAvaTransitionSequenceQueryType::Tag
43     Возвращает PlaybackObject->ContinueSequencesByTag(InstanceData.SequenceTag, InstanceData.bPerformExactMatch)
46 Вызывает checkNoEntry()
47 Возвращает TArray<UAvaSequencePlayer*>()
```

<a id="sym-845197"></a>

## FAvaTransitionInitializeSequence::GetWaitType

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionInitializeSequence.cpp, строка 11 · function

```
EAvaTransitionSequenceWaitType FAvaTransitionInitializeSequence::GetWaitType(FStateTreeExecutionContext & InContext) const
```

AST · строки 11–14

```
13 Возвращает EAvaTransitionSequenceWaitType::NoWait
```

<a id="sym-845198"></a>

## FAvaTransitionInitializeSequence::ExecuteSequenceTask

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionInitializeSequence.cpp, строка 16 · function

```
TArray<UAvaSequencePlayer * > FAvaTransitionInitializeSequence::ExecuteSequenceTask(FStateTreeExecutionContext & InContext) const
```

AST · строки 16–39

```
18 Объявляет — IAvaSequencePlaybackObject* PlaybackObject = GetPlaybackObject(InContext);
19 Если (!PlaybackObject)
21   Возвращает TArray<UAvaSequencePlayer*>()
24 Объявляет — const FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
26 Объявляет — const FAvaSequencePlayParams PlaySettings = UAvaSequenceLibrary::MakeSingleFramePlaySettings(InstanceData.InitializeTime, InstanceData.PlayMode);
28 Выбор ветви — switch (InstanceData.QueryType)
30   Ветка EAvaTransitionSequenceQueryType::Name
31     Возвращает PlaybackObject->PlaySequencesByLabel(InstanceData.SequenceName, PlaySettings)
33   Ветка EAvaTransitionSequenceQueryType::Tag
34     Возвращает PlaybackObject->PlaySequencesByTag(InstanceData.SequenceTag, InstanceData.bPerformExactMatch, PlaySettings)
37 Вызывает checkNoEntry()
38 Возвращает TArray<UAvaSequencePlayer*>()
```

<a id="sym-845199"></a>

## FAvaTransitionPlaySequenceTask::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionPlaySequenceTask.cpp, строка 16 · function

```
FText FAvaTransitionPlaySequenceTask::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

AST · строки 16–31

```
18 Объявляет — const FInstanceDataType& InstanceData = InInstanceDataView.Get<FInstanceDataType>();
20 Объявляет — TArray<FText> AdditionalArgs;
21 Вызывает AdditionalArgs.Reserve(2)
22 Вызывает AdditionalArgs.Add(UEnum::GetDisplayValueAsText(InstanceData.PlaySettings.PlayMode))
23 Вызывает AdditionalArgs.Add(UEnum::GetDisplayValueAsText(InstanceData.WaitType))
25 Объявляет — const FText SequenceQueryText = GetSequenceQueryText(InstanceData, InFormatting);
26 Объявляет — const FText AddOnText = FText::Format(INVTEXT("( {0} )"), FText::Join(FText::FromString(TEXT(" | ")), AdditionalArgs));
28 Возвращает InFormatting == EStateTreeNodeFormatting::RichText ? FText::Format(LOCTEXT("DescRich", "Play {0} <s>{1}</>"), SequenceQueryText, AddOnText) : FText::Format(LOCTEXT("Desc", "Play {0} {1}"), SequenceQueryText, AddOnText)
```

<a id="sym-845200"></a>

## FAvaTransitionPlaySequenceTask::ExecuteSequenceTask

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionPlaySequenceTask.cpp, строка 34 · function

```
TArray<UAvaSequencePlayer * > FAvaTransitionPlaySequenceTask::ExecuteSequenceTask(FStateTreeExecutionContext & InContext) const
```

AST · строки 34–55

```
36 Объявляет — IAvaSequencePlaybackObject* PlaybackObject = GetPlaybackObject(InContext);
37 Если (!PlaybackObject)
39   Возвращает TArray<UAvaSequencePlayer*>()
42 Объявляет — const FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
44 Выбор ветви — switch (InstanceData.QueryType)
46   Ветка EAvaTransitionSequenceQueryType::Name
47     Возвращает PlaybackObject->PlaySequencesByLabel(InstanceData.SequenceName, InstanceData.PlaySettings)
49   Ветка EAvaTransitionSequenceQueryType::Tag
50     Возвращает PlaybackObject->PlaySequencesByTag(InstanceData.SequenceTag, InstanceData.bPerformExactMatch, InstanceData.PlaySettings)
53 Вызывает checkNoEntry()
54 Возвращает TArray<UAvaSequencePlayer*>()
```

<a id="sym-845201"></a>

## FAvaTransitionSequenceTask::GetWaitType

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionSequenceTask.cpp, строка 8 · function

```
EAvaTransitionSequenceWaitType FAvaTransitionSequenceTask::GetWaitType(FStateTreeExecutionContext & InContext) const
```

AST · строки 8–11

```
10 Возвращает InContext.GetInstanceData(*this).WaitType
```

<a id="sym-845202"></a>

## FAvaTransitionSequenceTaskBase::ExecuteSequenceTask

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionSequenceTaskBase.cpp, строка 15 · function

```
TArray<UAvaSequencePlayer * > FAvaTransitionSequenceTaskBase::ExecuteSequenceTask(FStateTreeExecutionContext & InContext) const
```

AST · строки 15–18

```
17 Возвращает TArray<UAvaSequencePlayer*>()
```

<a id="sym-845203"></a>

## FAvaTransitionSequenceTaskBase::IsSequenceQueryValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionSequenceTaskBase.cpp, строка 20 · function

```
bool FAvaTransitionSequenceTaskBase::IsSequenceQueryValid(const FInstanceDataType & InInstanceData) const
```

AST · строки 20–32

```
22 Выбор ветви — switch (InInstanceData.QueryType)
24   Ветка EAvaTransitionSequenceQueryType::Name
25     Возвращает !InInstanceData.SequenceName.IsNone()
27   Ветка EAvaTransitionSequenceQueryType::Tag
28     Возвращает InInstanceData.SequenceTag.IsValid()
30 Вызывает checkNoEntry()
31 Возвращает false
```

<a id="sym-845204"></a>

## FAvaTransitionSequenceTaskBase::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionSequenceTaskBase.cpp, строка 34 · function

```
IAvaSequencePlaybackObject * FAvaTransitionSequenceTaskBase::GetPlaybackObject(FStateTreeExecutionContext & InContext) const
```

AST · строки 34–40

```
36 Объявляет — const FAvaTransitionContext& TransitionContext = InContext.GetExternalData(TransitionContextHandle);
37 Объявляет — const UAvaSequenceSubsystem& SequenceSubsystem = InContext.GetExternalData(SequenceSubsystemHandle);
39 Возвращает FAvaTransitionSequenceUtils::GetPlaybackObject(TransitionContext, SequenceSubsystem)
```

<a id="sym-845205"></a>

## FAvaTransitionSequenceTaskBase::GetActiveSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionSequenceTaskBase.cpp, строка 42 · function

```
TArray<TWeakObjectPtr<UAvaSequence>> FAvaTransitionSequenceTaskBase::GetActiveSequences(TConstArrayView<UAvaSequencePlayer * > InSequencePlayers) const
```

AST · строки 42–58

```
44 Объявляет — TArray<TWeakObjectPtr<UAvaSequence>> OutActiveSequences;
45 Вызывает OutActiveSequences.Reserve(InSequencePlayers.Num())
47 Вызывает Algo::TransformIf(InSequencePlayers, OutActiveSequences, [](UAvaSequencePlayer* InPlayer)->bool { return IsValid(InPlayer); }, [](UAvaSequencePlayer* InPlayer)->TWeakObjectPtr<UAvaSequence> { return TWeakObjectPtr<UAvaSequence>(InPlayer->GetAvaSequence()); })
57 Возвращает OutActiveSequences
```

<a id="sym-845206"></a>

## FAvaTransitionSequenceTaskBase::GetActiveSequences::__anonb57219af0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionSequenceTaskBase.cpp, строка 49 · function

```
bool FAvaTransitionSequenceTaskBase::GetActiveSequences::__anonb57219af0102(UAvaSequencePlayer* InPlayer)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — []
50 Возвращает IsValid(InPlayer)
```

<a id="sym-845207"></a>

## FAvaTransitionSequenceTaskBase::GetActiveSequences::__anonb57219af0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionSequenceTaskBase.cpp, строка 53 · function

```
TWeakObjectPtr<UAvaSequence> FAvaTransitionSequenceTaskBase::GetActiveSequences::__anonb57219af0202(UAvaSequencePlayer* InPlayer)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — []
54 Возвращает TWeakObjectPtr<UAvaSequence>(InPlayer->GetAvaSequence())
```

<a id="sym-845208"></a>

## FAvaTransitionSequenceTaskBase::WaitForActiveSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionSequenceTaskBase.cpp, строка 60 · function

```
EStateTreeRunStatus FAvaTransitionSequenceTaskBase::WaitForActiveSequences(FStateTreeExecutionContext & InContext) const
```

AST · строки 60–83

```
62 Объявляет — FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
64 Объявляет — EAvaTransitionSequenceWaitType WaitType = GetWaitType(InContext);
67 Если (WaitType == EAvaTransitionSequenceWaitType::NoWait)
69   Если (InstanceData.ActiveSequences.IsEmpty())
71     Возвращает EStateTreeRunStatus::Failed
73   Возвращает EStateTreeRunStatus::Succeeded
76 Объявляет — IAvaSequencePlaybackObject* PlaybackObject = GetPlaybackObject(InContext);
77 Если (!PlaybackObject)
79   Возвращает EStateTreeRunStatus::Failed
82 Возвращает FAvaTransitionSequenceUtils::UpdatePlayerRunStatus(*PlaybackObject, InstanceData.ActiveSequences, WaitType)
```

<a id="sym-845209"></a>

## FAvaTransitionSequenceTaskBase::StopActiveSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionSequenceTaskBase.cpp, строка 85 · function

```
void FAvaTransitionSequenceTaskBase::StopActiveSequences(FStateTreeExecutionContext & InContext) const
```

AST · строки 85–102

```
87 Объявляет — IAvaSequencePlaybackObject* PlaybackObject = GetPlaybackObject(InContext);
88 Если (!PlaybackObject)
90   Завершает вызов без значения
93 Объявляет — const FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
95 Перебор — for (const TWeakObjectPtr<UAvaSequence>& SequenceWeak : InstanceData.ActiveSequences)
97   Если (UAvaSequence* Sequence = SequenceWeak.Get())
99     Вызывает PlaybackObject->StopSequence(Sequence)
```

<a id="sym-845210"></a>

## FAvaTransitionSequenceTaskBase::GetSequenceQueryText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionSequenceTaskBase.cpp, строка 104 · function

```
FText FAvaTransitionSequenceTaskBase::GetSequenceQueryText(const FInstanceDataType & InInstanceData,EStateTreeNodeFormatting InFormatting) const
```

AST · строки 104–121

```
106 Выбор ветви — switch (InInstanceData.QueryType)
108   Ветка EAvaTransitionSequenceQueryType::Name
109     Возвращает InFormatting == EStateTreeNodeFormatting::RichText ? FText::Format(INVTEXT("'<b>{0}</>'"), FText::FromName(InInstanceData.SequenceName)) : FText::Format(INVTEXT("'{0}'"), FText::FromName(InInstanceData.SequenceName))
113   Ветка EAvaTransitionSequenceQueryType::Tag
114     Возвращает InFormatting == EStateTreeNodeFormatting::RichText ? FText::Format(LOCTEXT("SequenceQueryTagRich", "<s>tag</> '<b>{0}</>'"), FText::FromName(InInstanceData.SequenceTag.ToName())) : FText::Format(LOCTEXT("SequenceQueryTag", "tag '{0}'"), FText::FromName(InInstanceData.SequenceTag.ToName()))
119 Вызывает checkNoEntry()
120 Возвращает FText::GetEmpty()
```

<a id="sym-845211"></a>

## FAvaTransitionSequenceTaskBase::EnterState

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionSequenceTaskBase.cpp, строка 123 · function

```
EStateTreeRunStatus FAvaTransitionSequenceTaskBase::EnterState(FStateTreeExecutionContext & InContext,const FStateTreeTransitionResult & InTransition) const
```

AST · строки 123–140

```
125 Объявляет — FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
127 Если (!IsSequenceQueryValid(InstanceData))
129   Возвращает EStateTreeRunStatus::Failed
132 Объявляет — TArray<UAvaSequencePlayer*> SequencePlayers = ExecuteSequenceTask(InContext);
133 Если (SequencePlayers.IsEmpty())
135   Возвращает EStateTreeRunStatus::Succeeded
138 Записывает в InstanceData.ActiveSequences значение FAvaTransitionSequenceUtils::GetSequences(SequencePlayers)
139 Возвращает WaitForActiveSequences(InContext)
```

<a id="sym-845212"></a>

## FAvaTransitionSequenceTaskBase::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionSequenceTaskBase.cpp, строка 142 · function

```
EStateTreeRunStatus FAvaTransitionSequenceTaskBase::Tick(FStateTreeExecutionContext & InContext,const float InDeltaTime) const
```

Возвращает результат WaitForActiveSequences с аргументами InContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает WaitForActiveSequences(InContext)
```

<a id="sym-845213"></a>

## FAvaTransitionSequenceTaskBase::ExitState

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionSequenceTaskBase.cpp, строка 147 · function

```
void FAvaTransitionSequenceTaskBase::ExitState(FStateTreeExecutionContext & InContext,const FStateTreeTransitionResult & InTransition) const
```

AST · строки 147–153

```
149 Если (InTransition.CurrentRunStatus == EStateTreeRunStatus::Stopped)
151   Вызывает StopActiveSequences(InContext)
```

<a id="sym-845214"></a>

## FAvaTransitionSequenceTaskBase::Link

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionSequenceTaskBase.cpp, строка 155 · function

```
bool FAvaTransitionSequenceTaskBase::Link(FStateTreeLinker & InLinker)
```

AST · строки 155–160

```
157 Вызывает Super::Link(InLinker)
158 Вызывает InLinker.LinkExternalData(SequenceSubsystemHandle)
159 Возвращает true
```

<a id="sym-845215"></a>

## FAvaTransitionSequenceUtils::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionSequenceUtils.cpp, строка 11 · function

```
IAvaSequencePlaybackObject * FAvaTransitionSequenceUtils::GetPlaybackObject(const FAvaTransitionContext & InTransitionContext,const UAvaSequenceSubsystem & InSequenceSubsystem)
```

AST · строки 11–26

```
13 Объявляет — const FAvaTransitionScene* TransitionScene = InTransitionContext.GetTransitionScene();
14 Если (!TransitionScene)
16   Возвращает nullptr
19 Объявляет — ULevel* const Level = TransitionScene->GetLevel();
20 Если (!Level)
22   Возвращает nullptr
25 Возвращает InSequenceSubsystem.FindPlaybackObject(Level)
```

<a id="sym-845216"></a>

## FAvaTransitionSequenceUtils::UpdatePlayerRunStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionSequenceUtils.cpp, строка 28 · function

```
EStateTreeRunStatus FAvaTransitionSequenceUtils::UpdatePlayerRunStatus(const IAvaSequencePlaybackObject & InPlaybackObject,TArray<TWeakObjectPtr<UAvaSequence>> & InOutSequences,EAvaTransitionSequenceWaitType InWaitType)
```

AST · строки 28–50

```
30 Объявляет — bool bWaitUntilStop = InWaitType == EAvaTransitionSequenceWaitType::WaitUntilStop;
32 Вызывает InOutSequences.RemoveAll( [&InPlaybackObject, bWaitUntilStop](const TWeakObjectPtr<UAvaSequence>& InSequenceWeak) { UAvaSequencePlayer* SequencePlayer = InPlaybackObject.GetSequencePlayer(InSequenceWeak.Get()); // Remove if there's no Active Sequence Player for the given Sequence // Or if we are supposed to succeed on a stop point, return true // TODO: right now, a Temporal Pause Point will also be removed. The aim is to conditionally remove Stop Points only // (i.e. the points that pause the player indefinitely) return !SequencePlayer || (bWaitUntilStop && SequencePlayer->GetPlaybackStatus() == EMovieScenePlayerStatus::Paused); })
44 Если (InOutSequences.IsEmpty())
46   Возвращает EStateTreeRunStatus::Succeeded
49 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-845217"></a>

## FAvaTransitionSequenceUtils::UpdatePlayerRunStatus::__anon52fee2f20102

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionSequenceUtils.cpp, строка 34 · function

```
FAvaTransitionSequenceUtils::UpdatePlayerRunStatus::__anon52fee2f20102(const TWeakObjectPtr<UAvaSequence>& InSequenceWeak)
```

Лямбда AST · строки 34–41

```
33 Захват лямбды — [&InPlaybackObject, bWaitUntilStop]
35 Объявляет — UAvaSequencePlayer* SequencePlayer = InPlaybackObject.GetSequencePlayer(InSequenceWeak.Get());
40 Возвращает !SequencePlayer || (bWaitUntilStop && SequencePlayer->GetPlaybackStatus() == EMovieScenePlayerStatus::Paused)
```

<a id="sym-845218"></a>

## FAvaTransitionSequenceUtils::GetSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionSequenceUtils.cpp, строка 52 · function

```
TArray<TWeakObjectPtr<UAvaSequence>> FAvaTransitionSequenceUtils::GetSequences(TConstArrayView<UAvaSequencePlayer * > InSequencePlayers)
```

AST · строки 52–68

```
54 Объявляет — TArray<TWeakObjectPtr<UAvaSequence>> OutActiveSequences;
55 Вызывает OutActiveSequences.Reserve(InSequencePlayers.Num())
57 Вызывает Algo::TransformIf(InSequencePlayers, OutActiveSequences, [](UAvaSequencePlayer* InPlayer)->bool { return IsValid(InPlayer); }, [](UAvaSequencePlayer* InPlayer)->TWeakObjectPtr<UAvaSequence> { return TWeakObjectPtr<UAvaSequence>(InPlayer->GetAvaSequence()); })
67 Возвращает OutActiveSequences
```

<a id="sym-845219"></a>

## FAvaTransitionSequenceUtils::GetSequences::__anon52fee2f20202

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionSequenceUtils.cpp, строка 59 · function

```
bool FAvaTransitionSequenceUtils::GetSequences::__anon52fee2f20202(UAvaSequencePlayer* InPlayer)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — []
60 Возвращает IsValid(InPlayer)
```

<a id="sym-845220"></a>

## FAvaTransitionSequenceUtils::GetSequences::__anon52fee2f20302

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionSequenceUtils.cpp, строка 63 · function

```
TWeakObjectPtr<UAvaSequence> FAvaTransitionSequenceUtils::GetSequences::__anon52fee2f20302(UAvaSequencePlayer* InPlayer)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — []
64 Возвращает TWeakObjectPtr<UAvaSequence>(InPlayer->GetAvaSequence())
```

<a id="sym-845221"></a>

## FAvaTransitionWaitForAllSequencesTask::EnterState

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionWaitForAllSequencesTask.cpp, строка 11 · function

```
EStateTreeRunStatus FAvaTransitionWaitForAllSequencesTask::EnterState(FStateTreeExecutionContext & InContext,const FStateTreeTransitionResult & InTransition) const
```

AST · строки 11–28

```
13 Объявляет — IAvaSequencePlaybackObject* PlaybackObject = GetPlaybackObject(InContext);
14 Если (!PlaybackObject)
16   Возвращает EStateTreeRunStatus::Failed
19 Объявляет — TArray<UAvaSequencePlayer*> SequencePlayers = PlaybackObject->GetAllSequencePlayers();
20 Если (SequencePlayers.IsEmpty())
22   Возвращает EStateTreeRunStatus::Succeeded
25 Объявляет — FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
26 Записывает в InstanceData.ActiveSequences значение FAvaTransitionSequenceUtils::GetSequences(SequencePlayers)
27 Возвращает WaitForAllSequences(InContext)
```

<a id="sym-845222"></a>

## FAvaTransitionWaitForAllSequencesTask::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionWaitForAllSequencesTask.cpp, строка 30 · function

```
EStateTreeRunStatus FAvaTransitionWaitForAllSequencesTask::Tick(FStateTreeExecutionContext & InContext,const float InDeltaTime) const
```

Возвращает результат WaitForAllSequences с аргументами InContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает WaitForAllSequences(InContext)
```

<a id="sym-845223"></a>

## FAvaTransitionWaitForAllSequencesTask::Link

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionWaitForAllSequencesTask.cpp, строка 35 · function

```
bool FAvaTransitionWaitForAllSequencesTask::Link(FStateTreeLinker & InLinker)
```

AST · строки 35–40

```
37 Вызывает Super::Link(InLinker)
38 Вызывает InLinker.LinkExternalData(SequenceSubsystemHandle)
39 Возвращает true
```

<a id="sym-845224"></a>

## FAvaTransitionWaitForAllSequencesTask::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionWaitForAllSequencesTask.cpp, строка 42 · function

```
IAvaSequencePlaybackObject * FAvaTransitionWaitForAllSequencesTask::GetPlaybackObject(FStateTreeExecutionContext & InContext) const
```

AST · строки 42–47

```
44 Объявляет — const FAvaTransitionContext& TransitionContext = InContext.GetExternalData(TransitionContextHandle);
45 Объявляет — const UAvaSequenceSubsystem& SequenceSubsystem = InContext.GetExternalData(SequenceSubsystemHandle);
46 Возвращает FAvaTransitionSequenceUtils::GetPlaybackObject(TransitionContext, SequenceSubsystem)
```

<a id="sym-845225"></a>

## FAvaTransitionWaitForAllSequencesTask::WaitForAllSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionWaitForAllSequencesTask.cpp, строка 49 · function

```
EStateTreeRunStatus FAvaTransitionWaitForAllSequencesTask::WaitForAllSequences(FStateTreeExecutionContext & InContext) const
```

AST · строки 49–59

```
51 Объявляет — IAvaSequencePlaybackObject* PlaybackObject = GetPlaybackObject(InContext);
52 Если (!PlaybackObject)
54   Возвращает EStateTreeRunStatus::Failed
57 Объявляет — FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
58 Возвращает FAvaTransitionSequenceUtils::UpdatePlayerRunStatus(*PlaybackObject, InstanceData.ActiveSequences, EAvaTransitionSequenceWaitType::WaitUntilStop)
```

<a id="sym-845226"></a>

## FAvaTransitionWaitForSequenceTask::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionWaitForSequenceTask.cpp, строка 11 · function

```
FText FAvaTransitionWaitForSequenceTask::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

AST · строки 11–20

```
13 Объявляет — const FInstanceDataType& InstanceData = InInstanceDataView.Get<FInstanceDataType>();
15 Объявляет — const FText SequenceQueryText = GetSequenceQueryText(InstanceData, InFormatting);
17 Возвращает InFormatting == EStateTreeNodeFormatting::RichText ? FText::Format(LOCTEXT("DescRich", "Wait <s>for</> {0}"), SequenceQueryText) : FText::Format(LOCTEXT("Desc", "Wait for {0}"), SequenceQueryText)
```

<a id="sym-845227"></a>

## FAvaTransitionWaitForSequenceTask::ExecuteSequenceTask

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/Transition/AvaTransitionWaitForSequenceTask.cpp, строка 23 · function

```
TArray<UAvaSequencePlayer * > FAvaTransitionWaitForSequenceTask::ExecuteSequenceTask(FStateTreeExecutionContext & InContext) const
```

AST · строки 23–44

```
25 Объявляет — IAvaSequencePlaybackObject* PlaybackObject = GetPlaybackObject(InContext);
26 Если (!PlaybackObject)
28   Возвращает TArray<UAvaSequencePlayer*>()
31 Объявляет — const FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
33 Выбор ветви — switch (InstanceData.QueryType)
35   Ветка EAvaTransitionSequenceQueryType::Name
36     Возвращает PlaybackObject->GetSequencePlayersByLabel(InstanceData.SequenceName)
38   Ветка EAvaTransitionSequenceQueryType::Tag
39     Возвращает PlaybackObject->GetSequencePlayersByTag(InstanceData.SequenceTag, InstanceData.bPerformExactMatch)
42 Вызывает checkNoEntry()
43 Возвращает TArray<UAvaSequencePlayer*>()
```

<a id="sym-845228"></a>

## UAvaSequence::UAvaSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 37 · prototype

```
UAvaSequence::UAvaSequence(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0845.md#sym-844904)

<a id="sym-845229"></a>

## UAvaSequence::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 42 · prototype

```
UAvaSequence::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSequenceEditUndoEvent,UAvaSequence *)
```

Явное объявление · строки 42–42

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSequenceEditUndoEvent,UAvaSequence *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-845230"></a>

## UAvaSequence::OnSequenceEditUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 45 · function

```
FOnSequenceEditUndoEvent::RegistrationType & UAvaSequence::OnSequenceEditUndo()
```

Границы Ctags · строки 45–48

```
47 Возвращает OnSequenceEditUndoDelegate
```

<a id="sym-845231"></a>

## UAvaSequence::GetSequenceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 51 · prototype

```
IAvaSequenceProvider * UAvaSequence::GetSequenceProvider() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844906)

<a id="sym-845232"></a>

## UAvaSequence::GetContextWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 57 · prototype

```
UWorld * UAvaSequence::GetContextWorld() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844907)

Комментарий исходника

```
Gets the World of the Sequencer Provider. May be null if world has not been set
Note: UObject::GetWorld isn't overriden to allow the IAvaSequenceProvider or other Outer to decide on the UWorld to return for that.
```

<a id="sym-845233"></a>

## UAvaSequence::GetLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 60 · prototype

```
FName UAvaSequence::GetLabel() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844908)

<a id="sym-845234"></a>

## UAvaSequence::SetLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 63 · prototype

```
void UAvaSequence::SetLabel(FName InLabel)
```

[Разбор связанной реализации](symbols-0845.md#sym-844909)

<a id="sym-845235"></a>

## UAvaSequence::GetSequenceTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 66 · prototype

```
FAvaTagHandle UAvaSequence::GetSequenceTag() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844910)

<a id="sym-845236"></a>

## UAvaSequence::SetSequenceTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 68 · prototype

```
void UAvaSequence::SetSequenceTag(const FAvaTagHandle & InSequenceTag)
```

[Разбор связанной реализации](symbols-0845.md#sym-844911)

<a id="sym-845237"></a>

## UAvaSequence::GetStartTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 72 · prototype

```
double UAvaSequence::GetStartTime() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844912)

Комментарий исходника

```
Gets the Start Time of this Sequence
```

<a id="sym-845238"></a>

## UAvaSequence::GetEndTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 76 · prototype

```
double UAvaSequence::GetEndTime() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844913)

Комментарий исходника

```
Gets the End Time of this Sequence
```

<a id="sym-845239"></a>

## UAvaSequence::UpdateTreeNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 79 · prototype

```
void UAvaSequence::UpdateTreeNode()
```

[Разбор связанной реализации](symbols-0845.md#sym-844914)

Комментарий исходника

```
Cleans up this sequence and recursively calls this on each Child Sequence
```

<a id="sym-845240"></a>

## UAvaSequence::GetOnTreeNodeUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 81 · function

```
FSimpleMulticastDelegate & UAvaSequence::GetOnTreeNodeUpdated()
```

Границы Ctags · строки 81–81

```
81 Возвращает OnTreeNodeUpdated
```

<a id="sym-845241"></a>

## UAvaSequence::OnSequenceRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 84 · prototype

```
void UAvaSequence::OnSequenceRemoved()
```

[Разбор связанной реализации](symbols-0845.md#sym-844916)

Комментарий исходника

```
Called when this Sequence has been removed from its Manager
```

<a id="sym-845242"></a>

## UAvaSequence::AddChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 86 · prototype

```
int32 UAvaSequence::AddChild(UAvaSequence * InChild)
```

[Разбор связанной реализации](symbols-0845.md#sym-844917)

<a id="sym-845243"></a>

## UAvaSequence::RemoveChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 88 · prototype

```
bool UAvaSequence::RemoveChild(UAvaSequence * InChild)
```

[Разбор связанной реализации](symbols-0845.md#sym-844918)

<a id="sym-845244"></a>

## UAvaSequence::RemoveAllChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 90 · prototype

```
void UAvaSequence::RemoveAllChildren()
```

[Разбор связанной реализации](symbols-0845.md#sym-844919)

<a id="sym-845245"></a>

## UAvaSequence::SetParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 92 · prototype

```
void UAvaSequence::SetParent(UAvaSequence * InParent)
```

[Разбор связанной реализации](symbols-0845.md#sym-844920)

<a id="sym-845246"></a>

## UAvaSequence::GetParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 94 · prototype

```
UAvaSequence * UAvaSequence::GetParent() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844921)

<a id="sym-845247"></a>

## UAvaSequence::GetChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 96 · function

```
const TArray<TWeakObjectPtr<UAvaSequence>> & UAvaSequence::GetChildren() const
```

Границы Ctags · строки 96–96

```
96 Возвращает ChildAnimations
```

<a id="sym-845248"></a>

## UAvaSequence::GetMarks

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 99 · function

```
const TSet<FAvaMark> & UAvaSequence::GetMarks() const
```

Границы Ctags · строки 99–99

```
99 Возвращает Marks
```

<a id="sym-845249"></a>

## UAvaSequence::GetPreviewMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 105 · prototype

```
const FAvaMark * UAvaSequence::GetPreviewMark() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844922)

Комментарий исходника

```
Returns the Preview Mark found using PreviewMarkLabel
@return Pointer to the Mark set as Preview. Might be null if no preview mark was found, or if PreviewMarkLabel is empty
```

<a id="sym-845250"></a>

## UAvaSequence::FindMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 107 · prototype

```
const FAvaMark * UAvaSequence::FindMark(const FMovieSceneMarkedFrame & InMarkedFrame) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844923)

<a id="sym-845251"></a>

## UAvaSequence::FindOrAddMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 109 · prototype

```
FAvaMark & UAvaSequence::FindOrAddMark(const FString & InMarkLabel)
```

[Разбор связанной реализации](symbols-0845.md#sym-844924)

<a id="sym-845252"></a>

## UAvaSequence::GetMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 112 · prototype

```
bool UAvaSequence::GetMark(const FString & InMarkLabel,FAvaMark & OutMark) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844925)

<a id="sym-845253"></a>

## UAvaSequence::SetMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 115 · prototype

```
bool UAvaSequence::SetMark(const FString & InMarkLabel,const FAvaMark & InMark)
```

[Разбор связанной реализации](symbols-0845.md#sym-844926)

<a id="sym-845254"></a>

## UAvaSequence::UpdateMarkList

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 117 · prototype

```
void UAvaSequence::UpdateMarkList()
```

[Разбор связанной реализации](symbols-0845.md#sym-844927)

<a id="sym-845255"></a>

## UAvaSequence::GetBoundObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 119 · prototype

```
TArray<UObject * > UAvaSequence::GetBoundObjects(UObject * InPlaybackContext) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844928)

<a id="sym-845256"></a>

## UAvaSequence::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 122 · prototype

```
void UAvaSequence::Initialize()
```

[Разбор связанной реализации](symbols-0845.md#sym-844929)

Комментарий исходника

```
~ Begin ULevelSequence
```

<a id="sym-845257"></a>

## UAvaSequence::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 127 · prototype

```
FText UAvaSequence::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844930)

<a id="sym-845258"></a>

## UAvaSequence::CreateDirectorInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 129 · prototype

```
UObject * UAvaSequence::CreateDirectorInstance(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,FMovieSceneSequenceID InSequenceID)
```

[Разбор связанной реализации](symbols-0845.md#sym-844931)

<a id="sym-845259"></a>

## UAvaSequence::CanPossessObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 130 · prototype

```
bool UAvaSequence::CanPossessObject(UObject & InObject,UObject * InPlaybackContext) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844932)

<a id="sym-845260"></a>

## UAvaSequence::GetParentObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 131 · prototype

```
UObject * UAvaSequence::GetParentObject(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844933)

<a id="sym-845261"></a>

## UAvaSequence::CanAnimateObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 132 · prototype

```
bool UAvaSequence::CanAnimateObject(UObject & InObject) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844934)

<a id="sym-845262"></a>

## UAvaSequence::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 136 · prototype

```
void UAvaSequence::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0845.md#sym-844935)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-845263"></a>

## UAvaSequence::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 137 · prototype

```
void UAvaSequence::PostLoad()
```

[Разбор связанной реализации](symbols-0845.md#sym-844936)

<a id="sym-845264"></a>

## UAvaSequence::PostEditUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 139 · prototype

```
void UAvaSequence::PostEditUndo()
```

[Разбор связанной реализации](symbols-0845.md#sym-844937)

<a id="sym-845265"></a>

## UAvaSequence::OnObjectTransacted

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 140 · prototype

```
void UAvaSequence::OnObjectTransacted(UObject * InObject,const FTransactionObjectEvent & InTransactionEvent)
```

[Разбор связанной реализации](symbols-0845.md#sym-844938)

<a id="sym-845266"></a>

## UAvaSequence::UpdateBindings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 144 · prototype

```
int32 UAvaSequence::UpdateBindings(const FTopLevelAssetPath * InOldContext,const FTopLevelAssetPath & InNewContext)
```

[Разбор связанной реализации](symbols-0845.md#sym-844939)

<a id="sym-845267"></a>

## UAvaSequence::FindObjectsFromGuid

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 147 · prototype

```
TArrayView<TWeakObjectPtr<>> UAvaSequence::FindObjectsFromGuid(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0845.md#sym-844940)

Комментарий исходника

```
Gets the Objects Bound for this Sequence. Potentially slow
```

<a id="sym-845268"></a>

## UAvaSequence::FindGuidFromObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 150 · prototype

```
FGuid UAvaSequence::FindGuidFromObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0845.md#sym-844941)

Комментарий исходника

```
Gets the Object Id for the given Object in this Sequence. Potentially slow
```

<a id="sym-845269"></a>

## UAvaSequence::OnOuterWorldRenamed

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 153 · prototype

```
void UAvaSequence::OnOuterWorldRenamed(UObject * InNewOuter)
```

[Разбор связанной реализации](symbols-0845.md#sym-844942)

<a id="sym-845270"></a>

## UAvaSequence::Cleanup

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 157 · prototype

```
void UAvaSequence::Cleanup()
```

[Разбор связанной реализации](symbols-0845.md#sym-844943)

Комментарий исходника

```
Called to clean up resources
```

<a id="sym-845271"></a>

## UAvaSequence::OnWorldCleanup

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequence.h, строка 159 · prototype

```
void UAvaSequence::OnWorldCleanup(UWorld * InWorld,bool bInSessionEnded,bool bInCleanupResources)
```

[Разбор связанной реализации](symbols-0845.md#sym-844944)

<a id="sym-845272"></a>

## AAvaSequenceActor::AAvaSequenceActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceActor.h, строка 17 · prototype

```
AAvaSequenceActor::AAvaSequenceActor(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0845.md#sym-844945)

<a id="sym-845273"></a>

## AAvaSequenceActor::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceActor.h, строка 19 · prototype

```
void AAvaSequenceActor::Initialize(UAvaSequence * InSequence)
```

[Разбор связанной реализации](symbols-0845.md#sym-844946)

<a id="sym-845274"></a>

## AAvaSequenceActor::PostInitializeComponents

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceActor.h, строка 23 · prototype

```
void AAvaSequenceActor::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-0845.md#sym-844947)

Комментарий исходника

```
~ Begin AActor
```

<a id="sym-845275"></a>

## AAvaSequenceActor::InitSequencePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceActor.h, строка 27 · prototype

```
void AAvaSequenceActor::InitSequencePlayer(UAvaSequence * InSequence)
```

[Разбор связанной реализации](symbols-0845.md#sym-844948)

<a id="sym-845276"></a>

## UAvaSequenceLibrary::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceLibrary.h, строка 21 · prototype

```
TScriptInterface<IAvaSequencePlaybackObject> UAvaSequenceLibrary::GetPlaybackObject(const UObject * InWorldContextObject)
```

[Разбор связанной реализации](symbols-0845.md#sym-844984)

<a id="sym-845277"></a>

## UAvaSequenceLibrary::MakeSingleFramePlaySettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceLibrary.h, строка 25 · prototype

```
FAvaSequencePlayParams UAvaSequenceLibrary::MakeSingleFramePlaySettings(const FAvaSequenceTime & InTargetTime,EAvaSequencePlayMode InPlayMode)
```

[Разбор связанной реализации](symbols-0845.md#sym-844985)

Комментарий исходника

```
Helper function to build Play Settings for Single Frame Playback
```

<a id="sym-845278"></a>

## FAvaSequenceName::FAvaSequenceName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceName.h, строка 13 · prototype

```
FAvaSequenceName::FAvaSequenceName()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-845279"></a>

## FAvaSequenceName::FAvaSequenceName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceName.h, строка 15 · function

```
FAvaSequenceName::FAvaSequenceName(FName InSequenceName)
```

AST · строки 15–18

```
16 Инициализирует — : Name(InSequenceName)
17 Пустое тело функции.
```

<a id="sym-845280"></a>

## FAvaSequenceName::SerializeFromMismatchedTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceName.h, строка 20 · prototype

```
bool FAvaSequenceName::SerializeFromMismatchedTag(const FPropertyTag & InPropertyTag,FStructuredArchive::FSlot InSlot)
```

[Разбор связанной реализации](symbols-0845.md#sym-844986)

<a id="sym-845281"></a>

## FAvaSequenceName::IsNone

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceName.h, строка 22 · function

```
bool FAvaSequenceName::IsNone() const
```

Возвращает результат Name.IsNone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает Name.IsNone()
```

<a id="sym-845282"></a>

## FAvaSequenceName::operator FName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceName.h, строка 27 · function

```
FAvaSequenceName::operator FName() const
```

Границы Ctags · строки 27–30

```
29 Возвращает Name
```

<a id="sym-845283"></a>

## IAvaSequencePlaybackObject::ToUObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 33 · prototype

```
UObject * IAvaSequencePlaybackObject::ToUObject()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845284"></a>

## IAvaSequencePlaybackObject::GetPlaybackLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 35 · prototype

```
ULevel * IAvaSequencePlaybackObject::GetPlaybackLevel() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845285"></a>

## IAvaSequencePlaybackObject::CleanupPlayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 41 · prototype

```
void IAvaSequencePlaybackObject::CleanupPlayers()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845286"></a>

## IAvaSequencePlaybackObject::PlaySequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 43 · prototype

```
UAvaSequencePlayer * IAvaSequencePlaybackObject::PlaySequence(UAvaSequence * InSequence,const FAvaSequencePlayParams & InPlaySettings=FAvaSequencePlayParams ())
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845287"></a>

## IAvaSequencePlaybackObject::PreviewFrame

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 51 · prototype

```
UAvaSequencePlayer * IAvaSequencePlaybackObject::PreviewFrame(UAvaSequence * InSequence)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845288"></a>

## IAvaSequencePlaybackObject::PlaySequenceBySoftReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 60 · prototype

```
UAvaSequencePlayer * IAvaSequencePlaybackObject::PlaySequenceBySoftReference(TSoftObjectPtr<UAvaSequence> InSequence,const FAvaSequencePlayParams & InPlaySettings)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845289"></a>

## IAvaSequencePlaybackObject::PlaySequencesByLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 69 · prototype

```
TArray<UAvaSequencePlayer * > IAvaSequencePlaybackObject::PlaySequencesByLabel(FName InSequenceLabel,const FAvaSequencePlayParams & InPlaySettings)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845290"></a>

## IAvaSequencePlaybackObject::PlaySequencesBySoftReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 78 · prototype

```
TArray<UAvaSequencePlayer * > IAvaSequencePlaybackObject::PlaySequencesBySoftReference(const TArray<TSoftObjectPtr<UAvaSequence>> & InSequences,const FAvaSequencePlayParams & InPlaySettings)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845291"></a>

## IAvaSequencePlaybackObject::PlaySequencesByLabels

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 87 · prototype

```
TArray<UAvaSequencePlayer * > IAvaSequencePlaybackObject::PlaySequencesByLabels(const TArray<FName> & InSequenceLabels,const FAvaSequencePlayParams & InPlaySettings)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845292"></a>

## IAvaSequencePlaybackObject::PlaySequencesByTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 97 · prototype

```
TArray<UAvaSequencePlayer * > IAvaSequencePlaybackObject::PlaySequencesByTag(const FAvaTagHandle & InTagHandle,bool bInExactMatch,const FAvaSequencePlayParams & InPlaySettings)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845293"></a>

## IAvaSequencePlaybackObject::PlayScheduledSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 104 · prototype

```
TArray<UAvaSequencePlayer * > IAvaSequencePlaybackObject::PlayScheduledSequences()
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845294"></a>

## IAvaSequencePlaybackObject::ContinueSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 111 · prototype

```
UAvaSequencePlayer * IAvaSequencePlaybackObject::ContinueSequence(UAvaSequence * InSequence)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845295"></a>

## IAvaSequencePlaybackObject::ContinueSequencesByLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 119 · prototype

```
TArray<UAvaSequencePlayer * > IAvaSequencePlaybackObject::ContinueSequencesByLabel(FName InSequenceLabel)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845296"></a>

## IAvaSequencePlaybackObject::ContinueSequencesByLabels

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 127 · prototype

```
TArray<UAvaSequencePlayer * > IAvaSequencePlaybackObject::ContinueSequencesByLabels(const TArray<FName> & InSequenceLabels)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845297"></a>

## IAvaSequencePlaybackObject::ContinueSequencesByTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 136 · prototype

```
TArray<UAvaSequencePlayer * > IAvaSequencePlaybackObject::ContinueSequencesByTag(const FAvaTagHandle & InTagHandle,bool bInExactMatch)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845298"></a>

## IAvaSequencePlaybackObject::PauseSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 142 · prototype

```
void IAvaSequencePlaybackObject::PauseSequence(UAvaSequence * InSequence)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845299"></a>

## IAvaSequencePlaybackObject::PauseSequencesByLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 149 · prototype

```
void IAvaSequencePlaybackObject::PauseSequencesByLabel(FName InSequenceLabel)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845300"></a>

## IAvaSequencePlaybackObject::PauseSequencesByLabels

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 156 · prototype

```
void IAvaSequencePlaybackObject::PauseSequencesByLabels(const TArray<FName> & InSequenceLabels)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845301"></a>

## IAvaSequencePlaybackObject::PauseSequencesByTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 164 · prototype

```
void IAvaSequencePlaybackObject::PauseSequencesByTag(const FAvaTagHandle & InTagHandle,bool bInExactMatch)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845302"></a>

## IAvaSequencePlaybackObject::StopSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 170 · prototype

```
void IAvaSequencePlaybackObject::StopSequence(UAvaSequence * InSequence)
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845303"></a>

## IAvaSequencePlaybackObject::StopSequencesByLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 177 · prototype

```
void IAvaSequencePlaybackObject::StopSequencesByLabel(FName InSequenceLabel)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845304"></a>

## IAvaSequencePlaybackObject::StopSequencesByLabels

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 184 · prototype

```
void IAvaSequencePlaybackObject::StopSequencesByLabels(const TArray<FName> & InSequenceLabels)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845305"></a>

## IAvaSequencePlaybackObject::StopSequencesByTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 192 · prototype

```
void IAvaSequencePlaybackObject::StopSequencesByTag(const FAvaTagHandle & InTagHandle,bool bInExactMatch)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845306"></a>

## IAvaSequencePlaybackObject::UpdateCameraCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 194 · prototype

```
void IAvaSequencePlaybackObject::UpdateCameraCut(const UE::MovieScene::FOnCameraCutUpdatedParams & InCameraCutParams)
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845307"></a>

## IAvaSequencePlaybackObject::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 196 · prototype

```
IAvaSequencePlaybackObject::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnCameraCut,UObject *,bool)
```

Явное объявление · строки 196–196

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCameraCut,UObject *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-845308"></a>

## IAvaSequencePlaybackObject::GetPlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 199 · prototype

```
UObject * IAvaSequencePlaybackObject::GetPlaybackContext() const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845309"></a>

## IAvaSequencePlaybackObject::CreateDirectorInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 201 · prototype

```
UObject * IAvaSequencePlaybackObject::CreateDirectorInstance(IMovieScenePlayer & InPlayer,FMovieSceneSequenceID InSequenceID)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845310"></a>

## IAvaSequencePlaybackObject::GetSequencePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 203 · prototype

```
UAvaSequencePlayer * IAvaSequencePlaybackObject::GetSequencePlayer(const UAvaSequence * InSequence) const
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845311"></a>

## IAvaSequencePlaybackObject::GetSequencePlayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 206 · prototype

```
TArray<UAvaSequencePlayer * > IAvaSequencePlaybackObject::GetSequencePlayers(TConstArrayView<const UAvaSequence * > InSequences) const
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845312"></a>

## IAvaSequencePlaybackObject::GetSequencePlayersByLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 209 · prototype

```
TArray<UAvaSequencePlayer * > IAvaSequencePlaybackObject::GetSequencePlayersByLabel(FName InSequenceLabel) const
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845313"></a>

## IAvaSequencePlaybackObject::GetSequencePlayersByLabels

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 212 · prototype

```
TArray<UAvaSequencePlayer * > IAvaSequencePlaybackObject::GetSequencePlayersByLabels(const TArray<FName> & InSequenceLabels) const
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845314"></a>

## IAvaSequencePlaybackObject::GetSequencePlayersByTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 215 · prototype

```
TArray<UAvaSequencePlayer * > IAvaSequencePlaybackObject::GetSequencePlayersByTag(const FAvaTagHandle & InTagHandle,bool bInExactMatch) const
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845315"></a>

## IAvaSequencePlaybackObject::GetAllSequencePlayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 219 · prototype

```
TArray<UAvaSequencePlayer * > IAvaSequencePlaybackObject::GetAllSequencePlayers() const
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845316"></a>

## IAvaSequencePlaybackObject::HasActiveSequencePlayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlaybackObject.h, строка 223 · prototype

```
bool IAvaSequencePlaybackObject::HasActiveSequencePlayers() const
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845317"></a>

## UAvaSequencePlayer::UAvaSequencePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 24 · prototype

```
UAvaSequencePlayer::UAvaSequencePlayer(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0846.md#sym-845125)

<a id="sym-845318"></a>

## UAvaSequencePlayer::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 26 · prototype

```
UAvaSequencePlayer::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSequenceEvent,UAvaSequencePlayer *,UAvaSequence *)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSequenceEvent,UAvaSequencePlayer *,UAvaSequence *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-845319"></a>

## UAvaSequencePlayer::OnSequenceStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 27 · function

```
FOnSequenceEvent & UAvaSequencePlayer::OnSequenceStarted()
```

Границы Ctags · строки 27–27

```
27 Возвращает OnSequenceStartedDelegate
```

<a id="sym-845320"></a>

## UAvaSequencePlayer::OnSequencePaused

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 28 · function

```
FOnSequenceEvent & UAvaSequencePlayer::OnSequencePaused()
```

Границы Ctags · строки 28–28

```
28 Возвращает OnSequencePausedDelegate
```

<a id="sym-845321"></a>

## UAvaSequencePlayer::OnSequenceFinished

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 29 · function

```
FOnSequenceEvent & UAvaSequencePlayer::OnSequenceFinished()
```

Границы Ctags · строки 29–29

```
29 Возвращает OnSequenceFinishedDelegate
```

<a id="sym-845322"></a>

## UAvaSequencePlayer::InitSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 31 · prototype

```
void UAvaSequencePlayer::InitSequence(UAvaSequence * InSequence,IAvaSequencePlaybackObject * InPlaybackObject,ULevel * InLevel,const FLevelSequenceCameraSettings & InCameraSettings)
```

[Разбор связанной реализации](symbols-0846.md#sym-845126)

<a id="sym-845323"></a>

## UAvaSequencePlayer::GetAvaSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 33 · prototype

```
UAvaSequence * UAvaSequencePlayer::GetAvaSequence() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845127)

<a id="sym-845324"></a>

## UAvaSequencePlayer::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 35 · prototype

```
IAvaSequencePlaybackObject * UAvaSequencePlayer::GetPlaybackObject() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845128)

<a id="sym-845325"></a>

## UAvaSequencePlayer::GetSequenceController

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 37 · function

```
TSharedPtr<IAvaSequenceController> UAvaSequencePlayer::GetSequenceController() const
```

AST · строки 37–37

```
37 Возвращает SequenceController
```

<a id="sym-845326"></a>

## UAvaSequencePlayer::GetGlobalTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 39 · prototype

```
FQualifiedFrameTime UAvaSequencePlayer::GetGlobalTime() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845129)

<a id="sym-845327"></a>

## UAvaSequencePlayer::SetPlaySettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 41 · prototype

```
void UAvaSequencePlayer::SetPlaySettings(const FAvaSequencePlayParams & InPlaySettings)
```

[Разбор связанной реализации](symbols-0846.md#sym-845130)

<a id="sym-845328"></a>

## UAvaSequencePlayer::PlaySequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 43 · prototype

```
void UAvaSequencePlayer::PlaySequence()
```

[Разбор связанной реализации](symbols-0846.md#sym-845131)

<a id="sym-845329"></a>

## UAvaSequencePlayer::ContinueSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 45 · prototype

```
void UAvaSequencePlayer::ContinueSequence()
```

[Разбор связанной реализации](symbols-0846.md#sym-845132)

<a id="sym-845330"></a>

## UAvaSequencePlayer::JumpTo

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 48 · prototype

```
void UAvaSequencePlayer::JumpTo(FFrameTime InJumpToFrame,bool bInEvaluate)
```

[Разбор связанной реализации](symbols-0846.md#sym-845133)

Комментарий исходника

```
Jump to the given Frame, in Tick Resolution space
```

<a id="sym-845331"></a>

## UAvaSequencePlayer::GetTickResolution

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 54 · prototype

```
FFrameRate UAvaSequencePlayer::GetTickResolution() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845134)

<a id="sym-845332"></a>

## UAvaSequencePlayer::Cleanup

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 56 · prototype

```
void UAvaSequencePlayer::Cleanup()
```

[Разбор связанной реализации](symbols-0846.md#sym-845135)

<a id="sym-845333"></a>

## UAvaSequencePlayer::OnStartedPlaying

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 61 · prototype

```
void UAvaSequencePlayer::OnStartedPlaying()
```

[Разбор связанной реализации](symbols-0846.md#sym-845136)

Комментарий исходника

```
~ Begin UMovieSceneSequencePlayer
```

<a id="sym-845334"></a>

## UAvaSequencePlayer::OnStopped

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 62 · prototype

```
void UAvaSequencePlayer::OnStopped()
```

[Разбор связанной реализации](symbols-0846.md#sym-845137)

<a id="sym-845335"></a>

## UAvaSequencePlayer::TickFromSequenceTickManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 66 · prototype

```
void UAvaSequencePlayer::TickFromSequenceTickManager(float InDeltaSeconds,FMovieSceneEntitySystemRunner * InRunner)
```

[Разбор связанной реализации](symbols-0846.md#sym-845138)

Комментарий исходника

```
~ Begin IMovieSceneSequenceTickManagerClient
```

<a id="sym-845336"></a>

## UAvaSequencePlayer::OnCameraCutUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 70 · prototype

```
void UAvaSequencePlayer::OnCameraCutUpdated(const UE::MovieScene::FOnCameraCutUpdatedParams & InCameraCutParams)
```

[Разбор связанной реализации](symbols-0846.md#sym-845139)

Комментарий исходника

```
~ Begin FCameraCutPlaybackCapability
```

<a id="sym-845337"></a>

## UAvaSequencePlayer::CalculateDeltaFrameTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 74 · prototype

```
FFrameTime UAvaSequencePlayer::CalculateDeltaFrameTime(float InDeltaSeconds) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845140)

<a id="sym-845338"></a>

## UAvaSequencePlayer::NotifySequenceStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 76 · prototype

```
void UAvaSequencePlayer::NotifySequenceStarted()
```

[Разбор связанной реализации](symbols-0846.md#sym-845141)

<a id="sym-845339"></a>

## UAvaSequencePlayer::NotifySequencePaused

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 79 · prototype

```
void UAvaSequencePlayer::NotifySequencePaused()
```

[Разбор связанной реализации](symbols-0846.md#sym-845142)

<a id="sym-845340"></a>

## UAvaSequencePlayer::NotifySequenceFinished

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayer.h, строка 81 · prototype

```
void UAvaSequencePlayer::NotifySequenceFinished()
```

[Разбор связанной реализации](symbols-0846.md#sym-845143)

<a id="sym-845341"></a>

## TAvaSequencePlayerVariant::TAvaSequencePlayerVariant

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayerVariant.h, строка 13 · function

```
TAvaSequencePlayerVariant::TAvaSequencePlayerVariant(InPlayerType * InPlayer)
```

AST · строки 13–16

```
14 Инициализирует — : PlayerVariant(TInPlaceType<InPlayerType*>(), InPlayer)
15 Пустое тело функции.
```

<a id="sym-845342"></a>

## TAvaSequencePlayerVariant::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayerVariant.h, строка 18 · function

```
IMovieScenePlayer * TAvaSequencePlayerVariant::Get() const
```

AST · строки 18–21

```
20 Возвращает ::Visit(*this, PlayerVariant)
```

<a id="sym-845343"></a>

## TAvaSequencePlayerVariant::operator ()

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayerVariant.h, строка 24 · function

```
IMovieScenePlayer * TAvaSequencePlayerVariant::operator ()(InPlayerType * InPlayer) const
```

AST · строки 24–27

```
26 Возвращает InPlayer
```

<a id="sym-845344"></a>

## TAvaSequencePlayerVariant::TryGet

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequencePlayerVariant.h, строка 30 · function

```
InPlayerType * TAvaSequencePlayerVariant::TryGet() const
```

AST · строки 30–37

```
32 Если (InPlayerType* const * Player = PlayerVariant.template TryGet<InPlayerType*>())
34   Возвращает *Player
36 Возвращает nullptr
```

<a id="sym-845345"></a>

## FAvaSequenceTime::FAvaSequenceTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceShared.h, строка 56 · prototype

```
FAvaSequenceTime::FAvaSequenceTime()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-845346"></a>

## FAvaSequenceTime::FAvaSequenceTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceShared.h, строка 58 · function

```
FAvaSequenceTime::FAvaSequenceTime(ENoTimeConstraint)
```

AST · строки 58–61

```
59 Инициализирует — : bHasTimeConstraint(false)
60 Пустое тело функции.
```

<a id="sym-845347"></a>

## FAvaSequenceTime::FAvaSequenceTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceShared.h, строка 63 · function

```
FAvaSequenceTime::FAvaSequenceTime(FFrameTime FrameTime)
```

AST · строки 63–69

```
64 Инициализирует — : TimeType(EAvaSequenceTimeType::Frame) , Frame(FrameTime.GetFrame().Value) , SubFrame(FrameTime.GetSubFrame()) , bHasTimeConstraint(true)
68 Пустое тело функции.
```

<a id="sym-845348"></a>

## FAvaSequenceTime::FAvaSequenceTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceShared.h, строка 71 · function

```
FAvaSequenceTime::FAvaSequenceTime(double InSeconds)
```

AST · строки 71–76

```
72 Инициализирует — : TimeType(EAvaSequenceTimeType::Seconds) , Seconds(InSeconds) , bHasTimeConstraint(true)
75 Пустое тело функции.
```

<a id="sym-845349"></a>

## FAvaSequenceTime::FAvaSequenceTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceShared.h, строка 78 · function

```
FAvaSequenceTime::FAvaSequenceTime(const FString & InMarkLabel)
```

AST · строки 78–83

```
79 Инициализирует — : TimeType(EAvaSequenceTimeType::Mark) , MarkLabel(InMarkLabel) , bHasTimeConstraint(true)
82 Пустое тело функции.
```

<a id="sym-845350"></a>

## FAvaSequenceTime::IsAbsoluteTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceShared.h, строка 86 · function

```
bool FAvaSequenceTime::IsAbsoluteTime() const
```

Результат определяет оператор == для левого операнда TimeType и правого операнда EAvaSequenceTimeType::Mark.

AST · строки 86–89

```
88 Возвращает TimeType == EAvaSequenceTimeType::Mark
```

<a id="sym-845351"></a>

## FAvaSequenceTime::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceShared.h, строка 91 · prototype

```
bool FAvaSequenceTime::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0846.md#sym-845144)

<a id="sym-845352"></a>

## FAvaSequenceTime::ToSeconds

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceShared.h, строка 100 · prototype

```
double FAvaSequenceTime::ToSeconds(const UAvaSequence & InSequence,const UMovieScene & InMovieScene,double InDefaultTime) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845145)

Комментарий исходника

```
Converts this Motion Design Sequence Time struct to time frame in seconds
@param InSequence the sequence to use to query for marks (only applicable if TimeType is set to Mark)
@param InMovieScene the movie scene used to get the Tick Resolution or Display Rate
@param InDefaultTime the default time to return if time is invalid or unset
@return the timeframe in seconds
```

<a id="sym-845353"></a>

## UAvaSequenceSubsystem::UAvaSequenceSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceSubsystem.h, строка 25 · prototype

```
UAvaSequenceSubsystem::UAvaSequenceSubsystem()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-845354"></a>

## UAvaSequenceSubsystem::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceSubsystem.h, строка 27 · prototype

```
UAvaSequenceSubsystem * UAvaSequenceSubsystem::Get(UObject * InPlaybackContext)
```

[Разбор связанной реализации](symbols-0846.md#sym-845146)

<a id="sym-845355"></a>

## UAvaSequenceSubsystem::CreateSequenceController

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceSubsystem.h, строка 29 · prototype

```
TSharedRef<IAvaSequenceController> UAvaSequenceSubsystem::CreateSequenceController(UAvaSequence & InSequence,IAvaSequencePlaybackObject * InPlaybackObject)
```

[Разбор связанной реализации](symbols-0846.md#sym-845147)

<a id="sym-845356"></a>

## UAvaSequenceSubsystem::FindOrCreatePlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceSubsystem.h, строка 31 · prototype

```
IAvaSequencePlaybackObject * UAvaSequenceSubsystem::FindOrCreatePlaybackObject(ULevel * InLevel,IAvaSequenceProvider & InSequenceProvider)
```

[Разбор связанной реализации](symbols-0846.md#sym-845148)

<a id="sym-845357"></a>

## UAvaSequenceSubsystem::FindPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceSubsystem.h, строка 33 · prototype

```
IAvaSequencePlaybackObject * UAvaSequenceSubsystem::FindPlaybackObject(ULevel * InLevel) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845149)

<a id="sym-845358"></a>

## UAvaSequenceSubsystem::AddPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceSubsystem.h, строка 35 · prototype

```
void UAvaSequenceSubsystem::AddPlaybackObject(IAvaSequencePlaybackObject * InPlaybackObject)
```

[Разбор связанной реализации](symbols-0846.md#sym-845150)

<a id="sym-845359"></a>

## UAvaSequenceSubsystem::RemovePlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceSubsystem.h, строка 36 · prototype

```
void UAvaSequenceSubsystem::RemovePlaybackObject(IAvaSequencePlaybackObject * InPlaybackObject)
```

[Разбор связанной реализации](symbols-0846.md#sym-845151)

<a id="sym-845360"></a>

## UAvaSequenceSubsystem::FindSequenceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceSubsystem.h, строка 38 · prototype

```
IAvaSequenceProvider * UAvaSequenceSubsystem::FindSequenceProvider(const ULevel * InLevel) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845152)

<a id="sym-845361"></a>

## UAvaSequenceSubsystem::RegisterSequenceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceSubsystem.h, строка 40 · prototype

```
void UAvaSequenceSubsystem::RegisterSequenceProvider(const ULevel * InLevel,IAvaSequenceProvider * InSequenceProvider)
```

[Разбор связанной реализации](symbols-0846.md#sym-845153)

<a id="sym-845362"></a>

## UAvaSequenceSubsystem::UnregisterSequenceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceSubsystem.h, строка 41 · prototype

```
bool UAvaSequenceSubsystem::UnregisterSequenceProvider(const ULevel * InLevel,IAvaSequenceProvider * InSequenceProvider)
```

[Разбор связанной реализации](symbols-0846.md#sym-845154)

<a id="sym-845363"></a>

## UAvaSequenceSubsystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceSubsystem.h, строка 45 · prototype

```
bool UAvaSequenceSubsystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845155)

Комментарий исходника

```
~ Begin UWorldSubsystem
```

<a id="sym-845364"></a>

## UAvaSequenceSubsystem::EnsureLevelIsAppropriate

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/AvaSequenceSubsystem.h, строка 49 · prototype

```
bool UAvaSequenceSubsystem::EnsureLevelIsAppropriate(ULevel * & InLevel) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845156)

<a id="sym-845365"></a>

## UAvaSequenceDirector::UpdateProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Director/AvaSequenceDirector.h, строка 23 · prototype

```
void UAvaSequenceDirector::UpdateProperties()
```

[Разбор связанной реализации](symbols-0846.md#sym-845160)

<a id="sym-845366"></a>

## UAvaSequenceDirector::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Director/AvaSequenceDirector.h, строка 27 · prototype

```
void UAvaSequenceDirector::PostLoad()
```

[Разбор связанной реализации](symbols-0846.md#sym-845161)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-845367"></a>

## UAvaSequenceDirector::PostDuplicate

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Director/AvaSequenceDirector.h, строка 28 · prototype

```
void UAvaSequenceDirector::PostDuplicate(EDuplicateMode::Type InDuplicateMode)
```

[Разбор связанной реализации](symbols-0846.md#sym-845162)

<a id="sym-845368"></a>

## UAvaSequenceDirector::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Director/AvaSequenceDirector.h, строка 32 · prototype

```
void UAvaSequenceDirector::Initialize(IMovieScenePlayer & InPlayer,IAvaSequenceProvider * InSequenceProvider)
```

[Разбор связанной реализации](symbols-0846.md#sym-845163)

<a id="sym-845369"></a>

## UAvaSequenceDirector::PlayScheduledSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Director/AvaSequenceDirector.h, строка 35 · prototype

```
void UAvaSequenceDirector::PlayScheduledSequences()
```

[Разбор связанной реализации](symbols-0846.md#sym-845165)

<a id="sym-845370"></a>

## UAvaSequenceDirector::PlaySequencesByLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Director/AvaSequenceDirector.h, строка 38 · prototype

```
void UAvaSequenceDirector::PlaySequencesByLabel(FName InSequenceLabel,FAvaSequencePlayParams InPlaySettings)
```

[Разбор связанной реализации](symbols-0846.md#sym-845164)

<a id="sym-845371"></a>

## UAvaSequenceDirector::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Director/AvaSequenceDirector.h, строка 41 · prototype

```
TScriptInterface<IAvaSequencePlaybackObject> UAvaSequenceDirector::GetPlaybackObject() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845158)

<a id="sym-845372"></a>

## UAvaSequenceDirector::UpdatePlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Director/AvaSequenceDirector.h, строка 43 · prototype

```
void UAvaSequenceDirector::UpdatePlaybackObject()
```

[Разбор связанной реализации](symbols-0846.md#sym-845159)

<a id="sym-845373"></a>

## UAvaSequenceDirectorBlueprint::GetSequenceInfos

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Director/AvaSequenceDirectorBlueprint.h, строка 17 · prototype

```
TConstArrayView<FAvaSequenceInfo> UAvaSequenceDirectorBlueprint::GetSequenceInfos()
```

[Разбор связанной реализации](symbols-0846.md#sym-845166)

<a id="sym-845374"></a>

## UAvaSequenceDirectorBlueprint::GetBlueprintClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Director/AvaSequenceDirectorBlueprint.h, строка 22 · prototype

```
UClass * UAvaSequenceDirectorBlueprint::GetBlueprintClass() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845167)

<a id="sym-845375"></a>

## UAvaSequenceDirectorBlueprint::GetReparentingRules

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Director/AvaSequenceDirectorBlueprint.h, строка 23 · prototype

```
void UAvaSequenceDirectorBlueprint::GetReparentingRules(TSet<const UClass * > & OutAllowedChildrenOfClasses,TSet<const UClass * > & OutDisallowedChildrenOfClasses) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845168)

<a id="sym-845376"></a>

## UAvaSequenceDirectorBlueprint::UpdateSequenceInfos

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Director/AvaSequenceDirectorBlueprint.h, строка 28 · prototype

```
void UAvaSequenceDirectorBlueprint::UpdateSequenceInfos()
```

[Разбор связанной реализации](symbols-0846.md#sym-845169)

<a id="sym-845377"></a>

## UAvaSequenceDirectorGeneratedClass::UpdateProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Director/AvaSequenceDirectorGeneratedClass.h, строка 19 · prototype

```
void UAvaSequenceDirectorGeneratedClass::UpdateProperties(UAvaSequenceDirector * InDirector)
```

[Разбор связанной реализации](symbols-0846.md#sym-845170)

<a id="sym-845378"></a>

## IAvaSequenceController::~IAvaSequenceController

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceController.h, строка 25 · prototype

```
IAvaSequenceController::~IAvaSequenceController()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-845379"></a>

## IAvaSequenceController::SetTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceController.h, строка 27 · prototype

```
void IAvaSequenceController::SetTime(const FFrameTime & InNewTime,bool bInResetState)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845380"></a>

## IAvaSequenceController::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceController.h, строка 29 · prototype

```
void IAvaSequenceController::Tick(const FAvaSequencePlayerVariant & InPlayerVariant,const FFrameTime & InDeltaFrameTime,float InDeltaSeconds)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845381"></a>

## IAvaSequenceController::GetSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceController.h, строка 31 · prototype

```
UAvaSequence * IAvaSequenceController::GetSequence() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845382"></a>

## IAvaSequenceController::GetPlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceController.h, строка 33 · prototype

```
TSharedRef<IAvaSequencePlaybackContext> IAvaSequenceController::GetPlaybackContext() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845383"></a>

## IAvaSequencePlaybackContext::~IAvaSequencePlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequencePlaybackContext.h, строка 17 · prototype

```
IAvaSequencePlaybackContext::~IAvaSequencePlaybackContext()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-845384"></a>

## IAvaSequencePlaybackContext::GetGlobalTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequencePlaybackContext.h, строка 19 · prototype

```
FFrameTime IAvaSequencePlaybackContext::GetGlobalTime() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845385"></a>

## IAvaSequencePlaybackContext::GetDeltaFrameTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequencePlaybackContext.h, строка 21 · prototype

```
FFrameTime IAvaSequencePlaybackContext::GetDeltaFrameTime() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845386"></a>

## IAvaSequencePlaybackContext::IsPlayingForwards

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequencePlaybackContext.h, строка 23 · prototype

```
bool IAvaSequencePlaybackContext::IsPlayingForwards() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845387"></a>

## IAvaSequencePlaybackContext::Continue

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequencePlaybackContext.h, строка 25 · prototype

```
void IAvaSequencePlaybackContext::Continue()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845388"></a>

## IAvaSequencePlaybackContext::Pause

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequencePlaybackContext.h, строка 27 · prototype

```
void IAvaSequencePlaybackContext::Pause()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845389"></a>

## IAvaSequencePlaybackContext::Reverse

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequencePlaybackContext.h, строка 29 · prototype

```
void IAvaSequencePlaybackContext::Reverse()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845390"></a>

## IAvaSequencePlaybackContext::JumpTo

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequencePlaybackContext.h, строка 31 · prototype

```
void IAvaSequencePlaybackContext::JumpTo(const FFrameTime & InFrameTime,bool bInEvaluateJumpedFrames)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845391"></a>

## IAvaSequencePlaybackContext::JumpToSelf

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequencePlaybackContext.h, строка 33 · prototype

```
void IAvaSequencePlaybackContext::JumpToSelf()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845392"></a>

## IAvaSequencePlaybackContext::GetMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequencePlaybackContext.h, строка 35 · prototype

```
const FAvaMark & IAvaSequencePlaybackContext::GetMark() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845393"></a>

## IAvaSequencePlaybackContext::GetAllMarks

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequencePlaybackContext.h, строка 37 · prototype

```
const TSet<FAvaMark> & IAvaSequencePlaybackContext::GetAllMarks() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845394"></a>

## IAvaSequencePlaybackContext::GetMarkedFrame

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequencePlaybackContext.h, строка 39 · prototype

```
const FMovieSceneMarkedFrame & IAvaSequencePlaybackContext::GetMarkedFrame() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845395"></a>

## IAvaSequencePlaybackContext::GetTicker

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequencePlaybackContext.h, строка 41 · prototype

```
FTSTicker & IAvaSequencePlaybackContext::GetTicker()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845396"></a>

## IAvaSequencePlaybackContext::GetChildrenInContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequencePlaybackContext.h, строка 43 · prototype

```
TConstArrayView<TWeakPtr<IAvaSequencePlaybackContext>> IAvaSequencePlaybackContext::GetChildrenInContext() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845397"></a>

## IAvaSequencePlaybackContext::ResolveFromParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequencePlaybackContext.h, строка 45 · prototype

```
void IAvaSequencePlaybackContext::ResolveFromParent(const IAvaSequencePlaybackContext & InParent)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845398"></a>

## IAvaSequenceProvider::GetSequenceProviderDebugName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceProvider.h, строка 36 · prototype

```
FName IAvaSequenceProvider::GetSequenceProviderDebugName() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845399"></a>

## IAvaSequenceProvider::OnEditorSequencerCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceProvider.h, строка 40 · prototype

```
void IAvaSequenceProvider::OnEditorSequencerCreated(const TSharedPtr<ISequencer> & InSequencer)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845400"></a>

## IAvaSequenceProvider::GetEditorSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceProvider.h, строка 42 · prototype

```
TSharedPtr<ISequencer> IAvaSequenceProvider::GetEditorSequencer() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845401"></a>

## IAvaSequenceProvider::GetDirectorBlueprint

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceProvider.h, строка 45 · prototype

```
bool IAvaSequenceProvider::GetDirectorBlueprint(UAvaSequence & InSequence,UBlueprint * & OutBlueprint)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845402"></a>

## IAvaSequenceProvider::ToUObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceProvider.h, строка 49 · prototype

```
UObject * IAvaSequenceProvider::ToUObject()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845403"></a>

## IAvaSequenceProvider::GetContextWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceProvider.h, строка 51 · prototype

```
UWorld * IAvaSequenceProvider::GetContextWorld() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845404"></a>

## IAvaSequenceProvider::CreateDirectorInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceProvider.h, строка 53 · prototype

```
bool IAvaSequenceProvider::CreateDirectorInstance(UAvaSequence & InSequence,IMovieScenePlayer & InPlayer,const FMovieSceneSequenceID & InSequenceID,UObject * & OutDirectorInstance)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845405"></a>

## IAvaSequenceProvider::AddSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceProvider.h, строка 55 · prototype

```
bool IAvaSequenceProvider::AddSequence(UAvaSequence * InSequence)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845406"></a>

## IAvaSequenceProvider::AddSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceProvider.h, строка 62 · prototype

```
uint32 IAvaSequenceProvider::AddSequences(TConstArrayView<UAvaSequence * > InSequences)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845407"></a>

## IAvaSequenceProvider::RemoveSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceProvider.h, строка 64 · prototype

```
void IAvaSequenceProvider::RemoveSequence(UAvaSequence * InSequence)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845408"></a>

## IAvaSequenceProvider::SetDefaultSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceProvider.h, строка 67 · prototype

```
void IAvaSequenceProvider::SetDefaultSequence(UAvaSequence * InSequence)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845409"></a>

## IAvaSequenceProvider::GetDefaultSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceProvider.h, строка 70 · prototype

```
UAvaSequence * IAvaSequenceProvider::GetDefaultSequence() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845410"></a>

## IAvaSequenceProvider::GetSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceProvider.h, строка 72 · prototype

```
const TArray<TObjectPtr<UAvaSequence>> & IAvaSequenceProvider::GetSequences() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845411"></a>

## IAvaSequenceProvider::GetRootSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceProvider.h, строка 74 · prototype

```
const TArray<TWeakObjectPtr<UAvaSequence>> & IAvaSequenceProvider::GetRootSequences() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845412"></a>

## IAvaSequenceProvider::GetRootSequencesMutable

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceProvider.h, строка 76 · prototype

```
TArray<TWeakObjectPtr<UAvaSequence>> & IAvaSequenceProvider::GetRootSequencesMutable()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845413"></a>

## IAvaSequenceProvider::GetOnSequenceTreeRebuilt

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceProvider.h, строка 79 · prototype

```
FSimpleMulticastDelegate & IAvaSequenceProvider::GetOnSequenceTreeRebuilt()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845414"></a>

## IAvaSequenceProvider::ScheduleRebuildSequenceTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceProvider.h, строка 82 · prototype

```
void IAvaSequenceProvider::ScheduleRebuildSequenceTree()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845415"></a>

## IAvaSequenceProvider::RebuildSequenceTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/IAvaSequenceProvider.h, строка 84 · function

```
void IAvaSequenceProvider::RebuildSequenceTree()
```

AST · строки 84–118

```
86 Объявляет — TSet<TWeakObjectPtr<UAvaSequence>> AllSequences;
87 Объявляет — TSet<TWeakObjectPtr<UAvaSequence>> ChildrenSequences;
89 Объявляет — const TArray<TObjectPtr<UAvaSequence>>& CurrentSequences = GetSequences();
91 Вызывает AllSequences.Reserve(CurrentSequences.Num())
92 Вызывает ChildrenSequences.Reserve(CurrentSequences.Num())
95 Перебор — for (const TObjectPtr<UAvaSequence>& Sequence : CurrentSequences)
97   Если (Sequence)
99     Вызывает AllSequences.Add(Sequence.Get())
100     Вызывает ChildrenSequences.Append(Sequence->GetChildren())
105 Объявляет — TArray<TWeakObjectPtr<UAvaSequence>>& RootSequencesMutable = GetRootSequencesMutable();
106 Записывает в RootSequencesMutable значение AllSequences.Difference(ChildrenSequences).Array()
109 Перебор — for (const TWeakObjectPtr<UAvaSequence>& RootSequence : RootSequencesMutable)
111   Если (RootSequence.IsValid())
113     Вызывает RootSequence->UpdateTreeNode()
117 Вызывает GetOnSequenceTreeRebuilt().Broadcast()
```

<a id="sym-845416"></a>

## FAvaMark::FAvaMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMark.h, строка 18 · prototype

```
FAvaMark::FAvaMark()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-845417"></a>

## FAvaMark::FAvaMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMark.h, строка 19 · prototype

```
FAvaMark::FAvaMark(const FMovieSceneMarkedFrame & InMarkedFrame)
```

[Разбор связанной реализации](symbols-0846.md#sym-845171)

<a id="sym-845418"></a>

## FAvaMark::FAvaMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMark.h, строка 20 · prototype

```
FAvaMark::FAvaMark(const FString & InLabel)
```

[Разбор связанной реализации](symbols-0846.md#sym-845172)

<a id="sym-845419"></a>

## FAvaMark::FAvaMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMark.h, строка 21 · prototype

```
FAvaMark::FAvaMark(const FStringView & InLabel)
```

[Разбор связанной реализации](symbols-0846.md#sym-845173)

<a id="sym-845420"></a>

## FAvaMark::CopyFromMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMark.h, строка 24 · prototype

```
void FAvaMark::CopyFromMark(const FAvaMark & InOther)
```

[Разбор связанной реализации](symbols-0846.md#sym-845174)

Комментарий исходника

```
Set all Values without changing its Label or Frames
```

<a id="sym-845421"></a>

## FAvaMark::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMark.h, строка 26 · function

```
bool FAvaMark::operator ==(const FAvaMark & Other) const
```

Результат определяет оператор == для левого операнда Label и правого операнда Other.Label.

AST · строки 26–29

```
28 Возвращает Label == Other.Label
```

<a id="sym-845422"></a>

## FAvaMark::GetLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMark.h, строка 31 · function

```
FStringView FAvaMark::GetLabel() const
```

AST · строки 31–31

```
31 Возвращает Label
```

<a id="sym-845423"></a>

## FAvaMark::GetLabelPropertyName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMark.h, строка 33 · function

```
const FName FAvaMark::GetLabelPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FAvaMark, Label. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает GET_MEMBER_NAME_CHECKED(FAvaMark, Label)
```

<a id="sym-845424"></a>

## GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMark.h, строка 38 · function

```
uint32 GetTypeHash(const FAvaMark & InMark)
```

Возвращает результат GetTypeHash с аргументами InMark.Label. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает GetTypeHash(InMark.Label)
```

<a id="sym-845425"></a>

## FAvaMarkRole::FAvaMarkRole

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMarkRole.h, строка 24 · prototype

```
FAvaMarkRole::FAvaMarkRole()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-845426"></a>

## FAvaMarkRole::~FAvaMarkRole

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMarkRole.h, строка 26 · function

```
FAvaMarkRole::~FAvaMarkRole()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-845427"></a>

## FAvaMarkRole::GetRole

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMarkRole.h, строка 28 · prototype

```
EAvaMarkRole FAvaMarkRole::GetRole() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845428"></a>

## FAvaMarkRole::Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMarkRole.h, строка 30 · prototype

```
EAvaMarkRoleReply FAvaMarkRole::Execute()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845429"></a>

## FAvaMarkRole::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMarkRole.h, строка 32 · function

```
void FAvaMarkRole::Reset()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-845430"></a>

## FAvaMarkInstance::FAvaMarkInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMarkRole.h, строка 42 · prototype

```
FAvaMarkInstance::FAvaMarkInstance()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-845431"></a>

## FAvaMarkInstance::FAvaMarkInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMarkRole.h, строка 44 · function

```
FAvaMarkInstance::FAvaMarkInstance(const FAvaMark & InMark,const FFrameNumber & InFrame)
```

AST · строки 44–50

```
45 Инициализирует — : Label(InMark.GetLabel()) , Frame(InFrame) , MaxPlayCounts(InMark.LimitPlayCount) , bPlayCountEnabled(InMark.bLimitPlayCountEnabled)
49 Пустое тело функции.
```

<a id="sym-845432"></a>

## FAvaMarkInstance::FAvaMarkInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMarkRole.h, строка 52 · function

```
FAvaMarkInstance::FAvaMarkInstance(const TSharedPtr<IAvaSequencePlaybackContext> & InContext)
```

AST · строки 52–55

```
53 Инициализирует — : FAvaMarkInstance(InContext->GetMark(), InContext->GetMarkedFrame().FrameNumber)
54 Пустое тело функции.
```

<a id="sym-845433"></a>

## GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMarkRole.h, строка 57 · function

```
uint32 GetTypeHash(const FAvaMarkInstance & Instance)
```

AST · строки 57–60

```
59 Возвращает HashCombine(GetTypeHash(Instance.Label), GetTypeHash(Instance.Frame))
```

<a id="sym-845434"></a>

## FAvaMarkInstance::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMarkRole.h, строка 62 · function

```
bool FAvaMarkInstance::operator ==(const FAvaMarkInstance & Other) const
```

AST · строки 62–65

```
64 Возвращает this->Label == Other.Label && this->Frame == Other.Frame
```

<a id="sym-845435"></a>

## FAvaMarkInstance::IncreasePlayCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMarkRole.h, строка 67 · function

```
void FAvaMarkInstance::IncreasePlayCount()
```

AST · строки 67–73

```
69 Если (bPlayCountEnabled)
71   Операция — ++PlayCounts
```

<a id="sym-845436"></a>

## FAvaMarkInstance::CanExecuteMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMarkRole.h, строка 75 · function

```
bool FAvaMarkInstance::CanExecuteMark() const
```

AST · строки 75–82

```
77 Если (!bPlayCountEnabled)
79   Возвращает true
81 Возвращает PlayCounts <= MaxPlayCounts
```

<a id="sym-845437"></a>

## FAvaMarkRoleHandler::RegisterRole

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMarkRole.h, строка 105 · function

```
void FAvaMarkRoleHandler::RegisterRole()
```

AST · строки 105–109

```
107 Объявляет — TSharedPtr<FAvaMarkRole> MarkRole = MakeShared<InMarkRoleType>();
108 Вызывает MarkRoles.Add(MarkRole->GetRole(), MarkRole)
```

<a id="sym-845438"></a>

## FAvaMarkRoleHandler::IsMarkValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMarkRole.h, строка 111 · function

```
bool FAvaMarkRoleHandler::IsMarkValid(const FAvaMark & InMark,const FFrameNumber & InFrame,EPlayDirection InPlayDirection) const
```

AST · строки 111–147

```
113 Объявляет — const FAvaMarkInstance* const MarkInstance = MarkInstances.Find(FAvaMarkInstance(InMark, InFrame));
114 Если (MarkInstance && !MarkInstance->CanExecuteMark())
116   Возвращает false
120 Если (InMark.bLimitPlayCountEnabled && InMark.LimitPlayCount == 0)
122   Возвращает false
126 Если (InMark.Role == EAvaMarkRole::None)
128   Возвращает false
131 Если (InMark.Direction == EAvaMarkDirection::Both)
133   Возвращает true
136 Если (InMark.Direction == EAvaMarkDirection::Forwards && InPlayDirection == EPlayDirection::Forwards)
138   Возвращает true
141 Если (InMark.Direction == EAvaMarkDirection::Backwards && InPlayDirection == EPlayDirection::Backwards)
143   Возвращает true
146 Возвращает false
```

<a id="sym-845439"></a>

## FAvaMarkRoleHandler::ExecuteRole

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMarkRole.h, строка 149 · function

```
EAvaMarkRoleReply FAvaMarkRoleHandler::ExecuteRole(const TSharedPtr<IAvaSequencePlaybackContext> & InContext)
```

AST · строки 149–175

```
151 Если (!InContext.IsValid())
153   Возвращает EAvaMarkRoleReply::NotExecuted
156 Если (TSharedPtr<FAvaMarkRole>* const FoundRole = MarkRoles.Find(InContext->GetMark().Role))
158   Если (FoundRole->IsValid())
160     Объявляет — FAvaMarkRole& MarkRole = *(FoundRole->Get());
161     Записывает в MarkRole.Context значение InContext
163     Объявляет — FAvaMarkInstance& Instance = MarkInstances.FindOrAdd(InContext);
165     Вызывает Instance.IncreasePlayCount()
167     Если (Instance.CanExecuteMark())
169       Возвращает MarkRole.Execute()
174 Возвращает EAvaMarkRoleReply::NotExecuted
```

<a id="sym-845440"></a>

## FAvaMarkRoleHandler::ResetMarkStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMarkRole.h, строка 177 · function

```
void FAvaMarkRoleHandler::ResetMarkStates()
```

AST · строки 177–187

```
179 Перебор — for (const TPair<EAvaMarkRole, TSharedPtr<FAvaMarkRole>>& Pair : MarkRoles)
181   Если (Pair.Value.IsValid())
183     Вызывает Pair.Value->Reset()
186 Вызывает MarkInstances.Reset()
```

<a id="sym-845441"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Marks/AvaMarkShared.h, строка 59 · prototype

```
ENUM_CLASS_FLAGS(EAvaMarkRoleReply)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-845442"></a>

## FAvaTransitionContinueSequenceTask::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionContinueSequenceTask.h, строка 15 · prototype

```
FText FAvaTransitionContinueSequenceTask::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845195)

<a id="sym-845443"></a>

## FAvaTransitionContinueSequenceTask::ExecuteSequenceTask

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionContinueSequenceTask.h, строка 20 · prototype

```
TArray<UAvaSequencePlayer * > FAvaTransitionContinueSequenceTask::ExecuteSequenceTask(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845196)

Комментарий исходника

```
~ Begin FAvaTransitionSequenceTaskBase
```

<a id="sym-845444"></a>

## FAvaTransitionInitializeSequence::GetInstanceDataType

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionInitializeSequence.h, строка 29 · function

```
const UStruct * FAvaTransitionInitializeSequence::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-845445"></a>

## FAvaTransitionInitializeSequence::GetWaitType

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionInitializeSequence.h, строка 33 · prototype

```
EAvaTransitionSequenceWaitType FAvaTransitionInitializeSequence::GetWaitType(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845197)

Комментарий исходника

```
~ Begin FAvaTransitionSequenceTaskBase
```

<a id="sym-845446"></a>

## FAvaTransitionInitializeSequence::ExecuteSequenceTask

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionInitializeSequence.h, строка 34 · prototype

```
TArray<UAvaSequencePlayer * > FAvaTransitionInitializeSequence::ExecuteSequenceTask(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845198)

<a id="sym-845447"></a>

## FAvaTransitionPlaySequenceTask::GetInstanceDataType

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionPlaySequenceTask.h, строка 27 · function

```
const UStruct * FAvaTransitionPlaySequenceTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-845448"></a>

## FAvaTransitionPlaySequenceTask::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionPlaySequenceTask.h, строка 29 · prototype

```
FText FAvaTransitionPlaySequenceTask::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845199)

<a id="sym-845449"></a>

## FAvaTransitionPlaySequenceTask::ExecuteSequenceTask

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionPlaySequenceTask.h, строка 34 · prototype

```
TArray<UAvaSequencePlayer * > FAvaTransitionPlaySequenceTask::ExecuteSequenceTask(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845200)

Комментарий исходника

```
~ Begin FAvaTransitionSequenceTaskBase
```

<a id="sym-845450"></a>

## FAvaTransitionSequenceTask::GetInstanceDataType

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionSequenceTask.h, строка 27 · function

```
const UStruct * FAvaTransitionSequenceTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-845451"></a>

## FAvaTransitionSequenceTask::GetWaitType

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionSequenceTask.h, строка 31 · prototype

```
EAvaTransitionSequenceWaitType FAvaTransitionSequenceTask::GetWaitType(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845201)

Комментарий исходника

```
~ Begin FAvaTransitionSequenceTaskBase
```

<a id="sym-845452"></a>

## FAvaTransitionSequenceTaskBase::ExecuteSequenceTask

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionSequenceTaskBase.h, строка 56 · prototype

```
TArray<UAvaSequencePlayer * > FAvaTransitionSequenceTaskBase::ExecuteSequenceTask(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845202)

Комментарий исходника

```
Execute the Sequence Task (overriden by implementation)
@return the sequence players that are relevant to the task
```

<a id="sym-845453"></a>

## FAvaTransitionSequenceTaskBase::GetWaitType

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionSequenceTaskBase.h, строка 59 · function

```
EAvaTransitionSequenceWaitType FAvaTransitionSequenceTaskBase::GetWaitType(FStateTreeExecutionContext & InContext) const
```

AST · строки 59–62

```
61 Возвращает EAvaTransitionSequenceWaitType::None
```

<a id="sym-845454"></a>

## FAvaTransitionSequenceTaskBase::IsSequenceQueryValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionSequenceTaskBase.h, строка 65 · prototype

```
bool FAvaTransitionSequenceTaskBase::IsSequenceQueryValid(const FInstanceDataType & InInstanceData) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845203)

Комментарий исходника

```
Determines whether the Current Sequence information is valid for query
```

<a id="sym-845455"></a>

## FAvaTransitionSequenceTaskBase::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionSequenceTaskBase.h, строка 68 · prototype

```
IAvaSequencePlaybackObject * FAvaTransitionSequenceTaskBase::GetPlaybackObject(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845204)

Комментарий исходника

```
Attempts to Retrieve the Playback Object from the given Execution Context
```

<a id="sym-845456"></a>

## FAvaTransitionSequenceTaskBase::GetActiveSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionSequenceTaskBase.h, строка 71 · prototype

```
TArray<TWeakObjectPtr<UAvaSequence>> FAvaTransitionSequenceTaskBase::GetActiveSequences(TConstArrayView<UAvaSequencePlayer * > InSequencePlayers) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845205)

Комментарий исходника

```
Gets all the Sequences from the provided Sequence Players that are Active (playing)
```

<a id="sym-845457"></a>

## FAvaTransitionSequenceTaskBase::WaitForActiveSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionSequenceTaskBase.h, строка 79 · prototype

```
EStateTreeRunStatus FAvaTransitionSequenceTaskBase::WaitForActiveSequences(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845208)

Комментарий исходника

```
Helper function to determine the Tree Run Status by updating and checking if all activated Sequence Players
are in a state that match the Wait Type
@param InContext the execution context where the Instance Data of the Active Sequences is retrieved
@return the suggested tree run status
```

<a id="sym-845458"></a>

## FAvaTransitionSequenceTaskBase::StopActiveSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionSequenceTaskBase.h, строка 85 · prototype

```
void FAvaTransitionSequenceTaskBase::StopActiveSequences(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845209)

Комментарий исходника

```
Helper function to stop all the currently active sequences
@param InContext the execution context where the Instance Data of the Active Sequences is retrieved
```

<a id="sym-845459"></a>

## FAvaTransitionSequenceTaskBase::GetSequenceQueryText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionSequenceTaskBase.h, строка 87 · prototype

```
FText FAvaTransitionSequenceTaskBase::GetSequenceQueryText(const FInstanceDataType & InInstanceData,EStateTreeNodeFormatting InFormatting) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845210)

<a id="sym-845460"></a>

## FAvaTransitionSequenceTaskBase::EnterState

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionSequenceTaskBase.h, строка 90 · prototype

```
EStateTreeRunStatus FAvaTransitionSequenceTaskBase::EnterState(FStateTreeExecutionContext & InContext,const FStateTreeTransitionResult & InTransition) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845211)

Комментарий исходника

```
~ Begin FStateTreeTaskBase
```

<a id="sym-845461"></a>

## FAvaTransitionSequenceTaskBase::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionSequenceTaskBase.h, строка 91 · prototype

```
EStateTreeRunStatus FAvaTransitionSequenceTaskBase::Tick(FStateTreeExecutionContext & InContext,const float InDeltaTime) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845212)

<a id="sym-845462"></a>

## FAvaTransitionSequenceTaskBase::ExitState

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionSequenceTaskBase.h, строка 92 · prototype

```
void FAvaTransitionSequenceTaskBase::ExitState(FStateTreeExecutionContext & InContext,const FStateTreeTransitionResult & InTransition) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845213)

<a id="sym-845463"></a>

## FAvaTransitionSequenceTaskBase::GetInstanceDataType

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionSequenceTaskBase.h, строка 96 · function

```
const UStruct * FAvaTransitionSequenceTaskBase::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-845464"></a>

## FAvaTransitionSequenceTaskBase::Link

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionSequenceTaskBase.h, строка 97 · prototype

```
bool FAvaTransitionSequenceTaskBase::Link(FStateTreeLinker & InLinker)
```

[Разбор связанной реализации](symbols-0846.md#sym-845214)

<a id="sym-845465"></a>

## FAvaTransitionSequenceUtils::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionSequenceUtils.h, строка 20 · prototype

```
IAvaSequencePlaybackObject * FAvaTransitionSequenceUtils::GetPlaybackObject(const FAvaTransitionContext & InTransitionContext,const UAvaSequenceSubsystem & InSequenceSubsystem)
```

[Разбор связанной реализации](symbols-0846.md#sym-845215)

Комментарий исходника

```
Attempts to Retrieve the Playback Object from the given Execution Context
```

<a id="sym-845466"></a>

## FAvaTransitionSequenceUtils::UpdatePlayerRunStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionSequenceUtils.h, строка 24 · prototype

```
EStateTreeRunStatus FAvaTransitionSequenceUtils::UpdatePlayerRunStatus(const IAvaSequencePlaybackObject & InPlaybackObject,TArray<TWeakObjectPtr<UAvaSequence>> & InOutSequences,EAvaTransitionSequenceWaitType InWaitType)
```

[Разбор связанной реализации](symbols-0846.md#sym-845216)

Комментарий исходника

```
Retrieves the Player Run Status and Updates the Sequence Array for a given Wait Type
```

<a id="sym-845467"></a>

## FAvaTransitionSequenceUtils::GetSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionSequenceUtils.h, строка 29 · prototype

```
TArray<TWeakObjectPtr<UAvaSequence>> FAvaTransitionSequenceUtils::GetSequences(TConstArrayView<UAvaSequencePlayer * > InSequencePlayers)
```

[Разбор связанной реализации](symbols-0846.md#sym-845218)

Комментарий исходника

```
Retrieves an array of Weak Sequences based on a list of Sequence Players
```

<a id="sym-845468"></a>

## FAvaTransitionWaitForAllSequencesTask::EnterState

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionWaitForAllSequencesTask.h, строка 17 · prototype

```
EStateTreeRunStatus FAvaTransitionWaitForAllSequencesTask::EnterState(FStateTreeExecutionContext & InContext,const FStateTreeTransitionResult & InTransition) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845221)

Комментарий исходника

```
~ Begin FStateTreeTaskBase
```

<a id="sym-845469"></a>

## FAvaTransitionWaitForAllSequencesTask::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionWaitForAllSequencesTask.h, строка 18 · prototype

```
EStateTreeRunStatus FAvaTransitionWaitForAllSequencesTask::Tick(FStateTreeExecutionContext & InContext,const float InDeltaTime) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845222)

<a id="sym-845470"></a>

## FAvaTransitionWaitForAllSequencesTask::GetInstanceDataType

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionWaitForAllSequencesTask.h, строка 22 · function

```
const UStruct * FAvaTransitionWaitForAllSequencesTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-845471"></a>

## FAvaTransitionWaitForAllSequencesTask::Link

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionWaitForAllSequencesTask.h, строка 23 · prototype

```
bool FAvaTransitionWaitForAllSequencesTask::Link(FStateTreeLinker & InLinker)
```

[Разбор связанной реализации](symbols-0846.md#sym-845223)

<a id="sym-845472"></a>

## FAvaTransitionWaitForAllSequencesTask::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionWaitForAllSequencesTask.h, строка 26 · prototype

```
IAvaSequencePlaybackObject * FAvaTransitionWaitForAllSequencesTask::GetPlaybackObject(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845224)

<a id="sym-845473"></a>

## FAvaTransitionWaitForAllSequencesTask::WaitForAllSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionWaitForAllSequencesTask.h, строка 28 · prototype

```
EStateTreeRunStatus FAvaTransitionWaitForAllSequencesTask::WaitForAllSequences(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845225)

<a id="sym-845474"></a>

## FAvaTransitionWaitForSequenceTask::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionWaitForSequenceTask.h, строка 15 · prototype

```
FText FAvaTransitionWaitForSequenceTask::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845226)

<a id="sym-845475"></a>

## FAvaTransitionWaitForSequenceTask::ExecuteSequenceTask

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Public/Transition/AvaTransitionWaitForSequenceTask.h, строка 20 · prototype

```
TArray<UAvaSequencePlayer * > FAvaTransitionWaitForSequenceTask::ExecuteSequenceTask(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845227)

Комментарий исходника

```
~ Begin FAvaTransitionSequenceTaskBase
```

<a id="sym-845476"></a>

## FAvaSequenceDefaultTags::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequenceDefaultTags.cpp, строка 8 · function

```
const FAvaSequenceDefaultTags & FAvaSequenceDefaultTags::Get()
```

Границы Ctags · строки 8–12

```
10 Объявляет — static const FAvaSequenceDefaultTags DefaultTags;
11 Возвращает DefaultTags
```

<a id="sym-845477"></a>

## FAvaSequenceDefaultTags::FAvaSequenceDefaultTags

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequenceDefaultTags.cpp, строка 14 · function

```
FAvaSequenceDefaultTags::FAvaSequenceDefaultTags()
```

AST · строки 14–21

```
16 Объявляет — TSoftObjectPtr<UAvaTagCollection> TagCollection(FSoftObjectPath(TEXT("/Avalanche/Tags/DefaultSequenceTags.DefaultSequenceTags")));
18 Записывает в In значение FAvaTagSoftHandle(TagCollection, FAvaTagId(FGuid(0x42E03738, 0x41702862, 0x08B6C195, 0x897C5ED5)))
19 Записывает в Out значение FAvaTagSoftHandle(TagCollection, FAvaTagId(FGuid(0xD9F19093, 0x483551E9, 0x9B69D08F, 0xEFCD0763)))
20 Записывает в Change значение FAvaTagSoftHandle(TagCollection, FAvaTagId(FGuid(0xA5C8CC77, 0x4CDD1700, 0x226A32A2, 0xD58A039B)))
```

<a id="sym-845478"></a>

## FAvaSequenceEditor::CanCreateEvents

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequenceEditor.cpp, строка 14 · function

```
bool FAvaSequenceEditor::CanCreateEvents(UMovieSceneSequence * InSequence) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–17

```
16 Возвращает true
```

<a id="sym-845479"></a>

## FAvaSequenceEditor::CanCreateDirectorBlueprint

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequenceEditor.cpp, строка 19 · function

```
bool FAvaSequenceEditor::CanCreateDirectorBlueprint(UMovieSceneSequence * Sequence) const
```

AST · строки 19–33

```
21 Ветка препроцессора — #if WITH_EDITOR
22   Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
23   Объявляет — const TSharedPtr<IClassViewerFilter>& GlobalClassFilter = ClassViewerModule.GetGlobalClassViewerFilter();
24   Объявляет — TSharedRef<FClassViewerFilterFuncs> ClassFilterFuncs = ClassViewerModule.CreateFilterFuncs();
25   Объявляет — FClassViewerInitializationOptions ClassViewerOptions = {};
27   Если (GlobalClassFilter.IsValid())
29     Возвращает GlobalClassFilter->IsClassAllowed(ClassViewerOptions, UBlueprint::StaticClass(), ClassFilterFuncs)
32 Возвращает true
```

<a id="sym-845480"></a>

## FAvaSequenceEditor::GetBlueprintForSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequenceEditor.cpp, строка 35 · function

```
UBlueprint * FAvaSequenceEditor::GetBlueprintForSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 35–54

```
37 Объявляет — UAvaSequence* const Sequence = CastChecked<UAvaSequence>(InSequence);
38 Если (!Sequence)
40   Возвращает nullptr
43 Объявляет — UBlueprint* DirectorBlueprint = nullptr;
46 Объявляет — IAvaSequenceProvider* const Provider = Sequence->GetSequenceProvider();
47 Если (Provider && Provider->GetDirectorBlueprint(*Sequence, DirectorBlueprint))
49   Возвращает DirectorBlueprint
52 Записывает в DirectorBlueprint значение Sequence->GetDirectorBlueprint()
53 Возвращает DirectorBlueprint
```

<a id="sym-845481"></a>

## FAvaSequenceEditor::CreateBlueprintForSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequenceEditor.cpp, строка 56 · function

```
UBlueprint * FAvaSequenceEditor::CreateBlueprintForSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 56–79

```
58 Объявляет — UBlueprint* Blueprint = GetBlueprintForSequence(InSequence);
60 Если (!ensureMsgf(!Blueprint, TEXT("Should not call CreateBlueprintForSequence when one already exists")))
62   Возвращает Blueprint
65 Объявляет — UAvaSequence* const Sequence = CastChecked<UAvaSequence>(InSequence);
67 Записывает в Blueprint значение FKismetEditorUtilities::CreateBlueprint(UAvaSequenceDirector::StaticClass() , InSequence , *Sequence->GetDirectorBlueprintName() , BPTYPE_Normal , UAvaSequenceDirectorBlueprint::StaticClass() , UAvaSequenceDirectorGeneratedClass::StaticClass())
74 Вызывает Blueprint->ClearFlags(RF_Public | RF_Standalone)
76 Вызывает Sequence->SetDirectorBlueprint(Blueprint)
78 Возвращает Blueprint
```

<a id="sym-845482"></a>

## FAvaSequenceEditor::CanCreateEvents

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequenceEditor.h, строка 11 · prototype

```
bool FAvaSequenceEditor::CanCreateEvents(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845478)

Комментарий исходника

```
~ Begin FMovieSceneSequenceEditor
```

<a id="sym-845483"></a>

## FAvaSequenceEditor::CanCreateDirectorBlueprint

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequenceEditor.h, строка 12 · prototype

```
bool FAvaSequenceEditor::CanCreateDirectorBlueprint(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845479)

<a id="sym-845484"></a>

## FAvaSequenceEditor::GetBlueprintForSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequenceEditor.h, строка 13 · prototype

```
UBlueprint * FAvaSequenceEditor::GetBlueprintForSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845480)

<a id="sym-845485"></a>

## FAvaSequenceEditor::CreateBlueprintForSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequenceEditor.h, строка 14 · prototype

```
UBlueprint * FAvaSequenceEditor::CreateBlueprintForSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845481)

<a id="sym-845486"></a>

## TAvaSequenceItemDelegate::AddListener

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequenceItemShared.h, строка 22 · function

```
FDelegateHandle TAvaSequenceItemDelegate::AddListener(const typename InMulticastDelegateType::FDelegate & InDelegate)
```

Возвращает результат MulticastDelegate.Add с аргументами InDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает MulticastDelegate.Add(InDelegate)
```

<a id="sym-845487"></a>

## TAvaSequenceItemDelegate::RemoveListener

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequenceItemShared.h, строка 27 · function

```
bool TAvaSequenceItemDelegate::RemoveListener(const FDelegateHandle & InDelegateHandle)
```

Возвращает результат MulticastDelegate.Remove с аргументами InDelegateHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает MulticastDelegate.Remove(InDelegateHandle)
```

<a id="sym-845488"></a>

## TAvaSequenceItemDelegate::RemoveListener

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequenceItemShared.h, строка 32 · function

```
int32 TAvaSequenceItemDelegate::RemoveListener(FDelegateUserObjectConst InUserObject)
```

Возвращает результат MulticastDelegate.RemoveAll с аргументами InUserObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает MulticastDelegate.RemoveAll(InUserObject)
```

<a id="sym-845489"></a>

## TAvaSequenceItemDelegate::Broadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequenceItemShared.h, строка 38 · function

```
void TAvaSequenceItemDelegate::Broadcast()
```

Передаёт управление MulticastDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает MulticastDelegate.Broadcast()
```

<a id="sym-845490"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 59 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAvaSequencer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-845491"></a>

## UE::AvaSequencer::Private::SetObjectSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 65 · function

```
void UE::AvaSequencer::Private::SetObjectSelection(USelection * InSelection,const TArray<UObject * > & InObjects,bool bIsTransactional)
```

AST · строки 65–85

```
67 Если (!InSelection)
69   Завершает вызов без значения
72 Если (bIsTransactional)
74   Вызывает InSelection->Modify()
76 Вызывает InSelection->BeginBatchSelectOperation()
77 Вызывает InSelection->DeselectAll()
79 Перебор — for (UObject* const Object : InObjects)
81   Вызывает InSelection->Select(Object)
84 Вызывает InSelection->EndBatchSelectOperation(bIsTransactional)
```

<a id="sym-845492"></a>

## UE::AvaSequencer::Private::FScopedSelection::FScopedSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 89 · function

```
UE::AvaSequencer::Private::FScopedSelection::FScopedSelection(USelection * InTargetSelection,USelection * InSourceSelection)
```

AST · строки 89–99

```
90 Инициализирует — : TargetSelection(InTargetSelection)
92 Вызывает check(InTargetSelection && InSourceSelection)
94 Объявляет — TArray<UObject*> SourceSelectedObjects;
95 Вызывает InSourceSelection->GetSelectedObjects(SourceSelectedObjects)
97 Вызывает TargetSelection->GetSelectedObjects(OriginalTargetSelectedObjects)
98 Вызывает SetObjectSelection(TargetSelection, SourceSelectedObjects, false)
```

<a id="sym-845493"></a>

## UE::AvaSequencer::Private::FScopedSelection::~FScopedSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 101 · function

```
UE::AvaSequencer::Private::FScopedSelection::~FScopedSelection()
```

AST · строки 101–105

```
103 Вызывает check(TargetSelection)
104 Вызывает SetObjectSelection(TargetSelection, OriginalTargetSelectedObjects, false)
```

<a id="sym-845494"></a>

## UE::AvaSequencer::Private::RenameBindingRecursive

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 132 · function

```
void UE::AvaSequencer::Private::RenameBindingRecursive(AActor * InActor,const FRenameBindingParams & InParams,const FRenameBindingSequenceParams & InSequenceParams)
```

AST · строки 132–181

```
135 Вызывает check(InActor && InParams.SequenceHierarchy && InParams.EvaluationState)
137 Если (!InSequenceParams.Sequence)
139   Завершает вызов без значения
142 Объявляет — UMovieScene* const MovieScene = InSequenceParams.Sequence->GetMovieScene();
143 Если (!MovieScene)
145   Завершает вызов без значения
148 Вызывает InParams.EvaluationState->AssignSequence(InSequenceParams.SequenceId, *InSequenceParams.Sequence, InParams.PlaybackState)
150 Объявляет — const FGuid ObjectId = InParams.EvaluationState->FindObjectId(*InActor, InSequenceParams.SequenceId, InParams.PlaybackState);
151 Если (ObjectId.IsValid())
153   Если (FMovieScenePossessable* Possessable = MovieScene->FindPossessable(ObjectId))
155     Вызывает InSequenceParams.Sequence->Modify()
156     Вызывает Possessable->SetName(InActor->GetActorLabel())
158   Иначе
158     Если (FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(ObjectId))
160       Вызывает InSequenceParams.Sequence->Modify()
161       Вызывает Spawnable->SetName(InActor->GetActorLabel())
166 Если (const FMovieSceneSequenceHierarchyNode* Node = InParams.SequenceHierarchy->FindNode(InSequenceParams.SequenceId))
168   Перебор — for (FMovieSceneSequenceIDRef ChildId : Node->Children)
170     Если (const FMovieSceneSubSequenceData* SubData = InParams.SequenceHierarchy->FindSubData(ChildId))
172       Объявляет — const FRenameBindingSequenceParams ChildSequenceParams { .Sequence = SubData->GetSequence(), .SequenceId = ChildId };
177       Вызывает RenameBindingRecursive(InActor, InParams, ChildSequenceParams)
```

<a id="sym-845495"></a>

## FAvaSequencer::FAvaSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 186 · function

```
FAvaSequencer::FAvaSequencer(IAvaSequencerProvider & InProvider,FAvaSequencerArgs && InArgs)
```

AST · строки 186–236

```
187 Инициализирует — : Provider(InProvider) , CommandList(MakeShared<FUICommandList>()) , CleanView(MakeShared<FAvaSequencerCleanView>()) , bUseCustomCleanPlaybackMode(InArgs.bUseCustomCleanPlaybackMode) , bCanProcessSequencerSelections(InArgs.bCanProcessSequencerSelections)
193 Записывает в SequencerController значение MoveTemp(InArgs.SequencerController)
195 Записывает в SequencerActions значение { MakeShared<FAvaStaggerTool>(*this), }
200 Вызывает BindCommands()
202 Записывает в OnSequenceEditUndoHandle значение UAvaSequence::OnSequenceEditUndo().AddRaw(this, &FAvaSequencer::OnSequenceEditUndo)
204 Записывает в OnSequenceStartedHandle значение UAvaSequencePlayer::OnSequenceStarted().AddLambda( [this](UAvaSequencePlayer*, UAvaSequence*){ return NotifyOnSequencePlayed(); })
207 Записывает в OnSequenceFinishedHandle значение UAvaSequencePlayer::OnSequenceFinished().AddLambda( [this](UAvaSequencePlayer*, UAvaSequence*){ return NotifyOnSequenceStopped(); })
210 Записывает в OnActorLabelChangedHandle значение FCoreDelegates::OnActorLabelChanged.AddRaw(this, &FAvaSequencer::OnActorLabelChanged)
213 Объявляет — ISequencerModule& SequencerModule = FAvaSequencerUtils::GetSequencerModule();
215 Объявляет — const int32 NewIndex = SequencerModule.GetAddTrackMenuExtensibilityManager()->GetExtenderDelegates().Add( FAssetEditorExtender::CreateRaw(this, &FAvaSequencer::GetAddTrackSequencerExtender));
218 Записывает в SequencerAddTrackExtenderHandle значение SequencerModule.GetAddTrackMenuExtensibilityManager()->GetExtenderDelegates()[NewIndex].GetHandle()
220 Записывает в SidebarExtender значение MakeShared<FExtender>()
222 Вызывает SidebarExtender->AddMenuExtension( TEXT("MarkedFrames"), EExtensionHook::After, CommandList, FMenuExtensionDelegate::CreateRaw(this, &FAvaSequencer::ExtendSidebarMarkedFramesMenu))
228 Вызывает SequencerModule.GetSidebarExtensibilityManager()->AddExtender(SidebarExtender)
232 Если (GEditor)
234   Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-845496"></a>

## FAvaSequencer::FAvaSequencer::__anon794eb2a00102

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 205 · function

```
FAvaSequencer::FAvaSequencer::__anon794eb2a00102(UAvaSequencePlayer*, UAvaSequence*)
```

Лямбда AST · строки 205–205

```
205 Захват лямбды — [this]
205 Возвращает NotifyOnSequencePlayed()
```

<a id="sym-845497"></a>

## FAvaSequencer::FAvaSequencer::__anon794eb2a00202

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 208 · function

```
FAvaSequencer::FAvaSequencer::__anon794eb2a00202(UAvaSequencePlayer*, UAvaSequence*)
```

Лямбда AST · строки 208–208

```
208 Захват лямбды — [this]
208 Возвращает NotifyOnSequenceStopped()
```

<a id="sym-845498"></a>

## FAvaSequencer::~FAvaSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 238 · function

```
FAvaSequencer::~FAvaSequencer()
```

AST · строки 238–284

```
240 Вызывает UAvaSequence::OnSequenceEditUndo().Remove(OnSequenceEditUndoHandle)
241 Вызывает OnSequenceEditUndoHandle.Reset()
243 Вызывает UAvaSequencePlayer::OnSequenceStarted().Remove(OnSequenceStartedHandle)
244 Вызывает OnSequenceStartedHandle.Reset()
246 Вызывает UAvaSequencePlayer::OnSequenceFinished().Remove(OnSequenceFinishedHandle)
247 Вызывает OnSequenceFinishedHandle.Reset()
249 Вызывает FCoreDelegates::OnActorLabelChanged.Remove(OnActorLabelChangedHandle)
250 Вызывает OnActorLabelChangedHandle.Reset()
252 Если (GEditor)
254   Вызывает GEditor->UnregisterForUndo(this)
257 Если (FAvaSequencerUtils::IsSequencerModuleLoaded())
259   Объявляет — ISequencerModule& SequencerModule = FAvaSequencerUtils::GetSequencerModule();
260   Вызывает SequencerModule.GetAddTrackMenuExtensibilityManager()->GetExtenderDelegates().RemoveAll( [this](const FAssetEditorExtender& Extender) { return SequencerAddTrackExtenderHandle == Extender.GetHandle(); })
267 Если (const TSharedPtr<ISequencer> Sequencer = SequencerWeak.Pin())
269   Вызывает Sequencer->UnregisterDrawerSection(SidebarDrawerId, FAvaSequenceTreeDetails::UniqueId)
270   Вызывает Sequencer->UnregisterDrawerSection(SidebarDrawerId, FAvaSequencePlaybackDetails::UniqueId)
271   Вызывает Sequencer->UnregisterDrawerSection(SidebarDrawerId, FAvaSequenceSettingsDetails::UniqueId)
273   Вызывает Sequencer->UnregisterDrawer(SidebarDrawerId)
275   Если (SidebarExtender.IsValid())
277     Объявляет — ISequencerModule& SequencerModule = FAvaSequencerUtils::GetSequencerModule();
279     Вызывает SequencerModule.GetSidebarExtensibilityManager()->RemoveExtender(SidebarExtender)
281     Вызывает SidebarExtender.Reset()
```

<a id="sym-845499"></a>

## FAvaSequencer::~FAvaSequencer::__anon794eb2a00302

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 262 · function

```
FAvaSequencer::~FAvaSequencer::__anon794eb2a00302(const FAssetEditorExtender& Extender)
```

Лямбда AST · строки 262–264

```
261 Захват лямбды — [this]
263 Возвращает SequencerAddTrackExtenderHandle == Extender.GetHandle()
```

<a id="sym-845500"></a>

## FAvaSequencer::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 286 · function

```
void FAvaSequencer::BindCommands()
```

AST · строки 286–320

```
288 Объявляет — const FAvaSequencerCommands& AvaSequencerCommands = FAvaSequencerCommands::Get();
290 Перебор — for (const TSharedRef<FAvaSequencerAction>& SequencerAction : SequencerActions)
292   Вызывает SequencerAction->MapAction(CommandList)
295 Вызывает CommandList->MapAction(AvaSequencerCommands.ApplyCurrentState , FExecuteAction::CreateRaw(this, &FAvaSequencer::ApplyCurrentState))
298 Вызывает CommandList->MapAction(AvaSequencerCommands.FixBindingPaths , FExecuteAction::CreateRaw(this, &FAvaSequencer::FixBindingPaths))
301 Вызывает CommandList->MapAction(AvaSequencerCommands.FixInvalidBindings , FExecuteAction::CreateRaw(this, &FAvaSequencer::FixInvalidBindings))
304 Вызывает CommandList->MapAction(AvaSequencerCommands.FixBindingHierarchy , FExecuteAction::CreateRaw(this, &FAvaSequencer::FixBindingHierarchy))
307 Объявляет — const FSequencerCommands& SequencerCommands = FSequencerCommands::Get();
309 Вызывает CommandList->MapAction(SequencerCommands.AddTransformKey , FExecuteAction::CreateRaw(this, &FAvaSequencer::AddTransformKey, EMovieSceneTransformChannel::All))
312 Вызывает CommandList->MapAction(SequencerCommands.AddTranslationKey , FExecuteAction::CreateRaw(this, &FAvaSequencer::AddTransformKey, EMovieSceneTransformChannel::Translation))
315 Вызывает CommandList->MapAction(SequencerCommands.AddRotationKey , FExecuteAction::CreateRaw(this, &FAvaSequencer::AddTransformKey, EMovieSceneTransformChannel::Rotation))
318 Вызывает CommandList->MapAction(SequencerCommands.AddScaleKey , FExecuteAction::CreateRaw(this, &FAvaSequencer::AddTransformKey, EMovieSceneTransformChannel::Scale))
```

<a id="sym-845501"></a>

## FAvaSequencer::FindSequenceColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 322 · function

```
TSharedPtr<IAvaSequenceColumn> FAvaSequencer::FindSequenceColumn(FName InColumnName) const
```

AST · строки 322–330

```
324 Если (const TSharedPtr<IAvaSequenceColumn>* const FoundColumn = SequenceColumns.Find(InColumnName))
326   Возвращает *FoundColumn
329 Возвращает nullptr
```

<a id="sym-845502"></a>

## FAvaSequencer::EnsureSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 332 · function

```
void FAvaSequencer::EnsureSequencer()
```

AST · строки 332–395

```
334 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerWeak.Pin();
335 Если (Sequencer.IsValid())
337   Завершает вызов без значения
341 Если (!SequencerController.IsValid())
343   Записывает в SequencerController значение MakeShared<FAvaSequencerController>()
346 Записывает в Sequencer значение Provider.GetExternalSequencer()
351 Если (SequencerWeak.IsValid())
353   Завершает вызов без значения
356 Если (Sequencer.IsValid())
358   Вызывает checkf(Sequencer.GetSharedReferenceCount() > 1 , TEXT("IAvaSequencerProvider::GetExternalSequencer should return a sequencer and hold reference to it"))
361 Иначе
364   Записывает в Sequencer значение CreateSequencer()
365   Вызывает check(Sequencer.IsValid())
368 Записывает в SequencerWeak значение Sequencer
370 Вызывает SequencerController->SetSequencer(Sequencer)
372 Вызывает GetDefaultSequence()
374 Вызывает InitSequencerCommandList()
377 Вызывает Sequencer->OnActivateSequence().AddSP(this, &FAvaSequencer::OnActivateSequence)
378 Вызывает Sequencer->OnPlayEvent().AddSP(this, &FAvaSequencer::NotifyOnSequencePlayed)
379 Вызывает Sequencer->OnStopEvent().AddSP(this, &FAvaSequencer::NotifyOnSequenceStopped)
380 Вызывает Sequencer->OnMovieSceneBindingsPasted().AddSP(this, &FAvaSequencer::OnMovieSceneBindingsPasted)
381 Вызывает Sequencer->GetSelectionChangedObjectGuids().AddSP(this, &FAvaSequencer::OnSequencerSelectionChanged)
382 Вызывает Sequencer->OnGetIsBindingVisible().BindSP(this, &FAvaSequencer::IsBindingSelected)
383 Вызывает Sequencer->OnCameraCut().AddSP(this, &FAvaSequencer::OnUpdateCameraCut)
384 Вызывает Sequencer->OnCloseEvent().AddSP(this, &FAvaSequencer::OnSequencerClosed)
386 Если (IAvaSequenceProvider* const SequenceProvider = Provider.GetSequenceProvider())
388   Вызывает SequenceProvider->OnEditorSequencerCreated(Sequencer)
390   Перебор — for (const TSharedRef<FAvaSequencerAction>& SequencerAction : SequencerActions)
392     Вызывает SequencerAction->OnSequencerCreated()
```

<a id="sym-845503"></a>

## FAvaSequencer::CreateSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 397 · function

```
TSharedRef<ISequencer> FAvaSequencer::CreateSequencer()
```

AST · строки 397–426

```
399 Объявляет — const UAvaSequencerSettings* SequencerSettings = GetDefault<UAvaSequencerSettings>();
402 Объявляет — FSequencerInitParams SequencerInitParams;
404 Объявляет — UAvaSequence* const DefaultSequence = GetDefaultSequence();
405 Вызывает SetViewedSequence(DefaultSequence)
406 Вызывает ensure(GetViewedSequence() == DefaultSequence)
408 Записывает в SequencerInitParams.RootSequence значение GetViewedSequence()
409 Записывает в SequencerInitParams.bEditWithinLevelEditor значение false
410 Записывает в SequencerInitParams.ToolkitHost значение Provider.GetSequencerToolkitHost()
411 Вызывает SequencerInitParams.PlaybackContext.Bind(this, &FAvaSequencer::GetPlaybackContext)
413 Записывает в SequencerInitParams.ViewParams.UniqueName значение SequencerSettings->GetName()
414 Записывает в SequencerInitParams.ViewParams.ScrubberStyle значение ESequencerScrubberStyle::FrameBlock
415 Записывает в SequencerInitParams.ViewParams.ToolbarExtender значение MakeShared<FExtender>()
418 Записывает в SequencerInitParams.HostCapabilities.bSupportsCurveEditor значение true
419 Записывает в SequencerInitParams.HostCapabilities.bSupportsSaveMovieSceneAsset значение false
420 Записывает в SequencerInitParams.HostCapabilities.bSupportsSidebar значение true
421 Операция — ;
423 Записывает в InstancedSequencer значение FAvaSequencerUtils::GetSequencerModule().CreateSequencer(SequencerInitParams)
425 Возвращает InstancedSequencer.ToSharedRef()
```

<a id="sym-845504"></a>

## FAvaSequencer::GetSelectedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 428 · function

```
void FAvaSequencer::GetSelectedObjects(const TArray<FGuid> & InObjectGuids,TArray<UObject * > & OutSelectedActors,TArray<UObject * > & OutSelectedComponents,TArray<UObject * > & OutSelectedObjects) const
```

AST · строки 428–478

```
433 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencerPtr();
434 Если (!Sequencer.IsValid())
436   Завершает вызов без значения
439 Объявляет — UMovieSceneSequence* const ActiveSequence = Sequencer->GetFocusedMovieSceneSequence();
440 Объявляет — UObject* const PlaybackContext = Provider.GetPlaybackContext();
442 Объявляет — TSet<UObject*> ProcessedObjects;
444 Вызывает ProcessedObjects.Reserve(InObjectGuids.Num())
446 Перебор — for (const FGuid& Guid : InObjectGuids)
448   Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = ResolveBoundObjects(Guid, ActiveSequence);
450   Если (BoundObjects.IsEmpty())
452     Переходит к следующей итерации — continue;
455   Объявляет — UObject* const BoundObject = BoundObjects[0].Get();
458   Если (!BoundObject || ProcessedObjects.Contains(BoundObject))
460     Переходит к следующей итерации — continue;
463   Вызывает ProcessedObjects.Add(BoundObject)
465   Если (AActor* const Actor = Cast<AActor>(BoundObject))
467     Вызывает OutSelectedActors.AddUnique(Actor)
469   Иначе
469     Если (UActorComponent* ActorComponent = Cast<UActorComponent>(BoundObject))
471       Вызывает OutSelectedComponents.AddUnique(ActorComponent)
473     Иначе
475       Вызывает OutSelectedObjects.AddUnique(BoundObject)
```

<a id="sym-845505"></a>

## FAvaSequencer::IsBindingSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 480 · function

```
bool FAvaSequencer::IsBindingSelected(const FMovieSceneBinding & InBinding) const
```

AST · строки 480–512

```
482 Если (!ViewedSequenceWeak.IsValid())
484   Возвращает false
487 Объявляет — TArrayView<TWeakObjectPtr<>> ResolvedObjects = ResolveBoundObjects(InBinding.GetObjectGuid(), ViewedSequenceWeak.Get());
489 Если (ResolvedObjects.IsEmpty())
491   Возвращает false
494 Если (FEditorModeTools* const ModeTools = Provider.GetSequencerModeTools())
496   Объявляет — UObject* const ResolvedObject = ResolvedObjects[0].Get();
498   Если (Cast<AActor>(ResolvedObject))
500     Возвращает ModeTools->GetSelectedActors()->IsSelected(ResolvedObject)
503   Если (Cast<UActorComponent>(ResolvedObject))
505     Возвращает ModeTools->GetSelectedComponents()->IsSelected(ResolvedObject)
508   Возвращает ModeTools->GetSelectedObjects()->IsSelected(ResolvedObject)
511 Возвращает false
```

<a id="sym-845506"></a>

## FAvaSequencer::OnSequencerSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 514 · function

```
void FAvaSequencer::OnSequencerSelectionChanged(TArray<FGuid> InObjectGuids)
```

AST · строки 514–539

```
516 Объявляет — using namespace UE::AvaSequencer::Private;
518 Если (!bCanProcessSequencerSelections || bUpdatingSelection)
520   Завершает вызов без значения
523 Объявляет — TGuardValue<bool> Guard(bUpdatingSelection, true);
525 Объявляет — TArray<UObject*> SelectedActors;
526 Объявляет — TArray<UObject*> SelectedComponents;
527 Объявляет — TArray<UObject*> SelectedObjects;
529 Вызывает GetSelectedObjects(InObjectGuids, SelectedActors, SelectedComponents, SelectedObjects)
531 Если (FEditorModeTools* const ModeTools = Provider.GetSequencerModeTools())
533   Вызывает SetObjectSelection(ModeTools->GetSelectedActors(), SelectedActors, true)
534   Вызывает SetObjectSelection(ModeTools->GetSelectedComponents(), SelectedComponents, true)
535   Вызывает SetObjectSelection(ModeTools->GetSelectedObjects(), SelectedObjects, true)
538 Записывает в bSelectedFromSequencer значение true
```

<a id="sym-845507"></a>

## FAvaSequencer::GetAddTrackSequencerExtender

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 541 · function

```
TSharedRef<FExtender> FAvaSequencer::GetAddTrackSequencerExtender(const TSharedRef<FUICommandList> InCommandList,const TArray<UObject * > InContextSensitiveObjects)
```

AST · строки 541–554

```
544 Объявляет — TSharedRef<FExtender> AddTrackMenuExtender = MakeShared<FExtender>();
546 Вызывает AddTrackMenuExtender->AddMenuExtension( SequencerMenuExtensionPoints::AddTrackMenu_PropertiesSection, EExtensionHook::Before, InCommandList, FMenuExtensionDelegate::CreateSP(this, &FAvaSequencer::ExtendSequencerAddTrackMenu , InContextSensitiveObjects))
553 Возвращает AddTrackMenuExtender
```

<a id="sym-845508"></a>

## FAvaSequencer::ExtendSequencerAddTrackMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 556 · function

```
void FAvaSequencer::ExtendSequencerAddTrackMenu(FMenuBuilder & OutAddTrackMenuBuilder,const TArray<UObject * > InContextObjects)
```

AST · строки 556–559

```
558 Пустое тело функции.
```

<a id="sym-845509"></a>

## FAvaSequencer::NotifyViewedSequenceChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 561 · function

```
void FAvaSequencer::NotifyViewedSequenceChanged(UAvaSequence * InOldSequence)
```

AST · строки 561–580

```
563 Объявляет — UAvaSequence* ViewedSequence = ViewedSequenceWeak.Get();
565 Вызывает Provider.OnViewedSequenceChanged(InOldSequence, ViewedSequence)
567 Вызывает OnViewedSequenceChanged.Broadcast(ViewedSequence)
569 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerWeak.Pin();
570 Если (Sequencer.IsValid() && ViewedSequence)
572   Вызывает Sequencer->ResetToNewRootSequence(*ViewedSequence)
573   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::ActiveMovieSceneChanged)
576 Если (SequenceTree.IsValid())
578   Вызывает SequenceTree->OnPostSetViewedSequence(ViewedSequence)
```

<a id="sym-845510"></a>

## FAvaSequencer::GetDefaultSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 582 · function

```
UAvaSequence * FAvaSequencer::GetDefaultSequence() const
```

AST · строки 582–598

```
584 Объявляет — IAvaSequenceProvider* const SequenceManager = Provider.GetSequenceProvider();
585 Если (!SequenceManager)
587   Возвращает nullptr
590 Если (UAvaSequence* const DefaultSequence = SequenceManager->GetDefaultSequence())
592   Возвращает DefaultSequence
595 Объявляет — UAvaSequence* const NewDefaultSequence = CreateSequence();
596 Вызывает SequenceManager->SetDefaultSequence(NewDefaultSequence)
597 Возвращает NewDefaultSequence
```

<a id="sym-845511"></a>

## FAvaSequencer::CreateSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 600 · function

```
UAvaSequence * FAvaSequencer::CreateSequence() const
```

AST · строки 600–642

```
602 Объявляет — IAvaSequenceProvider* const SequenceProvider = Provider.GetSequenceProvider();
603 Если (!SequenceProvider)
605   Возвращает nullptr
608 Объявляет — UObject* const Outer = SequenceProvider->ToUObject();
609 Если (!Outer)
611   Возвращает nullptr
614 Объявляет — UAvaSequence* const Sequence = NewObject<UAvaSequence>(Outer, NAME_None, RF_Transactional);
615 Вызывает check(Sequence)
617 Объявляет — UMovieScene* const MovieScene = Sequence->GetMovieScene();
618 Если (!ensure(MovieScene))
620   Возвращает Sequence
623 Объявляет — const UAvaSequencerSettings* Settings = GetDefault<UAvaSequencerSettings>();
624 Если (!ensure(Settings))
626   Возвращает Sequence
629 Вызывает MovieScene->SetDisplayRate(Settings->GetDisplayRate())
631 Объявляет — const double InTime = Settings->GetStartTime();
632 Объявляет — const double OutTime = Settings->GetEndTime();
634 Объявляет — const FFrameTime InFrame = InTime * MovieScene->GetTickResolution();
635 Объявляет — const FFrameTime OutFrame = OutTime * MovieScene->GetTickResolution();
637 Вызывает MovieScene->SetPlaybackRange(TRange<FFrameNumber>(InFrame.FrameNumber, OutFrame.FrameNumber+1))
638 Записывает в MovieScene->GetEditorData().WorkStart значение InTime
639 Записывает в MovieScene->GetEditorData().WorkEnd значение OutTime
641 Возвращает Sequence
```

<a id="sym-845512"></a>

## FAvaSequencer::GetPlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 644 · function

```
UObject * FAvaSequencer::GetPlaybackContext() const
```

Возвращает результат Provider.GetPlaybackContext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–647

```
646 Возвращает Provider.GetPlaybackContext()
```

<a id="sym-845513"></a>

## FAvaSequencer::GetSequenceTreeWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 649 · function

```
TSharedRef<SWidget> FAvaSequencer::GetSequenceTreeWidget()
```

AST · строки 649–682

```
651 Если (!SequenceTree.IsValid())
653   Записывает в SequenceTreeHeaderRow значение SNew(SHeaderRow) .Visibility(EVisibility::Visible) .CanSelectGeneratedColumn(true)
657   Вызывает SequenceColumns.Reset()
658   Вызывает SequenceTreeHeaderRow->ClearColumns()
660   Объявляет — TArray<TSharedPtr<IAvaSequenceColumn>> Columns;
661   Вызывает Columns.Add(MakeShared<FAvaSequenceNameColumn>())
662   Вызывает Columns.Add(MakeShared<FAvaSequenceStatusColumn>())
664   Объявляет — const TSharedPtr<FAvaSequencer> This = SharedThis(this);
666   Перебор — for (const TSharedPtr<IAvaSequenceColumn>& Column : Columns)
668     Объявляет — const FName ColumnId = Column->GetColumnId();
669     Вызывает SequenceColumns.Add(ColumnId, Column)
670     Вызывает SequenceTreeHeaderRow->AddColumn(Column->ConstructHeaderRowColumn())
671     Вызывает SequenceTreeHeaderRow->SetShowGeneratedColumn(ColumnId, true)
674   Записывает в SequenceTree значение SNew(SAvaSequenceTree, This, SequenceTreeHeaderRow)
675   Записывает в SequenceTreeView значение SequenceTree->GetSequenceTreeView()
678   Вызывает NotifyOnSequenceTreeChanged()
679   Вызывает NotifyViewedSequenceChanged(nullptr)
681 Возвращает SequenceTree.ToSharedRef()
```

<a id="sym-845514"></a>

## FAvaSequencer::CreatePlayerToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 684 · function

```
TSharedRef<SWidget> FAvaSequencer::CreatePlayerToolBar(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 684–705

```
686 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(InCommandList, FMultiBoxCustomization::None);
687 Вызывает ToolBarBuilder.SetLabelVisibility(EVisibility::Collapsed)
689 Объявляет — const FAvaSequencerCommands& Commands = FAvaSequencerCommands::Get();
691 Вызывает ToolBarBuilder.AddToolBarButton(Commands.PlaySelected, NAME_None, TAttribute<FText>(), TAttribute<FText>() , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Toolbar.Play")))
694 Вызывает ToolBarBuilder.AddToolBarButton(Commands.ContinueSelected, NAME_None, TAttribute<FText>(), TAttribute<FText>() , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.JumpToEvent")))
697 Вызывает ToolBarBuilder.AddToolBarButton(Commands.StopSelected, NAME_None, TAttribute<FText>(), TAttribute<FText>() , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Toolbar.Stop")))
700 Возвращает SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Center) [ ToolBarBuilder.MakeWidget() ]
```

<a id="sym-845515"></a>

## FAvaSequencer::OnSequenceSearchChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 707 · function

```
void FAvaSequencer::OnSequenceSearchChanged(const FText & InSearchText,FText & OutErrorMessage)
```

AST · строки 707–736

```
709 Вызывает NotifyOnSequenceTreeChanged()
711 Если (!InSearchText.IsEmpty())
713   Объявляет — TTextFilter<FAvaSequenceItemPtr> TextFilter(TTextFilter<FAvaSequenceItemPtr>::FItemToStringArray::CreateLambda( [](FAvaSequenceItemPtr InSequence, TArray<FString>& OutFilterStrings) { OutFilterStrings.Add(InSequence->GetDisplayNameText().ToString()); }));
719   Вызывает TextFilter.SetRawFilterText(InSearchText)
720   Записывает в OutErrorMessage значение TextFilter.GetFilterErrorText()
723   Цикл — for (TArray<FAvaSequenceItemPtr>::TIterator Iter(RootSequenceItems); Iter; ++Iter)
725     Объявляет — const FAvaSequenceItemPtr& Item = *Iter;
726     Если (!Item.IsValid() || !TextFilter.PassesFilter(Item))
728       Вызывает Iter.RemoveCurrent()
732 Иначе
734   Записывает в OutErrorMessage значение FText::GetEmpty()
```

<a id="sym-845516"></a>

## FAvaSequencer::OnSequenceSearchChanged::__anon794eb2a00402

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 715 · function

```
FAvaSequencer::OnSequenceSearchChanged::__anon794eb2a00402(FAvaSequenceItemPtr InSequence, TArray<FString>& OutFilterStrings)
```

Лямбда AST · строки 715–717

```
714 Захват лямбды — []
716 Вызывает OutFilterStrings.Add(InSequence->GetDisplayNameText().ToString())
```

<a id="sym-845517"></a>

## FAvaSequencer::OnActivateSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 738 · function

```
void FAvaSequencer::OnActivateSequence(FMovieSceneSequenceIDRef InSequenceID)
```

AST · строки 738–750

```
740 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerWeak.Pin();
741 Если (!Sequencer.IsValid())
743   Завершает вызов без значения
746 Объявляет — FMovieSceneRootEvaluationTemplateInstance& RootInstance = Sequencer->GetEvaluationTemplate();
747 Объявляет — UMovieSceneSequence* Sequence = RootInstance.GetSequence(InSequenceID);
749 Вызывает SetViewedSequence(Cast<UAvaSequence>(Sequence))
```

<a id="sym-845518"></a>

## FAvaSequencer::NotifyOnSequencePlayed

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 752 · function

```
void FAvaSequencer::NotifyOnSequencePlayed()
```

AST · строки 752–772

```
754 Если (!bUseCustomCleanPlaybackMode)
756   Завершает вызов без значения
759 Если (const USequencerSettings* const SequencerSettings = GetSequencerSettings())
761   Если (SequencerSettings->GetCleanPlaybackMode())
763     Объявляет — TArray<TWeakPtr<FEditorViewportClient>> ViewportClients;
764     Вызывает Provider.GetCustomCleanViewViewportClients(ViewportClients)
765     Вызывает CleanView->Apply(ViewportClients)
767   Иначе
769     Вызывает CleanView->Restore()
```

<a id="sym-845519"></a>

## FAvaSequencer::NotifyOnSequenceStopped

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 774 · function

```
void FAvaSequencer::NotifyOnSequenceStopped()
```

AST · строки 774–782

```
776 Если (!bUseCustomCleanPlaybackMode)
778   Завершает вызов без значения
781 Вызывает CleanView->Restore()
```

<a id="sym-845520"></a>

## FAvaSequencer::OnActorLabelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 784 · function

```
void FAvaSequencer::OnActorLabelChanged(AActor * InActor)
```

AST · строки 784–837

```
786 Объявляет — using namespace UE::AvaSequencer;
789 Если (!InActor || InActor->bIsEditorPreviewActor)
791   Завершает вызов без значения
795 Объявляет — const UWorld* const World = InActor->GetWorld();
796 Если (World && World->IsPlayInEditor())
798   Завершает вызов без значения
801 Объявляет — IAvaSequenceProvider* const SequenceProvider = Provider.GetSequenceProvider();
802 Если (!SequenceProvider)
804   Завершает вызов без значения
807 Объявляет — UE::MovieScene::FSharedPlaybackStateCreateParams CreateParams;
809 Перебор — for (UAvaSequence* Sequence : SequenceProvider->GetSequences())
811   Если (!Sequence || !Sequence->GetMovieScene())
813     Переходит к следующей итерации — continue;
816   Объявляет — FMovieSceneSequenceHierarchy SequenceHierarchy;
817   Вызывает UMovieSceneCompiledDataManager::CompileHierarchy(Sequence, &SequenceHierarchy, EMovieSceneServerClientMask::All)
819   Объявляет — const TSharedRef<UE::MovieScene::FSharedPlaybackState> PlaybackState = MakeShared<UE::MovieScene::FSharedPlaybackState>(*Sequence, CreateParams);
820   Объявляет — FMovieSceneEvaluationState EvaluationState;
821   Вызывает PlaybackState->AddCapabilityRaw(&EvaluationState)
823   Объявляет — const Private::FRenameBindingParams RenameParams { .PlaybackState = PlaybackState, .EvaluationState = &EvaluationState, .SequenceHierarchy = &SequenceHierarchy, };
830   Объявляет — const Private::FRenameBindingSequenceParams SequenceParams { .Sequence = Sequence, .SequenceId = MovieSceneSequenceID::Root, };
835   Вызывает Private::RenameBindingRecursive(InActor, RenameParams, SequenceParams)
```

<a id="sym-845521"></a>

## FAvaSequencer::OnMovieSceneBindingsPasted

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 839 · function

```
void FAvaSequencer::OnMovieSceneBindingsPasted(const TArray<FMovieSceneBinding> & InBindings)
```

AST · строки 839–868

```
841 Объявляет — UAvaSequence* const Sequence = GetViewedSequence();
842 Если (!Sequence)
844   Завершает вызов без значения
847 Объявляет — UMovieScene* const MovieScene = Sequence->GetMovieScene();
848 Если (!MovieScene)
850   Завершает вызов без значения
853 Объявляет — UObject* const PlaybackContext = GetPlaybackContext();
854 Если (!PlaybackContext)
856   Завершает вызов без значения
859 Объявляет — TSet<const FMovieScenePossessable*> ProcessedPossessables;
861 Перебор — for (const FMovieSceneBinding& Binding : InBindings)
863   Если (FMovieScenePossessable* const Possessable = MovieScene->FindPossessable(Binding.GetObjectGuid()))
865     Вызывает FixPossessable(*Sequence, *Possessable, PlaybackContext, ProcessedPossessables)
```

<a id="sym-845522"></a>

## FAvaSequencer::AddTransformKey

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 870 · function

```
void FAvaSequencer::AddTransformKey(EMovieSceneTransformChannel InTransformChannel)
```

AST · строки 870–925

```
872 Объявляет — using namespace UE::AvaSequencer::Private;
874 Если (!GEditor)
876   Завершает вызов без значения
879 Объявляет — FEditorModeTools* const EditorModeTools = Provider.GetSequencerModeTools();
880 Если (!EditorModeTools)
882   Завершает вызов без значения
885 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencerPtr();
886 Если (!Sequencer.IsValid())
888   Завершает вызов без значения
891 Объявляет — const TArray<TSharedPtr<ISequencerTrackEditor>>& TrackEditors = StaticCastSharedPtr<FSequencer>(Sequencer)->GetTrackEditors();
893 Объявляет — TArray<TSharedPtr<ISequencerTrackEditor>> TransformTrackEditors;
895 Объявляет — bool bUseOverridePriority = false;
897 Перебор — for (const TSharedPtr<ISequencerTrackEditor>& TrackEditor : TrackEditors)
899   Если (TrackEditor.IsValid() && TrackEditor->HasTransformKeyBindings())
901     Вызывает TransformTrackEditors.Add(TrackEditor)
902     Обновляет bUseOverridePriority операцией |= с TrackEditor->HasTransformKeyOverridePriority()
906 Если (TransformTrackEditors.IsEmpty())
908   Завершает вызов без значения
911 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddTransformKey", "Add Transform Key"));
914 Объявляет — FScopedSelection ActorSelection(GEditor->GetSelectedActors(), EditorModeTools->GetSelectedActors());
915 Объявляет — FScopedSelection CompSelection(GEditor->GetSelectedComponents(), EditorModeTools->GetSelectedComponents());
916 Объявляет — FScopedSelection ObjectSelection(GEditor->GetSelectedObjects(), EditorModeTools->GetSelectedObjects());
918 Перебор — for (const TSharedPtr<ISequencerTrackEditor>& TransformTrackEditor : TransformTrackEditors)
920   Если (!bUseOverridePriority || TransformTrackEditor->HasTransformKeyOverridePriority())
922     Вызывает TransformTrackEditor->OnAddTransformKeysForSelectedObjects(InTransformChannel)
```

<a id="sym-845523"></a>

## FAvaSequencer::ApplyDefaultPresetToSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 927 · function

```
void FAvaSequencer::ApplyDefaultPresetToSelection(FName InPresetName)
```

AST · строки 927–944

```
929 Объявляет — const UAvaSequencerSettings* SequencerSettings = GetDefault<UAvaSequencerSettings>();
930 Если (!SequencerSettings)
932   Завершает вызов без значения
935 Объявляет — const TConstArrayView<FAvaSequencePreset> DefaultSequencePresets = SequencerSettings->GetDefaultSequencePresets();
937 Объявляет — const int32 PresetIndex = DefaultSequencePresets.Find(FAvaSequencePreset(InPresetName));
938 Если (PresetIndex == INDEX_NONE)
940   Завершает вызов без значения
943 Вызывает ApplyPresetToSelection(DefaultSequencePresets[PresetIndex])
```

<a id="sym-845524"></a>

## FAvaSequencer::ApplyCustomPresetToSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 946 · function

```
void FAvaSequencer::ApplyCustomPresetToSelection(FName InPresetName)
```

AST · строки 946–961

```
948 Объявляет — const UAvaSequencerSettings* SequencerSettings = GetDefault<UAvaSequencerSettings>();
949 Если (!SequencerSettings)
951   Завершает вызов без значения
954 Объявляет — const FAvaSequencePreset* SequencePreset = SequencerSettings->GetCustomSequencePresets().Find(FAvaSequencePreset(InPresetName));
955 Если (!SequencePreset)
957   Завершает вызов без значения
960 Вызывает ApplyPresetToSelection(*SequencePreset)
```

<a id="sym-845525"></a>

## FAvaSequencer::ApplyPresetToSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 963 · function

```
void FAvaSequencer::ApplyPresetToSelection(const FAvaSequencePreset & InPreset)
```

AST · строки 963–980

```
965 Объявляет — const TArray<UAvaSequence*> SelectedSequences = GetSelectedSequences();
966 Если (SelectedSequences.IsEmpty())
968   Завершает вызов без значения
971 Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplySequencePreset", "Apply Sequence Preset"));
973 Перебор — for (UAvaSequence* const AvaSequence : SelectedSequences)
975   Если (AvaSequence)
977     Вызывает InPreset.ApplyPreset(AvaSequence)
```

<a id="sym-845526"></a>

## FAvaSequencer::AddSequence_CanExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 982 · function

```
bool FAvaSequencer::AddSequence_CanExecute() const
```

AST · строки 982–985

```
984 Возвращает GetProvider().CanEditOrPlaySequences()
```

<a id="sym-845527"></a>

## FAvaSequencer::AddSequence_Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 987 · function

```
void FAvaSequencer::AddSequence_Execute()
```

AST · строки 987–999

```
989 Объявляет — IAvaSequenceProvider* const SequenceProvider = Provider.GetSequenceProvider();
990 Если (!SequenceProvider)
992   Завершает вызов без значения
995 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddSequenceTransaction", "Add Sequence"));
997 Объявляет — UAvaSequence* const Sequence = CreateSequence();
998 Вызывает SequenceProvider->AddSequence(Sequence)
```

<a id="sym-845528"></a>

## FAvaSequencer::DuplicateSequences_CanExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1001 · function

```
bool FAvaSequencer::DuplicateSequences_CanExecute() const
```

AST · строки 1001–1004

```
1003 Возвращает GetProvider().CanEditOrPlaySequences()
```

<a id="sym-845529"></a>

## FAvaSequencer::DuplicateSequences_Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1006 · function

```
void FAvaSequencer::DuplicateSequences_Execute()
```

AST · строки 1006–1038

```
1008 Объявляет — IAvaSequenceProvider* const SequenceProvider = Provider.GetSequenceProvider();
1009 Если (!SequenceTreeView.IsValid() || !SequenceProvider)
1011   Завершает вызов без значения
1014 Объявляет — const TArray<FAvaSequenceItemPtr> SelectedItems = SequenceTreeView->GetSelectedItems();
1015 Если (SelectedItems.IsEmpty())
1017   Завершает вызов без значения
1020 Объявляет — UObject* const Outer = SequenceProvider->ToUObject();
1021 Если (!Outer)
1023   Завершает вызов без значения
1026 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DuplicateSequenceTransaction", "Duplicate Sequence"));
1028 Вызывает Outer->Modify()
1030 Перебор — for (const FAvaSequenceItemPtr& Item : SelectedItems)
1032   Объявляет — UAvaSequence* const TemplateSequence = Item->GetSequence();
1033   Вызывает check(TemplateSequence)
1035   Объявляет — UAvaSequence* const Sequence = DuplicateObject<UAvaSequence>(TemplateSequence, Outer);
1036   Вызывает SequenceProvider->AddSequence(Sequence)
```

<a id="sym-845530"></a>

## FAvaSequencer::ExportSequences_CanExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1040 · function

```
bool FAvaSequencer::ExportSequences_CanExecute() const
```

AST · строки 1040–1044

```
1042 Возвращает SequenceTreeView.IsValid() && !SequenceTreeView->GetSelectedItems().IsEmpty()
```

<a id="sym-845531"></a>

## FAvaSequencer::ExportSequences_Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1046 · function

```
void FAvaSequencer::ExportSequences_Execute()
```

AST · строки 1046–1049

```
1048 Вызывает Provider.ExportSequences(GetSelectedSequences())
```

<a id="sym-845532"></a>

## FAvaSequencer::SpawnPlayers_CanExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1051 · function

```
bool FAvaSequencer::SpawnPlayers_CanExecute() const
```

AST · строки 1051–1055

```
1053 Возвращает SequenceTreeView.IsValid() && !SequenceTreeView->GetSelectedItems().IsEmpty()
```

<a id="sym-845533"></a>

## FAvaSequencer::SpawnPlayers_Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1057 · function

```
void FAvaSequencer::SpawnPlayers_Execute()
```

AST · строки 1057–1089

```
1059 Если (!GEditor)
1061   Завершает вызов без значения
1064 Объявляет — UWorld* World = Provider.GetPlaybackContext()->GetWorld();
1065 Если (!World)
1067   Завершает вызов без значения
1070 Объявляет — UActorFactory* ActorFactory = GEditor->FindActorFactoryForActorClass(AAvaSequenceActor::StaticClass());
1071 Если (!ensure(ActorFactory))
1073   Завершает вызов без значения
1076 Объявляет — TArray<UAvaSequence*> Sequences = GetSelectedSequences();
1077 Если (Sequences.Num() != 1)
1079   Завершает вызов без значения
1082 Объявляет — FScopedTransaction Transaction(LOCTEXT("SpawnSequencePlayers", "Spawn Sequence Players"));
1084 Перебор — for (UAvaSequence* Sequence : Sequences)
1086   Вызывает check(Sequence)
1087   Вызывает GEditor->UseActorFactory(ActorFactory, FAssetData(Sequence), &FTransform::Identity)
```

<a id="sym-845534"></a>

## FAvaSequencer::DeleteSequences_CanExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1091 · function

```
bool FAvaSequencer::DeleteSequences_CanExecute() const
```

AST · строки 1091–1094

```
1093 Возвращает GetProvider().CanEditOrPlaySequences()
```

<a id="sym-845535"></a>

## FAvaSequencer::DeleteSequences_Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1096 · function

```
void FAvaSequencer::DeleteSequences_Execute()
```

AST · строки 1096–1144

```
1098 Объявляет — IAvaSequenceProvider* const SequenceProvider = Provider.GetSequenceProvider();
1099 Если (!SequenceProvider)
1101   Завершает вызов без значения
1104 Объявляет — UObject* const Outer = SequenceProvider->ToUObject();
1105 Если (!Outer)
1107   Завершает вызов без значения
1110 Объявляет — TArray<FAvaSequenceItemPtr> SelectedItems = SequenceTreeView->GetSelectedItems();
1112 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteSequenceTransaction", "Delete Sequence"));
1114 Вызывает Outer->Modify()
1116 Объявляет — TArray<UAvaSequence*> RemovedSequences;
1117 Вызывает RemovedSequences.Reserve(SelectedItems.Num())
1120 Перебор — for (const FAvaSequenceItemPtr& Item : SelectedItems)
1122   Вызывает check(Item.IsValid())
1123   Если (UAvaSequence* Sequence = Item->GetSequence())
1125     Вызывает Sequence->Modify()
1126     Вызывает SequenceProvider->RemoveSequence(Sequence)
1127     Вызывает RemovedSequences.Add(Sequence)
1132 Вызывает SetViewedSequence(GetDefaultSequence())
1135 Перебор — for (UAvaSequence* Sequence : RemovedSequences)
1137   Вызывает Sequence->OnSequenceRemoved()
1140 Если (UBlueprint* const Blueprint = Cast<UBlueprint>(Outer))
1142   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
```

<a id="sym-845536"></a>

## FAvaSequencer::RelabelSequence_CanExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1146 · function

```
bool FAvaSequencer::RelabelSequence_CanExecute() const
```

AST · строки 1146–1150

```
1148 Объявляет — const bool bCanEditSequences = GetProvider().CanEditOrPlaySequences();
1149 Возвращает bCanEditSequences && SequenceTreeView->GetNumItemsSelected() == 1
```

<a id="sym-845537"></a>

## FAvaSequencer::RelabelSequence_Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1152 · function

```
void FAvaSequencer::RelabelSequence_Execute()
```

AST · строки 1152–1159

```
1154 Объявляет — TArray<FAvaSequenceItemPtr> SelectedItems = SequenceTreeView->GetSelectedItems();
1155 Вызывает check(SelectedItems.Num() == 1)
1157 Объявляет — const FAvaSequenceItemPtr& SelectedItem = SelectedItems[0];
1158 Вызывает SelectedItem->RequestRelabel()
```

<a id="sym-845538"></a>

## FAvaSequencer::PlaySequences_CanExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1161 · function

```
bool FAvaSequencer::PlaySequences_CanExecute() const
```

AST · строки 1161–1165

```
1163 Объявляет — const bool bCanEditSequences = GetProvider().CanEditOrPlaySequences();
1164 Возвращает bCanEditSequences && SequenceTreeView->GetNumItemsSelected() > 0
```

<a id="sym-845539"></a>

## FAvaSequencer::PlaySequences_Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1167 · function

```
void FAvaSequencer::PlaySequences_Execute()
```

AST · строки 1167–1186

```
1169 Объявляет — const TArray<FAvaSequenceItemPtr> SelectedItems = SequenceTreeView->GetSelectedItems();
1171 Объявляет — FAvaSequencePlayParams PlaySettings;
1172 Записывает в PlaySettings.AdvancedSettings.bRestoreState значение true
1174 Перебор — for (const FAvaSequenceItemPtr& Item : SelectedItems)
1176   Объявляет — UAvaSequence* const Sequence = Item.IsValid() ? Item->GetSequence() : nullptr;
1180   Объявляет — IAvaSequencePlaybackObject* const PlaybackObject = Provider.GetPlaybackObject();
1181   Если (Sequence && PlaybackObject)
1183     Вызывает PlaybackObject->PlaySequence(Sequence, PlaySettings)
```

<a id="sym-845540"></a>

## FAvaSequencer::ContinueSequences_CanExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1188 · function

```
bool FAvaSequencer::ContinueSequences_CanExecute() const
```

AST · строки 1188–1192

```
1190 Объявляет — const bool bCanEditSequences = GetProvider().CanEditOrPlaySequences();
1191 Возвращает bCanEditSequences && SequenceTreeView->GetNumItemsSelected() > 0
```

<a id="sym-845541"></a>

## FAvaSequencer::ContinueSequences_Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1194 · function

```
void FAvaSequencer::ContinueSequences_Execute()
```

AST · строки 1194–1210

```
1196 Объявляет — const TArray<FAvaSequenceItemPtr> SelectedItems = SequenceTreeView->GetSelectedItems();
1198 Перебор — for (const FAvaSequenceItemPtr& Item : SelectedItems)
1200   Объявляет — UAvaSequence* const Sequence = Item.IsValid() ? Item->GetSequence() : nullptr;
1204   Объявляет — IAvaSequencePlaybackObject* const PlaybackObject = Provider.GetPlaybackObject();
1205   Если (Sequence && PlaybackObject)
1207     Вызывает PlaybackObject->ContinueSequence(Sequence)
```

<a id="sym-845542"></a>

## FAvaSequencer::StopSequences_CanExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1212 · function

```
bool FAvaSequencer::StopSequences_CanExecute() const
```

AST · строки 1212–1215

```
1214 Возвращает SequenceTreeView->GetNumItemsSelected() > 0
```

<a id="sym-845543"></a>

## FAvaSequencer::StopSequences_Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1217 · function

```
void FAvaSequencer::StopSequences_Execute()
```

AST · строки 1217–1233

```
1219 Объявляет — const TArray<FAvaSequenceItemPtr> SelectedItems = SequenceTreeView->GetSelectedItems();
1221 Перебор — for (const FAvaSequenceItemPtr& Item : SelectedItems)
1223   Объявляет — UAvaSequence* const Sequence = Item.IsValid() ? Item->GetSequence() : nullptr;
1227   Объявляет — IAvaSequencePlaybackObject* const PlaybackObject = Provider.GetPlaybackObject();
1228   Если (Sequence && PlaybackObject)
1230     Вызывает PlaybackObject->StopSequence(Sequence)
```

<a id="sym-845544"></a>

## FAvaSequencer::OnSequenceEditUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1235 · function

```
void FAvaSequencer::OnSequenceEditUndo(UAvaSequence * InSequence)
```

AST · строки 1235–1254

```
1237 Если (!InSequence)
1239   Завершает вызов без значения
1242 Объявляет — const UAvaSequence* ViewedSequence = ViewedSequenceWeak.Get(/*bEvenIfPendingKill*/true);
1245 Если (InSequence == ViewedSequence && !IsValid(ViewedSequence))
1250   Вызывает InSequence->ClearGarbage()
1251   Вызывает SetViewedSequence(GetDefaultSequence())
1252   Вызывает InSequence->MarkAsGarbage()
```

<a id="sym-845545"></a>

## FAvaSequencer::CanAddSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1256 · function

```
bool FAvaSequencer::CanAddSequence() const
```

AST · строки 1256–1259

```
1258 Возвращает GetProvider().CanEditOrPlaySequences()
```

<a id="sym-845546"></a>

## FAvaSequencer::AddSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1261 · function

```
UAvaSequence * FAvaSequencer::AddSequence(UAvaSequence * const InParentSequence)
```

AST · строки 1261–1294

```
1263 Объявляет — IAvaSequenceProvider* const SequenceProvider = Provider.GetSequenceProvider();
1264 Если (!SequenceProvider)
1266   Возвращает nullptr
1269 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddSequenceTransaction", "Add Sequence"));
1271 Если (UObject* SequenceProviderObject = SequenceProvider->ToUObject())
1273   Вызывает SequenceProviderObject->Modify()
1276 Объявляет — UAvaSequence* const NewSequence = CreateSequence();
1277 Если (!NewSequence)
1279   Вызывает Transaction.Cancel()
1280   Возвращает nullptr
1283 Вызывает SequenceProvider->AddSequence(NewSequence)
1285 Если (InParentSequence)
1287   Вызывает InParentSequence->Modify()
1288   Вызывает InParentSequence->AddChild(NewSequence)
1291 Вызывает OnSequenceAddedDelegate.Broadcast(NewSequence)
1293 Возвращает NewSequence
```

<a id="sym-845547"></a>

## FAvaSequencer::DeleteSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1296 · function

```
void FAvaSequencer::DeleteSequences(const TSet<UAvaSequence * > & InSequences)
```

AST · строки 1296–1348

```
1298 Если (InSequences.IsEmpty())
1300   Завершает вызов без значения
1303 Объявляет — IAvaSequenceProvider* const SequenceProvider = Provider.GetSequenceProvider();
1304 Если (!SequenceProvider)
1306   Завершает вызов без значения
1309 Объявляет — UObject* const Outer = SequenceProvider->ToUObject();
1310 Если (!Outer)
1312   Завершает вызов без значения
1315 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteSequencesTransaction", "Delete Sequence(s)"));
1317 Вызывает Outer->Modify()
1319 Объявляет — TArray<UAvaSequence*> RemovedSequences;
1320 Вызывает RemovedSequences.Reserve(InSequences.Num())
1323 Перебор — for (UAvaSequence* const Sequence : InSequences)
1325   Вызывает check(Sequence)
1327   Вызывает Sequence->Modify()
1328   Вызывает SequenceProvider->RemoveSequence(Sequence)
1330   Вызывает RemovedSequences.Add(Sequence)
1332   Вызывает OnSequenceRemovedDelegate.Broadcast(Sequence)
1336 Вызывает SetViewedSequence(GetDefaultSequence())
1339 Перебор — for (UAvaSequence* Sequence : RemovedSequences)
1341   Вызывает Sequence->OnSequenceRemoved()
1344 Если (UBlueprint* const Blueprint = Cast<UBlueprint>(Outer))
1346   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
```

<a id="sym-845548"></a>

## FAvaSequencer::AddSequenceFromPresets

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1350 · function

```
uint32 FAvaSequencer::AddSequenceFromPresets(TConstArrayView<const FAvaSequencePreset * > InPresets)
```

AST · строки 1350–1376

```
1352 Объявляет — IAvaSequenceProvider* const SequenceProvider = Provider.GetSequenceProvider();
1353 Если (!SequenceProvider)
1355   Возвращает 0
1358 Объявляет — TArray<UAvaSequence*> NewSequences;
1359 Вызывает NewSequences.Reserve(InPresets.Num())
1361 Перебор — for (const FAvaSequencePreset* Preset : InPresets)
1363   Если (!Preset)
1365     Переходит к следующей итерации — continue;
1368   Если (UAvaSequence* const Sequence = CreateSequence())
1370     Вызывает Preset->ApplyPreset(Sequence)
1371     Вызывает NewSequences.Add(Sequence)
1375 Возвращает SequenceProvider->AddSequences(NewSequences)
```

<a id="sym-845549"></a>

## FAvaSequencer::AddSequencesFromPresetGroup

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1378 · function

```
void FAvaSequencer::AddSequencesFromPresetGroup(FName InPresetGroup)
```

AST · строки 1378–1410

```
1380 Объявляет — const UAvaSequencerSettings* SequencerSettings = GetDefault<UAvaSequencerSettings>();
1381 Если (!SequencerSettings)
1383   Завершает вызов без значения
1386 Объявляет — TArray<const FAvaSequencePreset*> Presets = SequencerSettings->GatherPresetsFromGroup(InPresetGroup);
1387 Если (Presets.IsEmpty())
1389   Завершает вызов без значения
1392 Объявляет — IAvaSequenceProvider* const SequenceProvider = Provider.GetSequenceProvider();
1393 Если (!SequenceProvider)
1395   Завершает вызов без значения
1398 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddSequencesFromPresetGroup", "Add Sequences from Preset Group"));
1400 Если (UObject* SequenceProviderObject = SequenceProvider->ToUObject())
1402   Вызывает SequenceProviderObject->Modify()
1405 Объявляет — const uint32 AddedCount = AddSequenceFromPresets(Presets);
1406 Если (AddedCount == 0)
1408   Вызывает Transaction.Cancel()
```

<a id="sym-845550"></a>

## FAvaSequencer::FindObjectToPossess

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1412 · function

```
UObject * FAvaSequencer::FindObjectToPossess(UObject * InParentObject,const FMovieScenePossessable & InPossessable)
```

AST · строки 1412–1451

```
1414 Если (!InParentObject)
1416   Возвращает nullptr
1419 Объявляет — UClass* const PossessableClass = const_cast<UClass*>(InPossessable.GetPossessedObjectClass());
1422 Если (UObject* const FoundObject = StaticFindObject(PossessableClass, InParentObject, *InPossessable.GetName(), EFindObjectFlags::ExactClass))
1424   Возвращает FoundObject
1427 Объявляет — const FName ObjectName(*InPossessable.GetName(), FNAME_Add);
1431 Объявляет — TArray<UObject*> Objects;
1432 Вызывает GetObjectsWithOuter(InParentObject, Objects, EGetObjectsFlags::IncludeNestedObjects)
1434 Перебор — for (UObject* Object : Objects)
1436   Если (!Object)
1438     Переходит к следующей итерации — continue;
1441   Объявляет — const bool bMatchesName = Object->GetFName() == ObjectName;
1442   Объявляет — const bool bMatchesClass = Object->GetClass() == PossessableClass;
1444   Если (bMatchesName && bMatchesClass)
1446     Возвращает Object
1450 Возвращает nullptr
```

<a id="sym-845551"></a>

## FAvaSequencer::ApplyCurrentState

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1453 · function

```
void FAvaSequencer::ApplyCurrentState()
```

AST · строки 1453–1466

```
1455 Объявляет — const EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::YesNo , LOCTEXT("ApplyStateMessage", "Are you sure you want to discard the currently saved pre-animated state, and apply the current state? (This cannot be undone)") , LOCTEXT("ApplyStateTitle", "Apply Current Animated State to World"));
1459 Если (Response == EAppReturnType::Yes)
1461   Если (TSharedPtr<ISequencer> Sequencer = GetSequencerPtr())
1463     Вызывает Sequencer->PreAnimatedState.DiscardPreAnimatedState()
```

<a id="sym-845552"></a>

## FAvaSequencer::FixBindingPaths

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1468 · function

```
void FAvaSequencer::FixBindingPaths()
```

AST · строки 1468–1493

```
1470 Объявляет — UAvaSequence* const Sequence = GetViewedSequence();
1471 Объявляет — UObject* const PlaybackContext = GetPlaybackContext();
1472 Если (!Sequence || !PlaybackContext)
1474   Завершает вызов без значения
1477 Объявляет — FScopedTransaction Transaction(LOCTEXT("FixBindingPaths", "Fix Binding Paths"));
1479 Вызывает Sequence->Modify()
1482 Объявляет — int32 BindingsUpdatedCount = Sequence->UpdateBindings(nullptr, FTopLevelAssetPath(PlaybackContext));
1483 Если (BindingsUpdatedCount == 0)
1485   Вызывает Transaction.Cancel()
1486   Завершает вызов без значения
1489 Если (TSharedPtr<ISequencer> Sequencer = GetSequencerPtr())
1491   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-845553"></a>

## FAvaSequencer::FixInvalidBindings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1495 · function

```
void FAvaSequencer::FixInvalidBindings()
```

AST · строки 1495–1530

```
1497 Объявляет — UObject* const PlaybackContext = GetPlaybackContext();
1498 Если (!PlaybackContext)
1500   Завершает вызов без значения
1503 Объявляет — UAvaSequence* const Sequence = GetViewedSequence();
1504 Если (!Sequence)
1506   Завершает вызов без значения
1509 Объявляет — UMovieScene* const MovieScene = Sequence->GetMovieScene();
1510 Если (!MovieScene)
1512   Завершает вызов без значения
1515 Если (MovieScene->IsReadOnly())
1517   Вызывает FSequencerUtilities::ShowReadOnlyError()
1518   Завершает вызов без значения
1521 Объявляет — FScopedTransaction Transaction(LOCTEXT("FixInvalidBindings", "Fix Invalid Bindings"));
1523 Объявляет — TSet<const FMovieScenePossessable*> ProcessedPossessables;
1525 Цикл — for (int32 PossessableIndex = 0; PossessableIndex < MovieScene->GetPossessableCount(); ++PossessableIndex)
1527   Объявляет — FMovieScenePossessable& Possessable = MovieScene->GetPossessable(PossessableIndex);
1528   Вызывает FixPossessable(*Sequence, Possessable, PlaybackContext, ProcessedPossessables)
```

<a id="sym-845554"></a>

## FAvaSequencer::GetObjectName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1532 · function

```
FString FAvaSequencer::GetObjectName(UObject * InObject)
```

AST · строки 1532–1540

```
1534 Вызывает check(InObject)
1535 Если (AActor* const Actor = Cast<AActor>(InObject))
1537   Возвращает Actor->GetActorLabel()
1539 Возвращает InObject->GetName()
```

<a id="sym-845555"></a>

## FAvaSequencer::FindResolutionContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1542 · function

```
UObject * FAvaSequencer::FindResolutionContext(UAvaSequence & InSequence,UMovieScene & InMovieScene,const FGuid & InParentPossessableGuid,UObject * InPlaybackContext,TFunctionRef<TArray<UObject *,TInlineAllocator<1>> (const FGuid &,UObject *)> InFindObjectsFunc)
```

AST · строки 1542–1577

```
1548 Если (!InPlaybackContext || !InParentPossessableGuid.IsValid() || !InSequence.AreParentContextsSignificant())
1550   Возвращает InPlaybackContext
1553 Объявляет — UObject* ResolutionContext = nullptr;
1556 Если (FMovieScenePossessable* const ParentPossessable = InMovieScene.FindPossessable(InParentPossessableGuid))
1558   Записывает в ResolutionContext значение FAvaSequencer::FindResolutionContext(InSequence , InMovieScene , ParentPossessable->GetParent() , InPlaybackContext , InFindObjectsFunc)
1565 Если (!ResolutionContext)
1567   Записывает в ResolutionContext значение InPlaybackContext
1570 Объявляет — TArray<UObject*, TInlineAllocator<1>> FoundObjects = InFindObjectsFunc(InParentPossessableGuid, ResolutionContext);
1571 Если (FoundObjects.IsEmpty())
1573   Возвращает InPlaybackContext
1576 Возвращает FoundObjects[0] ? FoundObjects[0] : InPlaybackContext
```

<a id="sym-845556"></a>

## FAvaSequencer::FindResolutionContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1579 · function

```
UObject * FAvaSequencer::FindResolutionContext(UAvaSequence & InSequence,UMovieScene & InMovieScene,const FGuid & InParentGuid,UObject * InPlaybackContext)
```

AST · строки 1579–1593

```
1584 Объявляет — auto FindObjectsFunc = [&InSequence](const FGuid& InGuid, UObject* InContextChecked) { TArray<UObject*, TInlineAllocator<1>> BoundObjects; InSequence.LocateBoundObjects(InGuid, UE::UniversalObjectLocator::FResolveParams(InContextChecked), MovieSceneHelpers::CreateTransientSharedPlaybackState(InContextChecked, &InSequence), BoundObjects); return BoundObjects; };
1592 Возвращает FindResolutionContext(InSequence, InMovieScene, InParentGuid, InPlaybackContext, FindObjectsFunc)
```

<a id="sym-845557"></a>

## FAvaSequencer::FindResolutionContext::__anon794eb2a00502

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1585 · function

```
FAvaSequencer::FindResolutionContext::__anon794eb2a00502(const FGuid& InGuid, UObject* InContextChecked)
```

Лямбда AST · строки 1585–1590

```
1584 Захват лямбды — [&InSequence]
1586 Объявляет — TArray<UObject*, TInlineAllocator<1>> BoundObjects;
1588 Вызывает InSequence.LocateBoundObjects(InGuid, UE::UniversalObjectLocator::FResolveParams(InContextChecked), MovieSceneHelpers::CreateTransientSharedPlaybackState(InContextChecked, &InSequence), BoundObjects)
1589 Возвращает BoundObjects
```

<a id="sym-845558"></a>

## FAvaSequencer::FixPossessable

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1595 · function

```
bool FAvaSequencer::FixPossessable(UAvaSequence & InSequence,const FMovieScenePossessable & InPossessable,UObject * InPlaybackContext,TSet<const FMovieScenePossessable * > & InOutProcessedPossessables)
```

AST · строки 1595–1654

```
1600 Если (!ensureAlways(InPlaybackContext && InSequence.GetMovieScene()))
1602   Возвращает false
1606 Если (InOutProcessedPossessables.Contains(&InPossessable))
1608   Возвращает true
1611 Объявляет — UMovieScene& MovieScene = *InSequence.GetMovieScene();
1613 Объявляет — const FGuid& ParentGuid = InPossessable.GetParent();
1616 Если (FMovieScenePossessable* const PossessableParent = MovieScene.FindPossessable(ParentGuid))
1618   Если (!FixPossessable(InSequence, *PossessableParent, InPlaybackContext, InOutProcessedPossessables))
1620     Вызывает UE_LOGF(LogAvaSequencer, Warning , "Parent '%ls' of Possessable '%ls' could not be fixed." , *PossessableParent->GetName() , *InPossessable.GetName())
1624     Возвращает false
1628 Объявляет — const FGuid& Guid = InPossessable.GetGuid();
1630 Объявляет — UObject* const ResolutionContext = FAvaSequencer::FindResolutionContext(InSequence , MovieScene , ParentGuid , InPlaybackContext);
1636 Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = ResolveBoundObjects(Guid, &InSequence);
1639 Если (!BoundObjects.IsEmpty() && BoundObjects[0].IsValid())
1641   Вызывает InOutProcessedPossessables.Add(&InPossessable)
1642   Возвращает true
1645 Если (UObject* const Object = FAvaSequencer::FindObjectToPossess(ResolutionContext, InPossessable))
1647   Вызывает InSequence.Modify()
1648   Вызывает InSequence.BindPossessableObject(Guid, *Object, ResolutionContext)
1649   Вызывает InOutProcessedPossessables.Add(&InPossessable)
1650   Возвращает true
1653 Возвращает false
```

<a id="sym-845559"></a>

## FAvaSequencer::FixBindingHierarchy

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1656 · function

```
void FAvaSequencer::FixBindingHierarchy()
```

AST · строки 1656–1744

```
1658 Объявляет — UAvaSequence* const Sequence = GetViewedSequence();
1659 Объявляет — UObject* const PlaybackContext = GetPlaybackContext();
1660 Если (!Sequence || !PlaybackContext)
1662   Завершает вызов без значения
1665 Объявляет — UMovieScene* const MovieScene = Sequence->GetMovieScene();
1666 Если (!MovieScene || MovieScene->IsReadOnly())
1668   Завершает вызов без значения
1671 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencerPtr();
1672 Если (!Sequencer.IsValid())
1674   Завершает вызов без значения
1677 Объявляет — FScopedTransaction Transaction(LOCTEXT("FixBindingHierarchy", "Fix Binding Hierarchy"));
1678 Вызывает MovieScene->Modify()
1682 Объявляет — auto ForEachPossessableWithFoundParent = [this, MovieScene, Sequence, PlaybackContext] (TFunctionRef<void(UObject& InObject, FMovieScenePossessable& InPossessable, UObject& InParentObject)> InFunc) { for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index) { FMovieScenePossessable& Possessable = MovieScene->GetPossessable(Index); TArrayView<TWeakObjectPtr<>> BoundObjects = ResolveBoundObjects(Possessable.GetGuid(), Sequence); if (BoundObjects.IsEmpty() || !BoundObjects[0].IsValid()) { continue; } if (UObject* ParentObject = Sequence->GetParentObject(BoundObjects[0].Get())) { InFunc(*BoundObjects[0], Possessable, *ParentObject); } } };
1704 Вызывает ForEachPossessableWithFoundParent( [&Sequencer](UObject& InPossessableObject, FMovieScenePossessable& InPossessable, UObject& InParentObject) { constexpr bool bCreateHandleToObject = true; Sequencer->GetHandleToObject(&InParentObject, bCreateHandleToObject); })
1712 Вызывает ForEachPossessableWithFoundParent( [&Sequencer, MovieScene, Sequence, PlaybackContext](UObject& InObject, FMovieScenePossessable& InPossessable, UObject& InParentObject) { constexpr bool bCreateHandleToObject = false; const FGuid ParentGuid = Sequencer->GetHandleToObject(&InParentObject, bCreateHandleToObject); // Parent Guid must be valid, as it was created in pass #1 if missing if (!ParentGuid.IsValid()) { UE_LOGF(LogAvaSequencer, Error , "Could not create handle to parent object %ls for Possessable %ls (GUID: %ls)" , *InParentObject.GetName() , *InPossessable.GetName() , *InPossessable.GetGuid().ToString()); return; } if (InPossessable.GetParent() != ParentGuid) { InPossessable.SetParent(ParentGuid, MovieScene); UObject* const Context = Sequence->AreParentContextsSignificant() ? &InParentObject : PlaybackContext; // Recalculate the Binding Path Sequence->UnbindPossessableObjects(InPossessable.GetGuid()); Sequence->BindPossessableObject(InPossessable.GetGuid(), InObject, Context); } })
1743 Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-845560"></a>

## FAvaSequencer::FixBindingHierarchy::__anon794eb2a00602

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1684 · function

```
FAvaSequencer::FixBindingHierarchy::__anon794eb2a00602(TFunctionRef<void(UObject& InObject, FMovieScenePossessable& InPossessable, UObject& InParentObject)> InFunc)
```

Лямбда AST · строки 1684–1701

```
1682 Захват лямбды — [this, MovieScene, Sequence, PlaybackContext]
1685 Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index)
1687   Объявляет — FMovieScenePossessable& Possessable = MovieScene->GetPossessable(Index);
1689   Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = ResolveBoundObjects(Possessable.GetGuid(), Sequence);
1691   Если (BoundObjects.IsEmpty() || !BoundObjects[0].IsValid())
1693     Переходит к следующей итерации — continue;
1696   Если (UObject* ParentObject = Sequence->GetParentObject(BoundObjects[0].Get()))
1698     Вызывает InFunc(*BoundObjects[0], Possessable, *ParentObject)
```

<a id="sym-845561"></a>

## FAvaSequencer::FixBindingHierarchy::__anon794eb2a00702

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1706 · function

```
FAvaSequencer::FixBindingHierarchy::__anon794eb2a00702(UObject& InPossessableObject, FMovieScenePossessable& InPossessable, UObject& InParentObject)
```

Лямбда AST · строки 1706–1709

```
1705 Захват лямбды — [&Sequencer]
1707 Объявляет — constexpr bool bCreateHandleToObject = true;
1708 Вызывает Sequencer->GetHandleToObject(&InParentObject, bCreateHandleToObject)
```

<a id="sym-845562"></a>

## FAvaSequencer::FixBindingHierarchy::__anon794eb2a00802

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1714 · function

```
FAvaSequencer::FixBindingHierarchy::__anon794eb2a00802(UObject& InObject, FMovieScenePossessable& InPossessable, UObject& InParentObject)
```

Лямбда AST · строки 1714–1741

```
1713 Захват лямбды — [&Sequencer, MovieScene, Sequence, PlaybackContext]
1715 Объявляет — constexpr bool bCreateHandleToObject = false;
1716 Объявляет — const FGuid ParentGuid = Sequencer->GetHandleToObject(&InParentObject, bCreateHandleToObject);
1719 Если (!ParentGuid.IsValid())
1721   Вызывает UE_LOGF(LogAvaSequencer, Error , "Could not create handle to parent object %ls for Possessable %ls (GUID: %ls)" , *InParentObject.GetName() , *InPossessable.GetName() , *InPossessable.GetGuid().ToString())
1726   Завершает вызов без значения
1729 Если (InPossessable.GetParent() != ParentGuid)
1731   Вызывает InPossessable.SetParent(ParentGuid, MovieScene)
1733   Объявляет — UObject* const Context = Sequence->AreParentContextsSignificant() ? &InParentObject : PlaybackContext;
1738   Вызывает Sequence->UnbindPossessableObjects(InPossessable.GetGuid())
1739   Вызывает Sequence->BindPossessableObject(InPossessable.GetGuid(), InObject, Context)
```

<a id="sym-845563"></a>

## FAvaSequencer::ResolveBoundObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1746 · function

```
TArrayView<TWeakObjectPtr<>> FAvaSequencer::ResolveBoundObjects(const FGuid & InBindingId,class UMovieSceneSequence * Sequence) const
```

AST · строки 1746–1762

```
1748 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencerPtr();
1749 Если (!Sequencer.IsValid())
1751   Возвращает TArrayView<TWeakObjectPtr<>>()
1754 Объявляет — TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState = Sequencer->GetSharedPlaybackState();
1756 Если (FMovieSceneEvaluationState* EvaluationState = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>())
1758   Объявляет — FMovieSceneSequenceIDRef SequenceID = EvaluationState->FindSequenceId(Sequence);
1759   Возвращает Sequencer->FindBoundObjects(InBindingId, SequenceID)
1761 Возвращает TArrayView<TWeakObjectPtr<>>()
```

<a id="sym-845564"></a>

## FAvaSequencer::GetOrCreateSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1764 · function

```
TSharedRef<ISequencer> FAvaSequencer::GetOrCreateSequencer() const
```

AST · строки 1764–1768

```
1766 Вызывает const_cast<FAvaSequencer*>(this)->EnsureSequencer()
1767 Возвращает SequencerWeak.Pin().ToSharedRef()
```

<a id="sym-845565"></a>

## FAvaSequencer::GetSequencerPtr

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1770 · function

```
TSharedPtr<ISequencer> FAvaSequencer::GetSequencerPtr() const
```

Возвращает результат SequencerWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1770–1773

```
1772 Возвращает SequencerWeak.Pin()
```

<a id="sym-845566"></a>

## FAvaSequencer::GetSequencerSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1775 · function

```
USequencerSettings * FAvaSequencer::GetSequencerSettings() const
```

AST · строки 1775–1782

```
1777 Если (TSharedPtr<ISequencer> Sequencer = SequencerWeak.Pin())
1779   Возвращает Sequencer->GetSequencerSettings()
1781 Возвращает nullptr
```

<a id="sym-845567"></a>

## FAvaSequencer::SetBaseCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1784 · function

```
void FAvaSequencer::SetBaseCommandList(const TSharedPtr<FUICommandList> & InBaseCommandList)
```

AST · строки 1784–1790

```
1786 Если (InBaseCommandList.IsValid())
1788   Вызывает InBaseCommandList->Append(CommandList)
```

<a id="sym-845568"></a>

## FAvaSequencer::GetViewedSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1792 · function

```
UAvaSequence * FAvaSequencer::GetViewedSequence() const
```

Возвращает результат ViewedSequenceWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1792–1795

```
1794 Возвращает ViewedSequenceWeak.Get()
```

<a id="sym-845569"></a>

## FAvaSequencer::SetViewedSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1797 · function

```
void FAvaSequencer::SetViewedSequence(UAvaSequence * InSequenceToView)
```

AST · строки 1797–1807

```
1799 Если (InSequenceToView == ViewedSequenceWeak)
1801   Завершает вызов без значения
1804 Объявляет — UAvaSequence* OldSequence = ViewedSequenceWeak.Get(/*bEvenIfPendingKill*/true);
1805 Записывает в ViewedSequenceWeak значение InSequenceToView
1806 Вызывает NotifyViewedSequenceChanged(OldSequence)
```

<a id="sym-845570"></a>

## FAvaSequencer::GetSequencesForObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1809 · function

```
TArray<UAvaSequence * > FAvaSequencer::GetSequencesForObject(UObject * InObject) const
```

AST · строки 1809–1839

```
1811 Объявляет — TArray<UAvaSequence*> OutSequences;
1813 Если (!InObject)
1815   Возвращает OutSequences
1818 Объявляет — IAvaSequenceProvider* const SequenceProvider = Provider.GetSequenceProvider();
1819 Если (!SequenceProvider)
1821   Возвращает OutSequences
1824 Перебор — for (UAvaSequence* const Sequence : SequenceProvider->GetSequences())
1826   Если (!Sequence)
1828     Переходит к следующей итерации — continue;
1831   Объявляет — const FGuid Guid = Sequence->FindGuidFromObject(InObject);
1833   Если (Guid.IsValid())
1835     Вызывает OutSequences.Add(Sequence)
1838 Возвращает OutSequences
```

<a id="sym-845571"></a>

## FAvaSequencer::CreateSequenceWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1841 · function

```
TSharedRef<SWidget> FAvaSequencer::CreateSequenceWidget()
```

AST · строки 1841–1884

```
1845 Если (!InstancedSequencer.IsValid())
1847   Вызывает SequencerWeak.Reset()
1850 Объявляет — const TSharedRef<ISequencer> Sequencer = GetOrCreateSequencer();
1852 Объявляет — USequencerSettings* const SequencerSettings = Sequencer->GetSequencerSettings();
1853 Вызывает check(SequencerSettings)
1854 Объявляет — FSidebarState& SidebarState = SequencerSettings->GetSidebarState();
1856 Если (SidebarState.IsVisible())
1858   Объявляет — FSidebarDrawerConfig MotionDesignDrawerConfig;
1859   Записывает в MotionDesignDrawerConfig.UniqueId значение SidebarDrawerId
1860   Записывает в MotionDesignDrawerConfig.ButtonText значение LOCTEXT("MotionDesignLabel", "Motion Design")
1861   Записывает в MotionDesignDrawerConfig.ToolTipText значение LOCTEXT("SequenceTooltip", "Open the Sequence options panel")
1862   Записывает в MotionDesignDrawerConfig.Icon значение FAvaEditorCoreStyle::Get().GetBrush(TEXT("Icons.MotionDesign"))
1863   Записывает в MotionDesignDrawerConfig.InitialState значение SidebarState.FindOrAddDrawerState(SidebarDrawerId)
1864   Вызывает Sequencer->RegisterDrawer(MoveTemp(MotionDesignDrawerConfig))
1866   Объявляет — const TSharedRef<FAvaSequencer> ThisSequencerRef = SharedThis(this);
1867   Вызывает Sequencer->RegisterDrawerSection(SidebarDrawerId, MakeShared<FAvaSequenceTreeDetails>(ThisSequencerRef))
1868   Вызывает Sequencer->RegisterDrawerSection(SidebarDrawerId, MakeShared<FAvaSequencePlaybackDetails>(ThisSequencerRef))
1869   Вызывает Sequencer->RegisterDrawerSection(SidebarDrawerId, MakeShared<FAvaSequenceSettingsDetails>(ThisSequencerRef))
1872 Если (UObject* const PlaybackContextObject = Provider.GetPlaybackContext())
1874   Если (UWorld* const World = PlaybackContextObject->GetWorld())
1876     Если (UAvaSequencerSubsystem* const SequencerSubsystem = World->GetSubsystem<UAvaSequencerSubsystem>())
1878       Вызывает SequencerSubsystem->OnSequencerCreated().Broadcast(SharedThis(this))
1883 Возвращает Sequencer->GetSequencerWidget()
```

<a id="sym-845572"></a>

## FAvaSequencer::OnActorsCopied

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1886 · function

```
void FAvaSequencer::OnActorsCopied(FString & InOutCopiedData,TConstArrayView<AActor * > InCopiedActors)
```

AST · строки 1886–1892

```
1888 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAvaSequencer::OnActorsCopied)
1889 Вызывает EnsureSequencer()
1890 Объявляет — FAvaSequenceExporter Exporter(SharedThis(this));
1891 Вызывает Exporter.ExportText(InOutCopiedData, InCopiedActors)
```

<a id="sym-845573"></a>

## FAvaSequencer::OnActorsPasted

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1894 · function

```
void FAvaSequencer::OnActorsPasted(FStringView InPastedData,const TMap<FName,AActor * > & InPastedActors)
```

AST · строки 1894–1900

```
1896 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAvaSequencer::OnActorsPasted)
1897 Вызывает EnsureSequencer()
1898 Объявляет — FAvaSequenceImporter Importer(SharedThis(this));
1899 Вызывает Importer.ImportText(InPastedData, InPastedActors)
```

<a id="sym-845574"></a>

## FAvaSequencer::OnEditorSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1902 · function

```
void FAvaSequencer::OnEditorSelectionChanged(const FAvaEditorSelection & InEditorSelection)
```

AST · строки 1902–1955

```
1904 Если (!bCanProcessSequencerSelections)
1906   Завершает вызов без значения
1909 Если (bUpdatingSelection || bSelectedFromSequencer)
1911   Записывает в bSelectedFromSequencer значение false
1912   Завершает вызов без значения
1915 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencerPtr();
1916 Если (!Sequencer.IsValid())
1918   Завершает вызов без значения
1921 Объявляет — TGuardValue<bool> Guard(bUpdatingSelection, true);
1922 Вызывает Sequencer->EmptySelection()
1924 Объявляет — using namespace UE::Sequencer;
1927 Объявляет — FSelectionEventSuppressor SuppressSelectionEvents = Sequencer->GetViewModel()->GetSelection()->SuppressEvents();
1929 Перебор — for (UObject* const SelectedObject : InEditorSelection.GetSelectedObjects<UObject, EAvaSelectionSource::All>())
1931   Если (SelectedObject)
1933     Объявляет — FGuid SelectedObjectGuid = Sequencer->FindObjectId(*SelectedObject, Sequencer->GetFocusedTemplateID());
1934     Вызывает Sequencer->SelectObject(SelectedObjectGuid)
1940 Если (TSharedPtr<SOutlinerView> OutlinerView = GetOutlinerView())
1942   Объявляет — FOutlinerSelection& Outliner = Sequencer->GetViewModel()->GetSelection()->Outliner;
1943   Если (Outliner.Num() > 0)
1945     Объявляет — TViewModelPtr<FViewModel> SelectedNode = Outliner.GetSelected().FindArbitraryElement()->Pin();
1946     Объявляет — TSharedPtr<FViewModel> Parent = SelectedNode->GetParent();
1947     Цикл с условием — while (Parent.IsValid())
1949       Вызывает OutlinerView->SetItemExpansion(UE::Sequencer::CastViewModel<IOutlinerExtension>(Parent), true)
1950       Записывает в Parent значение Parent->GetParent()
1952     Вызывает OutlinerView->RequestScrollIntoView(UE::Sequencer::CastViewModel<IOutlinerExtension>(SelectedNode))
```

<a id="sym-845575"></a>

## FAvaSequencer::NotifyOnSequenceTreeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 1957 · function

```
void FAvaSequencer::NotifyOnSequenceTreeChanged()
```

AST · строки 1957–2027

```
1959 Объявляет — IAvaSequenceProvider* const SequenceProvider = Provider.GetSequenceProvider();
1960 Если (!SequenceTreeView.IsValid() || !SequenceProvider)
1962   Завершает вызов без значения
1965 Объявляет — const TSet<TWeakObjectPtr<UAvaSequence>> RootSequences(SequenceProvider->GetRootSequences());
1967 Объявляет — TSet<TWeakObjectPtr<UAvaSequence>> SeenRoots;
1968 Вызывает SeenRoots.Reserve(RootSequences.Num())
1971 Цикл — for (TArray<FAvaSequenceItemPtr>::TIterator Iter(RootSequenceItems); Iter; ++Iter)
1973   Объявляет — const FAvaSequenceItemPtr Item = *Iter;
1975   Если (!Item.IsValid())
1977     Вызывает Iter.RemoveCurrent()
1978     Переходит к следующей итерации — continue;
1981   Объявляет — TObjectPtr<UAvaSequence> UnderlyingSequence = Item->GetSequence();
1983   Если (UnderlyingSequence && RootSequences.Contains(UnderlyingSequence))
1985     Вызывает SeenRoots.Add(UnderlyingSequence)
1987   Иначе
1989     Вызывает Iter.RemoveCurrent()
1995 Объявляет — TArray<TWeakObjectPtr<UAvaSequence>> NewRoots = RootSequences.Difference(SeenRoots).Array();
1997 Вызывает RootSequenceItems.Reserve(RootSequenceItems.Num() + NewRoots.Num())
1999 Объявляет — const TSharedPtr<FAvaSequencer> This = SharedThis(this);
2001 Перебор — for (const TWeakObjectPtr<UAvaSequence>& Sequence : NewRoots)
2003   Объявляет — TSharedPtr<FAvaSequenceItem> NewItem = MakeShared<FAvaSequenceItem>(Sequence.Get(), This);
2004   Вызывает RootSequenceItems.Add(NewItem)
2009 Объявляет — TArray<FAvaSequenceItemPtr> RemainingItems = RootSequenceItems;
2010 Цикл с условием — while (!RemainingItems.IsEmpty())
2012   Если (FAvaSequenceItemPtr Item = RemainingItems.Pop())
2014     Вызывает Item->RefreshChildren()
2015     Вызывает RemainingItems.Append(Item->GetChildren())
2020 Объявляет — UAvaSequence* ViewedSequence = GetViewedSequence();
2021 Если (ViewedSequence && SequenceTree.IsValid())
2023   Вызывает SequenceTree->OnPostSetViewedSequence(ViewedSequence)
2026 Вызывает SequenceTreeView->RequestTreeRefresh()
```

<a id="sym-845576"></a>

## FAvaSequencer::PostUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 2029 · function

```
void FAvaSequencer::PostUndo(const bool bInSuccess)
```

AST · строки 2029–2038

```
2031 Если (IAvaSequenceProvider* const SequenceProvider = Provider.GetSequenceProvider())
2033   Вызывает SequenceProvider->RebuildSequenceTree()
2037 Вызывает NotifyOnSequenceTreeChanged()
```

<a id="sym-845577"></a>

## FAvaSequencer::PostRedo

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 2040 · function

```
void FAvaSequencer::PostRedo(const bool bInSuccess)
```

Передаёт управление PostUndo с аргументами bInSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 2040–2043

```
2042 Вызывает PostUndo(bInSuccess)
```

<a id="sym-845578"></a>

## FAvaSequencer::GetSelectedSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 2045 · function

```
TArray<UAvaSequence * > FAvaSequencer::GetSelectedSequences() const
```

AST · строки 2045–2065

```
2047 Объявляет — const TArray<TSharedPtr<IAvaSequenceItem>> SelectedItems = SequenceTreeView->GetSelectedItems();
2048 Если (SelectedItems.IsEmpty())
2050   Возвращает {}
2053 Объявляет — TArray<UAvaSequence*> SelectedAvaSequences;
2054 Вызывает SelectedAvaSequences.Reserve(SelectedItems.Num())
2056 Перебор — for (const TSharedPtr<IAvaSequenceItem>& SequenceItem : SelectedItems)
2058   Если (UAvaSequence* const AvaSequence = SequenceItem->GetSequence())
2060     Вызывает SelectedAvaSequences.Add(AvaSequence)
2064 Возвращает SelectedAvaSequences
```

<a id="sym-845579"></a>

## FAvaSequencer::GetOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 2067 · function

```
TSharedPtr<UE::Sequencer::SOutlinerView> FAvaSequencer::GetOutlinerView() const
```

AST · строки 2067–2108

```
2069 Если (OutlinerViewWeak.IsValid())
2071   Возвращает OutlinerViewWeak.Pin()
2074 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerWeak.Pin();
2075 Если (!Sequencer.IsValid())
2077   Возвращает nullptr
2080 Объявляет — TSharedRef<SWidget> SequencerWidget = Sequencer->GetSequencerWidget();
2082 Объявляет — TArray<FChildren*> ChildrenRemaining = { SequencerWidget->GetChildren() };
2084 Цикл с условием — while (!ChildrenRemaining.IsEmpty())
2086   Объявляет — FChildren* const Children = ChildrenRemaining.Pop();
2087   Если (!Children)
2089     Переходит к следующей итерации — continue;
2092   Объявляет — const int32 WidgetCount = Children->Num();
2094   Цикл — for (int32 Index = 0; Index < WidgetCount; ++Index)
2096     Объявляет — const TSharedRef<SWidget> Widget = Children->GetChildAt(Index);
2097     Если (Widget->GetType() == TEXT("SOutlinerView"))
2099       Объявляет — TSharedRef<UE::Sequencer::SOutlinerView> OutlinerView = StaticCastSharedRef<UE::Sequencer::SOutlinerView>(Widget);
2100       Записывает в const_cast<FAvaSequencer*>(this)->OutlinerViewWeak значение OutlinerView
2101       Возвращает OutlinerView
2103     Вызывает ChildrenRemaining.Add(Widget->GetChildren())
2107 Возвращает nullptr
```

<a id="sym-845580"></a>

## FAvaSequencer::InitSequencerCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 2110 · function

```
void FAvaSequencer::InitSequencerCommandList()
```

AST · строки 2110–2149

```
2112 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerWeak.Pin();
2113 Если (!Sequencer.IsValid())
2115   Завершает вызов без значения
2118 Объявляет — TSharedPtr<FUICommandList> SequencerCommandList = Sequencer->GetCommandBindings(ESequencerCommandBindings::Sequencer);
2119 Если (!ensure(SequencerCommandList.IsValid()))
2121   Завершает вызов без значения
2124 Вызывает SequencerCommandList->Append(CommandList)
2126 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
2129 Если (const FUIAction* const DuplicateAction = SequencerCommandList->GetActionForCommand(GenericCommands.Duplicate))
2131   Объявляет — FUIAction OverrideAction;
2133   Записывает в OverrideAction.ExecuteAction значение FExecuteAction::CreateSP(this , &FAvaSequencer::ExecuteSequencerDuplication , DuplicateAction->ExecuteAction)
2137   Записывает в OverrideAction.CanExecuteAction значение DuplicateAction->CanExecuteAction
2139   Вызывает SequencerCommandList->UnmapAction(GenericCommands.Duplicate)
2140   Вызывает SequencerCommandList->MapAction(GenericCommands.Duplicate, OverrideAction)
2144 Объявляет — const FSequencerCommands& SequencerCommands = FSequencerCommands::Get();
2145 Вызывает SequencerCommandList->UnmapAction(SequencerCommands.AddTransformKey)
2146 Вызывает SequencerCommandList->UnmapAction(SequencerCommands.AddTranslationKey)
2147 Вызывает SequencerCommandList->UnmapAction(SequencerCommands.AddRotationKey)
2148 Вызывает SequencerCommandList->UnmapAction(SequencerCommands.AddScaleKey)
```

<a id="sym-845581"></a>

## FAvaSequencer::ExecuteSequencerDuplication

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 2151 · function

```
void FAvaSequencer::ExecuteSequencerDuplication(FExecuteAction InExecuteAction)
```

AST · строки 2151–2165

```
2153 Если (UWorld* InWorld = Provider.GetPlaybackContext()->GetWorld())
2160   Объявляет — UWorld* const OldGWorld = GWorld;
2161   Записывает в GWorld значение InWorld
2162   Вызывает InExecuteAction.ExecuteIfBound()
2163   Записывает в GWorld значение OldGWorld
```

<a id="sym-845582"></a>

## FAvaSequencer::OnUpdateCameraCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 2167 · function

```
void FAvaSequencer::OnUpdateCameraCut(UObject * InCameraObject,bool bInJumpCut)
```

AST · строки 2167–2170

```
2169 Вызывает GetProvider().OnUpdateCameraCut(InCameraObject, bInJumpCut)
```

<a id="sym-845583"></a>

## FAvaSequencer::ExtendSidebarMarkedFramesMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 2172 · function

```
void FAvaSequencer::ExtendSidebarMarkedFramesMenu(FMenuBuilder & OutMenuBuilder)
```

AST · строки 2172–2208

```
2174 Объявляет — UAvaSequence* const Sequence = GetViewedSequence();
2175 Если (!Sequence)
2177   Завершает вызов без значения
2180 Объявляет — UMovieScene* const MovieScene = Sequence->GetMovieScene();
2181 Если (!MovieScene)
2183   Завершает вызов без значения
2186 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencerPtr();
2187 Если (!Sequencer.IsValid())
2189   Завершает вызов без значения
2192 Объявляет — const TSharedPtr<UE::Sequencer::FSequencerSelection> SequencerSelection = Sequencer->GetViewModel()->GetSelection();
2193 Если (!SequencerSelection.IsValid())
2195   Завершает вызов без значения
2198 Объявляет — const TArray<FMovieSceneMarkedFrame>& MarkedFrames = MovieScene->GetMarkedFrames();
2200 Перебор — for (const int32 MarkIndex : SequencerSelection->MarkedFrames)
2202   Если (MarkedFrames.IsValidIndex(MarkIndex))
2204     Объявляет — const TSharedRef<SWidget> DetailsWidget = SNew(SAvaMarkDetails, Sequence, MarkedFrames[MarkIndex]);
2205     Вызывает OutMenuBuilder.AddWidget(DetailsWidget, FText::GetEmpty(), /*bInNoIndent=*/true)
```

<a id="sym-845584"></a>

## FAvaSequencer::OnSequencerClosed

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 2210 · function

```
void FAvaSequencer::OnSequencerClosed(const TSharedRef<ISequencer> InSequencer)
```

AST · строки 2210–2224

```
2212 Если (InSequencer != SequencerWeak)
2214   Завершает вызов без значения
2217 Перебор — for (const TSharedRef<FAvaSequencerAction>& SequencerAction : SequencerActions)
2219   Вызывает SequencerAction->OnSequencerClosed()
2223 Вызывает SequencerWeak.Reset()
```

<a id="sym-845585"></a>

## FAvaSequencer::GetRootSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.cpp, строка 2226 · function

```
const TArray<TWeakObjectPtr<UAvaSequence>> & FAvaSequencer::GetRootSequences() const
```

Границы Ctags · строки 2226–2231

```
2228 Объявляет — IAvaSequenceProvider* const SequenceProvider = Provider.GetSequenceProvider();
2229 Вызывает check(SequenceProvider)
2230 Возвращает SequenceProvider->GetRootSequences()
```

<a id="sym-845586"></a>

## FAvaSequencer::FAvaSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 56 · prototype

```
FAvaSequencer::FAvaSequencer(IAvaSequencerProvider & InProvider,FAvaSequencerArgs && InArgs)
```

[Разбор связанной реализации](symbols-0846.md#sym-845495)

<a id="sym-845587"></a>

## FAvaSequencer::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 60 · prototype

```
void FAvaSequencer::BindCommands()
```

[Разбор связанной реализации](symbols-0846.md#sym-845500)

<a id="sym-845588"></a>

## FAvaSequencer::GetCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 62 · function

```
TSharedPtr<FUICommandList> FAvaSequencer::GetCommandList() const
```

AST · строки 62–62

```
62 Возвращает CommandList
```

<a id="sym-845589"></a>

## FAvaSequencer::FindSequenceColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 64 · prototype

```
TSharedPtr<IAvaSequenceColumn> FAvaSequencer::FindSequenceColumn(FName InColumnName) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845501)

<a id="sym-845590"></a>

## FAvaSequencer::EnsureSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 67 · prototype

```
void FAvaSequencer::EnsureSequencer()
```

[Разбор связанной реализации](symbols-0846.md#sym-845502)

Комментарий исходника

```
Makes sure the Sequencer is instantiated
```

<a id="sym-845591"></a>

## FAvaSequencer::CreateSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 69 · prototype

```
TSharedRef<ISequencer> FAvaSequencer::CreateSequencer()
```

[Разбор связанной реализации](symbols-0846.md#sym-845503)

<a id="sym-845592"></a>

## FAvaSequencer::GetProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 71 · function

```
IAvaSequencerProvider & FAvaSequencer::GetProvider()
```

Границы Ctags · строки 71–71

```
71 Возвращает Provider
```

<a id="sym-845593"></a>

## FAvaSequencer::GetSelectedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 73 · prototype

```
void FAvaSequencer::GetSelectedObjects(const TArray<FGuid> & InObjectGuids,TArray<UObject * > & OutSelectedActors,TArray<UObject * > & OutSelectedComponents,TArray<UObject * > & OutSelectedObjects) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845504)

<a id="sym-845594"></a>

## FAvaSequencer::IsBindingSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 78 · prototype

```
bool FAvaSequencer::IsBindingSelected(const FMovieSceneBinding & InBinding) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845505)

<a id="sym-845595"></a>

## FAvaSequencer::OnSequencerSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 81 · prototype

```
void FAvaSequencer::OnSequencerSelectionChanged(TArray<FGuid> InObjectGuids)
```

[Разбор связанной реализации](symbols-0846.md#sym-845506)

Комментарий исходника

```
Syncs from Sequencer Selection to Editor Selection
```

<a id="sym-845596"></a>

## FAvaSequencer::GetAddTrackSequencerExtender

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 84 · prototype

```
TSharedRef<FExtender> FAvaSequencer::GetAddTrackSequencerExtender(const TSharedRef<FUICommandList> InCommandList,const TArray<UObject * > InContextSensitiveObjects)
```

[Разбор связанной реализации](symbols-0846.md#sym-845507)

Комментарий исходника

```
Gets the extender to use for sequencers context sensitive menus and toolbars
```

<a id="sym-845597"></a>

## FAvaSequencer::ExtendSequencerAddTrackMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 88 · prototype

```
void FAvaSequencer::ExtendSequencerAddTrackMenu(FMenuBuilder & OutAddTrackMenuBuilder,const TArray<UObject * > InContextObjects)
```

[Разбор связанной реализации](symbols-0846.md#sym-845508)

Комментарий исходника

```
Extends the sequencer add track menu
```

<a id="sym-845598"></a>

## FAvaSequencer::NotifyViewedSequenceChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 91 · prototype

```
void FAvaSequencer::NotifyViewedSequenceChanged(UAvaSequence * InOldSequence)
```

[Разбор связанной реализации](symbols-0846.md#sym-845509)

<a id="sym-845599"></a>

## FAvaSequencer::CreateSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 93 · prototype

```
UAvaSequence * FAvaSequencer::CreateSequence() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845511)

<a id="sym-845600"></a>

## FAvaSequencer::GetPlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 95 · prototype

```
UObject * FAvaSequencer::GetPlaybackContext() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845512)

<a id="sym-845601"></a>

## FAvaSequencer::GetSequenceTreeWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 97 · prototype

```
TSharedRef<SWidget> FAvaSequencer::GetSequenceTreeWidget()
```

[Разбор связанной реализации](symbols-0846.md#sym-845513)

<a id="sym-845602"></a>

## FAvaSequencer::CreatePlayerToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 99 · prototype

```
TSharedRef<SWidget> FAvaSequencer::CreatePlayerToolBar(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0846.md#sym-845514)

<a id="sym-845603"></a>

## FAvaSequencer::OnSequenceSearchChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 101 · prototype

```
void FAvaSequencer::OnSequenceSearchChanged(const FText & InSearchText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0846.md#sym-845515)

<a id="sym-845604"></a>

## FAvaSequencer::OnActivateSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 103 · prototype

```
void FAvaSequencer::OnActivateSequence(FMovieSceneSequenceIDRef InSequenceID)
```

[Разбор связанной реализации](symbols-0846.md#sym-845517)

<a id="sym-845605"></a>

## FAvaSequencer::NotifyOnSequencePlayed

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 106 · prototype

```
void FAvaSequencer::NotifyOnSequencePlayed()
```

[Разбор связанной реализации](symbols-0846.md#sym-845518)

Комментарий исходника

```
Called when an Sequence has Started Playing in either Sequencer or the Sequence Panel
```

<a id="sym-845606"></a>

## FAvaSequencer::NotifyOnSequenceStopped

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 109 · prototype

```
void FAvaSequencer::NotifyOnSequenceStopped()
```

[Разбор связанной реализации](symbols-0846.md#sym-845519)

Комментарий исходника

```
Called when an Sequence has Stopped Playing in either Sequencer or the Sequence Panel
```

<a id="sym-845607"></a>

## FAvaSequencer::OnActorLabelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 112 · prototype

```
void FAvaSequencer::OnActorLabelChanged(AActor * InActor)
```

[Разбор связанной реализации](symbols-0846.md#sym-845520)

Комментарий исходника

```
Called when an actor's label has changed
```

<a id="sym-845608"></a>

## FAvaSequencer::OnMovieSceneBindingsPasted

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 114 · prototype

```
void FAvaSequencer::OnMovieSceneBindingsPasted(const TArray<FMovieSceneBinding> & InBindings)
```

[Разбор связанной реализации](symbols-0846.md#sym-845521)

<a id="sym-845609"></a>

## FAvaSequencer::GetRootSequenceItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 116 · function

```
const TArray<FAvaSequenceItemPtr> & FAvaSequencer::GetRootSequenceItems() const
```

Границы Ctags · строки 116–116

```
116 Возвращает RootSequenceItems
```

<a id="sym-845610"></a>

## FAvaSequencer::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 118 · prototype

```
FAvaSequencer::DECLARE_MULTICAST_DELEGATE_OneParam(FOnViewedSequenceChanged,UAvaSequence *)
```

Явное объявление · строки 118–118

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnViewedSequenceChanged,UAvaSequence *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-845611"></a>

## FAvaSequencer::GetOnViewedSequenceChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 119 · function

```
FOnViewedSequenceChanged & FAvaSequencer::GetOnViewedSequenceChanged()
```

Границы Ctags · строки 119–119

```
119 Возвращает OnViewedSequenceChanged
```

<a id="sym-845612"></a>

## FAvaSequencer::OnSequenceAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 121 · function

```
FOnSequenceAdded & FAvaSequencer::OnSequenceAdded()
```

Границы Ctags · строки 121–121

```
121 Возвращает OnSequenceAddedDelegate
```

<a id="sym-845613"></a>

## FAvaSequencer::OnSequenceRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 122 · function

```
FOnSequenceRemoved & FAvaSequencer::OnSequenceRemoved()
```

Границы Ctags · строки 122–122

```
122 Возвращает OnSequenceRemovedDelegate
```

<a id="sym-845614"></a>

## FAvaSequencer::AddTransformKey

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 124 · prototype

```
void FAvaSequencer::AddTransformKey(EMovieSceneTransformChannel InTransformChannel)
```

[Разбор связанной реализации](symbols-0846.md#sym-845522)

<a id="sym-845615"></a>

## FAvaSequencer::ApplyDefaultPresetToSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 126 · prototype

```
void FAvaSequencer::ApplyDefaultPresetToSelection(FName InPresetName)
```

[Разбор связанной реализации](symbols-0846.md#sym-845523)

<a id="sym-845616"></a>

## FAvaSequencer::ApplyCustomPresetToSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 127 · prototype

```
void FAvaSequencer::ApplyCustomPresetToSelection(FName InPresetName)
```

[Разбор связанной реализации](symbols-0846.md#sym-845524)

<a id="sym-845617"></a>

## FAvaSequencer::ApplyPresetToSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 128 · prototype

```
void FAvaSequencer::ApplyPresetToSelection(const FAvaSequencePreset & InPreset)
```

[Разбор связанной реализации](symbols-0846.md#sym-845525)

<a id="sym-845618"></a>

## FAvaSequencer::FindObjectToPossess

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 137 · prototype

```
UObject * FAvaSequencer::FindObjectToPossess(UObject * InParentObject,const FMovieScenePossessable & InPossessable)
```

[Разбор связанной реализации](symbols-0846.md#sym-845550)

Комментарий исходника

```
Attempts to find the best matching subobject of the given Parent Object
based on the information provided by the given possessable
@param InParentObject the outer from which to find the object
@param InPossessable the possessable to retrieve things like name (label) and object class
@return the matching subobject if found, or nullptr if not found
```

<a id="sym-845619"></a>

## FAvaSequencer::ApplyCurrentState

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 140 · prototype

```
void FAvaSequencer::ApplyCurrentState()
```

[Разбор связанной реализации](symbols-0846.md#sym-845551)

Комментарий исходника

```
Resets the pre-animated state of the sequencer, keeping the current state of the world even when sequencer is saved/closed
```

<a id="sym-845620"></a>

## FAvaSequencer::FixBindingPaths

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 142 · prototype

```
void FAvaSequencer::FixBindingPaths()
```

[Разбор связанной реализации](symbols-0846.md#sym-845552)

<a id="sym-845621"></a>

## FAvaSequencer::FixInvalidBindings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 144 · prototype

```
void FAvaSequencer::FixInvalidBindings()
```

[Разбор связанной реализации](symbols-0846.md#sym-845553)

<a id="sym-845622"></a>

## FAvaSequencer::GetObjectName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 147 · prototype

```
FString FAvaSequencer::GetObjectName(UObject * InObject)
```

[Разбор связанной реализации](symbols-0846.md#sym-845554)

Комментарий исходника

```
Gets the Object Name to use for a Possessable Name
```

<a id="sym-845623"></a>

## FAvaSequencer::FindResolutionContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 153 · prototype

```
UObject * FAvaSequencer::FindResolutionContext(UAvaSequence & InSequence,UMovieScene & InMovieScene,const FGuid & InParentPossessableGuid,UObject * InPlaybackContext,TFunctionRef<TArray<UObject *,TInlineAllocator<1>> (const FGuid & InGuid,UObject * InContextChecked)> InFindObjectsFunc)
```

Комментарий исходника

```
Recursively finds the most appropriate Resolution Context for a given Parent Guid of a Possessable
Uses InFindObjectsFunc to resolve the object.
```

<a id="sym-845624"></a>

## FAvaSequencer::FindResolutionContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 159 · prototype

```
UObject * FAvaSequencer::FindResolutionContext(UAvaSequence & InSequence,UMovieScene & InMovieScene,const FGuid & InParentGuid,UObject * InPlaybackContext)
```

[Разбор связанной реализации](symbols-0846.md#sym-845556)

<a id="sym-845625"></a>

## FAvaSequencer::FixPossessable

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 164 · prototype

```
bool FAvaSequencer::FixPossessable(UAvaSequence & InSequence,const FMovieScenePossessable & InPossessable,UObject * InPlaybackContext,TSet<const FMovieScenePossessable * > & InOutProcessedPossessables)
```

[Разбор связанной реализации](symbols-0846.md#sym-845558)

<a id="sym-845626"></a>

## FAvaSequencer::FixBindingHierarchy

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 169 · prototype

```
void FAvaSequencer::FixBindingHierarchy()
```

[Разбор связанной реализации](symbols-0846.md#sym-845559)

<a id="sym-845627"></a>

## FAvaSequencer::ResolveBoundObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 171 · prototype

```
TArrayView<TWeakObjectPtr<>> FAvaSequencer::ResolveBoundObjects(const FGuid & InBindingId,UMovieSceneSequence * Sequence) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845563)

<a id="sym-845628"></a>

## FAvaSequencer::GetOrCreateSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 173 · prototype

```
TSharedRef<ISequencer> FAvaSequencer::GetOrCreateSequencer() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845564)

<a id="sym-845629"></a>

## FAvaSequencer::GetProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 176 · function

```
const IAvaSequencerProvider & FAvaSequencer::GetProvider() const
```

Границы Ctags · строки 176–176

```
176 Возвращает Provider
```

<a id="sym-845630"></a>

## FAvaSequencer::GetSequencerPtr

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 177 · prototype

```
TSharedPtr<ISequencer> FAvaSequencer::GetSequencerPtr() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845565)

<a id="sym-845631"></a>

## FAvaSequencer::GetSequencerSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 178 · prototype

```
USequencerSettings * FAvaSequencer::GetSequencerSettings() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845566)

<a id="sym-845632"></a>

## FAvaSequencer::SetBaseCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 179 · prototype

```
void FAvaSequencer::SetBaseCommandList(const TSharedPtr<FUICommandList> & InBaseCommandList)
```

[Разбор связанной реализации](symbols-0846.md#sym-845567)

<a id="sym-845633"></a>

## FAvaSequencer::GetViewedSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 180 · prototype

```
UAvaSequence * FAvaSequencer::GetViewedSequence() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845568)

<a id="sym-845634"></a>

## FAvaSequencer::GetDefaultSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 181 · prototype

```
UAvaSequence * FAvaSequencer::GetDefaultSequence() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845510)

<a id="sym-845635"></a>

## FAvaSequencer::SetViewedSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 182 · prototype

```
void FAvaSequencer::SetViewedSequence(UAvaSequence * InSequenceToView)
```

[Разбор связанной реализации](symbols-0846.md#sym-845569)

<a id="sym-845636"></a>

## FAvaSequencer::GetSequencesForObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 183 · prototype

```
TArray<UAvaSequence * > FAvaSequencer::GetSequencesForObject(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845570)

<a id="sym-845637"></a>

## FAvaSequencer::CreateSequenceWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 184 · prototype

```
TSharedRef<SWidget> FAvaSequencer::CreateSequenceWidget()
```

[Разбор связанной реализации](symbols-0846.md#sym-845571)

<a id="sym-845638"></a>

## FAvaSequencer::OnActorsCopied

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 185 · prototype

```
void FAvaSequencer::OnActorsCopied(FString & InOutCopiedData,TConstArrayView<AActor * > InCopiedActors)
```

[Разбор связанной реализации](symbols-0846.md#sym-845572)

<a id="sym-845639"></a>

## FAvaSequencer::OnActorsPasted

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 186 · prototype

```
void FAvaSequencer::OnActorsPasted(FStringView InPastedData,const TMap<FName,AActor * > & InPastedActors)
```

[Разбор связанной реализации](symbols-0846.md#sym-845573)

<a id="sym-845640"></a>

## FAvaSequencer::OnEditorSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 187 · prototype

```
void FAvaSequencer::OnEditorSelectionChanged(const FAvaEditorSelection & InEditorSelection)
```

[Разбор связанной реализации](symbols-0846.md#sym-845574)

<a id="sym-845641"></a>

## FAvaSequencer::NotifyOnSequenceTreeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 188 · prototype

```
void FAvaSequencer::NotifyOnSequenceTreeChanged()
```

[Разбор связанной реализации](symbols-0846.md#sym-845575)

<a id="sym-845642"></a>

## FAvaSequencer::GetRootSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 189 · prototype

```
const TArray<TWeakObjectPtr<UAvaSequence>> & FAvaSequencer::GetRootSequences() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845585)

<a id="sym-845643"></a>

## FAvaSequencer::CanAddSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 190 · prototype

```
bool FAvaSequencer::CanAddSequence() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845545)

<a id="sym-845644"></a>

## FAvaSequencer::AddSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 191 · prototype

```
UAvaSequence * FAvaSequencer::AddSequence(UAvaSequence * const InParentSequence=nullptr)
```

[Разбор связанной реализации](symbols-0846.md#sym-845546)

<a id="sym-845645"></a>

## FAvaSequencer::DeleteSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 192 · prototype

```
void FAvaSequencer::DeleteSequences(const TSet<UAvaSequence * > & InSequences)
```

[Разбор связанной реализации](symbols-0846.md#sym-845547)

<a id="sym-845646"></a>

## FAvaSequencer::AddSequenceFromPresets

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 193 · prototype

```
uint32 FAvaSequencer::AddSequenceFromPresets(TConstArrayView<const FAvaSequencePreset * > InPresets)
```

[Разбор связанной реализации](symbols-0846.md#sym-845548)

<a id="sym-845647"></a>

## FAvaSequencer::AddSequencesFromPresetGroup

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 197 · prototype

```
void FAvaSequencer::AddSequencesFromPresetGroup(FName InPresetGroup)
```

[Разбор связанной реализации](symbols-0846.md#sym-845549)

Комментарий исходника

```
Creates new sequences based on a given preset group
```

<a id="sym-845648"></a>

## FAvaSequencer::AddSequence_CanExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 199 · prototype

```
bool FAvaSequencer::AddSequence_CanExecute() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845526)

<a id="sym-845649"></a>

## FAvaSequencer::AddSequence_Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 200 · prototype

```
void FAvaSequencer::AddSequence_Execute()
```

[Разбор связанной реализации](symbols-0846.md#sym-845527)

<a id="sym-845650"></a>

## FAvaSequencer::DuplicateSequences_CanExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 202 · prototype

```
bool FAvaSequencer::DuplicateSequences_CanExecute() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845528)

<a id="sym-845651"></a>

## FAvaSequencer::DuplicateSequences_Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 203 · prototype

```
void FAvaSequencer::DuplicateSequences_Execute()
```

[Разбор связанной реализации](symbols-0846.md#sym-845529)

<a id="sym-845652"></a>

## FAvaSequencer::ExportSequences_CanExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 205 · prototype

```
bool FAvaSequencer::ExportSequences_CanExecute() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845530)

<a id="sym-845653"></a>

## FAvaSequencer::ExportSequences_Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 206 · prototype

```
void FAvaSequencer::ExportSequences_Execute()
```

[Разбор связанной реализации](symbols-0846.md#sym-845531)

<a id="sym-845654"></a>

## FAvaSequencer::SpawnPlayers_CanExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 208 · prototype

```
bool FAvaSequencer::SpawnPlayers_CanExecute() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845532)

<a id="sym-845655"></a>

## FAvaSequencer::SpawnPlayers_Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 209 · prototype

```
void FAvaSequencer::SpawnPlayers_Execute()
```

[Разбор связанной реализации](symbols-0846.md#sym-845533)

<a id="sym-845656"></a>

## FAvaSequencer::DeleteSequences_CanExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 211 · prototype

```
bool FAvaSequencer::DeleteSequences_CanExecute() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845534)

<a id="sym-845657"></a>

## FAvaSequencer::DeleteSequences_Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 212 · prototype

```
void FAvaSequencer::DeleteSequences_Execute()
```

[Разбор связанной реализации](symbols-0846.md#sym-845535)

<a id="sym-845658"></a>

## FAvaSequencer::RelabelSequence_CanExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 214 · prototype

```
bool FAvaSequencer::RelabelSequence_CanExecute() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845536)

<a id="sym-845659"></a>

## FAvaSequencer::RelabelSequence_Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 215 · prototype

```
void FAvaSequencer::RelabelSequence_Execute()
```

[Разбор связанной реализации](symbols-0846.md#sym-845537)

<a id="sym-845660"></a>

## FAvaSequencer::PlaySequences_CanExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 217 · prototype

```
bool FAvaSequencer::PlaySequences_CanExecute() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845538)

<a id="sym-845661"></a>

## FAvaSequencer::PlaySequences_Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 218 · prototype

```
void FAvaSequencer::PlaySequences_Execute()
```

[Разбор связанной реализации](symbols-0846.md#sym-845539)

<a id="sym-845662"></a>

## FAvaSequencer::ContinueSequences_CanExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 220 · prototype

```
bool FAvaSequencer::ContinueSequences_CanExecute() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845540)

<a id="sym-845663"></a>

## FAvaSequencer::ContinueSequences_Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 221 · prototype

```
void FAvaSequencer::ContinueSequences_Execute()
```

[Разбор связанной реализации](symbols-0846.md#sym-845541)

<a id="sym-845664"></a>

## FAvaSequencer::StopSequences_CanExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 223 · prototype

```
bool FAvaSequencer::StopSequences_CanExecute() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845542)

<a id="sym-845665"></a>

## FAvaSequencer::StopSequences_Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 224 · prototype

```
void FAvaSequencer::StopSequences_Execute()
```

[Разбор связанной реализации](symbols-0846.md#sym-845543)

<a id="sym-845666"></a>

## FAvaSequencer::OnSequenceEditUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 227 · prototype

```
void FAvaSequencer::OnSequenceEditUndo(UAvaSequence * InSequence)
```

[Разбор связанной реализации](symbols-0846.md#sym-845544)

Комментарий исходника

```
Called when PostUndo has been called for the given sequence
```

<a id="sym-845667"></a>

## FAvaSequencer::PostUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 230 · prototype

```
void FAvaSequencer::PostUndo(bool bInSuccess)
```

[Разбор связанной реализации](symbols-0846.md#sym-845576)

Комментарий исходника

```
~ Begin FEditorUndoClient
```

<a id="sym-845668"></a>

## FAvaSequencer::PostRedo

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 231 · prototype

```
void FAvaSequencer::PostRedo(bool bInSuccess)
```

[Разбор связанной реализации](symbols-0846.md#sym-845577)

<a id="sym-845669"></a>

## FAvaSequencer::GetSelectedSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 235 · prototype

```
TArray<UAvaSequence * > FAvaSequencer::GetSelectedSequences() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845578)

<a id="sym-845670"></a>

## FAvaSequencer::GetOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 237 · prototype

```
TSharedPtr<UE::Sequencer::SOutlinerView> FAvaSequencer::GetOutlinerView() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845579)

<a id="sym-845671"></a>

## FAvaSequencer::InitSequencerCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 239 · prototype

```
void FAvaSequencer::InitSequencerCommandList()
```

[Разбор связанной реализации](symbols-0846.md#sym-845580)

<a id="sym-845672"></a>

## FAvaSequencer::ExecuteSequencerDuplication

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 241 · prototype

```
void FAvaSequencer::ExecuteSequencerDuplication(FExecuteAction InExecuteAction)
```

[Разбор связанной реализации](symbols-0846.md#sym-845581)

<a id="sym-845673"></a>

## FAvaSequencer::OnUpdateCameraCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 243 · prototype

```
void FAvaSequencer::OnUpdateCameraCut(UObject * InCameraObject,bool bInJumpCut)
```

[Разбор связанной реализации](symbols-0846.md#sym-845582)

<a id="sym-845674"></a>

## FAvaSequencer::ExtendSidebarMarkedFramesMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 245 · prototype

```
void FAvaSequencer::ExtendSidebarMarkedFramesMenu(FMenuBuilder & OutMenuBuilder)
```

[Разбор связанной реализации](symbols-0846.md#sym-845583)

<a id="sym-845675"></a>

## FAvaSequencer::OnSequencerClosed

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencer.h, строка 247 · prototype

```
void FAvaSequencer::OnSequencerClosed(const TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0846.md#sym-845584)

<a id="sym-845676"></a>

## UAvaSequencerMenuContext::GetAvaSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerMenuContext.h, строка 17 · function

```
TSharedPtr<FAvaSequencer> UAvaSequencerMenuContext::GetAvaSequencer() const
```

Возвращает результат AvaSequencerWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает AvaSequencerWeak.Pin()
```

<a id="sym-845677"></a>

## UAvaSequencerMenuContext::SetAvaSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerMenuContext.h, строка 22 · function

```
void UAvaSequencerMenuContext::SetAvaSequencer(const TWeakPtr<FAvaSequencer> & InAvaSequencerWeak)
```

Выполняет присваивание AvaSequencerWeak из InAvaSequencerWeak. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–25

```
24 Записывает в AvaSequencerWeak значение InAvaSequencerWeak
```

<a id="sym-845678"></a>

## FAvaSequencerModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.cpp, строка 35 · function

```
void FAvaSequencerModule::StartupModule()
```

AST · строки 35–52

```
37 Вызывает FAvaSequencerCommands::Register()
39 Записывает в ActorSubobjectSchema значение MakeShared<FAvaActorSubobjectSchema>()
41 Объявляет — ISequencerModule& SequencerModule = FAvaSequencerUtils::GetSequencerModule();
43 Вызывает SequencerModule.RegisterObjectSchema(ActorSubobjectSchema)
45 Вызывает RegisterSequenceEditor(SequencerModule)
46 Вызывает RegisterTrackEditors(SequencerModule)
47 Вызывает RegisterObjectBindings(SequencerModule)
48 Вызывает RegisterCustomizations(SequencerModule)
49 Вызывает RegisterOutlinerItems()
50 Вызывает RegisterCustomLayouts()
51 Вызывает RegisterDirectorCompiler()
```

<a id="sym-845679"></a>

## FAvaSequencerModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.cpp, строка 54 · function

```
void FAvaSequencerModule::ShutdownModule()
```

AST · строки 54–73

```
56 Вызывает FAvaSequencerCommands::Unregister()
58 Если (FAvaSequencerUtils::IsSequencerModuleLoaded())
60   Объявляет — ISequencerModule& SequencerModule = FAvaSequencerUtils::GetSequencerModule();
62   Вызывает SequencerModule.UnregisterObjectSchema(ActorSubobjectSchema)
63   Вызывает ActorSubobjectSchema.Reset()
65   Вызывает UnregisterSequenceEditor(SequencerModule)
66   Вызывает UnregisterTrackEditors(SequencerModule)
67   Вызывает UnregisterObjectBindings(SequencerModule)
68   Вызывает UnregisterCustomizations(SequencerModule)
71 Вызывает UnregisterOutlinerItems()
72 Вызывает UnregisterCustomLayouts()
```

<a id="sym-845680"></a>

## FAvaSequencerModule::RegisterSequenceEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.cpp, строка 75 · function

```
void FAvaSequencerModule::RegisterSequenceEditor(ISequencerModule & InSequencerModule)
```

AST · строки 75–79

```
77 Записывает в SequenceEditorHandle значение InSequencerModule.RegisterSequenceEditor(UAvaSequence::StaticClass() , MakeUnique<FAvaSequenceEditor>())
```

<a id="sym-845681"></a>

## FAvaSequencerModule::UnregisterSequenceEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.cpp, строка 81 · function

```
void FAvaSequencerModule::UnregisterSequenceEditor(ISequencerModule & InSequencerModule)
```

Передаёт управление InSequencerModule.UnregisterSequenceEditor с аргументами SequenceEditorHandle. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает InSequencerModule.UnregisterSequenceEditor(SequenceEditorHandle)
```

<a id="sym-845682"></a>

## FAvaSequencerModule::RegisterTrackEditors

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.cpp, строка 86 · function

```
void FAvaSequencerModule::RegisterTrackEditors(ISequencerModule & InSequencerModule)
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-845683"></a>

## FAvaSequencerModule::UnregisterTrackEditors

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.cpp, строка 90 · function

```
void FAvaSequencerModule::UnregisterTrackEditors(ISequencerModule & InSequencerModule)
```

AST · строки 90–97

```
92 Перебор — for (FDelegateHandle TrackEditorHandle : TrackEditorHandles)
94   Вызывает InSequencerModule.UnRegisterTrackEditor(TrackEditorHandle)
96 Вызывает TrackEditorHandles.Empty()
```

<a id="sym-845684"></a>

## FAvaSequencerModule::RegisterObjectBindings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.cpp, строка 99 · function

```
void FAvaSequencerModule::RegisterObjectBindings(ISequencerModule & InSequencerModule)
```

AST · строки 99–102

```
101 Вызывает RegisterObjectBinding<FAvaSequencerObjectBinding>(InSequencerModule)
```

<a id="sym-845685"></a>

## FAvaSequencerModule::UnregisterObjectBindings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.cpp, строка 104 · function

```
void FAvaSequencerModule::UnregisterObjectBindings(ISequencerModule & InSequencerModule)
```

AST · строки 104–111

```
106 Перебор — for (FDelegateHandle ObjectBindingHandle : ObjectBindingHandles)
108   Вызывает InSequencerModule.UnRegisterEditorObjectBinding(ObjectBindingHandle)
110 Вызывает ObjectBindingHandles.Empty()
```

<a id="sym-845686"></a>

## FAvaSequencerModule::RegisterCustomizations

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.cpp, строка 113 · function

```
void FAvaSequencerModule::RegisterCustomizations(ISequencerModule & InSequencerModule)
```

AST · строки 113–116

```
115 Вызывает RegisterCustomization<UAvaSequence, FAvaSequenceCustomization>(InSequencerModule)
```

<a id="sym-845687"></a>

## FAvaSequencerModule::UnregisterCustomizations

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.cpp, строка 118 · function

```
void FAvaSequencerModule::UnregisterCustomizations(ISequencerModule & InSequencerModule)
```

AST · строки 118–132

```
120 Объявляет — TSharedPtr<FSequencerCustomizationManager> CustomizationManager = InSequencerModule.GetSequencerCustomizationManager();
122 Если (!CustomizationManager.IsValid())
124   Завершает вызов без значения
127 Перебор — for (const UClass* Class : CustomizedClasses)
129   Вызывает CustomizationManager->UnregisterInstancedSequencerCustomization(Class)
131 Вызывает CustomizedClasses.Empty()
```

<a id="sym-845688"></a>

## FAvaSequencerModule::RegisterOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.cpp, строка 134 · function

```
void FAvaSequencerModule::RegisterOutlinerItems()
```

AST · строки 134–151

```
136 Объявляет — FAvaOutlinerItemProxyRegistry& ItemProxyRegistry = IAvaOutlinerModule::Get().GetItemProxyRegistry();
138 Вызывает ItemProxyRegistry.RegisterItemProxyWithDefaultFactory<FAvaOutlinerSequenceProxy, 30>()
140 Записывает в OutlinerProxiesExtensionDelegateHandle значение IAvaOutlinerModule::Get().GetOnExtendItemProxiesForItem().AddLambda( [](IAvaOutliner& InOutliner, const FAvaOutlinerItemPtr& InItem, TArray<TSharedPtr<FAvaOutlinerItemProxy>>& OutItemProxies) { if (InItem->IsA<FAvaOutlinerActor>()) { if (TSharedPtr<FAvaOutlinerItemProxy> SequenceProxy = InOutliner.GetOrCreateItemProxy<FAvaOutlinerSequenceProxy>(InItem)) { OutItemProxies.Add(SequenceProxy); } } })
```

<a id="sym-845689"></a>

## FAvaSequencerModule::RegisterOutlinerItems::__anon3a87fb260102

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.cpp, строка 142 · function

```
FAvaSequencerModule::RegisterOutlinerItems::__anon3a87fb260102(IAvaOutliner& InOutliner, const FAvaOutlinerItemPtr& InItem, TArray<TSharedPtr<FAvaOutlinerItemProxy>>& OutItemProxies)
```

Лямбда AST · строки 142–150

```
141 Захват лямбды — []
143 Если (InItem->IsA<FAvaOutlinerActor>())
145   Если (TSharedPtr<FAvaOutlinerItemProxy> SequenceProxy = InOutliner.GetOrCreateItemProxy<FAvaOutlinerSequenceProxy>(InItem))
147     Вызывает OutItemProxies.Add(SequenceProxy)
```

<a id="sym-845690"></a>

## FAvaSequencerModule::UnregisterOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.cpp, строка 153 · function

```
void FAvaSequencerModule::UnregisterOutlinerItems()
```

AST · строки 153–160

```
155 Если (IAvaOutlinerModule::IsLoaded())
157   Вызывает IAvaOutlinerModule::Get().GetOnExtendItemProxiesForItem().Remove(OutlinerProxiesExtensionDelegateHandle)
158   Вызывает OutlinerProxiesExtensionDelegateHandle.Reset()
```

<a id="sym-845691"></a>

## FAvaSequencerModule::RegisterCustomLayouts

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.cpp, строка 162 · function

```
void FAvaSequencerModule::RegisterCustomLayouts()
```

AST · строки 162–169

```
164 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
165 Вызывает RegisterCustomPropertyTypeLayout<FAvaSequencerDisplayRate, FAvaDisplayRateCustomization>(PropertyModule)
166 Вызывает RegisterCustomPropertyTypeLayout<FAvaMarkSetting, FAvaMarkSettingCustomization>(PropertyModule)
167 Вызывает RegisterCustomPropertyTypeLayout<FAvaSequenceTime, FAvaSequenceTimeCustomization>(PropertyModule)
168 Вызывает RegisterCustomPropertyTypeLayout<FAvaSequenceName, FAvaSequenceNameCustomization>(PropertyModule)
```

<a id="sym-845692"></a>

## FAvaSequencerModule::UnregisterCustomLayouts

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.cpp, строка 171 · function

```
void FAvaSequencerModule::UnregisterCustomLayouts()
```

AST · строки 171–184

```
173 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
175   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
178   Перебор — for (FName PropertyTypeLayout : PropertyTypeLayouts)
180     Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(PropertyTypeLayout)
182   Вызывает PropertyTypeLayouts.Empty()
```

<a id="sym-845693"></a>

## FAvaSequencerModule::RegisterDirectorCompiler

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.cpp, строка 186 · function

```
void FAvaSequencerModule::RegisterDirectorCompiler()
```

AST · строки 186–197

```
189 Вызывает FKismetCompilerContext::RegisterCompilerForBP(UAvaSequenceDirectorBlueprint::StaticClass(), [](UBlueprint* InBlueprint, FCompilerResultsLog& InMessageLog, const FKismetCompilerOptions& InCompilerOptions) { return MakeShared<FAvaSequenceDirectorCompilerContext>(CastChecked<UAvaSequenceDirectorBlueprint>(InBlueprint) , InMessageLog , InCompilerOptions); } )
```

<a id="sym-845694"></a>

## FAvaSequencerModule::RegisterDirectorCompiler::__anon3a87fb260202

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.cpp, строка 191 · function

```
FAvaSequencerModule::RegisterDirectorCompiler::__anon3a87fb260202(UBlueprint* InBlueprint, FCompilerResultsLog& InMessageLog, const FKismetCompilerOptions& InCompilerOptions)
```

Лямбда AST · строки 191–195

```
190 Захват лямбды — []
192 Возвращает MakeShared<FAvaSequenceDirectorCompilerContext>(CastChecked<UAvaSequenceDirectorBlueprint>(InBlueprint) , InMessageLog , InCompilerOptions)
```

<a id="sym-845695"></a>

## FAvaSequencerModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 21 · prototype

```
void FAvaSequencerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0846.md#sym-845678)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-845696"></a>

## FAvaSequencerModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 22 · prototype

```
void FAvaSequencerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0846.md#sym-845679)

<a id="sym-845697"></a>

## FAvaSequencerModule::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 25 · function

```
FAvaSequencerModule & FAvaSequencerModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::GetModuleChecked<FAvaSequencerModule>(TEXT("AvalancheSequencer"))
```

<a id="sym-845698"></a>

## FAvaSequencerModule::RegisterSequenceEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 31 · prototype

```
void FAvaSequencerModule::RegisterSequenceEditor(ISequencerModule & InSequencerModule)
```

[Разбор связанной реализации](symbols-0846.md#sym-845680)

<a id="sym-845699"></a>

## FAvaSequencerModule::UnregisterSequenceEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 32 · prototype

```
void FAvaSequencerModule::UnregisterSequenceEditor(ISequencerModule & InSequencerModule)
```

[Разбор связанной реализации](symbols-0846.md#sym-845681)

<a id="sym-845700"></a>

## FAvaSequencerModule::RegisterTrackEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 35 · function

```
void FAvaSequencerModule::RegisterTrackEditor(ISequencerModule & InSequencerModule)
```

AST · строки 35–43

```
37 Вызывает TrackEditorHandles.Add(InSequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateLambda( [](const TSharedRef<ISequencer>& InSequencer)->TSharedRef<InTrackEditorType> { return MakeShared<InTrackEditorType>(InSequencer); })) )
```

<a id="sym-845701"></a>

## FAvaSequencerModule::RegisterTrackEditor::__anon2cf422cb0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 39 · function

```
TSharedRef<InTrackEditorType> FAvaSequencerModule::RegisterTrackEditor::__anon2cf422cb0102(const TSharedRef<ISequencer>& InSequencer)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — []
40 Возвращает MakeShared<InTrackEditorType>(InSequencer)
```

<a id="sym-845702"></a>

## FAvaSequencerModule::RegisterPropertyTrackEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 46 · function

```
void FAvaSequencerModule::RegisterPropertyTrackEditor(ISequencerModule & InSequencerModule)
```

AST · строки 46–49

```
48 Вызывает TrackEditorHandles.Add(InSequencerModule.RegisterPropertyTrackEditor<InTrackEditorType>())
```

<a id="sym-845703"></a>

## FAvaSequencerModule::RegisterTrackEditors

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 51 · prototype

```
void FAvaSequencerModule::RegisterTrackEditors(ISequencerModule & InSequencerModule)
```

[Разбор связанной реализации](symbols-0846.md#sym-845682)

<a id="sym-845704"></a>

## FAvaSequencerModule::UnregisterTrackEditors

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 52 · prototype

```
void FAvaSequencerModule::UnregisterTrackEditors(ISequencerModule & InSequencerModule)
```

[Разбор связанной реализации](symbols-0846.md#sym-845683)

<a id="sym-845705"></a>

## FAvaSequencerModule::RegisterObjectBinding

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 55 · function

```
void FAvaSequencerModule::RegisterObjectBinding(ISequencerModule & InSequencerModule)
```

AST · строки 55–63

```
57 Вызывает ObjectBindingHandles.Add(InSequencerModule.RegisterEditorObjectBinding(FOnCreateEditorObjectBinding::CreateLambda( [](const TSharedRef<ISequencer>& InSequencer)->TSharedRef<InObjectBindingType> { return MakeShared<InObjectBindingType>(InSequencer); })) )
```

<a id="sym-845706"></a>

## FAvaSequencerModule::RegisterObjectBinding::__anon2cf422cb0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 59 · function

```
TSharedRef<InObjectBindingType> FAvaSequencerModule::RegisterObjectBinding::__anon2cf422cb0202(const TSharedRef<ISequencer>& InSequencer)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — []
60 Возвращает MakeShared<InObjectBindingType>(InSequencer)
```

<a id="sym-845707"></a>

## FAvaSequencerModule::RegisterObjectBindings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 65 · prototype

```
void FAvaSequencerModule::RegisterObjectBindings(ISequencerModule & InSequencerModule)
```

[Разбор связанной реализации](symbols-0846.md#sym-845684)

<a id="sym-845708"></a>

## FAvaSequencerModule::UnregisterObjectBindings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 66 · prototype

```
void FAvaSequencerModule::UnregisterObjectBindings(ISequencerModule & InSequencerModule)
```

[Разбор связанной реализации](symbols-0846.md#sym-845685)

<a id="sym-845709"></a>

## FAvaSequencerModule::RegisterCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 69 · function

```
void FAvaSequencerModule::RegisterCustomization(ISequencerModule & InSequencerModule)
```

AST · строки 69–78

```
71 Вызывает CustomizedClasses.Add(InClassType::StaticClass())
73 Вызывает InSequencerModule.GetSequencerCustomizationManager()->RegisterInstancedSequencerCustomization(InClassType::StaticClass() , FOnGetSequencerCustomizationInstance::CreateLambda([]() { return new InCustomizationType; }))
```

<a id="sym-845710"></a>

## FAvaSequencerModule::RegisterCustomization::__anon2cf422cb0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 75 · function

```
FAvaSequencerModule::RegisterCustomization::__anon2cf422cb0302()
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — []
76 Возвращает new InCustomizationType
```

<a id="sym-845711"></a>

## FAvaSequencerModule::RegisterCustomizations

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 80 · prototype

```
void FAvaSequencerModule::RegisterCustomizations(ISequencerModule & InSequencerModule)
```

[Разбор связанной реализации](symbols-0846.md#sym-845686)

<a id="sym-845712"></a>

## FAvaSequencerModule::UnregisterCustomizations

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 81 · prototype

```
void FAvaSequencerModule::UnregisterCustomizations(ISequencerModule & InSequencerModule)
```

[Разбор связанной реализации](symbols-0846.md#sym-845687)

<a id="sym-845713"></a>

## FAvaSequencerModule::RegisterOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 83 · prototype

```
void FAvaSequencerModule::RegisterOutlinerItems()
```

[Разбор связанной реализации](symbols-0846.md#sym-845688)

<a id="sym-845714"></a>

## FAvaSequencerModule::UnregisterOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 84 · prototype

```
void FAvaSequencerModule::UnregisterOutlinerItems()
```

[Разбор связанной реализации](symbols-0846.md#sym-845690)

<a id="sym-845715"></a>

## FAvaSequencerModule::GetTypeName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 87 · function

```
FName FAvaSequencerModule::GetTypeName() const
```

AST · строки 87–101

```
89 Если (TModels<CStaticStructProvider, InType>::Value)
91   Возвращает InType::StaticStruct()->GetFName()
93 Иначе
93   Если (TModels<CStaticClassProvider, InType>::Value)
95     Возвращает InType::StaticClass()->GetFName()
97   Иначе
99     Возвращает NAME_None
```

<a id="sym-845716"></a>

## FAvaSequencerModule::RegisterCustomPropertyTypeLayout

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 104 · function

```
void FAvaSequencerModule::RegisterCustomPropertyTypeLayout(FPropertyEditorModule & InPropertyModule)
```

AST · строки 104–114

```
106 Объявляет — const FName TypeName = GetTypeName<InPropertyType>();
107 Вызывает PropertyTypeLayouts.Add(TypeName)
109 Вызывает InPropertyModule.RegisterCustomPropertyTypeLayout(TypeName , FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<InPropertyTypeCustomizationType>(); }))
```

<a id="sym-845717"></a>

## FAvaSequencerModule::RegisterCustomPropertyTypeLayout::__anon2cf422cb0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 111 · function

```
FAvaSequencerModule::RegisterCustomPropertyTypeLayout::__anon2cf422cb0402
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — []
112 Возвращает MakeShared<InPropertyTypeCustomizationType>()
```

<a id="sym-845718"></a>

## FAvaSequencerModule::RegisterCustomLayouts

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 116 · prototype

```
void FAvaSequencerModule::RegisterCustomLayouts()
```

[Разбор связанной реализации](symbols-0846.md#sym-845691)

<a id="sym-845719"></a>

## FAvaSequencerModule::UnregisterCustomLayouts

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 117 · prototype

```
void FAvaSequencerModule::UnregisterCustomLayouts()
```

[Разбор связанной реализации](symbols-0846.md#sym-845692)

<a id="sym-845720"></a>

## FAvaSequencerModule::RegisterDirectorCompiler

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerModule.h, строка 119 · prototype

```
void FAvaSequencerModule::RegisterDirectorCompiler()
```

[Разбор связанной реализации](symbols-0846.md#sym-845693)

<a id="sym-845721"></a>

## UAvaSequencerSubsystem::GetOrCreateSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerSubsystem.cpp, строка 7 · function

```
TSharedRef<IAvaSequencer> UAvaSequencerSubsystem::GetOrCreateSequencer(IAvaSequencerProvider & InProvider,FAvaSequencerArgs && InArgs)
```

AST · строки 7–16

```
9 Объявляет — TSharedPtr<IAvaSequencer> Sequencer = SequencerWeak.Pin();
10 Если (!Sequencer.IsValid() || &Sequencer->GetProvider() != &InProvider)
12   Записывает в Sequencer значение MakeShared<FAvaSequencer>(InProvider, MoveTemp(InArgs))
14 Записывает в SequencerWeak значение Sequencer
15 Возвращает Sequencer.ToSharedRef()
```

<a id="sym-845722"></a>

## UAvaSequencerSubsystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerSubsystem.cpp, строка 18 · function

```
bool UAvaSequencerSubsystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

Результат определяет оператор == для левого операнда InWorldType и правого операнда EWorldType::Type::Editor.

AST · строки 18–21

```
20 Возвращает InWorldType == EWorldType::Type::Editor
```

<a id="sym-845723"></a>

## FAvaSequencerUtils::CreateSequencerController

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerUtils.cpp, строка 13 · function

```
TSharedRef<IAvaSequencerController> FAvaSequencerUtils::CreateSequencerController()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FAvaSequencerController>()
```

<a id="sym-845724"></a>

## FAvaSequencerUtils::GetSequencerWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerUtils.cpp, строка 18 · function

```
UWorld * FAvaSequencerUtils::GetSequencerWorld(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 18–25

```
20 Если (const TSharedPtr<IToolkitHost> ToolkitHost = InSequencer->GetToolkitHost())
22   Возвращает ToolkitHost->GetWorld()
24 Возвращает nullptr
```

<a id="sym-845725"></a>

## FAvaSequencerUtils::GetSequencerSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerUtils.cpp, строка 27 · function

```
UAvaSequencerSubsystem * FAvaSequencerUtils::GetSequencerSubsystem(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 27–34

```
29 Если (const UWorld* const World = GetSequencerWorld(InSequencer))
31   Возвращает World->GetSubsystem<UAvaSequencerSubsystem>()
33 Возвращает nullptr
```

<a id="sym-845726"></a>

## FAvaSequencerUtils::GetSceneSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerUtils.cpp, строка 36 · function

```
UAvaSceneSubsystem * FAvaSequencerUtils::GetSceneSubsystem(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 36–43

```
38 Если (const UWorld* const World = GetSequencerWorld(InSequencer))
40   Возвращает World->GetSubsystem<UAvaSceneSubsystem>()
42 Возвращает nullptr
```

<a id="sym-845727"></a>

## FAvaSequencerUtils::GetSceneInterface

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerUtils.cpp, строка 45 · function

```
IAvaSceneInterface * FAvaSequencerUtils::GetSceneInterface(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 45–52

```
47 Если (UAvaSceneSubsystem* const SceneSubsystem = GetSceneSubsystem(InSequencer))
49   Возвращает SceneSubsystem->GetSceneInterface()
51 Возвращает nullptr
```

<a id="sym-845728"></a>

## FAvaSequencerUtils::GetSequenceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerUtils.cpp, строка 54 · function

```
IAvaSequenceProvider * FAvaSequencerUtils::GetSequenceProvider(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 54–61

```
56 Если (IAvaSceneInterface* const SceneInterface = GetSceneInterface(InSequencer))
58   Возвращает SceneInterface->GetSequenceProvider()
60 Возвращает nullptr
```

<a id="sym-845729"></a>

## FAvaSequencerUtils::GetAvaSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/AvaSequencerUtils.cpp, строка 63 · function

```
TSharedPtr<IAvaSequencer> FAvaSequencerUtils::GetAvaSequencer(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 63–70

```
65 Если (UAvaSequencerSubsystem* const SequencerSubsystem = GetSequencerSubsystem(InSequencer))
67   Возвращает SequencerSubsystem->GetSequencer()
69 Возвращает nullptr
```

<a id="sym-845730"></a>

## UE::AvaSequencer::Private::FAvaSequenceExportObjectInnerContext::FAvaSequenceExportObjectInnerContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceExporter.cpp, строка 19 · function

```
UE::AvaSequencer::Private::FAvaSequenceExportObjectInnerContext::FAvaSequenceExportObjectInnerContext(const TSharedRef<FAvaSequencer> & InAvaSequencer)
```

AST · строки 19–22

```
20 Инициализирует — : AvaSequencerWeak(InAvaSequencer)
21 Пустое тело функции.
```

<a id="sym-845731"></a>

## UE::AvaSequencer::Private::FAvaSequenceExportObjectInnerContext::~FAvaSequenceExportObjectInnerContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceExporter.cpp, строка 23 · prototype

```
UE::AvaSequencer::Private::FAvaSequenceExportObjectInnerContext::~FAvaSequenceExportObjectInnerContext()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-845732"></a>

## UE::AvaSequencer::Private::FAvaSequenceExportObjectInnerContext::IsObjectSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceExporter.cpp, строка 26 · function

```
bool UE::AvaSequencer::Private::FAvaSequenceExportObjectInnerContext::IsObjectSelected(const UObject * InObject) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-845733"></a>

## UE::AvaSequencer::Private::FAvaSequenceExportObjectInnerContext::SetBoundActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceExporter.cpp, строка 29 · function

```
void UE::AvaSequencer::Private::FAvaSequenceExportObjectInnerContext::SetBoundActors(const TArray<AActor * > & InBoundActors)
```

Выполняет присваивание BoundActors из InBoundActors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–32

```
31 Записывает в BoundActors значение InBoundActors
```

<a id="sym-845734"></a>

## UE::AvaSequencer::Private::FAvaSequenceExportObjectInnerContext::GetBoundActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceExporter.cpp, строка 34 · function

```
TConstArrayView<AActor * > UE::AvaSequencer::Private::FAvaSequenceExportObjectInnerContext::GetBoundActors() const
```

AST · строки 34–37

```
36 Возвращает BoundActors
```

<a id="sym-845735"></a>

## UE::AvaSequencer::Private::FAvaSequenceExportObjectInnerContext::GetPlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceExporter.cpp, строка 39 · function

```
UObject * UE::AvaSequencer::Private::FAvaSequenceExportObjectInnerContext::GetPlaybackContext() const
```

AST · строки 39–42

```
41 Возвращает AvaSequencerWeak.IsValid() ? AvaSequencerWeak.Pin()->GetPlaybackContext() : nullptr
```

<a id="sym-845736"></a>

## UE::AvaSequencer::Private::FAvaSequenceExportObjectInnerContext::GetSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceExporter.cpp, строка 44 · function

```
TSharedPtr<ISequencer> UE::AvaSequencer::Private::FAvaSequenceExportObjectInnerContext::GetSequencer() const
```

AST · строки 44–47

```
46 Возвращает AvaSequencerWeak.IsValid() ? AvaSequencerWeak.Pin()->GetSequencerPtr() : nullptr
```

<a id="sym-845737"></a>

## FAvaSequenceExporter::FAvaSequenceExporter

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceExporter.cpp, строка 56 · function

```
FAvaSequenceExporter::FAvaSequenceExporter(const TSharedRef<FAvaSequencer> & InAvaSequencer)
```

AST · строки 56–59

```
57 Инициализирует — : AvaSequencerWeak(InAvaSequencer)
58 Пустое тело функции.
```

<a id="sym-845738"></a>

## FAvaSequenceExporter::ExportText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceExporter.cpp, строка 61 · function

```
void FAvaSequenceExporter::ExportText(FString & InOutCopiedData,TConstArrayView<AActor * > InCopiedActors)
```

AST · строки 61–110

```
63 Объявляет — TSharedPtr<FAvaSequencer> AvaSequencer = AvaSequencerWeak.Pin();
64 Если (!AvaSequencer.IsValid())
66   Завершает вызов без значения
69 Объявляет — TMap<UAvaSequence*, TArray<AActor*>> SequenceMap;
72 Перебор — for (AActor* const Actor : InCopiedActors)
74   Объявляет — TArray<UAvaSequence*> Sequences = AvaSequencer->GetSequencesForObject(Actor);
75   Перебор — for (UAvaSequence* const Sequence : Sequences)
77     Вызывает SequenceMap.FindOrAdd(Sequence).Add(Actor)
82 Если (SequenceMap.IsEmpty())
84   Завершает вызов без значения
87 Объявляет — UObject* const PlaybackContext = AvaSequencer->GetPlaybackContext();
88 Объявляет — UE::AvaSequencer::Private::FAvaSequenceExportObjectInnerContext ExportContext(AvaSequencer.ToSharedRef());
90 Объявляет — const TCHAR* const Filetype = TEXT("copy");
91 Объявляет — const uint32 PortFlags = PPF_DeepCompareInstances | PPF_ExportsNotFullyQualified;
92 Объявляет — const int32 IndentLevel = 0;
94 Перебор — for (const TPair<UAvaSequence*, TArray<AActor*>>& Pair : SequenceMap)
96   Объявляет — UAvaSequence* const Sequence = Pair.Key;
97   Объявляет — const TArray<AActor*>& BoundActors = Pair.Value;
99   Если (BoundActors.IsEmpty())
101     Переходит к следующей итерации — continue;
104   Вызывает ExportContext.SetBoundActors(BoundActors)
106   Объявляет — FStringOutputDevice Ar;
107   Вызывает UExporter::ExportToOutputDevice(&ExportContext, Sequence, nullptr, Ar, Filetype, IndentLevel, PortFlags)
108   Обновляет InOutCopiedData операцией += с Ar
```

<a id="sym-845739"></a>

## UAvaSequenceExporter::UAvaSequenceExporter

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceExporter.cpp, строка 112 · function

```
UAvaSequenceExporter::UAvaSequenceExporter()
```

AST · строки 112–119

```
114 Записывает в SupportedClass значение UAvaSequence::StaticClass()
115 Записывает в bText значение true
116 Записывает в PreferredFormatIndex значение 0
117 Вызывает FormatExtension.Add(TEXT("copy"))
118 Вызывает FormatDescription.Add(TEXT("Motion Design Sequence"))
```

<a id="sym-845740"></a>

## UAvaSequenceExporter::ExportText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceExporter.cpp, строка 121 · function

```
bool UAvaSequenceExporter::ExportText(const FExportObjectInnerContext * InContext,UObject * InObject,const TCHAR * InType,FOutputDevice & Ar,FFeedbackContext * InWarn,uint32 InPortFlags)
```

AST · строки 121–188

```
124 Объявляет — UAvaSequence* const Sequence = Cast<UAvaSequence>(InObject);
125 Если (!InContext || !IsValid(Sequence))
127   Возвращает false
130 Объявляет — const UE::AvaSequencer::Private::FAvaSequenceExportObjectInnerContext& Context = static_cast<const UE::AvaSequencer::Private::FAvaSequenceExportObjectInnerContext&>(*InContext);
133 Объявляет — TSharedPtr<ISequencer> Sequencer = Context.GetSequencer();
134 Если (!Sequencer.IsValid())
136   Возвращает false
139 Объявляет — UObject* const PlaybackContext = Context.GetPlaybackContext();
142 Объявляет — TArray<FMovieSceneBindingProxy> Bindings;
144 Объявляет — auto TryGetBinding = [&Bindings, Sequence](UObject* InBoundObject)->bool { const FGuid Guid = Sequence->FindGuidFromObject(InBoundObject); if (Guid.IsValid()) { Bindings.Add(FMovieSceneBindingProxy(Guid, Sequence)); return true; } return false; };
157 Объявляет — constexpr EObjectFlags ExclusionFlags = RF_Transient | RF_TextExportTransient | RF_BeginDestroyed | RF_FinishDestroyed;
159 Перебор — for (AActor* const Actor : Context.GetBoundActors())
161   Если (TryGetBinding(Actor))
163     Объявляет — TArray<UObject*> Subobjects;
164     Вызывает GetObjectsWithOuter(Actor, Subobjects, EGetObjectsFlags::IncludeNestedObjects, ExclusionFlags)
166     Перебор — for (UObject* const Subobject : Subobjects)
168       Вызывает TryGetBinding(Subobject)
173 Если (Bindings.IsEmpty())
175   Возвращает false
178 Вызывает Ar.Logf(TEXT("%sBegin Sequence Label=%s\r\n") , FCString::Spc(TextIndent) , *Sequence->GetLabel().ToString())
182 Объявляет — TArray<UMovieSceneFolder*> Folders;
183 Вызывает FSequencerUtilities::CopyBindings(Sequencer.ToSharedRef(), Bindings, Folders, Ar)
185 Вызывает Ar.Logf(TEXT("%sEnd Sequence\r\n"), FCString::Spc(TextIndent))
187 Возвращает true
```

<a id="sym-845741"></a>

## UAvaSequenceExporter::ExportText::__anon73ead7e60102

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceExporter.cpp, строка 145 · function

```
bool UAvaSequenceExporter::ExportText::__anon73ead7e60102(UObject* InBoundObject)
```

Лямбда AST · строки 145–155

```
144 Захват лямбды — [&Bindings, Sequence]
146 Объявляет — const FGuid Guid = Sequence->FindGuidFromObject(InBoundObject);
148 Если (Guid.IsValid())
150   Вызывает Bindings.Add(FMovieSceneBindingProxy(Guid, Sequence))
151   Возвращает true
154 Возвращает false
```

<a id="sym-845742"></a>

## FAvaSequenceExporter::FAvaSequenceExporter

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceExporter.h, строка 18 · prototype

```
FAvaSequenceExporter::FAvaSequenceExporter(const TSharedRef<FAvaSequencer> & InAvaSequencer)
```

[Разбор связанной реализации](symbols-0846.md#sym-845737)

<a id="sym-845743"></a>

## FAvaSequenceExporter::ExportText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceExporter.h, строка 20 · prototype

```
void FAvaSequenceExporter::ExportText(FString & InOutCopiedData,TConstArrayView<AActor * > InCopiedActors)
```

[Разбор связанной реализации](symbols-0846.md#sym-845738)

<a id="sym-845744"></a>

## UAvaSequenceExporter::UAvaSequenceExporter

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceExporter.h, строка 32 · prototype

```
UAvaSequenceExporter::UAvaSequenceExporter()
```

[Разбор связанной реализации](symbols-0846.md#sym-845739)

<a id="sym-845745"></a>

## UAvaSequenceExporter::ExportText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceExporter.h, строка 35 · prototype

```
bool UAvaSequenceExporter::ExportText(const FExportObjectInnerContext * InContext,UObject * InObject,const TCHAR * InType,FOutputDevice & Ar,FFeedbackContext * InWarn,uint32 InPortFlags)
```

[Разбор связанной реализации](symbols-0846.md#sym-845740)

Комментарий исходника

```
~ Begin UExporter
```

<a id="sym-845746"></a>

## FAvaSequenceImporter::FAvaSequenceImporter

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceImporter.cpp, строка 16 · function

```
FAvaSequenceImporter::FAvaSequenceImporter(const TSharedRef<FAvaSequencer> & InAvaSequencer)
```

AST · строки 16–19

```
17 Инициализирует — : AvaSequencerWeak(InAvaSequencer)
18 Пустое тело функции.
```

<a id="sym-845747"></a>

## FAvaSequenceImporter::ImportText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceImporter.cpp, строка 21 · function

```
void FAvaSequenceImporter::ImportText(FStringView InPastedData,const TMap<FName,AActor * > & InPastedActors)
```

AST · строки 21–84

```
23 Объявляет — TSharedPtr<FAvaSequencer> AvaSequencer = AvaSequencerWeak.Pin();
24 Если (!AvaSequencer.IsValid())
26   Завершает вызов без значения
29 Объявляет — IAvaSequencerProvider& Provider = AvaSequencer->GetProvider();
31 Объявляет — TSharedPtr<ISequencer> Sequencer = AvaSequencer->GetSequencerPtr();
32 Если (!Sequencer.IsValid())
34   Завершает вызов без значения
37 Объявляет — UAvaSequence* const OriginallyViewedSequence = AvaSequencer->GetViewedSequence();
39 Объявляет — const TCHAR* Buffer = InPastedData.GetData();
41 Объявляет — FString StringLine;
42 Цикл с условием — while (FParse::Line(&Buffer, StringLine))
44   Объявляет — const TCHAR* Str = *StringLine;
45   Если (!ParseCommand(&Str, TEXT("Begin")))
47     Переходит к следующей итерации — continue;
50   Объявляет — FName SequenceLabel;
51   Вызывает FParse::Value(Str, TEXT("Label="), SequenceLabel)
53   Объявляет — UAvaSequence* const SequenceToUse = GetOrCreateSequence(*AvaSequencer, SequenceLabel);
54   Если (!ensure(IsValid(SequenceToUse)))
56     Переходит к следующей итерации — continue;
59   Объявляет — UMovieScene* const MovieScene = SequenceToUse->GetMovieScene();
60   Если (!ensure(IsValid(MovieScene)))
62     Переходит к следующей итерации — continue;
65   Вызывает UsedSequences.Add(SequenceToUse)
67   Вызывает AvaSequencer->SetViewedSequence(SequenceToUse)
69   Объявляет — FString BindingsString, BindingsStringLine;
70   Цикл с условием — while (!ParseCommand(&Buffer, TEXT("End")) && FParse::Line(&Buffer, BindingsStringLine))
72     Обновляет BindingsString операцией += с *BindingsStringLine
73     Обновляет BindingsString операцией += с TEXT("\r\n")
76   Объявляет — TArray<FNotificationInfo> PasteErrors;
77   Объявляет — TArray<FMovieSceneBindingProxy> OutBindings;
78   Объявляет — FMovieScenePasteBindingsParams PasteParams;
79   Вызывает Algo::Transform(InPastedActors, PasteParams.PastedActors, [](TTuple<FName, AActor*> Pair) { return TTuple<FName, TObjectPtr<AActor>>(Pair.Key, Pair.Value);})
80   Вызывает FSequencerUtilities::PasteBindings(BindingsString, Sequencer.ToSharedRef(), PasteParams, OutBindings, PasteErrors)
83 Вызывает AvaSequencer->SetViewedSequence(OriginallyViewedSequence)
```

<a id="sym-845748"></a>

## FAvaSequenceImporter::ImportText::__anon7cbc839f0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceImporter.cpp, строка 79 · function

```
FAvaSequenceImporter::ImportText::__anon7cbc839f0102(TTuple<FName, AActor*> Pair)
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — []
79 Возвращает TTuple<FName, TObjectPtr<AActor>>(Pair.Key, Pair.Value)
```

<a id="sym-845749"></a>

## FAvaSequenceImporter::ParseCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceImporter.cpp, строка 86 · function

```
bool FAvaSequenceImporter::ParseCommand(const TCHAR ** InStream,const TCHAR * InToken)
```

AST · строки 86–99

```
88 Объявляет — static const TCHAR* const SequenceToken = TEXT("Sequence");
89 Объявляет — const TCHAR* Original = *InStream;
91 Если (FParse::Command(InStream, InToken) && FParse::Command(InStream, SequenceToken))
93   Возвращает true
96 Записывает в *InStream значение Original
98 Возвращает false
```

<a id="sym-845750"></a>

## FAvaSequenceImporter::ResetCopiedTracksFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceImporter.cpp, строка 101 · function

```
void FAvaSequenceImporter::ResetCopiedTracksFlags(UMovieSceneTrack * InTrack)
```

AST · строки 101–115

```
103 Если (!IsValid(InTrack))
105   Завершает вызов без значения
108 Вызывает InTrack->ClearFlags(RF_Transient)
110 Перебор — for (UMovieSceneSection* Section : InTrack->GetAllSections())
112   Вызывает Section->ClearFlags(RF_Transient)
113   Вызывает Section->PostPaste()
```

<a id="sym-845751"></a>

## FAvaSequenceImporter::GetOrCreateSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceImporter.cpp, строка 117 · function

```
UAvaSequence * FAvaSequenceImporter::GetOrCreateSequence(FAvaSequencer & InAvaSequencer,FName InSequenceLabel)
```

AST · строки 117–144

```
119 Объявляет — IAvaSequenceProvider* const SequenceProvider = InAvaSequencer.GetProvider().GetSequenceProvider();
120 Если (!SequenceProvider)
122   Возвращает nullptr
126 Объявляет — const TObjectPtr<UAvaSequence>* const FoundSequence = SequenceProvider->GetSequences().FindByPredicate( [InSequenceLabel, this](const UAvaSequence* const InSequence) { return IsValid(InSequence) && InSequence->GetLabel() == InSequenceLabel && !UsedSequences.Contains(InSequence); });
134 Если (FoundSequence)
136   Возвращает *FoundSequence
139 Объявляет — UAvaSequence* const NewSequence = InAvaSequencer.CreateSequence();
140 Вызывает NewSequence->SetLabel(InSequenceLabel)
141 Вызывает SequenceProvider->AddSequence(NewSequence)
143 Возвращает NewSequence
```

<a id="sym-845752"></a>

## FAvaSequenceImporter::GetOrCreateSequence::__anon7cbc839f0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceImporter.cpp, строка 128 · function

```
FAvaSequenceImporter::GetOrCreateSequence::__anon7cbc839f0202(const UAvaSequence* const InSequence)
```

Лямбда AST · строки 128–132

```
127 Захват лямбды — [InSequenceLabel, this]
129 Возвращает IsValid(InSequence) && InSequence->GetLabel() == InSequenceLabel && !UsedSequences.Contains(InSequence)
```

<a id="sym-845753"></a>

## FAvaSequenceImporter::FAvaSequenceImporter

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceImporter.h, строка 25 · prototype

```
FAvaSequenceImporter::FAvaSequenceImporter(const TSharedRef<FAvaSequencer> & InAvaSequencer)
```

[Разбор связанной реализации](symbols-0846.md#sym-845746)

<a id="sym-845754"></a>

## FAvaSequenceImporter::ImportText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceImporter.h, строка 27 · prototype

```
void FAvaSequenceImporter::ImportText(FStringView InPastedData,const TMap<FName,AActor * > & InPastedActors)
```

[Разбор связанной реализации](symbols-0846.md#sym-845747)

<a id="sym-845755"></a>

## FAvaSequenceImporter::ParseCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceImporter.h, строка 41 · prototype

```
bool FAvaSequenceImporter::ParseCommand(const TCHAR ** InStream,const TCHAR * InToken)
```

[Разбор связанной реализации](symbols-0846.md#sym-845749)

<a id="sym-845756"></a>

## FAvaSequenceImporter::ResetCopiedTracksFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceImporter.h, строка 43 · prototype

```
void FAvaSequenceImporter::ResetCopiedTracksFlags(UMovieSceneTrack * InTrack)
```

[Разбор связанной реализации](symbols-0846.md#sym-845750)

<a id="sym-845757"></a>

## FAvaSequenceImporter::GetOrCreateSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceImporter.h, строка 45 · prototype

```
UAvaSequence * FAvaSequenceImporter::GetOrCreateSequence(FAvaSequencer & InAvaSequencer,FName InSequenceLabel)
```

[Разбор связанной реализации](symbols-0846.md#sym-845751)

<a id="sym-845758"></a>

## FAvaSequenceImporter::ImportBindings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceImporter.h, строка 47 · prototype

```
TArray<UAvaSequenceCopyableBinding * > FAvaSequenceImporter::ImportBindings(ISequencer & InSequencerRef,const FString & InBindingsString)
```

Реализация для этой записи пока не установлена.

<a id="sym-845759"></a>

## FAvaSequenceImporter::ProcessImportedBindings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceImporter.h, строка 49 · prototype

```
void FAvaSequenceImporter::ProcessImportedBindings(const TArray<UAvaSequenceCopyableBinding * > & InImportedBindings,const TMap<FName,AActor * > & InPastedActors)
```

Реализация для этой записи пока не установлена.

<a id="sym-845760"></a>

## FAvaSequenceImporter::BindPossessable

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceImporter.h, строка 52 · prototype

```
FMovieSceneBinding FAvaSequenceImporter::BindPossessable(const FImportContext & InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-845761"></a>

## FAvaSequenceImporter::BindSpawnable

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceImporter.h, строка 54 · prototype

```
FMovieSceneBinding FAvaSequenceImporter::BindSpawnable(const FImportContext & InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-845762"></a>

## FAvaSequenceImporter::AddObjectsToBinding

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Clipboard/AvaSequenceImporter.h, строка 56 · prototype

```
void FAvaSequenceImporter::AddObjectsToBinding(const TSharedRef<ISequencer> & InSequencer,const TArray<UObject * > & InObjectsToAdd,const FMovieSceneBindingProxy & InObjectBinding,UObject * InResolutionContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-845763"></a>

## FAvaSequencerAction::GetSequencerSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Commands/AvaSequencerAction.cpp, строка 7 · function

```
TSharedPtr<UE::Sequencer::FSequencerSelection> FAvaSequencerAction::GetSequencerSelection() const
```

AST · строки 7–23

```
9 Объявляет — using namespace UE::Sequencer;
11 Объявляет — TSharedPtr<ISequencer> Sequencer = Owner.GetSequencerPtr();
12 Если (!Sequencer.IsValid())
14   Возвращает nullptr
17 Если (TSharedPtr<FSequencerEditorViewModel> EditorViewModel = Sequencer->GetViewModel())
19   Возвращает EditorViewModel->GetSelection()
22 Возвращает nullptr
```

<a id="sym-845764"></a>

## FAvaSequencerAction::FAvaSequencerAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Commands/AvaSequencerAction.h, строка 18 · function

```
FAvaSequencerAction::FAvaSequencerAction(FAvaSequencer & InOwner)
```

AST · строки 18–21

```
19 Инициализирует — : Owner(InOwner)
20 Пустое тело функции.
```

<a id="sym-845765"></a>

## FAvaSequencerAction::~FAvaSequencerAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Commands/AvaSequencerAction.h, строка 23 · prototype

```
FAvaSequencerAction::~FAvaSequencerAction()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-845766"></a>

## FAvaSequencerAction::MapAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Commands/AvaSequencerAction.h, строка 25 · prototype

```
void FAvaSequencerAction::MapAction(const TSharedRef<FUICommandList> & InCommandList)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-845767"></a>

## FAvaSequencerAction::OnSequencerCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Commands/AvaSequencerAction.h, строка 27 · function

```
void FAvaSequencerAction::OnSequencerCreated()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-845768"></a>

## FAvaSequencerAction::OnSequencerClosed

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Commands/AvaSequencerAction.h, строка 29 · function

```
void FAvaSequencerAction::OnSequencerClosed()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-845769"></a>

## FAvaSequencerAction::GetSequencerSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Commands/AvaSequencerAction.h, строка 33 · prototype

```
TSharedPtr<UE::Sequencer::FSequencerSelection> FAvaSequencerAction::GetSequencerSelection() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845763)

Комментарий исходника

```
Utility function to directly retrieve the Sequencer Selection from the Owner Ava Sequencer
```

<a id="sym-845770"></a>

## FAvaSequencerCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Commands/AvaSequencerCommands.cpp, строка 7 · function

```
void FAvaSequencerCommands::RegisterCommands()
```

AST · строки 7–74

```
9 Вызывает UI_COMMAND(AddNew , "Add New" , "Adds a new embedded Sequence to the level" , EUserInterfaceActionType::Button , FInputChord())
15 Вызывает UI_COMMAND(PlaySelected , "Play" , "Plays all selected Sequences" , EUserInterfaceActionType::Button , FInputChord())
21 Вызывает UI_COMMAND(ContinueSelected , "Continue" , "Continues all selected Sequences" , EUserInterfaceActionType::Button , FInputChord())
27 Вызывает UI_COMMAND(StopSelected , "Stop" , "Stops all selected Sequences" , EUserInterfaceActionType::Button , FInputChord())
33 Вызывает UI_COMMAND(ApplyCurrentState , "Apply Current State" , "Applies the current state of the sequence to the world by resetting the pre-animated state of the sequence." , EUserInterfaceActionType::Button , FInputChord())
39 Вызывает UI_COMMAND(FixBindingPaths , "Fix Binding Paths" , "Fixes the base path of the bindings, that typically breaks when duplicating or renaming an asset" , EUserInterfaceActionType::Button , FInputChord())
45 Вызывает UI_COMMAND(FixInvalidBindings , "Fix Invalid Bindings" , "Attempts to fix the invalid bindings in the current viewed sequence" , EUserInterfaceActionType::Button , FInputChord())
51 Вызывает UI_COMMAND(FixBindingHierarchy , "Fix Binding Hierarchy" , "Attempts to fix bindings with an invalid parent to the correct parent" , EUserInterfaceActionType::Button , FInputChord())
57 Вызывает UI_COMMAND(ExportSequence , "Export" , "Exports the Sequence into its own Asset" , EUserInterfaceActionType::Button , FInputChord())
63 Вызывает UI_COMMAND(SpawnSequencePlayer , "Spawn Sequence Player" , "Spawns a Sequence Player for the selected Sequence" , EUserInterfaceActionType::Button , FInputChord())
69 Вызывает UI_COMMAND(OpenStaggerTool , "Stagger Tool..." , "Staggers the selected layer bars" , EUserInterfaceActionType::Button , FInputChord())
```

<a id="sym-845771"></a>

## FAvaSequencerCommands::FAvaSequencerCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Commands/AvaSequencerCommands.h, строка 11 · function

```
FAvaSequencerCommands::FAvaSequencerCommands()
```

AST · строки 11–17

```
12 Инициализирует — : TCommands<FAvaSequencerCommands>(TEXT("AvaSequencerCommands") , NSLOCTEXT("MotionDesignSequencerCommands", "MotionDesignSequencerCommands", "Motion Design Sequencer Commands") , NAME_None , FAppStyle::GetAppStyleSetName())
16 Пустое тело функции.
```

<a id="sym-845772"></a>

## FAvaSequencerCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Commands/AvaSequencerCommands.h, строка 19 · prototype

```
void FAvaSequencerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0846.md#sym-845770)

<a id="sym-845773"></a>

## FAvaDisplayRateCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaDisplayRateCustomization.cpp, строка 7 · function

```
void FAvaDisplayRateCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 7–19

```
10 Операция — InHeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SAvaDisplayRate, InPropertyHandle) ]
```

<a id="sym-845774"></a>

## FAvaDisplayRateCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaDisplayRateCustomization.h, строка 10 · prototype

```
void FAvaDisplayRateCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0846.md#sym-845773)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-845775"></a>

## FAvaDisplayRateCustomization::CustomizeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaDisplayRateCustomization.h, строка 11 · function

```
void FAvaDisplayRateCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-845776"></a>

## FAvaMarkSettingCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaMarkSettingCustomization.cpp, строка 8 · function

```
void FAvaMarkSettingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 8–32

```
10 Объявляет — TSharedPtr<IPropertyHandle> LabelProperty = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaMarkSetting, Label));
11 Если (!ensure(LabelProperty.IsValid()))
13   Завершает вызов без значения
16 Операция — InHeaderRow .WholeRowContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .MaxWidth(125.f) [ LabelProperty->CreatePropertyValueWidget(/*bDisplayDefaultPropertyButtons*/false) ] + SHorizontalBox::Slot() .AutoWidth() [ InPropertyHandle->CreateDefaultPropertyButtonWidgets() ] ]
```

<a id="sym-845777"></a>

## FAvaMarkSettingCustomization::CustomizeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaMarkSettingCustomization.cpp, строка 34 · function

```
void FAvaMarkSettingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 34–43

```
36 Объявляет — TSharedPtr<IPropertyHandle> FrameNumberProperty = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaMarkSetting, FrameNumber));
37 Если (ensure(FrameNumberProperty.IsValid()))
39   Вызывает InChildBuilder.AddProperty(FrameNumberProperty.ToSharedRef())
42 Вызывает CustomizeMark(InPropertyHandle, InChildBuilder)
```

<a id="sym-845778"></a>

## FAvaMarkSettingCustomization::CustomizeMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaMarkSettingCustomization.cpp, строка 45 · function

```
void FAvaMarkSettingCustomization::CustomizeMark(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder)
```

AST · строки 45–72

```
47 Объявляет — TSharedPtr<IPropertyHandle> MarkProperty = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaMarkSetting, Mark));
48 Если (!ensure(MarkProperty.IsValid()))
50   Завершает вызов без значения
54 Если (TSharedPtr<IPropertyHandle> LabelProperty = MarkProperty->GetChildHandle(FAvaMark::GetLabelPropertyName()))
56   Вызывает LabelProperty->MarkHiddenByCustomization()
59 Объявляет — uint32 NumChildren = 0;
60 Вызывает MarkProperty->GetNumChildren(NumChildren)
62 Цикл — for (uint32 Index = 0; Index < NumChildren; ++Index)
64   Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = MarkProperty->GetChildHandle(Index);
67   Если (ChildProperty.IsValid() && !ChildProperty->IsCustomized())
69     Вызывает InChildBuilder.AddProperty(ChildProperty.ToSharedRef())
```

<a id="sym-845779"></a>

## FAvaMarkSettingCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaMarkSettingCustomization.h, строка 10 · prototype

```
void FAvaMarkSettingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0846.md#sym-845776)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-845780"></a>

## FAvaMarkSettingCustomization::CustomizeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaMarkSettingCustomization.h, строка 11 · prototype

```
void FAvaMarkSettingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0846.md#sym-845777)

<a id="sym-845781"></a>

## FAvaMarkSettingCustomization::CustomizeMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaMarkSettingCustomization.h, строка 14 · prototype

```
void FAvaMarkSettingCustomization::CustomizeMark(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder)
```

[Разбор связанной реализации](symbols-0846.md#sym-845778)

<a id="sym-845782"></a>

## FAvaSequenceCustomization::FAvaSequenceCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceCustomization.cpp, строка 20 · function

```
FAvaSequenceCustomization::FAvaSequenceCustomization()
```

Передаёт управление CreateChildrenCustomizations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает CreateChildrenCustomizations()
```

<a id="sym-845783"></a>

## FAvaSequenceCustomization::RegisterSequencerCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceCustomization.cpp, строка 25 · function

```
void FAvaSequenceCustomization::RegisterSequencerCustomization(FSequencerCustomizationBuilder & InBuilder)
```

AST · строки 25–55

```
27 Записывает в SequencerWeak значение InBuilder.GetSequencer().AsShared()
28 Записывает в SequenceWeak значение Cast<UAvaSequence>(&InBuilder.GetFocusedSequence())
32 Перебор — for (const TUniquePtr<ISequencerCustomization>& Customization : ChildrenCustomizations)
34   Если (Customization.IsValid())
36     Вызывает Customization->RegisterSequencerCustomization(InBuilder)
40 Объявляет — FSequencerCustomizationInfo CustomizationInfo;
41 Вызывает CustomizationInfo.OnReceivedDragOver.BindRaw(this, &FAvaSequenceCustomization::OnSequencerReceiveDragOver)
42 Вызывает CustomizationInfo.OnReceivedDrop.BindRaw(this, &FAvaSequenceCustomization::OnSequencerReceiveDrop)
46 Объявляет — TSharedRef<FExtender> ToolbarExtender = MakeShared<FExtender>();
48 Вызывает ToolbarExtender->AddToolBarExtension("CurveEditor", EExtensionHook::After, nullptr , FToolBarExtensionDelegate::CreateRaw(this, &FAvaSequenceCustomization::ExtendSequencerToolbar))
51 Записывает в CustomizationInfo.ToolbarExtender значение ToolbarExtender
54 Вызывает InBuilder.AddCustomization(CustomizationInfo)
```

<a id="sym-845784"></a>

## FAvaSequenceCustomization::UnregisterSequencerCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceCustomization.cpp, строка 57 · function

```
void FAvaSequenceCustomization::UnregisterSequencerCustomization()
```

AST · строки 57–66

```
59 Перебор — for (const TUniquePtr<ISequencerCustomization>& Customization : ChildrenCustomizations)
61   Если (Customization.IsValid())
63     Вызывает Customization->UnregisterSequencerCustomization()
```

<a id="sym-845785"></a>

## FAvaSequenceCustomization::CreateChildrenCustomizations

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceCustomization.cpp, строка 68 · function

```
void FAvaSequenceCustomization::CreateChildrenCustomizations()
```

AST · строки 68–85

```
70 Если (!ensureAlways(FAvaSequencerUtils::IsSequencerModuleLoaded()))
72   Завершает вызов без значения
75 Объявляет — ISequencerModule& SequencerModule = FAvaSequencerUtils::GetSequencerModule();
77 Объявляет — TSharedPtr<FSequencerCustomizationManager> CustomizationManager = SequencerModule.GetSequencerCustomizationManager();
78 Если (!CustomizationManager.IsValid())
80   Завершает вызов без значения
84 Вызывает CustomizationManager->GetSequencerCustomizations(GetMutableDefault<ULevelSequence>(), ChildrenCustomizations)
```

<a id="sym-845786"></a>

## FAvaSequenceCustomization::ExtendSequencerToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceCustomization.cpp, строка 87 · function

```
void FAvaSequenceCustomization::ExtendSequencerToolbar(FToolBarBuilder & InToolbarBuilder)
```

AST · строки 87–100

```
89 Объявляет — const FName SequencerToolbarStyleName = "SequencerToolbar";
91 Вызывает InToolbarBuilder.BeginStyleOverride(SequencerToolbarStyleName)
93 Вызывает InToolbarBuilder.AddComboButton(FUIAction() , FOnGetContent::CreateRaw(this, &FAvaSequenceCustomization::MakePlaybackMenu) , LOCTEXT("AvaSequenceOptionsLabel", "Motion Design Sequence Options") , LOCTEXT("AvaSequenceOptionsToolTip", "Motion Design Sequence Options") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Settings"))
99 Вызывает InToolbarBuilder.EndStyleOverride()
```

<a id="sym-845787"></a>

## FAvaSequenceCustomization::MakePlaybackMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceCustomization.cpp, строка 102 · function

```
TSharedRef<SWidget> FAvaSequenceCustomization::MakePlaybackMenu() const
```

AST · строки 102–135

```
104 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerWeak.Pin();
105 Если (!Sequencer.IsValid())
107   Возвращает SNullWidget::NullWidget
110 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
111 Если (!ToolMenus)
113   Возвращает SNullWidget::NullWidget
116 Объявляет — constexpr const TCHAR* MenuName = TEXT("AvaPlaybackMenu");
118 Если (!ToolMenus->IsMenuRegistered(MenuName))
120   Объявляет — UToolMenu* const ToolMenu = ToolMenus->RegisterMenu(MenuName, NAME_None, EMultiBoxType::Menu);
122   Объявляет — const FAvaSequencerCommands& AvaSequencerCommands = FAvaSequencerCommands::Get();
124   Объявляет — FToolMenuSection& SequencerSection = ToolMenu->FindOrAddSection(TEXT("AvaSequencerActions"), LOCTEXT("AvaSequencerActions", "Sequence"));
125   Вызывает SequencerSection.AddMenuEntry(AvaSequencerCommands.ApplyCurrentState)
126   Вызывает SequencerSection.AddMenuEntry(AvaSequencerCommands.OpenStaggerTool)
128   Объявляет — FToolMenuSection& BindingSection = ToolMenu->FindOrAddSection(TEXT("AvaBindingActions"), LOCTEXT("AvaBindingActions", "Binding"));
129   Вызывает BindingSection.AddMenuEntry(AvaSequencerCommands.FixBindingPaths)
130   Вызывает BindingSection.AddMenuEntry(AvaSequencerCommands.FixInvalidBindings)
131   Вызывает BindingSection.AddMenuEntry(AvaSequencerCommands.FixBindingHierarchy)
134 Возвращает ToolMenus->GenerateWidget(MenuName, FToolMenuContext(Sequencer->GetCommandBindings()))
```

<a id="sym-845788"></a>

## FAvaSequenceCustomization::OnSequencerReceiveDragOver

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceCustomization.cpp, строка 137 · function

```
bool FAvaSequenceCustomization::OnSequencerReceiveDragOver(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent,FReply & OutReply) const
```

AST · строки 137–149

```
141 Если (InDragDropEvent.GetOperationAs<FAvaOutlinerItemDragDropOp>())
143   Записывает в OutReply значение FReply::Handled()
144   Возвращает true
147 Записывает в OutReply значение FReply::Unhandled()
148 Возвращает false
```

<a id="sym-845789"></a>

## FAvaSequenceCustomization::OnSequencerReceiveDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceCustomization.cpp, строка 151 · function

```
bool FAvaSequenceCustomization::OnSequencerReceiveDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent,FReply & OutReply) const
```

AST · строки 151–191

```
155 Записывает в OutReply значение FReply::Unhandled()
157 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerWeak.Pin();
158 Если (!Sequencer.IsValid() || !SequenceWeak.IsValid())
160   Возвращает false
163 Если (TSharedPtr<FAvaOutlinerItemDragDropOp> ItemDragDropOp = InDragDropEvent.GetOperationAs<FAvaOutlinerItemDragDropOp>())
166   Объявляет — TArray<TWeakObjectPtr<AActor>> ActorsToAdd;
167   Вызывает ActorsToAdd.Reserve(ItemDragDropOp->GetItems().Num())
169   Перебор — for (const FAvaOutlinerItemPtr& Item : ItemDragDropOp->GetItems())
171     Если (TSharedPtr<FAvaOutlinerActor> ActorItem = UE::AvaCore::CastSharedPtr<FAvaOutlinerActor>(Item))
173       Если (AActor* const Actor = ActorItem->GetActor())
175         Вызывает ActorsToAdd.Add(Actor)
180   Объявляет — constexpr bool bSelectActors = false;
181   Объявляет — TArray<FGuid> PossessableGuids = Sequencer->AddActors(ActorsToAdd, bSelectActors);
183   Если (!PossessableGuids.IsEmpty())
185     Записывает в OutReply значение FReply::Handled()
188   Возвращает true
190 Возвращает false
```

<a id="sym-845790"></a>

## FAvaSequenceCustomization::FAvaSequenceCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceCustomization.h, строка 23 · prototype

```
FAvaSequenceCustomization::FAvaSequenceCustomization()
```

[Разбор связанной реализации](symbols-0846.md#sym-845782)

<a id="sym-845791"></a>

## FAvaSequenceCustomization::RegisterSequencerCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceCustomization.h, строка 27 · prototype

```
void FAvaSequenceCustomization::RegisterSequencerCustomization(FSequencerCustomizationBuilder & InBuilder)
```

[Разбор связанной реализации](symbols-0846.md#sym-845783)

Комментарий исходника

```
~ Begin ISequencerCustomization
```

<a id="sym-845792"></a>

## FAvaSequenceCustomization::UnregisterSequencerCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceCustomization.h, строка 28 · prototype

```
void FAvaSequenceCustomization::UnregisterSequencerCustomization()
```

[Разбор связанной реализации](symbols-0846.md#sym-845784)

<a id="sym-845793"></a>

## FAvaSequenceCustomization::CreateChildrenCustomizations

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceCustomization.h, строка 32 · prototype

```
void FAvaSequenceCustomization::CreateChildrenCustomizations()
```

[Разбор связанной реализации](symbols-0846.md#sym-845785)

<a id="sym-845794"></a>

## FAvaSequenceCustomization::ExtendSequencerToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceCustomization.h, строка 34 · prototype

```
void FAvaSequenceCustomization::ExtendSequencerToolbar(FToolBarBuilder & InToolbarBuilder)
```

[Разбор связанной реализации](symbols-0846.md#sym-845786)

<a id="sym-845795"></a>

## FAvaSequenceCustomization::MakePlaybackMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceCustomization.h, строка 36 · prototype

```
TSharedRef<SWidget> FAvaSequenceCustomization::MakePlaybackMenu() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845787)

<a id="sym-845796"></a>

## FAvaSequenceCustomization::OnSequencerReceiveDragOver

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceCustomization.h, строка 38 · prototype

```
bool FAvaSequenceCustomization::OnSequencerReceiveDragOver(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent,FReply & OutReply) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845788)

<a id="sym-845797"></a>

## FAvaSequenceCustomization::OnSequencerReceiveDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceCustomization.h, строка 40 · prototype

```
bool FAvaSequenceCustomization::OnSequencerReceiveDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent,FReply & OutReply) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845789)

<a id="sym-845798"></a>

## FAvaSequenceNameCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceNameCustomization.cpp, строка 7 · function

```
void FAvaSequenceNameCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 7–32

```
9 Операция — InHeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .FillWidth(1.f) [ SNew(SAvaSequencePicker, InPropertyHandle) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ InPropertyHandle->CreateDefaultPropertyButtonWidgets() ] ]
```

<a id="sym-845799"></a>

## FAvaSequenceNameCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceNameCustomization.h, строка 11 · prototype

```
void FAvaSequenceNameCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0846.md#sym-845798)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-845800"></a>

## FAvaSequenceNameCustomization::CustomizeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceNameCustomization.h, строка 12 · function

```
void FAvaSequenceNameCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-845801"></a>

## FAvaSequenceTimeCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceTimeCustomization.cpp, строка 9 · function

```
void FAvaSequenceTimeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 9–96

```
11 Объявляет — auto CreatePropertySlotWidget = [InPropertyHandle](FName InPropertyName)->TSharedRef<SWidget> { TSharedPtr<IPropertyHandle> ChildPropertyHandle = InPropertyHandle->GetChildHandle(InPropertyName); TSharedRef<SWidget> PropertyValueWidget = ChildPropertyHandle->CreatePropertyValueWidget(); PropertyValueWidget->SetVisibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda( [ChildPropertyHandle] { return ChildPropertyHandle->IsEditable() ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed; }))); return PropertyValueWidget; };
29 Объявляет — constexpr bool bDisplayDefaultPropertyButtons = false;
31 Объявляет — TSharedPtr<IPropertyHandle> TimeTypeHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaSequenceTime, TimeType));
32 Объявляет — TSharedPtr<IPropertyHandle> HasTimeHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaSequenceTime, bHasTimeConstraint));
34 Операция — InHeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ HasTimeHandle->CreatePropertyValueWidget(bDisplayDefaultPropertyButtons) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .FillWidth(1.f) [ TimeTypeHandle->CreatePropertyValueWidget(bDisplayDefaultPropertyButtons) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ InPropertyHandle->CreateDefaultPropertyButtonWidgets() ] ] + SVerticalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .AutoHeight() [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ CreatePropertySlotWidget(GET_MEMBER_NAME_CHECKED(FAvaSequenceTime, Frame)) ] + SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ CreatePropertySlotWidget(GET_MEMBER_NAME_CHECKED(FAvaSequenceTime, Seconds)) ] + SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ CreatePropertySlotWidget(GET_MEMBER_NAME_CHECKED(FAvaSequenceTime, MarkLabel)) ] ] ]
```

<a id="sym-845802"></a>

## FAvaSequenceTimeCustomization::CustomizeHeader::__anon28e265fe0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceTimeCustomization.cpp, строка 13 · function

```
TSharedRef<SWidget> FAvaSequenceTimeCustomization::CustomizeHeader::__anon28e265fe0102(FName InPropertyName)
```

Лямбда AST · строки 13–27

```
12 Захват лямбды — [InPropertyHandle]
14 Объявляет — TSharedPtr<IPropertyHandle> ChildPropertyHandle = InPropertyHandle->GetChildHandle(InPropertyName);
16 Объявляет — TSharedRef<SWidget> PropertyValueWidget = ChildPropertyHandle->CreatePropertyValueWidget();
18 Вызывает PropertyValueWidget->SetVisibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda( [ChildPropertyHandle] { return ChildPropertyHandle->IsEditable() ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed; })))
26 Возвращает PropertyValueWidget
```

<a id="sym-845803"></a>

## FAvaSequenceTimeCustomization::CustomizeHeader::__anon28e265fe0102::__anon28e265fe0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceTimeCustomization.cpp, строка 20 · function

```
FAvaSequenceTimeCustomization::CustomizeHeader::__anon28e265fe0102::__anon28e265fe0202
```

Лямбда AST · строки 20–24

```
19 Захват лямбды — [ChildPropertyHandle]
21 Возвращает ChildPropertyHandle->IsEditable() ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-845804"></a>

## FAvaSequenceTimeCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceTimeCustomization.h, строка 10 · prototype

```
void FAvaSequenceTimeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0846.md#sym-845801)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-845805"></a>

## FAvaSequenceTimeCustomization::CustomizeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/AvaSequenceTimeCustomization.h, строка 11 · function

```
void FAvaSequenceTimeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-845806"></a>

## SAvaDisplayRate::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaDisplayRate.cpp, строка 15 · function

```
void SAvaDisplayRate::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 15–37

```
17 Записывает в PropertyHandleWeak значение InPropertyHandle
19 Операция — ChildSlot .VAlign(VAlign_Fill) [ SNew(SComboButton) .ContentPadding(FMargin(2.f, 1.0f)) .VAlign(VAlign_Fill) .OnGetMenuContent(this, &SAvaDisplayRate::CreateDisplayRateOptions) .ButtonContent() [ SNew(STextBlock) .Text(this, &SAvaDisplayRate::GetDisplayRateText) ] ]
33 Если (FAvaSequencerDisplayRate* const DisplayRate = GetDisplayRate(InPropertyHandle))
35   Записывает в DisplayRateText значение DisplayRate->FrameRate.ToPrettyText()
```

<a id="sym-845807"></a>

## SAvaDisplayRate::CreateDisplayRateOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaDisplayRate.cpp, строка 39 · function

```
TSharedRef<SWidget> SAvaDisplayRate::CreateDisplayRateOptions()
```

AST · строки 39–62

```
41 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
43 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("DisplayRates", "Display Rates"))
45 Объявляет — TConstArrayView<FCommonFrameRateInfo> CommonFrameRates = FCommonFrameRates::GetAll();
48 Объявляет — TArray<FCommonFrameRateInfo> FrameRates(CommonFrameRates.GetData(), CommonFrameRates.Num());
49 Вызывает FrameRates.Sort([](const FCommonFrameRateInfo& A, const FCommonFrameRateInfo& B) { return A.FrameRate.AsDecimal() < B.FrameRate.AsDecimal(); })
54 Перебор — for (const FCommonFrameRateInfo& Info : FrameRates)
56   Вызывает AddMenuEntry(MenuBuilder, Info)
59 Вызывает MenuBuilder.EndSection()
61 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-845808"></a>

## SAvaDisplayRate::CreateDisplayRateOptions::__anonc7e73f180102

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaDisplayRate.cpp, строка 50 · function

```
SAvaDisplayRate::CreateDisplayRateOptions::__anonc7e73f180102(const FCommonFrameRateInfo& A, const FCommonFrameRateInfo& B)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — []
51 Возвращает A.FrameRate.AsDecimal() < B.FrameRate.AsDecimal()
```

<a id="sym-845809"></a>

## SAvaDisplayRate::GetDisplayRateText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaDisplayRate.cpp, строка 64 · function

```
FText SAvaDisplayRate::GetDisplayRateText() const
```

AST · строки 64–67

```
66 Возвращает DisplayRateText
```

<a id="sym-845810"></a>

## SAvaDisplayRate::SetDisplayRate

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaDisplayRate.cpp, строка 69 · function

```
void SAvaDisplayRate::SetDisplayRate(FFrameRate InFrameRate)
```

AST · строки 69–87

```
71 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWeak.Pin();
73 Если (FAvaSequencerDisplayRate* const DisplayRate = GetDisplayRate(PropertyHandle))
76   Объявляет — const FStructProperty* const StructProperty = CastField<const FStructProperty>(PropertyHandle->GetProperty());
78   Объявляет — FAvaSequencerDisplayRate NewDisplayRate;
79   Записывает в NewDisplayRate.FrameRate значение InFrameRate
81   Объявляет — FString TextValue;
82   Вызывает StructProperty->Struct->ExportText(TextValue, &NewDisplayRate, DisplayRate, nullptr, EPropertyPortFlags::PPF_None, nullptr)
83   Вызывает ensure(PropertyHandle->SetValueFromFormattedString(TextValue, EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success)
85   Записывает в DisplayRateText значение NewDisplayRate.FrameRate.ToPrettyText()
```

<a id="sym-845811"></a>

## SAvaDisplayRate::IsSameDisplayRate

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaDisplayRate.cpp, строка 89 · function

```
bool SAvaDisplayRate::IsSameDisplayRate(FFrameRate InFrameRate) const
```

AST · строки 89–96

```
91 Если (FAvaSequencerDisplayRate* const DisplayRate = GetDisplayRate(PropertyHandleWeak.Pin()))
93   Возвращает DisplayRate->FrameRate == InFrameRate
95 Возвращает false
```

<a id="sym-845812"></a>

## SAvaDisplayRate::GetDisplayRate

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaDisplayRate.cpp, строка 98 · function

```
FAvaSequencerDisplayRate * SAvaDisplayRate::GetDisplayRate(const TSharedPtr<IPropertyHandle> & PropertyHandle) const
```

AST · строки 98–120

```
100 Если (!PropertyHandle.IsValid())
102   Возвращает nullptr
105 Объявляет — const FStructProperty* const StructProperty = CastField<const FStructProperty>(PropertyHandle->GetProperty());
106 Если (!StructProperty || StructProperty->Struct != FAvaSequencerDisplayRate::StaticStruct())
108   Возвращает nullptr
111 Объявляет — void* StructData = nullptr;
113 Если (PropertyHandle->GetValueData(StructData) != FPropertyAccess::Success)
115   Возвращает nullptr
118 Вызывает check(StructData)
119 Возвращает static_cast<FAvaSequencerDisplayRate*>(StructData)
```

<a id="sym-845813"></a>

## SAvaDisplayRate::AddMenuEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaDisplayRate.cpp, строка 122 · function

```
void SAvaDisplayRate::AddMenuEntry(FMenuBuilder & MenuBuilder,const FCommonFrameRateInfo & Info)
```

AST · строки 122–130

```
124 Вызывает MenuBuilder.AddMenuEntry(Info.DisplayName, Info.Description, FSlateIcon() , FUIAction(FExecuteAction::CreateSP(this, &SAvaDisplayRate::SetDisplayRate, Info.FrameRate) , FCanExecuteAction::CreateLambda([]{ return true; }) , FIsActionChecked::CreateSP(this, &SAvaDisplayRate::IsSameDisplayRate, Info.FrameRate)) , NAME_None , EUserInterfaceActionType::RadioButton)
```

<a id="sym-845814"></a>

## SAvaDisplayRate::AddMenuEntry::__anonc7e73f180202

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaDisplayRate.cpp, строка 126 · function

```
SAvaDisplayRate::AddMenuEntry::__anonc7e73f180202
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — []
126 Возвращает true
```

<a id="sym-845815"></a>

## SAvaDisplayRate::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaDisplayRate.h, строка 17 · function

```
SAvaDisplayRate::SLATE_BEGIN_ARGS(SAvaDisplayRate)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-845816"></a>

## SAvaDisplayRate::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaDisplayRate.h, строка 18 · prototype

```
SAvaDisplayRate::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-845817"></a>

## SAvaDisplayRate::CreateDisplayRateOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaDisplayRate.h, строка 22 · prototype

```
TSharedRef<SWidget> SAvaDisplayRate::CreateDisplayRateOptions()
```

[Разбор связанной реализации](symbols-0846.md#sym-845807)

<a id="sym-845818"></a>

## SAvaDisplayRate::GetDisplayRateText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaDisplayRate.h, строка 24 · prototype

```
FText SAvaDisplayRate::GetDisplayRateText() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845809)

<a id="sym-845819"></a>

## SAvaDisplayRate::SetDisplayRate

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaDisplayRate.h, строка 26 · prototype

```
void SAvaDisplayRate::SetDisplayRate(FFrameRate InFrameRate)
```

[Разбор связанной реализации](symbols-0846.md#sym-845810)

<a id="sym-845820"></a>

## SAvaDisplayRate::IsSameDisplayRate

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaDisplayRate.h, строка 28 · prototype

```
bool SAvaDisplayRate::IsSameDisplayRate(FFrameRate InFrameRate) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845811)

<a id="sym-845821"></a>

## SAvaDisplayRate::GetDisplayRate

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaDisplayRate.h, строка 31 · prototype

```
FAvaSequencerDisplayRate * SAvaDisplayRate::GetDisplayRate(const TSharedPtr<IPropertyHandle> & PropertyHandle) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845812)

<a id="sym-845822"></a>

## SAvaDisplayRate::AddMenuEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaDisplayRate.h, строка 33 · prototype

```
void SAvaDisplayRate::AddMenuEntry(FMenuBuilder & MenuBuilder,const FCommonFrameRateInfo & Info)
```

[Разбор связанной реализации](symbols-0846.md#sym-845813)

<a id="sym-845823"></a>

## SAvaSequencePicker::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaSequencePicker.cpp, строка 14 · function

```
void SAvaSequencePicker::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InSequenceNameHandle)
```

AST · строки 14–59

```
16 Записывает в NameHandle значение InSequenceNameHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaSequenceName, Name))
20 Объявляет — TArray<UObject*> OuterObjects;
21 Вызывает InSequenceNameHandle->GetOuterObjects(OuterObjects)
23 Перебор — for (UObject* OuterObject : OuterObjects)
25   Если (ULevel* Level = OuterObject->GetTypedOuter<ULevel>())
27     Записывает в LevelWeak значение Level
28     Выходит из ближайшего цикла или switch — break;
34 Объявляет — TSharedRef<SWidget> Widget = SNew(SEditableTextBox) .Text(this, &SAvaSequencePicker::GetSequenceName) .OnTextCommitted(this, &SAvaSequencePicker::OnSequenceNameCommitted) .Font(IDetailLayoutBuilder::GetDetailFont());
40 Если (LevelWeak.IsValid())
42   Вызывает RefreshOptions()
44   Записывает в Widget значение SAssignNew(ComboBox, SComboBox<TSharedPtr<FAvaSequencePickerOption>>) .OptionsSource(&Options) .InitiallySelectedItem(SelectedOption) .OnGenerateWidget(this, &SAvaSequencePicker::GenerateOptionWidget) .OnComboBoxOpening(this, &SAvaSequencePicker::RefreshOptions) .OnSelectionChanged(this, &SAvaSequencePicker::OnOptionSelectionChanged) [ Widget ]
55 Операция — ChildSlot [ Widget ]
```

<a id="sym-845824"></a>

## SAvaSequencePicker::GetSequenceName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaSequencePicker.cpp, строка 61 · function

```
FText SAvaSequencePicker::GetSequenceName() const
```

AST · строки 61–77

```
63 Объявляет — FName CurrentSequenceName;
64 Объявляет — const FPropertyAccess::Result Result = NameHandle->GetValue(CurrentSequenceName);
66 Если (Result == FPropertyAccess::Fail)
68   Возвращает FText::GetEmpty()
71 Если (Result == FPropertyAccess::MultipleValues)
73   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
76 Возвращает FText::FromName(CurrentSequenceName)
```

<a id="sym-845825"></a>

## SAvaSequencePicker::SetSequenceName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaSequencePicker.cpp, строка 79 · function

```
void SAvaSequencePicker::SetSequenceName(FName InSequenceName)
```

AST · строки 79–97

```
81 Если (!NameHandle.IsValid())
83   Завершает вызов без значения
86 Объявляет — FName CurrentSequenceName;
87 Объявляет — bool bSucceeded = NameHandle->GetValue(CurrentSequenceName) == FPropertyAccess::Success;
91 Если (bSucceeded && CurrentSequenceName == InSequenceName)
93   Завершает вызов без значения
96 Вызывает NameHandle->SetValue(InSequenceName, EPropertyValueSetFlags::DefaultFlags)
```

<a id="sym-845826"></a>

## SAvaSequencePicker::OnSequenceNameCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaSequencePicker.cpp, строка 99 · function

```
void SAvaSequencePicker::OnSequenceNameCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 99–102

```
101 Вызывает SetSequenceName(*InText.ToString())
```

<a id="sym-845827"></a>

## SAvaSequencePicker::RefreshOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaSequencePicker.cpp, строка 104 · function

```
void SAvaSequencePicker::RefreshOptions()
```

AST · строки 104–173

```
106 Вызывает Options.Reset()
107 Вызывает SelectedOption.Reset()
109 Если (!NameHandle.IsValid())
111   Завершает вызов без значения
114 Объявляет — ULevel* Level = LevelWeak.Get();
115 Если (!Level)
117   Завершает вызов без значения
120 Объявляет — UAvaSequenceSubsystem* SequenceSubsystem = UAvaSequenceSubsystem::Get(Level);
121 Если (!SequenceSubsystem)
123   Завершает вызов без значения
126 Объявляет — IAvaSequenceProvider* SequenceProvider = SequenceSubsystem->FindSequenceProvider(Level);
127 Если (!SequenceProvider)
129   Завершает вызов без значения
132 Объявляет — FName CurrentSequenceName;
133 Вызывает NameHandle->GetValue(CurrentSequenceName)
135 Объявляет — TConstArrayView<UAvaSequence*> Sequences = SequenceProvider->GetSequences();
136 Вызывает Options.Reserve(Sequences.Num())
138 Объявляет — TSet<FName> ProcessedNames;
139 Вызывает ProcessedNames.Reserve(Sequences.Num())
141 Перебор — for (UAvaSequence* Sequence : Sequences)
143   Если (Sequence)
145     Объявляет — const FName SequenceName = Sequence->GetLabel();
148     Объявляет — bool bAlreadyInSet;
149     Вызывает ProcessedNames.Add(SequenceName, &bAlreadyInSet)
150     Если (bAlreadyInSet)
152       Переходит к следующей итерации — continue;
155     Объявляет — TSharedRef<FAvaSequencePickerOption> Item = MakeShared<FAvaSequencePickerOption>();
156     Записывает в Item->SequenceName значение Sequence->GetLabel()
159     Если (!SelectedOption.IsValid() && Item->SequenceName == CurrentSequenceName)
161       Записывает в SelectedOption значение Item
164     Вызывает Options.Emplace(MoveTemp(Item))
169 Если (ComboBox.IsValid())
171   Вызывает ComboBox->SetSelectedItem(SelectedOption)
```

<a id="sym-845828"></a>

## SAvaSequencePicker::OnOptionSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaSequencePicker.cpp, строка 175 · function

```
void SAvaSequencePicker::OnOptionSelectionChanged(TSharedPtr<FAvaSequencePickerOption> InSelectedOption,ESelectInfo::Type InSelectInfo)
```

AST · строки 175–182

```
177 Если (InSelectedOption.IsValid())
179   Записывает в SelectedOption значение InSelectedOption
180   Вызывает SetSequenceName(SelectedOption->SequenceName)
```

<a id="sym-845829"></a>

## SAvaSequencePicker::GenerateOptionWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaSequencePicker.cpp, строка 184 · function

```
TSharedRef<SWidget> SAvaSequencePicker::GenerateOptionWidget(TSharedPtr<FAvaSequencePickerOption> InOption)
```

AST · строки 184–189

```
186 Возвращает SNew(STextBlock) .Text(FText::FromName(InOption->SequenceName)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-845830"></a>

## SAvaSequencePicker::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaSequencePicker.h, строка 22 · function

```
SAvaSequencePicker::SLATE_BEGIN_ARGS(SAvaSequencePicker)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-845831"></a>

## SAvaSequencePicker::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaSequencePicker.h, строка 23 · prototype

```
SAvaSequencePicker::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-845832"></a>

## SAvaSequencePicker::GetSequenceName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaSequencePicker.h, строка 28 · prototype

```
FText SAvaSequencePicker::GetSequenceName() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845824)

<a id="sym-845833"></a>

## SAvaSequencePicker::SetSequenceName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaSequencePicker.h, строка 30 · prototype

```
void SAvaSequencePicker::SetSequenceName(FName InSequenceName)
```

[Разбор связанной реализации](symbols-0846.md#sym-845825)

<a id="sym-845834"></a>

## SAvaSequencePicker::OnSequenceNameCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaSequencePicker.h, строка 32 · prototype

```
void SAvaSequencePicker::OnSequenceNameCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0846.md#sym-845826)

<a id="sym-845835"></a>

## SAvaSequencePicker::RefreshOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaSequencePicker.h, строка 34 · prototype

```
void SAvaSequencePicker::RefreshOptions()
```

[Разбор связанной реализации](symbols-0846.md#sym-845827)

<a id="sym-845836"></a>

## SAvaSequencePicker::OnOptionSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaSequencePicker.h, строка 36 · prototype

```
void SAvaSequencePicker::OnOptionSelectionChanged(TSharedPtr<FAvaSequencePickerOption> InSelectedOption,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0846.md#sym-845828)

<a id="sym-845837"></a>

## SAvaSequencePicker::GenerateOptionWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Customization/Widgets/SAvaSequencePicker.h, строка 38 · prototype

```
TSharedRef<SWidget> SAvaSequencePicker::GenerateOptionWidget(TSharedPtr<FAvaSequencePickerOption> InOption)
```

[Разбор связанной реализации](symbols-0846.md#sym-845829)

<a id="sym-845838"></a>

## SAvaKeyFrameEdit::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/SAvaKeyFrameEdit.cpp, строка 14 · function

```
void SAvaKeyFrameEdit::Construct(const FArguments & InArgs,const TSharedRef<FAvaSequencer> & InAvaSequencer)
```

AST · строки 14–43

```
16 Записывает в AvaSequencerWeak значение InAvaSequencer
17 Записывает в KeyEditData значение InArgs._KeyEditData
19 Объявляет — const TSharedPtr<ISequencer> Sequencer = InAvaSequencer->GetSequencerPtr();
20 Если (!Sequencer.IsValid())
22   Завершает вызов без значения
25 Если (const TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = Sequencer->GetViewModel())
27   Записывает в SequencerSelectionWeak значение SequencerViewModel->GetSelection()
30 Объявляет — const TSharedPtr<FAvaSequencer> AvaSequencer = AvaSequencerWeak.Pin();
32 Операция — ChildSlot [ SNew(SScrollBox) + SScrollBox::Slot() .AutoSize() .HAlign(HAlign_Fill) [ SNew(SKeyEditInterface, Sequencer.ToSharedRef()) .EditData(KeyEditData) ] ]
```

<a id="sym-845839"></a>

## SAvaKeyFrameEdit::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/SAvaKeyFrameEdit.h, строка 19 · function

```
SAvaKeyFrameEdit::SLATE_BEGIN_ARGS(SAvaKeyFrameEdit)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-845840"></a>

## SAvaKeyFrameEdit::SLATE_ATTRIBUTE

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/SAvaKeyFrameEdit.h, строка 20 · prototype

```
SAvaKeyFrameEdit::SLATE_ATTRIBUTE(FKeyEditData,KeyEditData)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-845841"></a>

## SAvaMarkDetails::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/SAvaMarkDetails.cpp, строка 14 · function

```
void SAvaMarkDetails::Construct(const FArguments & InArgs,UAvaSequence * InSequence,const FMovieSceneMarkedFrame & InMarkedFrame)
```

AST · строки 14–38

```
16 Записывает в SequenceToModify значение InSequence
17 Вызывает check(IsValid(SequenceToModify))
19 Объявляет — FCustomDetailsViewArgs CustomDetailsViewArgs;
20 Записывает в CustomDetailsViewArgs.IndentAmount значение 0.f
21 Записывает в CustomDetailsViewArgs.bShowCategories значение true
22 Записывает в CustomDetailsViewArgs.bAllowGlobalExtensions значение true
23 Вызывает CustomDetailsViewArgs.CategoryAllowList.Allow(TEXT("Marks"))
24 Вызывает CustomDetailsViewArgs.ItemAllowList.Disallow(FCustomDetailsViewItemId::MakeCustomId(TEXT("Label")))
25 Вызывает CustomDetailsViewArgs.ExpansionState.Add(FCustomDetailsViewItemId::MakePropertyId<UAvaSequence>(TEXT("MotionDesign")), ECustomDetailsViewExpansion::SelfExpanded)
26 Вызывает CustomDetailsViewArgs.ExpansionState.Add(FCustomDetailsViewItemId::MakePropertyId<UAvaSequence>(TEXT("Marks")), ECustomDetailsViewExpansion::SelfExpanded)
28 Объявляет — TSharedRef<ICustomDetailsView> SettingsDetailsView = ICustomDetailsViewModule::Get().CreateCustomDetailsView(CustomDetailsViewArgs);
30 Объявляет — FAvaMark& AvaMark = SequenceToModify->FindOrAddMark(InMarkedFrame.Label);
31 Записывает в AvaMarkStruct значение MakeShared<FStructOnScope>(FAvaMark::StaticStruct(), (uint8*)&AvaMark)
32 Вызывает SettingsDetailsView->SetStruct(AvaMarkStruct)
34 Операция — ChildSlot [ SettingsDetailsView ]
```

<a id="sym-845842"></a>

## SAvaMarkDetails::NotifyPreChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/SAvaMarkDetails.cpp, строка 40 · function

```
void SAvaMarkDetails::NotifyPreChange(FProperty * InPropertyAboutToChange)
```

Передаёт управление SequenceToModify->Modify без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает SequenceToModify->Modify()
```

<a id="sym-845843"></a>

## SAvaMarkDetails::NotifyPreChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/SAvaMarkDetails.cpp, строка 45 · function

```
void SAvaMarkDetails::NotifyPreChange(FEditPropertyChain * InPropertyAboutToChange)
```

Передаёт управление SequenceToModify->Modify без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает SequenceToModify->Modify()
```

<a id="sym-845844"></a>

## SAvaMarkDetails::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/SAvaMarkDetails.h, строка 20 · function

```
SAvaMarkDetails::SLATE_BEGIN_ARGS(SAvaMarkDetails)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-845845"></a>

## SAvaMarkDetails::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/SAvaMarkDetails.h, строка 21 · prototype

```
SAvaMarkDetails::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-845846"></a>

## SAvaMarkDetails::NotifyPreChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/SAvaMarkDetails.h, строка 27 · prototype

```
void SAvaMarkDetails::NotifyPreChange(FProperty * InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0846.md#sym-845842)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-845847"></a>

## SAvaMarkDetails::NotifyPreChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/SAvaMarkDetails.h, строка 28 · prototype

```
void SAvaMarkDetails::NotifyPreChange(FEditPropertyChain * InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0846.md#sym-845843)

<a id="sym-845848"></a>

## FAvaSequencePlaybackDetails::FAvaSequencePlaybackDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequencePlaybackDetails.cpp, строка 13 · function

```
FAvaSequencePlaybackDetails::FAvaSequencePlaybackDetails(const TSharedRef<FAvaSequencer> & InAvaSequencer)
```

AST · строки 13–16

```
14 Инициализирует — : AvaSequencerWeak(InAvaSequencer)
15 Пустое тело функции.
```

<a id="sym-845849"></a>

## FAvaSequencePlaybackDetails::GetUniqueId

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequencePlaybackDetails.cpp, строка 18 · function

```
FName FAvaSequencePlaybackDetails::GetUniqueId() const
```

AST · строки 18–21

```
20 Возвращает UniqueId
```

<a id="sym-845850"></a>

## FAvaSequencePlaybackDetails::GetSectionId

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequencePlaybackDetails.cpp, строка 23 · function

```
FName FAvaSequencePlaybackDetails::GetSectionId() const
```

Возвращает результат TEXT с аргументами "Playback". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает TEXT("Playback")
```

<a id="sym-845851"></a>

## FAvaSequencePlaybackDetails::GetSectionDisplayText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequencePlaybackDetails.cpp, строка 28 · function

```
FText FAvaSequencePlaybackDetails::GetSectionDisplayText() const
```

Возвращает результат LOCTEXT с аргументами "PlaybackLabel", "Playback". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("PlaybackLabel", "Playback")
```

<a id="sym-845852"></a>

## FAvaSequencePlaybackDetails::ShouldShowSection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequencePlaybackDetails.cpp, строка 33 · function

```
bool FAvaSequencePlaybackDetails::ShouldShowSection() const
```

Возвращает результат AvaSequencerWeak.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает AvaSequencerWeak.IsValid()
```

<a id="sym-845853"></a>

## FAvaSequencePlaybackDetails::GetSortOrder

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequencePlaybackDetails.cpp, строка 38 · function

```
int32 FAvaSequencePlaybackDetails::GetSortOrder() const
```

AST · строки 38–41

```
40 Возвращает 2
```

<a id="sym-845854"></a>

## FAvaSequencePlaybackDetails::CreateContentWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequencePlaybackDetails.cpp, строка 43 · function

```
TSharedRef<SWidget> FAvaSequencePlaybackDetails::CreateContentWidget()
```

AST · строки 43–65

```
45 Объявляет — FCustomDetailsViewArgs CustomDetailsViewArgs;
46 Записывает в CustomDetailsViewArgs.IndentAmount значение 0.f
47 Записывает в CustomDetailsViewArgs.ValueColumnWidth значение 0.5f
48 Записывает в CustomDetailsViewArgs.bShowCategories значение true
49 Записывает в CustomDetailsViewArgs.bAllowGlobalExtensions значение true
50 Вызывает CustomDetailsViewArgs.CategoryAllowList.Allow(TEXT("Scheduled Playback"))
51 Вызывает CustomDetailsViewArgs.ExpansionState.Add(FCustomDetailsViewItemId::MakeCategoryId("Scheduled Playback"), ECustomDetailsViewExpansion::SelfExpanded)
53 Объявляет — const TSharedRef<ICustomDetailsView> PlaybackDetailsView = ICustomDetailsViewModule::Get().CreateCustomDetailsView(CustomDetailsViewArgs);
55 Если (const TSharedPtr<FAvaSequencer> AvaSequencer = AvaSequencerWeak.Pin())
57   Объявляет — IAvaSequencePlaybackObject* const PlaybackObject = AvaSequencer->GetProvider().GetPlaybackObject();
58   Если (ensureAlways(PlaybackObject))
60     Вызывает PlaybackDetailsView->SetObject(PlaybackObject->ToUObject())
64 Возвращает PlaybackDetailsView
```

<a id="sym-845855"></a>

## FAvaSequencePlaybackDetails::FAvaSequencePlaybackDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequencePlaybackDetails.h, строка 18 · prototype

```
FAvaSequencePlaybackDetails::FAvaSequencePlaybackDetails(const TSharedRef<FAvaSequencer> & InAvaSequencer)
```

[Разбор связанной реализации](symbols-0846.md#sym-845848)

<a id="sym-845856"></a>

## FAvaSequencePlaybackDetails::GetUniqueId

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequencePlaybackDetails.h, строка 21 · prototype

```
FName FAvaSequencePlaybackDetails::GetUniqueId() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845849)

Комментарий исходника

```
~ Begin ISidebarDrawerContent
```

<a id="sym-845857"></a>

## FAvaSequencePlaybackDetails::GetSectionId

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequencePlaybackDetails.h, строка 22 · prototype

```
FName FAvaSequencePlaybackDetails::GetSectionId() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845850)

<a id="sym-845858"></a>

## FAvaSequencePlaybackDetails::GetSectionDisplayText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequencePlaybackDetails.h, строка 23 · prototype

```
FText FAvaSequencePlaybackDetails::GetSectionDisplayText() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845851)

<a id="sym-845859"></a>

## FAvaSequencePlaybackDetails::ShouldShowSection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequencePlaybackDetails.h, строка 24 · prototype

```
bool FAvaSequencePlaybackDetails::ShouldShowSection() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845852)

<a id="sym-845860"></a>

## FAvaSequencePlaybackDetails::GetSectionFillHeight

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequencePlaybackDetails.h, строка 25 · function

```
TOptional<float> FAvaSequencePlaybackDetails::GetSectionFillHeight() const
```

AST · строки 25–25

```
25 Возвращает 1.f
```

<a id="sym-845861"></a>

## FAvaSequencePlaybackDetails::GetSortOrder

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequencePlaybackDetails.h, строка 26 · prototype

```
int32 FAvaSequencePlaybackDetails::GetSortOrder() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845853)

<a id="sym-845862"></a>

## FAvaSequencePlaybackDetails::CreateContentWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequencePlaybackDetails.h, строка 27 · prototype

```
TSharedRef<SWidget> FAvaSequencePlaybackDetails::CreateContentWidget()
```

[Разбор связанной реализации](symbols-0846.md#sym-845854)

<a id="sym-845863"></a>

## FAvaSequenceSettingsDetails::FAvaSequenceSettingsDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceSettingsDetails.cpp, строка 13 · function

```
FAvaSequenceSettingsDetails::FAvaSequenceSettingsDetails(const TSharedRef<FAvaSequencer> & InAvaSequencer)
```

AST · строки 13–16

```
14 Инициализирует — : AvaSequencerWeak(InAvaSequencer)
15 Пустое тело функции.
```

<a id="sym-845864"></a>

## FAvaSequenceSettingsDetails::GetUniqueId

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceSettingsDetails.cpp, строка 18 · function

```
FName FAvaSequenceSettingsDetails::GetUniqueId() const
```

AST · строки 18–21

```
20 Возвращает UniqueId
```

<a id="sym-845865"></a>

## FAvaSequenceSettingsDetails::GetSectionId

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceSettingsDetails.cpp, строка 23 · function

```
FName FAvaSequenceSettingsDetails::GetSectionId() const
```

Возвращает результат TEXT с аргументами "Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает TEXT("Settings")
```

<a id="sym-845866"></a>

## FAvaSequenceSettingsDetails::GetSectionDisplayText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceSettingsDetails.cpp, строка 28 · function

```
FText FAvaSequenceSettingsDetails::GetSectionDisplayText() const
```

Возвращает результат LOCTEXT с аргументами "SettingsLabel", "Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("SettingsLabel", "Settings")
```

<a id="sym-845867"></a>

## FAvaSequenceSettingsDetails::ShouldShowSection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceSettingsDetails.cpp, строка 33 · function

```
bool FAvaSequenceSettingsDetails::ShouldShowSection() const
```

Возвращает результат AvaSequencerWeak.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает AvaSequencerWeak.IsValid()
```

<a id="sym-845868"></a>

## FAvaSequenceSettingsDetails::GetSortOrder

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceSettingsDetails.cpp, строка 38 · function

```
int32 FAvaSequenceSettingsDetails::GetSortOrder() const
```

AST · строки 38–41

```
40 Возвращает 3
```

<a id="sym-845869"></a>

## FAvaSequenceSettingsDetails::CreateContentWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceSettingsDetails.cpp, строка 43 · function

```
TSharedRef<SWidget> FAvaSequenceSettingsDetails::CreateContentWidget()
```

AST · строки 43–67

```
45 Объявляет — FCustomDetailsViewArgs CustomDetailsViewArgs;
46 Записывает в CustomDetailsViewArgs.IndentAmount значение 0.f
47 Записывает в CustomDetailsViewArgs.bShowCategories значение true
48 Записывает в CustomDetailsViewArgs.bAllowGlobalExtensions значение true
49 Вызывает CustomDetailsViewArgs.CategoryAllowList.Allow(TEXT("Sequence Settings"))
50 Вызывает CustomDetailsViewArgs.ExpansionState.Add(FCustomDetailsViewItemId::MakeCategoryId("Sequence Settings"), ECustomDetailsViewExpansion::SelfExpanded)
51 Вызывает CustomDetailsViewArgs.ExpansionState.Add(FCustomDetailsViewItemId::MakePropertyId<UAvaSequence>(TEXT("Marks")), ECustomDetailsViewExpansion::SelfExpanded)
53 Записывает в SettingsDetailsView значение ICustomDetailsViewModule::Get().CreateCustomDetailsView(CustomDetailsViewArgs)
55 Если (const TSharedPtr<FAvaSequencer> AvaSequencer = AvaSequencerWeak.Pin())
57   Вызывает AvaSequencer->GetOnViewedSequenceChanged().AddSP(this, &FAvaSequenceSettingsDetails::OnViewedSequenceChanged)
59   Объявляет — UAvaSequence* const ViewedSequence = AvaSequencer->GetViewedSequence();
60   Если (IsValid(ViewedSequence))
62     Вызывает OnViewedSequenceChanged(ViewedSequence)
66 Возвращает SettingsDetailsView.ToSharedRef()
```

<a id="sym-845870"></a>

## FAvaSequenceSettingsDetails::OnViewedSequenceChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceSettingsDetails.cpp, строка 69 · function

```
void FAvaSequenceSettingsDetails::OnViewedSequenceChanged(UAvaSequence * const InSequence)
```

Передаёт управление SettingsDetailsView->SetObject с аргументами InSequence. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает SettingsDetailsView->SetObject(InSequence)
```

<a id="sym-845871"></a>

## FAvaSequenceSettingsDetails::FAvaSequenceSettingsDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceSettingsDetails.h, строка 17 · prototype

```
FAvaSequenceSettingsDetails::FAvaSequenceSettingsDetails(const TSharedRef<FAvaSequencer> & InAvaSequencer)
```

[Разбор связанной реализации](symbols-0846.md#sym-845863)

<a id="sym-845872"></a>

## FAvaSequenceSettingsDetails::GetUniqueId

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceSettingsDetails.h, строка 20 · prototype

```
FName FAvaSequenceSettingsDetails::GetUniqueId() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845864)

Комментарий исходника

```
~ Begin ISidebarDrawerContent
```

<a id="sym-845873"></a>

## FAvaSequenceSettingsDetails::GetSectionId

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceSettingsDetails.h, строка 21 · prototype

```
FName FAvaSequenceSettingsDetails::GetSectionId() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845865)

<a id="sym-845874"></a>

## FAvaSequenceSettingsDetails::GetSectionDisplayText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceSettingsDetails.h, строка 22 · prototype

```
FText FAvaSequenceSettingsDetails::GetSectionDisplayText() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845866)

<a id="sym-845875"></a>

## FAvaSequenceSettingsDetails::ShouldShowSection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceSettingsDetails.h, строка 23 · prototype

```
bool FAvaSequenceSettingsDetails::ShouldShowSection() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845867)

<a id="sym-845876"></a>

## FAvaSequenceSettingsDetails::GetSectionFillHeight

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceSettingsDetails.h, строка 24 · function

```
TOptional<float> FAvaSequenceSettingsDetails::GetSectionFillHeight() const
```

AST · строки 24–24

```
24 Возвращает 1.f
```

<a id="sym-845877"></a>

## FAvaSequenceSettingsDetails::GetSortOrder

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceSettingsDetails.h, строка 25 · prototype

```
int32 FAvaSequenceSettingsDetails::GetSortOrder() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845868)

<a id="sym-845878"></a>

## FAvaSequenceSettingsDetails::CreateContentWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceSettingsDetails.h, строка 26 · prototype

```
TSharedRef<SWidget> FAvaSequenceSettingsDetails::CreateContentWidget()
```

[Разбор связанной реализации](symbols-0846.md#sym-845869)

<a id="sym-845879"></a>

## FAvaSequenceSettingsDetails::OnViewedSequenceChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceSettingsDetails.h, строка 30 · prototype

```
void FAvaSequenceSettingsDetails::OnViewedSequenceChanged(UAvaSequence * const InSequence)
```

[Разбор связанной реализации](symbols-0846.md#sym-845870)

<a id="sym-845880"></a>

## FAvaSequenceTreeDetails::FAvaSequenceTreeDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceTreeDetails.cpp, строка 10 · function

```
FAvaSequenceTreeDetails::FAvaSequenceTreeDetails(const TSharedRef<FAvaSequencer> & InAvaSequencer)
```

AST · строки 10–13

```
11 Инициализирует — : AvaSequencerWeak(InAvaSequencer)
12 Пустое тело функции.
```

<a id="sym-845881"></a>

## FAvaSequenceTreeDetails::GetUniqueId

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceTreeDetails.cpp, строка 15 · function

```
FName FAvaSequenceTreeDetails::GetUniqueId() const
```

AST · строки 15–18

```
17 Возвращает UniqueId
```

<a id="sym-845882"></a>

## FAvaSequenceTreeDetails::GetSectionId

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceTreeDetails.cpp, строка 20 · function

```
FName FAvaSequenceTreeDetails::GetSectionId() const
```

Возвращает результат TEXT с аргументами "SequenceTree". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает TEXT("SequenceTree")
```

<a id="sym-845883"></a>

## FAvaSequenceTreeDetails::GetSectionDisplayText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceTreeDetails.cpp, строка 25 · function

```
FText FAvaSequenceTreeDetails::GetSectionDisplayText() const
```

Возвращает результат LOCTEXT с аргументами "SequenceTreeLabel", "Tree". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("SequenceTreeLabel", "Tree")
```

<a id="sym-845884"></a>

## FAvaSequenceTreeDetails::ShouldShowSection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceTreeDetails.cpp, строка 30 · function

```
bool FAvaSequenceTreeDetails::ShouldShowSection() const
```

Возвращает результат AvaSequencerWeak.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает AvaSequencerWeak.IsValid()
```

<a id="sym-845885"></a>

## FAvaSequenceTreeDetails::GetSortOrder

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceTreeDetails.cpp, строка 35 · function

```
int32 FAvaSequenceTreeDetails::GetSortOrder() const
```

AST · строки 35–38

```
37 Возвращает 1
```

<a id="sym-845886"></a>

## FAvaSequenceTreeDetails::CreateContentWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceTreeDetails.cpp, строка 40 · function

```
TSharedRef<SWidget> FAvaSequenceTreeDetails::CreateContentWidget()
```

AST · строки 40–47

```
42 Если (const TSharedPtr<FAvaSequencer> AvaSequencer = AvaSequencerWeak.Pin())
44   Возвращает AvaSequencer->GetSequenceTreeWidget()
46 Возвращает SNullWidget::NullWidget
```

<a id="sym-845887"></a>

## FAvaSequenceTreeDetails::FAvaSequenceTreeDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceTreeDetails.h, строка 18 · prototype

```
FAvaSequenceTreeDetails::FAvaSequenceTreeDetails(const TSharedRef<FAvaSequencer> & InAvaSequencer)
```

[Разбор связанной реализации](symbols-0846.md#sym-845880)

<a id="sym-845888"></a>

## FAvaSequenceTreeDetails::GetUniqueId

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceTreeDetails.h, строка 21 · prototype

```
FName FAvaSequenceTreeDetails::GetUniqueId() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845881)

Комментарий исходника

```
~ Begin ISidebarDrawerContent
```

<a id="sym-845889"></a>

## FAvaSequenceTreeDetails::GetSectionId

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceTreeDetails.h, строка 22 · prototype

```
FName FAvaSequenceTreeDetails::GetSectionId() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845882)

<a id="sym-845890"></a>

## FAvaSequenceTreeDetails::GetSectionDisplayText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceTreeDetails.h, строка 23 · prototype

```
FText FAvaSequenceTreeDetails::GetSectionDisplayText() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845883)

<a id="sym-845891"></a>

## FAvaSequenceTreeDetails::ShouldShowSection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceTreeDetails.h, строка 24 · prototype

```
bool FAvaSequenceTreeDetails::ShouldShowSection() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845884)

<a id="sym-845892"></a>

## FAvaSequenceTreeDetails::GetSectionFillHeight

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceTreeDetails.h, строка 25 · function

```
TOptional<float> FAvaSequenceTreeDetails::GetSectionFillHeight() const
```

AST · строки 25–25

```
25 Возвращает 1.f
```

<a id="sym-845893"></a>

## FAvaSequenceTreeDetails::GetSortOrder

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceTreeDetails.h, строка 26 · prototype

```
int32 FAvaSequenceTreeDetails::GetSortOrder() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845885)

<a id="sym-845894"></a>

## FAvaSequenceTreeDetails::CreateContentWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/DetailsView/Section/AvaSequenceTreeDetails.h, строка 27 · prototype

```
TSharedRef<SWidget> FAvaSequenceTreeDetails::CreateContentWidget()
```

[Разбор связанной реализации](symbols-0846.md#sym-845886)

<a id="sym-845895"></a>

## FAvaSequenceDirectorCompilerContext::FAvaSequenceDirectorCompilerContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.cpp, строка 13 · function

```
FAvaSequenceDirectorCompilerContext::FAvaSequenceDirectorCompilerContext(UBlueprint * InBlueprint,FCompilerResultsLog & InResultsLog,const FKismetCompilerOptions & InCompilerOptions)
```

AST · строки 13–16

```
14 Инициализирует — : FKismetCompilerContext(InBlueprint, InResultsLog, InCompilerOptions)
15 Пустое тело функции.
```

<a id="sym-845896"></a>

## FAvaSequenceDirectorCompilerContext::GetDirectorBlueprint

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.cpp, строка 18 · function

```
UAvaSequenceDirectorBlueprint * FAvaSequenceDirectorCompilerContext::GetDirectorBlueprint() const
```

AST · строки 18–21

```
20 Возвращает Cast<UAvaSequenceDirectorBlueprint>(Blueprint)
```

<a id="sym-845897"></a>

## FAvaSequenceDirectorCompilerContext::SpawnNewClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.cpp, строка 23 · function

```
void FAvaSequenceDirectorCompilerContext::SpawnNewClass(const FString & InNewClassName)
```

AST · строки 23–40

```
25 Записывает в NewBlueprintClass значение FindObject<UAvaSequenceDirectorGeneratedClass>(Blueprint->GetOutermost(), *InNewClassName)
27 Если (!NewBlueprintClass)
29   Записывает в NewBlueprintClass значение NewObject<UAvaSequenceDirectorGeneratedClass>(Blueprint->GetOutermost() , *InNewClassName , RF_Public | RF_Transactional)
33 Иначе
36   Вызывает FBlueprintCompileReinstancer::Create(NewBlueprintClass)
39 Записывает в NewClass значение NewBlueprintClass
```

<a id="sym-845898"></a>

## FAvaSequenceDirectorCompilerContext::OnNewClassSet

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.cpp, строка 42 · function

```
void FAvaSequenceDirectorCompilerContext::OnNewClassSet(UBlueprintGeneratedClass * InClassToUse)
```

AST · строки 42–45

```
44 Записывает в NewBlueprintClass значение CastChecked<UAvaSequenceDirectorGeneratedClass>(InClassToUse)
```

<a id="sym-845899"></a>

## FAvaSequenceDirectorCompilerContext::CleanAndSanitizeClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.cpp, строка 47 · function

```
void FAvaSequenceDirectorCompilerContext::CleanAndSanitizeClass(UBlueprintGeneratedClass * InClassToClean,UObject * & InOutOldCDO)
```

AST · строки 47–53

```
49 Вызывает FKismetCompilerContext::CleanAndSanitizeClass(InClassToClean, InOutOldCDO)
51 Вызывает check(NewBlueprintClass)
52 Вызывает NewBlueprintClass->SequenceInfos.Reset()
```

<a id="sym-845900"></a>

## FAvaSequenceDirectorCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.cpp, строка 55 · function

```
void FAvaSequenceDirectorCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass(FSubobjectCollection & OutSubObjectsToSave,UBlueprintGeneratedClass * InClassToClean)
```

AST · строки 55–63

```
57 Вызывает FKismetCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass(OutSubObjectsToSave, InClassToClean)
60 Вызывает check(InClassToClean == NewClass)
62 Записывает в NewBlueprintClass значение CastChecked<UAvaSequenceDirectorGeneratedClass>(NewClass)
```

<a id="sym-845901"></a>

## FAvaSequenceDirectorCompilerContext::EnsureProperGeneratedClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.cpp, строка 65 · function

```
void FAvaSequenceDirectorCompilerContext::EnsureProperGeneratedClass(UClass * & InOutTargetClass)
```

AST · строки 65–73

```
67 Если (InOutTargetClass && !InOutTargetClass->UObjectBaseUtility::IsA<UAvaSequenceDirectorGeneratedClass>())
69   Вызывает check(Blueprint)
70   Вызывает FKismetCompilerUtilities::ConsignToOblivion(InOutTargetClass, Blueprint->bIsRegeneratingOnLoad)
71   Записывает в InOutTargetClass значение nullptr
```

<a id="sym-845902"></a>

## FAvaSequenceDirectorCompilerContext::CreateClassVariablesFromBlueprint

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.cpp, строка 75 · function

```
void FAvaSequenceDirectorCompilerContext::CreateClassVariablesFromBlueprint()
```

AST · строки 75–121

```
77 Вызывает FKismetCompilerContext::CreateClassVariablesFromBlueprint()
79 Объявляет — UAvaSequenceDirectorBlueprint* const DirectorBlueprint = GetDirectorBlueprint();
80 Если (!DirectorBlueprint || !DirectorBlueprint->ParentClass)
82   Завершает вызов без значения
85 Объявляет — UClass* const ParentClass = DirectorBlueprint->ParentClass;
86 Вызывает check(ParentClass)
88 Объявляет — const FEdGraphPinType SequencePinType(UEdGraphSchema_K2::PC_SoftObject , NAME_None , UAvaSequence::StaticClass() , EPinContainerType::None , false , FEdGraphTerminalType());
96 Перебор — for (const FAvaSequenceInfo& Info : DirectorBlueprint->GetSequenceInfos())
98   Если (Info.Sequence.IsNull())
100     Переходит к следующей итерации — continue;
103   Объявляет — FSoftObjectProperty* const ExistingProperty = CastField<FSoftObjectProperty>(ParentClass->FindPropertyByName(Info.SequenceName));
104   Если (ExistingProperty && ExistingProperty->PropertyClass->IsChildOf<UAvaSequence>())
106     Вызывает SequencePropertyMap.Add(Info.Sequence, ExistingProperty)
107     Переходит к следующей итерации — continue;
110   Если (FProperty* const SequenceProperty = CreateVariable(Info.SequenceName, SequencePinType))
112     Вызывает SequenceProperty->SetMetaData(TEXT("Category"), TEXT("Sequences"))
113     Вызывает SequenceProperty->SetPropertyFlags(CPF_Transient)
114     Вызывает SequenceProperty->SetPropertyFlags(CPF_BlueprintVisible)
115     Вызывает SequenceProperty->SetPropertyFlags(CPF_BlueprintReadOnly)
116     Вызывает SequenceProperty->SetPropertyFlags(CPF_RepSkip)
118     Вызывает SequencePropertyMap.Add(Info.Sequence, SequenceProperty)
```

<a id="sym-845903"></a>

## FAvaSequenceDirectorCompilerContext::FinishCompilingClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.cpp, строка 123 · function

```
void FAvaSequenceDirectorCompilerContext::FinishCompilingClass(UClass * InClass)
```

AST · строки 123–179

```
125 Объявляет — UAvaSequenceDirectorBlueprint* const DirectorBlueprint = GetDirectorBlueprint();
126 Если (!InClass || !DirectorBlueprint)
128   Завершает вызов без значения
131 Объявляет — UClass* const ParentClass = DirectorBlueprint->ParentClass;
132 Если (!ParentClass)
134   Завершает вызов без значения
137 Объявляет — UAvaSequenceDirectorGeneratedClass* const BlueprintGeneratedClass = CastChecked<UAvaSequenceDirectorGeneratedClass>(InClass);
138 Если (!BlueprintGeneratedClass)
140   Завершает вызов без значения
143 Объявляет — const bool bIsSkeletonOnly = CompileOptions.CompileType == EKismetCompileType::SkeletonOnly;
146 Если (!bIsSkeletonOnly)
148   Записывает в BlueprintGeneratedClass->SequenceInfos значение DirectorBlueprint->GetSequenceInfos()
151 Если (bIsSkeletonOnly || DirectorBlueprint->SkeletonGeneratedClass != InClass)
153   Перебор — for (FSoftObjectProperty* const SequenceProperty : TFieldRange<FSoftObjectProperty>(ParentClass))
155     Если (!SequenceProperty || !SequenceProperty->PropertyClass->IsChildOf<UAvaSequence>())
157       Переходит к следующей итерации — continue;
160     Объявляет — const TSoftObjectPtr<UAvaSequence>* FoundSequence = SequencePropertyMap.FindKey(SequenceProperty);
161     Если (!FoundSequence)
163       Объявляет — const FText RequiredSequenceNotBound = LOCTEXT("RequiredSequenceNotBound" , "A required Motion Design Sequence binding @@ was not found.");
166       Если (Blueprint->bIsNewlyCreated)
168         Вызывает MessageLog.Warning(*RequiredSequenceNotBound.ToString(), SequenceProperty)
170       Иначе
172         Вызывает MessageLog.Error(*RequiredSequenceNotBound.ToString(), SequenceProperty)
178 Вызывает FKismetCompilerContext::FinishCompilingClass(InClass)
```

<a id="sym-845904"></a>

## FAvaSequenceDirectorCompilerContext::OnPostCDOCompiled

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.cpp, строка 181 · function

```
void FAvaSequenceDirectorCompilerContext::OnPostCDOCompiled(const UObject::FPostCDOCompiledContext & InContext)
```

AST · строки 181–191

```
183 Вызывает FKismetCompilerContext::OnPostCDOCompiled(InContext)
185 Если (InContext.bIsSkeletonOnly)
187   Завершает вызов без значения
190 Вызывает SequencePropertyMap.Empty()
```

<a id="sym-845905"></a>

## FAvaSequenceDirectorCompilerContext::PostCompile

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.cpp, строка 193 · function

```
void FAvaSequenceDirectorCompilerContext::PostCompile()
```

AST · строки 193–204

```
195 Если (Blueprint && Blueprint->GeneratedClass)
197   Если (UAvaSequenceDirector* Director = Cast<UAvaSequenceDirector>(Blueprint->GeneratedClass->GetDefaultObject()))
199     Вызывает Director->UpdateProperties()
203 Вызывает FKismetCompilerContext::PostCompile()
```

<a id="sym-845906"></a>

## FAvaSequenceDirectorCompilerContext::FAvaSequenceDirectorCompilerContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.h, строка 17 · prototype

```
FAvaSequenceDirectorCompilerContext::FAvaSequenceDirectorCompilerContext(UBlueprint * InBlueprint,FCompilerResultsLog & InResultsLog,const FKismetCompilerOptions & InCompilerOptions)
```

[Разбор связанной реализации](symbols-0846.md#sym-845895)

<a id="sym-845907"></a>

## FAvaSequenceDirectorCompilerContext::GetDirectorBlueprint

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.h, строка 22 · prototype

```
UAvaSequenceDirectorBlueprint * FAvaSequenceDirectorCompilerContext::GetDirectorBlueprint() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845896)

<a id="sym-845908"></a>

## FAvaSequenceDirectorCompilerContext::SpawnNewClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.h, строка 25 · prototype

```
void FAvaSequenceDirectorCompilerContext::SpawnNewClass(const FString & InNewClassName)
```

[Разбор связанной реализации](symbols-0846.md#sym-845897)

Комментарий исходника

```
~ Begin FKismetCompilerContext
```

<a id="sym-845909"></a>

## FAvaSequenceDirectorCompilerContext::OnNewClassSet

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.h, строка 26 · prototype

```
void FAvaSequenceDirectorCompilerContext::OnNewClassSet(UBlueprintGeneratedClass * InClassToUse)
```

[Разбор связанной реализации](symbols-0846.md#sym-845898)

<a id="sym-845910"></a>

## FAvaSequenceDirectorCompilerContext::CleanAndSanitizeClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.h, строка 27 · prototype

```
void FAvaSequenceDirectorCompilerContext::CleanAndSanitizeClass(UBlueprintGeneratedClass * InClassToClean,UObject * & InOutOldCDO)
```

[Разбор связанной реализации](symbols-0846.md#sym-845899)

<a id="sym-845911"></a>

## FAvaSequenceDirectorCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.h, строка 28 · prototype

```
void FAvaSequenceDirectorCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass(FSubobjectCollection & OutSubObjectsToSave,UBlueprintGeneratedClass * InClassToClean)
```

[Разбор связанной реализации](symbols-0846.md#sym-845900)

<a id="sym-845912"></a>

## FAvaSequenceDirectorCompilerContext::EnsureProperGeneratedClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.h, строка 29 · prototype

```
void FAvaSequenceDirectorCompilerContext::EnsureProperGeneratedClass(UClass * & InOutTargetClass)
```

[Разбор связанной реализации](symbols-0846.md#sym-845901)

<a id="sym-845913"></a>

## FAvaSequenceDirectorCompilerContext::CreateClassVariablesFromBlueprint

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.h, строка 30 · prototype

```
void FAvaSequenceDirectorCompilerContext::CreateClassVariablesFromBlueprint()
```

[Разбор связанной реализации](symbols-0846.md#sym-845902)

<a id="sym-845914"></a>

## FAvaSequenceDirectorCompilerContext::FinishCompilingClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.h, строка 31 · prototype

```
void FAvaSequenceDirectorCompilerContext::FinishCompilingClass(UClass * InClass)
```

[Разбор связанной реализации](symbols-0846.md#sym-845903)

<a id="sym-845915"></a>

## FAvaSequenceDirectorCompilerContext::OnPostCDOCompiled

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.h, строка 32 · prototype

```
void FAvaSequenceDirectorCompilerContext::OnPostCDOCompiled(const UObject::FPostCDOCompiledContext & InContext)
```

[Разбор связанной реализации](symbols-0846.md#sym-845904)

<a id="sym-845916"></a>

## FAvaSequenceDirectorCompilerContext::PostCompile

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Director/AvaSequenceDirectorCompiler.h, строка 33 · prototype

```
void FAvaSequenceDirectorCompilerContext::PostCompile()
```

[Разбор связанной реализации](symbols-0846.md#sym-845905)

<a id="sym-845917"></a>

## FAvaSequencerObjectBinding::FAvaSequencerObjectBinding

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/ObjectBinding/AvaSequencerObjectBinding.cpp, строка 23 · function

```
FAvaSequencerObjectBinding::FAvaSequencerObjectBinding(TSharedRef<ISequencer> InSequencer)
```

AST · строки 23–26

```
24 Инициализирует — : SequencerWeak(InSequencer)
25 Пустое тело функции.
```

<a id="sym-845918"></a>

## FAvaSequencerObjectBinding::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/ObjectBinding/AvaSequencerObjectBinding.cpp, строка 28 · function

```
FText FAvaSequencerObjectBinding::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ActorTrackEditor_DisplayName", "Motion Design Actor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("ActorTrackEditor_DisplayName", "Motion Design Actor")
```

<a id="sym-845919"></a>

## FAvaSequencerObjectBinding::BuildSequencerAddMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/ObjectBinding/AvaSequencerObjectBinding.cpp, строка 33 · function

```
void FAvaSequencerObjectBinding::BuildSequencerAddMenu(FMenuBuilder & OutMenuBuilder)
```

AST · строки 33–61

```
35 Объявляет — const TSharedPtr<ISequencer> Sequencer = SequencerWeak.Pin();
36 Если (!Sequencer.IsValid())
38   Завершает вызов без значения
41 Объявляет — const TSharedPtr<IToolkitHost> ToolkitHost = Sequencer->GetToolkitHost();
42 Если (!ToolkitHost.IsValid())
44   Завершает вызов без значения
48 Объявляет — USelection* const ActorSelection = ToolkitHost->GetEditorModeManager().GetSelectedActors();
49 Если (!ActorSelection || ActorSelection == GEditor->GetSelectedActors())
51   Завершает вызов без значения
54 Вызывает OutMenuBuilder.AddSubMenu( LOCTEXT("AddActor_Label", "Add Actor Track"), LOCTEXT("AddActor_ToolTip", "Allow sequencer to possess an actor that already exists in the current level."), FNewMenuDelegate::CreateRaw(this, &FAvaSequencerObjectBinding::AddPossessActorMenuExtensions), false /*bInOpenSubMenuOnClick*/, FSlateIcon("LevelSequenceEditorStyle", "LevelSequenceEditor.PossessNewActor") )
```

<a id="sym-845920"></a>

## FAvaSequencerObjectBinding::SupportsSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/ObjectBinding/AvaSequencerObjectBinding.cpp, строка 63 · function

```
bool FAvaSequencerObjectBinding::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 63–66

```
65 Возвращает InSequence->GetClass() == UAvaSequence::StaticClass()
```

<a id="sym-845921"></a>

## FAvaSequencerObjectBinding::AddPossessActorMenuExtensions

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/ObjectBinding/AvaSequencerObjectBinding.cpp, строка 68 · function

```
void FAvaSequencerObjectBinding::AddPossessActorMenuExtensions(FMenuBuilder & OutMenuBuilder)
```

AST · строки 68–200

```
77 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerWeak.Pin();
78 Если (!Sequencer.IsValid() || !Sequencer->GetToolkitHost().IsValid())
80   Завершает вызов без значения
83 Если (!GEditor || !GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
85   Завершает вызов без значения
88 Объявляет — UAvaSequence* const Sequence = Cast<UAvaSequence>(Sequencer->GetFocusedMovieSceneSequence());
90 Если (!Sequence)
92   Завершает вызов без значения
95 Объявляет — TSet<UObject*> ExistingPossessedObjects;
96 Если (UMovieScene* const MovieScene = Sequence->GetMovieScene())
98   Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); Index++)
100     Объявляет — FMovieScenePossessable& Possessable = MovieScene->GetPossessable(Index);
102     Объявляет — TArray<UObject*, TInlineAllocator<1>> BoundObjects;
103     Вызывает static_cast<UMovieSceneSequence*>(Sequence)->LocateBoundObjects(Possessable.GetGuid(), UE::UniversalObjectLocator::FResolveParams(Sequencer->GetPlaybackContext()), Sequencer->GetSharedPlaybackState(), BoundObjects)
106     Вызывает ExistingPossessedObjects.Append(BoundObjects)
110 Объявляет — USelection* ActorSelection = Sequencer->GetToolkitHost()->GetEditorModeManager().GetSelectedActors();
111 Вызывает check(ActorSelection)
113 Объявляет — TArray<AActor*> SelectedActors;
114 Вызывает ActorSelection->GetSelectedObjects(SelectedActors)
116 Объявляет — auto IsActorValidForPossession = [](const AActor* InActor, TSet<UObject*> InPossessedObjectSet) { return !InPossessedObjectSet.Contains(InActor); };
121 Вызывает SelectedActors.RemoveAll([&ExistingPossessedObjects, &IsActorValidForPossession](AActor* InActor)->bool { return !IsActorValidForPossession(InActor, ExistingPossessedObjects); })
126 Объявляет — FText SelectedLabel;
127 Объявляет — FSlateIcon ActorIcon = FSlateIconFinder::FindIconForClass(AActor::StaticClass());
129 Если (SelectedActors.Num() == 1)
131   Записывает в SelectedLabel значение FText::Format(LOCTEXT("AddSpecificActor", "Add '{0}'"), FText::FromString(SelectedActors[0]->GetActorLabel()))
132   Записывает в ActorIcon значение FSlateIconFinder::FindIconForClass(SelectedActors[0]->GetClass())
134 Иначе
134   Если (SelectedActors.Num() > 1)
136     Записывает в SelectedLabel значение FText::Format(LOCTEXT("AddCurrentActorSelection", "Add Current Selection ({0} actors)"), FText::AsNumber(SelectedActors.Num()))
139 Если (!SelectedLabel.IsEmpty())
142   Вызывает OutMenuBuilder.AddMenuEntry(SelectedLabel, FText(), ActorIcon, FExecuteAction::CreateLambda([this, SelectedActors]{ FSlateApplication::Get().DismissAllMenus(); AddActorsToSequencer(SelectedActors); }))
149 Вызывает OutMenuBuilder.AddMenuEntry(LOCTEXT("EmptyBinding", "New Empty Binding"), LOCTEXT("EmptyBindingTooltip", "Add a new empty binding to Sequencer which can be connected to an object or actor afterwards in the Binding Properties"), FSlateIcon(), // TODO: empty icon? FExecuteAction::CreateLambda([this] { FSlateApplication::Get().DismissAllMenus(); SequencerWeak.Pin()->AddEmptyBinding(); }))
157 Вызывает OutMenuBuilder.BeginSection("ChooseActorSection", LOCTEXT("ChooseActor", "Choose Actor:"))
160 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
163 Записывает в InitOptions.bShowHeaderRow значение false
164 Записывает в InitOptions.bShowSearchBox значение true
165 Записывает в InitOptions.bShowCreateNewFolder значение false
166 Записывает в InitOptions.bFocusSearchBoxWhenOpened значение true
169 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label() , FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0))
173 Вызывает InitOptions.Filters->AddFilterPredicate<FActorTreeItem>(FActorTreeItem::FFilterPredicate::CreateLambda(IsActorValidForPossession , ExistingPossessedObjects))
178 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
180 Объявляет — TSharedRef<SWidget> ActorPicker = SNew(SBox) .MaxDesiredHeight(400.0f) .WidthOverride(300.0f) [ SceneOutlinerModule.CreateActorPicker(InitOptions , FOnActorPicked::CreateLambda([this](AActor* Actor) { // Create a new binding for this actor if (!FSlateApplication::Get().GetModifierKeys().IsShiftDown()) { FSlateApplication::Get().DismissAllMenus(); } AddActorsToSequencer({ Actor }); }) , Sequence->GetContextWorld() ) ];
198 Вызывает OutMenuBuilder.AddWidget(ActorPicker, FText::GetEmpty(), true)
199 Вызывает OutMenuBuilder.EndSection()
```

<a id="sym-845922"></a>

## FAvaSequencerObjectBinding::AddPossessActorMenuExtensions::__anon1c819c330102

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/ObjectBinding/AvaSequencerObjectBinding.cpp, строка 117 · function

```
FAvaSequencerObjectBinding::AddPossessActorMenuExtensions::__anon1c819c330102(const AActor* InActor, TSet<UObject*> InPossessedObjectSet)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — []
118 Возвращает !InPossessedObjectSet.Contains(InActor)
```

<a id="sym-845923"></a>

## FAvaSequencerObjectBinding::AddPossessActorMenuExtensions::__anon1c819c330202

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/ObjectBinding/AvaSequencerObjectBinding.cpp, строка 122 · function

```
bool FAvaSequencerObjectBinding::AddPossessActorMenuExtensions::__anon1c819c330202(AActor* InActor)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [&ExistingPossessedObjects, &IsActorValidForPossession]
123 Возвращает !IsActorValidForPossession(InActor, ExistingPossessedObjects)
```

<a id="sym-845924"></a>

## FAvaSequencerObjectBinding::AddPossessActorMenuExtensions::__anon1c819c330302

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/ObjectBinding/AvaSequencerObjectBinding.cpp, строка 142 · function

```
FAvaSequencerObjectBinding::AddPossessActorMenuExtensions::__anon1c819c330302
```

Лямбда AST · строки 142–145

```
142 Захват лямбды — [this, SelectedActors]
143 Вызывает FSlateApplication::Get().DismissAllMenus()
144 Вызывает AddActorsToSequencer(SelectedActors)
```

<a id="sym-845925"></a>

## FAvaSequencerObjectBinding::AddPossessActorMenuExtensions::__anon1c819c330402

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/ObjectBinding/AvaSequencerObjectBinding.cpp, строка 152 · function

```
FAvaSequencerObjectBinding::AddPossessActorMenuExtensions::__anon1c819c330402
```

Лямбда AST · строки 152–155

```
152 Захват лямбды — [this]
153 Вызывает FSlateApplication::Get().DismissAllMenus()
154 Вызывает SequencerWeak.Pin()->AddEmptyBinding()
```

<a id="sym-845926"></a>

## FAvaSequencerObjectBinding::AddPossessActorMenuExtensions::__anon1c819c330502

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/ObjectBinding/AvaSequencerObjectBinding.cpp, строка 186 · function

```
FAvaSequencerObjectBinding::AddPossessActorMenuExtensions::__anon1c819c330502(AActor* Actor)
```

Лямбда AST · строки 186–193

```
185 Захват лямбды — [this]
188 Если (!FSlateApplication::Get().GetModifierKeys().IsShiftDown())
190   Вызывает FSlateApplication::Get().DismissAllMenus()
192 Вызывает AddActorsToSequencer({ Actor })
```

<a id="sym-845927"></a>

## FAvaSequencerObjectBinding::AddActorsToSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/ObjectBinding/AvaSequencerObjectBinding.cpp, строка 202 · function

```
void FAvaSequencerObjectBinding::AddActorsToSequencer(const TArray<AActor * > & InActors)
```

AST · строки 202–212

```
204 Объявляет — TArray<TWeakObjectPtr<AActor>> Actors;
205 Вызывает Actors.Reserve(InActors.Num())
207 Перебор — for (AActor* const Actor : InActors)
209   Вызывает Actors.Add(Actor)
211 Вызывает SequencerWeak.Pin()->AddActors(Actors)
```

<a id="sym-845928"></a>

## FAvaSequencerObjectBinding::FAvaSequencerObjectBinding

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/ObjectBinding/AvaSequencerObjectBinding.h, строка 15 · prototype

```
FAvaSequencerObjectBinding::FAvaSequencerObjectBinding(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0846.md#sym-845917)

<a id="sym-845929"></a>

## FAvaSequencerObjectBinding::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/ObjectBinding/AvaSequencerObjectBinding.h, строка 18 · prototype

```
FText FAvaSequencerObjectBinding::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845918)

Комментарий исходника

```
~ Begin ISequencerEditorObjectBinding
```

<a id="sym-845930"></a>

## FAvaSequencerObjectBinding::BuildSequencerAddMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/ObjectBinding/AvaSequencerObjectBinding.h, строка 19 · prototype

```
void FAvaSequencerObjectBinding::BuildSequencerAddMenu(FMenuBuilder & OutMenuBuilder)
```

[Разбор связанной реализации](symbols-0846.md#sym-845919)

<a id="sym-845931"></a>

## FAvaSequencerObjectBinding::SupportsSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/ObjectBinding/AvaSequencerObjectBinding.h, строка 20 · prototype

```
bool FAvaSequencerObjectBinding::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845920)

<a id="sym-845932"></a>

## FAvaSequencerObjectBinding::AddPossessActorMenuExtensions

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/ObjectBinding/AvaSequencerObjectBinding.h, строка 25 · prototype

```
void FAvaSequencerObjectBinding::AddPossessActorMenuExtensions(FMenuBuilder & OutMenuBuilder)
```

[Разбор связанной реализации](symbols-0846.md#sym-845921)

Комментарий исходника

```
Menu extension callback for the add menu
```

<a id="sym-845933"></a>

## FAvaSequencerObjectBinding::AddActorsToSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/ObjectBinding/AvaSequencerObjectBinding.h, строка 28 · prototype

```
void FAvaSequencerObjectBinding::AddActorsToSequencer(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-0846.md#sym-845927)

Комментарий исходника

```
Add the specified actors to the sequencer
```

<a id="sym-845934"></a>

## FAvaOutlinerSequence::FAvaOutlinerSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequence.cpp, строка 11 · function

```
FAvaOutlinerSequence::FAvaOutlinerSequence(IAvaOutliner & InOutliner,UAvaSequence * InSequence,const FAvaOutlinerItemPtr & InReferencingItem)
```

AST · строки 11–16

```
12 Инициализирует — : Super(InOutliner, InSequence, InReferencingItem, TEXT("Sequence")) , Sequence(InSequence)
15 Записывает в SequenceIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "UMGEditor.AnimTabIcon")
```

<a id="sym-845935"></a>

## FAvaOutlinerSequence::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequence.cpp, строка 18 · function

```
FText FAvaOutlinerSequence::GetDisplayName() const
```

AST · строки 18–21

```
20 Возвращает Sequence.IsValid() ? Sequence->GetDisplayName() : FText::GetEmpty()
```

<a id="sym-845936"></a>

## FAvaOutlinerSequence::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequence.cpp, строка 23 · function

```
FSlateIcon FAvaOutlinerSequence::GetIcon() const
```

AST · строки 23–26

```
25 Возвращает SequenceIcon
```

<a id="sym-845937"></a>

## FAvaOutlinerSequence::Select

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequence.cpp, строка 28 · function

```
void FAvaOutlinerSequence::Select(FAvaOutlinerScopedSelection & InSelection) const
```

AST · строки 28–49

```
30 Если (!Sequence.IsValid())
32   Завершает вызов без значения
35 Если (UWorld* const World = Sequence->GetContextWorld())
37   Объявляет — UAvaSequencerSubsystem* const SequencerSubsystem = World->GetSubsystem<UAvaSequencerSubsystem>();
38   Вызывает check(SequencerSubsystem)
40   Если (TSharedPtr<IAvaSequencer> Sequencer = SequencerSubsystem->GetSequencer())
42     Вызывает Sequencer->SetViewedSequence(Sequence.Get())
43     Если (ReferencingItemWeak.IsValid())
45       Вызывает ReferencingItemWeak.Pin()->Select(InSelection)
```

<a id="sym-845938"></a>

## FAvaOutlinerSequence::SetObject_Impl

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequence.cpp, строка 51 · function

```
void FAvaOutlinerSequence::SetObject_Impl(UObject * InObject)
```

AST · строки 51–55

```
53 Вызывает FAvaOutlinerObjectReference::SetObject_Impl(InObject)
54 Записывает в Sequence значение Cast<UAvaSequence>(InObject)
```

<a id="sym-845939"></a>

## FAvaOutlinerSequence::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequence.h, строка 18 · prototype

```
FAvaOutlinerSequence::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerSequence,FAvaOutlinerObjectReference)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-845940"></a>

## FAvaOutlinerSequence::FAvaOutlinerSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequence.h, строка 20 · prototype

```
FAvaOutlinerSequence::FAvaOutlinerSequence(IAvaOutliner & InOutliner,UAvaSequence * InSequence,const FAvaOutlinerItemPtr & InReferencingItem)
```

[Разбор связанной реализации](symbols-0846.md#sym-845934)

<a id="sym-845941"></a>

## FAvaOutlinerSequence::GetSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequence.h, строка 22 · function

```
UAvaSequence * FAvaOutlinerSequence::GetSequence() const
```

AST · строки 22–22

```
22 Возвращает Sequence.Get(IsIgnoringPendingKill())
```

<a id="sym-845942"></a>

## FAvaOutlinerSequence::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequence.h, строка 25 · prototype

```
FText FAvaOutlinerSequence::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845935)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-845943"></a>

## FAvaOutlinerSequence::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequence.h, строка 26 · prototype

```
FSlateIcon FAvaOutlinerSequence::GetIcon() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845936)

<a id="sym-845944"></a>

## FAvaOutlinerSequence::Select

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequence.h, строка 27 · prototype

```
void FAvaOutlinerSequence::Select(FAvaOutlinerScopedSelection & InSelection) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845937)

<a id="sym-845945"></a>

## FAvaOutlinerSequence::SetObject_Impl

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequence.h, строка 32 · prototype

```
void FAvaOutlinerSequence::SetObject_Impl(UObject * InObject)
```

[Разбор связанной реализации](symbols-0846.md#sym-845938)

Комментарий исходника

```
~ Begin FAvaOutlinerObjectItem
```

<a id="sym-845946"></a>

## FAvaOutlinerSequenceProxy::FAvaOutlinerSequenceProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.cpp, строка 17 · function

```
FAvaOutlinerSequenceProxy::FAvaOutlinerSequenceProxy(IAvaOutliner & InOutliner,const FAvaOutlinerItemPtr & InParentItem)
```

AST · строки 17–32

```
18 Инициализирует — : Super(InOutliner, InParentItem)
20 Записывает в SequenceIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "UMGEditor.AnimTabIcon")
22 Если (UWorld* const World = Outliner.GetWorld())
24   Объявляет — UAvaSequencerSubsystem* const SequencerSubsystem = World->GetSubsystem<UAvaSequencerSubsystem>();
25   Вызывает check(SequencerSubsystem)
27   Если (TSharedPtr<IAvaSequencer> AvaSequencer = SequencerSubsystem->GetSequencer())
29     Записывает в AvaSequencerWeak значение AvaSequencer
```

<a id="sym-845947"></a>

## FAvaOutlinerSequenceProxy::~FAvaOutlinerSequenceProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.cpp, строка 34 · function

```
FAvaOutlinerSequenceProxy::~FAvaOutlinerSequenceProxy()
```

Передаёт управление UnbindDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает UnbindDelegates()
```

<a id="sym-845948"></a>

## FAvaOutlinerSequenceProxy::OnActorAddedToSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.cpp, строка 39 · function

```
void FAvaOutlinerSequenceProxy::OnActorAddedToSequencer(AActor * InActor,const FGuid InGuid)
```

AST · строки 39–46

```
41 Объявляет — TSharedPtr<FAvaOutlinerActor> ParentActorItem = UE::AvaCore::CastSharedPtr<FAvaOutlinerActor>(GetParent());
42 Если (ParentActorItem.IsValid() && InActor == ParentActorItem->GetActor())
44   Вызывает RefreshChildren()
```

<a id="sym-845949"></a>

## FAvaOutlinerSequenceProxy::OnMovieSceneDataChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.cpp, строка 48 · function

```
void FAvaOutlinerSequenceProxy::OnMovieSceneDataChanged(EMovieSceneDataChangeType InChangeType)
```

AST · строки 48–69

```
50 Объявляет — static const TSet<EMovieSceneDataChangeType> ChangesRequiringRefresh { EMovieSceneDataChangeType::MovieSceneStructureItemAdded, EMovieSceneDataChangeType::MovieSceneStructureItemRemoved, EMovieSceneDataChangeType::MovieSceneStructureItemsChanged, EMovieSceneDataChangeType::RefreshAllImmediately, EMovieSceneDataChangeType::Unknown, EMovieSceneDataChangeType::RefreshTree };
60 Если (!ChangesRequiringRefresh.Contains(InChangeType))
62   Завершает вызов без значения
65 Если (ParentWeak.IsValid() && ParentWeak.Pin()->IsA<FAvaOutlinerActor>())
67   Вызывает RefreshChildren()
```

<a id="sym-845950"></a>

## FAvaOutlinerSequenceProxy::OnItemRegistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.cpp, строка 71 · function

```
void FAvaOutlinerSequenceProxy::OnItemRegistered()
```

AST · строки 71–75

```
73 Вызывает Super::OnItemRegistered()
74 Вызывает BindDelegates()
```

<a id="sym-845951"></a>

## FAvaOutlinerSequenceProxy::OnItemUnregistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.cpp, строка 77 · function

```
void FAvaOutlinerSequenceProxy::OnItemUnregistered()
```

AST · строки 77–81

```
79 Вызывает Super::OnItemUnregistered()
80 Вызывает UnbindDelegates()
```

<a id="sym-845952"></a>

## FAvaOutlinerSequenceProxy::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.cpp, строка 83 · function

```
FText FAvaOutlinerSequenceProxy::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Sequences". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает LOCTEXT("DisplayName", "Sequences")
```

<a id="sym-845953"></a>

## FAvaOutlinerSequenceProxy::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.cpp, строка 88 · function

```
FSlateIcon FAvaOutlinerSequenceProxy::GetIcon() const
```

AST · строки 88–91

```
90 Возвращает SequenceIcon
```

<a id="sym-845954"></a>

## FAvaOutlinerSequenceProxy::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.cpp, строка 93 · function

```
FText FAvaOutlinerSequenceProxy::GetIconTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Tooltip", "Shows all the Sequences an Actor is bound to". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает LOCTEXT("Tooltip", "Shows all the Sequences an Actor is bound to")
```

<a id="sym-845955"></a>

## FAvaOutlinerSequenceProxy::GetProxiedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.cpp, строка 98 · function

```
void FAvaOutlinerSequenceProxy::GetProxiedItems(const TSharedRef<IAvaOutlinerItem> & InParent,TArray<FAvaOutlinerItemPtr> & OutChildren,bool bInRecursive)
```

AST · строки 98–124

```
100 Если (const FAvaOutlinerActor* const ActorItem = InParent->CastTo<FAvaOutlinerActor>())
102   Объявляет — TSharedPtr<IAvaSequencer> AvaSequencer = AvaSequencerWeak.Pin();
104   Объявляет — AActor* const Actor = ActorItem->GetActor();
106   Если (AvaSequencer.IsValid() && Actor)
108     Объявляет — const TArray<UAvaSequence*> Sequences = AvaSequencer->GetSequencesForObject(Actor);
110     Перебор — for (UAvaSequence* const Sequence : Sequences)
112       Объявляет — const FAvaOutlinerItemPtr SequenceItem = Outliner.FindOrAdd<FAvaOutlinerSequence>(Sequence, InParent);
113       Вызывает SequenceItem->SetParent(SharedThis(this))
115       Вызывает OutChildren.Add(SequenceItem)
117       Если (bInRecursive)
119         Вызывает SequenceItem->FindChildren(OutChildren, bInRecursive)
```

<a id="sym-845956"></a>

## FAvaOutlinerSequenceProxy::BindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.cpp, строка 126 · function

```
void FAvaOutlinerSequenceProxy::BindDelegates()
```

AST · строки 126–142

```
128 Вызывает UnbindDelegates()
130 Объявляет — TSharedPtr<IAvaSequencer> AvaSequencer = AvaSequencerWeak.Pin();
131 Если (!AvaSequencer.IsValid())
133   Завершает вызов без значения
136 Если (TSharedPtr<ISequencer> Sequencer = AvaSequencer->GetSequencerPtr())
138   Записывает в OnMovieSceneDataChangedHandle значение Sequencer->OnMovieSceneDataChanged().AddSP(this, &FAvaOutlinerSequenceProxy::OnMovieSceneDataChanged)
139   Записывает в OnActorAddedToSequencerHandle значение Sequencer->OnActorAddedToSequencer().AddSP(this, &FAvaOutlinerSequenceProxy::OnActorAddedToSequencer)
140   Записывает в LastBoundSequencerWeak значение Sequencer
```

<a id="sym-845957"></a>

## FAvaOutlinerSequenceProxy::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.cpp, строка 144 · function

```
void FAvaOutlinerSequenceProxy::UnbindDelegates()
```

AST · строки 144–156

```
146 Если (TSharedPtr<ISequencer> Sequencer = LastBoundSequencerWeak.Pin())
148   Вызывает Sequencer->OnMovieSceneDataChanged().Remove(OnMovieSceneDataChangedHandle)
149   Вызывает Sequencer->OnActorAddedToSequencer().Remove(OnActorAddedToSequencerHandle)
151   Вызывает OnMovieSceneDataChangedHandle.Reset()
152   Вызывает OnActorAddedToSequencerHandle.Reset()
154   Вызывает LastBoundSequencerWeak.Reset()
```

<a id="sym-845958"></a>

## FAvaOutlinerSequenceProxy::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.h, строка 19 · prototype

```
FAvaOutlinerSequenceProxy::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerSequenceProxy,FAvaOutlinerItemProxy)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-845959"></a>

## FAvaOutlinerSequenceProxy::FAvaOutlinerSequenceProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.h, строка 21 · prototype

```
FAvaOutlinerSequenceProxy::FAvaOutlinerSequenceProxy(IAvaOutliner & InOutliner,const FAvaOutlinerItemPtr & InParentItem)
```

[Разбор связанной реализации](symbols-0846.md#sym-845946)

<a id="sym-845960"></a>

## FAvaOutlinerSequenceProxy::OnActorAddedToSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.h, строка 25 · prototype

```
void FAvaOutlinerSequenceProxy::OnActorAddedToSequencer(AActor * InActor,const FGuid InGuid)
```

[Разбор связанной реализации](symbols-0846.md#sym-845948)

<a id="sym-845961"></a>

## FAvaOutlinerSequenceProxy::OnMovieSceneDataChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.h, строка 27 · prototype

```
void FAvaOutlinerSequenceProxy::OnMovieSceneDataChanged(EMovieSceneDataChangeType InChangeType)
```

[Разбор связанной реализации](symbols-0846.md#sym-845949)

<a id="sym-845962"></a>

## FAvaOutlinerSequenceProxy::OnItemRegistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.h, строка 30 · prototype

```
void FAvaOutlinerSequenceProxy::OnItemRegistered()
```

[Разбор связанной реализации](symbols-0846.md#sym-845950)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-845963"></a>

## FAvaOutlinerSequenceProxy::OnItemUnregistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.h, строка 31 · prototype

```
void FAvaOutlinerSequenceProxy::OnItemUnregistered()
```

[Разбор связанной реализации](symbols-0846.md#sym-845951)

<a id="sym-845964"></a>

## FAvaOutlinerSequenceProxy::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.h, строка 32 · prototype

```
FText FAvaOutlinerSequenceProxy::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845952)

<a id="sym-845965"></a>

## FAvaOutlinerSequenceProxy::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.h, строка 33 · prototype

```
FSlateIcon FAvaOutlinerSequenceProxy::GetIcon() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845953)

<a id="sym-845966"></a>

## FAvaOutlinerSequenceProxy::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.h, строка 34 · prototype

```
FText FAvaOutlinerSequenceProxy::GetIconTooltipText() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845954)

<a id="sym-845967"></a>

## FAvaOutlinerSequenceProxy::GetProxiedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.h, строка 38 · prototype

```
void FAvaOutlinerSequenceProxy::GetProxiedItems(const TSharedRef<IAvaOutlinerItem> & InParent,TArray<FAvaOutlinerItemPtr> & OutChildren,bool bInRecursive)
```

[Разбор связанной реализации](symbols-0846.md#sym-845955)

Комментарий исходника

```
~ Begin FAvaOutlinerItemProxy
```

<a id="sym-845968"></a>

## FAvaOutlinerSequenceProxy::BindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.h, строка 42 · prototype

```
void FAvaOutlinerSequenceProxy::BindDelegates()
```

[Разбор связанной реализации](symbols-0846.md#sym-845956)

<a id="sym-845969"></a>

## FAvaOutlinerSequenceProxy::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Outliner/AvaOutlinerSequenceProxy.h, строка 44 · prototype

```
void FAvaOutlinerSequenceProxy::UnbindDelegates()
```

[Разбор связанной реализации](symbols-0846.md#sym-845957)

<a id="sym-845970"></a>

## FAvaSequencerCleanView::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerCleanView.cpp, строка 7 · function

```
void FAvaSequencerCleanView::Apply(const TArray<TWeakPtr<FEditorViewportClient>> & InViewportClients)
```

AST · строки 7–23

```
9 Перебор — for (const TWeakPtr<FEditorViewportClient>& ViewportClientWeak : InViewportClients)
11   Если (TSharedPtr<FEditorViewportClient> ViewportClient = ViewportClientWeak.Pin())
13     Вызывает ViewportClientStates.FindOrAdd(ViewportClientWeak, ViewportClient->IsInGameView())
14     Вызывает ViewportClient->SetGameView(true)
16     Если (FEditorModeTools* const ModeTools = ViewportClient->GetModeTools())
18       Вызывает ModeToolsStates.FindOrAdd(ModeTools, ModeTools->IsViewportUIHidden())
19       Вызывает ModeTools->SetHideViewportUI(true)
```

<a id="sym-845971"></a>

## FAvaSequencerCleanView::Restore

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerCleanView.cpp, строка 25 · function

```
void FAvaSequencerCleanView::Restore(bool bInDeallocateSpaceUsed)
```

AST · строки 25–53

```
27 Перебор — for (const TPair<TWeakPtr<FEditorViewportClient>, bool>& Pair : ViewportClientStates)
29   Если (TSharedPtr<FEditorViewportClient> ViewportClient = Pair.Key.Pin())
31     Вызывает ViewportClient->SetGameView(Pair.Value)
35 Перебор — for (const TPair<FEditorModeTools*, bool>& Pair : ModeToolsStates)
37   Если (Pair.Key)
39     Вызывает Pair.Key->SetHideViewportUI(Pair.Value)
43 Если (bInDeallocateSpaceUsed)
45   Вызывает ViewportClientStates.Empty(0)
46   Вызывает ModeToolsStates.Empty(0)
48 Иначе
50   Вызывает ViewportClientStates.Reset()
51   Вызывает ModeToolsStates.Reset()
```

<a id="sym-845972"></a>

## FAvaSequencerCleanView::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerCleanView.h, строка 19 · prototype

```
void FAvaSequencerCleanView::Apply(const TArray<TWeakPtr<FEditorViewportClient>> & InViewportClients)
```

[Разбор связанной реализации](symbols-0846.md#sym-845970)

Комментарий исходника

```
Adds all the Viewport Clients and their Editor Mode Tools to this Clean View State
```

<a id="sym-845973"></a>

## FAvaSequencerCleanView::Restore

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerCleanView.h, строка 25 · prototype

```
void FAvaSequencerCleanView::Restore(bool bInDeallocateSpaceUsed=false)
```

[Разбор связанной реализации](symbols-0846.md#sym-845971)

Комментарий исходника

```
Restores all the added entities back to their original state
@param bInDeallocateSpaceUsed whether to remove the allocations of the maps. Defaults to false since it's expected this to be used repetitively.
```

<a id="sym-845974"></a>

## FAvaSequencerController::~FAvaSequencerController

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.cpp, строка 15 · function

```
FAvaSequencerController::~FAvaSequencerController()
```

Передаёт управление UnbindDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает UnbindDelegates()
```

<a id="sym-845975"></a>

## FAvaSequencerController::GetCurrentSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.cpp, строка 20 · function

```
UAvaSequence * FAvaSequencerController::GetCurrentSequence() const
```

AST · строки 20–27

```
22 Если (TSharedPtr<ISequencer> Sequencer = GetSequencer())
24   Возвращает Cast<UAvaSequence>(Sequencer->GetFocusedMovieSceneSequence())
26 Возвращает nullptr
```

<a id="sym-845976"></a>

## FAvaSequencerController::OnPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.cpp, строка 29 · function

```
void FAvaSequencerController::OnPlay()
```

AST · строки 29–38

```
31 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencer();
32 Если (Sequencer.IsValid() && SequenceController.IsValid())
35   Вызывает SequenceController->SetTime(Sequencer->GetGlobalTime().Time, bSequencerStopped)
36   Записывает в bSequencerStopped значение false
```

<a id="sym-845977"></a>

## FAvaSequencerController::OnStop

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.cpp, строка 40 · function

```
void FAvaSequencerController::OnStop()
```

Выполняет присваивание bSequencerStopped из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в bSequencerStopped значение true
```

<a id="sym-845978"></a>

## FAvaSequencerController::OnScrub

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.cpp, строка 45 · function

```
void FAvaSequencerController::OnScrub()
```

AST · строки 45–52

```
47 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencer();
48 Если (Sequencer.IsValid() && SequenceController.IsValid())
50   Вызывает SequenceController->SetTime(Sequencer->GetGlobalTime().Time, true)
```

<a id="sym-845979"></a>

## FAvaSequencerController::SetSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.cpp, строка 54 · function

```
void FAvaSequencerController::SetSequencer(const TSharedPtr<ISequencer> & InSequencer)
```

AST · строки 54–66

```
56 Вызывает UnbindDelegates()
58 Записывает в SequencerWeak значение InSequencer
60 Если (InSequencer.IsValid())
62   Вызывает InSequencer->OnPlayEvent().AddRaw(this, &FAvaSequencerController::OnPlay)
63   Вызывает InSequencer->OnStopEvent().AddRaw(this, &FAvaSequencerController::OnStop)
64   Вызывает InSequencer->OnEndScrubbingEvent().AddRaw(this, &FAvaSequencerController::OnScrub)
```

<a id="sym-845980"></a>

## FAvaSequencerController::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.cpp, строка 68 · function

```
void FAvaSequencerController::Tick(float InDeltaTime)
```

AST · строки 68–92

```
70 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencer();
71 Если (!Sequencer.IsValid())
73   Завершает вызов без значения
76 Если (UAvaSequence* const Sequence = GetCurrentSequence())
78   Обновляет InDeltaTime операцией *= с GetEffectiveTimeDilation(*Sequence)
79   Вызывает UpdatePlaybackObject(*Sequence)
81   Если (!SequenceController.IsValid() || SequenceController->GetSequence() != Sequence)
83     Записывает в SequenceController значение UAvaSequenceSubsystem::CreateSequenceController(*Sequence, PlaybackObjectWeak.Get())
86   Объявляет — const FFrameTime DeltaFrameTime = InDeltaTime * Sequencer->GetPlaybackSpeed() * Sequencer->GetFocusedTickResolution();
90   Вызывает SequenceController->Tick(FAvaSequencePlayerVariant(Sequencer.Get()), DeltaFrameTime, InDeltaTime)
```

<a id="sym-845981"></a>

## FAvaSequencerController::GetStatId

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.cpp, строка 94 · function

```
TStatId FAvaSequencerController::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAvaSequencerController, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAvaSequencerController, STATGROUP_Tickables)
```

<a id="sym-845982"></a>

## FAvaSequencerController::GetEffectiveTimeDilation

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.cpp, строка 99 · function

```
float FAvaSequencerController::GetEffectiveTimeDilation(UAvaSequence & InSequence) const
```

AST · строки 99–107

```
101 Если (UWorld* const World = InSequence.GetWorld())
103   Объявляет — AWorldSettings* const WorldSettings = World->GetWorldSettings();
104   Возвращает WorldSettings ? WorldSettings->GetEffectiveTimeDilation() : 1.f
106 Возвращает 1.f
```

<a id="sym-845983"></a>

## FAvaSequencerController::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.cpp, строка 109 · function

```
void FAvaSequencerController::UnbindDelegates()
```

AST · строки 109–117

```
111 Если (TSharedPtr<ISequencer> Sequencer = GetSequencer())
113   Вызывает Sequencer->OnPlayEvent().RemoveAll(this)
114   Вызывает Sequencer->OnStopEvent().RemoveAll(this)
115   Вызывает Sequencer->OnEndScrubbingEvent().RemoveAll(this)
```

<a id="sym-845984"></a>

## FAvaSequencerController::UpdatePlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.cpp, строка 119 · function

```
void FAvaSequencerController::UpdatePlaybackObject(UAvaSequence & InSequence)
```

AST · строки 119–137

```
121 Объявляет — UWorld* const World = InSequence.GetWorld();
122 Если (!World || PlaybackObjectWeak.IsValid())
124   Завершает вызов без значения
127 Объявляет — UAvaSequencerSubsystem* const SequencerSubsystem = World->GetSubsystem<UAvaSequencerSubsystem>();
129 Объявляет — const TSharedPtr<IAvaSequencer> AvaSequencer = SequencerSubsystem ? SequencerSubsystem->GetSequencer() : TSharedPtr<IAvaSequencer>();
133 Если (AvaSequencer.IsValid())
135   Записывает в PlaybackObjectWeak значение AvaSequencer->GetProvider().GetPlaybackObject()
```

<a id="sym-845985"></a>

## FAvaSequencerController::FAvaSequencerController

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.h, строка 23 · prototype

```
FAvaSequencerController::FAvaSequencerController()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-845986"></a>

## FAvaSequencerController::GetSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.h, строка 27 · function

```
TSharedPtr<ISequencer> FAvaSequencerController::GetSequencer() const
```

Возвращает результат SequencerWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает SequencerWeak.Pin()
```

<a id="sym-845987"></a>

## FAvaSequencerController::GetCurrentSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.h, строка 29 · prototype

```
UAvaSequence * FAvaSequencerController::GetCurrentSequence() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845975)

<a id="sym-845988"></a>

## FAvaSequencerController::OnPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.h, строка 31 · prototype

```
void FAvaSequencerController::OnPlay()
```

[Разбор связанной реализации](symbols-0846.md#sym-845976)

<a id="sym-845989"></a>

## FAvaSequencerController::OnStop

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.h, строка 32 · prototype

```
void FAvaSequencerController::OnStop()
```

[Разбор связанной реализации](symbols-0846.md#sym-845977)

<a id="sym-845990"></a>

## FAvaSequencerController::OnScrub

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.h, строка 33 · prototype

```
void FAvaSequencerController::OnScrub()
```

[Разбор связанной реализации](symbols-0846.md#sym-845978)

<a id="sym-845991"></a>

## FAvaSequencerController::SetSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.h, строка 36 · prototype

```
void FAvaSequencerController::SetSequencer(const TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0846.md#sym-845979)

Комментарий исходника

```
~ Begin IAvaSequencerController
```

<a id="sym-845992"></a>

## FAvaSequencerController::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.h, строка 40 · prototype

```
void FAvaSequencerController::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0846.md#sym-845980)

Комментарий исходника

```
~ Begin FTickableEditorObject
```

<a id="sym-845993"></a>

## FAvaSequencerController::GetStatId

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.h, строка 41 · prototype

```
TStatId FAvaSequencerController::GetStatId() const
```

[Разбор связанной реализации](symbols-0846.md#sym-845981)

<a id="sym-845994"></a>

## FAvaSequencerController::GetTickableTickType

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.h, строка 42 · function

```
ETickableTickType FAvaSequencerController::GetTickableTickType() const
```

AST · строки 42–42

```
42 Возвращает ETickableTickType::Always
```

<a id="sym-845995"></a>

## FAvaSequencerController::GetEffectiveTimeDilation

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.h, строка 46 · prototype

```
float FAvaSequencerController::GetEffectiveTimeDilation(UAvaSequence & InSequence) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845982)

<a id="sym-845996"></a>

## FAvaSequencerController::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.h, строка 48 · prototype

```
void FAvaSequencerController::UnbindDelegates()
```

[Разбор связанной реализации](symbols-0846.md#sym-845983)

<a id="sym-845997"></a>

## FAvaSequencerController::UpdatePlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Playback/AvaSequencerController.h, строка 50 · prototype

```
void FAvaSequencerController::UpdatePlaybackObject(UAvaSequence & InSequence)
```

[Разбор связанной реализации](symbols-0846.md#sym-845984)

<a id="sym-845998"></a>

## UAvaSequenceActorFactory::UAvaSequenceActorFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Player/AvaSequenceActorFactory.cpp, строка 12 · function

```
UAvaSequenceActorFactory::UAvaSequenceActorFactory()
```

AST · строки 12–16

```
14 Записывает в DisplayName значение LOCTEXT("DisplayName", "Motion Design Sequence")
15 Записывает в NewActorClass значение AAvaSequenceActor::StaticClass()
```

<a id="sym-845999"></a>

## UAvaSequenceActorFactory::CanCreateActorFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Player/AvaSequenceActorFactory.cpp, строка 18 · function

```
bool UAvaSequenceActorFactory::CanCreateActorFrom(const FAssetData & InAssetData,FText & OutErrorMessage)
```

AST · строки 18–45

```
20 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
22 Если (const TSharedPtr<IClassViewerFilter>& GlobalClassFilter = ClassViewerModule.GetGlobalClassViewerFilter())
24   Объявляет — TSharedRef<FClassViewerFilterFuncs> ClassFilterFuncs = ClassViewerModule.CreateFilterFuncs();
25   Объявляет — FClassViewerInitializationOptions ClassViewerOptions = {};
27   Если (!GlobalClassFilter->IsClassAllowed(ClassViewerOptions, AAvaSequenceActor::StaticClass(), ClassFilterFuncs))
29     Возвращает false
33 Если (UActorFactory::CanCreateActorFrom(InAssetData, OutErrorMessage))
35   Возвращает true
38 Если (InAssetData.IsValid() && !InAssetData.IsInstanceOf(UAvaSequence::StaticClass()))
40   Записывает в OutErrorMessage значение LOCTEXT("NoSequenceAsset", "A valid Motion Design Sequence must be specified.")
41   Возвращает false
44 Возвращает true
```

<a id="sym-846000"></a>

## UAvaSequenceActorFactory::SpawnActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Player/AvaSequenceActorFactory.cpp, строка 47 · function

```
AActor * UAvaSequenceActorFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

AST · строки 47–58

```
49 Если (AAvaSequenceActor* NewActor = Cast<AAvaSequenceActor>(Super::SpawnActor(InAsset, InLevel, InTransform, InSpawnParams)))
51   Если (UAvaSequence* Sequence = Cast<UAvaSequence>(InAsset))
53     Вызывает NewActor->Initialize(Sequence)
55   Возвращает NewActor
57 Возвращает nullptr
```

