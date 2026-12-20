# Записи 1476001–1477000

[По модулям](README.md) · [Предыдущий том](symbols-1476.md) · [Следующий том](symbols-1478.md)

<a id="sym-1476001"></a>

## UMovieSceneSequencePlayer::IsSupportedForNetworking

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 587 · function

```
bool UMovieSceneSequencePlayer::IsSupportedForNetworking() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 587–587

```
587 Возвращает true
```

<a id="sym-1476002"></a>

## UMovieSceneSequencePlayer::GetFunctionCallspace

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 588 · prototype

```
int32 UMovieSceneSequencePlayer::GetFunctionCallspace(UFunction * Function,FFrame * Stack)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469798)

<a id="sym-1476003"></a>

## UMovieSceneSequencePlayer::CallRemoteFunction

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 589 · prototype

```
bool UMovieSceneSequencePlayer::CallRemoteFunction(UFunction * Function,void * Parameters,FOutParmRec * OutParms,FFrame * Stack)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469799)

<a id="sym-1476004"></a>

## UMovieSceneSequencePlayer::PostNetReceive

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 590 · prototype

```
void UMovieSceneSequencePlayer::PostNetReceive()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469794)

<a id="sym-1476005"></a>

## UMovieSceneSequencePlayer::BeginDestroy

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 591 · prototype

```
void UMovieSceneSequencePlayer::BeginDestroy()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469797)

<a id="sym-1476006"></a>

## UMovieSceneSequencePlayer::RegisterReplicationFragments

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 592 · prototype

```
void UMovieSceneSequencePlayer::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469800)

<a id="sym-1476007"></a>

## UMovieSceneSequencePlayer::TickFromSequenceTickManager

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 596 · prototype

```
void UMovieSceneSequencePlayer::TickFromSequenceTickManager(float DeltaSeconds,FMovieSceneEntitySystemRunner * Runner)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469761)

Комментарий исходника

```
~ Begin IMovieSceneSequenceTickManagerClient interface
```

<a id="sym-1476008"></a>

## UMovieSceneSequencePlayer::CanPlay

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 601 · function

```
bool UMovieSceneSequencePlayer::CanPlay() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 601–601

```
601 Возвращает true
```

<a id="sym-1476009"></a>

## UMovieSceneSequencePlayer::OnStartedPlaying

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 602 · function

```
void UMovieSceneSequencePlayer::OnStartedPlaying()
```

AST · строки 602–602

```
602 Пустое тело функции.
```

<a id="sym-1476010"></a>

## UMovieSceneSequencePlayer::OnLooped

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 603 · function

```
void UMovieSceneSequencePlayer::OnLooped()
```

AST · строки 603–603

```
603 Пустое тело функции.
```

<a id="sym-1476011"></a>

## UMovieSceneSequencePlayer::OnPaused

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 604 · function

```
void UMovieSceneSequencePlayer::OnPaused()
```

AST · строки 604–604

```
604 Пустое тело функции.
```

<a id="sym-1476012"></a>

## UMovieSceneSequencePlayer::OnStopped

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 605 · function

```
void UMovieSceneSequencePlayer::OnStopped()
```

AST · строки 605–605

```
605 Пустое тело функции.
```

<a id="sym-1476013"></a>

## UMovieSceneSequencePlayer::StartTimeControllerAndBroadcastPlayState

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 608 · prototype

```
void UMovieSceneSequencePlayer::StartTimeControllerAndBroadcastPlayState()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469766)

<a id="sym-1476014"></a>

## UMovieSceneSequencePlayer::UpdateTimeCursorPosition_Internal

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 610 · prototype

```
void UMovieSceneSequencePlayer::UpdateTimeCursorPosition_Internal(FFrameTime NewPosition,EUpdatePositionMethod Method,bool bHasJumpedOverride)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469767)

<a id="sym-1476015"></a>

## UMovieSceneSequencePlayer::RunPreEvaluationCallbacks

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 612 · prototype

```
void UMovieSceneSequencePlayer::RunPreEvaluationCallbacks()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469775)

<a id="sym-1476016"></a>

## UMovieSceneSequencePlayer::RunPostEvaluationCallbacks

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 613 · prototype

```
void UMovieSceneSequencePlayer::RunPostEvaluationCallbacks()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469776)

<a id="sym-1476017"></a>

## UMovieSceneSequencePlayer::IncrementServerSerialNumber

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 615 · prototype

```
void UMovieSceneSequencePlayer::IncrementServerSerialNumber()
```

Реализация для этой записи пока не установлена.

<a id="sym-1476018"></a>

## UMovieSceneSequencePlayer::AdvanceClientSerialNumberTo

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 616 · prototype

```
void UMovieSceneSequencePlayer::AdvanceClientSerialNumberTo(int32 NewSerialNumber)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469790)

<a id="sym-1476019"></a>

## UMovieSceneSequencePlayer::RPC_ExplicitServerUpdateEvent

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 624 · prototype

```
void UMovieSceneSequencePlayer::RPC_ExplicitServerUpdateEvent(EUpdatePositionMethod Method,FFrameTime RelevantTime,int32 NewSerialNumber)
```

Комментарий исходника

```
Called on the server whenever an explicit change in time has occurred through one of the (Play|Jump|Scrub)To methods
```

<a id="sym-1476020"></a>

## UMovieSceneSequencePlayer::RPC_OnStopEvent

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 630 · prototype

```
void UMovieSceneSequencePlayer::RPC_OnStopEvent(FFrameTime StoppedTime,int32 NewSerialNumber)
```

Комментарий исходника

```
Called on the server when Stop() is called in order to differentiate Stops from Pauses.
```

<a id="sym-1476021"></a>

## UMovieSceneSequencePlayer::RPC_OnFinishPlaybackEvent

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 636 · prototype

```
void UMovieSceneSequencePlayer::RPC_OnFinishPlaybackEvent(FFrameTime StoppedTime,int32 NewSerialNumber)
```

Комментарий исходника

```
Called on the server when playback has reached the end. Could lead to stopping or pausing.
```

<a id="sym-1476022"></a>

## UMovieSceneSequencePlayer::HasAuthority

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 641 · prototype

```
bool UMovieSceneSequencePlayer::HasAuthority() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469787)

Комментарий исходника

```
Check whether this sequence player is an authority, as determined by its outer Actor
```

<a id="sym-1476023"></a>

## UMovieSceneSequencePlayer::UpdateNetworkSyncProperties

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 646 · prototype

```
void UMovieSceneSequencePlayer::UpdateNetworkSyncProperties()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469713)

Комментарий исходника

```
Update the replicated properties required for synchronizing to clients of this sequence player
```

<a id="sym-1476024"></a>

## UMovieSceneSequencePlayer::UpdateServerTimeSamples

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 653 · prototype

```
FFrameTime UMovieSceneSequencePlayer::UpdateServerTimeSamples()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469788)

Комментарий исходника

```
Analyse the set of samples we have estimating the server time if we have confidence over the data.
Should only be called once per frame.
@return An estimation of the server time, or the current local time if we cannot make a strong estimate
```

<a id="sym-1476025"></a>

## UMovieSceneSequencePlayer::UpdateNetworkSync

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 658 · prototype

```
void UMovieSceneSequencePlayer::UpdateNetworkSync()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469795)

Комментарий исходника

```
Check and correct network synchronization for the clients of this sequence player.
```

<a id="sym-1476026"></a>

## UMovieSceneSequencePlayer::GetPing

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 663 · prototype

```
float UMovieSceneSequencePlayer::GetPing() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469796)

Комментарий исходника

```
Compute the latency for the client connection.
```

<a id="sym-1476027"></a>

## UMovieSceneSequencePlayer::DECLARE_DELEGATE

Source/Runtime/MovieScene/Public/MovieSceneSequencePlayer.h, строка 818 · prototype

```
UMovieSceneSequencePlayer::DECLARE_DELEGATE(FOnEvaluationCallback)
```

Явное объявление · строки 818–818

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEvaluationCallback). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1476028"></a>

## FMovieSceneSequenceTickInterval::FMovieSceneSequenceTickInterval

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickInterval.h, строка 22 · prototype

```
FMovieSceneSequenceTickInterval::FMovieSceneSequenceTickInterval()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1476029"></a>

## FMovieSceneSequenceTickInterval::FMovieSceneSequenceTickInterval

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickInterval.h, строка 27 · prototype

```
FMovieSceneSequenceTickInterval::FMovieSceneSequenceTickInterval(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469809)

Комментарий исходника

```
Generate a tick interval from an actor's primary tick function
```

<a id="sym-1476030"></a>

## FMovieSceneSequenceTickInterval::FMovieSceneSequenceTickInterval

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickInterval.h, строка 32 · prototype

```
FMovieSceneSequenceTickInterval::FMovieSceneSequenceTickInterval(const UActorComponent * InActorComponent)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469810)

Комментарий исходника

```
Generate a tick interval from an component's primary tick function
```

<a id="sym-1476031"></a>

## FMovieSceneSequenceTickInterval::RoundTickIntervalMs

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickInterval.h, строка 57 · prototype

```
int32 FMovieSceneSequenceTickInterval::RoundTickIntervalMs() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469811)

Комментарий исходника

```
Round this interval to the nearest Sequencer.TickIntervalGroupingResolutionMs milliseconds
```

<a id="sym-1476032"></a>

## FMovieSceneSequenceTickInterval::GetInheritedInterval

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickInterval.h, строка 63 · prototype

```
FMovieSceneSequenceTickInterval FMovieSceneSequenceTickInterval::GetInheritedInterval(UObject * ContextObject)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469812)

Комментарий исходника

```
Resolve this tick interval within the specified context object (usually a movie scene player)
inheriting properties from the first valid parent if possible
```

<a id="sym-1476033"></a>

## operator ==

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickInterval.h, строка 68 · function

```
bool operator ==(const FMovieSceneSequenceTickInterval & A,const FMovieSceneSequenceTickInterval & B)
```

AST · строки 68–74

```
70 Возвращает A.TickIntervalSeconds == B.TickIntervalSeconds && A.EvaluationBudgetMicroseconds == B.EvaluationBudgetMicroseconds && A.bTickWhenPaused == B.bTickWhenPaused && A.bAllowRounding == B.bAllowRounding
```

<a id="sym-1476034"></a>

## operator !=

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickInterval.h, строка 79 · function

```
bool operator !=(const FMovieSceneSequenceTickInterval & A,const FMovieSceneSequenceTickInterval & B)
```

AST · строки 79–82

```
81 Возвращает !(A == B)
```

<a id="sym-1476035"></a>

## UMovieSceneSequenceTickManager::UMovieSceneSequenceTickManager

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickManager.h, строка 34 · prototype

```
UMovieSceneSequenceTickManager::UMovieSceneSequenceTickManager(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469814)

<a id="sym-1476036"></a>

## UMovieSceneSequenceTickManager::Get

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickManager.h, строка 39 · prototype

```
UMovieSceneSequenceTickManager * UMovieSceneSequenceTickManager::Get(UObject * PlaybackContext)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469813)

Комментарий исходника

```
Retrieve the tick manager for the specified playback context
```

<a id="sym-1476037"></a>

## UMovieSceneSequenceTickManager::RegisterTickClient

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickManager.h, строка 48 · prototype

```
void UMovieSceneSequenceTickManager::RegisterTickClient(const FMovieSceneSequenceTickInterval & TickInterval,TScriptInterface<IMovieSceneSequenceTickManagerClient> InTickInterface)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469819)

Комментарий исходника

```
Register a new client to receive a tick at the specified tick interval.
This client will be grouped with all other clients that tick within Sequencer.TickIntervalGroupingResolutionMs of the specified interval.

@param TickInterval    The interval at which to tick the client. 
@param InTickInterface The client that will receieve a tick
```

<a id="sym-1476038"></a>

## UMovieSceneSequenceTickManager::UnregisterTickClient

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickManager.h, строка 55 · prototype

```
void UMovieSceneSequenceTickManager::UnregisterTickClient(TScriptInterface<IMovieSceneSequenceTickManagerClient> InTickInterface)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469820)

Комментарий исходника

```
Unregister a previously registered client. The client must have been registered or an assertion will fail.

@param InTickInterface The client to unregister
```

<a id="sym-1476039"></a>

## UMovieSceneSequenceTickManager::GetLinker

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickManager.h, строка 61 · prototype

```
UMovieSceneEntitySystemLinker * UMovieSceneSequenceTickManager::GetLinker(const FMovieSceneSequenceTickInterval & TickInterval)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469816)

Комментарий исходника

```
Retrieve the linker associated with the specified (resolved) tick interval.
@return The linker that owns all the data for the specified tick interval, or nullptr if there is none
```

<a id="sym-1476040"></a>

## UMovieSceneSequenceTickManager::GetRunner

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickManager.h, строка 67 · prototype

```
TSharedPtr<FMovieSceneEntitySystemRunner> UMovieSceneSequenceTickManager::GetRunner(const FMovieSceneSequenceTickInterval & TickInterval)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469817)

Комментарий исходника

```
Retrieve the runner associated with the specified (resolved) tick interval.
@return The runner that flushes evaluations for the specified tick interval, or nullptr if there is none
```

<a id="sym-1476041"></a>

## UMovieSceneSequenceTickManager::AddLatentAction

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickManager.h, строка 75 · prototype

```
void UMovieSceneSequenceTickManager::AddLatentAction(FMovieSceneSequenceLatentActionDelegate Delegate)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469825)

Комментарий исходника

```
Add an action that will be executed once all the pending evaluations in this tick manager have been flushed.
@note Latent actions are destroyed once they are called.

@param Delegate A delegate to invoke when all evaluations have been flushed.
```

<a id="sym-1476042"></a>

## UMovieSceneSequenceTickManager::RunLatentActions

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickManager.h, строка 80 · prototype

```
void UMovieSceneSequenceTickManager::RunLatentActions()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469826)

Комментарий исходника

```
Execute any pending latent actions
```

<a id="sym-1476043"></a>

## UMovieSceneSequenceTickManager::ClearLatentActions

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickManager.h, строка 85 · prototype

```
void UMovieSceneSequenceTickManager::ClearLatentActions(UObject * Object)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469824)

Комментарий исходника

```
Clear latent actions pertaining to the specified object
```

<a id="sym-1476044"></a>

## UMovieSceneSequenceTickManager::AddReferencedObjects

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickManager.h, строка 89 · prototype

```
void UMovieSceneSequenceTickManager::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469815)

<a id="sym-1476045"></a>

## UMovieSceneSequenceTickManager::BeginDestroy

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickManager.h, строка 94 · prototype

```
void UMovieSceneSequenceTickManager::BeginDestroy()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469818)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-1476046"></a>

## UMovieSceneSequenceTickManager::TickSequenceActors

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickManager.h, строка 159 · prototype

```
void UMovieSceneSequenceTickManager::TickSequenceActors(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469822)

Комментарий исходника

```
Main update loop called in response to a world tick
```

<a id="sym-1476047"></a>

## UMovieSceneSequenceTickManager::FlushRunners

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickManager.h, строка 165 · prototype

```
void UMovieSceneSequenceTickManager::FlushRunners()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469828)

Комментарий исходника

```
Flush all runners maintained by this tick manager.
Should only be called when running latent actions.
```

<a id="sym-1476048"></a>

## UMovieSceneSequenceTickManager::ProcessPendingOperations

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickManager.h, строка 170 · prototype

```
void UMovieSceneSequenceTickManager::ProcessPendingOperations(TArrayView<const FPendingOperation> InOperations)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469823)

Комментарий исходника

```
Process any pending registration operations
```

<a id="sym-1476049"></a>

## UMovieSceneSequenceTickManager::UnregisterTickClientImpl

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickManager.h, строка 175 · prototype

```
void UMovieSceneSequenceTickManager::UnregisterTickClientImpl(IMovieSceneSequenceTickManagerClient * InClientInterface)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469821)

Комментарий исходника

```
Unregister tick client without performing basic checks
```

<a id="sym-1476050"></a>

## IMovieSceneSequenceTickManagerClient::TickFromSequenceTickManager

Source/Runtime/MovieScene/Public/MovieSceneSequenceTickManagerClient.h, строка 29 · prototype

```
void IMovieSceneSequenceTickManagerClient::TickFromSequenceTickManager(float DeltaSeconds,FMovieSceneEntitySystemRunner * Runner)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476051"></a>

## UE::MovieScene::FSubSequenceSpace::FSubSequenceSpace

Source/Runtime/MovieScene/Public/MovieSceneSequenceVisitor.h, строка 69 · prototype

```
UE::MovieScene::FSubSequenceSpace::FSubSequenceSpace()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469833)

<a id="sym-1476052"></a>

## UE::MovieScene::ISequenceVisitor::~ISequenceVisitor

Source/Runtime/MovieScene/Public/MovieSceneSequenceVisitor.h, строка 91 · prototype

```
UE::MovieScene::ISequenceVisitor::~ISequenceVisitor()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1476053"></a>

## UE::MovieScene::ISequenceVisitor::VisitObjectBinding

Source/Runtime/MovieScene/Public/MovieSceneSequenceVisitor.h, строка 93 · function

```
void UE::MovieScene::ISequenceVisitor::VisitObjectBinding(const FMovieSceneBinding &,const FSubSequenceSpace & LocalSpace)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-1476054"></a>

## UE::MovieScene::ISequenceVisitor::VisitTrack

Source/Runtime/MovieScene/Public/MovieSceneSequenceVisitor.h, строка 95 · function

```
void UE::MovieScene::ISequenceVisitor::VisitTrack(UMovieSceneTrack *,const FGuid &,const FSubSequenceSpace & LocalSpace)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1476055"></a>

## UE::MovieScene::ISequenceVisitor::VisitSection

Source/Runtime/MovieScene/Public/MovieSceneSequenceVisitor.h, строка 97 · function

```
void UE::MovieScene::ISequenceVisitor::VisitSection(UMovieSceneTrack *,UMovieSceneSection *,const FGuid &,const FSubSequenceSpace & LocalSpace)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1476056"></a>

## UE::MovieScene::ISequenceVisitor::VisitSubSequence

Source/Runtime/MovieScene/Public/MovieSceneSequenceVisitor.h, строка 99 · function

```
void UE::MovieScene::ISequenceVisitor::VisitSubSequence(UMovieSceneSequence *,const FGuid &,const FSubSequenceSpace & LocalSpace)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1476057"></a>

## UE::MovieScene::ISequenceVisitor::VisitStartSubSequence

Source/Runtime/MovieScene/Public/MovieSceneSequenceVisitor.h, строка 101 · function

```
void UE::MovieScene::ISequenceVisitor::VisitStartSubSequence(UMovieSceneSubSection *,const FGuid &,const FSubSequenceSpace & LocalSpace)
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1476058"></a>

## UE::MovieScene::ISequenceVisitor::VisitEndSubSequence

Source/Runtime/MovieScene/Public/MovieSceneSequenceVisitor.h, строка 102 · function

```
void UE::MovieScene::ISequenceVisitor::VisitEndSubSequence(UMovieSceneSubSection *,const FGuid &,const FSubSequenceSpace & LocalSpace)
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1476059"></a>

## UE::MovieScene::FSequenceVisitParams::FSequenceVisitParams

Source/Runtime/MovieScene/Public/MovieSceneSequenceVisitor.h, строка 107 · function

```
UE::MovieScene::FSequenceVisitParams::FSequenceVisitParams()
```

AST · строки 107–115

```
108 Инициализирует — : bVisitRootTracks(false) , bVisitObjectBindings(false) , bVisitTracks(false) , bVisitSections(false) , bVisitDisabledSections(false) , bVisitSubSequences(false) , bVisitDisabledSubSequences(false)
115 Пустое тело функции.
```

<a id="sym-1476060"></a>

## UE::MovieScene::FSequenceVisitParams::CanVisitTracksOrSections

Source/Runtime/MovieScene/Public/MovieSceneSequenceVisitor.h, строка 117 · function

```
bool UE::MovieScene::FSequenceVisitParams::CanVisitTracksOrSections() const
```

AST · строки 117–120

```
119 Возвращает bVisitTracks || bVisitSections
```

<a id="sym-1476061"></a>

## UE::MovieScene::VisitSequence

Source/Runtime/MovieScene/Public/MovieSceneSequenceVisitor.h, строка 132 · prototype

```
void UE::MovieScene::VisitSequence(UMovieSceneSequence * Sequence,const FSequenceVisitParams & InParams,ISequenceVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469840)

<a id="sym-1476062"></a>

## UE::MovieScene::IDeferredSignedObjectFlushSignal::~IDeferredSignedObjectFlushSignal

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 29 · prototype

```
UE::MovieScene::IDeferredSignedObjectFlushSignal::~IDeferredSignedObjectFlushSignal()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1476063"></a>

## UE::MovieScene::IDeferredSignedObjectFlushSignal::OnDeferredModifyFlush

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 31 · prototype

```
void UE::MovieScene::IDeferredSignedObjectFlushSignal::OnDeferredModifyFlush()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476064"></a>

## UE::MovieScene::IDeferredSignedObjectChangeHandler::~IDeferredSignedObjectChangeHandler

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 39 · prototype

```
UE::MovieScene::IDeferredSignedObjectChangeHandler::~IDeferredSignedObjectChangeHandler()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1476065"></a>

## UE::MovieScene::IDeferredSignedObjectChangeHandler::Flush

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 41 · prototype

```
void UE::MovieScene::IDeferredSignedObjectChangeHandler::Flush()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476066"></a>

## UE::MovieScene::IDeferredSignedObjectChangeHandler::DeferMarkAsChanged

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 42 · prototype

```
void UE::MovieScene::IDeferredSignedObjectChangeHandler::DeferMarkAsChanged(UMovieSceneSignedObject * SignedObject)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476067"></a>

## UE::MovieScene::IDeferredSignedObjectChangeHandler::CreateImplicitScopedModifyDefer

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 43 · prototype

```
bool UE::MovieScene::IDeferredSignedObjectChangeHandler::CreateImplicitScopedModifyDefer()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476068"></a>

## UE::MovieScene::IDeferredSignedObjectChangeHandler::ResetImplicitScopedModifyDefer

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 44 · prototype

```
void UE::MovieScene::IDeferredSignedObjectChangeHandler::ResetImplicitScopedModifyDefer()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476069"></a>

## UE::MovieScene::FScopedSignedObjectModifyDefer::FScopedSignedObjectModifyDefer

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 49 · prototype

```
UE::MovieScene::FScopedSignedObjectModifyDefer::FScopedSignedObjectModifyDefer(bool bInForceFlush=false)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469842)

<a id="sym-1476070"></a>

## UE::MovieScene::FScopedSignedObjectModifyDefer::~FScopedSignedObjectModifyDefer

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 50 · prototype

```
UE::MovieScene::FScopedSignedObjectModifyDefer::~FScopedSignedObjectModifyDefer()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469843)

<a id="sym-1476071"></a>

## UE::MovieScene::FScopedSignedObjectModifySuppress::FScopedSignedObjectModifySuppress

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 58 · prototype

```
UE::MovieScene::FScopedSignedObjectModifySuppress::FScopedSignedObjectModifySuppress(bool bInWarnModifyCompiledData=false)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469844)

<a id="sym-1476072"></a>

## UE::MovieScene::FScopedSignedObjectModifySuppress::~FScopedSignedObjectModifySuppress

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 59 · prototype

```
UE::MovieScene::FScopedSignedObjectModifySuppress::~FScopedSignedObjectModifySuppress()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469845)

<a id="sym-1476073"></a>

## UMovieSceneSignedObject::UMovieSceneSignedObject

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 76 · prototype

```
UMovieSceneSignedObject::UMovieSceneSignedObject(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469846)

<a id="sym-1476074"></a>

## UMovieSceneSignedObject::GetDeferredHandler

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 78 · prototype

```
TWeakPtr<UE::MovieScene::IDeferredSignedObjectChangeHandler> UMovieSceneSignedObject::GetDeferredHandler()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469847)

<a id="sym-1476075"></a>

## UMovieSceneSignedObject::SetDeferredHandler

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 79 · prototype

```
void UMovieSceneSignedObject::SetDeferredHandler(TWeakPtr<UE::MovieScene::IDeferredSignedObjectChangeHandler> && InHandler)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469848)

<a id="sym-1476076"></a>

## UMovieSceneSignedObject::AddFlushSignal

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 80 · prototype

```
void UMovieSceneSignedObject::AddFlushSignal(TWeakPtr<UE::MovieScene::IDeferredSignedObjectFlushSignal> Signal)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469849)

<a id="sym-1476077"></a>

## UMovieSceneSignedObject::ResetImplicitScopedModifyDefer

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 81 · prototype

```
void UMovieSceneSignedObject::ResetImplicitScopedModifyDefer()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469850)

<a id="sym-1476078"></a>

## UMovieSceneSignedObject::MarkAsChanged

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 87 · prototype

```
void UMovieSceneSignedObject::MarkAsChanged()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469853)

Комментарий исходника

```
Mark this object as having been changed in any way. Will regenerate this object's Signature
and schedule an event to be broadcast to notify subscribers of the change
```

<a id="sym-1476079"></a>

## UMovieSceneSignedObject::GetSignature

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 94 · function

```
const FGuid & UMovieSceneSignedObject::GetSignature() const
```

Границы Ctags · строки 94–97

```
96 Возвращает Signature
```

<a id="sym-1476080"></a>

## UMovieSceneSignedObject::BroadcastChanged

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 102 · prototype

```
void UMovieSceneSignedObject::BroadcastChanged()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469854)

Комментарий исходника

```
Immediately broadcast events for this object being changed
```

<a id="sym-1476081"></a>

## UMovieSceneSignedObject::DECLARE_EVENT

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 105 · function

```
UMovieSceneSignedObject::DECLARE_EVENT(UMovieSceneSignedObject,FOnSignatureChanged)
```

Границы Ctags · строки 105–106

```
106 Возвращает OnSignatureChangedEvent
```

<a id="sym-1476082"></a>

## UMovieSceneSignedObject::PostInitProperties

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 113 · prototype

```
void UMovieSceneSignedObject::PostInitProperties()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469851)

<a id="sym-1476083"></a>

## UMovieSceneSignedObject::PostLoad

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 114 · prototype

```
void UMovieSceneSignedObject::PostLoad()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469852)

<a id="sym-1476084"></a>

## UMovieSceneSignedObject::Modify

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 117 · prototype

```
bool UMovieSceneSignedObject::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469855)

<a id="sym-1476085"></a>

## UMovieSceneSignedObject::PostEditChangeProperty

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 118 · prototype

```
void UMovieSceneSignedObject::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469856)

<a id="sym-1476086"></a>

## UMovieSceneSignedObject::PostEditUndo

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 119 · prototype

```
void UMovieSceneSignedObject::PostEditUndo()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469857)

<a id="sym-1476087"></a>

## UMovieSceneSignedObject::PostEditUndo

Source/Runtime/MovieScene/Public/MovieSceneSignedObject.h, строка 120 · prototype

```
void UMovieSceneSignedObject::PostEditUndo(TSharedPtr<ITransactionObjectAnnotation> TransactionAnnotation)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469858)

<a id="sym-1476088"></a>

## FMovieSceneSpawnRegister::FMovieSceneSpawnRegister

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 56 · prototype

```
,FMovieSceneSpawnRegister FMovieSceneSpawnRegister::FMovieSceneSpawnRegister()
```

Реализация для этой записи пока не установлена.

<a id="sym-1476089"></a>

## FMovieSceneSpawnRegister::FMovieSceneSpawnRegister

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 57 · prototype

```
FMovieSceneSpawnRegister::FMovieSceneSpawnRegister(const FMovieSceneSpawnRegister &)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469860)

<a id="sym-1476090"></a>

## FMovieSceneSpawnRegister::~FMovieSceneSpawnRegister

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 62 · prototype

```
FMovieSceneSpawnRegister::~FMovieSceneSpawnRegister()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469861)

Комментарий исходника

```
Virtual destructor
```

<a id="sym-1476091"></a>

## FMovieSceneSpawnRegister::FindSpawnedObject

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 72 · prototype

```
TWeakObjectPtr<> FMovieSceneSpawnRegister::FindSpawnedObject(const FGuid & BindingId,FMovieSceneSequenceIDRef TemplateID,int BindingIndex) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469862)

Комментарий исходника

```
Attempt to find a previously spawned object represented by the specified object and template IDs
@param BindingId		ID of the object to find
@param TemplateID	Unique ID of the template to look within
@param BindingIndex 	For level sequences using custom spawnable bindings, the index of the binding reference.
@return The spawned object if found; nullptr otherwise.
The version without the binding index is to support old clients of the previous API
```

<a id="sym-1476092"></a>

## FMovieSceneSpawnRegister::SpawnObject

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 84 · prototype

```
UObject * FMovieSceneSpawnRegister::SpawnObject(const FGuid & BindingId,UMovieScene & MovieScene,FMovieSceneSequenceIDRef Template,TSharedRef<const FSharedPlaybackState> SharedPlaybackState,int32 BindingIndex)
```

Комментарий исходника

```
Spawn an object for the specified GUID, from the specified sequence instance.

@param BindingId 	ID of the object to spawn
@param TemplateID 	Identifier for the current template we're evaluating
@param Player 		Movie scene player that is ultimately responsible for spawning the object
@param BindingIndex 	For level sequences using custom spawnable bindings, the index of the binding reference.
@return the spawned object, or nullptr on failure
The version without the binding index is to support old clients of the previous API
```

<a id="sym-1476093"></a>

## FMovieSceneSpawnRegister::DestroySpawnedObject

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 98 · prototype

```
bool FMovieSceneSpawnRegister::DestroySpawnedObject(const FGuid & BindingId,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState,int32 BindingIndex)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 183](symbols-1470.md#sym-1469868) · [строка 106](symbols-1477.md#sym-1476094)

<a id="sym-1476094"></a>

## FMovieSceneSpawnRegister::DestroyObjectDirectly

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 106 · function

```
void FMovieSceneSpawnRegister::DestroyObjectDirectly(UObject & InObject)
```

Передаёт управление DestroySpawnedObject с аргументами InObject, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 106–106

```
106 Вызывает DestroySpawnedObject(InObject, nullptr)
```

<a id="sym-1476095"></a>

## FMovieSceneSpawnRegister::DestroyObjectsByPredicate

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 114 · prototype

```
void FMovieSceneSpawnRegister::DestroyObjectsByPredicate(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const TFunctionRef<bool (const FGuid &,ESpawnOwnership,FMovieSceneSequenceIDRef,int32)> & Predicate)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469868)

Комментарий исходника

```
Destroy spawned objects using a custom predicate

@param Player 		Movie scene player that is ultimately responsible for destroying the objects
@param Predicate		Predicate used for testing whether an object should be destroyed. Returns true for destruction, false to skip.
```

<a id="sym-1476096"></a>

## FMovieSceneSpawnRegister::ForgetExternallyOwnedSpawnedObjects

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 121 · prototype

```
void FMovieSceneSpawnRegister::ForgetExternallyOwnedSpawnedObjects(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469869)

Комментарий исходника

```
Purge any memory of any objects that are considered externally owned

@param Player 		Movie scene player that is ultimately responsible for destroying the objects
```

<a id="sym-1476097"></a>

## FMovieSceneSpawnRegister::CleanUp

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 128 · prototype

```
void FMovieSceneSpawnRegister::CleanUp(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469870)

Комментарий исходника

```
Called to indiscriminately clean up any spawned objects
```

<a id="sym-1476098"></a>

## FMovieSceneSpawnRegister::CleanUpSequence

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 133 · prototype

```
void FMovieSceneSpawnRegister::CleanUpSequence(FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469872)

Комментарий исходника

```
Called to clean up any non-externally owned spawnables that were spawned from the specified instance
```

<a id="sym-1476099"></a>

## FMovieSceneSpawnRegister::OnSequenceExpired

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 138 · prototype

```
void FMovieSceneSpawnRegister::OnSequenceExpired(FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469874)

Комментарий исходника

```
Called when the current time has moved beyond the specified sequence's play range
```

<a id="sym-1476100"></a>

## FMovieSceneSpawnRegister::FindSpawnedObject

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 144 · function

```
TWeakObjectPtr<> FMovieSceneSpawnRegister::FindSpawnedObject(const FGuid & BindingId,FMovieSceneSequenceIDRef TemplateID) const
```

Возвращает результат FindSpawnedObject с аргументами BindingId, TemplateID, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает FindSpawnedObject(BindingId, TemplateID, 0)
```

<a id="sym-1476101"></a>

## FMovieSceneSpawnRegister::SpawnObject

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 145 · function

```
UObject * FMovieSceneSpawnRegister::SpawnObject(const FGuid & BindingId,UMovieScene & MovieScene,FMovieSceneSequenceIDRef Template,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

Возвращает результат SpawnObject с аргументами BindingId, MovieScene, Template, SharedPlaybackState, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает SpawnObject(BindingId, MovieScene, Template, SharedPlaybackState, 0)
```

<a id="sym-1476102"></a>

## FMovieSceneSpawnRegister::DestroySpawnedObject

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 146 · function

```
bool FMovieSceneSpawnRegister::DestroySpawnedObject(const FGuid & BindingId,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

Возвращает результат DestroySpawnedObject с аргументами BindingId, TemplateID, SharedPlaybackState, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает DestroySpawnedObject(BindingId, TemplateID, SharedPlaybackState, 0)
```

<a id="sym-1476103"></a>

## FMovieSceneSpawnRegister::SpawnObject

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 147 · prototype

```
UObject * FMovieSceneSpawnRegister::SpawnObject(const FGuid & BindingId,UMovieScene & MovieScene,FMovieSceneSequenceIDRef Template,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469876)

<a id="sym-1476104"></a>

## FMovieSceneSpawnRegister::DestroySpawnedObject

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 148 · prototype

```
bool FMovieSceneSpawnRegister::DestroySpawnedObject(const FGuid & BindingId,FMovieSceneSequenceIDRef TemplateID,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469877)

<a id="sym-1476105"></a>

## FMovieSceneSpawnRegister::DestroyObjectsByPredicate

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 149 · prototype

```
void FMovieSceneSpawnRegister::DestroyObjectsByPredicate(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const TFunctionRef<bool (const FGuid &,ESpawnOwnership,FMovieSceneSequenceIDRef)> & Predicate)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469866)

<a id="sym-1476106"></a>

## FMovieSceneSpawnRegister::DestroyObjectsByPredicate

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 150 · prototype

```
void FMovieSceneSpawnRegister::DestroyObjectsByPredicate(IMovieScenePlayer & Player,const TFunctionRef<bool (const FGuid &,ESpawnOwnership,FMovieSceneSequenceIDRef)> & Predicate)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469878)

<a id="sym-1476107"></a>

## FMovieSceneSpawnRegister::ForgetExternallyOwnedSpawnedObjects

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 151 · prototype

```
void FMovieSceneSpawnRegister::ForgetExternallyOwnedSpawnedObjects(FMovieSceneEvaluationState & State,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469879)

<a id="sym-1476108"></a>

## FMovieSceneSpawnRegister::CleanUp

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 152 · prototype

```
void FMovieSceneSpawnRegister::CleanUp(IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469880)

<a id="sym-1476109"></a>

## FMovieSceneSpawnRegister::CleanUpSequence

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 153 · prototype

```
void FMovieSceneSpawnRegister::CleanUpSequence(FMovieSceneSequenceIDRef TemplateID,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469881)

<a id="sym-1476110"></a>

## FMovieSceneSpawnRegister::OnSequenceExpired

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 154 · prototype

```
void FMovieSceneSpawnRegister::OnSequenceExpired(FMovieSceneSequenceIDRef TemplateID,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469882)

<a id="sym-1476111"></a>

## FMovieSceneSpawnRegister::CanSpawnObject

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 165 · function

```
bool FMovieSceneSpawnRegister::CanSpawnObject(UClass * InClass) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 165–165

```
165 Возвращает false
```

<a id="sym-1476112"></a>

## FMovieSceneSpawnRegister::CreateNewSpawnableType

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 175 · function

```
TValueOrError<FNewSpawnable,FText> FMovieSceneSpawnRegister::CreateNewSpawnableType(UObject & SourceObject,UMovieScene & OwnerMovieScene,UActorFactory * ActorFactory=nullptr)
```

AST · строки 175–175

```
175 Возвращает MakeError(NSLOCTEXT("SpawnRegister", "NotSupported", "Not supported"))
```

<a id="sym-1476113"></a>

## FMovieSceneSpawnRegister::SaveDefaultSpawnableState

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 180 · function

```
void FMovieSceneSpawnRegister::SaveDefaultSpawnableState(const FGuid & Guid,int32 BindingIndex,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-1476114"></a>

## FMovieSceneSpawnRegister::SetupDefaultsForSpawnable

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 191 · function

```
void FMovieSceneSpawnRegister::SetupDefaultsForSpawnable(UObject * SpawnedObject,const FGuid & Guid,const TOptional<FTransformData> & TransformData,TSharedRef<ISequencer> Sequencer,USequencerSettings * Settings)
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-1476115"></a>

## FMovieSceneSpawnRegister::HandleConvertPossessableToSpawnable

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 200 · function

```
void FMovieSceneSpawnRegister::HandleConvertPossessableToSpawnable(UObject * OldObject,TSharedRef<const FSharedPlaybackState> SharedPlaybackState,TOptional<FTransformData> & OutTransformData)
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-1476116"></a>

## FMovieSceneSpawnRegister::CanConvertToPossessable

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 208 · prototype

```
bool FMovieSceneSpawnRegister::CanConvertToPossessable(const FGuid & Guid,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState,int32 BindingIndex=0) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469888)

Комментарий исходника

```
Check whether the specified binding can become a Possessable.
@param BindingId		ID of the object to destroy
@param TemplateID 	Identifier for the current template we're evaluating
@return whether the conversion from Spawnable to Possessable can occur.
```

<a id="sym-1476117"></a>

## FMovieSceneSpawnRegister::SaveDefaultSpawnableState

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 214 · function

```
void FMovieSceneSpawnRegister::SaveDefaultSpawnableState(const FGuid & Guid,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

Передаёт управление SaveDefaultSpawnableState с аргументами Guid, 0, TemplateID, SharedPlaybackState. Сам вызов записан как отдельная инструкция.

AST · строки 214–214

```
214 Вызывает SaveDefaultSpawnableState(Guid, 0, TemplateID, SharedPlaybackState)
```

<a id="sym-1476118"></a>

## FMovieSceneSpawnRegister::SaveDefaultSpawnableState

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 215 · prototype

```
void FMovieSceneSpawnRegister::SaveDefaultSpawnableState(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469884)

<a id="sym-1476119"></a>

## FMovieSceneSpawnRegister::SaveDefaultSpawnableState

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 216 · prototype

```
void FMovieSceneSpawnRegister::SaveDefaultSpawnableState(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469883)

<a id="sym-1476120"></a>

## FMovieSceneSpawnRegister::HandleConvertPossessableToSpawnable

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 218 · prototype

```
void FMovieSceneSpawnRegister::HandleConvertPossessableToSpawnable(UObject * OldObject,IMovieScenePlayer & Player,TOptional<FTransformData> & OutTransformData)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469885)

<a id="sym-1476121"></a>

## FMovieSceneSpawnRegister::SpawnObject

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 219 · prototype

```
UObject * FMovieSceneSpawnRegister::SpawnObject(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469887)

<a id="sym-1476122"></a>

## FMovieSceneSpawnRegister::CanConvertSpawnableToPossessable

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 220 · function

```
bool FMovieSceneSpawnRegister::CanConvertSpawnableToPossessable(FMovieSceneSpawnable & Spawnable) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 220–220

```
220 Возвращает true
```

<a id="sym-1476123"></a>

## FMovieSceneSpawnRegister::SpawnObject

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 234 · prototype

```
UObject * FMovieSceneSpawnRegister::SpawnObject(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469886)

Комментарий исходника

```
Spawn an object for the specified GUID, from the specified sequence instance.

@param Object 		ID of the object to spawn
@param TemplateID 	Identifier for the current template we're evaluating
@param Player 		Movie scene player that is ultimately responsible for spawning the object
@return the spawned object, or nullptr on failure
```

<a id="sym-1476124"></a>

## FMovieSceneSpawnRegister::PreDestroyObject

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 240 · prototype

```
void FMovieSceneSpawnRegister::PreDestroyObject(UObject & Object,const FGuid & BindingId,FMovieSceneSequenceIDRef TemplateID)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469864)

Комментарий исходника

```
Called right before a spawned object with the specified ID and template ID is destroyed
```

<a id="sym-1476125"></a>

## FMovieSceneSpawnRegister::PreDestroyObject

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 242 · function

```
void FMovieSceneSpawnRegister::PreDestroyObject(UObject & Object,const FGuid & BindingId,int32 BindingIndex,FMovieSceneSequenceIDRef TemplateID)
```

AST · строки 242–242

```
242 Пустое тело функции.
```

<a id="sym-1476126"></a>

## FMovieSceneSpawnRegister::DestroySpawnedObject

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 245 · function

```
void FMovieSceneSpawnRegister::DestroySpawnedObject(UObject & Object)
```

AST · строки 245–245

```
245 Пустое тело функции.
```

<a id="sym-1476127"></a>

## FMovieSceneSpawnRegister::DestroySpawnedObject

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 253 · prototype

```
void FMovieSceneSpawnRegister::DestroySpawnedObject(UObject & Object,UMovieSceneSpawnableBindingBase * CustomSpawnableBinding)
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476128"></a>

## FMovieSceneSpawnRegister::FSpawnedObject::FSpawnedObject

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 260 · function

```
FMovieSceneSpawnRegister::FSpawnedObject::FSpawnedObject(const FGuid & InGuid,UObject & InObject,ESpawnOwnership InOwnership)
```

AST · строки 260–264

```
261 Инициализирует — : Guid(InGuid) , Object(&InObject) , Ownership(InOwnership)
264 Пустое тело функции.
```

<a id="sym-1476129"></a>

## FMovieSceneSpawnRegister::FMovieSceneSpawnRegisterKey::FMovieSceneSpawnRegisterKey

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 281 · function

```
FMovieSceneSpawnRegister::FMovieSceneSpawnRegisterKey::FMovieSceneSpawnRegisterKey(FMovieSceneSequenceIDRef InTemplateID,const FGuid & InBindingId,int32 InBindingIndex)
```

AST · строки 281–286

```
282 Инициализирует — : BindingId(InBindingId) , TemplateID(InTemplateID) , BindingIndex(InBindingIndex)
285 Пустое тело функции.
```

<a id="sym-1476130"></a>

## FMovieSceneSpawnRegister::FMovieSceneSpawnRegisterKey::operator ==

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 288 · function

```
bool FMovieSceneSpawnRegister::FMovieSceneSpawnRegisterKey::operator ==(const FMovieSceneSpawnRegisterKey & Other) const
```

AST · строки 288–291

```
290 Возвращает BindingId == Other.BindingId && TemplateID == Other.TemplateID && BindingIndex == Other.BindingIndex
```

<a id="sym-1476131"></a>

## FMovieSceneSpawnRegister::GetTypeHash

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 293 · function

```
uint32 FMovieSceneSpawnRegister::GetTypeHash(const FMovieSceneSpawnRegisterKey & Key)
```

AST · строки 293–296

```
295 Возвращает HashCombine(HashCombine(GetTypeHash(Key.BindingId), GetTypeHash(Key.TemplateID)), GetTypeHash(Key.BindingIndex))
```

<a id="sym-1476132"></a>

## FNullMovieSceneSpawnRegister::SpawnObject

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 320 · function

```
UObject * FNullMovieSceneSpawnRegister::SpawnObject(FMovieSceneSpawnable &,FMovieSceneSequenceIDRef,TSharedRef<const FSharedPlaybackState>)
```

AST · строки 320–320

```
320 Вызывает check(false)
320 Возвращает nullptr
```

<a id="sym-1476133"></a>

## FNullMovieSceneSpawnRegister::DestroySpawnedObject

Source/Runtime/MovieScene/Public/MovieSceneSpawnRegister.h, строка 321 · function

```
void FNullMovieSceneSpawnRegister::DestroySpawnedObject(UObject &,UMovieSceneSpawnableBindingBase * CustomSpawnableBinding)
```

AST · строки 321–321

```
321 Пустое тело функции.
```

<a id="sym-1476134"></a>

## FMovieSceneSpawnable::FMovieSceneSpawnable

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 43 · function

```
FMovieSceneSpawnable::FMovieSceneSpawnable()
```

AST · строки 43–52

```
44 Инициализирует — : bContinuouslyRespawn(false) , bNetAddressableName(false) , ObjectTemplate(nullptr) , Ownership(ESpawnOwnership::InnerSequence) #if WITH_EDITORONLY_DATA , GeneratedClass_DEPRECATED(nullptr)
51 Пустое тело функции.
```

<a id="sym-1476135"></a>

## FMovieSceneSpawnable::FMovieSceneSpawnable

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 55 · function

```
FMovieSceneSpawnable::FMovieSceneSpawnable(const FString & InitName,UObject & InObjectTemplate)
```

AST · строки 55–67

```
56 Инициализирует — : bContinuouslyRespawn(false) , bNetAddressableName(false) , Guid(FGuid::NewGuid()) , Name(InitName) , ObjectTemplate(&InObjectTemplate) , Ownership(ESpawnOwnership::InnerSequence) #if WITH_EDITORONLY_DATA , GeneratedClass_DEPRECATED(nullptr)
66 Вызывает MarkSpawnableTemplate(InObjectTemplate)
```

<a id="sym-1476136"></a>

## FMovieSceneSpawnable::IsSpawnableTemplate

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 76 · prototype

```
bool FMovieSceneSpawnable::IsSpawnableTemplate(const UObject & InObject)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469892)

Комментарий исходника

```
Check if the specified object is a spawnable template
@param InObject 		The object to test
@return true if the specified object is a spawnable template, false otherwise
```

<a id="sym-1476137"></a>

## FMovieSceneSpawnable::MarkSpawnableTemplate

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 82 · prototype

```
void FMovieSceneSpawnable::MarkSpawnableTemplate(const UObject & InObject)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469893)

Комментарий исходника

```
Indicate that the specified object is a spawnable template object
@param InObject 		The object to mark
```

<a id="sym-1476138"></a>

## FMovieSceneSpawnable::GetObjectTemplate

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 90 · function

```
UObject * FMovieSceneSpawnable::GetObjectTemplate()
```

AST · строки 90–93

```
92 Возвращает ObjectTemplate
```

<a id="sym-1476139"></a>

## FMovieSceneSpawnable::GetObjectTemplate

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 101 · function

```
const UObject * FMovieSceneSpawnable::GetObjectTemplate() const
```

AST · строки 101–104

```
103 Возвращает ObjectTemplate
```

<a id="sym-1476140"></a>

## FMovieSceneSpawnable::SetObjectTemplate

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 110 · function

```
void FMovieSceneSpawnable::SetObjectTemplate(UObject * InObjectTemplate)
```

AST · строки 110–114

```
112 Вызывает checkf(InObjectTemplate == nullptr || !InObjectTemplate->HasAnyFlags(RF_ClassDefaultObject), TEXT("Setting CDOs as object templates is not supported. Please use the class directly."))
113 Записывает в ObjectTemplate значение InObjectTemplate
```

<a id="sym-1476141"></a>

## FMovieSceneSpawnable::CopyObjectTemplate

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 122 · prototype

```
void FMovieSceneSpawnable::CopyObjectTemplate(UObject & InSourceObject,UMovieSceneSequence & MovieSceneSequence)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469894)

Комментарий исходника

```
Copy the specified object into this spawnable's template

@param InSourceObject The source object to use. This object will be duplicated into the spawnable.
@param MovieSceneSequence The movie scene sequence to which this spawnable belongs
```

<a id="sym-1476142"></a>

## FMovieSceneSpawnable::GetGuid

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 130 · function

```
const FGuid & FMovieSceneSpawnable::GetGuid() const
```

Границы Ctags · строки 130–133

```
132 Возвращает Guid
```

<a id="sym-1476143"></a>

## FMovieSceneSpawnable::SetGuid

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 141 · function

```
void FMovieSceneSpawnable::SetGuid(const FGuid & InGuid)
```

Выполняет присваивание Guid из InGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в Guid значение InGuid
```

<a id="sym-1476144"></a>

## FMovieSceneSpawnable::GetName

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 152 · function

```
const FString & FMovieSceneSpawnable::GetName() const
```

Границы Ctags · строки 152–155

```
154 Возвращает Name
```

<a id="sym-1476145"></a>

## FMovieSceneSpawnable::SetName

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 162 · function

```
void FMovieSceneSpawnable::SetName(const FString & InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–165

```
164 Записывает в Name значение InName
```

<a id="sym-1476146"></a>

## FMovieSceneSpawnable::AddChildPossessable

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 172 · function

```
void FMovieSceneSpawnable::AddChildPossessable(const FGuid & PossessableGuid)
```

Передаёт управление ChildPossessables.AddUnique с аргументами PossessableGuid. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает ChildPossessables.AddUnique(PossessableGuid)
```

<a id="sym-1476147"></a>

## FMovieSceneSpawnable::RemoveChildPossessable

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 182 · function

```
void FMovieSceneSpawnable::RemoveChildPossessable(const FGuid & PossessableGuid)
```

Передаёт управление ChildPossessables.Remove с аргументами PossessableGuid. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает ChildPossessables.Remove(PossessableGuid)
```

<a id="sym-1476148"></a>

## FMovieSceneSpawnable::GetChildPossessables

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 190 · function

```
const TArray<FGuid> & FMovieSceneSpawnable::GetChildPossessables() const
```

Границы Ctags · строки 190–193

```
192 Возвращает ChildPossessables
```

<a id="sym-1476149"></a>

## FMovieSceneSpawnable::GetSpawnOwnership

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 198 · function

```
ESpawnOwnership FMovieSceneSpawnable::GetSpawnOwnership() const
```

AST · строки 198–201

```
200 Возвращает Ownership
```

<a id="sym-1476150"></a>

## FMovieSceneSpawnable::SetSpawnOwnership

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 206 · function

```
void FMovieSceneSpawnable::SetSpawnOwnership(ESpawnOwnership InOwnership)
```

Выполняет присваивание Ownership из InOwnership. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 206–209

```
208 Записывает в Ownership значение InOwnership
```

<a id="sym-1476151"></a>

## FMovieSceneSpawnable::GetLevelName

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 220 · function

```
FName FMovieSceneSpawnable::GetLevelName() const
```

AST · строки 220–223

```
222 Возвращает LevelName
```

<a id="sym-1476152"></a>

## FMovieSceneSpawnable::SetLevelName

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 230 · function

```
void FMovieSceneSpawnable::SetLevelName(FName InLevelName)
```

Выполняет присваивание LevelName из InLevelName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 230–233

```
232 Записывает в LevelName значение InLevelName
```

<a id="sym-1476153"></a>

## FMovieSceneSpawnable::GetNetAddressableName

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 238 · prototype

```
FName FMovieSceneSpawnable::GetNetAddressableName(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,FMovieSceneSequenceID SequenceID) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469896)

Комментарий исходника

```
Get the name to use for spawning this object into a networked level
```

<a id="sym-1476154"></a>

## FMovieSceneSpawnable::GetNetAddressableName

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 241 · prototype

```
FName FMovieSceneSpawnable::GetNetAddressableName(IMovieScenePlayer & Player,FMovieSceneSequenceID SequenceID) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469895)

<a id="sym-1476155"></a>

## FMovieSceneSpawnable::AutoSetNetAddressableName

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 246 · prototype

```
void FMovieSceneSpawnable::AutoSetNetAddressableName()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469897)

Комментарий исходника

```
Automatically determine a value for bNetAddressableName based on the spawnable type
```

<a id="sym-1476156"></a>

## FMovieSceneSpawnable::operator <

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 249 · function

```
bool FMovieSceneSpawnable::operator <(const FMovieSceneSpawnable & RHS) const
```

Результат определяет оператор < для левого операнда Guid и правого операнда RHS.Guid.

AST · строки 249–249

```
249 Возвращает Guid < RHS.Guid
```

<a id="sym-1476157"></a>

## operator <

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 250 · function

```
bool operator <(const FGuid & InGuid,const FMovieSceneSpawnable & RHS)
```

AST · строки 250–250

```
250 Возвращает InGuid < RHS.GetGuid()
```

<a id="sym-1476158"></a>

## FMovieSceneSpawnable::operator <

Source/Runtime/MovieScene/Public/MovieSceneSpawnable.h, строка 251 · function

```
bool FMovieSceneSpawnable::operator <(const FGuid & InGuid) const
```

Результат определяет оператор < для левого операнда Guid и правого операнда InGuid.

AST · строки 251–251

```
251 Возвращает Guid < InGuid
```

<a id="sym-1476159"></a>

## FMovieSceneSpawnableAnnotation::FMovieSceneSpawnableAnnotation

Source/Runtime/MovieScene/Public/MovieSceneSpawnableAnnotation.h, строка 20 · function

```
FMovieSceneSpawnableAnnotation::FMovieSceneSpawnableAnnotation()
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-1476160"></a>

## FMovieSceneSpawnableAnnotation::Add

Source/Runtime/MovieScene/Public/MovieSceneSpawnableAnnotation.h, строка 26 · prototype

```
void FMovieSceneSpawnableAnnotation::Add(UObject * SpawnedObject,const FGuid & ObjectBindingID,FMovieSceneSequenceID SequenceID,UMovieSceneSequence * InOriginatingSequence)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469898)

Комментарий исходника

```
Add the annotation to the specified spawned object, allowing a back-reference to the sequence and binding ID
```

<a id="sym-1476161"></a>

## FMovieSceneSpawnableAnnotation::Find

Source/Runtime/MovieScene/Public/MovieSceneSpawnableAnnotation.h, строка 31 · prototype

```
TOptional<FMovieSceneSpawnableAnnotation> FMovieSceneSpawnableAnnotation::Find(UObject * SpawnedObject)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469899)

Комментарий исходника

```
Attempt to find an annotation for the specified object
```

<a id="sym-1476162"></a>

## FMovieSceneSpawnableAnnotation::IsDefault

Source/Runtime/MovieScene/Public/MovieSceneSpawnableAnnotation.h, строка 33 · function

```
bool FMovieSceneSpawnableAnnotation::IsDefault() const
```

AST · строки 33–36

```
35 Возвращает !ObjectBindingID.IsValid()
```

<a id="sym-1476163"></a>

## FMovieSceneTimeController::~FMovieSceneTimeController

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 17 · prototype

```
FMovieSceneTimeController::~FMovieSceneTimeController()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1476164"></a>

## FMovieSceneTimeController::PrepareToPlay

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 22 · prototype

```
void FMovieSceneTimeController::PrepareToPlay(const FQualifiedFrameTime & InStartTime)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469906)

Комментарий исходника

```
Called whenever a sequence starts or resumes playback from a non-playing state
```

<a id="sym-1476165"></a>

## FMovieSceneTimeController::IsReadyToPlay

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 27 · prototype

```
bool FMovieSceneTimeController::IsReadyToPlay()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469907)

Комментарий исходника

```
Called whenever a sequence starts or resumes playback from a non-playing state
```

<a id="sym-1476166"></a>

## FMovieSceneTimeController::StartPlaying

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 32 · prototype

```
void FMovieSceneTimeController::StartPlaying(const FQualifiedFrameTime & InStartTime)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469908)

Комментарий исходника

```
Called whenever a sequence starts or resumes playback from a non-playing state
```

<a id="sym-1476167"></a>

## FMovieSceneTimeController::StopPlaying

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 37 · prototype

```
void FMovieSceneTimeController::StopPlaying(const FQualifiedFrameTime & InStopTime)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469909)

Комментарий исходника

```
Called whenever a sequence stops playback
```

<a id="sym-1476168"></a>

## FMovieSceneTimeController::Tick

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 45 · prototype

```
void FMovieSceneTimeController::Tick(float DeltaSeconds,float InPlayRate)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469903)

Комментарий исходника

```
Ticks this controller

@param DeltaSeconds     The tick delta in seconds, dilated by the current world settings global dilation
@param InPlayRate       The current play rate of the sequence
```

<a id="sym-1476169"></a>

## FMovieSceneTimeController::RequestCurrentTime

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 54 · prototype

```
FFrameTime FMovieSceneTimeController::RequestCurrentTime(const FQualifiedFrameTime & InCurrentTime,float InPlayRate,FFrameRate InDisplayRate)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469910)

Комментарий исходника

```
Request the current time based on the specified existing time and play rate.
Times should be returned in the same play rate as that specified by InCurrentTime

@param InCurrentTime    The current time of the sequence
@param InPlayRate       The current play rate of the sequence, multiplied by any world actor settings global dilation
```

<a id="sym-1476170"></a>

## FMovieSceneTimeController::PlayerStatusChanged

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 59 · prototype

```
void FMovieSceneTimeController::PlayerStatusChanged(EMovieScenePlayerStatus::Type InStatus,const FQualifiedFrameTime & InCurrentTime)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469905)

Комментарий исходника

```
Called when the status of the owning IMovieScenePlayer has changed
```

<a id="sym-1476171"></a>

## FMovieSceneTimeController::Reset

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 64 · prototype

```
void FMovieSceneTimeController::Reset(const FQualifiedFrameTime & InNewStartTime)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469904)

Комментарий исходника

```
Called to stop and resume playback from the specified time
```

<a id="sym-1476172"></a>

## FMovieSceneTimeController::OnTick

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 68 · function

```
void FMovieSceneTimeController::OnTick(float DeltaSeconds,float InPlayRate)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1476173"></a>

## FMovieSceneTimeController::OnPrepareToPlay

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 69 · function

```
void FMovieSceneTimeController::OnPrepareToPlay(const FQualifiedFrameTime & InStartTime)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1476174"></a>

## FMovieSceneTimeController::OnIsReadyToPlay

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 70 · function

```
bool FMovieSceneTimeController::OnIsReadyToPlay()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-1476175"></a>

## FMovieSceneTimeController::OnStartPlaying

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 71 · function

```
void FMovieSceneTimeController::OnStartPlaying(const FQualifiedFrameTime & InStartTime)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1476176"></a>

## FMovieSceneTimeController::OnStopPlaying

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 72 · function

```
void FMovieSceneTimeController::OnStopPlaying(const FQualifiedFrameTime & InStopTime)
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1476177"></a>

## FMovieSceneTimeController::OnRequestCurrentTime

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 73 · prototype

```
FFrameTime FMovieSceneTimeController::OnRequestCurrentTime(const FQualifiedFrameTime & InCurrentTime,float InPlayRate)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476178"></a>

## FMovieSceneTimeController::GetPlaybackStartTime

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 77 · function

```
TOptional<FQualifiedFrameTime> FMovieSceneTimeController::GetPlaybackStartTime() const
```

AST · строки 77–80

```
79 Возвращает PlaybackStartTime
```

<a id="sym-1476179"></a>

## FMovieSceneTimeController::GetDisplayRate

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 82 · function

```
FFrameRate FMovieSceneTimeController::GetDisplayRate() const
```

AST · строки 82–85

```
84 Возвращает DisplayRate
```

<a id="sym-1476180"></a>

## FMovieSceneTimeController_ExternalClock::FMovieSceneTimeController_ExternalClock

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 101 · function

```
FMovieSceneTimeController_ExternalClock::FMovieSceneTimeController_ExternalClock()
```

AST · строки 101–103

```
102 Инициализирует — : AccumulatedDilation(0.0)
103 Пустое тело функции.
```

<a id="sym-1476181"></a>

## FMovieSceneTimeController_ExternalClock::~FMovieSceneTimeController_ExternalClock

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 105 · prototype

```
FMovieSceneTimeController_ExternalClock::~FMovieSceneTimeController_ExternalClock()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1476182"></a>

## FMovieSceneTimeController_ExternalClock::GetCurrentTime

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 107 · prototype

```
double FMovieSceneTimeController_ExternalClock::GetCurrentTime() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476183"></a>

## FMovieSceneTimeController_ExternalClock::OnStartPlaying

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 111 · prototype

```
void FMovieSceneTimeController_ExternalClock::OnStartPlaying(const FQualifiedFrameTime & InStartTime)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469911)

<a id="sym-1476184"></a>

## FMovieSceneTimeController_ExternalClock::OnStopPlaying

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 112 · prototype

```
void FMovieSceneTimeController_ExternalClock::OnStopPlaying(const FQualifiedFrameTime & InStopTime)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469912)

<a id="sym-1476185"></a>

## FMovieSceneTimeController_ExternalClock::OnRequestCurrentTime

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 113 · prototype

```
FFrameTime FMovieSceneTimeController_ExternalClock::OnRequestCurrentTime(const FQualifiedFrameTime & InCurrentTime,float InPlayRate)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469913)

<a id="sym-1476186"></a>

## FMovieSceneTimeController_PlatformClock::GetCurrentTime

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 128 · prototype

```
double FMovieSceneTimeController_PlatformClock::GetCurrentTime() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469914)

<a id="sym-1476187"></a>

## FMovieSceneTimeController_AudioClock::GetCurrentTime

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 136 · prototype

```
double FMovieSceneTimeController_AudioClock::GetCurrentTime() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469915)

<a id="sym-1476188"></a>

## FMovieSceneTimeController_RelativeTimecodeClock::OnRequestCurrentTime

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 145 · prototype

```
FFrameTime FMovieSceneTimeController_RelativeTimecodeClock::OnRequestCurrentTime(const FQualifiedFrameTime & InCurrentTime,float InPlayRate)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469918)

<a id="sym-1476189"></a>

## FMovieSceneTimeController_RelativeTimecodeClock::GetCurrentTime

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 146 · prototype

```
double FMovieSceneTimeController_RelativeTimecodeClock::GetCurrentTime() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469917)

<a id="sym-1476190"></a>

## FMovieSceneTimeController_RelativeTimecodeClock::OnStopPlaying

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 147 · prototype

```
void FMovieSceneTimeController_RelativeTimecodeClock::OnStopPlaying(const FQualifiedFrameTime & InStopTime)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469916)

<a id="sym-1476191"></a>

## FMovieSceneTimeController_TimecodeClock::OnRequestCurrentTime

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 163 · prototype

```
FFrameTime FMovieSceneTimeController_TimecodeClock::OnRequestCurrentTime(const FQualifiedFrameTime & InCurrentTime,float InPlayRate)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469919)

<a id="sym-1476192"></a>

## FMovieSceneTimeController_Tick::FMovieSceneTimeController_Tick

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 172 · function

```
FMovieSceneTimeController_Tick::FMovieSceneTimeController_Tick()
```

AST · строки 172–174

```
173 Инициализирует — : CurrentOffsetSeconds(0.0)
174 Пустое тело функции.
```

<a id="sym-1476193"></a>

## FMovieSceneTimeController_Tick::OnTick

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 178 · prototype

```
void FMovieSceneTimeController_Tick::OnTick(float DeltaSeconds,float InPlayRate)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469921)

<a id="sym-1476194"></a>

## FMovieSceneTimeController_Tick::OnStartPlaying

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 179 · prototype

```
void FMovieSceneTimeController_Tick::OnStartPlaying(const FQualifiedFrameTime & InStartTime)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469920)

<a id="sym-1476195"></a>

## FMovieSceneTimeController_Tick::OnRequestCurrentTime

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 180 · prototype

```
FFrameTime FMovieSceneTimeController_Tick::OnRequestCurrentTime(const FQualifiedFrameTime & InCurrentTime,float InPlayRate)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469922)

<a id="sym-1476196"></a>

## FMovieSceneTimeController_PlayEveryFrame::FMovieSceneTimeController_PlayEveryFrame

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 191 · function

```
FMovieSceneTimeController_PlayEveryFrame::FMovieSceneTimeController_PlayEveryFrame()
```

AST · строки 191–193

```
192 Инициализирует — : PreviousPlatformTime(0.f)
193 Пустое тело функции.
```

<a id="sym-1476197"></a>

## FMovieSceneTimeController_PlayEveryFrame::OnStartPlaying

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 197 · prototype

```
void FMovieSceneTimeController_PlayEveryFrame::OnStartPlaying(const FQualifiedFrameTime & InStartTime)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469923)

<a id="sym-1476198"></a>

## FMovieSceneTimeController_PlayEveryFrame::OnRequestCurrentTime

Source/Runtime/MovieScene/Public/MovieSceneTimeController.h, строка 198 · prototype

```
FFrameTime FMovieSceneTimeController_PlayEveryFrame::OnRequestCurrentTime(const FQualifiedFrameTime & InCurrentTime,float InPlayRate)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469924)

<a id="sym-1476199"></a>

## UE::MovieScene::TimeHelpers::MigrateFrameTimes

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 33 · prototype

```
void UE::MovieScene::TimeHelpers::MigrateFrameTimes(FFrameRate SourceRate,FFrameRate DestinationRate,UMovieScene * MovieScene,bool bApplyRecursively=false)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469928)

<a id="sym-1476200"></a>

## UE::MovieScene::TimeHelpers::MigrateFrameTimes

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 35 · prototype

```
void UE::MovieScene::TimeHelpers::MigrateFrameTimes(const IRetimingInterface & Retimer,UMovieScene * MovieScene,bool bApplyRecursively=false)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469929)

<a id="sym-1476201"></a>

## UE::MovieScene::DiscreteInclusiveLower

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 42 · function

```
FFrameNumber UE::MovieScene::DiscreteInclusiveLower(const TRangeBound<FFrameNumber> & InLowerBound)
```

AST · строки 42–51

```
44 Вызывает check(!InLowerBound.IsOpen())
47 Объявляет — static const int32 Offsets[] = { 0, 1 };
48 Объявляет — const int32 OffsetIndex = (int32)InLowerBound.IsExclusive();
50 Возвращает InLowerBound.GetValue() + Offsets[OffsetIndex]
```

<a id="sym-1476202"></a>

## UE::MovieScene::DiscreteInclusiveLower

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 57 · function

```
FFrameNumber UE::MovieScene::DiscreteInclusiveLower(const TRange<FFrameNumber> & InRange)
```

AST · строки 57–60

```
59 Возвращает DiscreteInclusiveLower(InRange.GetLowerBound())
```

<a id="sym-1476203"></a>

## UE::MovieScene::DiscreteExclusiveUpper

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 66 · function

```
FFrameNumber UE::MovieScene::DiscreteExclusiveUpper(const TRangeBound<FFrameNumber> & InUpperBound)
```

AST · строки 66–75

```
68 Вызывает check(!InUpperBound.IsOpen())
71 Объявляет — static const int32 Offsets[] = { 0, 1 };
72 Объявляет — const int32 OffsetIndex = (int32)InUpperBound.IsInclusive();
74 Возвращает InUpperBound.GetValue() + Offsets[OffsetIndex]
```

<a id="sym-1476204"></a>

## UE::MovieScene::DiscreteExclusiveUpper

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 81 · function

```
FFrameNumber UE::MovieScene::DiscreteExclusiveUpper(const TRange<FFrameNumber> & InRange)
```

AST · строки 81–84

```
83 Возвращает DiscreteExclusiveUpper(InRange.GetUpperBound())
```

<a id="sym-1476205"></a>

## UE::MovieScene::MakeDiscreteRange

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 94 · function

```
TRange<FFrameNumber> UE::MovieScene::MakeDiscreteRange(FFrameNumber MinInclusive,FFrameNumber MaxExclusive)
```

AST · строки 94–97

```
96 Возвращает TRange<FFrameNumber>(TRangeBound<FFrameNumber>::Inclusive(MinInclusive), TRangeBound<FFrameNumber>::Exclusive(MaxExclusive))
```

<a id="sym-1476206"></a>

## UE::MovieScene::MakeHullRange

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 103 · function

```
TRange<FFrameNumber> UE::MovieScene::MakeHullRange(const TRange<FFrameNumber> & InRange)
```

AST · строки 103–108

```
105 Возвращает TRange<FFrameNumber>( InRange.HasLowerBound() ? TRangeBound<FFrameNumber>::Inclusive(InRange.GetLowerBoundValue()) : TRangeBound<FFrameNumber>::Open(), InRange.HasUpperBound() ? TRangeBound<FFrameNumber>::Inclusive(InRange.GetUpperBoundValue()) : TRangeBound<FFrameNumber>::Open())
```

<a id="sym-1476207"></a>

## UE::MovieScene::MakeHullRange

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 118 · function

```
TRange<FFrameNumber> UE::MovieScene::MakeHullRange(FFrameNumber MinInclusive,FFrameNumber MaxInclusive)
```

AST · строки 118–121

```
120 Возвращает TRange<FFrameNumber>(TRangeBound<FFrameNumber>::Inclusive(MinInclusive), TRangeBound<FFrameNumber>::Inclusive(MaxInclusive))
```

<a id="sym-1476208"></a>

## UE::MovieScene::IsEmptyOrZeroSize

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 127 · function

```
bool UE::MovieScene::IsEmptyOrZeroSize(const TRange<FFrameNumber> & InRange)
```

AST · строки 127–130

```
129 Возвращает InRange.IsEmpty() || InRange.Size<FFrameNumber>() == 0
```

<a id="sym-1476209"></a>

## UE::MovieScene::MakeDiscreteRangeFromLower

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 136 · function

```
TRange<FFrameNumber> UE::MovieScene::MakeDiscreteRangeFromLower(const TRangeBound<FFrameNumber> & InLowerBound,int32 DiscreteSize)
```

AST · строки 136–146

```
138 Вызывает check(!InLowerBound.IsOpen())
141 Объявляет — static const int32 Offsets[] = { 0, 1 };
142 Объявляет — const int32 OffsetIndex = (int32)InLowerBound.IsExclusive();
144 Объявляет — const FFrameNumber ExclusiveUpperValue = InLowerBound.GetValue() + DiscreteSize + Offsets[OffsetIndex];
145 Возвращает TRange<FFrameNumber>(InLowerBound, TRangeBound<FFrameNumber>::Exclusive(ExclusiveUpperValue))
```

<a id="sym-1476210"></a>

## UE::MovieScene::MakeDiscreteRangeFromUpper

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 152 · function

```
TRange<FFrameNumber> UE::MovieScene::MakeDiscreteRangeFromUpper(const TRangeBound<FFrameNumber> & InUpperBound,int32 DiscreteSize)
```

AST · строки 152–162

```
154 Вызывает check(!InUpperBound.IsOpen())
157 Объявляет — static const int32 Offsets[] = { 0, 1 };
158 Объявляет — const int32 OffsetIndex = (int32)InUpperBound.IsInclusive();
160 Объявляет — const FFrameNumber InclusiveLowerValue = InUpperBound.GetValue() - DiscreteSize + Offsets[OffsetIndex];
161 Возвращает TRange<FFrameNumber>(TRangeBound<FFrameNumber>::Inclusive(InclusiveLowerValue), InUpperBound)
```

<a id="sym-1476211"></a>

## UE::MovieScene::DiscreteSize

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 170 · function

```
int32 UE::MovieScene::DiscreteSize(const TRange<FFrameNumber> & InRange)
```

AST · строки 170–173

```
172 Возвращает (int64)DiscreteExclusiveUpper(InRange).Value - (int64)DiscreteInclusiveLower(InRange).Value
```

<a id="sym-1476212"></a>

## UE::MovieScene::DiscreteRangeIsEmpty

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 178 · function

```
bool UE::MovieScene::DiscreteRangeIsEmpty(const TRange<FFrameNumber> & InRange)
```

AST · строки 178–203

```
180 Если (InRange.GetLowerBound().IsOpen() || InRange.GetUpperBound().IsOpen())
182   Возвращает false
186 Объявляет — const bool bLowerInclusive = InRange.GetLowerBound().IsInclusive();
187 Объявляет — const bool bUpperInclusive = InRange.GetUpperBound().IsInclusive();
189 Если (bLowerInclusive)
192   Возвращает bUpperInclusive ? InRange.GetLowerBoundValue() > InRange.GetUpperBoundValue() // [x, y] - empty if x > y : InRange.GetLowerBoundValue() >= InRange.GetUpperBoundValue()
196 Иначе
199   Возвращает bUpperInclusive ? InRange.GetLowerBoundValue() >= InRange.GetUpperBoundValue() // (x, y] - empty if x >= y : InRange.GetLowerBoundValue() >= InRange.GetUpperBoundValue()-1
```

<a id="sym-1476213"></a>

## UE::MovieScene::DilateRange

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 209 · function

```
TRange<T> UE::MovieScene::DilateRange(const TRange<T> & InRange,T LowerAmount,T UpperAmount)
```

AST · строки 209–227

```
211 Объявляет — TRangeBound<T> LowerBound = InRange.GetLowerBound();
212 Объявляет — TRangeBound<T> UpperBound = InRange.GetUpperBound();
214 Возвращает TRange<T>( LowerBound.IsOpen() ? TRangeBound<T>::Open() : LowerBound.IsInclusive() ? TRangeBound<T>::Inclusive(LowerBound.GetValue() + LowerAmount) : TRangeBound<T>::Exclusive(LowerBound.GetValue() + LowerAmount), UpperBound.IsOpen() ? TRangeBound<T>::Open() : UpperBound.IsInclusive() ? TRangeBound<T>::Inclusive(UpperBound.GetValue() + UpperAmount) : TRangeBound<T>::Exclusive(UpperBound.GetValue() + UpperAmount) )
```

<a id="sym-1476214"></a>

## UE::MovieScene::ExpandRange

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 234 · function

```
TRange<T> UE::MovieScene::ExpandRange(const TRange<T> & InRange,T Amount)
```

Возвращает результат DilateRange с аргументами InRange, -Amount, Amount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает DilateRange(InRange, -Amount, Amount)
```

<a id="sym-1476215"></a>

## UE::MovieScene::TranslateRange

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 244 · function

```
TRange<T> UE::MovieScene::TranslateRange(const TRange<T> & InRange,T Amount)
```

Возвращает результат DilateRange с аргументами InRange, Amount, Amount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает DilateRange(InRange, Amount, Amount)
```

<a id="sym-1476216"></a>

## UE::MovieScene::ClampToDiscreteRange

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 253 · function

```
FFrameTime UE::MovieScene::ClampToDiscreteRange(FFrameTime InTime,const TRange<FFrameNumber> & InRange)
```

AST · строки 253–259

```
255 Объявляет — FFrameTime MinTime = InRange.GetLowerBound().IsClosed() ? DiscreteInclusiveLower(InRange) : FFrameTime(TNumericLimits<int32>::Lowest());
256 Объявляет — FFrameTime MaxTime = FFrameTime(InRange.GetUpperBound().IsClosed() ? DiscreteExclusiveUpper(InRange)-1 : TNumericLimits<int32>::Max(), 0.99999994f);
258 Возвращает FMath::Clamp(InTime, MinTime, MaxTime)
```

<a id="sym-1476217"></a>

## UE::MovieScene::ConvertToFrameTimeRange

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 265 · function

```
TRange<FFrameTime> UE::MovieScene::ConvertToFrameTimeRange(const TRange<FFrameNumber> & InRange)
```

AST · строки 265–291

```
267 Объявляет — TRange<FFrameTime> Result;
268 Если (InRange.HasLowerBound())
270   Если (InRange.GetLowerBound().IsInclusive())
272     Вызывает Result.SetLowerBound(TRangeBound<FFrameTime>::Inclusive(InRange.GetLowerBoundValue()))
274   Иначе
276     Вызывает Result.SetLowerBound(TRangeBound<FFrameTime>::Exclusive(InRange.GetLowerBoundValue()))
279 Если (InRange.HasUpperBound())
281   Если (InRange.GetUpperBound().IsInclusive())
283     Вызывает Result.SetUpperBound(TRangeBound<FFrameTime>::Inclusive(InRange.GetUpperBoundValue()))
285   Иначе
287     Вызывает Result.SetUpperBound(TRangeBound<FFrameTime>::Exclusive(InRange.GetUpperBoundValue()))
290 Возвращает Result
```

<a id="sym-1476218"></a>

## UE::MovieScene::ConvertToFrameTimeRange

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 293 · function

```
TRange<FFrameTime> UE::MovieScene::ConvertToFrameTimeRange(const TRange<float> & InRange)
```

AST · строки 293–319

```
295 Объявляет — TRange<FFrameTime> Result;
296 Если (InRange.HasLowerBound())
298   Если (InRange.GetLowerBound().IsInclusive())
300     Вызывает Result.SetLowerBound(TRangeBound<FFrameTime>::Inclusive(FFrameTime::FromDecimal(InRange.GetLowerBoundValue())))
302   Иначе
304     Вызывает Result.SetLowerBound(TRangeBound<FFrameTime>::Exclusive(FFrameTime::FromDecimal(InRange.GetLowerBoundValue())))
307 Если (InRange.HasUpperBound())
309   Если (InRange.GetUpperBound().IsInclusive())
311     Вызывает Result.SetUpperBound(TRangeBound<FFrameTime>::Inclusive(FFrameTime::FromDecimal(InRange.GetUpperBoundValue())))
313   Иначе
315     Вызывает Result.SetUpperBound(TRangeBound<FFrameTime>::Exclusive(FFrameTime::FromDecimal(InRange.GetUpperBoundValue())))
318 Возвращает Result
```

<a id="sym-1476219"></a>

## UE::MovieScene::ConvertToDiscreteRange

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 321 · function

```
TRange<FFrameNumber> UE::MovieScene::ConvertToDiscreteRange(const TRange<FFrameTime> & InRange)
```

AST · строки 321–343

```
323 Объявляет — TRange<FFrameNumber> Result;
324 Если (InRange.HasLowerBound())
327   Объявляет — FFrameTime LowerBound = InRange.GetLowerBoundValue();
328   Если (InRange.GetLowerBound().IsInclusive() && LowerBound.GetSubFrame() == 0.f)
330     Вызывает Result.SetLowerBound(TRangeBound<FFrameNumber>::Inclusive(LowerBound.GetFrame()))
332   Иначе
334     Вызывает Result.SetLowerBound(TRangeBound<FFrameNumber>::Inclusive(LowerBound.GetFrame()+1))
337 Если (InRange.HasUpperBound())
339   Объявляет — FFrameTime UpperBound = InRange.GetUpperBoundValue();
340   Вызывает Result.SetUpperBound(TRangeBound<FFrameNumber>::Exclusive(UpperBound.GetFrame()))
342 Возвращает Result
```

<a id="sym-1476220"></a>

## UE::MovieScene::ConvertRange

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 351 · function

```
TRange<OutBoundType> UE::MovieScene::ConvertRange(const TRange<InBoundType> & Range)
```

AST · строки 351–368

```
353 Объявляет — const TRangeBound<InBoundType> SourceLower = Range.GetLowerBound();
354 Объявляет — TRangeBound<OutBoundType> DestLower = SourceLower.IsOpen() ? TRangeBound<OutBoundType>() : SourceLower.IsInclusive() ? TRangeBound<OutBoundType>::Inclusive(SourceLower.GetValue()) : TRangeBound<OutBoundType>::Exclusive(SourceLower.GetValue());
360 Объявляет — const TRangeBound<InBoundType> SourceUpper = Range.GetUpperBound();
361 Объявляет — TRangeBound<OutBoundType> DestUpper = SourceUpper.IsOpen() ? TRangeBound<OutBoundType>() : SourceUpper.IsInclusive() ? TRangeBound<OutBoundType>::Inclusive(SourceUpper.GetValue()) : TRangeBound<OutBoundType>::Exclusive(SourceUpper.GetValue());
367 Возвращает TRange<OutBoundType>(DestLower, DestUpper)
```

<a id="sym-1476221"></a>

## UE::MovieScene::ConvertRange

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 372 · function

```
TRange<FFrameNumber> UE::MovieScene::ConvertRange(const TRange<FFrameTime> & Range)
```

AST · строки 372–389

```
374 Объявляет — const TRangeBound<FFrameTime> SourceLower = Range.GetLowerBound();
375 Объявляет — TRangeBound<FFrameNumber> DestLower = SourceLower.IsOpen() ? TRangeBound<FFrameNumber>() : SourceLower.IsInclusive() ? TRangeBound<FFrameNumber>::Inclusive(SourceLower.GetValue().FloorToFrame()) : TRangeBound<FFrameNumber>::Exclusive(SourceLower.GetValue().FloorToFrame());
381 Объявляет — const TRangeBound<FFrameTime> SourceUpper = Range.GetUpperBound();
382 Объявляет — TRangeBound<FFrameNumber> DestUpper = SourceUpper.IsOpen() ? TRangeBound<FFrameNumber>() : SourceUpper.IsInclusive() ? TRangeBound<FFrameNumber>::Inclusive(SourceUpper.GetValue().FloorToFrame()) : TRangeBound<FFrameNumber>::Exclusive(SourceUpper.GetValue().FloorToFrame());
388 Возвращает TRange<FFrameNumber>(DestLower, DestUpper)
```

<a id="sym-1476222"></a>

## LexToString

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 394 · function

```
FString LexToString(const TRange<FFrameNumber> & InRange)
```

AST · строки 394–412

```
396 Объявляет — TRangeBound<FFrameNumber> SourceLower = InRange.GetLowerBound();
397 Объявляет — TRangeBound<FFrameNumber> SourceUpper = InRange.GetUpperBound();
399 Возвращает *FString::Printf(TEXT("%s,%s"), SourceLower.IsOpen() ? TEXT("[-inf") : SourceLower.IsInclusive() ? *FString::Printf(TEXT("[%i"), SourceLower.GetValue().Value) : *FString::Printf(TEXT("(%i"), SourceLower.GetValue().Value), SourceUpper.IsOpen() ? TEXT("+inf]") : SourceUpper.IsInclusive() ? *FString::Printf(TEXT("%i]"), SourceUpper.GetValue().Value) : *FString::Printf(TEXT("%i)"), SourceUpper.GetValue().Value) )
```

<a id="sym-1476223"></a>

## LexToString

Source/Runtime/MovieScene/Public/MovieSceneTimeHelpers.h, строка 414 · function

```
FString LexToString(const TRange<FFrameTime> & InRange)
```

AST · строки 414–432

```
416 Объявляет — TRangeBound<FFrameTime> SourceLower = InRange.GetLowerBound();
417 Объявляет — TRangeBound<FFrameTime> SourceUpper = InRange.GetUpperBound();
419 Возвращает *FString::Printf(TEXT("%s,%s"), SourceLower.IsOpen() ? TEXT("[-inf") : SourceLower.IsInclusive() ? *FString::Printf(TEXT("[%s"), *LexToShortString(SourceLower.GetValue())) : *FString::Printf(TEXT("(%s"), *LexToShortString(SourceLower.GetValue())), SourceUpper.IsOpen() ? TEXT("+inf]") : SourceUpper.IsInclusive() ? *FString::Printf(TEXT("%s]"), *LexToShortString(SourceUpper.GetValue())) : *FString::Printf(TEXT("%s)"), *LexToShortString(SourceUpper.GetValue())) )
```

<a id="sym-1476224"></a>

## FMovieSceneTrackEvalOptions::FMovieSceneTrackEvalOptions

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 66 · function

```
FMovieSceneTrackEvalOptions::FMovieSceneTrackEvalOptions()
```

AST · строки 66–72

```
67 Инициализирует — : bCanEvaluateNearestSection(false) , bEvalNearestSection(false) , bEvaluateInPreroll(false) , bEvaluateInPostroll(false) , bEvaluateNearestSection_DEPRECATED(false)
72 Пустое тело функции.
```

<a id="sym-1476225"></a>

## FMovieSceneTrackDisplayOptions::FMovieSceneTrackDisplayOptions

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 101 · function

```
FMovieSceneTrackDisplayOptions::FMovieSceneTrackDisplayOptions()
```

AST · строки 101–103

```
102 Инициализирует — : bShowVerticalFrames(false)
103 Пустое тело функции.
```

<a id="sym-1476226"></a>

## FMovieSceneSupportsEasingParams::FMovieSceneSupportsEasingParams

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 130 · function

```
FMovieSceneSupportsEasingParams::FMovieSceneSupportsEasingParams()
```

AST · строки 130–130

```
130 Инициализирует — : ForSection(nullptr)
130 Пустое тело функции.
```

<a id="sym-1476227"></a>

## FMovieSceneSupportsEasingParams::FMovieSceneSupportsEasingParams

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 131 · function

```
FMovieSceneSupportsEasingParams::FMovieSceneSupportsEasingParams(const UMovieSceneSection * InSection)
```

AST · строки 131–131

```
131 Инициализирует — : ForSection(InSection)
131 Пустое тело функции.
```

<a id="sym-1476228"></a>

## FMovieSceneSectionMovedParams::FMovieSceneSectionMovedParams

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 151 · function

```
FMovieSceneSectionMovedParams::FMovieSceneSectionMovedParams(EPropertyChangeType::Type InMoveType)
```

AST · строки 151–151

```
151 Инициализирует — : MoveType(InMoveType)
151 Пустое тело функции.
```

<a id="sym-1476229"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 162 · prototype

```
ENUM_CLASS_FLAGS(EMovieSceneSectionMovedResult)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1476230"></a>

## UMovieSceneTrack::UMovieSceneTrack

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 211 · prototype

```
UMovieSceneTrack::UMovieSceneTrack(const FObjectInitializer & InInitializer)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469930)

<a id="sym-1476231"></a>

## UMovieSceneTrack::~UMovieSceneTrack

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 212 · prototype

```
UMovieSceneTrack::~UMovieSceneTrack()
```

Явное объявление · строки 212–212

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1476232"></a>

## UMovieSceneTrack::GetSupportedBlendTypes

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 240 · function

```
FMovieSceneBlendTypeField UMovieSceneTrack::GetSupportedBlendTypes() const
```

AST · строки 240–243

```
242 Возвращает SupportedBlendTypes
```

<a id="sym-1476233"></a>

## UMovieSceneTrack::GetRowSegmentBlender

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 249 · prototype

```
FMovieSceneTrackRowSegmentBlenderPtr UMovieSceneTrack::GetRowSegmentBlender() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469942)

Комментарий исходника

```
Get compiler rules to use when compiling sections that overlap on the same row.
These define how to deal with overlapping sections and empty space on a row
```

<a id="sym-1476234"></a>

## UMovieSceneTrack::GetTrackSegmentBlender

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 255 · prototype

```
FMovieSceneTrackSegmentBlenderPtr UMovieSceneTrack::GetTrackSegmentBlender() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469943)

Комментарий исходника

```
Get compiler rules to use when compiling sections that overlap on different rows.
These define how to deal with overlapping sections and empty space at the track level
```

<a id="sym-1476235"></a>

## UMovieSceneTrack::UpdateEasing

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 260 · prototype

```
void UMovieSceneTrack::UpdateEasing()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469941)

Комментарий исходника

```
Update all auto-generated easing curves for all sections in this track
```

<a id="sym-1476236"></a>

## UMovieSceneTrack::OnAddedToMovieScene

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 263 · prototype

```
void UMovieSceneTrack::OnAddedToMovieScene(UMovieScene * MovieScene)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469936)

<a id="sym-1476237"></a>

## UMovieSceneTrack::OnRemovedFromMovieScene

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 264 · prototype

```
void UMovieSceneTrack::OnRemovedFromMovieScene()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469937)

<a id="sym-1476238"></a>

## UMovieSceneTrack::PostInitProperties

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 269 · prototype

```
void UMovieSceneTrack::PostInitProperties()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469931)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-1476239"></a>

## UMovieSceneTrack::PostLoad

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 270 · prototype

```
void UMovieSceneTrack::PostLoad()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469932)

<a id="sym-1476240"></a>

## UMovieSceneTrack::IsPostLoadThreadSafe

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 271 · prototype

```
bool UMovieSceneTrack::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469940)

<a id="sym-1476241"></a>

## UMovieSceneTrack::OnDecorationAdded

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 273 · prototype

```
void UMovieSceneTrack::OnDecorationAdded(UObject * NewDecoration)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469938)

<a id="sym-1476242"></a>

## UMovieSceneTrack::OnDecorationRemoved

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 274 · prototype

```
void UMovieSceneTrack::OnDecorationRemoved(UObject * Decoration)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469939)

<a id="sym-1476243"></a>

## UMovieSceneTrack::PreCompile

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 305 · prototype

```
void UMovieSceneTrack::PreCompile(FMovieSceneTrackPreCompileResult & OutPreCompileResult)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469962)

Комментарий исходника

```
Run the pre-compilation step for this track.
This method is called by the sequence compiler and is not meant to be called by 3rd party code.
```

<a id="sym-1476244"></a>

## UMovieSceneTrack::GetEvaluationField

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 310 · prototype

```
const FMovieSceneTrackEvaluationField & UMovieSceneTrack::GetEvaluationField()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469963)

Комментарий исходника

```
Retrieve a fully up-to-date evaluation field for this track.
```

<a id="sym-1476245"></a>

## UMovieSceneTrack::GetEvaluationFieldVersion

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 319 · function

```
int8 UMovieSceneTrack::GetEvaluationFieldVersion() const
```

AST · строки 319–319

```
319 Возвращает 0
```

<a id="sym-1476246"></a>

## UMovieSceneTrack::FindObjectBindingGuid

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 321 · prototype

```
FGuid UMovieSceneTrack::FindObjectBindingGuid() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469959)

<a id="sym-1476247"></a>

## UMovieSceneTrack::ForceUpdateEvaluationTree

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 338 · prototype

```
void UMovieSceneTrack::ForceUpdateEvaluationTree()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469964)

Комментарий исходника

```
Forcibly update this evaluation tree without updating the signature. Does not invalidated any compiled data!
```

<a id="sym-1476248"></a>

## UMovieSceneTrack::PopulateEvaluationTree

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 343 · function

```
bool UMovieSceneTrack::PopulateEvaluationTree(TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 343–346

```
345 Возвращает false
```

<a id="sym-1476249"></a>

## UMovieSceneTrack::PreCompileImpl

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 349 · function

```
void UMovieSceneTrack::PreCompileImpl(FMovieSceneTrackPreCompileResult & OutPreCompileResult)
```

AST · строки 349–351

```
350 Пустое тело функции.
```

<a id="sym-1476250"></a>

## UMovieSceneTrack::OnAddedToMovieSceneImpl

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 353 · function

```
void UMovieSceneTrack::OnAddedToMovieSceneImpl(UMovieScene * InMovieScene)
```

AST · строки 353–355

```
354 Пустое тело функции.
```

<a id="sym-1476251"></a>

## UMovieSceneTrack::OnRemovedFromMovieSceneImpl

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 357 · function

```
void UMovieSceneTrack::OnRemovedFromMovieSceneImpl()
```

AST · строки 357–359

```
358 Пустое тело функции.
```

<a id="sym-1476252"></a>

## UMovieSceneTrack::UpdateEvaluationTree

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 363 · prototype

```
void UMovieSceneTrack::UpdateEvaluationTree()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469965)

<a id="sym-1476253"></a>

## UMovieSceneTrack::AddSectionRangesToTree

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 364 · prototype

```
void UMovieSceneTrack::AddSectionRangesToTree(TArrayView<UMovieSceneSection * const> Sections,TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutData)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469960)

<a id="sym-1476254"></a>

## UMovieSceneTrack::AddSectionPrePostRollRangesToTree

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 365 · prototype

```
void UMovieSceneTrack::AddSectionPrePostRollRangesToTree(TArrayView<UMovieSceneSection * const> Sections,TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutData)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469961)

<a id="sym-1476255"></a>

## UMovieSceneTrack::GetTrackName

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 390 · function

```
FName UMovieSceneTrack::GetTrackName() const
```

AST · строки 390–390

```
390 Возвращает NAME_None
```

<a id="sym-1476256"></a>

## UMovieSceneTrack::IsEmpty

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 395 · prototype

```
bool UMovieSceneTrack::IsEmpty() const
```

Явное объявление · строки 395–395

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1476257"></a>

## UMovieSceneTrack::RemoveAllAnimationData

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 400 · function

```
void UMovieSceneTrack::RemoveAllAnimationData()
```

AST · строки 400–400

```
400 Пустое тело функции.
```

<a id="sym-1476258"></a>

## UMovieSceneTrack::SupportsMultipleRows

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 405 · function

```
bool UMovieSceneTrack::SupportsMultipleRows() const
```

AST · строки 405–408

```
407 Возвращает SupportedBlendTypes.Num() != 0
```

<a id="sym-1476259"></a>

## UMovieSceneTrack::SupportsEasing

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 410 · function

```
EMovieSceneTrackEasingSupportFlags UMovieSceneTrack::SupportsEasing(FMovieSceneSupportsEasingParams & Params) const
```

AST · строки 410–413

```
412 Возвращает SupportedBlendTypes.Num() > 0 ? EMovieSceneTrackEasingSupportFlags::All : EMovieSceneTrackEasingSupportFlags::None
```

<a id="sym-1476260"></a>

## UMovieSceneTrack::SetSectionToKey

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 418 · function

```
void UMovieSceneTrack::SetSectionToKey(UMovieSceneSection * InSection)
```

Границы Ctags · строки 418–418

```
418 Пустое тело функции.
```

<a id="sym-1476261"></a>

## UMovieSceneTrack::GetSectionToKey

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 423 · function

```
UMovieSceneSection * UMovieSceneTrack::GetSectionToKey() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 423–423

```
423 Возвращает nullptr
```

<a id="sym-1476262"></a>

## UMovieSceneTrack::GetMaxRowIndex

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 426 · prototype

```
int32 UMovieSceneTrack::GetMaxRowIndex() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469944)

Комментарий исходника

```
Gets the greatest row index of all the sections owned by this track.
```

<a id="sym-1476263"></a>

## UMovieSceneTrack::FixRowIndices

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 432 · prototype

```
bool UMovieSceneTrack::FixRowIndices()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469945)

Комментарий исходника

```
Updates the row indices of sections owned by this track so that all row indices which are used are consecutive with no gaps. 
@return Whether or not fixes were made.
```

<a id="sym-1476264"></a>

## UMovieSceneTrack::OnRowIndicesChanged

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 435 · prototype

```
void UMovieSceneTrack::OnRowIndicesChanged(const TMap<int32,int32> & NewToOldRowIndices)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469946)

Комментарий исходника

```
Called when row indices have been fixed up
```

<a id="sym-1476265"></a>

## UMovieSceneTrack::IsEvalDisabled

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 440 · prototype

```
bool UMovieSceneTrack::IsEvalDisabled(const bool bInCheckLocal=true) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469951)

Комментарий исходника

```
@return Whether evaluation of this track should be disabled due to deactive setting
```

<a id="sym-1476266"></a>

## UMovieSceneTrack::IsRowEvalDisabled

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 441 · prototype

```
bool UMovieSceneTrack::IsRowEvalDisabled(const int32 InRowIndex,const bool bInCheckLocal=true) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469952)

<a id="sym-1476267"></a>

## UMovieSceneTrack::SetEvalDisabled

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 446 · function

```
void UMovieSceneTrack::SetEvalDisabled(const bool bInEvalDisabled)
```

Выполняет присваивание bIsEvalDisabled из bInEvalDisabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 446–446

```
446 Записывает в bIsEvalDisabled значение bInEvalDisabled
```

<a id="sym-1476268"></a>

## UMovieSceneTrack::SetRowEvalDisabled

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 447 · prototype

```
void UMovieSceneTrack::SetRowEvalDisabled(const bool bInEvalDisabled,const int32 InRowIndex)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469953)

<a id="sym-1476269"></a>

## UMovieSceneTrack::IsLocalEvalDisabled

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 454 · function

```
bool UMovieSceneTrack::IsLocalEvalDisabled() const
```

AST · строки 454–454

```
454 Возвращает bIsLocalEvalDisabled
```

<a id="sym-1476270"></a>

## UMovieSceneTrack::IsLocalRowEvalDisabled

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 455 · prototype

```
bool UMovieSceneTrack::IsLocalRowEvalDisabled(const int32 InRowIndex) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469954)

<a id="sym-1476271"></a>

## UMovieSceneTrack::SetLocalEvalDisabled

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 460 · function

```
void UMovieSceneTrack::SetLocalEvalDisabled(const bool bInEvalDisabled)
```

Выполняет присваивание bIsLocalEvalDisabled из bInEvalDisabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 460–460

```
460 Записывает в bIsLocalEvalDisabled значение bInEvalDisabled
```

<a id="sym-1476272"></a>

## UMovieSceneTrack::SetLocalRowEvalDisabled

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 461 · prototype

```
void UMovieSceneTrack::SetLocalRowEvalDisabled(const bool bInEvalDisabled,int32 InRowIndex)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469955)

<a id="sym-1476273"></a>

## UMovieSceneTrack::FindTrackRowMetadata

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 468 · prototype

```
const FMovieSceneTrackRowMetadata * UMovieSceneTrack::FindTrackRowMetadata(int32 RowIndex) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469956)

Комментарий исходника

```
Returns a pointer to optional track row metadata at the given RowIndex, or nullptr if none exists.
```

<a id="sym-1476274"></a>

## UMovieSceneTrack::FindTrackRowMetadata

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 473 · prototype

```
FMovieSceneTrackRowMetadata * UMovieSceneTrack::FindTrackRowMetadata(int32 RowIndex)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469957)

Комментарий исходника

```
Returns a pointer to optional track row metadata at the given RowIndex, or nullptr if none exists;
```

<a id="sym-1476275"></a>

## UMovieSceneTrack::FindOrAddTrackRowMetadata

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 478 · prototype

```
FMovieSceneTrackRowMetadata & UMovieSceneTrack::FindOrAddTrackRowMetadata(int32 RowIndex)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469958)

Комментарий исходника

```
Returns a pointer to optional track row metadata at the given RowIndex, or nullptr if none exists;
```

<a id="sym-1476276"></a>

## UMovieSceneTrack::SupportsType

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 488 · prototype

```
bool UMovieSceneTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

Явное объявление · строки 488–488

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1476277"></a>

## UMovieSceneTrack::GetDecorationContainerForRow

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 491 · function

```
UMovieSceneDecorationContainerObject * UMovieSceneTrack::GetDecorationContainerForRow(int32 RowIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 491–491

```
491 Возвращает nullptr
```

<a id="sym-1476278"></a>

## UMovieSceneTrack::FSectionParameter::FSectionParameter

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 496 · function

```
UMovieSceneTrack::FSectionParameter::FSectionParameter(UMovieSceneSection & InSection)
```

AST · строки 496–496

```
496 Инициализирует — : Section(&InSection)
496 Пустое тело функции.
```

<a id="sym-1476279"></a>

## UMovieSceneTrack::FSectionIndexParameter::FSectionIndexParameter

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 501 · function

```
UMovieSceneTrack::FSectionIndexParameter::FSectionIndexParameter(int32 InSectionIndex)
```

AST · строки 501–501

```
501 Инициализирует — : SectionIndex(InSectionIndex)
501 Пустое тело функции.
```

<a id="sym-1476280"></a>

## UMovieSceneTrack::AddSection

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 510 · prototype

```
void UMovieSceneTrack::AddSection(FSectionParameter Section)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469933)

Комментарий исходника

```
Add a section to this track.

@param Section The section to add.
```

<a id="sym-1476281"></a>

## UMovieSceneTrack::RemoveSection

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 517 · prototype

```
void UMovieSceneTrack::RemoveSection(FSectionParameter Section)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469934)

Комментарий исходника

```
Removes a section from this track.

@param Section The section to remove.
```

<a id="sym-1476282"></a>

## UMovieSceneTrack::RemoveSectionAt

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 524 · prototype

```
void UMovieSceneTrack::RemoveSectionAt(FSectionIndexParameter SectionIndex)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469935)

Комментарий исходника

```
Removes a section from this track at a particular index

@param SectionIndex The section index to remove.
```

<a id="sym-1476283"></a>

## UMovieSceneTrack::CreateNewSection

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 532 · prototype

```
class:UMovieSceneSection * UMovieSceneTrack::CreateNewSection()
```

Явное объявление · строки 532–532

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1476284"></a>

## UMovieSceneTrack::GetAllSections

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 539 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneTrack::GetAllSections() const
```

Явное объявление · строки 539–539

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1476285"></a>

## UMovieSceneTrack::HasSection

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 547 · prototype

```
bool UMovieSceneTrack::HasSection(const UMovieSceneSection & Section) const
```

Явное объявление · строки 547–547

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1476286"></a>

## UMovieSceneTrack::OnSectionAddedImpl

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 551 · function

```
void UMovieSceneTrack::OnSectionAddedImpl(UMovieSceneSection * Section)
```

AST · строки 551–553

```
552 Пустое тело функции.
```

<a id="sym-1476287"></a>

## UMovieSceneTrack::OnSectionRemovedImpl

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 555 · function

```
void UMovieSceneTrack::OnSectionRemovedImpl(UMovieSceneSection * Section)
```

AST · строки 555–557

```
556 Пустое тело функции.
```

<a id="sym-1476288"></a>

## UMovieSceneTrack::GetCookOptimizationFlags

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 567 · prototype

```
ECookOptimizationFlags UMovieSceneTrack::GetCookOptimizationFlags() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469947)

Комментарий исходника

```
Called when this track's movie scene is being cooked to determine if/how this track should be cooked.
@return ECookOptimizationFlags detailing how to optimize this track
```

<a id="sym-1476289"></a>

## UMovieSceneTrack::RemoveForCook

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 572 · prototype

```
void UMovieSceneTrack::RemoveForCook()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469948)

Комментарий исходника

```
Called when this track should be removed for cooking
```

<a id="sym-1476290"></a>

## UMovieSceneTrack::RemoveMutedTracksOnCook

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 574 · prototype

```
bool UMovieSceneTrack::RemoveMutedTracksOnCook()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469949)

<a id="sym-1476291"></a>

## UMovieSceneTrack::GetDisplayName

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 585 · prototype

```
FText UMovieSceneTrack::GetDisplayName() const
```

Явное объявление · строки 585–585

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1476292"></a>

## UMovieSceneTrack::GetTrackRowDisplayName

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 592 · function

```
FText UMovieSceneTrack::GetTrackRowDisplayName(int32 RowIndex) const
```

AST · строки 592–592

```
592 Возвращает FText::FromString(TEXT("Unnamed Track"))
```

<a id="sym-1476293"></a>

## UMovieSceneTrack::GetDisplayNameToolTipText

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 599 · function

```
FText UMovieSceneTrack::GetDisplayNameToolTipText(const FMovieSceneLabelParams & LabelParams) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–599

```
599 Возвращает FText::GetEmpty()
```

<a id="sym-1476294"></a>

## UMovieSceneTrack::GetLabelColor

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 606 · function

```
FSlateColor UMovieSceneTrack::GetLabelColor(const FMovieSceneLabelParams & LabelParams) const
```

Возвращает результат FSlateColor::UseForeground без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–606

```
606 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1476295"></a>

## UMovieSceneTrack::GetColorTint

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 613 · function

```
const FColor & UMovieSceneTrack::GetColorTint() const
```

Границы Ctags · строки 613–616

```
615 Возвращает TrackTint
```

<a id="sym-1476296"></a>

## UMovieSceneTrack::SetColorTint

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 623 · function

```
void UMovieSceneTrack::SetColorTint(const FColor & InTrackTint)
```

Выполняет присваивание TrackTint из InTrackTint. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 623–626

```
625 Записывает в TrackTint значение InTrackTint
```

<a id="sym-1476297"></a>

## UMovieSceneTrack::GetSortingOrder

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 631 · function

```
int32 UMovieSceneTrack::GetSortingOrder() const
```

AST · строки 631–634

```
633 Возвращает SortingOrder
```

<a id="sym-1476298"></a>

## UMovieSceneTrack::SetSortingOrder

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 641 · function

```
void UMovieSceneTrack::SetSortingOrder(const int32 InSortingOrder)
```

Выполняет присваивание SortingOrder из InSortingOrder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 641–644

```
643 Записывает в SortingOrder значение InSortingOrder
```

<a id="sym-1476299"></a>

## UMovieSceneTrack::SupportsDefaultSections

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 649 · function

```
bool UMovieSceneTrack::SupportsDefaultSections() const
```

AST · строки 649–652

```
651 Возвращает bSupportsDefaultSections
```

<a id="sym-1476300"></a>

## UMovieSceneTrack::SupportsConditions

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 657 · function

```
bool UMovieSceneTrack::SupportsConditions() const
```

AST · строки 657–660

```
659 Возвращает bSupportsConditions
```

<a id="sym-1476301"></a>

## UMovieSceneTrack::GetAllConditions

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 665 · prototype

```
TArray<UMovieSceneCondition * > UMovieSceneTrack::GetAllConditions()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469950)

Комментарий исходника

```
Returns an array of all conditions on track, track row, or section
```

<a id="sym-1476302"></a>

## UMovieSceneTrack::OnSectionMoved

Source/Runtime/MovieScene/Public/MovieSceneTrack.h, строка 698 · function

```
EMovieSceneSectionMovedResult UMovieSceneTrack::OnSectionMoved(UMovieSceneSection & Section,const FMovieSceneSectionMovedParams & Params)
```

AST · строки 698–701

```
700 Возвращает EMovieSceneSectionMovedResult::None
```

<a id="sym-1476303"></a>

## FMovieSceneTrackEvaluationField::Reset

Source/Runtime/MovieScene/Public/MovieSceneTrackEvaluationField.h, строка 50 · function

```
void FMovieSceneTrackEvaluationField::Reset(int32 NumExpected=0)
```

Передаёт управление Entries.Reset с аргументами NumExpected. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает Entries.Reset(NumExpected)
```

<a id="sym-1476304"></a>

## FMovieSceneTrackEvaluationData::FMovieSceneTrackEvaluationData

Source/Runtime/MovieScene/Public/MovieSceneTrackEvaluationField.h, строка 61 · function

```
FMovieSceneTrackEvaluationData::FMovieSceneTrackEvaluationData()
```

AST · строки 61–65

```
62 Инициализирует — : ForcedTime(TNumericLimits<int32>::Lowest()) , SortOrder(0) , Flags(ESectionEvaluationFlags::None)
65 Пустое тело функции.
```

<a id="sym-1476305"></a>

## FMovieSceneTrackEvaluationData::FromSection

Source/Runtime/MovieScene/Public/MovieSceneTrackEvaluationField.h, строка 67 · prototype

```
FMovieSceneTrackEvaluationData FMovieSceneTrackEvaluationData::FromSection(UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469966)

<a id="sym-1476306"></a>

## FMovieSceneTrackEvaluationData::FromTrack

Source/Runtime/MovieScene/Public/MovieSceneTrackEvaluationField.h, строка 69 · prototype

```
FMovieSceneTrackEvaluationData FMovieSceneTrackEvaluationData::FromTrack(UMovieSceneTrack * InTrack)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469967)

<a id="sym-1476307"></a>

## FMovieSceneTrackEvaluationData::SetFlags

Source/Runtime/MovieScene/Public/MovieSceneTrackEvaluationField.h, строка 71 · function

```
FMovieSceneTrackEvaluationData & FMovieSceneTrackEvaluationData::SetFlags(ESectionEvaluationFlags InFlags)
```

Границы Ctags · строки 71–75

```
73 Записывает в Flags значение InFlags
74 Возвращает *this
```

<a id="sym-1476308"></a>

## FMovieSceneTrackEvaluationData::Sort

Source/Runtime/MovieScene/Public/MovieSceneTrackEvaluationField.h, строка 77 · function

```
FMovieSceneTrackEvaluationData & FMovieSceneTrackEvaluationData::Sort(int16 InSortOrder)
```

Границы Ctags · строки 77–81

```
79 Записывает в SortOrder значение InSortOrder
80 Возвращает *this
```

<a id="sym-1476309"></a>

## UE::MovieScene::FTransformTimeParams::FTransformTimeParams

Source/Runtime/MovieScene/Public/MovieSceneTransformTypes.h, строка 34 · function

```
UE::MovieScene::FTransformTimeParams::FTransformTimeParams()
```

AST · строки 34–38

```
35 Инициализирует — : Breadcrumbs(nullptr) , CycleCount(nullptr) , bIgnoreClamps(false)
38 Пустое тело функции.
```

<a id="sym-1476310"></a>

## UE::MovieScene::FTransformTimeParams::HarvestBreadcrumbs

Source/Runtime/MovieScene/Public/MovieSceneTransformTypes.h, строка 44 · prototype

```
FTransformTimeParams & UE::MovieScene::FTransformTimeParams::HarvestBreadcrumbs(FMovieSceneTransformBreadcrumbs & OutBreadcrumbs)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469003)

Комментарий исходника

```
Instruct the algorithm to add breadcrumbs to the specified container as it performs the transformation
@note: this function will empty the breadcrumbs
```

<a id="sym-1476311"></a>

## UE::MovieScene::FTransformTimeParams::AppendBreadcrumbs

Source/Runtime/MovieScene/Public/MovieSceneTransformTypes.h, строка 50 · prototype

```
FTransformTimeParams & UE::MovieScene::FTransformTimeParams::AppendBreadcrumbs(FMovieSceneTransformBreadcrumbs & OutBreadcrumbs)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469004)

Комментарий исходника

```
Instruct the algorithm to add breadcrumbs to the specified container as it performs the transformation
@note: this function will not empty the breadcrumbs, allowing the callsite to append paths of breadcrumbs together
```

<a id="sym-1476312"></a>

## UE::MovieScene::FTransformTimeParams::TrackCycleCounts

Source/Runtime/MovieScene/Public/MovieSceneTransformTypes.h, строка 55 · prototype

```
FTransformTimeParams & UE::MovieScene::FTransformTimeParams::TrackCycleCounts(TOptional<int32> * OutCycleCounter)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469005)

Комментарий исходника

```
Instruct the algorithm to track the cycle counts
```

<a id="sym-1476313"></a>

## UE::MovieScene::FTransformTimeParams::IgnoreClamps

Source/Runtime/MovieScene/Public/MovieSceneTransformTypes.h, строка 60 · prototype

```
FTransformTimeParams & UE::MovieScene::FTransformTimeParams::IgnoreClamps()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469006)

Комментарий исходника

```
Ignore clamping operations while transforming the time.
```

<a id="sym-1476314"></a>

## UE::MovieScene::FInverseTransformTimeParams::FInverseTransformTimeParams

Source/Runtime/MovieScene/Public/MovieSceneTransformTypes.h, строка 79 · function

```
UE::MovieScene::FInverseTransformTimeParams::FInverseTransformTimeParams()
```

AST · строки 79–81

```
80 Инициализирует — : Flags(EInverseEvaluateFlags::AnyDirection | EInverseEvaluateFlags::Cycle)
81 Пустое тело функции.
```

<a id="sym-1476315"></a>

## UE::MovieScene::FInverseTransformTimeParams::FInverseTransformTimeParams

Source/Runtime/MovieScene/Public/MovieSceneTransformTypes.h, строка 83 · function

```
UE::MovieScene::FInverseTransformTimeParams::FInverseTransformTimeParams(EInverseEvaluateFlags InFlags)
```

AST · строки 83–85

```
84 Инициализирует — : Flags(InFlags)
85 Пустое тело функции.
```

<a id="sym-1476316"></a>

## UMovieSceneBindingLifetimeSection::UMovieSceneBindingLifetimeSection

Source/Runtime/MovieScene/Public/Sections/MovieSceneBindingLifetimeSection.h, строка 21 · prototype

```
UMovieSceneBindingLifetimeSection::UMovieSceneBindingLifetimeSection(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469968)

<a id="sym-1476317"></a>

## UMovieSceneBindingLifetimeSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieScene/Public/Sections/MovieSceneBindingLifetimeSection.h, строка 23 · prototype

```
bool UMovieSceneBindingLifetimeSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469970)

<a id="sym-1476318"></a>

## UMovieSceneBindingLifetimeSection::ImportEntityImpl

Source/Runtime/MovieScene/Public/Sections/MovieSceneBindingLifetimeSection.h, строка 24 · prototype

```
void UMovieSceneBindingLifetimeSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469969)

<a id="sym-1476319"></a>

## UMovieSceneBindingLifetimeSection::ExternalPopulateEvaluationField

Source/Runtime/MovieScene/Public/Sections/MovieSceneBindingLifetimeSection.h, строка 25 · prototype

```
void UMovieSceneBindingLifetimeSection::ExternalPopulateEvaluationField(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469971)

<a id="sym-1476320"></a>

## UMovieSceneBoolSection::GetChannel

Source/Runtime/MovieScene/Public/Sections/MovieSceneBoolSection.h, строка 36 · function

```
FMovieSceneBoolChannel & UMovieSceneBoolSection::GetChannel()
```

Границы Ctags · строки 36–36

```
36 Возвращает BoolCurve
```

<a id="sym-1476321"></a>

## UMovieSceneBoolSection::GetChannel

Source/Runtime/MovieScene/Public/Sections/MovieSceneBoolSection.h, строка 37 · function

```
const FMovieSceneBoolChannel & UMovieSceneBoolSection::GetChannel() const
```

Границы Ctags · строки 37–37

```
37 Возвращает BoolCurve
```

<a id="sym-1476322"></a>

## UMovieSceneBoolSection::PostEditImport

Source/Runtime/MovieScene/Public/Sections/MovieSceneBoolSection.h, строка 42 · prototype

```
UE_API void UMovieSceneBoolSection::PostEditImport()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469977)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-1476323"></a>

## UMovieSceneBoolSection::PostLoad

Source/Runtime/MovieScene/Public/Sections/MovieSceneBoolSection.h, строка 43 · prototype

```
UE_API void UMovieSceneBoolSection::PostLoad()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469978)

<a id="sym-1476324"></a>

## UMovieSceneBoolSection::ReconstructChannelProxy

Source/Runtime/MovieScene/Public/Sections/MovieSceneBoolSection.h, строка 50 · prototype

```
UE_API void UMovieSceneBoolSection::ReconstructChannelProxy()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469975)

Комментарий исходника

```
Update the channel proxy to ensure it has the correct flags and pointers
```

<a id="sym-1476325"></a>

## UMovieSceneBoolSection::SetIsExternallyInverted

Source/Runtime/MovieScene/Public/Sections/MovieSceneBoolSection.h, строка 63 · prototype

```
UE_API void UMovieSceneBoolSection::SetIsExternallyInverted(bool bInIsExternallyInverted)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469973)

Комментарий исходника

```
Set a flag indicating that the actual property that this bool represents is the opposite of the values stored in this section
```

<a id="sym-1476326"></a>

## UMovieSceneBoolSection::Serialize

Source/Runtime/MovieScene/Public/Sections/MovieSceneBoolSection.h, строка 68 · prototype

```
UE_API void UMovieSceneBoolSection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469974)

Комментарий исходника

```
Overloaded serializer to ensure that the channel proxy is updated correctly on load and duplicate
```

<a id="sym-1476327"></a>

## UMovieSceneHookSection::UMovieSceneHookSection

Source/Runtime/MovieScene/Public/Sections/MovieSceneHookSection.h, строка 36 · prototype

```
UMovieSceneHookSection::UMovieSceneHookSection(const FObjectInitializer &)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469979)

<a id="sym-1476328"></a>

## UMovieSceneHookSection::GetTriggerTimes

Source/Runtime/MovieScene/Public/Sections/MovieSceneHookSection.h, строка 38 · function

```
TArrayView<const FFrameNumber> UMovieSceneHookSection::GetTriggerTimes() const
```

AST · строки 38–38

```
38 Возвращает TArrayView<const FFrameNumber>()
```

<a id="sym-1476329"></a>

## UMovieSceneHookSection::ImportEntityImpl

Source/Runtime/MovieScene/Public/Sections/MovieSceneHookSection.h, строка 52 · prototype

```
void UMovieSceneHookSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469982)

<a id="sym-1476330"></a>

## UMovieSceneHookSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieScene/Public/Sections/MovieSceneHookSection.h, строка 53 · prototype

```
bool UMovieSceneHookSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469983)

<a id="sym-1476331"></a>

## UMovieSceneHookSection::ImportRangedEntity

Source/Runtime/MovieScene/Public/Sections/MovieSceneHookSection.h, строка 55 · prototype

```
void UMovieSceneHookSection::ImportRangedEntity(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469980)

<a id="sym-1476332"></a>

## UMovieSceneHookSection::ImportTriggerEntity

Source/Runtime/MovieScene/Public/Sections/MovieSceneHookSection.h, строка 56 · prototype

```
void UMovieSceneHookSection::ImportTriggerEntity(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469981)

<a id="sym-1476333"></a>

## FMovieSceneSectionTimingParametersSeconds::MakeTransform

Source/Runtime/MovieScene/Public/Sections/MovieSceneSectionTimingParameters.h, строка 82 · prototype

```
FMovieSceneSequenceTransform FMovieSceneSectionTimingParametersSeconds::MakeTransform(const FFrameRate & OuterFrameRate,const TRange<FFrameNumber> & OuterRange,double SourceDuration,double InnerPlayRate) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469984)

Комментарий исходника

```
Make a transform out of these parameters
```

<a id="sym-1476334"></a>

## FMovieSceneSectionTimingParametersSeconds::AddOffset

Source/Runtime/MovieScene/Public/Sections/MovieSceneSectionTimingParameters.h, строка 87 · prototype

```
void FMovieSceneSectionTimingParametersSeconds::AddOffset(FMovieSceneSequenceTransform & Transform,const FFrameTime & Offset) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469985)

Комментарий исходника

```
Helpers
```

<a id="sym-1476335"></a>

## FMovieSceneSectionTimingParametersSeconds::AddPositionInOuterAsOffset

Source/Runtime/MovieScene/Public/Sections/MovieSceneSectionTimingParameters.h, строка 89 · prototype

```
void FMovieSceneSectionTimingParametersSeconds::AddPositionInOuterAsOffset(FMovieSceneSequenceTransform & Transform,const TRange<FFrameNumber> & OuterRange) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469986)

<a id="sym-1476336"></a>

## FMovieSceneSectionTimingParametersSeconds::AddPlayRate

Source/Runtime/MovieScene/Public/Sections/MovieSceneSectionTimingParameters.h, строка 91 · prototype

```
void FMovieSceneSectionTimingParametersSeconds::AddPlayRate(FMovieSceneSequenceTransform & Transform) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469987)

<a id="sym-1476337"></a>

## FMovieSceneSectionTimingParametersSeconds::AddFrameRateConversion

Source/Runtime/MovieScene/Public/Sections/MovieSceneSectionTimingParameters.h, строка 93 · prototype

```
void FMovieSceneSectionTimingParametersSeconds::AddFrameRateConversion(FMovieSceneSequenceTransform & Transform,const FFrameRate & OuterFrameRate,const FFrameRate & InnerFrameRate) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469988)

<a id="sym-1476338"></a>

## FMovieSceneSectionTimingParametersSeconds::AddInnerStartOffset

Source/Runtime/MovieScene/Public/Sections/MovieSceneSectionTimingParameters.h, строка 95 · prototype

```
void FMovieSceneSectionTimingParametersSeconds::AddInnerStartOffset(FMovieSceneSequenceTransform & Transform,const FFrameTime & Offset) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469989)

<a id="sym-1476339"></a>

## FMovieSceneSectionTimingParametersSeconds::AddLoopingOrClampingAndReverse

Source/Runtime/MovieScene/Public/Sections/MovieSceneSectionTimingParameters.h, строка 97 · prototype

```
void FMovieSceneSectionTimingParametersSeconds::AddLoopingOrClampingAndReverse(FMovieSceneSequenceTransform & Result,const double Duration,const double Offset) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469990)

<a id="sym-1476340"></a>

## FMovieSceneSectionTimingParametersSeconds::AddPositionInOuterAsOffset

Source/Runtime/MovieScene/Public/Sections/MovieSceneSectionTimingParameters.h, строка 103 · function

```
void FMovieSceneSectionTimingParametersSeconds::AddPositionInOuterAsOffset(FMovieSceneSequenceTransform & Transform,const FFrameTime & Offset) const
```

Передаёт управление AddOffset с аргументами Transform, Offset. Сам вызов записан как отдельная инструкция.

AST · строки 103–103

```
103 Вызывает AddOffset(Transform, Offset)
```

<a id="sym-1476341"></a>

## FMovieSceneSectionTimingParametersFrames::MakeTransform

Source/Runtime/MovieScene/Public/Sections/MovieSceneSectionTimingParameters.h, строка 175 · prototype

```
FMovieSceneSequenceTransform FMovieSceneSectionTimingParametersFrames::MakeTransform(const FFrameRate & OuterFrameRate,const TRange<FFrameNumber> & OuterRange,const FFrameRate & InnerFrameRate,const TRange<FFrameNumber> & InnerRange) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469991)

Комментарий исходника

```
Make a transform out of these parameters
```

<a id="sym-1476342"></a>

## FMovieSceneSectionTimingParametersFrames::AddOffset

Source/Runtime/MovieScene/Public/Sections/MovieSceneSectionTimingParameters.h, строка 180 · prototype

```
void FMovieSceneSectionTimingParametersFrames::AddOffset(FMovieSceneSequenceTransform & Transform,const FFrameTime & Offset) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469992)

Комментарий исходника

```
Helpers
```

<a id="sym-1476343"></a>

## FMovieSceneSectionTimingParametersFrames::AddPositionInOuterAsOffset

Source/Runtime/MovieScene/Public/Sections/MovieSceneSectionTimingParameters.h, строка 182 · prototype

```
void FMovieSceneSectionTimingParametersFrames::AddPositionInOuterAsOffset(FMovieSceneSequenceTransform & Transform,const TRange<FFrameNumber> & OuterRange) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469993)

<a id="sym-1476344"></a>

## FMovieSceneSectionTimingParametersFrames::AddPlayRate

Source/Runtime/MovieScene/Public/Sections/MovieSceneSectionTimingParameters.h, строка 184 · prototype

```
void FMovieSceneSectionTimingParametersFrames::AddPlayRate(FMovieSceneSequenceTransform & Transform) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469994)

<a id="sym-1476345"></a>

## FMovieSceneSectionTimingParametersFrames::AddFrameRateConversion

Source/Runtime/MovieScene/Public/Sections/MovieSceneSectionTimingParameters.h, строка 186 · prototype

```
void FMovieSceneSectionTimingParametersFrames::AddFrameRateConversion(FMovieSceneSequenceTransform & Transform,const FFrameRate & OuterFrameRate,const FFrameRate & InnerFrameRate) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469995)

<a id="sym-1476346"></a>

## FMovieSceneSectionTimingParametersFrames::AddInnerStartOffset

Source/Runtime/MovieScene/Public/Sections/MovieSceneSectionTimingParameters.h, строка 188 · prototype

```
void FMovieSceneSectionTimingParametersFrames::AddInnerStartOffset(FMovieSceneSequenceTransform & Transform,const FFrameTime & Offset) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469996)

<a id="sym-1476347"></a>

## FMovieSceneSectionTimingParametersFrames::AddLoopingOrClampingAndReverse

Source/Runtime/MovieScene/Public/Sections/MovieSceneSectionTimingParameters.h, строка 190 · prototype

```
void FMovieSceneSectionTimingParametersFrames::AddLoopingOrClampingAndReverse(FMovieSceneSequenceTransform & Result,const FFrameNumber & Duration,const FFrameNumber & Offset) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469997)

<a id="sym-1476348"></a>

## FMovieSceneSectionTimingParametersFrames::AddPositionInOuterAsOffset

Source/Runtime/MovieScene/Public/Sections/MovieSceneSectionTimingParameters.h, строка 196 · function

```
void FMovieSceneSectionTimingParametersFrames::AddPositionInOuterAsOffset(FMovieSceneSequenceTransform & Transform,const FFrameTime & Offset) const
```

Передаёт управление AddOffset с аргументами Transform, Offset. Сам вызов записан как отдельная инструкция.

AST · строки 196–196

```
196 Вызывает AddOffset(Transform, Offset)
```

<a id="sym-1476349"></a>

## UMovieSceneSpawnSection::UMovieSceneSpawnSection

Source/Runtime/MovieScene/Public/Sections/MovieSceneSpawnSection.h, строка 30 · prototype

```
UMovieSceneSpawnSection::UMovieSceneSpawnSection(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469998)

<a id="sym-1476350"></a>

## UMovieSceneSpawnSection::ImportEntityImpl

Source/Runtime/MovieScene/Public/Sections/MovieSceneSpawnSection.h, строка 32 · prototype

```
void UMovieSceneSpawnSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469999)

<a id="sym-1476351"></a>

## UMovieSceneSpawnSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieScene/Public/Sections/MovieSceneSpawnSection.h, строка 33 · prototype

```
bool UMovieSceneSpawnSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1470.md#sym-1470000)

<a id="sym-1476352"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 55 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSequenceChanged,UMovieSceneSequence *)
```

Явное объявление · строки 55–55

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSequenceChanged,UMovieSceneSequence *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1476353"></a>

## FMovieSceneSubSectionOriginOverrideMask::FMovieSceneSubSectionOriginOverrideMask

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 71 · function

```
FMovieSceneSubSectionOriginOverrideMask::FMovieSceneSubSectionOriginOverrideMask()
```

AST · строки 71–73

```
72 Инициализирует — : Mask(0)
73 Пустое тело функции.
```

<a id="sym-1476354"></a>

## FMovieSceneSubSectionOriginOverrideMask::FMovieSceneSubSectionOriginOverrideMask

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 75 · function

```
FMovieSceneSubSectionOriginOverrideMask::FMovieSceneSubSectionOriginOverrideMask(EMovieSceneTransformChannel Channels)
```

AST · строки 75–77

```
76 Инициализирует — : Mask((__underlying_type(EMovieSceneTransformChannel))Channels)
77 Пустое тело функции.
```

<a id="sym-1476355"></a>

## FMovieSceneSubSectionOriginOverrideMask::GetChannels

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 79 · function

```
EMovieSceneTransformChannel FMovieSceneSubSectionOriginOverrideMask::GetChannels() const
```

AST · строки 79–82

```
81 Возвращает (EMovieSceneTransformChannel) Mask
```

<a id="sym-1476356"></a>

## UMovieSceneSubSection::UMovieSceneSubSection

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 102 · prototype

```
UMovieSceneSubSection::UMovieSceneSubSection(const FObjectInitializer & ObjInitializer)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470011)

Комментарий исходника

```
Object constructor.
```

<a id="sym-1476357"></a>

## UMovieSceneSubSection::GetSequence

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 111 · prototype

```
UMovieSceneSequence * UMovieSceneSubSection::GetSequence() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470030)

Комментарий исходника

```
Get the sequence that is assigned to this section.

@return The sequence.
@see SetSequence
```

<a id="sym-1476358"></a>

## UMovieSceneSubSection::GetPathNameInMovieScene

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 116 · prototype

```
FString UMovieSceneSubSection::GetPathNameInMovieScene() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470024)

Комментарий исходника

```
Get the path name to this sub section from the outer moviescene
```

<a id="sym-1476359"></a>

## UMovieSceneSubSection::GetSequenceID

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 121 · prototype

```
FMovieSceneSequenceID UMovieSceneSubSection::GetSequenceID() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470025)

Комментарий исходника

```
Get this sub section's sequence ID
```

<a id="sym-1476360"></a>

## UMovieSceneSubSection::GenerateSubSequenceData

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 124 · prototype

```
FMovieSceneSubSequenceData UMovieSceneSubSection::GenerateSubSequenceData(const FSubSequenceInstanceDataParams & Params) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470041)

Комментарий исходника

```
Generate subsequence data
```

<a id="sym-1476361"></a>

## UMovieSceneSubSection::OuterToInnerTransform

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 131 · prototype

```
FMovieSceneSequenceTransform UMovieSceneSubSection::OuterToInnerTransform() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470015)

Комментарий исходника

```
Gets the transform that converts time from this section's time-base to its inner sequence's
```

<a id="sym-1476362"></a>

## UMovieSceneSubSection::OuterToInnerTransform_NoInnerTimeWarp

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 136 · prototype

```
FMovieSceneSequenceTransform UMovieSceneSubSection::OuterToInnerTransform_NoInnerTimeWarp() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470014)

Комментарий исходника

```
Gets the transform that converts time from this section's time-base to its inner sequence's
```

<a id="sym-1476363"></a>

## UMovieSceneSubSection::AppendInnerTimeWarpTransform

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 141 · prototype

```
void UMovieSceneSubSection::AppendInnerTimeWarpTransform(FMovieSceneSequenceTransform & OutTransform) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470016)

Комментарий исходника

```
Gets the transform that converts time from this section's time-base to its inner sequence's
```

<a id="sym-1476364"></a>

## UMovieSceneSubSection::GetValidatedInnerPlaybackRange

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 148 · prototype

```
bool UMovieSceneSubSection::GetValidatedInnerPlaybackRange(TRange<FFrameNumber> & OutInnerPlaybackRange) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470017)

Комментарий исходника

```
Gets the playrange of the inner sequence, in the inner sequence's time space, trimmed with any start/end offsets,
and validated to make sure we get at least a 1-frame long playback range (e.g. in the case where excessive
trimming results in an invalid range).
```

<a id="sym-1476365"></a>

## UMovieSceneSubSection::GetValidatedInnerPlaybackRange

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 153 · prototype

```
TRange<FFrameNumber> UMovieSceneSubSection::GetValidatedInnerPlaybackRange(const FMovieSceneSectionParameters & SubSectionParameters,const UMovieScene & InnerMovieScene)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470023)

Комментарий исходника

```
Helper function used by the above method, but accessible for other uses like track editors.
```

<a id="sym-1476366"></a>

## UMovieSceneSubSection::SetSequence

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 162 · prototype

```
void UMovieSceneSubSection::SetSequence(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470029)

Комментарий исходника

```
Sets the sequence played by this section.

@param Sequence The sequence to play.
@see GetSequence
```

<a id="sym-1476367"></a>

## UMovieSceneSubSection::GetMask

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 168 · prototype

```
FMovieSceneSubSectionOriginOverrideMask UMovieSceneSubSection::GetMask() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470018)

Комментарий исходника

```
Gets the channel mask for the subsection origin overrides. 
@return The mask with bit flags for each enabled channel.
```

<a id="sym-1476368"></a>

## UMovieSceneSubSection::SetMask

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 174 · prototype

```
void UMovieSceneSubSection::SetMask(EMovieSceneTransformChannel MovieSceneTransformChannel)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470019)

Комментарий исходника

```
Sets the channel mask for the subsection origin overrides.
@param MovieSceneTransformChannel the new mask.
```

<a id="sym-1476369"></a>

## UMovieSceneSubSection::SetKeyPreviewPosition

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 182 · prototype

```
void UMovieSceneSubSection::SetKeyPreviewPosition(TOptional<FVector> InPosition)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470020)

Комментарий исходника

```
Sets the external Position for controlling the transform origin in the level editor through the edtior mode's gizmo
@param InPosition An optional vector specifying the gizmo's current location
@see FSubTrackEditorMode
```

<a id="sym-1476370"></a>

## UMovieSceneSubSection::SetKeyPreviewRotation

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 189 · prototype

```
void UMovieSceneSubSection::SetKeyPreviewRotation(TOptional<FRotator> InRotation)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470021)

Комментарий исходника

```
Sets the external rotation for controlling the transform origin in the level editor through the edtior mode's gizmo
@param InRotation An optional vector specifying the gizmo's current location
@see FSubTrackEditorMode
```

<a id="sym-1476371"></a>

## UMovieSceneSubSection::GetKeyPreviewPosition

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 192 · function

```
TOptional<FVector> UMovieSceneSubSection::GetKeyPreviewPosition() const
```

AST · строки 192–192

```
192 Возвращает KeyPreviewPosition
```

<a id="sym-1476372"></a>

## UMovieSceneSubSection::GetKeyPreviewRotation

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 195 · function

```
TOptional<FRotator> UMovieSceneSubSection::GetKeyPreviewRotation() const
```

AST · строки 195–195

```
195 Возвращает KeyPreviewRotation
```

<a id="sym-1476373"></a>

## UMovieSceneSubSection::ResetKeyPreviewRotationAndLocation

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 198 · prototype

```
void UMovieSceneSubSection::ResetKeyPreviewRotationAndLocation()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470022)

Комментарий исходника

```
Resets the optional values for the gizmo's position and rotation
```

<a id="sym-1476374"></a>

## UMovieSceneSubSection::PostLoad

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 201 · prototype

```
void UMovieSceneSubSection::PostLoad()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470026)

<a id="sym-1476375"></a>

## UMovieSceneSubSection::PreEditChange

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 204 · prototype

```
void UMovieSceneSubSection::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470033)

<a id="sym-1476376"></a>

## UMovieSceneSubSection::PostEditChangeProperty

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 205 · prototype

```
void UMovieSceneSubSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470034)

<a id="sym-1476377"></a>

## UMovieSceneSubSection::OnSequenceChanged

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 208 · function

```
FOnSequenceChanged & UMovieSceneSubSection::OnSequenceChanged()
```

Границы Ctags · строки 208–208

```
208 Возвращает OnSequenceChangedDelegate
```

<a id="sym-1476378"></a>

## UMovieSceneSubSection::IsTransformOriginEditable

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 210 · prototype

```
bool UMovieSceneSubSection::IsTransformOriginEditable() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470042)

<a id="sym-1476379"></a>

## UMovieSceneSubSection::MapTimeToSectionFrame

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 213 · prototype

```
FFrameNumber UMovieSceneSubSection::MapTimeToSectionFrame(FFrameTime InPosition) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470043)

<a id="sym-1476380"></a>

## UMovieSceneSubSection::HasAnyChannelData

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 214 · prototype

```
bool UMovieSceneSubSection::HasAnyChannelData() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470044)

<a id="sym-1476381"></a>

## UMovieSceneSubSection::GetNetworkMask

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 216 · function

```
EMovieSceneServerClientMask UMovieSceneSubSection::GetNetworkMask() const
```

AST · строки 216–219

```
218 Возвращает (EMovieSceneServerClientMask)NetworkMask
```

<a id="sym-1476382"></a>

## UMovieSceneSubSection::SetNetworkMask

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 221 · function

```
void UMovieSceneSubSection::SetNetworkMask(EMovieSceneServerClientMask InNetworkMask)
```

AST · строки 221–224

```
223 Записывает в NetworkMask значение (uint8)InNetworkMask
```

<a id="sym-1476383"></a>

## UMovieSceneSubSection::DeleteChannels

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 226 · prototype

```
void UMovieSceneSubSection::DeleteChannels(TArrayView<const FName> ChannelNames)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470012)

<a id="sym-1476384"></a>

## UMovieSceneSubSection::GetTranslationPropertyName

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 228 · function

```
const FName UMovieSceneSubSection::GetTranslationPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMovieSceneSubSection, Translation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает GET_MEMBER_NAME_CHECKED(UMovieSceneSubSection, Translation)
```

<a id="sym-1476385"></a>

## UMovieSceneSubSection::GetRotationPropertyName

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 233 · function

```
const FName UMovieSceneSubSection::GetRotationPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMovieSceneSubSection, Rotation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает GET_MEMBER_NAME_CHECKED(UMovieSceneSubSection, Rotation)
```

<a id="sym-1476386"></a>

## UMovieSceneSubSection::GetAutoSizeRange

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 241 · prototype

```
TOptional<TRange<FFrameNumber>> UMovieSceneSubSection::GetAutoSizeRange() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470035)

Комментарий исходника

```
~ UMovieSceneSection interface
```

<a id="sym-1476387"></a>

## UMovieSceneSubSection::TrimSection

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 242 · prototype

```
void UMovieSceneSubSection::TrimSection(FQualifiedFrameTime TrimTime,bool bTrimLeft,bool bDeleteKeys)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470036)

<a id="sym-1476388"></a>

## UMovieSceneSubSection::GetOffsetTime

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 243 · function

```
TOptional<FFrameTime> UMovieSceneSubSection::GetOffsetTime() const
```

AST · строки 243–243

```
243 Возвращает TOptional<FFrameTime>(FFrameTime(Parameters.StartFrameOffset))
```

<a id="sym-1476389"></a>

## UMovieSceneSubSection::GetSnapTimes

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 244 · prototype

```
void UMovieSceneSubSection::GetSnapTimes(TArray<FFrameNumber> & OutSnapTimes,bool bGetSectionBorders) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470037)

<a id="sym-1476390"></a>

## UMovieSceneSubSection::MigrateFrameTimes

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 245 · prototype

```
void UMovieSceneSubSection::MigrateFrameTimes(FFrameRate SourceRate,FFrameRate DestinationRate)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470039)

<a id="sym-1476391"></a>

## UMovieSceneSubSection::MigrateFrameTimes

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 246 · prototype

```
void UMovieSceneSubSection::MigrateFrameTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470040)

<a id="sym-1476392"></a>

## UMovieSceneSubSection::GetTimeWarp

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 247 · prototype

```
FMovieSceneTimeWarpVariant * UMovieSceneSubSection::GetTimeWarp()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470031)

<a id="sym-1476393"></a>

## UMovieSceneSubSection::GetSourceObject

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 248 · prototype

```
UObject * UMovieSceneSubSection::GetSourceObject() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470032)

<a id="sym-1476394"></a>

## UMovieSceneSubSection::BuildDefaultSubSectionComponents

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 252 · prototype

```
void UMovieSceneSubSection::BuildDefaultSubSectionComponents(UMovieSceneEntitySystemLinker * EntityLinker,const UE::MovieScene::FEntityImportParams & Params,UE::MovieScene::FImportedEntity * OutImportedEntity) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470045)

<a id="sym-1476395"></a>

## UMovieSceneSubSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 254 · prototype

```
bool UMovieSceneSubSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470027)

<a id="sym-1476396"></a>

## UMovieSceneSubSection::ImportEntityImpl

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 255 · prototype

```
void UMovieSceneSubSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470028)

<a id="sym-1476397"></a>

## UMovieSceneSubSection::CacheChannelProxy

Source/Runtime/MovieScene/Public/Sections/MovieSceneSubSection.h, строка 257 · prototype

```
EMovieSceneChannelProxyType UMovieSceneSubSection::CacheChannelProxy()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470013)

<a id="sym-1476398"></a>

## UMovieSceneTimeWarpSection::UMovieSceneTimeWarpSection

Source/Runtime/MovieScene/Public/Sections/MovieSceneTimeWarpSection.h, строка 22 · prototype

```
UMovieSceneTimeWarpSection::UMovieSceneTimeWarpSection(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470046)

<a id="sym-1476399"></a>

## UMovieSceneTimeWarpSection::PostLoad

Source/Runtime/MovieScene/Public/Sections/MovieSceneTimeWarpSection.h, строка 24 · prototype

```
void UMovieSceneTimeWarpSection::PostLoad()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470047)

<a id="sym-1476400"></a>

## UMovieSceneTimeWarpSection::GenerateTransform

Source/Runtime/MovieScene/Public/Sections/MovieSceneTimeWarpSection.h, строка 26 · prototype

```
FMovieSceneNestedSequenceTransform UMovieSceneTimeWarpSection::GenerateTransform() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470048)

<a id="sym-1476401"></a>

## UMovieSceneTimeWarpSection::Modify

Source/Runtime/MovieScene/Public/Sections/MovieSceneTimeWarpSection.h, строка 35 · prototype

```
bool UMovieSceneTimeWarpSection::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470051)

<a id="sym-1476402"></a>

## UMovieSceneTimeWarpSection::PostEditChangeProperty

Source/Runtime/MovieScene/Public/Sections/MovieSceneTimeWarpSection.h, строка 36 · prototype

```
void UMovieSceneTimeWarpSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470052)

<a id="sym-1476403"></a>

## UMovieSceneTimeWarpSection::CacheChannelProxy

Source/Runtime/MovieScene/Public/Sections/MovieSceneTimeWarpSection.h, строка 38 · prototype

```
EMovieSceneChannelProxyType UMovieSceneTimeWarpSection::CacheChannelProxy()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470049)

<a id="sym-1476404"></a>

## UMovieSceneTimeWarpSection::GetTimeWarp

Source/Runtime/MovieScene/Public/Sections/MovieSceneTimeWarpSection.h, строка 39 · prototype

```
FMovieSceneTimeWarpVariant * UMovieSceneTimeWarpSection::GetTimeWarp()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470050)

<a id="sym-1476405"></a>

## FSkeletalMeshEditorParams::SaveState

Source/Runtime/MovieScene/Public/SkeletalMeshRestoreState.h, строка 13 · function

```
void FSkeletalMeshEditorParams::SaveState(USkinnedMeshComponent * InSkinnedMeshComp)
```

AST · строки 13–31

```
15 Если (InSkinnedMeshComp)
17   Записывает в ChildSkelMesh значение InSkinnedMeshComp
18   Записывает в VisibilityBasedAnimTickOption значение InSkinnedMeshComp->VisibilityBasedAnimTickOption
19   Записывает в InSkinnedMeshComp->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
20   Записывает в PredictedLODLevel значение InSkinnedMeshComp->GetPredictedLODLevel()
21   Ветка препроцессора — #if WITH_EDITOR
22     Если (USkeletalMeshComponent* SkelComp = Cast<USkeletalMeshComponent>(InSkinnedMeshComp))
24       Записывает в bUpdateAnimationInEditor значение SkelComp->GetUpdateAnimationInEditor()
25       Записывает в bUpdateClothInEditor значение SkelComp->GetUpdateClothInEditor()
26       Вызывает SkelComp->SetUpdateAnimationInEditor(true)
27       Вызывает SkelComp->SetUpdateClothInEditor(true)
```

<a id="sym-1476406"></a>

## FSkeletalMeshEditorParams::RestoreState

Source/Runtime/MovieScene/Public/SkeletalMeshRestoreState.h, строка 33 · function

```
void FSkeletalMeshEditorParams::RestoreState()
```

AST · строки 33–47

```
35 Если (ChildSkelMesh.IsValid())
37   Записывает в ChildSkelMesh->VisibilityBasedAnimTickOption значение VisibilityBasedAnimTickOption
38   Вызывает ChildSkelMesh->SetPredictedLODLevel(PredictedLODLevel)
39   Ветка препроцессора — #if WITH_EDITOR
40     Если (USkeletalMeshComponent* SkelComp = Cast<USkeletalMeshComponent>(ChildSkelMesh.Get()))
42       Вызывает SkelComp->SetUpdateAnimationInEditor(bUpdateAnimationInEditor)
43       Вызывает SkelComp->SetUpdateClothInEditor(bUpdateClothInEditor)
```

<a id="sym-1476407"></a>

## FSkeletalMeshEditorParams::RestoreLOD

Source/Runtime/MovieScene/Public/SkeletalMeshRestoreState.h, строка 48 · function

```
void FSkeletalMeshEditorParams::RestoreLOD()
```

AST · строки 48–54

```
50 Если (ChildSkelMesh.IsValid())
52   Вызывает ChildSkelMesh->SetPredictedLODLevel(PredictedLODLevel)
```

<a id="sym-1476408"></a>

## FSkeletalMeshRestoreState::SaveState

Source/Runtime/MovieScene/Public/SkeletalMeshRestoreState.h, строка 66 · function

```
void FSkeletalMeshRestoreState::SaveState(USkinnedMeshComponent * InComponent)
```

AST · строки 66–84

```
68 Вызывает SkeletalMeshCompEditorParams.SetNum(0)
69 Объявляет — FSkeletalMeshEditorParams Parent;
70 Вызывает Parent.SaveState(InComponent)
71 Вызывает SkeletalMeshCompEditorParams.Add(Parent)
72 Объявляет — TArray<USceneComponent*> ChildComponents;
73 Вызывает InComponent->GetChildrenComponents(true, ChildComponents)
74 Перебор — for (USceneComponent* ChildComponent : ChildComponents)
76   Объявляет — USkinnedMeshComponent* SkinnedMeshComp = Cast<USkinnedMeshComponent>(ChildComponent);
77   Если (SkinnedMeshComp)
79     Объявляет — FSkeletalMeshEditorParams Params;
80     Вызывает Params.SaveState(SkinnedMeshComp)
81     Вызывает SkeletalMeshCompEditorParams.Add(Params)
```

<a id="sym-1476409"></a>

## FSkeletalMeshRestoreState::RestoreState

Source/Runtime/MovieScene/Public/SkeletalMeshRestoreState.h, строка 87 · function

```
void FSkeletalMeshRestoreState::RestoreState(USkeletalMeshComponent * InComponent)
```

Передаёт управление RestoreState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает RestoreState()
```

<a id="sym-1476410"></a>

## FSkeletalMeshRestoreState::RestoreLOD

Source/Runtime/MovieScene/Public/SkeletalMeshRestoreState.h, строка 92 · function

```
void FSkeletalMeshRestoreState::RestoreLOD(USkeletalMeshComponent * InComponent)
```

Передаёт управление RestoreLOD без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает RestoreLOD()
```

<a id="sym-1476411"></a>

## FSkeletalMeshRestoreState::RestoreState

Source/Runtime/MovieScene/Public/SkeletalMeshRestoreState.h, строка 97 · function

```
void FSkeletalMeshRestoreState::RestoreState()
```

AST · строки 97–103

```
99 Перебор — for (FSkeletalMeshEditorParams& ChildParams : SkeletalMeshCompEditorParams)
101   Вызывает ChildParams.RestoreState()
```

<a id="sym-1476412"></a>

## FSkeletalMeshRestoreState::RestoreLOD

Source/Runtime/MovieScene/Public/SkeletalMeshRestoreState.h, строка 104 · function

```
void FSkeletalMeshRestoreState::RestoreLOD()
```

AST · строки 104–110

```
106 Перебор — for (FSkeletalMeshEditorParams& ChildParams : SkeletalMeshCompEditorParams)
108   Вызывает ChildParams.RestoreLOD()
```

<a id="sym-1476413"></a>

## UE::MovieScene::FCachedProperty::GetValidProperty

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 30 · function

```
FProperty * UE::MovieScene::FCachedProperty::GetValidProperty() const
```

AST · строки 30–38

```
32 Объявляет — FProperty* PropertyPtr = Property.Get();
33 Если (ContainerAddress && PropertyPtr)
35   Возвращает PropertyPtr
37 Возвращает nullptr
```

<a id="sym-1476414"></a>

## UE::MovieScene::FCachedProperty::GetPropertyAddress

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 41 · function

```
ValueType * UE::MovieScene::FCachedProperty::GetPropertyAddress() const
```

AST · строки 41–57

```
43 Если (FProperty* PropertyPtr = GetValidProperty())
45   Если (ArrayIndex == INDEX_NONE)
47     Возвращает PropertyPtr->ContainerPtrToValuePtr<ValueType>(ContainerAddress)
49   Иначе
49     Если (FArrayProperty* ArrayProp = CastFieldChecked<FArrayProperty>(PropertyPtr))
51       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, ArrayProp->ContainerPtrToValuePtr<void>(ContainerAddress));
52       Вызывает check(ArrayHelper.IsValidIndex(ArrayIndex))
53       Возвращает (ValueType*)ArrayHelper.GetRawPtr(ArrayIndex)
56 Возвращает nullptr
```

<a id="sym-1476415"></a>

## UE::MovieScene::FVolatilePropertyStep::ResolveAddress

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 84 · prototype

```
void * UE::MovieScene::FVolatilePropertyStep::ResolveAddress(void * ContainerAddress,bool & bNeedsRecaching) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470252)

<a id="sym-1476416"></a>

## UE::MovieScene::FVolatilePropertyStep::SetContainerOffset

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 86 · function

```
void UE::MovieScene::FVolatilePropertyStep::SetContainerOffset(uint32 InOffset)
```

AST · строки 86–86

```
86 Вызывает Data.Set<uint32>(InOffset)
```

<a id="sym-1476417"></a>

## UE::MovieScene::FVolatilePropertyStep::SetCheckArrayIndex

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 87 · function

```
void UE::MovieScene::FVolatilePropertyStep::SetCheckArrayIndex(int32 InArrayIndex)
```

AST · строки 87–87

```
87 Вызывает Data.Set<int32>(InArrayIndex)
```

<a id="sym-1476418"></a>

## UE::MovieScene::FVolatilePropertyStep::SetCheckStruct

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 88 · function

```
void UE::MovieScene::FVolatilePropertyStep::SetCheckStruct(TWeakObjectPtr<UScriptStruct> InScriptStruct)
```

AST · строки 88–88

```
88 Вызывает Data.Set<TWeakObjectPtr<UScriptStruct>>(InScriptStruct)
```

<a id="sym-1476419"></a>

## UE::MovieScene::FVolatileProperty::GetValidProperty

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 109 · function

```
FProperty * UE::MovieScene::FVolatileProperty::GetValidProperty() const
```

AST · строки 109–117

```
111 Объявляет — FProperty* PropertyPtr = LeafProperty.Get();
112 Если (RootContainer && PropertyPtr)
114   Возвращает PropertyPtr
116 Возвращает nullptr
```

<a id="sym-1476420"></a>

## UE::MovieScene::FVolatileProperty::GetLeafContainerAddress

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 119 · function

```
void * UE::MovieScene::FVolatileProperty::GetLeafContainerAddress() const
```

Возвращает результат ResolvePropertySteps с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает ResolvePropertySteps(true)
```

<a id="sym-1476421"></a>

## UE::MovieScene::FVolatileProperty::GetPropertyAddress

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 125 · function

```
ValueType * UE::MovieScene::FVolatileProperty::GetPropertyAddress() const
```

AST · строки 125–128

```
127 Возвращает (ValueType*)ResolvePropertySteps(false)
```

<a id="sym-1476422"></a>

## UE::MovieScene::FVolatileProperty::ResolvePropertySteps

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 132 · prototype

```
void * UE::MovieScene::FVolatileProperty::ResolvePropertySteps(bool bStopAtLeafStep) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470253)

<a id="sym-1476423"></a>

## UE::MovieScene::FVolatileProperty::ResolvePropertyStepsImpl

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 134 · prototype

```
void * UE::MovieScene::FVolatileProperty::ResolvePropertyStepsImpl(bool bStopAtLeafStep,bool & bNeedsRecaching) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470254)

<a id="sym-1476424"></a>

## FTrackInstancePropertyBindings::FTrackInstancePropertyBindings

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 147 · prototype

```
FTrackInstancePropertyBindings::FTrackInstancePropertyBindings(FName InPropertyName,const FString & InPropertyPath)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470259)

<a id="sym-1476425"></a>

## FTrackInstancePropertyBindings::CallFunction

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 156 · function

```
void FTrackInstancePropertyBindings::CallFunction(UObject & InRuntimeObject,typename TCallTraits<ValueType>::ParamType PropertyValue)
```

AST · строки 156–173

```
158 Объявляет — const FResolvedPropertyAndFunction& PropAndFunction = FindOrAdd(InRuntimeObject);
160 Объявляет — FProperty* Property = PropAndFunction.GetValidProperty();
161 Если (Property && Property->HasSetter())
163   Вызывает Property->CallSetter(&InRuntimeObject, &PropertyValue)
165 Иначе
165   Если (UFunction* SetterFunction = PropAndFunction.SetterFunction.Get())
167     Вызывает InvokeSetterFunction(&InRuntimeObject, SetterFunction, PropertyValue)
169   Иначе
169     Если (ValueType* Val = PropAndFunction.GetPropertyAddress<ValueType>())
171       Записывает в *Val значение MoveTempIfPossible(PropertyValue)
```

<a id="sym-1476426"></a>

## FTrackInstancePropertyBindings::CallFunctionForEnum

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 181 · prototype

```
void FTrackInstancePropertyBindings::CallFunctionForEnum(UObject & InRuntimeObject,int64 PropertyValue)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470263)

Комментарий исходника

```
Calls the setter function for a specific runtime object or if the setter function does not exist, the property is set directly

@param InRuntimeObject The runtime object whose function to call
@param PropertyValue The new value to assign to the property
```

<a id="sym-1476427"></a>

## FTrackInstancePropertyBindings::CacheBinding

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 188 · prototype

```
void FTrackInstancePropertyBindings::CacheBinding(const UObject & InRuntimeObject)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470264)

Комментарий исходника

```
Rebuilds the property and function mappings for a single runtime object, and adds them to the cache

@param InRuntimeObject	The object to cache mappings for
```

<a id="sym-1476428"></a>

## FTrackInstancePropertyBindings::GetProperty

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 196 · prototype

```
FProperty * FTrackInstancePropertyBindings::GetProperty(const UObject & Object)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470265)

Комментарий исходника

```
Gets the FProperty that is bound to the track instance.

@param Object	The Object that owns the property
@return			The property on the object if it exists
```

<a id="sym-1476429"></a>

## FTrackInstancePropertyBindings::HasValidBinding

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 204 · prototype

```
bool FTrackInstancePropertyBindings::HasValidBinding(const UObject & Object)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470266)

Комментарий исходника

```
Returns whether this binding is valid for the given object.

@param Object	The Object that owns the property
@return          Whether the property binding is valid
```

<a id="sym-1476430"></a>

## FTrackInstancePropertyBindings::GetPropertyStruct

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 212 · prototype

```
const UStruct * FTrackInstancePropertyBindings::GetPropertyStruct(const UObject & Object)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470267)

Комментарий исходника

```
Gets the structure type of the bound property if it is a property of that type.

@param Object	The Object that owns the property
@return          The structure type
```

<a id="sym-1476431"></a>

## FTrackInstancePropertyBindings::GetCurrentValue

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 221 · function

```
ValueType FTrackInstancePropertyBindings::GetCurrentValue(const UObject & Object)
```

AST · строки 221–229

```
223 Объявляет — ValueType Value{};
225 Объявляет — const FResolvedPropertyAndFunction& PropAndFunction = FindOrAdd(Object);
226 Вызывает TryGetPropertyValue<ValueType>(PropAndFunction, Value)
228 Возвращает Value
```

<a id="sym-1476432"></a>

## FTrackInstancePropertyBindings::GetOptionalValue

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 238 · function

```
TOptional<ValueType> FTrackInstancePropertyBindings::GetOptionalValue(const UObject & Object)
```

AST · строки 238–249

```
240 Объявляет — ValueType Value{};
242 Объявляет — const FResolvedPropertyAndFunction& PropAndFunction = FindOrAdd(Object);
243 Если (TryGetPropertyValue<ValueType>(PropAndFunction, Value))
245   Возвращает Value
248 Возвращает TOptional<ValueType>()
```

<a id="sym-1476433"></a>

## FTrackInstancePropertyBindings::GetCurrentValueForEnum

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 257 · prototype

```
int64 FTrackInstancePropertyBindings::GetCurrentValueForEnum(const UObject & Object)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470268)

Комментарий исходника

```
Gets the current value of a property on an object

@param Object	The object to get the property from
@return ValueType	The current value
```

<a id="sym-1476434"></a>

## FTrackInstancePropertyBindings::SetCurrentValue

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 266 · function

```
void FTrackInstancePropertyBindings::SetCurrentValue(UObject & Object,typename TCallTraits<ValueType>::ParamType InValue)
```

AST · строки 266–274

```
268 Объявляет — const FResolvedPropertyAndFunction& PropAndFunction = FindOrAdd(Object);
270 Если (ValueType* Val = PropAndFunction.GetPropertyAddress<ValueType>())
272   Записывает в *Val значение InValue
```

<a id="sym-1476435"></a>

## FTrackInstancePropertyBindings::GetPropertyPath

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 277 · function

```
const FString & FTrackInstancePropertyBindings::GetPropertyPath() const
```

Границы Ctags · строки 277–280

```
279 Возвращает PropertyPath
```

<a id="sym-1476436"></a>

## FTrackInstancePropertyBindings::GetPropertyName

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 283 · function

```
const FName & FTrackInstancePropertyBindings::GetPropertyName() const
```

Границы Ctags · строки 283–286

```
285 Возвращает PropertyName
```

<a id="sym-1476437"></a>

## FTrackInstancePropertyBindings::StaticValue

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 297 · prototype

```
TOptional<UE::MovieScene::FSourcePropertyValue> FTrackInstancePropertyBindings::StaticValue(const UObject * Object,FStringView InPropertyPath)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470256)

Комментарий исходника

```
Static function for accessing a property value on an object without caching its address

@param Object			The object to get the property from
@param InPropertyPath	The path to the property to retrieve
@return (Optional) The current value of the property on the object
```

<a id="sym-1476438"></a>

## FTrackInstancePropertyBindings::StaticPropertyAndValue

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 298 · prototype

```
TOptional<TPair<const FProperty *,UE::MovieScene::FSourcePropertyValue>> FTrackInstancePropertyBindings::StaticPropertyAndValue(const UObject * Object,FStringView InPropertyPath)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470255)

<a id="sym-1476439"></a>

## FTrackInstancePropertyBindings::StaticValue

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 308 · function

```
TOptional<ValueType> FTrackInstancePropertyBindings::StaticValue(const UObject * Object,FStringView InPropertyPath)
```

AST · строки 308–321

```
310 Вызывает checkf(Object, TEXT("No object specified"))
312 Объявляет — FResolvedPropertyAndFunction PropAndFunction = FindPropertyAndFunction(Object, InPropertyPath);
314 Объявляет — ValueType Value;
315 Если (TryGetPropertyValue<ValueType>(PropAndFunction, Value))
317   Возвращает Value
320 Возвращает TOptional<ValueType>()
```

<a id="sym-1476440"></a>

## FTrackInstancePropertyBindings::FindProperty

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 324 · prototype

```
FProperty * FTrackInstancePropertyBindings::FindProperty(const UObject * Object,FStringView InPropertyPath)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470260)

Комментарий исходника

```
Finds the property at the end of the given property path.
```

<a id="sym-1476441"></a>

## FTrackInstancePropertyBindings::InvokeSetterFunction

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 334 · prototype

```
void FTrackInstancePropertyBindings::InvokeSetterFunction(UObject * InRuntimeObject,UFunction * Setter,T && InPropertyValue)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476455)

Комментарий исходника

```
Wrapper for UObject::ProcessEvent that attempts to pass the new property value directly to the function as a parameter,
but handles cases where multiple parameters or a return value exists. The setter parameter must be the first in the list,
any other parameters will be default constructed.
```

<a id="sym-1476442"></a>

## FTrackInstancePropertyBindings::FResolvedPropertyAndFunction::GetValidProperty

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 344 · prototype

```
FProperty * FTrackInstancePropertyBindings::FResolvedPropertyAndFunction::GetValidProperty() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470257)

<a id="sym-1476443"></a>

## FTrackInstancePropertyBindings::FResolvedPropertyAndFunction::GetContainerAddress

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 346 · prototype

```
void * FTrackInstancePropertyBindings::FResolvedPropertyAndFunction::GetContainerAddress() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470258)

<a id="sym-1476444"></a>

## FTrackInstancePropertyBindings::FResolvedPropertyAndFunction::GetPropertyAddress

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 349 · function

```
ValueType * FTrackInstancePropertyBindings::FResolvedPropertyAndFunction::GetPropertyAddress() const
```

AST · строки 349–363

```
351 Если (const FCachedProperty* CachedProperty = ResolvedProperty.TryGet<FCachedProperty>())
353   Возвращает CachedProperty->GetPropertyAddress<ValueType>()
355 Иначе
355   Если (const FVolatileProperty* VolatileProperty = ResolvedProperty.TryGet<FVolatileProperty>())
357     Возвращает VolatileProperty->GetPropertyAddress<ValueType>()
359   Иначе
361     Возвращает nullptr
```

<a id="sym-1476445"></a>

## FTrackInstancePropertyBindings::FResolvedPropertyAndFunction::FResolvedPropertyAndFunction

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 365 · function

```
FTrackInstancePropertyBindings::FResolvedPropertyAndFunction::FResolvedPropertyAndFunction()
```

AST · строки 365–368

```
366 Инициализирует — : ResolvedProperty() , SetterFunction( nullptr )
368 Пустое тело функции.
```

<a id="sym-1476446"></a>

## FTrackInstancePropertyBindings::FindPropertyAndFunction

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 371 · prototype

```
FResolvedPropertyAndFunction FTrackInstancePropertyBindings::FindPropertyAndFunction(const UObject * Object,FStringView InPropertyPath)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470261)

<a id="sym-1476447"></a>

## FTrackInstancePropertyBindings::TryGetPropertyValue

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 374 · function

```
bool FTrackInstancePropertyBindings::TryGetPropertyValue(const FResolvedPropertyAndFunction & PropAndFunction,ValueType & OutValue)
```

AST · строки 374–382

```
376 Если (const ValueType* Value = PropAndFunction.GetPropertyAddress<ValueType>())
378   Записывает в OutValue значение *Value
379   Возвращает true
381 Возвращает false
```

<a id="sym-1476448"></a>

## FTrackInstancePropertyBindings::FindOrAdd

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 385 · prototype

```
const FResolvedPropertyAndFunction & FTrackInstancePropertyBindings::FindOrAdd(const UObject & InObject)
```

Комментарий исходника

```
Find or add the FResolvedPropertyAndFunction for the specified object
```

<a id="sym-1476449"></a>

## FTrackInstancePropertyBindings::CallFunction

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 402 · prototype

```
void FTrackInstancePropertyBindings::CallFunction(UObject & InRuntimeObject,TCallTraits<bool>::ParamType PropertyValue)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470269)

Комментарий исходника

```
Explicit specializations for bools
```

<a id="sym-1476450"></a>

## FTrackInstancePropertyBindings::TryGetPropertyValue

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 403 · prototype

```
bool FTrackInstancePropertyBindings::TryGetPropertyValue(const FResolvedPropertyAndFunction & PropAndFunction,bool & OutValue)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470270)

Комментарий исходника

```
Explicit specializations for bools
```

<a id="sym-1476451"></a>

## FTrackInstancePropertyBindings::SetCurrentValue

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 404 · prototype

```
void FTrackInstancePropertyBindings::SetCurrentValue(UObject & Object,TCallTraits<bool>::ParamType InValue)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470271)

Комментарий исходника

```
Explicit specializations for bools
```

<a id="sym-1476452"></a>

## FTrackInstancePropertyBindings::CallFunction

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 407 · prototype

```
void FTrackInstancePropertyBindings::CallFunction(UObject & InRuntimeObject,UObject * PropertyValue)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470272)

Комментарий исходника

```
Explicit specializations for object pointers
```

<a id="sym-1476453"></a>

## FTrackInstancePropertyBindings::TryGetPropertyValue

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 408 · prototype

```
bool FTrackInstancePropertyBindings::TryGetPropertyValue(const FResolvedPropertyAndFunction & PropAndFunction,UObject * & OutValue)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470273)

Комментарий исходника

```
Explicit specializations for object pointers
```

<a id="sym-1476454"></a>

## FTrackInstancePropertyBindings::SetCurrentValue

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 409 · prototype

```
void FTrackInstancePropertyBindings::SetCurrentValue(UObject & Object,UObject * InValue)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470274)

Комментарий исходника

```
Explicit specializations for object pointers
```

<a id="sym-1476455"></a>

## FTrackInstancePropertyBindings::InvokeSetterFunction

Source/Runtime/MovieScene/Public/TrackInstancePropertyBindings.h, строка 412 · function

```
void FTrackInstancePropertyBindings::InvokeSetterFunction(UObject * InRuntimeObject,UFunction * Setter,T && InPropertyValue)
```

AST с фрагментами · строки 412–458

```
415 Объявляет — const int32 ParmsSize = Setter->ParmsSize;
418 Объявляет — void* InputParameter = const_cast<typename TDecay<T>::Type*>(&InPropertyValue);
421 Объявляет — uint8* Params = reinterpret_cast<uint8*>(InputParameter);
423 Вызывает check(InRuntimeObject && Setter)
424 Если (Setter->ReturnValueOffset != MAX_uint16 || Setter->NumParms > 0)
428   Записывает в Params значение reinterpret_cast<uint8*>(FMemory_Alloca(ParmsSize))
430   Объявляет — bool bFirstProperty = true;
431   Цикл — for (FProperty* Property = Setter->PropertyLink; Property; Property = Property->PropertyLinkNext)
434     Если (Property->IsInContainer(ParmsSize))
436       Вызывает Property->InitializeValue_InContainer(Params)
439       Если (Property->HasAnyPropertyFlags(CPF_Parm) && !Property->HasAnyPropertyFlags(CPF_ReturnParm) && bFirstProperty)
441         Объявляет — const bool bIsValid = ensureMsgf(sizeof(T) == Property->GetElementSize(), TEXT("Property type does not match for Sequencer setter function %s::%s (%" SIZE_T_FMT "bytes != %ibytes"), *InRuntimeObject->GetName(), *Setter->GetName(), sizeof(T), Property->GetElementSize());
442         Если (bIsValid)
444           Вызывает Property->CopyCompleteValue(Property->ContainerPtrToValuePtr<void>(Params), &InPropertyValue)
446         Иначе
448           Завершает вызов без значения
451       Записывает в bFirstProperty значение false
457 Вызывает InRuntimeObject->ProcessEvent(Setter, Params)
```

<a id="sym-1476456"></a>

## UMovieSceneBindingLifetimeTrack::UMovieSceneBindingLifetimeTrack

Source/Runtime/MovieScene/Public/Tracks/MovieSceneBindingLifetimeTrack.h, строка 32 · prototype

```
UMovieSceneBindingLifetimeTrack::UMovieSceneBindingLifetimeTrack(const FObjectInitializer & Obj)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470275)

<a id="sym-1476457"></a>

## UMovieSceneBindingLifetimeTrack::SupportsType

Source/Runtime/MovieScene/Public/Tracks/MovieSceneBindingLifetimeTrack.h, строка 40 · prototype

```
bool UMovieSceneBindingLifetimeTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470276)

Комментарий исходника

```
UMovieSceneTrack interface
```

<a id="sym-1476458"></a>

## UMovieSceneBindingLifetimeTrack::CreateNewSection

Source/Runtime/MovieScene/Public/Tracks/MovieSceneBindingLifetimeTrack.h, строка 41 · prototype

```
UMovieSceneSection * UMovieSceneBindingLifetimeTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470277)

<a id="sym-1476459"></a>

## UMovieSceneBindingLifetimeTrack::HasSection

Source/Runtime/MovieScene/Public/Tracks/MovieSceneBindingLifetimeTrack.h, строка 42 · prototype

```
bool UMovieSceneBindingLifetimeTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470278)

<a id="sym-1476460"></a>

## UMovieSceneBindingLifetimeTrack::AddSection

Source/Runtime/MovieScene/Public/Tracks/MovieSceneBindingLifetimeTrack.h, строка 43 · prototype

```
void UMovieSceneBindingLifetimeTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470280)

<a id="sym-1476461"></a>

## UMovieSceneBindingLifetimeTrack::RemoveSection

Source/Runtime/MovieScene/Public/Tracks/MovieSceneBindingLifetimeTrack.h, строка 44 · prototype

```
void UMovieSceneBindingLifetimeTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470281)

<a id="sym-1476462"></a>

## UMovieSceneBindingLifetimeTrack::RemoveSectionAt

Source/Runtime/MovieScene/Public/Tracks/MovieSceneBindingLifetimeTrack.h, строка 45 · prototype

```
void UMovieSceneBindingLifetimeTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470283)

<a id="sym-1476463"></a>

## UMovieSceneBindingLifetimeTrack::RemoveAllAnimationData

Source/Runtime/MovieScene/Public/Tracks/MovieSceneBindingLifetimeTrack.h, строка 46 · prototype

```
void UMovieSceneBindingLifetimeTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470284)

<a id="sym-1476464"></a>

## UMovieSceneBindingLifetimeTrack::IsEmpty

Source/Runtime/MovieScene/Public/Tracks/MovieSceneBindingLifetimeTrack.h, строка 47 · prototype

```
bool UMovieSceneBindingLifetimeTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470285)

<a id="sym-1476465"></a>

## UMovieSceneBindingLifetimeTrack::GetAllSections

Source/Runtime/MovieScene/Public/Tracks/MovieSceneBindingLifetimeTrack.h, строка 48 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneBindingLifetimeTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470286)

<a id="sym-1476466"></a>

## UMovieSceneBindingLifetimeTrack::ImportEntityImpl

Source/Runtime/MovieScene/Public/Tracks/MovieSceneBindingLifetimeTrack.h, строка 51 · prototype

```
void UMovieSceneBindingLifetimeTrack::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470288)

Комментарий исходника

```
~ IMovieSceneEntityProvider
```

<a id="sym-1476467"></a>

## UMovieSceneBindingLifetimeTrack::PopulateEvaluationFieldImpl

Source/Runtime/MovieScene/Public/Tracks/MovieSceneBindingLifetimeTrack.h, строка 52 · prototype

```
bool UMovieSceneBindingLifetimeTrack::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470292)

<a id="sym-1476468"></a>

## UMovieSceneBindingLifetimeTrack::CalculateInverseLifetimeRange

Source/Runtime/MovieScene/Public/Tracks/MovieSceneBindingLifetimeTrack.h, строка 54 · prototype

```
TArray<FFrameNumberRange> UMovieSceneBindingLifetimeTrack::CalculateInverseLifetimeRange(const TArray<FFrameNumberRange> & Ranges)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470289)

<a id="sym-1476469"></a>

## UMovieSceneBindingLifetimeTrack::GetDisplayName

Source/Runtime/MovieScene/Public/Tracks/MovieSceneBindingLifetimeTrack.h, строка 58 · prototype

```
FText UMovieSceneBindingLifetimeTrack::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470287)

<a id="sym-1476470"></a>

## IMovieSceneCachedTrack::ResetCache

Source/Runtime/MovieScene/Public/Tracks/MovieSceneCachedTrack.h, строка 27 · function

```
void IMovieSceneCachedTrack::ResetCache()
```

Границы Ctags · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1476471"></a>

## IMovieSceneCachedTrack::SetCacheRecordingAllowed

Source/Runtime/MovieScene/Public/Tracks/MovieSceneCachedTrack.h, строка 32 · function

```
void IMovieSceneCachedTrack::SetCacheRecordingAllowed(bool bShouldRecord)
```

Границы Ctags · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1476472"></a>

## IMovieSceneCachedTrack::IsCacheRecordingAllowed

Source/Runtime/MovieScene/Public/Tracks/MovieSceneCachedTrack.h, строка 34 · function

```
bool IMovieSceneCachedTrack::IsCacheRecordingAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-1476473"></a>

## IMovieSceneCachedTrack::GetMinimumEngineScalabilitySetting

Source/Runtime/MovieScene/Public/Tracks/MovieSceneCachedTrack.h, строка 36 · function

```
int32 IMovieSceneCachedTrack::GetMinimumEngineScalabilitySetting() const
```

AST · строки 36–36

```
36 Возвращает -1
```

<a id="sym-1476474"></a>

## UMovieSceneSpawnTrack::UMovieSceneSpawnTrack

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSpawnTrack.h, строка 35 · prototype

```
UMovieSceneSpawnTrack::UMovieSceneSpawnTrack(const FObjectInitializer & Obj)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470294)

<a id="sym-1476475"></a>

## UMovieSceneSpawnTrack::GetObjectId

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSpawnTrack.h, строка 41 · function

```
const FGuid & UMovieSceneSpawnTrack::GetObjectId() const
```

Границы Ctags · строки 41–44

```
43 Возвращает ObjectGuid
```

<a id="sym-1476476"></a>

## UMovieSceneSpawnTrack::SetObjectId

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSpawnTrack.h, строка 47 · function

```
void UMovieSceneSpawnTrack::SetObjectId(const FGuid & InGuid)
```

Выполняет присваивание ObjectGuid из InGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в ObjectGuid значение InGuid
```

<a id="sym-1476477"></a>

## UMovieSceneSpawnTrack::GetEvaluationPriority

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSpawnTrack.h, строка 52 · function

```
uint16 UMovieSceneSpawnTrack::GetEvaluationPriority()
```

Возвращает результат uint16 с аргументами 0xFFF. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает uint16(0xFFF)
```

<a id="sym-1476478"></a>

## UMovieSceneSpawnTrack::PopulateSpawnedRangeMask

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSpawnTrack.h, строка 54 · prototype

```
void UMovieSceneSpawnTrack::PopulateSpawnedRangeMask(const TRange<FFrameNumber> & InOverlap,TArray<TRange<FFrameNumber>,TInlineAllocator<1>> & OutRanges) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470296)

<a id="sym-1476479"></a>

## UMovieSceneSpawnTrack::SupportsType

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSpawnTrack.h, строка 59 · prototype

```
bool UMovieSceneSpawnTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470297)

Комментарий исходника

```
UMovieSceneTrack interface
```

<a id="sym-1476480"></a>

## UMovieSceneSpawnTrack::CreateNewSection

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSpawnTrack.h, строка 60 · prototype

```
UMovieSceneSection * UMovieSceneSpawnTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470298)

<a id="sym-1476481"></a>

## UMovieSceneSpawnTrack::HasSection

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSpawnTrack.h, строка 61 · prototype

```
bool UMovieSceneSpawnTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470299)

<a id="sym-1476482"></a>

## UMovieSceneSpawnTrack::AddSection

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSpawnTrack.h, строка 62 · prototype

```
void UMovieSceneSpawnTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470301)

<a id="sym-1476483"></a>

## UMovieSceneSpawnTrack::RemoveSection

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSpawnTrack.h, строка 63 · prototype

```
void UMovieSceneSpawnTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470302)

<a id="sym-1476484"></a>

## UMovieSceneSpawnTrack::RemoveSectionAt

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSpawnTrack.h, строка 64 · prototype

```
void UMovieSceneSpawnTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470304)

<a id="sym-1476485"></a>

## UMovieSceneSpawnTrack::RemoveAllAnimationData

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSpawnTrack.h, строка 65 · prototype

```
void UMovieSceneSpawnTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470305)

<a id="sym-1476486"></a>

## UMovieSceneSpawnTrack::IsEmpty

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSpawnTrack.h, строка 66 · prototype

```
bool UMovieSceneSpawnTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470306)

<a id="sym-1476487"></a>

## UMovieSceneSpawnTrack::GetAllSections

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSpawnTrack.h, строка 67 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneSpawnTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470307)

<a id="sym-1476488"></a>

## UMovieSceneSpawnTrack::PostLoad

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSpawnTrack.h, строка 70 · prototype

```
void UMovieSceneSpawnTrack::PostLoad()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470295)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-1476489"></a>

## UMovieSceneSpawnTrack::GetCookOptimizationFlags

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSpawnTrack.h, строка 73 · prototype

```
ECookOptimizationFlags UMovieSceneSpawnTrack::GetCookOptimizationFlags() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470308)

<a id="sym-1476490"></a>

## UMovieSceneSpawnTrack::GetDisplayName

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSpawnTrack.h, строка 77 · prototype

```
FText UMovieSceneSpawnTrack::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470309)

<a id="sym-1476491"></a>

## UMovieSceneSubTrack::UMovieSceneSubTrack

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 36 · prototype

```
UMovieSceneSubTrack::UMovieSceneSubTrack(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470310)

<a id="sym-1476492"></a>

## UMovieSceneSubTrack::AddSequence

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 46 · function

```
UMovieSceneSubSection * UMovieSceneSubTrack::AddSequence(UMovieSceneSequence * Sequence,FFrameNumber StartTime,int32 Duration)
```

Возвращает результат AddSequenceOnRow с аргументами Sequence, StartTime, Duration, INDEX_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает AddSequenceOnRow(Sequence, StartTime, Duration, INDEX_NONE)
```

<a id="sym-1476493"></a>

## UMovieSceneSubTrack::AddSequenceOnRow

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 57 · prototype

```
UMovieSceneSubSection * UMovieSceneSubTrack::AddSequenceOnRow(UMovieSceneSequence * Sequence,FFrameNumber StartTime,int32 Duration,int32 RowIndex)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470311)

Комментарий исходника

```
Adds a movie scene section at the requested time.

@param Sequence The sequence to add
@param StartTime The time to add the section at
@param Duration The duration of the section in frames
@param bInsertSequence Whether or not to insert the sequence and push existing sequences out
@return The newly created sub section
```

<a id="sym-1476494"></a>

## UMovieSceneSubTrack::ContainsSequence

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 67 · prototype

```
bool UMovieSceneSubTrack::ContainsSequence(const UMovieSceneSequence & Sequence,bool Recursively=false,const UMovieSceneSection * SectionToSkip=nullptr) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470312)

Комментарий исходника

```
Check whether this track contains the given sequence.

@param Sequence The sequence to find.
@param Recursively Whether to search for the sequence in sub-sequences.
@param SectionToSkip Skip this section when searching the track (ie. the section is already set to this sequence). 
@return true if the sequence is in this track, false otherwise.
```

<a id="sym-1476495"></a>

## UMovieSceneSubTrack::FindAllSections

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 75 · prototype

```
TArray<UMovieSceneSection *,TInlineAllocator<4>> UMovieSceneSubTrack::FindAllSections(FFrameNumber Time) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470313)

Комментарий исходника

```
Finds all sections at the current time.

@param Time The time relative to the owning movie scene where the sections should be
@return The found sections.
```

<a id="sym-1476496"></a>

## UMovieSceneSubTrack::FindSection

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 83 · prototype

```
UMovieSceneSection * UMovieSceneSubTrack::FindSection(FFrameNumber Time) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470314)

Комментарий исходника

```
Finds a section at the current time.

@param Time The time relative to the owning movie scene where the section should be
@return The found section.
```

<a id="sym-1476497"></a>

## UMovieSceneSubTrack::FindOrExtendSection

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 92 · prototype

```
UMovieSceneSection * UMovieSceneSubTrack::FindOrExtendSection(FFrameNumber Time,float & OutWeight)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470315)

Комментарий исходника

```
Finds a section at the current time or extends an existing one

@param Time The time relative to the owning movie scene where the section should be
@param OutWeight The weight of the section if found
@return The found section.
```

<a id="sym-1476498"></a>

## UMovieSceneSubTrack::FindOrAddSection

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 101 · prototype

```
UMovieSceneSection * UMovieSceneSubTrack::FindOrAddSection(FFrameNumber Time,bool & bSectionAdded)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470316)

Комментарий исходника

```
Finds a section at the current time, or adds one if no section is found.

@param Time The time relative to the owning movie scene where the section should be
@param bSectionAdded Whether a section was added or not
@return The found section, or the new section.
```

<a id="sym-1476499"></a>

## UMovieSceneSubTrack::AddSection

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 107 · prototype

```
void UMovieSceneSubTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470317)

<a id="sym-1476500"></a>

## UMovieSceneSubTrack::SupportsType

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 108 · prototype

```
bool UMovieSceneSubTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470318)

<a id="sym-1476501"></a>

## UMovieSceneSubTrack::CreateNewSection

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 109 · prototype

```
UMovieSceneSection * UMovieSceneSubTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470319)

<a id="sym-1476502"></a>

## UMovieSceneSubTrack::GetAllSections

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 110 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneSubTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470320)

<a id="sym-1476503"></a>

## UMovieSceneSubTrack::HasSection

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 111 · prototype

```
bool UMovieSceneSubTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470321)

<a id="sym-1476504"></a>

## UMovieSceneSubTrack::IsEmpty

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 112 · prototype

```
bool UMovieSceneSubTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470322)

<a id="sym-1476505"></a>

## UMovieSceneSubTrack::RemoveAllAnimationData

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 113 · prototype

```
void UMovieSceneSubTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470323)

<a id="sym-1476506"></a>

## UMovieSceneSubTrack::RemoveSection

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 114 · prototype

```
void UMovieSceneSubTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470324)

<a id="sym-1476507"></a>

## UMovieSceneSubTrack::RemoveSectionAt

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 115 · prototype

```
void UMovieSceneSubTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470325)

<a id="sym-1476508"></a>

## UMovieSceneSubTrack::SupportsMultipleRows

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 116 · prototype

```
bool UMovieSceneSubTrack::SupportsMultipleRows() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470326)

<a id="sym-1476509"></a>

## UMovieSceneSubTrack::GetDefaultDisplayName

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 119 · prototype

```
FText UMovieSceneSubTrack::GetDefaultDisplayName() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470327)

<a id="sym-1476510"></a>

## UMovieSceneSubTrack::GetSectionToKey

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 120 · function

```
UMovieSceneSection * UMovieSceneSubTrack::GetSectionToKey() const
```

AST · строки 120–120

```
120 Возвращает SectionToKey
```

<a id="sym-1476511"></a>

## UMovieSceneSubTrack::SetSectionToKey

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 121 · prototype

```
void UMovieSceneSubTrack::SetSectionToKey(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470328)

<a id="sym-1476512"></a>

## UMovieSceneSubTrack::GetRowHeight

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 137 · function

```
int32 UMovieSceneSubTrack::GetRowHeight() const
```

AST · строки 137–140

```
139 Возвращает RowHeight
```

<a id="sym-1476513"></a>

## UMovieSceneSubTrack::SetRowHeight

Source/Runtime/MovieScene/Public/Tracks/MovieSceneSubTrack.h, строка 145 · function

```
void UMovieSceneSubTrack::SetRowHeight(int32 NewRowHeight)
```

AST · строки 145–148

```
147 Записывает в RowHeight значение FMath::Max(16, NewRowHeight)
```

<a id="sym-1476514"></a>

## UMovieSceneTimeWarpTrack::UMovieSceneTimeWarpTrack

Source/Runtime/MovieScene/Public/Tracks/MovieSceneTimeWarpTrack.h, строка 29 · prototype

```
UMovieSceneTimeWarpTrack::UMovieSceneTimeWarpTrack(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470329)

Комментарий исходника

```
Create and initialize a new instance.

@param ObjectInitializer The object initializer.
```

<a id="sym-1476515"></a>

## UMovieSceneTimeWarpTrack::GenerateTransform

Source/Runtime/MovieScene/Public/Tracks/MovieSceneTimeWarpTrack.h, строка 35 · prototype

```
FMovieSceneNestedSequenceTransform UMovieSceneTimeWarpTrack::GenerateTransform() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470338)

Комментарий исходника

```
Generate the a sequence transform that perform's this track's time-warp.
@note: The resulting transform may be the identity transform
```

<a id="sym-1476516"></a>

## UMovieSceneTimeWarpTrack::SupportsType

Source/Runtime/MovieScene/Public/Tracks/MovieSceneTimeWarpTrack.h, строка 38 · prototype

```
bool UMovieSceneTimeWarpTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470330)

Комментарий исходника

```
UMovieSceneTrack interface
```

<a id="sym-1476517"></a>

## UMovieSceneTimeWarpTrack::CreateNewSection

Source/Runtime/MovieScene/Public/Tracks/MovieSceneTimeWarpTrack.h, строка 39 · prototype

```
UMovieSceneSection * UMovieSceneTimeWarpTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470331)

<a id="sym-1476518"></a>

## UMovieSceneTimeWarpTrack::RemoveAllAnimationData

Source/Runtime/MovieScene/Public/Tracks/MovieSceneTimeWarpTrack.h, строка 46 · prototype

```
void UMovieSceneTimeWarpTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470339)

<a id="sym-1476519"></a>

## UMovieSceneTimeWarpTrack::HasSection

Source/Runtime/MovieScene/Public/Tracks/MovieSceneTimeWarpTrack.h, строка 47 · prototype

```
bool UMovieSceneTimeWarpTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470340)

<a id="sym-1476520"></a>

## UMovieSceneTimeWarpTrack::AddSection

Source/Runtime/MovieScene/Public/Tracks/MovieSceneTimeWarpTrack.h, строка 48 · prototype

```
void UMovieSceneTimeWarpTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470341)

<a id="sym-1476521"></a>

## UMovieSceneTimeWarpTrack::RemoveSection

Source/Runtime/MovieScene/Public/Tracks/MovieSceneTimeWarpTrack.h, строка 49 · prototype

```
void UMovieSceneTimeWarpTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470342)

<a id="sym-1476522"></a>

## UMovieSceneTimeWarpTrack::RemoveSectionAt

Source/Runtime/MovieScene/Public/Tracks/MovieSceneTimeWarpTrack.h, строка 50 · prototype

```
void UMovieSceneTimeWarpTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470343)

<a id="sym-1476523"></a>

## UMovieSceneTimeWarpTrack::IsEmpty

Source/Runtime/MovieScene/Public/Tracks/MovieSceneTimeWarpTrack.h, строка 51 · prototype

```
bool UMovieSceneTimeWarpTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470344)

<a id="sym-1476524"></a>

## UMovieSceneTimeWarpTrack::GetAllSections

Source/Runtime/MovieScene/Public/Tracks/MovieSceneTimeWarpTrack.h, строка 52 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneTimeWarpTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470345)

<a id="sym-1476525"></a>

## UMovieSceneTimeWarpTrack::OnAddedToMovieSceneImpl

Source/Runtime/MovieScene/Public/Tracks/MovieSceneTimeWarpTrack.h, строка 53 · prototype

```
void UMovieSceneTimeWarpTrack::OnAddedToMovieSceneImpl(UMovieScene * InMovieScene)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470332)

<a id="sym-1476526"></a>

## UMovieSceneTimeWarpTrack::OnRemovedFromMovieSceneImpl

Source/Runtime/MovieScene/Public/Tracks/MovieSceneTimeWarpTrack.h, строка 54 · prototype

```
void UMovieSceneTimeWarpTrack::OnRemovedFromMovieSceneImpl()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470333)

<a id="sym-1476527"></a>

## UMovieSceneTimeWarpTrack::GenerateTimeWarpTransform

Source/Runtime/MovieScene/Public/Tracks/MovieSceneTimeWarpTrack.h, строка 56 · prototype

```
FMovieSceneNestedSequenceTransform UMovieSceneTimeWarpTrack::GenerateTimeWarpTransform()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470334)

<a id="sym-1476528"></a>

## UMovieSceneTimeWarpTrack::IsTimeWarpActive

Source/Runtime/MovieScene/Public/Tracks/MovieSceneTimeWarpTrack.h, строка 57 · prototype

```
bool UMovieSceneTimeWarpTrack::IsTimeWarpActive() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470335)

<a id="sym-1476529"></a>

## UMovieSceneTimeWarpTrack::SetIsTimeWarpActive

Source/Runtime/MovieScene/Public/Tracks/MovieSceneTimeWarpTrack.h, строка 58 · prototype

```
void UMovieSceneTimeWarpTrack::SetIsTimeWarpActive(bool bInUse)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470336)

<a id="sym-1476530"></a>

## UMovieSceneTimeWarpTrack::GetTimeWarpSortOrder

Source/Runtime/MovieScene/Public/Tracks/MovieSceneTimeWarpTrack.h, строка 59 · prototype

```
int32 UMovieSceneTimeWarpTrack::GetTimeWarpSortOrder() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470337)

<a id="sym-1476531"></a>

## UMovieSceneTimeWarpTrack::GetDisplayName

Source/Runtime/MovieScene/Public/Tracks/MovieSceneTimeWarpTrack.h, строка 62 · prototype

```
FText UMovieSceneTimeWarpTrack::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470346)

<a id="sym-1476532"></a>

## UMovieSceneTimeWarpTrack::GetDisplayNameToolTipText

Source/Runtime/MovieScene/Public/Tracks/MovieSceneTimeWarpTrack.h, строка 63 · prototype

```
FText UMovieSceneTimeWarpTrack::GetDisplayNameToolTipText(const FMovieSceneLabelParams & LabelParams) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470347)

<a id="sym-1476533"></a>

## UMovieSceneTimeWarpTrack::GetTrackName

Source/Runtime/MovieScene/Public/Tracks/MovieSceneTimeWarpTrack.h, строка 64 · prototype

```
FName UMovieSceneTimeWarpTrack::GetTrackName() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470348)

<a id="sym-1476534"></a>

## FTransformData::FTransformData

Source/Runtime/MovieScene/Public/TransformData.h, строка 20 · function

```
FTransformData::FTransformData()
```

AST · строки 20–24

```
21 Инициализирует — : Translation(ForceInitToZero) , Rotation(ForceInitToZero) , Scale(ForceInitToZero)
24 Пустое тело функции.
```

<a id="sym-1476535"></a>

## FTransformData::FTransformData

Source/Runtime/MovieScene/Public/TransformData.h, строка 32 · function

```
FTransformData::FTransformData(const USceneComponent * InComponent)
```

AST · строки 32–36

```
33 Инициализирует — : Translation(InComponent->GetRelativeLocation()) , Rotation(InComponent->GetRelativeRotation()) , Scale(InComponent->GetRelativeScale3D())
36 Пустое тело функции.
```

<a id="sym-1476536"></a>

## FTransformData::FTransformData

Source/Runtime/MovieScene/Public/TransformData.h, строка 38 · function

```
FTransformData::FTransformData(const FTransform & InTransform)
```

AST · строки 38–42

```
39 Инициализирует — : Translation(InTransform.GetTranslation()) , Rotation(InTransform.GetRotation().Rotator()) , Scale(InTransform.GetScale3D())
42 Пустое тело функции.
```

<a id="sym-1476537"></a>

## FTransformData::FTransformData

Source/Runtime/MovieScene/Public/TransformData.h, строка 44 · function

```
FTransformData::FTransformData(const FVector & InTranslation,const FRotator & InRotation,const FVector & InScale)
```

AST · строки 44–48

```
45 Инициализирует — : Translation(InTranslation) , Rotation(InRotation) , Scale(InScale)
48 Пустое тело функции.
```

<a id="sym-1476538"></a>

## FMovieSceneNumericVariant::FMovieSceneNumericVariant

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 43 · function

```
FMovieSceneNumericVariant::FMovieSceneNumericVariant(ENoInit)
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-1476539"></a>

## FMovieSceneNumericVariant::FMovieSceneNumericVariant

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 51 · prototype

```
FMovieSceneNumericVariant::FMovieSceneNumericVariant()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470351)

Комментарий исходника

```
Default constructor - initializes this variant to a value of 0.0
```

<a id="sym-1476540"></a>

## FMovieSceneNumericVariant::FMovieSceneNumericVariant

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 57 · prototype

```
FMovieSceneNumericVariant::FMovieSceneNumericVariant(double InValue)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470352)

Комментарий исходника

```
Initialize this variant to an explicit literal value
```

<a id="sym-1476541"></a>

## FMovieSceneNumericVariant::FMovieSceneNumericVariant

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 63 · prototype

```
FMovieSceneNumericVariant::FMovieSceneNumericVariant(UMovieSceneNumericVariantGetter * InGetter)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470353)

Комментарий исходника

```
Initialize this variant to an object pointer that provides a value
```

<a id="sym-1476542"></a>

## FMovieSceneNumericVariant::FMovieSceneNumericVariant

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 69 · prototype

```
FMovieSceneNumericVariant::FMovieSceneNumericVariant(FMovieSceneNumericVariant && In)
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1476543"></a>

## FMovieSceneNumericVariant::operator =

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 70 · prototype

```
FMovieSceneNumericVariant & FMovieSceneNumericVariant::operator =(FMovieSceneNumericVariant && In)
```

Явное объявление · строки 70–70

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1476544"></a>

## FMovieSceneNumericVariant::Set

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 92 · prototype

```
void FMovieSceneNumericVariant::Set(double InLiteralValue)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470356)

Комментарий исходника

```
Assign a new literal value to this variant, clearing any knowledge of a previously assigned value.

@param InLiteralValue      The new fixed value this variant should represent.
```

<a id="sym-1476545"></a>

## FMovieSceneNumericVariant::Set

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 100 · prototype

```
void FMovieSceneNumericVariant::Set(UMovieSceneNumericVariantGetter * InDynamicValue)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470357)

Комментарий исходника

```
Assign a new dynamic value to this variant.

@param InDynamicValue      The new dynamic value this variant should represent.
```

<a id="sym-1476546"></a>

## FMovieSceneNumericVariant::SetWeakUnsafe

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 109 · prototype

```
void FMovieSceneNumericVariant::SetWeakUnsafe(UMovieSceneNumericVariantGetter * InDynamicValue)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470358)

Комментарий исходника

```
Assign a new dynamic value to this variant as an unsafe weak ptr.
@warning: This will result in a dangling pointer if it is not referenced strongly elsewhere. Use with caution.

@param InDynamicValue      The new dynamic value this variant should represent.
```

<a id="sym-1476547"></a>

## FMovieSceneNumericVariant::MakeWeakUnsafe

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 116 · prototype

```
void FMovieSceneNumericVariant::MakeWeakUnsafe()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470359)

Комментарий исходника

```
If this variant wraps a UMovieSceneTimeWarpGetter, turn it into an unsafe weak reference.
@warning: This will result in a dangling pointer if it is not referenced strongly elsewhere. Use with caution.
```

<a id="sym-1476548"></a>

## FMovieSceneNumericVariant::Get

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 124 · prototype

```
double FMovieSceneNumericVariant::Get() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470360)

Комментарий исходника

```
Retrieve this variant's numeric value

@param InDynamicValue      The new dynamic value this variant should represent.
```

<a id="sym-1476549"></a>

## FMovieSceneNumericVariant::GetCustomPtr

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 131 · prototype

```
UMovieSceneNumericVariantGetter * FMovieSceneNumericVariant::GetCustomPtr() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470364)

Комментарий исходника

```
Retrieves this variant as a UMovieSceneNumericVariantGetter pointer.
@note: Only safe to call if IsCustomPtr() returns true
```

<a id="sym-1476550"></a>

## FMovieSceneNumericVariant::IsLiteral

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 137 · prototype

```
bool FMovieSceneNumericVariant::IsLiteral() const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476572)

Комментарий исходника

```
Checks whether this variant is a literal double value or a different type
```

<a id="sym-1476551"></a>

## FMovieSceneNumericVariant::GetLiteral

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 143 · prototype

```
double FMovieSceneNumericVariant::GetLiteral() const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476573)

Комментарий исходника

```
Retrieves this variant as a literal double representation.
```

<a id="sym-1476552"></a>

## FMovieSceneNumericVariant::GetLiteralAsFloat

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 149 · prototype

```
float FMovieSceneNumericVariant::GetLiteralAsFloat() const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476574)

Комментарий исходника

```
Retrieves this variant as a literal double representation, clamped to the range of a float.
```

<a id="sym-1476553"></a>

## FMovieSceneNumericVariant::IsCustomPtr

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 155 · prototype

```
bool FMovieSceneNumericVariant::IsCustomPtr() const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476575)

Комментарий исходника

```
Checks whether this variant is a UMovieSceneNumericVariantGetter pointer (ie, GetCustomPtr is valid to call).
```

<a id="sym-1476554"></a>

## FMovieSceneNumericVariant::ShallowCopy

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 165 · prototype

```
FMovieSceneNumericVariant FMovieSceneNumericVariant::ShallowCopy() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470354)

Комментарий исходника

```
Make a shallow (bitwise) copy of this variant.
Does not duplicate the underlying UMovieSceneNumericVariantGetter* if it is set: this function merely copies the ptr.
```

<a id="sym-1476555"></a>

## FMovieSceneNumericVariant::DeepCopy

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 171 · prototype

```
FMovieSceneNumericVariant FMovieSceneNumericVariant::DeepCopy(UObject * NewOuter) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470355)

Комментарий исходника

```
Make a deep copy of this variant by duplicating the underlying UMovieSceneNumericVariantGetter into a new outer if necessary.
```

<a id="sym-1476556"></a>

## FMovieSceneNumericVariant::Serialize

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 178 · prototype

```
bool FMovieSceneNumericVariant::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470365)

Комментарий исходника

```
For StructOpsTypeTraits
```

<a id="sym-1476557"></a>

## FMovieSceneNumericVariant::Identical

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 179 · prototype

```
bool FMovieSceneNumericVariant::Identical(const FMovieSceneNumericVariant * Other,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470370)

<a id="sym-1476558"></a>

## FMovieSceneNumericVariant::AddStructReferencedObjects

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 180 · prototype

```
void FMovieSceneNumericVariant::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470371)

<a id="sym-1476559"></a>

## FMovieSceneNumericVariant::SerializeFromMismatchedTag

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 181 · prototype

```
bool FMovieSceneNumericVariant::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470369)

<a id="sym-1476560"></a>

## FMovieSceneNumericVariant::ExportTextItem

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 182 · prototype

```
bool FMovieSceneNumericVariant::ExportTextItem(FString & ValueStr,const FMovieSceneNumericVariant & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470372)

<a id="sym-1476561"></a>

## FMovieSceneNumericVariant::ImportTextItem

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 183 · prototype

```
bool FMovieSceneNumericVariant::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText,FArchive * InSerializingArchive=nullptr)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470373)

<a id="sym-1476562"></a>

## FMovieSceneNumericVariant::GetPreloadDependencies

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 184 · prototype

```
void FMovieSceneNumericVariant::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470374)

<a id="sym-1476563"></a>

## FMovieSceneNumericVariant::SerializeCustom

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 186 · prototype

```
bool FMovieSceneNumericVariant::SerializeCustom(FArchive & Ar,TFunctionRef<void (FArchive &,uint8 &,void *)>)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470368)

<a id="sym-1476564"></a>

## FMovieSceneNumericVariant::SetTypedData

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 202 · prototype

```
void FMovieSceneNumericVariant::SetTypedData(const T & InValue,uint8 InType)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476576)

Комментарий исходника

```
Assign new, implementation defined typed data to this variant.

@note: If the instance of this class is to be serialized, the parent class should override Serialize
       to provide robust serialization mechanisms besides the built-in bitwise serialization.

@param InValue      The new value to assign. Must be <= 48 bits.
@param InType       A unique, compiletime fixed ID that identifies 'T'. Must be <= 7.
```

<a id="sym-1476565"></a>

## FMovieSceneNumericVariant::UnsafePayloadCast

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 210 · prototype

```
T FMovieSceneNumericVariant::UnsafePayloadCast() const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476577)

Комментарий исходника

```
Cast this variant to a user-defined type.
@note: No type checking is performed other than checking !IsLiteral(). External protections must be made to ensure calling this function is safe.
```

<a id="sym-1476566"></a>

## FMovieSceneNumericVariant::SetTypeBits

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 219 · prototype

```
void FMovieSceneNumericVariant::SetTypeBits(uint8 InType)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470361)

Комментарий исходника

```
Set the type flags for this variant - should only be used where custom typed data is assigned
@note: Only valid to be called where IsLiteral() == false.

@param InType       A unique, compiletime fixed ID that identifies the contained data. Must be <= 7.
```

<a id="sym-1476567"></a>

## FMovieSceneNumericVariant::GetTypeBits

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 226 · prototype

```
uint8 FMovieSceneNumericVariant::GetTypeBits() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470362)

Комментарий исходника

```
Retrieve the type flags for this variant.
@note: Only valid to be called where IsLiteral() == false.
```

<a id="sym-1476568"></a>

## FMovieSceneNumericVariant::GetLiteralRef

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 246 · function

```
double & FMovieSceneNumericVariant::GetLiteralRef()
```

Границы Ctags · строки 246–250

```
248 Вызывает checkSlow(IsLiteral())
249 Возвращает *reinterpret_cast<double*>(Data)
```

<a id="sym-1476569"></a>

## FMovieSceneNumericVariant::HasCustomWeakPtrFlag

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 257 · prototype

```
bool FMovieSceneNumericVariant::HasCustomWeakPtrFlag() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470363)

Комментарий исходника

```
Checks whether this variant has the weak ptr flag.
@note: Only valid to be called if IsCustomPtr() is true
```

<a id="sym-1476570"></a>

## FMovieSceneNumericVariant::FMovieSceneNumericVariant

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 262 · prototype

```
FMovieSceneNumericVariant::FMovieSceneNumericVariant(const FMovieSceneNumericVariant & Other)
```

Явное объявление · строки 262–262

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1476571"></a>

## FMovieSceneNumericVariant::operator =

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 263 · prototype

```
FMovieSceneNumericVariant & FMovieSceneNumericVariant::operator =(const FMovieSceneNumericVariant & Other)
```

Явное объявление · строки 263–263

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1476572"></a>

## FMovieSceneNumericVariant::IsLiteral

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 291 · function

```
bool FMovieSceneNumericVariant::IsLiteral() const
```

AST · строки 291–297

```
293 Объявляет — const uint64 Value = *reinterpret_cast<const uint64*>(Data);
296 Возвращает (Value & TAGGED_Bits) != TAGGED_Bits
```

<a id="sym-1476573"></a>

## FMovieSceneNumericVariant::GetLiteral

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 299 · function

```
double FMovieSceneNumericVariant::GetLiteral() const
```

AST · строки 299–303

```
301 Вызывает checkSlow(IsLiteral())
302 Возвращает *reinterpret_cast<const double*>(Data)
```

<a id="sym-1476574"></a>

## FMovieSceneNumericVariant::GetLiteralAsFloat

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 305 · function

```
float FMovieSceneNumericVariant::GetLiteralAsFloat() const
```

AST · строки 305–314

```
307 Возвращает static_cast<float>( FMath::Clamp<double>( GetLiteral(), std::numeric_limits<float>::lowest(), std::numeric_limits<float>::max() ) )
```

<a id="sym-1476575"></a>

## FMovieSceneNumericVariant::IsCustomPtr

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 316 · function

```
bool FMovieSceneNumericVariant::IsCustomPtr() const
```

AST · строки 316–319

```
318 Возвращает !IsLiteral() && (GetTypeBits() == TYPE_CustomPtr)
```

<a id="sym-1476576"></a>

## FMovieSceneNumericVariant::SetTypedData

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 323 · function

```
void FMovieSceneNumericVariant::SetTypedData(const T & InValue,uint8 InType)
```

AST · строки 323–337

```
325 Вызывает check(InType > TYPE_CustomPtr && (InType <= TYPE_Bits >> 48) )
326 Операция — static_assert(sizeof(T) <= 6, "Type too big. Maximum supported size is 48 bits");
328 Объявляет — uint64 NewValue = 0;
330 Объявляет — void* NewValueAddr = &NewValue;
331 Объявляет — uint8* NewValueBytes = static_cast<uint8*>(NewValueAddr);
333 Вызывает FMemory::Memcpy(NewValueBytes, &InValue, sizeof(T))
335 Записывает в *reinterpret_cast<uint64*>(Data) значение TAGGED_Bits | NewValue
336 Вызывает SetTypeBits(InType)
```

<a id="sym-1476577"></a>

## FMovieSceneNumericVariant::UnsafePayloadCast

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariant.h, строка 340 · function

```
T FMovieSceneNumericVariant::UnsafePayloadCast() const
```

AST · строки 340–346

```
342 Вызывает check(!IsLiteral())
343 Объявляет — const uint64 PtrValue = *reinterpret_cast<const uint64*>(Data) & PAYLOAD_Bits;
344 Объявляет — const void* ValuePtr = &PtrValue;
345 Возвращает *reinterpret_cast<const T*>(ValuePtr)
```

<a id="sym-1476578"></a>

## UMovieSceneNumericVariantGetter::GetValue

Source/Runtime/MovieScene/Public/Variants/MovieSceneNumericVariantGetter.h, строка 25 · function

```
double UMovieSceneNumericVariantGetter::GetValue() const
```

AST · строки 25–28

```
27 Возвращает 0.0
```

<a id="sym-1476579"></a>

## UMovieScenePlayRateCurve::UMovieScenePlayRateCurve

Source/Runtime/MovieScene/Public/Variants/MovieScenePlayRateCurve.h, строка 38 · prototype

```
UMovieScenePlayRateCurve::UMovieScenePlayRateCurve()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470375)

<a id="sym-1476580"></a>

## UMovieScenePlayRateCurve::RemapTime

Source/Runtime/MovieScene/Public/Variants/MovieScenePlayRateCurve.h, строка 41 · prototype

```
FFrameTime UMovieScenePlayRateCurve::RemapTime(FFrameTime In) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470384)

Комментарий исходника

```
Begin UMovieSceneTimeWarpGetter Implementation
```

<a id="sym-1476581"></a>

## UMovieScenePlayRateCurve::InverseRemapTimeCycled

Source/Runtime/MovieScene/Public/Variants/MovieScenePlayRateCurve.h, строка 42 · prototype

```
TOptional<FFrameTime> UMovieScenePlayRateCurve::InverseRemapTimeCycled(FFrameTime InValue,FFrameTime InTimeHint,const UE::MovieScene::FInverseTransformTimeParams & Params) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470385)

<a id="sym-1476582"></a>

## UMovieScenePlayRateCurve::ComputeTraversedHull

Source/Runtime/MovieScene/Public/Variants/MovieScenePlayRateCurve.h, строка 43 · prototype

```
TRange<FFrameTime> UMovieScenePlayRateCurve::ComputeTraversedHull(const TRange<FFrameTime> & Range) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470383)

<a id="sym-1476583"></a>

## UMovieScenePlayRateCurve::InverseRemapTimeWithinRange

Source/Runtime/MovieScene/Public/Variants/MovieScenePlayRateCurve.h, строка 44 · prototype

```
bool UMovieScenePlayRateCurve::InverseRemapTimeWithinRange(FFrameTime InTime,FFrameTime RangeStart,FFrameTime RangeEnd,const TFunctionRef<bool (FFrameTime)> & VisitorCallback) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470386)

<a id="sym-1476584"></a>

## UMovieScenePlayRateCurve::InitializeDefaults

Source/Runtime/MovieScene/Public/Variants/MovieScenePlayRateCurve.h, строка 45 · prototype

```
void UMovieScenePlayRateCurve::InitializeDefaults(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470377)

<a id="sym-1476585"></a>

## UMovieScenePlayRateCurve::PopulateChannelProxy

Source/Runtime/MovieScene/Public/Variants/MovieScenePlayRateCurve.h, строка 46 · prototype

```
EMovieSceneChannelProxyType UMovieScenePlayRateCurve::PopulateChannelProxy(FMovieSceneChannelProxyData & OutProxyData,EAllowTopLevelChannels AllowTopLevel)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470381)

<a id="sym-1476586"></a>

## UMovieScenePlayRateCurve::DeleteChannel

Source/Runtime/MovieScene/Public/Variants/MovieScenePlayRateCurve.h, строка 47 · prototype

```
bool UMovieScenePlayRateCurve::DeleteChannel(FMovieSceneTimeWarpVariant & OutVariant,FName ChannelName)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470382)

<a id="sym-1476587"></a>

## UMovieScenePlayRateCurve::ScaleBy

Source/Runtime/MovieScene/Public/Variants/MovieScenePlayRateCurve.h, строка 48 · prototype

```
void UMovieScenePlayRateCurve::ScaleBy(double UnwarpedScaleFactor)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470387)

<a id="sym-1476588"></a>

## UMovieScenePlayRateCurve::GetDomain

Source/Runtime/MovieScene/Public/Variants/MovieScenePlayRateCurve.h, строка 49 · prototype

```
UE::MovieScene::ETimeWarpChannelDomain UMovieScenePlayRateCurve::GetDomain() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470388)

<a id="sym-1476589"></a>

## UMovieScenePlayRateCurve::Modify

Source/Runtime/MovieScene/Public/Variants/MovieScenePlayRateCurve.h, строка 53 · prototype

```
bool UMovieScenePlayRateCurve::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470376)

<a id="sym-1476590"></a>

## UMovieScenePlayRateCurve::PostLoad

Source/Runtime/MovieScene/Public/Variants/MovieScenePlayRateCurve.h, строка 56 · prototype

```
void UMovieScenePlayRateCurve::PostLoad()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470378)

<a id="sym-1476591"></a>

## UMovieScenePlayRateCurve::GetTimeWarpCurve

Source/Runtime/MovieScene/Public/Variants/MovieScenePlayRateCurve.h, строка 58 · prototype

```
const UE::MovieScene::FPiecewiseCurve & UMovieScenePlayRateCurve::GetTimeWarpCurve() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470380)

<a id="sym-1476592"></a>

## UMovieScenePlayRateCurve::InvalidateTimeWarp

Source/Runtime/MovieScene/Public/Variants/MovieScenePlayRateCurve.h, строка 62 · prototype

```
void UMovieScenePlayRateCurve::InvalidateTimeWarp()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470379)

<a id="sym-1476593"></a>

## UMovieSceneTimeWarpCurve::UMovieSceneTimeWarpCurve

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpCurve.h, строка 21 · prototype

```
UMovieSceneTimeWarpCurve::UMovieSceneTimeWarpCurve()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470389)

<a id="sym-1476594"></a>

## UMovieSceneTimeWarpCurve::RemapTime

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpCurve.h, строка 24 · prototype

```
FFrameTime UMovieSceneTimeWarpCurve::RemapTime(FFrameTime In) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470394)

Комментарий исходника

```
Begin UMovieSceneTimeWarpGetter Implementation
```

<a id="sym-1476595"></a>

## UMovieSceneTimeWarpCurve::InverseRemapTimeCycled

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpCurve.h, строка 25 · prototype

```
TOptional<FFrameTime> UMovieSceneTimeWarpCurve::InverseRemapTimeCycled(FFrameTime InValue,FFrameTime InTimeHint,const UE::MovieScene::FInverseTransformTimeParams & Params) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470395)

<a id="sym-1476596"></a>

## UMovieSceneTimeWarpCurve::ComputeTraversedHull

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpCurve.h, строка 26 · prototype

```
TRange<FFrameTime> UMovieSceneTimeWarpCurve::ComputeTraversedHull(const TRange<FFrameTime> & Range) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470393)

<a id="sym-1476597"></a>

## UMovieSceneTimeWarpCurve::InverseRemapTimeWithinRange

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpCurve.h, строка 27 · prototype

```
bool UMovieSceneTimeWarpCurve::InverseRemapTimeWithinRange(FFrameTime InTime,FFrameTime RangeStart,FFrameTime RangeEnd,const TFunctionRef<bool (FFrameTime)> & VisitorCallback) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470396)

<a id="sym-1476598"></a>

## UMovieSceneTimeWarpCurve::InitializeDefaults

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpCurve.h, строка 28 · prototype

```
void UMovieSceneTimeWarpCurve::InitializeDefaults(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470390)

<a id="sym-1476599"></a>

## UMovieSceneTimeWarpCurve::PopulateChannelProxy

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpCurve.h, строка 29 · prototype

```
EMovieSceneChannelProxyType UMovieSceneTimeWarpCurve::PopulateChannelProxy(FMovieSceneChannelProxyData & OutProxyData,EAllowTopLevelChannels AllowTopLevel)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470391)

<a id="sym-1476600"></a>

## UMovieSceneTimeWarpCurve::DeleteChannel

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpCurve.h, строка 30 · prototype

```
bool UMovieSceneTimeWarpCurve::DeleteChannel(FMovieSceneTimeWarpVariant & OutVariant,FName ChannelName)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470392)

<a id="sym-1476601"></a>

## UMovieSceneTimeWarpCurve::ScaleBy

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpCurve.h, строка 31 · prototype

```
void UMovieSceneTimeWarpCurve::ScaleBy(double UnwarpedScaleFactor)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470397)

<a id="sym-1476602"></a>

## UMovieSceneTimeWarpCurve::GetDomain

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpCurve.h, строка 32 · prototype

```
UE::MovieScene::ETimeWarpChannelDomain UMovieSceneTimeWarpCurve::GetDomain() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470398)

<a id="sym-1476603"></a>

## UMovieSceneTimeWarpGetter::UMovieSceneTimeWarpGetter

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpGetter.h, строка 51 · prototype

```
UMovieSceneTimeWarpGetter::UMovieSceneTimeWarpGetter()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470399)

Комментарий исходника

```
Default constructor
```

<a id="sym-1476604"></a>

## UMovieSceneTimeWarpGetter::ScaleBy

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpGetter.h, строка 62 · prototype

```
void UMovieSceneTimeWarpGetter::ScaleBy(double UnwarpedScaleFactor)
```

Явное объявление · строки 62–62

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1476605"></a>

## UMovieSceneTimeWarpGetter::IsMuted

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpGetter.h, строка 131 · prototype

```
bool UMovieSceneTimeWarpGetter::IsMuted(FName ChannelName) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470403)

<a id="sym-1476606"></a>

## UMovieSceneTimeWarpGetter::SetIsMuted

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpGetter.h, строка 132 · prototype

```
void UMovieSceneTimeWarpGetter::SetIsMuted(FName ChannelName,bool bIsMuted)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470404)

<a id="sym-1476607"></a>

## UMovieSceneTimeWarpGetter::IsMuted

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpGetter.h, строка 134 · prototype

```
bool UMovieSceneTimeWarpGetter::IsMuted() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470405)

<a id="sym-1476608"></a>

## UMovieSceneTimeWarpGetter::SetIsMuted

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpGetter.h, строка 135 · prototype

```
void UMovieSceneTimeWarpGetter::SetIsMuted(bool bIsMuted)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470406)

<a id="sym-1476609"></a>

## UMovieSceneTimeWarpGetter::InitializeDefaults

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpGetter.h, строка 143 · function

```
void UMovieSceneTimeWarpGetter::InitializeDefaults(UMovieSceneSection * Section)
```

AST · строки 143–145

```
144 Пустое тело функции.
```

<a id="sym-1476610"></a>

## UMovieSceneTimeWarpGetter::PopulateChannelProxy

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpGetter.h, строка 151 · prototype

```
EMovieSceneChannelProxyType UMovieSceneTimeWarpGetter::PopulateChannelProxy(FMovieSceneChannelProxyData & OutProxyData,EAllowTopLevelChannels AllowTopLevel)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470400)

Комментарий исходника

```
Populate a channel proxy with this time-warp if possible
```

<a id="sym-1476611"></a>

## UMovieSceneTimeWarpGetter::DeleteChannel

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpGetter.h, строка 157 · prototype

```
bool UMovieSceneTimeWarpGetter::DeleteChannel(FMovieSceneTimeWarpVariant & OutVariant,FName ChannelName)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470401)

Комментарий исходника

```
Attempt to delete this time-warp from a channel proxy if it matches the specified name
```

<a id="sym-1476612"></a>

## FMovieSceneTimeWarpVariant::FMovieSceneTimeWarpVariant

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 57 · function

```
FMovieSceneTimeWarpVariant::FMovieSceneTimeWarpVariant()
```

AST · строки 57–60

```
58 Инициализирует — : Variant(1.0)
59 Пустое тело функции.
```

<a id="sym-1476613"></a>

## FMovieSceneTimeWarpVariant::FMovieSceneTimeWarpVariant

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 66 · function

```
FMovieSceneTimeWarpVariant::FMovieSceneTimeWarpVariant(double InLiteralPlayRate)
```

Передаёт управление Set с аргументами InLiteralPlayRate. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает Set(InLiteralPlayRate)
```

<a id="sym-1476614"></a>

## FMovieSceneTimeWarpVariant::FMovieSceneTimeWarpVariant

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 75 · function

```
FMovieSceneTimeWarpVariant::FMovieSceneTimeWarpVariant(const FMovieSceneTimeWarpFixedFrame & In)
```

AST · строки 75–79

```
76 Инициализирует — : Variant(NoInit)
78 Вызывает Set(In)
```

<a id="sym-1476615"></a>

## FMovieSceneTimeWarpVariant::FMovieSceneTimeWarpVariant

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 85 · function

```
FMovieSceneTimeWarpVariant::FMovieSceneTimeWarpVariant(const FMovieSceneTimeWarpLoop & In)
```

AST · строки 85–89

```
86 Инициализирует — : Variant(NoInit)
88 Вызывает Set(In)
```

<a id="sym-1476616"></a>

## FMovieSceneTimeWarpVariant::FMovieSceneTimeWarpVariant

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 95 · function

```
FMovieSceneTimeWarpVariant::FMovieSceneTimeWarpVariant(const FMovieSceneTimeWarpClamp & In)
```

AST · строки 95–99

```
96 Инициализирует — : Variant(NoInit)
98 Вызывает Set(In)
```

<a id="sym-1476617"></a>

## FMovieSceneTimeWarpVariant::FMovieSceneTimeWarpVariant

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 105 · function

```
FMovieSceneTimeWarpVariant::FMovieSceneTimeWarpVariant(UMovieSceneTimeWarpGetter * In)
```

AST · строки 105–109

```
106 Инициализирует — : Variant(NoInit)
108 Вызывает Set(In)
```

<a id="sym-1476618"></a>

## FMovieSceneTimeWarpVariant::FMovieSceneTimeWarpVariant

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 115 · function

```
FMovieSceneTimeWarpVariant::FMovieSceneTimeWarpVariant(const FMovieSceneTimeWarpVariant & Other)
```

AST · строки 115–118

```
116 Инициализирует — : Variant(Other.Variant.ShallowCopy())
117 Пустое тело функции.
```

<a id="sym-1476619"></a>

## FMovieSceneTimeWarpVariant::operator =

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 124 · function

```
FMovieSceneTimeWarpVariant & FMovieSceneTimeWarpVariant::operator =(const FMovieSceneTimeWarpVariant & Other)
```

Границы Ctags · строки 124–128

```
126 Записывает в Variant значение Other.Variant.ShallowCopy()
127 Возвращает *this
```

<a id="sym-1476620"></a>

## FMovieSceneTimeWarpVariant::FMovieSceneTimeWarpVariant

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 134 · prototype

```
FMovieSceneTimeWarpVariant::FMovieSceneTimeWarpVariant(FMovieSceneTimeWarpVariant &&)
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1476621"></a>

## FMovieSceneTimeWarpVariant::operator =

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 140 · prototype

```
FMovieSceneTimeWarpVariant & FMovieSceneTimeWarpVariant::operator =(FMovieSceneTimeWarpVariant &&)
```

Явное объявление · строки 140–140

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1476622"></a>

## FMovieSceneTimeWarpVariant::operator =

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 146 · function

```
FMovieSceneTimeWarpVariant & FMovieSceneTimeWarpVariant::operator =(double InLiteralPlayRate)
```

Границы Ctags · строки 146–150

```
148 Вызывает Set(InLiteralPlayRate)
149 Возвращает *this
```

<a id="sym-1476623"></a>

## operator ==

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 156 · function

```
bool operator ==(const FMovieSceneTimeWarpVariant & A,const FMovieSceneTimeWarpVariant & B)
```

Результат определяет оператор == для левого операнда A.Variant и правого операнда B.Variant.

AST · строки 156–159

```
158 Возвращает A.Variant == B.Variant
```

<a id="sym-1476624"></a>

## operator !=

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 165 · function

```
bool operator !=(const FMovieSceneTimeWarpVariant & A,const FMovieSceneTimeWarpVariant & B)
```

Результат определяет оператор != для левого операнда A.Variant и правого операнда B.Variant.

AST · строки 165–168

```
167 Возвращает A.Variant != B.Variant
```

<a id="sym-1476625"></a>

## FMovieSceneTimeWarpVariant::ShallowCopy

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 175 · function

```
FMovieSceneTimeWarpVariant FMovieSceneTimeWarpVariant::ShallowCopy() const
```

AST · строки 175–178

```
177 Возвращает FMovieSceneTimeWarpVariant(Variant.ShallowCopy())
```

<a id="sym-1476626"></a>

## FMovieSceneTimeWarpVariant::DeepCopy

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 185 · function

```
FMovieSceneTimeWarpVariant FMovieSceneTimeWarpVariant::DeepCopy(UObject * NewOuter) const
```

AST · строки 185–193

```
187 Если (GetType() == EMovieSceneTimeWarpType::Custom)
189   Возвращает FMovieSceneTimeWarpVariant(Variant.DeepCopy(NewOuter))
192 Возвращает ShallowCopy()
```

<a id="sym-1476627"></a>

## FMovieSceneTimeWarpVariant::MakeWeakUnsafe

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 200 · function

```
void FMovieSceneTimeWarpVariant::MakeWeakUnsafe()
```

Передаёт управление Variant.MakeWeakUnsafe без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает Variant.MakeWeakUnsafe()
```

<a id="sym-1476628"></a>

## FMovieSceneTimeWarpVariant::RemapTime

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 214 · prototype

```
FFrameTime FMovieSceneTimeWarpVariant::RemapTime(FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470425)

Комментарий исходника

```
Remap the specified time using this time-warp

@param InTime     The time to remap
@return The time-warped time
```

<a id="sym-1476629"></a>

## FMovieSceneTimeWarpVariant::GetType

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 223 · prototype

```
EMovieSceneTimeWarpType FMovieSceneTimeWarpVariant::GetType() const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476653)

Комментарий исходника

```
Retrieve the type of this variant as an enumeration
```

<a id="sym-1476630"></a>

## FMovieSceneTimeWarpVariant::AsFixedPlayRate

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 230 · prototype

```
double FMovieSceneTimeWarpVariant::AsFixedPlayRate() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470414)

Комментарий исходника

```
Retrieve this time-warp's constant play rate.
@note: Only valid where GetType() == EMovieSceneTimeWarpType::FixedPlayRate
```

<a id="sym-1476631"></a>

## FMovieSceneTimeWarpVariant::AsFixedPlayRateFloat

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 237 · prototype

```
float FMovieSceneTimeWarpVariant::AsFixedPlayRateFloat() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470415)

Комментарий исходника

```
Retrieve this time-warp's constant play rate clampoed to the range of a float
@note: Only valid where GetType() == EMovieSceneTimeWarpType::FixedPlayRate
```

<a id="sym-1476632"></a>

## FMovieSceneTimeWarpVariant::AsFixedTime

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 244 · prototype

```
FMovieSceneTimeWarpFixedFrame FMovieSceneTimeWarpVariant::AsFixedTime() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470416)

Комментарий исходника

```
Cast this variant to a fixed time.
@note: Only valid where GetType() == EMovieSceneTimeWarpType::FixedTime
```

<a id="sym-1476633"></a>

## FMovieSceneTimeWarpVariant::AsFrameRate

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 251 · prototype

```
FMovieSceneTimeWarpFrameRate FMovieSceneTimeWarpVariant::AsFrameRate() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470417)

Комментарий исходника

```
Cast this variant to a frame-rate conversion
@note: Only valid where GetType() == EMovieSceneTimeWarpType::FrameRate
```

<a id="sym-1476634"></a>

## FMovieSceneTimeWarpVariant::AsLoop

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 258 · prototype

```
FMovieSceneTimeWarpLoop FMovieSceneTimeWarpVariant::AsLoop() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470418)

Комментарий исходника

```
Cast this variant to a frame-based loop
@note: Only valid where GetType() == EMovieSceneTimeWarpType::Loop
```

<a id="sym-1476635"></a>

## FMovieSceneTimeWarpVariant::AsClamp

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 265 · prototype

```
FMovieSceneTimeWarpClamp FMovieSceneTimeWarpVariant::AsClamp() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470419)

Комментарий исходника

```
Cast this variant to a clamped range
@note: Only valid where GetType() == EMovieSceneTimeWarpType::Clamp
```

<a id="sym-1476636"></a>

## FMovieSceneTimeWarpVariant::AsLoopFloat

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 272 · prototype

```
FMovieSceneTimeWarpLoopFloat FMovieSceneTimeWarpVariant::AsLoopFloat() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470420)

Комментарий исходника

```
Cast this variant to a floating-point loop
@note: Only valid where GetType() == EMovieSceneTimeWarpType::LoopFloat
```

<a id="sym-1476637"></a>

## FMovieSceneTimeWarpVariant::AsClampFloat

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 279 · prototype

```
FMovieSceneTimeWarpClampFloat FMovieSceneTimeWarpVariant::AsClampFloat() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470421)

Комментарий исходника

```
Cast this variant to a floating-point clamped range
@note: Only valid where GetType() == EMovieSceneTimeWarpType::ClampFloat
```

<a id="sym-1476638"></a>

## FMovieSceneTimeWarpVariant::AsCustom

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 286 · prototype

```
UMovieSceneTimeWarpGetter * FMovieSceneTimeWarpVariant::AsCustom() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470422)

Комментарий исходника

```
Cast this variant to a custom time warp implementation
@note: Only valid where GetType() == EMovieSceneTimeWarpType::Custom
```

<a id="sym-1476639"></a>

## FMovieSceneTimeWarpVariant::Set

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 295 · prototype

```
void FMovieSceneTimeWarpVariant::Set(double InLiteralPlayRate)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470407)

Комментарий исходника

```
Make this time-warp play at a constant play-rate
```

<a id="sym-1476640"></a>

## FMovieSceneTimeWarpVariant::Set

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 301 · prototype

```
void FMovieSceneTimeWarpVariant::Set(const FMovieSceneTimeWarpFixedFrame & InValue)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470408)

Комментарий исходника

```
Make this time-warp always return a fixed frame number
```

<a id="sym-1476641"></a>

## FMovieSceneTimeWarpVariant::Set

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 307 · prototype

```
void FMovieSceneTimeWarpVariant::Set(const FMovieSceneTimeWarpFrameRate & InValue)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470409)

Комментарий исходника

```
Make this time-warp transform from one frame rate to another
```

<a id="sym-1476642"></a>

## FMovieSceneTimeWarpVariant::Set

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 313 · prototype

```
void FMovieSceneTimeWarpVariant::Set(const FMovieSceneTimeWarpLoop & InValue)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470410)

Комментарий исходника

```
Make this time-warp loop within the specified bounds
```

<a id="sym-1476643"></a>

## FMovieSceneTimeWarpVariant::Set

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 319 · prototype

```
void FMovieSceneTimeWarpVariant::Set(const FMovieSceneTimeWarpClamp & InValue)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470411)

Комментарий исходника

```
Make this time-warp clamp to the specified bounds
```

<a id="sym-1476644"></a>

## FMovieSceneTimeWarpVariant::Set

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 325 · prototype

```
void FMovieSceneTimeWarpVariant::Set(const FMovieSceneTimeWarpLoopFloat & InValue)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470412)

Комментарий исходника

```
Make this time-warp loop within the specified bounds
```

<a id="sym-1476645"></a>

## FMovieSceneTimeWarpVariant::Set

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 331 · prototype

```
void FMovieSceneTimeWarpVariant::Set(const FMovieSceneTimeWarpClampFloat & InValue)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470413)

Комментарий исходника

```
Make this time-warp clamp to the specified bounds
```

<a id="sym-1476646"></a>

## FMovieSceneTimeWarpVariant::Set

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 337 · prototype

```
void FMovieSceneTimeWarpVariant::Set(UMovieSceneTimeWarpGetter * InDynamicValue)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470423)

Комментарий исходника

```
Make this time-warp a custom dynamic value
```

<a id="sym-1476647"></a>

## FMovieSceneTimeWarpVariant::ScaleBy

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 343 · prototype

```
void FMovieSceneTimeWarpVariant::ScaleBy(double ScaleFactor)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470424)

Комментарий исходника

```
Scale this time-warp by a factor
```

<a id="sym-1476648"></a>

## FMovieSceneTimeWarpVariant::Serialize

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 348 · prototype

```
bool FMovieSceneTimeWarpVariant::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470426)

Комментарий исходника

```
~ For TStructOpsTypeTraits
```

<a id="sym-1476649"></a>

## FMovieSceneTimeWarpVariant::SerializeFromMismatchedTag

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 349 · prototype

```
bool FMovieSceneTimeWarpVariant::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470428)

<a id="sym-1476650"></a>

## FMovieSceneTimeWarpVariant::ExportTextItem

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 350 · prototype

```
bool FMovieSceneTimeWarpVariant::ExportTextItem(FString & ValueStr,const FMovieSceneTimeWarpVariant & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470429)

<a id="sym-1476651"></a>

## FMovieSceneTimeWarpVariant::ImportTextItem

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 351 · prototype

```
bool FMovieSceneTimeWarpVariant::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470430)

<a id="sym-1476652"></a>

## FMovieSceneTimeWarpVariant::FMovieSceneTimeWarpVariant

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 356 · function

```
FMovieSceneTimeWarpVariant::FMovieSceneTimeWarpVariant(FMovieSceneNumericVariant && Other)
```

AST · строки 356–359

```
357 Инициализирует — : Variant(MoveTemp(Other))
358 Пустое тело функции.
```

<a id="sym-1476653"></a>

## FMovieSceneTimeWarpVariant::GetType

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariant.h, строка 384 · function

```
EMovieSceneTimeWarpType FMovieSceneTimeWarpVariant::GetType() const
```

AST · строки 384–387

```
386 Возвращает Variant.IsLiteral() ? EMovieSceneTimeWarpType::FixedPlayRate : static_cast<EMovieSceneTimeWarpType>(Variant.GetTypeBits() + 1)
```

<a id="sym-1476654"></a>

## FMovieSceneTimeWarpLoop::LoopTime

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariantPayloads.h, строка 76 · prototype

```
FFrameTime FMovieSceneTimeWarpLoop::LoopTime(FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470439)

<a id="sym-1476655"></a>

## FMovieSceneTimeWarpLoop::LoopTime

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariantPayloads.h, строка 77 · prototype

```
FFrameTime FMovieSceneTimeWarpLoop::LoopTime(FFrameTime InTime,int32 & OutLoop) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470440)

<a id="sym-1476656"></a>

## FMovieSceneTimeWarpLoop::ComputeTraversedHull

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariantPayloads.h, строка 78 · prototype

```
TRange<FFrameTime> FMovieSceneTimeWarpLoop::ComputeTraversedHull(const TRange<FFrameTime> & Range) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470441)

<a id="sym-1476657"></a>

## FMovieSceneTimeWarpLoop::InverseRemapTimeCycled

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariantPayloads.h, строка 79 · prototype

```
TOptional<FFrameTime> FMovieSceneTimeWarpLoop::InverseRemapTimeCycled(FFrameTime InValue,FFrameTime InTimeHint,const UE::MovieScene::FInverseTransformTimeParams & Params) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470442)

<a id="sym-1476658"></a>

## FMovieSceneTimeWarpLoop::InverseRemapTimeWithinRange

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariantPayloads.h, строка 80 · prototype

```
bool FMovieSceneTimeWarpLoop::InverseRemapTimeWithinRange(FFrameTime InTime,FFrameTime RangeStart,FFrameTime RangeEnd,const TFunctionRef<bool (FFrameTime)> & VisitorCallback) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470443)

<a id="sym-1476659"></a>

## FMovieSceneTimeWarpLoop::ExtractBoundariesWithinRange

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariantPayloads.h, строка 81 · prototype

```
bool FMovieSceneTimeWarpLoop::ExtractBoundariesWithinRange(const TRange<FFrameTime> & Range,const TFunctionRef<bool (FFrameTime)> & InVisitor) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470444)

<a id="sym-1476660"></a>

## FMovieSceneTimeWarpClamp::Clamp

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariantPayloads.h, строка 98 · prototype

```
FFrameTime FMovieSceneTimeWarpClamp::Clamp(FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470445)

<a id="sym-1476661"></a>

## FMovieSceneTimeWarpClamp::ComputeTraversedHull

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariantPayloads.h, строка 99 · prototype

```
TRange<FFrameTime> FMovieSceneTimeWarpClamp::ComputeTraversedHull(const TRange<FFrameTime> & Range) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470446)

<a id="sym-1476662"></a>

## FMovieSceneTimeWarpLoopFloat::LoopTime

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariantPayloads.h, строка 116 · prototype

```
FFrameTime FMovieSceneTimeWarpLoopFloat::LoopTime(FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470447)

<a id="sym-1476663"></a>

## FMovieSceneTimeWarpLoopFloat::LoopTime

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariantPayloads.h, строка 117 · prototype

```
FFrameTime FMovieSceneTimeWarpLoopFloat::LoopTime(FFrameTime InTime,int32 & OutLoop) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470448)

<a id="sym-1476664"></a>

## FMovieSceneTimeWarpLoopFloat::ComputeTraversedHull

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariantPayloads.h, строка 118 · prototype

```
TRange<FFrameTime> FMovieSceneTimeWarpLoopFloat::ComputeTraversedHull(const TRange<FFrameTime> & Range) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470449)

<a id="sym-1476665"></a>

## FMovieSceneTimeWarpLoopFloat::InverseRemapTimeCycled

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariantPayloads.h, строка 119 · prototype

```
TOptional<FFrameTime> FMovieSceneTimeWarpLoopFloat::InverseRemapTimeCycled(FFrameTime InValue,FFrameTime InTimeHint,const UE::MovieScene::FInverseTransformTimeParams & Params) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470450)

<a id="sym-1476666"></a>

## FMovieSceneTimeWarpLoopFloat::InverseRemapTimeWithinRange

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariantPayloads.h, строка 120 · prototype

```
bool FMovieSceneTimeWarpLoopFloat::InverseRemapTimeWithinRange(FFrameTime InTime,FFrameTime RangeStart,FFrameTime RangeEnd,const TFunctionRef<bool (FFrameTime)> & VisitorCallback) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470451)

<a id="sym-1476667"></a>

## FMovieSceneTimeWarpLoopFloat::ExtractBoundariesWithinRange

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariantPayloads.h, строка 121 · prototype

```
bool FMovieSceneTimeWarpLoopFloat::ExtractBoundariesWithinRange(const TRange<FFrameTime> & Range,const TFunctionRef<bool (FFrameTime)> & InVisitor) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470452)

<a id="sym-1476668"></a>

## FMovieSceneTimeWarpClampFloat::Clamp

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariantPayloads.h, строка 137 · prototype

```
FFrameTime FMovieSceneTimeWarpClampFloat::Clamp(FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470453)

<a id="sym-1476669"></a>

## FMovieSceneTimeWarpClampFloat::ComputeTraversedHull

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariantPayloads.h, строка 138 · prototype

```
TRange<FFrameTime> FMovieSceneTimeWarpClampFloat::ComputeTraversedHull(const TRange<FFrameTime> & Range) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470454)

<a id="sym-1476670"></a>

## FMovieSceneTimeWarpFrameRate::FMovieSceneTimeWarpFrameRate

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariantPayloads.h, строка 151 · prototype

```
FMovieSceneTimeWarpFrameRate::FMovieSceneTimeWarpFrameRate()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470455)

<a id="sym-1476671"></a>

## FMovieSceneTimeWarpFrameRate::FMovieSceneTimeWarpFrameRate

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariantPayloads.h, строка 152 · prototype

```
FMovieSceneTimeWarpFrameRate::FMovieSceneTimeWarpFrameRate(FFrameRate InRate)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470456)

<a id="sym-1476672"></a>

## FMovieSceneTimeWarpFrameRate::GetFrameRate

Source/Runtime/MovieScene/Public/Variants/MovieSceneTimeWarpVariantPayloads.h, строка 154 · prototype

```
FFrameRate FMovieSceneTimeWarpFrameRate::GetFrameRate() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470457)

<a id="sym-1476673"></a>

## FActiveMovieSceneCaptures::Get

Source/Runtime/MovieSceneCapture/Private/ActiveMovieSceneCaptures.cpp, строка 7 · function

```
FActiveMovieSceneCaptures & FActiveMovieSceneCaptures::Get()
```

Границы Ctags · строки 7–15

```
9 Если (!Singleton)
11   Вызывает Singleton.Reset(new FActiveMovieSceneCaptures)
14 Возвращает *Singleton
```

<a id="sym-1476674"></a>

## FActiveMovieSceneCaptures::Add

Source/Runtime/MovieSceneCapture/Private/ActiveMovieSceneCaptures.cpp, строка 17 · function

```
void FActiveMovieSceneCaptures::Add(UMovieSceneCapture * Capture)
```

Передаёт управление ActiveCaptures.AddUnique с аргументами Capture. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает ActiveCaptures.AddUnique(Capture)
```

<a id="sym-1476675"></a>

## FActiveMovieSceneCaptures::Remove

Source/Runtime/MovieSceneCapture/Private/ActiveMovieSceneCaptures.cpp, строка 22 · function

```
void FActiveMovieSceneCaptures::Remove(UMovieSceneCapture * Capture)
```

Передаёт управление ActiveCaptures.Remove с аргументами Capture. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает ActiveCaptures.Remove(Capture)
```

<a id="sym-1476676"></a>

## FActiveMovieSceneCaptures::Tick

Source/Runtime/MovieSceneCapture/Private/ActiveMovieSceneCaptures.cpp, строка 27 · function

```
void FActiveMovieSceneCaptures::Tick(float DeltaSeconds)
```

AST · строки 27–41

```
29 Объявляет — TArray<TObjectPtr<UMovieSceneCapture>> Captures = ActiveCaptures;
30 Перебор — for (auto& Capture : Captures)
32   Если (Capture->ShouldFinalize())
34     Вызывает Capture->Finalize()
36   Иначе
38     Вызывает Capture->Tick(DeltaSeconds)
```

<a id="sym-1476677"></a>

## FActiveMovieSceneCaptures::Shutdown

Source/Runtime/MovieSceneCapture/Private/ActiveMovieSceneCaptures.cpp, строка 43 · function

```
void FActiveMovieSceneCaptures::Shutdown()
```

AST · строки 43–54

```
45 Объявляет — TArray<TObjectPtr<UMovieSceneCapture>> ActiveCapturesCopy;
46 Вызывает Swap(ActiveCaptures, ActiveCapturesCopy)
48 Перебор — for (auto& Obj : ActiveCapturesCopy)
50   Вызывает Obj->Finalize()
53 Вызывает Singleton.Reset()
```

<a id="sym-1476678"></a>

## FActiveMovieSceneCaptures::AddReferencedObjects

Source/Runtime/MovieSceneCapture/Private/ActiveMovieSceneCaptures.cpp, строка 56 · function

```
void FActiveMovieSceneCaptures::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами ActiveCaptures. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает Collector.AddReferencedObjects(ActiveCaptures)
```

<a id="sym-1476679"></a>

## FActiveMovieSceneCaptures::GetReferencerName

Source/Runtime/MovieSceneCapture/Private/ActiveMovieSceneCaptures.cpp, строка 61 · function

```
FString FActiveMovieSceneCaptures::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FActiveMovieSceneCaptures". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает TEXT("FActiveMovieSceneCaptures")
```

<a id="sym-1476680"></a>

## FActiveMovieSceneCaptures::Get

Source/Runtime/MovieSceneCapture/Private/ActiveMovieSceneCaptures.h, строка 15 · prototype

```
FActiveMovieSceneCaptures & FActiveMovieSceneCaptures::Get()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476673)

Комментарий исходника

```
Singleton access to an instance of this class
```

<a id="sym-1476681"></a>

## FActiveMovieSceneCaptures::Add

Source/Runtime/MovieSceneCapture/Private/ActiveMovieSceneCaptures.h, строка 18 · prototype

```
void FActiveMovieSceneCaptures::Add(UMovieSceneCapture * Capture)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476674)

Комментарий исходника

```
Add a capture to this class to ensure that it will get updated
```

<a id="sym-1476682"></a>

## FActiveMovieSceneCaptures::Remove

Source/Runtime/MovieSceneCapture/Private/ActiveMovieSceneCaptures.h, строка 21 · prototype

```
void FActiveMovieSceneCaptures::Remove(UMovieSceneCapture * Capture)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476675)

Комментарий исходника

```
Remove a capture from this class
```

<a id="sym-1476683"></a>

## FActiveMovieSceneCaptures::Shutdown

Source/Runtime/MovieSceneCapture/Private/ActiveMovieSceneCaptures.h, строка 24 · prototype

```
void FActiveMovieSceneCaptures::Shutdown()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476677)

Комментарий исходника

```
Shutdown this class, waiting for any currently active captures to finish capturing
```

<a id="sym-1476684"></a>

## FActiveMovieSceneCaptures::GetActiveCaptures

Source/Runtime/MovieSceneCapture/Private/ActiveMovieSceneCaptures.h, строка 27 · function

```
const TArray<UMovieSceneCapture * > & FActiveMovieSceneCaptures::GetActiveCaptures() const
```

Возвращает результат ObjectPtrDecay с аргументами ActiveCaptures. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 27–27

```
27 Возвращает ObjectPtrDecay(ActiveCaptures)
```

<a id="sym-1476685"></a>

## FActiveMovieSceneCaptures::AddReferencedObjects

Source/Runtime/MovieSceneCapture/Private/ActiveMovieSceneCaptures.h, строка 32 · prototype

```
void FActiveMovieSceneCaptures::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476678)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1476686"></a>

## FActiveMovieSceneCaptures::GetReferencerName

Source/Runtime/MovieSceneCapture/Private/ActiveMovieSceneCaptures.h, строка 33 · prototype

```
FString FActiveMovieSceneCaptures::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476679)

<a id="sym-1476687"></a>

## FActiveMovieSceneCaptures::GetTickableGameObjectWorld

Source/Runtime/MovieSceneCapture/Private/ActiveMovieSceneCaptures.h, строка 37 · function

```
UWorld * FActiveMovieSceneCaptures::GetTickableGameObjectWorld() const
```

AST · строки 37–37

```
37 Возвращает ActiveCaptures.Num() != 0 ? ActiveCaptures[0]->GetWorld() : nullptr
```

<a id="sym-1476688"></a>

## FActiveMovieSceneCaptures::IsTickableInEditor

Source/Runtime/MovieSceneCapture/Private/ActiveMovieSceneCaptures.h, строка 38 · function

```
bool FActiveMovieSceneCaptures::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-1476689"></a>

## FActiveMovieSceneCaptures::IsTickable

Source/Runtime/MovieSceneCapture/Private/ActiveMovieSceneCaptures.h, строка 39 · function

```
bool FActiveMovieSceneCaptures::IsTickable() const
```

AST · строки 39–39

```
39 Возвращает ActiveCaptures.Num() != 0
```

<a id="sym-1476690"></a>

## FActiveMovieSceneCaptures::IsTickableWhenPaused

Source/Runtime/MovieSceneCapture/Private/ActiveMovieSceneCaptures.h, строка 40 · function

```
bool FActiveMovieSceneCaptures::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–40

```
40 Возвращает false
```

<a id="sym-1476691"></a>

## FActiveMovieSceneCaptures::GetStatId

Source/Runtime/MovieSceneCapture/Private/ActiveMovieSceneCaptures.h, строка 41 · function

```
TStatId FActiveMovieSceneCaptures::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FActiveMovieSceneCaptures, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FActiveMovieSceneCaptures, STATGROUP_Tickables)
```

<a id="sym-1476692"></a>

## FActiveMovieSceneCaptures::Tick

Source/Runtime/MovieSceneCapture/Private/ActiveMovieSceneCaptures.h, строка 42 · prototype

```
void FActiveMovieSceneCaptures::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476676)

<a id="sym-1476693"></a>

## FActiveMovieSceneCaptures::FActiveMovieSceneCaptures

Source/Runtime/MovieSceneCapture/Private/ActiveMovieSceneCaptures.h, строка 46 · function

```
FActiveMovieSceneCaptures::FActiveMovieSceneCaptures()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1476694"></a>

## FFrameCaptureViewExtension::FFrameCaptureViewExtension

Source/Runtime/MovieSceneCapture/Private/CompositionGraphCaptureProtocol.cpp, строка 25 · function

```
FFrameCaptureViewExtension::FFrameCaptureViewExtension(const FAutoRegister & AutoRegister,const TArray<FString> & InRenderPasses,bool bInCaptureFramesInHDR,int32 InHDRCompressionQuality,int32 InCaptureGamut,UMaterialInterface * InPostProcessingMaterial,bool bInDisableScreenPercentage)
```

AST · строки 25–43

```
26 Инициализирует — : FSceneViewExtensionBase(AutoRegister) , RenderPasses(InRenderPasses) , bNeedsCapture(false) , bCaptureFramesInHDR(bInCaptureFramesInHDR) , HDRCompressionQuality(InHDRCompressionQuality) , CaptureGamut(InCaptureGamut) , PostProcessingMaterial(InPostProcessingMaterial) , bDisableScreenPercentage(bInDisableScreenPercentage)
35 Записывает в CVarDumpFrames значение IConsoleManager::Get().FindConsoleVariable(TEXT("r.BufferVisualizationDumpFrames"))
36 Записывает в CVarDumpFramesAsHDR значение IConsoleManager::Get().FindConsoleVariable(TEXT("r.BufferVisualizationDumpFramesAsHDR"))
37 Записывает в CVarHDRCompressionQuality значение IConsoleManager::Get().FindConsoleVariable(TEXT("r.SaveEXR.CompressionQuality"))
39 Записывает в RestoreDumpHDR значение CVarDumpFramesAsHDR->GetInt()
40 Записывает в RestoreHDRCompressionQuality значение CVarHDRCompressionQuality->GetInt()
42 Вызывает Disable()
```

<a id="sym-1476695"></a>

## FFrameCaptureViewExtension::~FFrameCaptureViewExtension

Source/Runtime/MovieSceneCapture/Private/CompositionGraphCaptureProtocol.cpp, строка 45 · function

```
FFrameCaptureViewExtension::~FFrameCaptureViewExtension()
```

Передаёт управление Disable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Disable()
```

<a id="sym-1476696"></a>

## FFrameCaptureViewExtension::IsEnabled

Source/Runtime/MovieSceneCapture/Private/CompositionGraphCaptureProtocol.cpp, строка 50 · function

```
bool FFrameCaptureViewExtension::IsEnabled() const
```

AST · строки 50–53

```
52 Возвращает bNeedsCapture
```

<a id="sym-1476697"></a>

## FFrameCaptureViewExtension::Enable

Source/Runtime/MovieSceneCapture/Private/CompositionGraphCaptureProtocol.cpp, строка 55 · function

```
void FFrameCaptureViewExtension::Enable(FString && InFilename)
```

AST · строки 55–64

```
57 Записывает в OutputFilename значение MoveTemp(InFilename)
59 Записывает в bNeedsCapture значение true
61 Вызывает CVarDumpFrames->Set(1)
62 Вызывает CVarDumpFramesAsHDR->Set(bCaptureFramesInHDR)
63 Вызывает CVarHDRCompressionQuality->Set(HDRCompressionQuality)
```

<a id="sym-1476698"></a>

## FFrameCaptureViewExtension::Disable

Source/Runtime/MovieSceneCapture/Private/CompositionGraphCaptureProtocol.cpp, строка 66 · function

```
void FFrameCaptureViewExtension::Disable(bool bFinalize=false)
```

AST · строки 66–80

```
68 Если (bNeedsCapture || bFinalize)
70   Записывает в bNeedsCapture значение false
71   Если (bFinalize)
73     Записывает в RestoreDumpHDR значение 0
74     Записывает в RestoreHDRCompressionQuality значение 0
76   Вызывает CVarDumpFramesAsHDR->Set(RestoreDumpHDR)
77   Вызывает CVarHDRCompressionQuality->Set(RestoreHDRCompressionQuality)
78   Вызывает CVarDumpFrames->Set(0)
```

<a id="sym-1476699"></a>

## FFrameCaptureViewExtension::SetupView

Source/Runtime/MovieSceneCapture/Private/CompositionGraphCaptureProtocol.cpp, строка 82 · function

```
void FFrameCaptureViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

AST · строки 82–119

```
84 Если (!bNeedsCapture)
86   Завершает вызов без значения
89 Записывает в InView.FinalPostProcessSettings.bBufferVisualizationDumpRequired значение true
90 Вызывает InView.FinalPostProcessSettings.BufferVisualizationOverviewMaterials.Empty()
91 Записывает в InView.FinalPostProcessSettings.BufferVisualizationDumpBaseFilename значение MoveTemp(OutputFilename)
93 Объявляет — struct FIterator { FFinalPostProcessSettings& FinalPostProcessSettings; const TArray<FString>& RenderPasses; FIterator(FFinalPostProcessSettings& InFinalPostProcessSettings, const TArray<FString>& InRenderPasses) : FinalPostProcessSettings(InFinalPostProcessSettings), RenderPasses(InRenderPasses) {} void ProcessValue(const FString& InName, UMaterialInterface* Material, const FText& InText) { if (!RenderPasses.Num() || RenderPasses.Contains(InName) || RenderPasses.Contains(InText.ToString())) { FinalPostProcessSettings.BufferVisualizationOverviewMaterials.Add(Material); } } } Iterator(InView.FinalPostProcessSettings, RenderPasses);
110 Вызывает GetBufferVisualizationData().IterateOverAvailableMaterials(Iterator)
112 Если (PostProcessingMaterial)
114   Объявляет — FWeightedBlendable Blendable(1.f, PostProcessingMaterial);
115   Вызывает PostProcessingMaterial->OverrideBlendableSettings(InView, 1.f)
118 Записывает в bNeedsCapture значение false
```

<a id="sym-1476700"></a>

## FFrameCaptureViewExtension::SetupView::FIterator::FIterator

Source/Runtime/MovieSceneCapture/Private/CompositionGraphCaptureProtocol.cpp, строка 98 · function

```
FFrameCaptureViewExtension::SetupView::FIterator::FIterator(FFinalPostProcessSettings & InFinalPostProcessSettings,const TArray<FString> & InRenderPasses)
```

AST · строки 98–100

```
99 Инициализирует — : FinalPostProcessSettings(InFinalPostProcessSettings), RenderPasses(InRenderPasses)
100 Пустое тело функции.
```

<a id="sym-1476701"></a>

## FFrameCaptureViewExtension::SetupView::FIterator::ProcessValue

Source/Runtime/MovieSceneCapture/Private/CompositionGraphCaptureProtocol.cpp, строка 102 · function

```
void FFrameCaptureViewExtension::SetupView::FIterator::ProcessValue(const FString & InName,UMaterialInterface * Material,const FText & InText)
```

AST · строки 102–108

```
104 Если (!RenderPasses.Num() || RenderPasses.Contains(InName) || RenderPasses.Contains(InText.ToString()))
106   Вызывает FinalPostProcessSettings.BufferVisualizationOverviewMaterials.Add(Material)
```

<a id="sym-1476702"></a>

## FFrameCaptureViewExtension::SetupViewFamily

Source/Runtime/MovieSceneCapture/Private/CompositionGraphCaptureProtocol.cpp, строка 121 · function

```
void FFrameCaptureViewExtension::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 121–128

```
123 Если (bDisableScreenPercentage)
126   Записывает в InViewFamily.EngineShowFlags.ScreenPercentage значение false
```

<a id="sym-1476703"></a>

## FFrameCaptureViewExtension::BeginRenderViewFamily

Source/Runtime/MovieSceneCapture/Private/CompositionGraphCaptureProtocol.cpp, строка 130 · function

```
void FFrameCaptureViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-1476704"></a>

## FFrameCaptureViewExtension::PreRenderViewFamily_RenderThread

Source/Runtime/MovieSceneCapture/Private/CompositionGraphCaptureProtocol.cpp, строка 131 · function

```
void FFrameCaptureViewExtension::PreRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-1476705"></a>

## FFrameCaptureViewExtension::PreRenderView_RenderThread

Source/Runtime/MovieSceneCapture/Private/CompositionGraphCaptureProtocol.cpp, строка 132 · function

```
void FFrameCaptureViewExtension::PreRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-1476706"></a>

## FFrameCaptureViewExtension::IsActiveThisFrame_Internal

Source/Runtime/MovieSceneCapture/Private/CompositionGraphCaptureProtocol.cpp, строка 134 · function

```
bool FFrameCaptureViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext &) const
```

Возвращает результат IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает IsEnabled()
```

<a id="sym-1476707"></a>

## UCompositionGraphCaptureProtocol::SetupImpl

Source/Runtime/MovieSceneCapture/Private/CompositionGraphCaptureProtocol.cpp, строка 158 · function

```
bool UCompositionGraphCaptureProtocol::SetupImpl()
```

AST · строки 158–200

```
160 Записывает в SceneViewport значение InitSettings->SceneViewport
162 Объявляет — FString OverrideRenderPasses;
163 Если (FParse::Value(FCommandLine::Get(), TEXT("-CustomRenderPasses="), OverrideRenderPasses, /*bShouldStopOnSeparator*/ false))
165   Вызывает OverrideRenderPasses.ParseIntoArray(IncludeRenderPasses.Value, TEXT(","), true)
168 Объявляет — int32 OverrideCaptureGamut = (int32)CaptureGamut;
169 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-CaptureGamut="), OverrideCaptureGamut)
170 Вызывает FParse::Value(FCommandLine::Get(), TEXT( "-HDRCompressionQuality=" ), HDRCompressionQuality)
171 Вызывает FParse::Bool(FCommandLine::Get(), TEXT("-CaptureFramesInHDR="), bCaptureFramesInHDR)
172 Вызывает FParse::Bool(FCommandLine::Get(), TEXT("-DisableScreenPercentage="), bDisableScreenPercentage)
174 Объявляет — FString OverridePostProcessingMaterial;
175 Если (FParse::Value(FCommandLine::Get(), TEXT("-PostProcessingMaterial="), OverridePostProcessingMaterial, /*bShouldStopOnSeparator*/ false))
177   Вызывает PostProcessingMaterial.SetPath(OverridePostProcessingMaterial)
179 Записывает в PostProcessingMaterialPtr значение Cast<UMaterialInterface>(PostProcessingMaterial.TryLoad())
180 Записывает в ViewExtension значение FSceneViewExtensions::NewExtension<FFrameCaptureViewExtension>(IncludeRenderPasses.Value, bCaptureFramesInHDR, HDRCompressionQuality, OverrideCaptureGamut, PostProcessingMaterialPtr, bDisableScreenPercentage)
182 Объявляет — EDisplayOutputFormat DisplayOutputFormat = HDRGetDefaultDisplayOutputFormat();
183 Объявляет — EDisplayColorGamut DisplayColorGamut = HDRGetDefaultDisplayColorGamut();
184 Объявляет — bool bHDREnabled = IsHDREnabled() && GRHISupportsHDROutput;
186 Если (CaptureGamut == HCGM_Linear)
188   Записывает в DisplayColorGamut значение EDisplayColorGamut::DCIP3_D65
189   Записывает в DisplayOutputFormat значение EDisplayOutputFormat::HDR_LinearEXR
191 Иначе
193   Записывает в DisplayColorGamut значение (EDisplayColorGamut)CaptureGamut.GetValue()
196 Объявляет — TSharedPtr<SWindow> CustomWindow = InitSettings->SceneViewport->FindWindow();
197 Вызывает HDRAddCustomMetaData(CustomWindow->GetNativeWindow()->GetOSWindowHandle(), DisplayOutputFormat, DisplayColorGamut, bHDREnabled)
199 Возвращает true
```

<a id="sym-1476708"></a>

## UCompositionGraphCaptureProtocol::OnReleaseConfigImpl

Source/Runtime/MovieSceneCapture/Private/CompositionGraphCaptureProtocol.cpp, строка 202 · function

```
void UCompositionGraphCaptureProtocol::OnReleaseConfigImpl(FMovieSceneCaptureSettings & InSettings)
```

AST · строки 202–209

```
205 Записывает в InSettings.OutputFormat значение InSettings.OutputFormat.Replace(TEXT("{material}"), TEXT(""))
208 Записывает в InSettings.OutputFormat значение InSettings.OutputFormat.Replace(TEXT(".{frame}"), TEXT(""))
```

<a id="sym-1476709"></a>

## UCompositionGraphCaptureProtocol::OnLoadConfigImpl

Source/Runtime/MovieSceneCapture/Private/CompositionGraphCaptureProtocol.cpp, строка 211 · function

```
void UCompositionGraphCaptureProtocol::OnLoadConfigImpl(FMovieSceneCaptureSettings & InSettings)
```

AST · строки 211–241

```
214 Объявляет — FString OutputFormat = InSettings.OutputFormat;
217 Объявляет — bool bHasFrameFormat = OutputFormat.Contains(TEXT("{frame}")) || OutputFormat.Contains(TEXT("{shot_frame}"));
218 Если (!bHasFrameFormat)
220   Вызывает OutputFormat.Append(TEXT(".{frame}"))
222   Записывает в InSettings.OutputFormat значение OutputFormat
223   Вызывает UE_LOGF(LogMovieSceneCapture, Display, "Automatically appended .{frame} to the format string as specified format string did not provide a way to differentiate between frames via {frame} or {shot_frame}!")
227 Если (!OutputFormat.Contains(TEXT("{material}")))
229   Объявляет — int32 FramePosition = OutputFormat.Find(TEXT(".{frame}"));
230   Если (FramePosition != INDEX_NONE)
232     Вызывает OutputFormat.InsertAt(FramePosition, TEXT("{material}"))
234   Иначе
236     Вызывает OutputFormat.Append(TEXT("{material}"))
239   Записывает в InSettings.OutputFormat значение OutputFormat
```

<a id="sym-1476710"></a>

## UCompositionGraphCaptureProtocol::FinalizeImpl

Source/Runtime/MovieSceneCapture/Private/CompositionGraphCaptureProtocol.cpp, строка 243 · function

```
void UCompositionGraphCaptureProtocol::FinalizeImpl()
```

AST · строки 243–249

```
245 Объявляет — TSharedPtr<SWindow> CustomWindow = InitSettings->SceneViewport->FindWindow();
246 Вызывает HDRRemoveCustomMetaData(CustomWindow->GetNativeWindow()->GetOSWindowHandle())
248 Вызывает ViewExtension->Disable(true)
```

<a id="sym-1476711"></a>

## UCompositionGraphCaptureProtocol::CaptureFrameImpl

Source/Runtime/MovieSceneCapture/Private/CompositionGraphCaptureProtocol.cpp, строка 251 · function

```
void UCompositionGraphCaptureProtocol::CaptureFrameImpl(const FFrameMetrics & FrameMetrics)
```

AST · строки 251–254

```
253 Вызывает ViewExtension->Enable(GenerateFilenameImpl(FrameMetrics, TEXT("")))
```

<a id="sym-1476712"></a>

## UCompositionGraphCaptureProtocol::HasFinishedProcessingImpl

Source/Runtime/MovieSceneCapture/Private/CompositionGraphCaptureProtocol.cpp, строка 256 · function

```
bool UCompositionGraphCaptureProtocol::HasFinishedProcessingImpl() const
```

AST · строки 256–259

```
258 Возвращает !ViewExtension->IsEnabled()
```

<a id="sym-1476713"></a>

## UCompositionGraphCaptureProtocol::TickImpl

Source/Runtime/MovieSceneCapture/Private/CompositionGraphCaptureProtocol.cpp, строка 261 · function

```
void UCompositionGraphCaptureProtocol::TickImpl()
```

AST · строки 261–268

```
264 Если (ViewExtension.IsValid() && !ViewExtension->IsEnabled())
266   Вызывает ViewExtension->Disable()
```

<a id="sym-1476714"></a>

## FViewportSurfaceReader::FViewportSurfaceReader

Source/Runtime/MovieSceneCapture/Private/FrameGrabber.cpp, строка 31 · function

```
FViewportSurfaceReader::FViewportSurfaceReader(EPixelFormat InPixelFormat,FIntPoint InBufferSize)
```

AST · строки 31–39

```
33 Записывает в AvailableEvent значение nullptr
34 Записывает в ReadbackTexture значение nullptr
35 Записывает в PixelFormat значение InPixelFormat
36 Записывает в bQueuedForCapture значение false
38 Вызывает Resize(InBufferSize.X, InBufferSize.Y)
```

<a id="sym-1476715"></a>

## FViewportSurfaceReader::~FViewportSurfaceReader

Source/Runtime/MovieSceneCapture/Private/FrameGrabber.cpp, строка 41 · function

```
FViewportSurfaceReader::~FViewportSurfaceReader()
```

AST · строки 41–46

```
43 Вызывает BlockUntilAvailable()
45 Вызывает ReadbackTexture.SafeRelease()
```

<a id="sym-1476716"></a>

## FViewportSurfaceReader::Initialize

Source/Runtime/MovieSceneCapture/Private/FrameGrabber.cpp, строка 48 · function

```
void FViewportSurfaceReader::Initialize()
```

AST · строки 48–52

```
50 Вызывает check(!AvailableEvent)
51 Записывает в AvailableEvent значение FPlatformProcess::GetSynchEventFromPool()
```

<a id="sym-1476717"></a>

## FViewportSurfaceReader::Resize

Source/Runtime/MovieSceneCapture/Private/FrameGrabber.cpp, строка 54 · function

```
void FViewportSurfaceReader::Resize(uint32 Width,uint32 Height)
```

AST · строки 54–68

```
56 Вызывает ReadbackTexture.SafeRelease()
58 Объявляет — FViewportSurfaceReader* This = this;
59 Вызывает ENQUEUE_RENDER_COMMAND(CreateCaptureFrameTexture)( [Width, Height, This](FRHICommandListImmediate& RHICmdList) { const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FViewportSurfaceReader_ReadbackTexture"), Width, Height, This->PixelFormat) .SetFlags(ETextureCreateFlags::CPUReadback); This->ReadbackTexture = RHICmdList.CreateTexture(Desc); })
```

<a id="sym-1476718"></a>

## FViewportSurfaceReader::Resize::__anon890f19e40102

Source/Runtime/MovieSceneCapture/Private/FrameGrabber.cpp, строка 61 · function

```
FViewportSurfaceReader::Resize::__anon890f19e40102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 61–67

```
60 Захват лямбды — [Width, Height, This]
62 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FViewportSurfaceReader_ReadbackTexture"), Width, Height, This->PixelFormat) .SetFlags(ETextureCreateFlags::CPUReadback);
66 Записывает в This->ReadbackTexture значение RHICmdList.CreateTexture(Desc)
```

<a id="sym-1476719"></a>

## FViewportSurfaceReader::BlockUntilAvailable

Source/Runtime/MovieSceneCapture/Private/FrameGrabber.cpp, строка 70 · function

```
void FViewportSurfaceReader::BlockUntilAvailable()
```

AST · строки 70–79

```
72 Если (AvailableEvent)
74   Вызывает AvailableEvent->Wait(~0)
76   Вызывает FPlatformProcess::ReturnSynchEventToPool(AvailableEvent)
77   Записывает в AvailableEvent значение nullptr
```

<a id="sym-1476720"></a>

## FViewportSurfaceReader::Reset

Source/Runtime/MovieSceneCapture/Private/FrameGrabber.cpp, строка 81 · function

```
void FViewportSurfaceReader::Reset()
```

AST · строки 81–89

```
83 Если (AvailableEvent)
85   Вызывает AvailableEvent->Trigger()
87 Вызывает BlockUntilAvailable()
88 Записывает в bQueuedForCapture значение false
```

<a id="sym-1476721"></a>

## FViewportSurfaceReader::ResolveRenderTarget

Source/Runtime/MovieSceneCapture/Private/FrameGrabber.cpp, строка 91 · function

```
void FViewportSurfaceReader::ResolveRenderTarget(FViewportSurfaceReader * RenderToReadback,const FTextureRHIRef & SourceBackBuffer,TFunction<void (FColor *,int32,int32)> Callback)
```

AST · строки 91–190

```
93 Объявляет — static const FName RendererModuleName( "Renderer" );
95 Объявляет — uint32 MemoryGuard1 = 0xaffec7ed;
98 Объявляет — IRendererModule* RendererModule = &FModuleManager::GetModuleChecked<IRendererModule>(RendererModuleName);
100 Объявляет — uint32 MemoryGuard2 = 0xaffec7ed;
101 Объявляет — IRendererModule* RendererModuleDebug = RendererModule;
103 Записывает в bQueuedForCapture значение true
106 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
108 Объявляет — const FIntPoint TargetSize(ReadbackTexture->GetSizeX(), ReadbackTexture->GetSizeY());
110 Объявляет — FPooledRenderTargetDesc OutputDesc = FPooledRenderTargetDesc::Create2DDesc( TargetSize, ReadbackTexture->GetFormat(), FClearValueBinding::None, TexCreate_None, TexCreate_RenderTargetable, false);
118 Объявляет — TRefCountPtr<IPooledRenderTarget> ResampleTexturePooledRenderTarget;
119 Вызывает GRenderTargetPool.FindFreeElement(RHICmdList, OutputDesc, ResampleTexturePooledRenderTarget, TEXT("ResampleTexture"))
120 Вызывает check(ResampleTexturePooledRenderTarget)
122 Объявляет — FRHITexture* DestRenderTarget = ResampleTexturePooledRenderTarget->GetRHI();
124 Объявляет — FRHIRenderPassInfo RPInfo(DestRenderTarget, ERenderTargetActions::Load_Store);
125 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("FrameGrabberResolveRenderTarget"))
127 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, TargetSize.X, TargetSize.Y, 1.0f)
129 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
130 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
131 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
132 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
133 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
135 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = GMaxRHIFeatureLevel;
137 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(FeatureLevel);
138 Объявляет — TShaderMapRef<FScreenVS> VertexShader(ShaderMap);
139 Объявляет — TShaderMapRef<FScreenPS> PixelShader(ShaderMap);
141 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
142 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
143 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
144 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
146 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
148 Объявляет — const bool bIsSourceBackBufferSameAsWindowSize = SourceBackBuffer->GetSizeX() == WindowSize.X && SourceBackBuffer->GetSizeY() == WindowSize.Y;
149 Объявляет — const bool bIsSourceBackBufferSameAsTargetSize = TargetSize.X == SourceBackBuffer->GetSizeX() && TargetSize.Y == SourceBackBuffer->GetSizeY();
151 Объявляет — FRHISamplerState* SamplerState = (bIsSourceBackBufferSameAsWindowSize || bIsSourceBackBufferSameAsTargetSize) ? TStaticSamplerState<SF_Point>::GetRHI() : TStaticSamplerState<SF_Bilinear>::GetRHI();
153 Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, SamplerState, SourceBackBuffer)
155 Объявляет — float U = float(CaptureRect.Min.X) / float(SourceBackBuffer->GetSizeX());
156 Объявляет — float V = float(CaptureRect.Min.Y) / float(SourceBackBuffer->GetSizeY());
157 Объявляет — float SizeU = float(CaptureRect.Max.X) / float(SourceBackBuffer->GetSizeX()) - U;
158 Объявляет — float SizeV = float(CaptureRect.Max.Y) / float(SourceBackBuffer->GetSizeY()) - V;
160 Вызывает RendererModule->DrawRectangle( RHICmdList, 0, 0, // Dest X, Y TargetSize.X, // Dest Width TargetSize.Y, // Dest Height U, V, // Source U, V SizeU, SizeV, // Source USize, VSize CaptureRect.Max - CaptureRect.Min, // Target buffer size FIntPoint(1, 1), // Source texture size VertexShader, EDRF_Default)
172 Вызывает RHICmdList.EndRenderPass()
173 Объявляет — FGPUFenceRHIRef GPUFence = RHICreateGPUFence(TEXT("FrameGrabberReadbackFence"));
174 Вызывает TransitionAndCopyTexture(RHICmdList, DestRenderTarget, ReadbackTexture, {})
175 Вызывает RHICmdList.WriteGPUFence(GPUFence)
177 Если (RenderToReadback)
179   Объявляет — void* ColorDataBuffer = nullptr;
181   Объявляет — int32 Width = 0, Height = 0;
182   Вызывает RHICmdList.MapStagingSurface(RenderToReadback->ReadbackTexture, GPUFence.GetReference(), ColorDataBuffer, Width, Height)
184   Вызывает Callback((FColor*)ColorDataBuffer, Width, Height)
186   Вызывает RHICmdList.UnmapStagingSurface(RenderToReadback->ReadbackTexture)
187   Вызывает RenderToReadback->AvailableEvent->Trigger()
189 Операция — ;
```

<a id="sym-1476722"></a>

## FFrameGrabber::FFrameGrabber

Source/Runtime/MovieSceneCapture/Private/FrameGrabber.cpp, строка 192 · function

```
FFrameGrabber::FFrameGrabber(TSharedRef<FSceneViewport> Viewport,FIntPoint DesiredBufferSize,EPixelFormat InPixelFormat,uint32 NumSurfaces)
```

AST · строки 192–254

```
194 Записывает в State значение EFrameGrabberState::Inactive
196 Записывает в TargetSize значение DesiredBufferSize
198 Записывает в CurrentFrameIndex значение 0
199 Записывает в TargetWindowPtr значение nullptr
201 Вызывает check(NumSurfaces != 0)
203 Объявляет — FIntRect CaptureRect(0,0,Viewport->GetSize().X, Viewport->GetSize().Y);
204 Объявляет — FIntPoint WindowSize(0, 0);
207 Объявляет — TSharedPtr<SViewport> ViewportWidget = Viewport->GetViewportWidget().Pin();
208 Если (ViewportWidget.IsValid())
210   Объявляет — TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(ViewportWidget.ToSharedRef());
211   Если (Window.IsValid())
213     Записывает в TargetWindowPtr значение Window.Get()
214     Объявляет — FGeometry InnerWindowGeometry = Window->GetWindowGeometryInWindow();
217     Объявляет — FArrangedChildren JustWindow(EVisibility::Visible);
218     Вызывает JustWindow.AddWidget(FArrangedWidget(Window.ToSharedRef(), InnerWindowGeometry))
220     Объявляет — FWidgetPath WidgetPath(Window.ToSharedRef(), JustWindow);
221     Если (WidgetPath.ExtendPathTo(FWidgetMatcher(ViewportWidget.ToSharedRef()), EVisibility::Visible))
223       Объявляет — FArrangedWidget ArrangedWidget = WidgetPath.FindArrangedWidget(ViewportWidget.ToSharedRef()).Get(FArrangedWidget::GetNullWidget());
225       Объявляет — FVector2D Position = ArrangedWidget.Geometry.GetAbsolutePosition();
226       Объявляет — FVector2D Size = ArrangedWidget.Geometry.GetAbsoluteSize();
228       Записывает в CaptureRect значение FIntRect( Position.X, Position.Y, Position.X + Size.X, Position.Y + Size.Y)
234       Объявляет — FVector2D AbsoluteSize = InnerWindowGeometry.GetAbsoluteSize();
235       Записывает в WindowSize значение FIntPoint(AbsoluteSize.X, AbsoluteSize.Y)
242 Вызывает Surfaces.Reserve(NumSurfaces)
243 Цикл — for (uint32 Index = 0; Index < NumSurfaces; ++Index)
245   Вызывает Surfaces.Emplace(InPixelFormat, DesiredBufferSize)
246   Вызывает Surfaces.Last().Surface.SetCaptureRect(CaptureRect)
247   Вызывает Surfaces.Last().Surface.SetWindowSize(WindowSize)
250 Записывает в FrameGrabLatency значение GFrameGrabberFrameLatency
253 Вызывает FlushRenderingCommands()
```

<a id="sym-1476723"></a>

## FFrameGrabber::~FFrameGrabber

Source/Runtime/MovieSceneCapture/Private/FrameGrabber.cpp, строка 256 · function

```
FFrameGrabber::~FFrameGrabber()
```

AST · строки 256–267

```
258 Если (OnBackBufferReadyToPresent.IsValid() && FSlateApplication::IsInitialized())
260   Вызывает FSlateApplication::Get().GetRenderer()->OnBackBufferReadyToPresent().Remove(OnBackBufferReadyToPresent)
263 Если (OutstandingFrameCount.GetValue() > 0)
265   Вызывает FlushRenderingCommands()
```

<a id="sym-1476724"></a>

## FFrameGrabber::StartCapturingFrames

Source/Runtime/MovieSceneCapture/Private/FrameGrabber.cpp, строка 269 · function

```
void FFrameGrabber::StartCapturingFrames()
```

AST · строки 269–279

```
271 Если (!ensure(State == EFrameGrabberState::Inactive))
273   Завершает вызов без значения
276 Записывает в State значение EFrameGrabberState::Active
278 Записывает в OnBackBufferReadyToPresent значение FSlateApplication::Get().GetRenderer()->OnBackBufferReadyToPresent().AddRaw(this, &FFrameGrabber::OnBackBufferReadyToPresentCallback)
```

<a id="sym-1476725"></a>

## FFrameGrabber::IsCapturingFrames

Source/Runtime/MovieSceneCapture/Private/FrameGrabber.cpp, строка 281 · function

```
bool FFrameGrabber::IsCapturingFrames() const
```

Результат определяет оператор == для левого операнда State и правого операнда EFrameGrabberState::Active.

AST · строки 281–284

```
283 Возвращает State == EFrameGrabberState::Active
```

<a id="sym-1476726"></a>

## FFrameGrabber::CaptureThisFrame

Source/Runtime/MovieSceneCapture/Private/FrameGrabber.cpp, строка 286 · function

```
void FFrameGrabber::CaptureThisFrame(FFramePayloadPtr Payload)
```

AST · строки 286–301

```
288 Если (!ensure(State == EFrameGrabberState::Active))
290   Завершает вызов без значения
293 Вызывает OutstandingFrameCount.Increment()
295 Вызывает ENQUEUE_RENDER_COMMAND(FrameGrabber_AppendFramePayload)( [this, Payload](FRHICommandListImmediate& RHICmdList) { this->RenderThread_PendingFramePayloads.Add(Payload); } )
```

<a id="sym-1476727"></a>

## FFrameGrabber::CaptureThisFrame::__anon890f19e40202

Source/Runtime/MovieSceneCapture/Private/FrameGrabber.cpp, строка 297 · function

```
FFrameGrabber::CaptureThisFrame::__anon890f19e40202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — [this, Payload]
298 Вызывает this->RenderThread_PendingFramePayloads.Add(Payload)
```

<a id="sym-1476728"></a>

## FFrameGrabber::StopCapturingFrames

Source/Runtime/MovieSceneCapture/Private/FrameGrabber.cpp, строка 303 · function

```
void FFrameGrabber::StopCapturingFrames()
```

AST · строки 303–311

```
305 Если (!ensure(State == EFrameGrabberState::Active))
307   Завершает вызов без значения
310 Записывает в State значение EFrameGrabberState::PendingShutdown
```

<a id="sym-1476729"></a>

## FFrameGrabber::Shutdown

Source/Runtime/MovieSceneCapture/Private/FrameGrabber.cpp, строка 313 · function

```
void FFrameGrabber::Shutdown()
```

AST · строки 313–327

```
315 Записывает в State значение EFrameGrabberState::Inactive
317 Перебор — for (FResolveSurface& Surface : Surfaces)
319   Вызывает Surface.Surface.BlockUntilAvailable()
322 Если (FSlateApplication::IsInitialized())
324   Вызывает FSlateApplication::Get().GetRenderer()->OnBackBufferReadyToPresent().Remove(OnBackBufferReadyToPresent)
326 Записывает в OnBackBufferReadyToPresent значение FDelegateHandle()
```

<a id="sym-1476730"></a>

## FFrameGrabber::HasOutstandingFrames

Source/Runtime/MovieSceneCapture/Private/FrameGrabber.cpp, строка 329 · function

```
bool FFrameGrabber::HasOutstandingFrames() const
```

AST · строки 329–335

```
331 Объявляет — FScopeLock Lock(&CapturedFramesMutex);
334 Возвращает OutstandingFrameCount.GetValue() || CapturedFrames.Num()
```

<a id="sym-1476731"></a>

## FFrameGrabber::GetCapturedFrames

Source/Runtime/MovieSceneCapture/Private/FrameGrabber.cpp, строка 337 · function

```
TArray<FCapturedFrameData> FFrameGrabber::GetCapturedFrames()
```

AST · строки 337–360

```
339 Объявляет — TArray<FCapturedFrameData> ReturnFrames;
341 Объявляет — bool bShouldStop = false;
343 Объявляет — FScopeLock Lock(&CapturedFramesMutex);
344 Вызывает Swap(ReturnFrames, CapturedFrames)
345 Вызывает CapturedFrames.Reset()
348 Если (State == EFrameGrabberState::PendingShutdown)
350   Записывает в bShouldStop значение OutstandingFrameCount.GetValue() == 0
354 Если (bShouldStop)
356   Вызывает Shutdown()
359 Возвращает ReturnFrames
```

<a id="sym-1476732"></a>

## FFrameGrabber::OnBackBufferReadyToPresentCallback

Source/Runtime/MovieSceneCapture/Private/FrameGrabber.cpp, строка 362 · function

```
void FFrameGrabber::OnBackBufferReadyToPresentCallback(SWindow & SlateWindow,ISlateViewportProvider & ViewportProvider)
```

AST · строки 362–420

```
365 Если (&SlateWindow != TargetWindowPtr)
367   Завершает вызов без значения
370 Вызывает ensure(IsInRenderingThread())
372 Объявляет — FFramePayloadPtr Payload;
375 Если (!RenderThread_PendingFramePayloads.Num())
378   Завершает вызов без значения
381 Записывает в Payload значение RenderThread_PendingFramePayloads[0]
382 Вызывает RenderThread_PendingFramePayloads.RemoveAt(0, EAllowShrinking::No)
385 Если (FrameGrabLatency != GFrameGrabberFrameLatency)
387   Вызывает FlushRenderingCommands()
388   Перебор — for (FResolveSurface& Surface : Surfaces)
390     Вызывает Surface.Surface.Reset()
391     Записывает в CurrentFrameIndex значение 0
393   Записывает в FrameGrabLatency значение GFrameGrabberFrameLatency
396 Объявляет — const int32 PrevCaptureIndexOffset = FMath::Clamp(FrameGrabLatency, 0, Surfaces.Num() - 1);
397 Объявляет — const int32 ThisCaptureIndex = CurrentFrameIndex;
398 Объявляет — const int32 PrevCaptureIndex = (CurrentFrameIndex - PrevCaptureIndexOffset) < 0 ? Surfaces.Num() - (PrevCaptureIndexOffset - CurrentFrameIndex) : (CurrentFrameIndex - PrevCaptureIndexOffset);
400 Объявляет — FResolveSurface* NextFrameTarget = &Surfaces[ThisCaptureIndex];
401 Вызывает NextFrameTarget->Surface.BlockUntilAvailable()
403 Вызывает NextFrameTarget->Surface.Initialize()
404 Записывает в NextFrameTarget->Payload значение Payload
406 Объявляет — FViewportSurfaceReader* PrevFrameTarget = &Surfaces[PrevCaptureIndex].Surface;
409 Если (!PrevFrameTarget->WasEverQueued() && (PrevCaptureIndexOffset > 0))
411   Записывает в PrevFrameTarget значение nullptr
414 Вызывает Surfaces[ThisCaptureIndex].Surface.ResolveRenderTarget(PrevFrameTarget, ViewportProvider.GetBackBufferResource(), [this, ThisCaptureIndex](FColor* ColorBuffer, int32 Width, int32 Height) { // Handle the frame OnFrameReady(ThisCaptureIndex, ColorBuffer, Width, Height); })
419 Записывает в CurrentFrameIndex значение (CurrentFrameIndex+1) % Surfaces.Num()
```

<a id="sym-1476733"></a>

## FFrameGrabber::OnBackBufferReadyToPresentCallback::__anon890f19e40302

Source/Runtime/MovieSceneCapture/Private/FrameGrabber.cpp, строка 414 · function

```
FFrameGrabber::OnBackBufferReadyToPresentCallback::__anon890f19e40302(FColor* ColorBuffer, int32 Width, int32 Height)
```

Лямбда AST · строки 414–417

```
414 Захват лямбды — [this, ThisCaptureIndex]
416 Вызывает OnFrameReady(ThisCaptureIndex, ColorBuffer, Width, Height)
```

<a id="sym-1476734"></a>

## FFrameGrabber::OnFrameReady

Source/Runtime/MovieSceneCapture/Private/FrameGrabber.cpp, строка 422 · function

```
void FFrameGrabber::OnFrameReady(int32 BufferIndex,FColor * ColorBuffer,int32 Width,int32 Height)
```

AST · строки 422–460

```
424 Если (!ensure(ColorBuffer))
426   Вызывает OutstandingFrameCount.Decrement()
427   Завершает вызов без значения
430 Объявляет — const FResolveSurface& Surface = Surfaces[BufferIndex];
432 Объявляет — bool bExecuteDefaultGrabber = true;
433 Если (Surface.Payload.IsValid())
435   Записывает в bExecuteDefaultGrabber значение Surface.Payload->OnFrameReady_RenderThread(ColorBuffer, FIntPoint(Width, Height), TargetSize)
438 Если (bExecuteDefaultGrabber)
440   Объявляет — FCapturedFrameData ResolvedFrameData(TargetSize, Surface.Payload);
442   Вызывает ResolvedFrameData.ColorBuffer.InsertUninitialized(0, TargetSize.X * TargetSize.Y)
443   Объявляет — FColor* Dest = &ResolvedFrameData.ColorBuffer[0];
445   Объявляет — const int32 MaxWidth = FMath::Min(TargetSize.X, Width);
446   Цикл — for (int32 Row = 0; Row < FMath::Min(Height, TargetSize.Y); ++Row)
448     Вызывает FMemory::Memcpy(Dest, ColorBuffer, sizeof(FColor)*MaxWidth)
449     Обновляет ColorBuffer операцией += с Width
450     Обновляет Dest операцией += с MaxWidth
454   Объявляет — FScopeLock Lock(&CapturedFramesMutex);
455   Вызывает CapturedFrames.Add(MoveTemp(ResolvedFrameData))
459 Вызывает OutstandingFrameCount.Decrement()
```

<a id="sym-1476735"></a>

## UFrameGrabberProtocol::HasFinishedProcessingImpl

Source/Runtime/MovieSceneCapture/Private/FrameGrabberProtocol.cpp, строка 8 · function

```
bool UFrameGrabberProtocol::HasFinishedProcessingImpl() const
```

AST · строки 8–11

```
10 Возвращает FrameGrabber.IsValid() && !FrameGrabber->HasOutstandingFrames()
```

<a id="sym-1476736"></a>

## UFrameGrabberProtocol::SetupImpl

Source/Runtime/MovieSceneCapture/Private/FrameGrabberProtocol.cpp, строка 13 · function

```
bool UFrameGrabberProtocol::SetupImpl()
```

AST · строки 13–19

```
16 Вызывает FrameGrabber.Reset(new FFrameGrabber(InitSettings->SceneViewport.ToSharedRef(), InitSettings->DesiredSize, DesiredPixelFormat, RingBufferSize))
17 Вызывает FrameGrabber->StartCapturingFrames()
18 Возвращает true
```

<a id="sym-1476737"></a>

## UFrameGrabberProtocol::BeginFinalizeImpl

Source/Runtime/MovieSceneCapture/Private/FrameGrabberProtocol.cpp, строка 21 · function

```
void UFrameGrabberProtocol::BeginFinalizeImpl()
```

Передаёт управление FrameGrabber->StopCapturingFrames без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает FrameGrabber->StopCapturingFrames()
```

<a id="sym-1476738"></a>

## UFrameGrabberProtocol::CaptureFrameImpl

Source/Runtime/MovieSceneCapture/Private/FrameGrabberProtocol.cpp, строка 26 · function

```
void UFrameGrabberProtocol::CaptureFrameImpl(const FFrameMetrics & FrameMetrics)
```

AST · строки 26–32

```
28 Если (FrameGrabber.IsValid())
30   Вызывает FrameGrabber->CaptureThisFrame(GetFramePayload(FrameMetrics))
```

<a id="sym-1476739"></a>

## UFrameGrabberProtocol::TickImpl

Source/Runtime/MovieSceneCapture/Private/FrameGrabberProtocol.cpp, строка 34 · function

```
void UFrameGrabberProtocol::TickImpl()
```

AST · строки 34–45

```
36 Если (FrameGrabber.IsValid())
38   Объявляет — TArray<FCapturedFrameData> CapturedFrames = FrameGrabber->GetCapturedFrames();
40   Перебор — for (FCapturedFrameData& Frame : CapturedFrames)
42     Вызывает ProcessFrame(MoveTemp(Frame))
```

<a id="sym-1476740"></a>

## UFrameGrabberProtocol::FinalizeImpl

Source/Runtime/MovieSceneCapture/Private/FrameGrabberProtocol.cpp, строка 47 · function

```
void UFrameGrabberProtocol::FinalizeImpl()
```

AST · строки 47–54

```
49 Если (FrameGrabber.IsValid())
51   Вызывает FrameGrabber->Shutdown()
52   Вызывает FrameGrabber.Reset()
```

<a id="sym-1476741"></a>

## UImageSequenceProtocol::UImageSequenceProtocol

Source/Runtime/MovieSceneCapture/Private/ImageSequenceProtocol.cpp, строка 29 · function

```
UImageSequenceProtocol::UImageSequenceProtocol(const FObjectInitializer & ObjInit)
```

AST · строки 29–34

```
30 Инициализирует — : Super(ObjInit)
32 Записывает в Format значение EImageFormat::BMP
33 Записывает в ImageWriteQueue значение nullptr
```

<a id="sym-1476742"></a>

## UImageSequenceProtocol::OnLoadConfigImpl

Source/Runtime/MovieSceneCapture/Private/ImageSequenceProtocol.cpp, строка 36 · function

```
void UImageSequenceProtocol::OnLoadConfigImpl(FMovieSceneCaptureSettings & InSettings)
```

AST · строки 36–52

```
39 Объявляет — FString OutputFormat = InSettings.OutputFormat;
42 Объявляет — bool bHasFrameFormat = OutputFormat.Contains(TEXT("{frame}")) || OutputFormat.Contains(TEXT("{shot_frame}"));
43 Если (!bHasFrameFormat)
45   Вызывает OutputFormat.Append(TEXT(".{frame}"))
46   Записывает в InSettings.OutputFormat значение OutputFormat
48   Вызывает UE_LOGF(LogMovieSceneCapture, Display, "Automatically appended .{frame} to the format string as specified format string did not provide a way to differentiate between frames via {frame} or {shot_frame}!")
51 Вызывает Super::OnLoadConfigImpl(InSettings)
```

<a id="sym-1476743"></a>

## UImageSequenceProtocol::OnReleaseConfigImpl

Source/Runtime/MovieSceneCapture/Private/ImageSequenceProtocol.cpp, строка 54 · function

```
void UImageSequenceProtocol::OnReleaseConfigImpl(FMovieSceneCaptureSettings & InSettings)
```

AST · строки 54–60

```
57 Записывает в InSettings.OutputFormat значение InSettings.OutputFormat.Replace(TEXT(".{frame}"), TEXT(""))
59 Вызывает Super::OnReleaseConfigImpl(InSettings)
```

<a id="sym-1476744"></a>

## UImageSequenceProtocol::SetupImpl

Source/Runtime/MovieSceneCapture/Private/ImageSequenceProtocol.cpp, строка 62 · function

```
bool UImageSequenceProtocol::SetupImpl()
```

AST · строки 62–68

```
64 Записывает в ImageWriteQueue значение &FModuleManager::Get().LoadModuleChecked<IImageWriteQueueModule>("ImageWriteQueue").GetWriteQueue()
65 Записывает в FinalizeFence значение TFuture<void>()
67 Возвращает Super::SetupImpl()
```

<a id="sym-1476745"></a>

## UImageSequenceProtocol::HasFinishedProcessingImpl

Source/Runtime/MovieSceneCapture/Private/ImageSequenceProtocol.cpp, строка 70 · function

```
bool UImageSequenceProtocol::HasFinishedProcessingImpl() const
```

AST · строки 70–73

```
72 Возвращает Super::HasFinishedProcessingImpl() && (!FinalizeFence.IsValid() || FinalizeFence.WaitFor(0))
```

<a id="sym-1476746"></a>

## UImageSequenceProtocol::BeginFinalizeImpl

Source/Runtime/MovieSceneCapture/Private/ImageSequenceProtocol.cpp, строка 75 · function

```
void UImageSequenceProtocol::BeginFinalizeImpl()
```

AST · строки 75–78

```
77 Записывает в FinalizeFence значение ImageWriteQueue->CreateFence()
```

<a id="sym-1476747"></a>

## UImageSequenceProtocol::FinalizeImpl

Source/Runtime/MovieSceneCapture/Private/ImageSequenceProtocol.cpp, строка 80 · function

```
void UImageSequenceProtocol::FinalizeImpl()
```

AST · строки 80–98

```
82 Если (FinalizeFence.IsValid())
84   Объявляет — double StartTime = FPlatformTime::Seconds();
86   Объявляет — FScopedSlowTask SlowTask(0, NSLOCTEXT("ImageSequenceProtocol", "Finalizing", "Finalizing write operations..."));
87   Вызывает SlowTask.MakeDialogDelayed(.1f, true, true)
89   Объявляет — FTimespan HalfSecond = FTimespan::FromSeconds(0.5);
90   Цикл с условием — while ( !GWarn->ReceivedUserCancel() && !FinalizeFence.WaitFor(HalfSecond) )
93     Вызывает SlowTask.EnterProgressFrame(0)
97 Вызывает Super::FinalizeImpl()
```

<a id="sym-1476748"></a>

## UImageSequenceProtocol::GetFramePayload

Source/Runtime/MovieSceneCapture/Private/ImageSequenceProtocol.cpp, строка 100 · function

```
FFramePayloadPtr UImageSequenceProtocol::GetFramePayload(const FFrameMetrics & FrameMetrics)
```

AST · строки 100–121

```
102 Объявляет — TSharedRef<FImageFrameData, ESPMode::ThreadSafe> FrameData = MakeShareable(new FImageFrameData);
104 Объявляет — const TCHAR* Extension = TEXT("");
105 Выбор ветви — switch(Format)
107   Ветка EImageFormat::BMP
107     Записывает в Extension значение TEXT(".bmp")
107     Выходит из ближайшего цикла или switch — break;
108   Ветка EImageFormat::PNG
108     Записывает в Extension значение TEXT(".png")
108     Выходит из ближайшего цикла или switch — break;
109   Ветка EImageFormat::JPEG
109     Записывает в Extension значение TEXT(".jpg")
109     Выходит из ближайшего цикла или switch — break;
110   Ветка EImageFormat::EXR
110     Записывает в Extension значение TEXT(".exr")
110     Выходит из ближайшего цикла или switch — break;
113 Записывает в FrameData->Filename значение GenerateFilenameImpl(FrameMetrics, Extension)
114 Вызывает EnsureFileWritableImpl(FrameData->Filename)
118 Записывает в FrameData->Filename значение FString::Format(*FrameData->Filename, StringFormatMap)
120 Возвращает FrameData
```

<a id="sym-1476749"></a>

## UImageSequenceProtocol::ProcessFrame

Source/Runtime/MovieSceneCapture/Private/ImageSequenceProtocol.cpp, строка 123 · function

```
void UImageSequenceProtocol::ProcessFrame(FCapturedFrameData Frame)
```

AST · строки 123–155

```
125 Вызывает check(Frame.ColorBuffer.Num() >= Frame.BufferSize.X * Frame.BufferSize.Y)
127 Объявляет — TUniquePtr<FImageWriteTask> ImageTask = MakeUnique<FImageWriteTask>();
130 Записывает в ImageTask->PixelData значение MakeUnique<TImagePixelData<FColor>>(Frame.BufferSize, TArray64<FColor>(MoveTemp(Frame.ColorBuffer)))
131 Если (Format == EImageFormat::PNG)
134   Вызывает ImageTask->AddPreProcessorToSetAlphaOpaque()
137 Выбор ветви — switch (Format)
139   Ветка EImageFormat::EXR
140   Ветка EImageFormat::PNG
141   Ветка EImageFormat::BMP
142   Ветка EImageFormat::JPEG
143     Записывает в ImageTask->Format значение Format
144     Выходит из ближайшего цикла или switch — break;
146   Ветка default
147     Вызывает check(false)
148     Выходит из ближайшего цикла или switch — break;
151 Записывает в ImageTask->CompressionQuality значение GetCompressionQuality()
152 Записывает в ImageTask->Filename значение Frame.GetPayload<FImageFrameData>()->Filename
154 Вызывает ImageWriteQueue->Enqueue(MoveTemp(ImageTask))
```

<a id="sym-1476750"></a>

## UImageSequenceProtocol::AddFormatMappingsImpl

Source/Runtime/MovieSceneCapture/Private/ImageSequenceProtocol.cpp, строка 157 · function

```
void UImageSequenceProtocol::AddFormatMappingsImpl(TMap<FString,FStringFormatArg> & FormatMappings) const
```

AST · строки 157–160

```
159 Вызывает FormatMappings.Add(TEXT("quality"), TEXT(""))
```

<a id="sym-1476751"></a>

## UCompressedImageSequenceProtocol::SetupImpl

Source/Runtime/MovieSceneCapture/Private/ImageSequenceProtocol.cpp, строка 162 · function

```
bool UCompressedImageSequenceProtocol::SetupImpl()
```

AST · строки 162–168

```
164 Вызывает FParse::Value( FCommandLine::Get(), TEXT( "-MovieQuality=" ), CompressionQuality )
165 Записывает в CompressionQuality значение FMath::Clamp<int32>(CompressionQuality, 1, 100)
167 Возвращает Super::SetupImpl()
```

<a id="sym-1476752"></a>

## UCompressedImageSequenceProtocol::AddFormatMappingsImpl

Source/Runtime/MovieSceneCapture/Private/ImageSequenceProtocol.cpp, строка 170 · function

```
void UCompressedImageSequenceProtocol::AddFormatMappingsImpl(TMap<FString,FStringFormatArg> & FormatMappings) const
```

AST · строки 170–173

```
172 Вызывает FormatMappings.Add(TEXT("quality"), CompressionQuality)
```

<a id="sym-1476753"></a>

## UImageSequenceProtocol_EXR::UImageSequenceProtocol_EXR

Source/Runtime/MovieSceneCapture/Private/ImageSequenceProtocol.cpp, строка 175 · function

```
UImageSequenceProtocol_EXR::UImageSequenceProtocol_EXR(const FObjectInitializer & ObjInit)
```

AST · строки 175–181

```
176 Инициализирует — : Super(ObjInit)
178 Записывает в Format значение EImageFormat::EXR
179 Записывает в bCompressed значение false
180 Записывает в CaptureGamut значение HCGM_Rec709
```

<a id="sym-1476754"></a>

## UImageSequenceProtocol_EXR::SetupImpl

Source/Runtime/MovieSceneCapture/Private/ImageSequenceProtocol.cpp, строка 183 · function

```
bool UImageSequenceProtocol_EXR::SetupImpl()
```

AST с фрагментами · строки 183–231

```
186 Объявляет — int32 OverrideCaptureGamut = (int32)CaptureGamut;
187 Объявляет — FString CaptureGamutString;
189 Если (FParse::Value(FCommandLine::Get(), TEXT("-CaptureGamut="), CaptureGamutString))
191   Если (!FDefaultValueHelper::ParseInt(CaptureGamutString, OverrideCaptureGamut))
193     Записывает в OverrideCaptureGamut значение StaticEnum<EHDRCaptureGamut>()->GetValueByName(FName(*CaptureGamutString))
196   Если (OverrideCaptureGamut > INDEX_NONE && OverrideCaptureGamut < EHDRCaptureGamut::HCGM_MAX)
198     Записывает в CaptureGamut значение (EHDRCaptureGamut)OverrideCaptureGamut
200   Иначе
202     Вызывает UE_LOGF(LogMovieSceneCapture, Warning, "The value for the command -CaptureGamut is invalid, using default value instead!")
207 Объявляет — int32 HDRCompressionQuality = 0;
208 Если ( FParse::Value( FCommandLine::Get(), TEXT( "-HDRCompressionQuality=" ), HDRCompressionQuality ) )
210   Записывает в bCompressed значение HDRCompressionQuality != (int32)EImageCompressionQuality::Uncompressed
213 Объявляет — EDisplayOutputFormat DisplayOutputFormat = HDRGetDefaultDisplayOutputFormat();
214 Объявляет — EDisplayColorGamut DisplayColorGamut = HDRGetDefaultDisplayColorGamut();
215 Объявляет — bool bHDREnabled = IsHDREnabled() && GRHISupportsHDROutput;
217 Если (CaptureGamut == HCGM_Linear)
219   Записывает в DisplayColorGamut значение EDisplayColorGamut::DCIP3_D65
220   Записывает в DisplayOutputFormat значение EDisplayOutputFormat::HDR_LinearEXR
222 Иначе
224   Записывает в DisplayColorGamut значение (EDisplayColorGamut)CaptureGamut.GetValue()
227 Объявляет — TSharedPtr<SWindow> CustomWindow = InitSettings->SceneViewport->FindWindow();
228 Вызывает HDRAddCustomMetaData(CustomWindow->GetNativeWindow()->GetOSWindowHandle(), DisplayOutputFormat, DisplayColorGamut, bHDREnabled)
230 Возвращает Super::SetupImpl()
```

<a id="sym-1476755"></a>

## UImageSequenceProtocol_EXR::FinalizeImpl

Source/Runtime/MovieSceneCapture/Private/ImageSequenceProtocol.cpp, строка 233 · function

```
void UImageSequenceProtocol_EXR::FinalizeImpl()
```

AST · строки 233–239

```
235 Объявляет — TSharedPtr<SWindow> CustomWindow = InitSettings->SceneViewport->FindWindow();
236 Вызывает HDRRemoveCustomMetaData(CustomWindow->GetNativeWindow()->GetOSWindowHandle())
238 Вызывает Super::FinalizeImpl()
```

<a id="sym-1476756"></a>

## UImageSequenceProtocol_EXR::AddFormatMappingsImpl

Source/Runtime/MovieSceneCapture/Private/ImageSequenceProtocol.cpp, строка 241 · function

```
void UImageSequenceProtocol_EXR::AddFormatMappingsImpl(TMap<FString,FStringFormatArg> & FormatMappings) const
```

AST · строки 241–257

```
243 Вызывает FormatMappings.Add(TEXT("quality"), bCompressed ? TEXT("Compressed") : TEXT("Uncompressed"))
245 Объявляет — const TCHAR* GamutString = TEXT("");
246 Выбор ветви — switch (CaptureGamut)
248   Ветка HCGM_Rec709
248     Записывает в GamutString значение TEXT("sRGB")
248     Выходит из ближайшего цикла или switch — break;
249   Ветка HCGM_P3DCI
249     Записывает в GamutString значение TEXT("P3D65")
249     Выходит из ближайшего цикла или switch — break;
250   Ветка HCGM_Rec2020
250     Записывает в GamutString значение TEXT("Rec2020")
250     Выходит из ближайшего цикла или switch — break;
251   Ветка HCGM_ACES
251     Записывает в GamutString значение TEXT("ACES")
251     Выходит из ближайшего цикла или switch — break;
252   Ветка HCGM_ACEScg
252     Записывает в GamutString значение TEXT("ACEScg")
252     Выходит из ближайшего цикла или switch — break;
253   Ветка HCGM_Linear
253     Записывает в GamutString значение TEXT("Linear")
253     Выходит из ближайшего цикла или switch — break;
254   Ветка default
254     Вызывает check(false)
254     Выходит из ближайшего цикла или switch — break;
256 Вызывает FormatMappings.Add(TEXT("gamut"), GamutString)
```

<a id="sym-1476757"></a>

## ULevelCapture::ULevelCapture

Source/Runtime/MovieSceneCapture/Private/LevelCapture.cpp, строка 9 · function

```
ULevelCapture::ULevelCapture(const FObjectInitializer & Init)
```

AST · строки 9–13

```
10 Инициализирует — : Super(Init)
12 Записывает в bAutoStartCapture значение true
```

<a id="sym-1476758"></a>

## ULevelCapture::SetPrerequisiteActor

Source/Runtime/MovieSceneCapture/Private/LevelCapture.cpp, строка 15 · function

```
void ULevelCapture::SetPrerequisiteActor(AActor * InPrerequisiteActor)
```

AST · строки 15–18

```
17 Записывает в PrerequisiteActorId значение TLazyObjectPtr<>(InPrerequisiteActor).GetUniqueID().GetGuid()
```

<a id="sym-1476759"></a>

## ULevelCapture::Initialize

Source/Runtime/MovieSceneCapture/Private/LevelCapture.cpp, строка 20 · function

```
void ULevelCapture::Initialize(TSharedPtr<FSceneViewport> InViewport,int32 PIEInstance)
```

AST · строки 20–32

```
22 Записывает в CaptureStrategy значение MakeShareable(new FFixedTimeStepCaptureStrategy(Settings.GetFrameRate()))
23 Вызывает CaptureStrategy->OnInitialize()
24 Вызывает Super::Initialize(InViewport, PIEInstance)
26 Записывает в PIECaptureInstance значение PIEInstance
28 Если (bAutoStartCapture)
30   Вызывает StartCapture()
```

<a id="sym-1476760"></a>

## ULevelCapture::OnTick

Source/Runtime/MovieSceneCapture/Private/LevelCapture.cpp, строка 34 · function

```
void ULevelCapture::OnTick(float DeltaSeconds)
```

AST · строки 34–62

```
36 Объявляет — AActor* Actor = PrerequisiteActor.Get();
37 Если (!Actor)
40   Объявляет — TLazyObjectPtr<AActor> LazyActor;
41   Если (PIECaptureInstance != -1)
43     Записывает в LazyActor значение FUniqueObjectGuid(PrerequisiteActorId).FixupForPIE(PIECaptureInstance)
45   Иначе
47     Записывает в LazyActor значение FUniqueObjectGuid(PrerequisiteActorId)
50   Записывает в PrerequisiteActor значение Actor = LazyActor.Get()
53 Если (Actor && Actor->GetWorld() && !Actor->GetWorld()->HasBegunPlay())
55   Завершает вызов без значения
58 Если (!PrerequisiteActorId.IsValid() || (Actor && Actor->HasActorBegunPlay()))
60   Вызывает CaptureThisFrame(DeltaSeconds)
```

<a id="sym-1476761"></a>

## FindAllCaptureProtocolClasses

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 37 · function

```
TArray<UClass * > FindAllCaptureProtocolClasses()
```

AST · строки 37–71

```
39 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
42 Объявляет — TArray<FAssetData> BlueprintList;
44 Объявляет — FARFilter Filter;
45 Вызывает Filter.ClassPaths.Add(UMovieSceneCaptureProtocolBase::StaticClass()->GetClassPathName())
48 Записывает в Filter.bRecursiveClasses значение true
49 Вызывает AssetRegistryModule.Get().GetAssets(Filter, BlueprintList)
51 Объявляет — TArray<UClass*> Classes;
53 Перебор — for (const FAssetData& Data : BlueprintList)
55   Объявляет — UClass* Class = Data.GetClass();
56   Если (Class)
58     Вызывает Classes.Add(Class)
62 Цикл — for (TObjectIterator<UClass> ClassIterator; ClassIterator; ++ClassIterator)
64   Если (ClassIterator->IsChildOf(UMovieSceneCaptureProtocolBase::StaticClass()) && !ClassIterator->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
66     Вызывает Classes.Add(*ClassIterator)
70 Возвращает Classes
```

<a id="sym-1476762"></a>

## FUniqueMovieSceneCaptureHandle::FUniqueMovieSceneCaptureHandle

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 75 · function

```
FUniqueMovieSceneCaptureHandle::FUniqueMovieSceneCaptureHandle()
```

AST · строки 75–80

```
78 Объявляет — static uint32 Unique = 1;
79 Записывает в ID значение Unique++
```

<a id="sym-1476763"></a>

## FMovieSceneCaptureSettings::FMovieSceneCaptureSettings

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 83 · function

```
FMovieSceneCaptureSettings::FMovieSceneCaptureSettings()
```

AST · строки 83–115

```
84 Инициализирует — : Resolution(1280, 720)
86 Записывает в OutputDirectory.Path значение FPaths::VideoCaptureDir()
87 Вызывает FPaths::MakePlatformFilename( OutputDirectory.Path )
89 Записывает в bOverwriteExisting значение false
90 Записывает в bUseRelativeFrameNumbers значение false
91 Записывает в HandleFrames значение 0
92 Записывает в GameModeOverride значение nullptr
93 Записывает в OutputFormat значение TEXT("{world}")
94 Записывает в bUseCustomFrameRate значение false
95 Записывает в CustomFrameRate значение FFrameRate(24, 1)
96 Записывает в FrameRate значение FFrameRate(24, 1)
97 Записывает в ZeroPadFrameNumbers значение 4
98 Записывает в bEnableTextureStreaming значение false
99 Записывает в bCinematicEngineScalability значение true
100 Записывает в bCinematicMode значение true
101 Записывает в bAllowMovement значение false
102 Записывает в bAllowTurning значение false
103 Записывает в bShowPlayer значение false
104 Записывает в bShowHUD значение false
105 Записывает в bUsePathTracer значение false
106 Записывает в PathTracerSamplePerPixel значение 16
108 Ветка препроцессора — #if PLATFORM_MAC
109   Записывает в MovieExtension значение TEXT(".mov")
110   Ветка препроцессора — #elif PLATFORM_UNIX
111     Записывает в MovieExtension значение TEXT(".unsupp")
112     Ветка препроцессора — #else
113       Записывает в MovieExtension значение TEXT(".avi")
```

<a id="sym-1476764"></a>

## UMovieSceneCapture::UMovieSceneCapture

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 117 · function

```
UMovieSceneCapture::UMovieSceneCapture(const FObjectInitializer & Initializer)
```

AST · строки 117–137

```
118 Инициализирует — : Super(Initializer)
120 Объявляет — TArray<FString> Tokens, Switches;
121 Вызывает FCommandLine::Parse( FCommandLine::Get(), Tokens, Switches )
122 Перебор — for (auto& Switch : Switches)
124   Вызывает InheritedCommandLineArguments.AppendChar('-')
125   Вызывает InheritedCommandLineArguments.Append(Switch)
126   Вызывает InheritedCommandLineArguments.AppendChar(' ')
129 Обновляет AdditionalCommandLineArguments операцией += с TEXT("-NOSCREENMESSAGES")
131 Записывает в Handle значение FUniqueMovieSceneCaptureHandle()
133 Записывает в bCapturing значение false
134 Записывает в FrameNumberOffset значение 0
135 Записывает в ImageCaptureProtocolType значение UVideoCaptureProtocol::StaticClass()
136 Записывает в AudioCaptureProtocolType значение UNullAudioCaptureProtocol::StaticClass()
```

<a id="sym-1476765"></a>

## UMovieSceneCapture::PostInitProperties

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 139 · function

```
void UMovieSceneCapture::PostInitProperties()
```

AST · строки 139–147

```
141 Если (!HasAnyFlags(RF_ClassDefaultObject))
143   Вызывает InitializeCaptureProtocols()
146 Вызывает Super::PostInitProperties()
```

<a id="sym-1476766"></a>

## UMovieSceneCapture::SetImageCaptureProtocolType

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 149 · function

```
void UMovieSceneCapture::SetImageCaptureProtocolType(TSubclassOf<UMovieSceneCaptureProtocolBase> ProtocolType)
```

AST · строки 149–153

```
151 Записывает в ImageCaptureProtocolType значение ProtocolType.Get()
152 Вызывает InitializeCaptureProtocols()
```

<a id="sym-1476767"></a>

## UMovieSceneCapture::SetAudioCaptureProtocolType

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 155 · function

```
void UMovieSceneCapture::SetAudioCaptureProtocolType(TSubclassOf<UMovieSceneCaptureProtocolBase> ProtocolType)
```

AST · строки 155–159

```
157 Записывает в AudioCaptureProtocolType значение ProtocolType.Get()
158 Вызывает InitializeCaptureProtocols()
```

<a id="sym-1476768"></a>

## UMovieSceneCapture::ForciblyReinitializeCaptureProtocols

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 161 · function

```
void UMovieSceneCapture::ForciblyReinitializeCaptureProtocols()
```

AST · строки 161–216

```
163 Объявляет — UClass* ImageProtocolType = ImageCaptureProtocolType.TryLoadClass<UMovieSceneImageCaptureProtocolBase>();
164 Объявляет — UClass* AudioProtocolType = AudioCaptureProtocolType.TryLoadClass<UMovieSceneAudioCaptureProtocolBase>();
166 Если (ImageCaptureProtocol)
169   Вызывает ImageCaptureProtocol->OnReleaseConfig(Settings)
170   Объявляет — FName UniqueDeadName = MakeUniqueObjectName(GetTransientPackage(), UMovieSceneImageCaptureProtocolBase::StaticClass(), "ImageCaptureProtocol_DEAD");
171   Вызывает ImageCaptureProtocol->Rename(*UniqueDeadName.ToString(), GetTransientPackage())
172   Записывает в ImageCaptureProtocol значение nullptr
175 Если (AudioCaptureProtocol)
178   Вызывает AudioCaptureProtocol->OnReleaseConfig(Settings)
179   Объявляет — FName UniqueDeadName = MakeUniqueObjectName(GetTransientPackage(), UMovieSceneAudioCaptureProtocolBase::StaticClass(), "AudioCaptureProtocol_DEAD");
180   Вызывает AudioCaptureProtocol->Rename(*UniqueDeadName.ToString(), GetTransientPackage())
181   Записывает в AudioCaptureProtocol значение nullptr
184 Если (ImageProtocolType)
186   Объявляет — FString ProtocolName = GetName() + TEXT("_ImageProtocol");
187   Записывает в ImageCaptureProtocol значение NewObject<UMovieSceneImageCaptureProtocolBase>(this, ImageProtocolType, *ProtocolName)
188   Если (ImageCaptureProtocol)
190     Вызывает ImageCaptureProtocol->LoadConfig()
191     Вызывает ImageCaptureProtocol->OnLoadConfig(Settings)
194   Ветка препроцессора — #if WITH_EDITOR
195     Объявляет — FPropertyChangedEvent PropertyChangedEvent(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMovieSceneCapture, ImageCaptureProtocol)), EPropertyChangeType::ValueSet);
196     Вызывает PostEditChangeProperty(PropertyChangedEvent)
200 Если (AudioProtocolType)
202   Объявляет — FString ProtocolName = GetName() + TEXT("_AudioProtocol");
203   Записывает в AudioCaptureProtocol значение NewObject<UMovieSceneAudioCaptureProtocolBase>(this, AudioProtocolType, *ProtocolName)
204   Если (AudioCaptureProtocol)
206     Вызывает AudioCaptureProtocol->LoadConfig()
207     Вызывает AudioCaptureProtocol->OnLoadConfig(Settings)
210   Ветка препроцессора — #if WITH_EDITOR
211     Объявляет — FPropertyChangedEvent PropertyChangedEvent(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMovieSceneCapture, AudioCaptureProtocol)), EPropertyChangeType::ValueSet);
212     Вызывает PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1476769"></a>

## UMovieSceneCapture::InitializeCaptureProtocols

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 218 · function

```
void UMovieSceneCapture::InitializeCaptureProtocols()
```

AST · строки 218–237

```
220 Объявляет — UClass* ImageProtocolType = ImageCaptureProtocolType.TryLoadClass<UMovieSceneCaptureProtocolBase>();
221 Объявляет — UClass* AudioProtocolType = AudioCaptureProtocolType.TryLoadClass<UMovieSceneCaptureProtocolBase>();
224 Если (!ImageProtocolType && !AudioProtocolType && !ImageCaptureProtocol && !AudioCaptureProtocol)
226   Завершает вызов без значения
230 Если (ImageProtocolType && ImageCaptureProtocol && ImageCaptureProtocol->GetClass() == ImageProtocolType && AudioCaptureProtocol && AudioCaptureProtocol->GetClass() == AudioProtocolType)
233   Завершает вызов без значения
236 Вызывает ForciblyReinitializeCaptureProtocols()
```

<a id="sym-1476770"></a>

## UMovieSceneCapture::Initialize

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 240 · function

```
void UMovieSceneCapture::Initialize(TSharedPtr<FSceneViewport> InSceneViewport,int32 PIEInstance)
```

AST с фрагментами · строки 240–464

```
242 Вызывает ensure(!bCapturing)
245 Объявляет — FString OutputPathOverride;
246 Если ( FParse::Value( FCommandLine::Get(), TEXT( "-MovieFolder=" ), OutputPathOverride ) )
248   Записывает в Settings.OutputDirectory.Path значение OutputPathOverride
249   Вызывает FPaths::NormalizeFilename(Settings.OutputDirectory.Path)
252   Если (!Settings.OutputDirectory.Path.Contains(TEXT("{")))
254     Если (!IFileManager::Get().DirectoryExists(*Settings.OutputDirectory.Path))
256       Если (!IFileManager::Get().MakeDirectory(*Settings.OutputDirectory.Path))
258         Вызывает UE_LOGF(LogMovieSceneCapture, Error, "Invalid output directory: %ls.", *Settings.OutputDirectory.Path)
261     Иначе
261       Если (IFileManager::Get().IsReadOnly(*Settings.OutputDirectory.Path))
263         Вызывает UE_LOGF(LogMovieSceneCapture, Error, "Read only output directory: %ls.", *Settings.OutputDirectory.Path)
268 Объявляет — FString OutputNameOverride;
269 Если ( FParse::Value( FCommandLine::Get(), TEXT( "-MovieName=" ), OutputNameOverride ) )
271   Записывает в Settings.OutputFormat значение OutputNameOverride
274 Объявляет — bool bOverrideOverwriteExisting;
275 Если ( FParse::Bool( FCommandLine::Get(), TEXT( "-MovieOverwriteExisting=" ), bOverrideOverwriteExisting ) )
277   Записывает в Settings.bOverwriteExisting значение bOverrideOverwriteExisting
280 Объявляет — bool bOverrideRelativeFrameNumbers;
281 Если ( FParse::Bool( FCommandLine::Get(), TEXT( "-MovieRelativeFrames=" ), bOverrideRelativeFrameNumbers ) )
283   Записывает в Settings.bUseRelativeFrameNumbers значение bOverrideRelativeFrameNumbers
286 Объявляет — int32 HandleFramesOverride;
287 Если ( FParse::Value( FCommandLine::Get(), TEXT( "-HandleFrames=" ), HandleFramesOverride ) )
289   Записывает в Settings.HandleFrames значение HandleFramesOverride
292 Объявляет — bool bOverrideCinematicEngineScalabilityMode;
293 Если ( FParse::Bool( FCommandLine::Get(), TEXT( "-MovieEngineScalabilityMode=" ), bOverrideCinematicEngineScalabilityMode ) )
295   Записывает в Settings.bCinematicEngineScalability значение bOverrideCinematicEngineScalabilityMode
298 Объявляет — bool bOverrideCinematicMode;
299 Если ( FParse::Bool( FCommandLine::Get(), TEXT( "-MovieCinematicMode=" ), bOverrideCinematicMode ) )
301   Записывает в Settings.bCinematicMode значение bOverrideCinematicMode
304 Объявляет — bool bOverridePathTracer;
305 Если (FParse::Bool(FCommandLine::Get(), TEXT("-PathTracer="), bOverridePathTracer))
307   Записывает в Settings.bUsePathTracer значение bOverridePathTracer
308   Если (bOverridePathTracer)
310     Вызывает InSceneViewport->GetClient()->GetEngineShowFlags()->SetPathTracing(true)
314 Объявляет — uint16 OverridePathTracerSamplePerPixel;
315 Если (FParse::Value(FCommandLine::Get(), TEXT("-PathTracerSamplePerPixel="), OverridePathTracerSamplePerPixel))
317   Записывает в Settings.PathTracerSamplePerPixel значение OverridePathTracerSamplePerPixel
320 Объявляет — bool bProtocolOverride = false;
322 Объявляет — FString ImageProtocolOverrideString;
323 Если ( FParse::Value( FCommandLine::Get(), TEXT( "-MovieFormat=" ), ImageProtocolOverrideString ) || FParse::Value( FCommandLine::Get(), TEXT( "-ImageCaptureProtocol=" ), ImageProtocolOverrideString ) )
326   Объявляет — static const TCHAR* const CommandLineIDString = TEXT("CommandLineID");
328   Объявляет — UClass* OverrideClass = nullptr;
330   Объявляет — TArray<UClass*> AllProtocolTypes = FindAllCaptureProtocolClasses();
331   Перебор — for (UClass* Class : AllProtocolTypes)
333     Фрагмент с неоднозначным синтаксисом — bool bMetaDataMatch =
334     Ветка препроцессора — #if WITH_EDITOR
335       Операция — Class->GetMetaData(CommandLineIDString) == ImageProtocolOverrideString
336       Ветка препроцессора — #else
337         Операция — false
339     Если ( bMetaDataMatch || Class->GetName() == ImageProtocolOverrideString )
341       Записывает в OverrideClass значение Class
342       Выходит из ближайшего цикла или switch — break;
346   Если (!OverrideClass)
348     Вызывает UE_LOGF(LogMovieSceneCapture, Error, "Unrecognized image capture type (-MovieFormat or -ImageCaptureProtocol): %ls.", *ImageProtocolOverrideString)
350   Иначе
352     Записывает в ImageCaptureProtocolType значение OverrideClass
356 Объявляет — FString AudioProtocolOverrideString;
357 Если (FParse::Value( FCommandLine::Get(), TEXT( "-AudioCaptureProtocol=" ), AudioProtocolOverrideString ) )
359   Объявляет — static const TCHAR* const CommandLineIDString = TEXT("CommandLineID");
361   Объявляет — UClass* OverrideClass = nullptr;
363   Объявляет — TArray<UClass*> AllProtocolTypes = FindAllCaptureProtocolClasses();
364   Перебор — for (UClass* Class : AllProtocolTypes)
366     Фрагмент с неоднозначным синтаксисом — bool bMetaDataMatch =
367     Ветка препроцессора — #if WITH_EDITOR
368       Операция — Class->GetMetaData(CommandLineIDString) == AudioProtocolOverrideString
369       Ветка препроцессора — #else
370         Операция — false
372     Если ( bMetaDataMatch || Class->GetName() == AudioProtocolOverrideString )
374       Записывает в OverrideClass значение Class
375       Выходит из ближайшего цикла или switch — break;
379   Если (!OverrideClass)
381     Вызывает UE_LOGF(LogMovieSceneCapture, Error, "Unrecognized audio capture type (-AudioCaptureProtocol): %ls.", *AudioProtocolOverrideString)
383   Иначе
385     Записывает в AudioCaptureProtocolType значение OverrideClass
389 Объявляет — FString FrameRateOverrideString;
390 Если ( FParse::Value( FCommandLine::Get(), TEXT( "-MovieFrameRate=" ), FrameRateOverrideString ) )
392   Если (!TryParseString(Settings.CustomFrameRate, *FrameRateOverrideString))
394     Вызывает UE_LOGF(LogMovieSceneCapture, Error, "Unrecognized capture frame rate: %ls. Defaulting to sequence frame rate.", *FrameRateOverrideString)
396   Иначе
398     Записывает в Settings.bUseCustomFrameRate значение true
403 Если (!IsRayTracingEnabled())
405   Записывает в Settings.bUsePathTracer значение false
408 Записывает в bFinalizeWhenReady значение false
409 Записывает в bIsAudioCapturePass значение false
411 Записывает в InitSettings значение FCaptureProtocolInitSettings::FromSlateViewport(InSceneViewport.ToSharedRef())
413 Записывает в CachedMetrics значение FCachedMetrics()
414 Записывает в CachedMetrics.Width значение InitSettings->DesiredSize.X
415 Записывает в CachedMetrics.Height значение InitSettings->DesiredSize.Y
417 Объявляет — double FrameRate = Settings.GetFrameRate().AsDecimal();
419 Вызывает FormatMappings.Reserve(10)
420 Если (FrameRate == FMath::RoundToDouble(FrameRate))
422   Вызывает FormatMappings.Add(TEXT("fps"), FString::Printf(TEXT("%" INT64_FMT), FMath::RoundToInt(FrameRate)))
424 Иначе
426   Вызывает FormatMappings.Add(TEXT("fps"), FString::Printf(TEXT("%.2f"), FrameRate))
428 Вызывает FormatMappings.Add(TEXT("width"), FString::Printf(TEXT("%d"), CachedMetrics.Width))
429 Вызывает FormatMappings.Add(TEXT("height"), FString::Printf(TEXT("%d"), CachedMetrics.Height))
430 Вызывает FormatMappings.Add(TEXT("world"), InSceneViewport->GetClient()->GetWorld()->GetName())
432 Объявляет — FDateTime CurrentTime = FDateTime::Now();
433 Вызывает FormatMappings.Add(TEXT("year"), CurrentTime.ToString(TEXT("%Y")))
434 Вызывает FormatMappings.Add(TEXT("month"), CurrentTime.ToString(TEXT("%m")))
435 Вызывает FormatMappings.Add(TEXT("day"), CurrentTime.ToString(TEXT("%d")))
436 Вызывает FormatMappings.Add(TEXT("date"), CurrentTime.ToString(TEXT("%Y.%m.%d")))
437 Вызывает FormatMappings.Add(TEXT("time"), CurrentTime.ToString(TEXT("%H.%M.%S")))
439 Если ( !CaptureStrategy.IsValid() )
441   Записывает в CaptureStrategy значение MakeShareable( new FRealTimeCaptureStrategy( Settings.FrameRate ) )
442   Вызывает CaptureStrategy->OnInitialize()
445 Вызывает InitializeCaptureProtocols()
446 Если (ensure(ImageCaptureProtocol) && ensure(AudioCaptureProtocol))
448   Вызывает ImageCaptureProtocol->Setup(InitSettings.GetValue(), this)
449   Вызывает AudioCaptureProtocol->Setup(InitSettings.GetValue(), this)
452 Если (Settings.bCinematicEngineScalability)
454   Записывает в CachedQualityLevels значение Scalability::GetQualityLevels()
455   Объявляет — Scalability::FQualityLevels QualityLevels = CachedQualityLevels;
456   Вызывает QualityLevels.SetFromSingleQualityLevelRelativeToMax(0)
457   Вызывает Scalability::SetQualityLevels(QualityLevels)
460 Если (!HasAnyFlags(RF_ClassDefaultObject))
462   Вызывает FActiveMovieSceneCaptures::Get().Add(this)
```

<a id="sym-1476771"></a>

## UMovieSceneCapture::StartWarmup

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 466 · function

```
void UMovieSceneCapture::StartWarmup()
```

AST · строки 466–484

```
468 Записывает в bCapturing значение false
470 Если (bIsAudioCapturePass)
472   Если (ensure(AudioCaptureProtocol))
474     Вызывает AudioCaptureProtocol->WarmUp()
477 Иначе
479   Если (ensure(ImageCaptureProtocol))
481     Вызывает ImageCaptureProtocol->WarmUp()
```

<a id="sym-1476772"></a>

## UMovieSceneCapture::StartCapture

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 486 · function

```
void UMovieSceneCapture::StartCapture()
```

AST · строки 486–526

```
488 Записывает в bFinalizeWhenReady значение false
489 Записывает в bCapturing значение true
492 Если (!CaptureStrategy.IsValid() || bIsAudioCapturePass)
494   Если (CaptureStrategy.IsValid())
496     Вызывает CaptureStrategy->OnStop()
499   Записывает в CaptureStrategy значение MakeShareable(new FRealTimeCaptureStrategy(Settings.FrameRate))
502 Вызывает CaptureStrategy->OnInitialize()
507 Если (!bIsAudioCapturePass)
509   Вызывает ImageCaptureProtocol->StartCapture()
514   Вызывает FApp::SetVolumeMultiplier(0.0f)
515   Вызывает FApp::SetUnfocusedVolumeMultiplier(0.0f)
517 Иначе
520   Вызывает FApp::SetVolumeMultiplier(1.0f)
522   Вызывает FApp::SetUnfocusedVolumeMultiplier(1.0f)
524   Вызывает AudioCaptureProtocol->StartCapture()
```

<a id="sym-1476773"></a>

## UMovieSceneCapture::CaptureThisFrame

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 528 · function

```
void UMovieSceneCapture::CaptureThisFrame(float DeltaSeconds)
```

AST · строки 528–558

```
530 Если (!bCapturing || !CaptureStrategy.IsValid() || !ImageCaptureProtocol || !AudioCaptureProtocol || bFinalizeWhenReady)
532   Завершает вызов без значения
535 Обновляет CachedMetrics.ElapsedSeconds операцией += с DeltaSeconds
536 Если (CaptureStrategy->ShouldPresent(CachedMetrics.ElapsedSeconds, CachedMetrics.Frame))
538   Объявляет — uint32 NumDroppedFrames = CaptureStrategy->GetDroppedFrames(CachedMetrics.ElapsedSeconds, CachedMetrics.Frame);
539   Обновляет CachedMetrics.Frame операцией += с NumDroppedFrames
541   Объявляет — const FFrameMetrics ThisFrameMetrics( CachedMetrics.ElapsedSeconds, DeltaSeconds, CachedMetrics.Frame, NumDroppedFrames );
547   Если (!bIsAudioCapturePass)
549     Вызывает ImageCaptureProtocol->CaptureFrame(ThisFrameMetrics)
551   Иначе
553     Вызывает AudioCaptureProtocol->CaptureFrame(ThisFrameMetrics)
555   Вызывает UE_LOGF(LogMovieSceneCapture, Verbose, "Captured frame: %d", CachedMetrics.Frame)
556   Операция — ++CachedMetrics.Frame
```

<a id="sym-1476774"></a>

## UMovieSceneCapture::Tick

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 560 · function

```
void UMovieSceneCapture::Tick(float DeltaSeconds)
```

AST · строки 560–582

```
562 Если (ImageCaptureProtocol)
564   Вызывает ImageCaptureProtocol->PreTick()
566 Если (AudioCaptureProtocol)
568   Вызывает AudioCaptureProtocol->PreTick()
571 Вызывает OnTick(DeltaSeconds)
573 Если (ImageCaptureProtocol)
575   Вызывает ImageCaptureProtocol->Tick()
578 Если (AudioCaptureProtocol)
580   Вызывает AudioCaptureProtocol->Tick()
```

<a id="sym-1476775"></a>

## UMovieSceneCapture::FinalizeWhenReady

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 584 · function

```
void UMovieSceneCapture::FinalizeWhenReady()
```

AST · строки 584–600

```
586 Если (!bFinalizeWhenReady)
588   Записывает в bFinalizeWhenReady значение true
590   Если (ImageCaptureProtocol)
592     Вызывает ImageCaptureProtocol->BeginFinalize()
595   Если (AudioCaptureProtocol)
597     Вызывает AudioCaptureProtocol->BeginFinalize()
```

<a id="sym-1476776"></a>

## UMovieSceneCapture::Finalize

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 602 · function

```
void UMovieSceneCapture::Finalize()
```

AST · строки 602–637

```
604 Если (Settings.bCinematicEngineScalability)
606   Вызывает Scalability::SetQualityLevels(CachedQualityLevels)
609 Вызывает FActiveMovieSceneCaptures::Get().Remove(this)
611 Если (bCapturing)
613   Записывает в bCapturing значение false
615   Если (CaptureStrategy.IsValid())
617     Вызывает CaptureStrategy->OnStop()
618     Записывает в CaptureStrategy значение nullptr
621   Если (ImageCaptureProtocol)
623     Вызывает ImageCaptureProtocol->Finalize()
625   Если (AudioCaptureProtocol)
627     Вызывает AudioCaptureProtocol->Finalize()
631   Вызывает ForciblyReinitializeCaptureProtocols()
633   Вызывает OnCaptureFinishedDelegate.Broadcast()
636 Записывает в bFinalizeWhenReady значение false
```

<a id="sym-1476777"></a>

## UMovieSceneCapture::ResolveFileFormat

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 639 · function

```
FString UMovieSceneCapture::ResolveFileFormat(const FString & Format,const FFrameMetrics & FrameMetrics) const
```

AST · строки 639–658

```
641 Объявляет — TMap<FString, FStringFormatArg> AllArgs = FormatMappings;
643 Вызывает AllArgs.Add(TEXT("frame"), FString::Printf(TEXT("%0*d"), Settings.ZeroPadFrameNumbers, Settings.bUseRelativeFrameNumbers ? FrameMetrics.FrameNumber : FrameMetrics.FrameNumber + FrameNumberOffset))
645 Вызывает AddFormatMappings(AllArgs, FrameMetrics)
648 Если (ImageCaptureProtocol)
650   Вызывает ImageCaptureProtocol->AddFormatMappings(AllArgs)
652 Если (AudioCaptureProtocol)
654   Вызывает AudioCaptureProtocol->AddFormatMappings(AllArgs)
657 Возвращает FString::Format(*Format, AllArgs)
```

<a id="sym-1476778"></a>

## UMovieSceneCapture::LoadFromConfig

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 660 · function

```
void UMovieSceneCapture::LoadFromConfig()
```

AST · строки 660–687

```
662 Вызывает LoadConfig()
663 Вызывает InitializeCaptureProtocols()
664 Если (ImageCaptureProtocol)
666   Вызывает ImageCaptureProtocol->LoadConfig()
668 Если (AudioCaptureProtocol)
670   Вызывает AudioCaptureProtocol->LoadConfig()
673 Объявляет — FString JsonString;
674 Объявляет — FString Section = GetClass()->GetPathName() + TEXT("_Json");
676 Если (GConfig->GetString( *Section, TEXT("Data"), JsonString, GEditorSettingsIni))
678   Объявляет — FString UnescapedString = FRemoteConfig::ReplaceIniSpecialCharWithChar(JsonString).ReplaceEscapedCharWithChar();
680   Объявляет — TSharedPtr<FJsonObject> RootObject;
681   Объявляет — TSharedRef<TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(UnescapedString);
682   Если (FJsonSerializer::Deserialize(JsonReader, RootObject) && RootObject.IsValid())
684     Вызывает DeserializeAdditionalJson(*RootObject)
```

<a id="sym-1476779"></a>

## UMovieSceneCapture::SaveToConfig

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 689 · function

```
void UMovieSceneCapture::SaveToConfig()
```

AST · строки 689–716

```
691 Объявляет — TSharedRef<FJsonObject> Json = MakeShareable(new FJsonObject);
692 Вызывает SerializeAdditionalJson(*Json)
694 Объявляет — FString JsonString;
695 Объявляет — TSharedRef<TJsonWriter<> > JsonWriter = TJsonWriterFactory<>::Create(&JsonString, 0);
696 Если (FJsonSerializer::Serialize( Json, JsonWriter ))
698   Объявляет — FString Section = GetClass()->GetPathName() + TEXT("_Json");
700   Объявляет — FString EscapedJson = FRemoteConfig::ReplaceIniCharWithSpecialChar(JsonString).ReplaceCharWithEscapedChar();
702   Вызывает GConfig->SetString( *Section, TEXT("Data"), *EscapedJson, GEditorSettingsIni)
703   Вызывает GConfig->Flush(false, GEditorSettingsIni)
706 Вызывает SaveConfig()
708 Если (ImageCaptureProtocol)
710   Вызывает ImageCaptureProtocol->SaveConfig()
712 Если (AudioCaptureProtocol)
714   Вызывает AudioCaptureProtocol->SaveConfig()
```

<a id="sym-1476780"></a>

## UMovieSceneCapture::SerializeJson

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 717 · function

```
void UMovieSceneCapture::SerializeJson(FJsonObject & Object)
```

AST · строки 717–740

```
719 Если (ImageCaptureProtocol)
721   Вызывает Object.SetField(TEXT("ImageProtocolType"), MakeShareable(new FJsonValueString(ImageCaptureProtocol->GetClass()->GetPathName())))
722   Объявляет — TSharedRef<FJsonObject> ProtocolDataObject = MakeShareable(new FJsonObject);
723   Если (FJsonObjectConverter::UStructToJsonObject(ImageCaptureProtocol->GetClass(), ImageCaptureProtocol, ProtocolDataObject, 0, 0))
725     Вызывает Object.SetField(TEXT("ImageProtocolData"), MakeShareable(new FJsonValueObject(ProtocolDataObject)))
729 Если (AudioCaptureProtocol)
731   Вызывает Object.SetField(TEXT("AudioProtocolType"), MakeShareable(new FJsonValueString(AudioCaptureProtocol->GetClass()->GetPathName())))
732   Объявляет — TSharedRef<FJsonObject> ProtocolDataObject = MakeShareable(new FJsonObject);
733   Если (FJsonObjectConverter::UStructToJsonObject(AudioCaptureProtocol->GetClass(), AudioCaptureProtocol, ProtocolDataObject, 0, 0))
735     Вызывает Object.SetField(TEXT("AudioProtocolData"), MakeShareable(new FJsonValueObject(ProtocolDataObject)))
739 Вызывает SerializeAdditionalJson(Object)
```

<a id="sym-1476781"></a>

## UMovieSceneCapture::DeserializeJson

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 742 · function

```
void UMovieSceneCapture::DeserializeJson(const FJsonObject & Object)
```

AST · строки 742–791

```
744 Объявляет — TSharedPtr<FJsonValue> ImageProtocolTypeField = Object.TryGetField(TEXT("ImageProtocolType"));
745 Если (ImageProtocolTypeField.IsValid())
747   Объявляет — UClass* ProtocolTypeClass = FindObject<UClass>(nullptr, *ImageProtocolTypeField->AsString());
748   Если (ProtocolTypeClass && ProtocolTypeClass->IsChildOf(UMovieSceneCaptureProtocolBase::StaticClass()))
750     Вызывает SetImageCaptureProtocolType(ProtocolTypeClass)
751     Если (ImageCaptureProtocol)
753       Объявляет — TSharedPtr<FJsonValue> ProtocolDataField = Object.TryGetField(TEXT("ImageProtocolData"));
754       Если (ProtocolDataField.IsValid())
756         Вызывает FJsonObjectConverter::JsonAttributesToUStruct(ProtocolDataField->AsObject()->Values, ProtocolTypeClass, ImageCaptureProtocol, 0, 0)
760     Ветка препроцессора — #if WITH_EDITOR
761       Объявляет — FPropertyChangedEvent PropertyChangedEvent(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMovieSceneCapture, ImageCaptureProtocol)), EPropertyChangeType::ValueSet);
762       Вызывает PostEditChangeProperty(PropertyChangedEvent)
767 Объявляет — TSharedPtr<FJsonValue> AudioProtocolTypeField = Object.TryGetField(TEXT("AudioProtocolType"));
768 Если (AudioProtocolTypeField.IsValid())
770   Объявляет — UClass* ProtocolTypeClass = FindObject<UClass>(nullptr, *AudioProtocolTypeField->AsString());
771   Если (ProtocolTypeClass && ProtocolTypeClass->IsChildOf(UMovieSceneCaptureProtocolBase::StaticClass()))
773     Вызывает SetAudioCaptureProtocolType(ProtocolTypeClass)
774     Если (AudioCaptureProtocol)
776       Объявляет — TSharedPtr<FJsonValue> ProtocolDataField = Object.TryGetField(TEXT("AudioProtocolData"));
777       Если (ProtocolDataField.IsValid())
779         Вызывает FJsonObjectConverter::JsonAttributesToUStruct(ProtocolDataField->AsObject()->Values, ProtocolTypeClass, AudioCaptureProtocol, 0, 0)
783     Ветка препроцессора — #if WITH_EDITOR
784       Объявляет — FPropertyChangedEvent PropertyChangedEvent(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMovieSceneCapture, AudioCaptureProtocol)), EPropertyChangeType::ValueSet);
785       Вызывает PostEditChangeProperty(PropertyChangedEvent)
790 Вызывает DeserializeAdditionalJson(Object)
```

<a id="sym-1476782"></a>

## UMovieSceneCapture::ShouldFinalize

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 794 · function

```
bool UMovieSceneCapture::ShouldFinalize() const
```

AST · строки 794–797

```
796 Возвращает bFinalizeWhenReady && ImageCaptureProtocol->HasFinishedProcessing() && AudioCaptureProtocol->HasFinishedProcessing()
```

<a id="sym-1476783"></a>

## UMovieSceneCapture::IsAudioPassIfNeeded

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 799 · function

```
bool UMovieSceneCapture::IsAudioPassIfNeeded() const
```

AST · строки 799–802

```
801 Возвращает AudioCaptureProtocolType == UNullAudioCaptureProtocol::StaticClass() || bIsAudioCapturePass
```

<a id="sym-1476784"></a>

## UMovieSceneCapture::PostEditChangeProperty

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 805 · function

```
void UMovieSceneCapture::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 805–824

```
807 Объявляет — FName PropertyName = (PropertyChangedEvent.MemberProperty != NULL) ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
809 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMovieSceneCapture, ImageCaptureProtocolType) || PropertyName == GET_MEMBER_NAME_CHECKED(UMovieSceneCapture, AudioCaptureProtocolType))
812   Вызывает InitializeCaptureProtocols()
818 Если (GetFName() == MovieSceneCaptureUIName)
820   Вызывает SaveToConfig()
823 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1476785"></a>

## FFixedTimeStepCaptureStrategy::FFixedTimeStepCaptureStrategy

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 827 · function

```
FFixedTimeStepCaptureStrategy::FFixedTimeStepCaptureStrategy(FFrameRate InFrameRate)
```

AST · строки 827–830

```
828 Инициализирует — : FrameRate(InFrameRate)
829 Пустое тело функции.
```

<a id="sym-1476786"></a>

## FFixedTimeStepCaptureStrategy::OnInitialize

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 832 · function

```
void FFixedTimeStepCaptureStrategy::OnInitialize()
```

AST · строки 832–836

```
834 Вызывает FApp::SetFixedDeltaTime(FrameRate.AsInterval())
835 Вызывает FApp::SetUseFixedTimeStep(true)
```

<a id="sym-1476787"></a>

## FFixedTimeStepCaptureStrategy::OnStop

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 838 · function

```
void FFixedTimeStepCaptureStrategy::OnStop()
```

AST · строки 838–850

```
840 Вызывает FApp::SetUseFixedTimeStep(false)
844 Если (FApp::GetCurrentTime() > FPlatformTime::Seconds())
846   Вызывает UE_LOGF(LogTemp, Warning, "FApp::CurrentTime() is ahead of platform time due to Fixed Timestep. Fixing. AppCurrentTime: %f PlatformCurrentTime: %f", FApp::GetCurrentTime(), FPlatformTime::Seconds())
847   Объявляет — double CurrentRealTime = FPlatformTime::Seconds();
848   Вызывает FApp::SetCurrentTime(CurrentRealTime)
```

<a id="sym-1476788"></a>

## FFixedTimeStepCaptureStrategy::ShouldPresent

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 852 · function

```
bool FFixedTimeStepCaptureStrategy::ShouldPresent(double CurrentTimeSeconds,uint32 FrameIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 852–855

```
854 Возвращает true
```

<a id="sym-1476789"></a>

## FFixedTimeStepCaptureStrategy::GetDroppedFrames

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 857 · function

```
int32 FFixedTimeStepCaptureStrategy::GetDroppedFrames(double CurrentTimeSeconds,uint32 FrameIndex) const
```

AST · строки 857–860

```
859 Возвращает 0
```

<a id="sym-1476790"></a>

## FRealTimeCaptureStrategy::FRealTimeCaptureStrategy

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 862 · function

```
FRealTimeCaptureStrategy::FRealTimeCaptureStrategy(FFrameRate InFrameRate)
```

AST · строки 862–865

```
863 Инициализирует — : NextPresentTimeS(0), FrameLength(InFrameRate.AsInterval())
864 Пустое тело функции.
```

<a id="sym-1476791"></a>

## FRealTimeCaptureStrategy::OnInitialize

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 867 · function

```
void FRealTimeCaptureStrategy::OnInitialize()
```

AST · строки 867–869

```
868 Пустое тело функции.
```

<a id="sym-1476792"></a>

## FRealTimeCaptureStrategy::OnStop

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 871 · function

```
void FRealTimeCaptureStrategy::OnStop()
```

AST · строки 871–873

```
872 Пустое тело функции.
```

<a id="sym-1476793"></a>

## FRealTimeCaptureStrategy::ShouldPresent

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 875 · function

```
bool FRealTimeCaptureStrategy::ShouldPresent(double CurrentTimeSeconds,uint32 FrameIndex) const
```

AST · строки 875–878

```
877 Возвращает CurrentTimeSeconds >= FrameIndex * FrameLength
```

<a id="sym-1476794"></a>

## FRealTimeCaptureStrategy::GetDroppedFrames

Source/Runtime/MovieSceneCapture/Private/MovieSceneCapture.cpp, строка 880 · function

```
int32 FRealTimeCaptureStrategy::GetDroppedFrames(double CurrentTimeSeconds,uint32 FrameIndex) const
```

AST · строки 880–888

```
882 Объявляет — uint32 ThisFrame = FMath::FloorToInt(CurrentTimeSeconds / FrameLength);
883 Если (ThisFrame > FrameIndex)
885   Возвращает ThisFrame - FrameIndex
887 Возвращает 0
```

<a id="sym-1476795"></a>

## UMovieSceneCaptureEnvironment::GetCaptureFrameNumber

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureEnvironment.cpp, строка 10 · function

```
int32 UMovieSceneCaptureEnvironment::GetCaptureFrameNumber()
```

AST · строки 10–14

```
12 Объявляет — UMovieSceneCapture* Capture = static_cast<UMovieSceneCapture*>(IMovieSceneCaptureModule::Get().GetFirstActiveMovieSceneCapture());
13 Возвращает Capture ? Capture->GetMetrics().Frame : 0
```

<a id="sym-1476796"></a>

## UMovieSceneCaptureEnvironment::GetCaptureElapsedTime

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureEnvironment.cpp, строка 16 · function

```
float UMovieSceneCaptureEnvironment::GetCaptureElapsedTime()
```

AST · строки 16–20

```
18 Объявляет — UMovieSceneCapture* Capture = static_cast<UMovieSceneCapture*>(IMovieSceneCaptureModule::Get().GetFirstActiveMovieSceneCapture());
19 Возвращает Capture ? Capture->GetMetrics().ElapsedSeconds : 0.f
```

<a id="sym-1476797"></a>

## UMovieSceneCaptureEnvironment::IsCaptureInProgress

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureEnvironment.cpp, строка 22 · function

```
bool UMovieSceneCaptureEnvironment::IsCaptureInProgress()
```

AST · строки 22–25

```
24 Возвращает IMovieSceneCaptureModule::Get().GetFirstActiveMovieSceneCapture() != nullptr
```

<a id="sym-1476798"></a>

## UMovieSceneCaptureEnvironment::FindImageCaptureProtocol

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureEnvironment.cpp, строка 27 · function

```
UMovieSceneImageCaptureProtocolBase * UMovieSceneCaptureEnvironment::FindImageCaptureProtocol()
```

AST · строки 27–31

```
29 Объявляет — UMovieSceneCapture* Capture = static_cast<UMovieSceneCapture*>(IMovieSceneCaptureModule::Get().GetFirstActiveMovieSceneCapture());
30 Возвращает Capture ? Cast<UMovieSceneImageCaptureProtocolBase>(Capture->GetImageCaptureProtocol()) : nullptr
```

<a id="sym-1476799"></a>

## UMovieSceneCaptureEnvironment::FindAudioCaptureProtocol

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureEnvironment.cpp, строка 33 · function

```
UMovieSceneAudioCaptureProtocolBase * UMovieSceneCaptureEnvironment::FindAudioCaptureProtocol()
```

AST · строки 33–37

```
35 Объявляет — UMovieSceneCapture* Capture = static_cast<UMovieSceneCapture*>(IMovieSceneCaptureModule::Get().GetFirstActiveMovieSceneCapture());
36 Возвращает Capture ? Cast<UMovieSceneAudioCaptureProtocolBase>(Capture->GetAudioCaptureProtocol()) : nullptr
```

<a id="sym-1476800"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureModule.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY(LogMovieSceneCapture)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1476801"></a>

## FMovieSceneCaptureModule::IsStereoAllowed

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureModule.cpp, строка 33 · function

```
bool FMovieSceneCaptureModule::IsStereoAllowed()
```

AST · строки 33–36

```
35 Возвращает bStereoAllowed
```

<a id="sym-1476802"></a>

## FMovieSceneCaptureModule::StartupModule

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureModule.cpp, строка 38 · function

```
void FMovieSceneCaptureModule::StartupModule()
```

AST · строки 38–44

```
40 Записывает в bStereoAllowed значение false
42 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FMovieSceneCaptureModule::PreExit)
43 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.AddRaw(this, &FMovieSceneCaptureModule::OnPostLoadMap )
```

<a id="sym-1476803"></a>

## FMovieSceneCaptureModule::PreExit

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureModule.cpp, строка 46 · function

```
void FMovieSceneCaptureModule::PreExit()
```

AST · строки 46–49

```
48 Вызывает FActiveMovieSceneCaptures::Get().Shutdown()
```

<a id="sym-1476804"></a>

## FMovieSceneCaptureModule::OnPostLoadMap

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureModule.cpp, строка 51 · function

```
void FMovieSceneCaptureModule::OnPostLoadMap(UWorld *)
```

AST · строки 51–70

```
53 Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
54 Если (GameEngine && StartupMovieCaptureHandle.IsValid())
56   Если (!GameEngine->SceneViewport->GetClient()->GetWorld())
59     Вызывает FPlatformMisc::RequestExit(false, TEXT("FMovieSceneCaptureModule::OnPostLoadMap"))
61   Иначе
63     Объявляет — IMovieSceneCaptureInterface* StartupCaptureInterface = RetrieveMovieSceneInterface(StartupMovieCaptureHandle);
64     Вызывает StartupCaptureInterface->Initialize(GameEngine->SceneViewport.ToSharedRef())
68 Записывает в StartupMovieCaptureHandle значение FMovieSceneCaptureHandle()
69 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.RemoveAll(this)
```

<a id="sym-1476805"></a>

## FMovieSceneCaptureModule::PreUnloadCallback

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureModule.cpp, строка 72 · function

```
void FMovieSceneCaptureModule::PreUnloadCallback()
```

Передаёт управление DestroyAllActiveCaptures без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает DestroyAllActiveCaptures()
```

<a id="sym-1476806"></a>

## FMovieSceneCaptureModule::InitializeFromCommandLine

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureModule.cpp, строка 77 · function

```
IMovieSceneCaptureInterface * FMovieSceneCaptureModule::InitializeFromCommandLine()
```

AST · строки 77–200

```
79 Если (GIsEditor)
81   Возвращает nullptr
84 Если (FParse::Param(FCommandLine::Get(), TEXT("EmulateStereo")))
86   Записывает в bStereoAllowed значение true
89 Объявляет — FString TypeName;
90 Если ( FParse::Value( FCommandLine::Get(), TEXT( "-MovieSceneCaptureType=" ), TypeName ) )
95 Объявляет — FString ManifestPath;
96 Если (!FParse::Value(FCommandLine::Get(), TEXT("-MovieSceneCaptureManifest="), ManifestPath) || ManifestPath.IsEmpty())
99   Если ( TypeName.IsEmpty() )
101     Возвращает nullptr
105 Объявляет — UMovieSceneCapture* Capture = nullptr;
106 Если ( !ManifestPath.IsEmpty() )
108   Объявляет — FString Json;
109   Если (FFileHelper::LoadFileToString(Json, *ManifestPath))
111     Объявляет — TSharedPtr<FJsonObject> RootObject;
112     Объявляет — TSharedRef<TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(Json);
113     Если (FJsonSerializer::Deserialize(JsonReader, RootObject) && RootObject.IsValid())
115       Объявляет — auto TypeField = RootObject->TryGetField(TEXT("Type"));
116       Если (!TypeField.IsValid())
118         Возвращает nullptr
121       Записывает в TypeName значение TypeField->AsString()
122       Объявляет — UClass* Class = FindObject<UClass>(nullptr, *TypeName);
123       Если (!Class)
125         Объявляет — const FCoreRedirect* ValueRedirect = nullptr;
126         Объявляет — FCoreRedirectObjectName NewRedirectName;
128         Если (FCoreRedirects::RedirectNameAndValues(ECoreRedirectFlags::Type_Class, TypeName, NewRedirectName, &ValueRedirect))
130           Записывает в Class значение FindObject<UClass>(nullptr, *NewRedirectName.ToString())
133         Если (!Class)
135           Возвращает nullptr
139       Записывает в Capture значение NewObject<UMovieSceneCapture>(GetTransientPackage(), Class)
140       Если (!Capture)
142         Возвращает nullptr
145       Объявляет — auto DataField = RootObject->TryGetField(TEXT("Data"));
146       Если (!DataField.IsValid())
148         Возвращает nullptr
151       Если (!FJsonObjectConverter::JsonAttributesToUStruct(DataField->AsObject()->Values, Class, Capture, 0, 0))
153         Возвращает nullptr
156       Объявляет — TSharedPtr<FJsonValue> AdditionalDataField = RootObject->TryGetField(TEXT("AdditionalData"));
157       Если (AdditionalDataField.IsValid())
159         Вызывает Capture->DeserializeJson(*AdditionalDataField->AsObject())
164 Иначе
164   Если ( !TypeName.IsEmpty() )
166     Объявляет — UClass* Class = FindObject<UClass>( nullptr, *TypeName );
167     Если ( !Class )
169       Объявляет — const FCoreRedirect* ValueRedirect = nullptr;
170       Объявляет — FCoreRedirectObjectName NewRedirectName;
172       Если (FCoreRedirects::RedirectNameAndValues(ECoreRedirectFlags::Type_Class, TypeName, NewRedirectName, &ValueRedirect))
174         Записывает в Class значение FindObject<UClass>(nullptr, *NewRedirectName.ToString())
177       Если (!Class)
179         Возвращает nullptr
183     Записывает в Capture значение NewObject<UMovieSceneCapture>( GetTransientPackage(), Class )
184     Если ( !Capture )
186       Возвращает nullptr
190 Вызывает check( Capture != nullptr )
191 Записывает в StartupMovieCaptureHandle значение Capture->GetHandle()
193 Вызывает FActiveMovieSceneCaptures::Get().Add( Capture )
195 Вызывает Capture->OnCaptureFinished().AddLambda([]{ FPlatformMisc::RequestExit(false, TEXT("FMovieSceneCaptureModule::InitializeFromCommandLine")); })
199 Возвращает Capture
```

<a id="sym-1476807"></a>

## FMovieSceneCaptureModule::InitializeFromCommandLine::__anonf929304c0102

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureModule.cpp, строка 195 · function

```
FMovieSceneCaptureModule::InitializeFromCommandLine::__anonf929304c0102
```

Лямбда AST · строки 195–197

```
195 Захват лямбды — []
196 Вызывает FPlatformMisc::RequestExit(false, TEXT("FMovieSceneCaptureModule::InitializeFromCommandLine"))
```

<a id="sym-1476808"></a>

## FMovieSceneCaptureModule::CreateMovieSceneCapture

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureModule.cpp, строка 202 · function

```
IMovieSceneCaptureInterface * FMovieSceneCaptureModule::CreateMovieSceneCapture(TSharedPtr<FSceneViewport> InSceneViewport)
```

AST · строки 202–208

```
204 Объявляет — UMovieSceneCapture* Capture = NewObject<UMovieSceneCapture>(GetTransientPackage());
205 Вызывает Capture->Initialize(InSceneViewport)
206 Вызывает Capture->StartCapture()
207 Возвращает Capture
```

<a id="sym-1476809"></a>

## FMovieSceneCaptureModule::RetrieveMovieSceneInterface

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureModule.cpp, строка 210 · function

```
IMovieSceneCaptureInterface * FMovieSceneCaptureModule::RetrieveMovieSceneInterface(FMovieSceneCaptureHandle Handle)
```

AST · строки 210–220

```
212 Перебор — for (auto* Existing : FActiveMovieSceneCaptures::Get().GetActiveCaptures())
214   Если (Existing->GetHandle() == Handle)
216     Возвращает Existing
219 Возвращает nullptr
```

<a id="sym-1476810"></a>

## FMovieSceneCaptureModule::GetFirstActiveMovieSceneCapture

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureModule.cpp, строка 222 · function

```
IMovieSceneCaptureInterface * FMovieSceneCaptureModule::GetFirstActiveMovieSceneCapture()
```

AST · строки 222–230

```
224 Если (const TArray<UMovieSceneCapture*>& ActiveCaptures = FActiveMovieSceneCaptures::Get().GetActiveCaptures(); ActiveCaptures.Num() > 0)
226   Возвращает ActiveCaptures[0]
229 Возвращает nullptr
```

<a id="sym-1476811"></a>

## FMovieSceneCaptureModule::DestroyMovieSceneCapture

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureModule.cpp, строка 232 · function

```
void FMovieSceneCaptureModule::DestroyMovieSceneCapture(FMovieSceneCaptureHandle Handle)
```

AST · строки 232–242

```
234 Перебор — for (auto* Existing : FActiveMovieSceneCaptures::Get().GetActiveCaptures())
236   Если (Existing->GetHandle() == Handle)
238     Вызывает Existing->Close()
239     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1476812"></a>

## FMovieSceneCaptureModule::DestroyAllActiveCaptures

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureModule.cpp, строка 244 · function

```
void FMovieSceneCaptureModule::DestroyAllActiveCaptures()
```

AST · строки 244–248

```
246 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
247 Вызывает PreExit()
```

<a id="sym-1476813"></a>

## UMovieSceneCaptureProtocolBase::UMovieSceneCaptureProtocolBase

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureProtocolBase.cpp, строка 16 · function

```
UMovieSceneCaptureProtocolBase::UMovieSceneCaptureProtocolBase(const FObjectInitializer & ObjInit)
```

AST · строки 16–24

```
17 Инициализирует — : Super(ObjInit)
19 Записывает в State значение EMovieSceneCaptureProtocolState::Idle
20 Записывает в CaptureHost значение nullptr
22 Записывает в bFrameRequested[0] значение false
23 Записывает в bFrameRequested[1] значение false
```

<a id="sym-1476814"></a>

## UMovieSceneCaptureProtocolBase::Setup

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureProtocolBase.cpp, строка 26 · function

```
bool UMovieSceneCaptureProtocolBase::Setup(const FCaptureProtocolInitSettings & InSettings,const ICaptureProtocolHost * Host)
```

AST · строки 26–51

```
28 Записывает в InitSettings значение InSettings
29 Записывает в CaptureHost значение Host
31 Выбор ветви — switch (State)
33   Ветка EMovieSceneCaptureProtocolState::Capturing
34     Вызывает BeginFinalize()
36   Ветка EMovieSceneCaptureProtocolState::Finalizing
37     Вызывает Finalize()
39   Ветка default
40     Выходит из ближайшего цикла или switch — break;
43 Записывает в State значение EMovieSceneCaptureProtocolState::Idle
44 Если (!SetupImpl())
46   Возвращает false
49 Записывает в State значение EMovieSceneCaptureProtocolState::Initialized
50 Возвращает true
```

<a id="sym-1476815"></a>

## UMovieSceneCaptureProtocolBase::GetWorld

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureProtocolBase.cpp, строка 53 · function

```
UWorld * UMovieSceneCaptureProtocolBase::GetWorld() const
```

AST · строки 53–66

```
55 Если (InitSettings.IsSet() && InitSettings->SceneViewport != nullptr && InitSettings->SceneViewport->GetClient() != nullptr)
58   Возвращает InitSettings->SceneViewport->GetClient()->GetWorld()
65 Возвращает nullptr
```

<a id="sym-1476816"></a>

## UMovieSceneCaptureProtocolBase::WarmUp

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureProtocolBase.cpp, строка 68 · function

```
void UMovieSceneCaptureProtocolBase::WarmUp()
```

AST · строки 68–80

```
70 Если (State == EMovieSceneCaptureProtocolState::Capturing)
72   Вызывает PauseCaptureImpl()
75 Если (State == EMovieSceneCaptureProtocolState::Capturing || State == EMovieSceneCaptureProtocolState::Initialized)
77   Записывает в State значение EMovieSceneCaptureProtocolState::Initialized
78   Вызывает WarmUpImpl()
```

<a id="sym-1476817"></a>

## UMovieSceneCaptureProtocolBase::StartCapture

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureProtocolBase.cpp, строка 82 · function

```
bool UMovieSceneCaptureProtocolBase::StartCapture()
```

AST · строки 82–103

```
84 Если (State == EMovieSceneCaptureProtocolState::Idle)
86   Возвращает false
88 Иначе
88   Если (State == EMovieSceneCaptureProtocolState::Capturing)
90     Возвращает true
93 Вызывает ensure(State == EMovieSceneCaptureProtocolState::Initialized)
95 Записывает в State значение EMovieSceneCaptureProtocolState::Capturing
97 Если (!StartCaptureImpl())
99   Записывает в State значение EMovieSceneCaptureProtocolState::Initialized
100   Возвращает false
102 Возвращает true
```

<a id="sym-1476818"></a>

## UMovieSceneCaptureProtocolBase::CaptureFrame

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureProtocolBase.cpp, строка 105 · function

```
void UMovieSceneCaptureProtocolBase::CaptureFrame(const FFrameMetrics & FrameMetrics)
```

AST · строки 105–112

```
107 Если (State == EMovieSceneCaptureProtocolState::Capturing)
109   Записывает в bFrameRequested[GFrameCounter % 2] значение true
110   Вызывает CaptureFrameImpl(FrameMetrics)
```

<a id="sym-1476819"></a>

## UMovieSceneCaptureProtocolBase::HasFinishedProcessing

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureProtocolBase.cpp, строка 114 · function

```
bool UMovieSceneCaptureProtocolBase::HasFinishedProcessing() const
```

AST · строки 114–117

```
116 Возвращает bFrameRequested[GFrameCounter % 2] == false && HasFinishedProcessingImpl()
```

<a id="sym-1476820"></a>

## UMovieSceneCaptureProtocolBase::PreTick

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureProtocolBase.cpp, строка 119 · function

```
void UMovieSceneCaptureProtocolBase::PreTick()
```

AST · строки 119–125

```
122 Записывает в bFrameRequested[(GFrameCounter + 1) % 2] значение false
124 Вызывает PreTickImpl()
```

<a id="sym-1476821"></a>

## UMovieSceneCaptureProtocolBase::Tick

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureProtocolBase.cpp, строка 127 · function

```
void UMovieSceneCaptureProtocolBase::Tick()
```

Передаёт управление TickImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает TickImpl()
```

<a id="sym-1476822"></a>

## UMovieSceneCaptureProtocolBase::BeginFinalize

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureProtocolBase.cpp, строка 132 · function

```
void UMovieSceneCaptureProtocolBase::BeginFinalize()
```

AST · строки 132–146

```
134 Если (State == EMovieSceneCaptureProtocolState::Idle)
136   Завершает вызов без значения
139 Если (State == EMovieSceneCaptureProtocolState::Capturing)
141   Вызывает PauseCaptureImpl()
144 Записывает в State значение EMovieSceneCaptureProtocolState::Finalizing
145 Вызывает BeginFinalizeImpl()
```

<a id="sym-1476823"></a>

## UMovieSceneCaptureProtocolBase::Finalize

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureProtocolBase.cpp, строка 148 · function

```
void UMovieSceneCaptureProtocolBase::Finalize()
```

AST · строки 148–160

```
150 Если (State != EMovieSceneCaptureProtocolState::Finalizing)
152   Вызывает BeginFinalize()
155 Если (State == EMovieSceneCaptureProtocolState::Finalizing)
157   Записывает в State значение EMovieSceneCaptureProtocolState::Idle
158   Вызывает FinalizeImpl()
```

<a id="sym-1476824"></a>

## UMovieSceneCaptureProtocolBase::AddFormatMappings

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureProtocolBase.cpp, строка 162 · function

```
void UMovieSceneCaptureProtocolBase::AddFormatMappings(TMap<FString,FStringFormatArg> & FormatMappings) const
```

Передаёт управление AddFormatMappingsImpl с аргументами FormatMappings. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает AddFormatMappingsImpl(FormatMappings)
```

<a id="sym-1476825"></a>

## UMovieSceneCaptureProtocolBase::OnReleaseConfig

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureProtocolBase.cpp, строка 167 · function

```
void UMovieSceneCaptureProtocolBase::OnReleaseConfig(FMovieSceneCaptureSettings & InSettings)
```

Передаёт управление OnReleaseConfigImpl с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает OnReleaseConfigImpl(InSettings)
```

<a id="sym-1476826"></a>

## UMovieSceneCaptureProtocolBase::OnLoadConfig

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureProtocolBase.cpp, строка 172 · function

```
void UMovieSceneCaptureProtocolBase::OnLoadConfig(FMovieSceneCaptureSettings & InSettings)
```

Передаёт управление OnLoadConfigImpl с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает OnLoadConfigImpl(InSettings)
```

<a id="sym-1476827"></a>

## UMovieSceneCaptureProtocolBase::CanWriteToFile

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureProtocolBase.cpp, строка 177 · function

```
bool UMovieSceneCaptureProtocolBase::CanWriteToFile(const TCHAR * InFilename,bool bOverwriteExisting) const
```

Возвращает результат CanWriteToFileImpl с аргументами InFilename, bOverwriteExisting. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает CanWriteToFileImpl(InFilename, bOverwriteExisting)
```

<a id="sym-1476828"></a>

## UMovieSceneCaptureProtocolBase::CanWriteToFileImpl

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureProtocolBase.cpp, строка 182 · function

```
bool UMovieSceneCaptureProtocolBase::CanWriteToFileImpl(const TCHAR * InFilename,bool bOverwriteExisting) const
```

AST · строки 182–185

```
184 Возвращает bOverwriteExisting || IFileManager::Get().FileSize(InFilename) == -1
```

<a id="sym-1476829"></a>

## FCaptureProtocolInitSettings::FromSlateViewport

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureProtocolBase.cpp, строка 187 · function

```
FCaptureProtocolInitSettings FCaptureProtocolInitSettings::FromSlateViewport(TSharedRef<FSceneViewport> InSceneViewport)
```

AST · строки 187–203

```
189 Объявляет — FCaptureProtocolInitSettings Settings;
190 Записывает в Settings.SceneViewport значение InSceneViewport
191 Записывает в Settings.DesiredSize значение InSceneViewport->GetSize()
194 Если (Settings.DesiredSize == FIntPoint::ZeroValue)
196   Записывает в Settings.DesiredSize.X значение GSystemResolution.ResX
197   Записывает в Settings.DesiredSize.Y значение GSystemResolution.ResY
198   Вызывает InSceneViewport->SetViewportSize(Settings.DesiredSize.X, Settings.DesiredSize.Y)
202 Возвращает Settings
```

<a id="sym-1476830"></a>

## UMovieSceneCaptureProtocolBase::EnsureFileWritableImpl

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureProtocolBase.cpp, строка 205 · function

```
void UMovieSceneCaptureProtocolBase::EnsureFileWritableImpl(const FString & File) const
```

AST · строки 205–224

```
207 Объявляет — FString Directory = FPaths::GetPath(File);
209 Если (!IFileManager::Get().DirectoryExists(*Directory))
211   Вызывает IFileManager::Get().MakeDirectory(*Directory)
214 Если (CaptureHost->GetSettings().bOverwriteExisting)
217   Цикл с условием — while (IFileManager::Get().FileSize(*File) != -1 && !FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*File))
220     Объявляет — FText MessageText = FText::Format(LOCTEXT("UnableToRemoveFile_Format", "The destination file '{0}' could not be deleted because it's in use by another application.\n\nPlease close this application before continuing."), FText::FromString(File));
221     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *MessageText.ToString(), *LOCTEXT("UnableToRemoveFile", "Unable to remove file").ToString())
```

<a id="sym-1476831"></a>

## UMovieSceneCaptureProtocolBase::GenerateFilenameImpl

Source/Runtime/MovieSceneCapture/Private/MovieSceneCaptureProtocolBase.cpp, строка 226 · function

```
FString UMovieSceneCaptureProtocolBase::GenerateFilenameImpl(const FFrameMetrics & FrameMetrics,const TCHAR * Extension,const FString * NameFormatString) const
```

AST · строки 226–258

```
228 Объявляет — FString OutputDirectoryPath = CaptureHost->GetSettings().OutputDirectory.Path;
229 Вызывает FPaths::NormalizeFilename(OutputDirectoryPath)
231 Если (!NameFormatString)
233   Записывает в NameFormatString значение &CaptureHost->GetSettings().OutputFormat
236 Объявляет — const FString BaseFilename = CaptureHost->ResolveFileFormat(OutputDirectoryPath, FrameMetrics) / CaptureHost->ResolveFileFormat(*NameFormatString, FrameMetrics);
238 Объявляет — FString ThisTry = BaseFilename + Extension;
240 Если (CanWriteToFile(*ThisTry, CaptureHost->GetSettings().bOverwriteExisting))
242   Возвращает ThisTry
245 Объявляет — int32 DuplicateIndex = 2;
246 Цикл — for (;;)
248   Записывает в ThisTry значение BaseFilename + FString::Printf(TEXT("_(%d)"), DuplicateIndex) + Extension
251   Если (CanWriteToFile(*ThisTry, CaptureHost->GetSettings().bOverwriteExisting))
253     Возвращает ThisTry
256   Операция — ++DuplicateIndex
```

<a id="sym-1476832"></a>

## FCaptureProtocolFrameData::FCaptureProtocolFrameData

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 26 · function

```
FCaptureProtocolFrameData::FCaptureProtocolFrameData(const FFrameMetrics & InMetrics)
```

AST · строки 26–28

```
27 Инициализирует — : Metrics(InMetrics)
28 Пустое тело функции.
```

<a id="sym-1476833"></a>

## FCallPixelHandler_GameThread::Dispatch

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 34 · function

```
void FCallPixelHandler_GameThread::Dispatch(const FCapturedPixelsID & InStreamID,const FFrameMetrics & InFrameMetrics,const FCapturedPixels & InPixels,TWeakObjectPtr<UUserDefinedCaptureProtocol> InWeakProtocol)
```

AST · строки 34–50

```
36 Объявляет — FCallPixelHandler_GameThread Functor;
37 Записывает в Functor.Pixels значение InPixels
38 Записывает в Functor.FrameMetrics значение InFrameMetrics
39 Записывает в Functor.StreamID значение InStreamID
40 Записывает в Functor.WeakProtocol значение InWeakProtocol
42 Если (!IsInGameThread())
44   Вызывает AsyncTask(ENamedThreads::GameThread, MoveTemp(Functor))
46 Иначе
48   Вызывает Functor()
```

<a id="sym-1476834"></a>

## FCallPixelHandler_GameThread::operator ()

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 52 · function

```
void FCallPixelHandler_GameThread::operator ()()
```

AST · строки 52–61

```
54 Вызывает check(IsInGameThread())
56 Объявляет — UUserDefinedCaptureProtocol* Protocol = WeakProtocol.Get();
57 Если (Protocol)
59   Вызывает Protocol->OnPixelsReceivedImpl(Pixels, StreamID, FrameMetrics)
```

<a id="sym-1476835"></a>

## FCapturedPixelsID::ToString

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 75 · function

```
FString FCapturedPixelsID::ToString() const
```

AST · строки 75–93

```
77 Объявляет — FString Name;
78 Перебор — for (const TTuple<FName, FName>& Pair : Identifiers)
80   Если (Name.Len() > 0)
82     Обновляет Name операцией += с TEXT(",")
85   Обновляет Name операцией += с Pair.Key.ToString()
86   Если (Pair.Value != NAME_None)
88     Обновляет Name операцией += с TEXT(":")
89     Обновляет Name операцией += с Pair.Value.ToString()
92 Возвращает Name.Len() > 0 ? Name : TEXT("<none>")
```

<a id="sym-1476836"></a>

## UUserDefinedCaptureProtocol::UUserDefinedCaptureProtocol

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 96 · function

```
UUserDefinedCaptureProtocol::UUserDefinedCaptureProtocol(const FObjectInitializer & ObjInit)
```

AST · строки 96–102

```
97 Инициализирует — : Super(ObjInit) , World(nullptr) , NumOutstandingOperations(0)
101 Записывает в CurrentStreamID значение nullptr
```

<a id="sym-1476837"></a>

## UUserDefinedCaptureProtocol::PreTickImpl

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 104 · function

```
void UUserDefinedCaptureProtocol::PreTickImpl()
```

Передаёт управление OnPreTick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает OnPreTick()
```

<a id="sym-1476838"></a>

## UUserDefinedCaptureProtocol::TickImpl

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 109 · function

```
void UUserDefinedCaptureProtocol::TickImpl()
```

AST · строки 109–128

```
111 Вызывает OnTick()
114 Если (FinalPixelsFrameGrabber.IsValid())
116   Объявляет — TArray<FCapturedFrameData> CapturedFrames = FinalPixelsFrameGrabber->GetCapturedFrames();
118   Перебор — for (FCapturedFrameData& Frame : CapturedFrames)
121     Объявляет — FCapturedPixels CapturedPixels { MakeShared<TImagePixelData<FColor>, ESPMode::ThreadSafe>( Frame.BufferSize, TArray64<FColor>(MoveTemp(Frame.ColorBuffer) ) ) };
122     Объявляет — FFrameMetrics CapturedMetrics = static_cast<FCaptureProtocolFrameData*>(Frame.Payload.Get())->Metrics;
125     Вызывает OnPixelsReceivedImpl(CapturedPixels, FinalPixelsID, CapturedMetrics)
```

<a id="sym-1476839"></a>

## UUserDefinedCaptureProtocol::SetupImpl

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 130 · function

```
bool UUserDefinedCaptureProtocol::SetupImpl()
```

AST · строки 130–161

```
132 Если (FViewportClient* Client = InitSettings->SceneViewport->GetClient())
134   Записывает в World значение Client->GetWorld()
136 Иначе
138   Записывает в World значение nullptr
141 Объявляет — int32 PreviousPlayInEditorID = UE::GetPlayInEditorID();
143 Если (World)
145   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
147     Если (World == Context.World())
149       Вызывает UE::SetPlayInEditorID(Context.PIEInstance)
155 Вызывает FinalPixelsFrameGrabber.Reset(new FFrameGrabber(InitSettings->SceneViewport.ToSharedRef(), InitSettings->DesiredSize, PF_B8G8R8A8, 3))
156 Объявляет — const bool bSuccess = OnSetup();
158 Вызывает UE::SetPlayInEditorID(PreviousPlayInEditorID)
160 Возвращает bSuccess
```

<a id="sym-1476840"></a>

## UUserDefinedCaptureProtocol::WarmUpImpl

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 163 · function

```
void UUserDefinedCaptureProtocol::WarmUpImpl()
```

Передаёт управление OnWarmUp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает OnWarmUp()
```

<a id="sym-1476841"></a>

## UUserDefinedCaptureProtocol::StartCaptureImpl

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 168 · function

```
bool UUserDefinedCaptureProtocol::StartCaptureImpl()
```

AST · строки 168–172

```
170 Вызывает OnStartCapture()
171 Возвращает true
```

<a id="sym-1476842"></a>

## UUserDefinedCaptureProtocol::StartCapturingFinalPixels

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 174 · function

```
void UUserDefinedCaptureProtocol::StartCapturingFinalPixels(const FCapturedPixelsID & StreamID)
```

AST · строки 174–181

```
176 Если (FinalPixelsFrameGrabber.IsValid() && GetState() == EMovieSceneCaptureProtocolState::Capturing && !FinalPixelsFrameGrabber->IsCapturingFrames())
178   Записывает в FinalPixelsID значение StreamID
179   Вызывает FinalPixelsFrameGrabber->StartCapturingFrames()
```

<a id="sym-1476843"></a>

## UUserDefinedCaptureProtocol::StopCapturingFinalPixels

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 183 · function

```
void UUserDefinedCaptureProtocol::StopCapturingFinalPixels()
```

AST · строки 183–189

```
185 Если (FinalPixelsFrameGrabber.IsValid() && GetState() == EMovieSceneCaptureProtocolState::Capturing && FinalPixelsFrameGrabber->IsCapturingFrames())
187   Вызывает FinalPixelsFrameGrabber->StopCapturingFrames()
```

<a id="sym-1476844"></a>

## UUserDefinedCaptureProtocol::BeginFinalizeImpl

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 191 · function

```
void UUserDefinedCaptureProtocol::BeginFinalizeImpl()
```

AST · строки 191–196

```
193 Вызывает StopCapturingFinalPixels()
195 Вызывает OnBeginFinalize()
```

<a id="sym-1476845"></a>

## UUserDefinedCaptureProtocol::HasFinishedProcessingImpl

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 198 · function

```
bool UUserDefinedCaptureProtocol::HasFinishedProcessingImpl() const
```

AST · строки 198–212

```
200 Если (NumOutstandingOperations != 0)
202   Возвращает false
206 Если (FinalPixelsFrameGrabber.IsValid() && FinalPixelsFrameGrabber->HasOutstandingFrames())
208   Возвращает false
211 Возвращает OnCanFinalize()
```

<a id="sym-1476846"></a>

## UUserDefinedCaptureProtocol::FinalizeImpl

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 214 · function

```
void UUserDefinedCaptureProtocol::FinalizeImpl()
```

AST · строки 214–223

```
216 Если (FinalPixelsFrameGrabber.IsValid())
218   Вызывает FinalPixelsFrameGrabber->Shutdown()
219   Вызывает FinalPixelsFrameGrabber.Reset()
222 Вызывает OnFinalize()
```

<a id="sym-1476847"></a>

## UUserDefinedCaptureProtocol::CaptureFrameImpl

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 225 · function

```
void UUserDefinedCaptureProtocol::CaptureFrameImpl(const FFrameMetrics & InFrameMetrics)
```

AST · строки 225–236

```
227 Записывает в CachedFrameMetrics значение InFrameMetrics
229 Если (FinalPixelsFrameGrabber.IsValid() && FinalPixelsFrameGrabber->IsCapturingFrames())
231   Вызывает ReportOutstandingWork(1)
232   Вызывает FinalPixelsFrameGrabber->CaptureThisFrame(MakeShared<FCaptureProtocolFrameData, ESPMode::ThreadSafe>(CachedFrameMetrics))
235 Вызывает OnCaptureFrame()
```

<a id="sym-1476848"></a>

## UUserDefinedCaptureProtocol::ResolveBuffer

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 238 · function

```
void UUserDefinedCaptureProtocol::ResolveBuffer(UTexture * Buffer,const FCapturedPixelsID & StreamID)
```

AST · строки 238–261

```
240 Если (!IsCapturing())
242   Вызывает FFrame::KismetExecutionMessage(TEXT("Capture protocol is not currently capturing frames."), ELogVerbosity::Error)
243   Завершает вызов без значения
246 Объявляет — TWeakObjectPtr<UUserDefinedCaptureProtocol> WeakProtocol = MakeWeakObjectPtr(this);
247 Объявляет — FFrameMetrics FrameMetrics = CachedFrameMetrics;
250 Объявляет — auto OnPixelsReady = [StreamID, FrameMetrics, WeakProtocol](TUniquePtr<FImagePixelData>&& PixelData) { FCapturedPixels CapturedPixels = { MakeShareable(PixelData.Release()) }; FCallPixelHandler_GameThread::Dispatch(StreamID, FrameMetrics, CapturedPixels, WeakProtocol); };
257 Если (UImageWriteBlueprintLibrary::ResolvePixelData(Buffer, OnPixelsReady))
259   Вызывает ReportOutstandingWork(1)
```

<a id="sym-1476849"></a>

## UUserDefinedCaptureProtocol::ResolveBuffer::__anon83b4f7180102

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 251 · function

```
UUserDefinedCaptureProtocol::ResolveBuffer::__anon83b4f7180102(TUniquePtr<FImagePixelData>&& PixelData)
```

Лямбда AST · строки 251–254

```
250 Захват лямбды — [StreamID, FrameMetrics, WeakProtocol]
252 Объявляет — FCapturedPixels CapturedPixels = { MakeShareable(PixelData.Release()) };
253 Вызывает FCallPixelHandler_GameThread::Dispatch(StreamID, FrameMetrics, CapturedPixels, WeakProtocol)
```

<a id="sym-1476850"></a>

## UUserDefinedCaptureProtocol::OnPixelsReceivedImpl

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 263 · function

```
void UUserDefinedCaptureProtocol::OnPixelsReceivedImpl(const FCapturedPixels & Pixels,const FCapturedPixelsID & StreamID,FFrameMetrics FrameMetrics)
```

AST · строки 263–270

```
265 Операция — --NumOutstandingOperations
266 Если (Pixels.ImageData->IsDataWellFormed())
268   Вызывает OnPixelsReceived(Pixels, StreamID, FrameMetrics)
```

<a id="sym-1476851"></a>

## UUserDefinedCaptureProtocol::GenerateFilename

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 272 · function

```
FString UUserDefinedCaptureProtocol::GenerateFilename(const FFrameMetrics & InFrameMetrics) const
```

AST · строки 272–283

```
274 Если (!CaptureHost)
276   Вызывает FFrame::KismetExecutionMessage(TEXT("Capture protocol is not currently set up to generate filenames."), ELogVerbosity::Error)
277   Возвращает FString()
280 Объявляет — FString Filename = Super::GenerateFilenameImpl(InFrameMetrics, TEXT(""));
281 Вызывает EnsureFileWritableImpl(Filename)
282 Возвращает Filename
```

<a id="sym-1476852"></a>

## UUserDefinedCaptureProtocol::AddFormatMappingsImpl

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 285 · function

```
void UUserDefinedCaptureProtocol::AddFormatMappingsImpl(TMap<FString,FStringFormatArg> & FormatMappings) const
```

AST · строки 285–301

```
287 Если (CurrentStreamID)
289   Перебор — for (const TTuple<FName, FName>& Pair : CurrentStreamID->Identifiers)
291     Если (Pair.Value == NAME_None)
293       Вызывает FormatMappings.Add(Pair.Key.ToString(), FString())
295     Иначе
297       Вызывает FormatMappings.Add(Pair.Key.ToString(), Pair.Value.ToString())
```

<a id="sym-1476853"></a>

## UUserDefinedCaptureProtocol::ReportOutstandingWork

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 303 · function

```
void UUserDefinedCaptureProtocol::ReportOutstandingWork(int32 NumNewOperations)
```

AST · строки 303–306

```
305 Обновляет NumOutstandingOperations операцией += с NumNewOperations
```

<a id="sym-1476854"></a>

## UUserDefinedImageCaptureProtocol::UUserDefinedImageCaptureProtocol

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 308 · function

```
UUserDefinedImageCaptureProtocol::UUserDefinedImageCaptureProtocol(const FObjectInitializer & ObjInit)
```

AST · строки 308–313

```
309 Инициализирует — : Super(ObjInit) , Format(EDesiredImageFormat::EXR) , bEnableCompression(false) , CompressionQuality(100)
313 Пустое тело функции.
```

<a id="sym-1476855"></a>

## UUserDefinedImageCaptureProtocol::OnReleaseConfigImpl

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 315 · function

```
void UUserDefinedImageCaptureProtocol::OnReleaseConfigImpl(FMovieSceneCaptureSettings & InSettings)
```

AST · строки 315–319

```
318 Записывает в InSettings.OutputFormat значение InSettings.OutputFormat.Replace(TEXT(".{frame}"), TEXT(""))
```

<a id="sym-1476856"></a>

## UUserDefinedImageCaptureProtocol::OnLoadConfigImpl

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 321 · function

```
void UUserDefinedImageCaptureProtocol::OnLoadConfigImpl(FMovieSceneCaptureSettings & InSettings)
```

AST · строки 321–334

```
323 Объявляет — FString OutputFormat = InSettings.OutputFormat;
326 Объявляет — bool bHasFrameFormat = OutputFormat.Contains(TEXT("{frame}")) || OutputFormat.Contains(TEXT("{shot_frame}"));
327 Если (!bHasFrameFormat)
329   Вызывает OutputFormat.Append(TEXT(".{frame}"))
331   Записывает в InSettings.OutputFormat значение OutputFormat
332   Вызывает UE_LOGF(LogMovieSceneCapture, Display, "Automatically appended .{frame} to the format string as specified format string did not provide a way to differentiate between frames via {frame} or {shot_frame}!")
```

<a id="sym-1476857"></a>

## UUserDefinedImageCaptureProtocol::GenerateFilename

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 336 · function

```
FString UUserDefinedImageCaptureProtocol::GenerateFilename(const FFrameMetrics & InFrameMetrics) const
```

AST · строки 336–360

```
338 Если (!CaptureHost)
340   Вызывает FFrame::KismetExecutionMessage(TEXT("Capture protocol is not currently set up to generate filenames."), ELogVerbosity::Error)
341   Возвращает FString()
344 Объявляет — const TCHAR* Extension = TEXT("");
345 Выбор ветви — switch (Format)
347   Ветка EDesiredImageFormat::BMP
347     Записывает в Extension значение TEXT(".bmp")
347     Выходит из ближайшего цикла или switch — break;
348   Ветка EDesiredImageFormat::PNG
348     Записывает в Extension значение TEXT(".png")
348     Выходит из ближайшего цикла или switch — break;
349   Ветка EDesiredImageFormat::JPG
349     Записывает в Extension значение TEXT(".jpg")
349     Выходит из ближайшего цикла или switch — break;
351   Ветка EDesiredImageFormat::EXR
352   Ветка default
353     Записывает в Extension значение TEXT(".exr")
354     Выходит из ближайшего цикла или switch — break;
357 Объявляет — FString Filename = GenerateFilenameImpl(InFrameMetrics, Extension);
358 Вызывает EnsureFileWritableImpl(Filename)
359 Возвращает Filename
```

<a id="sym-1476858"></a>

## UUserDefinedImageCaptureProtocol::GenerateFilenameForCurrentFrame

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 362 · function

```
FString UUserDefinedImageCaptureProtocol::GenerateFilenameForCurrentFrame()
```

Возвращает результат GenerateFilename с аргументами CachedFrameMetrics. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–365

```
364 Возвращает GenerateFilename(CachedFrameMetrics)
```

<a id="sym-1476859"></a>

## UUserDefinedImageCaptureProtocol::GenerateFilenameForBuffer

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 367 · function

```
FString UUserDefinedImageCaptureProtocol::GenerateFilenameForBuffer(UTexture * Buffer,const FCapturedPixelsID & StreamID)
```

AST · строки 367–393

```
369 Если (!CaptureHost)
371   Вызывает FFrame::KismetExecutionMessage(TEXT("Capture protocol is not currently set up to generate filenames."), ELogVerbosity::Error)
372   Возвращает FString()
375 Объявляет — const TCHAR* Extension = TEXT(".ext");
376 Выбор ветви — switch (Format)
378   Ветка EDesiredImageFormat::EXR
378     Записывает в Extension значение TEXT(".exr")
378     Выходит из ближайшего цикла или switch — break;
379   Ветка EDesiredImageFormat::BMP
379     Записывает в Extension значение TEXT(".bmp")
379     Выходит из ближайшего цикла или switch — break;
380   Ветка EDesiredImageFormat::PNG
380     Записывает в Extension значение TEXT(".png")
380     Выходит из ближайшего цикла или switch — break;
381   Ветка EDesiredImageFormat::JPG
381     Записывает в Extension значение TEXT(".jpg")
381     Выходит из ближайшего цикла или switch — break;
382   Ветка default
382     Выходит из ближайшего цикла или switch — break;
385 Записывает в CurrentStreamID значение &StreamID
387 Объявляет — FString Filename = GenerateFilenameImpl(CachedFrameMetrics, Extension);
388 Вызывает EnsureFileWritableImpl(Filename)
390 Записывает в CurrentStreamID значение nullptr
392 Возвращает Filename
```

<a id="sym-1476860"></a>

## UUserDefinedImageCaptureProtocol::WriteImageToDisk

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 395 · function

```
void UUserDefinedImageCaptureProtocol::WriteImageToDisk(const FCapturedPixels & PixelData,const FCapturedPixelsID & StreamID,const FFrameMetrics & FrameMetrics,bool bCopyImageData)
```

AST · строки 395–466

```
397 Если (!PixelData.ImageData.IsValid())
399   Завершает вызов без значения
401 Иначе
401   Если (PixelData.ImageData->GetBitDepth() != 8)
403     Если (Format == EDesiredImageFormat::BMP)
405       Вызывает FMessageLog("PIE") .Warning(FText::Format(LOCTEXT("InvalidBMPExport", "Unable to write the specified render target (stream '{0}' is {1}bit) as BMP. BMPs must be supplied 8bit render targets."), FText::FromString(StreamID.ToString()), FText::AsNumber(PixelData.ImageData->GetBitDepth())))
408       Завершает вызов без значения
410     Иначе
410       Если (Format == EDesiredImageFormat::JPG)
412         Вызывает FMessageLog("PIE") .Warning(FText::Format(LOCTEXT("InvalidJPGExport", "Unable to write the specified render target (stream '{0}' is {1}bit) as JPG. JPGs must be supplied 8bit render targets."), FText::FromString(StreamID.ToString()), FText::AsNumber(PixelData.ImageData->GetBitDepth())))
415         Завершает вызов без значения
419 Объявляет — TUniquePtr<FImageWriteTask> ImageTask = MakeUnique<FImageWriteTask>();
422 Записывает в CurrentStreamID значение &StreamID
424 Записывает в ImageTask->PixelData значение bCopyImageData ? PixelData.ImageData->CopyImageData() : PixelData.ImageData->MoveImageDataToNew()
425 Записывает в ImageTask->Filename значение GenerateFilename(FrameMetrics)
426 Записывает в ImageTask->Format значение ImageFormatFromDesired(Format)
427 Записывает в ImageTask->bOverwriteFile значение false
429 Записывает в CurrentStreamID значение nullptr
432 Если (PixelData.ImageData->GetType() == EImagePixelType::Color && ImageTask->Format == EImageFormat::PNG && StreamID.Identifiers.OrderIndependentCompareEqual(FinalPixelsID.Identifiers))
434   Вызывает ImageTask->AddPreProcessorToSetAlphaOpaque()
437 Если (Format == EDesiredImageFormat::EXR)
439   Записывает в ImageTask->CompressionQuality значение bEnableCompression ? (int32)EImageCompressionQuality::Default : (int32)EImageCompressionQuality::Uncompressed
441 Иначе
443   Записывает в ImageTask->CompressionQuality значение bEnableCompression ? CompressionQuality : 100
448 Объявляет — TWeakObjectPtr<UUserDefinedImageCaptureProtocol> WeakThis = this;
449 Записывает в ImageTask->OnCompleted значение [WeakThis](bool) { UUserDefinedImageCaptureProtocol* This = WeakThis.Get(); if (This) { This->OnFileWritten(); } }
459 Объявляет — IImageWriteQueue& ImageWriteQueue = FModuleManager::Get().LoadModuleChecked<IImageWriteQueueModule>("ImageWriteQueue").GetWriteQueue();
460 Объявляет — TFuture<bool> DispatchedTask = ImageWriteQueue.Enqueue(MoveTemp(ImageTask));
461 Если (DispatchedTask.IsValid())
464   Вызывает ReportOutstandingWork(1)
```

<a id="sym-1476861"></a>

## UUserDefinedImageCaptureProtocol::WriteImageToDisk::__anon83b4f7180202

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 450 · function

```
UUserDefinedImageCaptureProtocol::WriteImageToDisk::__anon83b4f7180202(bool)
```

Лямбда AST · строки 450–456

```
449 Захват лямбды — [WeakThis]
451 Объявляет — UUserDefinedImageCaptureProtocol* This = WeakThis.Get();
452 Если (This)
454   Вызывает This->OnFileWritten()
```

<a id="sym-1476862"></a>

## UUserDefinedImageCaptureProtocol::OnFileWritten

Source/Runtime/MovieSceneCapture/Private/UserDefinedCaptureProtocol.cpp, строка 468 · function

```
void UUserDefinedImageCaptureProtocol::OnFileWritten()
```

AST · строки 468–471

```
470 Операция — --NumOutstandingOperations
```

<a id="sym-1476863"></a>

## UVideoCaptureProtocol::SetupImpl

Source/Runtime/MovieSceneCapture/Private/VideoCaptureProtocol.cpp, строка 11 · function

```
bool UVideoCaptureProtocol::SetupImpl()
```

AST · строки 11–17

```
13 Ветка препроцессора — #if PLATFORM_UNIX
14   Вызывает UE_LOGF(LogInit, Warning, "Writing movies is not currently supported on Linux")
16 Возвращает Super::SetupImpl()
```

<a id="sym-1476864"></a>

## UVideoCaptureProtocol::ConditionallyCreateWriter

Source/Runtime/MovieSceneCapture/Private/VideoCaptureProtocol.cpp, строка 19 · function

```
void UVideoCaptureProtocol::ConditionallyCreateWriter()
```

AST · строки 19–65

```
21 Ветка препроцессора — #if PLATFORM_LINUX
22   Объявляет — static const TCHAR* Extension = TEXT(".unsupp");
23   Завершает вызов без значения
24   Ветка препроцессора — #else
25     Ветка препроцессора — #if PLATFORM_MAC
26       Объявляет — static const TCHAR* Extension = TEXT(".mov");
27       Ветка препроцессора — #else
28         Объявляет — static const TCHAR* Extension = TEXT(".avi");
31     Объявляет — FString VideoFilename = GenerateFilenameImpl(FFrameMetrics(), Extension);
33     Если (AVIWriters.Num() && VideoFilename == AVIWriters.Last()->Options.OutputFilename)
35       Завершает вызов без значения
38     Вызывает EnsureFileWritableImpl(VideoFilename)
41     Объявляет — FAVIWriterOptions Options;
42     Записывает в Options.OutputFilename значение MoveTemp(VideoFilename)
43     Записывает в Options.CaptureFramerateNumerator значение CaptureHost->GetCaptureFrameRate().Numerator
44     Записывает в Options.CaptureFramerateDenominator значение CaptureHost->GetCaptureFrameRate().Denominator
45     Записывает в Options.bSynchronizeFrames значение CaptureHost->GetCaptureStrategy().ShouldSynchronizeFrames()
46     Записывает в Options.Width значение InitSettings->DesiredSize.X
47     Записывает в Options.Height значение InitSettings->DesiredSize.Y
49     Если (bUseCompression)
51       Записывает в Options.CompressionQuality значение CompressionQuality / 100.f
53       Объявляет — float QualityOverride = 100.f;
54       Если (FParse::Value( FCommandLine::Get(), TEXT( "-MovieQuality=" ), QualityOverride ))
56         Записывает в Options.CompressionQuality значение FMath::Clamp(QualityOverride, 1.f, 100.f) / 100.f
59       Записывает в Options.CompressionQuality значение FMath::Clamp<float>(Options.CompressionQuality.GetValue(), 0.f, 1.f)
62     Вызывает AVIWriters.Emplace(FAVIWriter::CreateInstance(Options))
63     Вызывает AVIWriters.Last()->Initialize()
```

<a id="sym-1476865"></a>

## UVideoCaptureProtocol::GetFramePayload

Source/Runtime/MovieSceneCapture/Private/VideoCaptureProtocol.cpp, строка 73 · function

```
FFramePayloadPtr UVideoCaptureProtocol::GetFramePayload(const FFrameMetrics & FrameMetrics)
```

AST · строки 73–81

```
75 Вызывает ConditionallyCreateWriter()
77 Объявляет — TSharedRef<FVideoFrameData, ESPMode::ThreadSafe> FrameData = MakeShareable(new FVideoFrameData);
78 Записывает в FrameData->Metrics значение FrameMetrics
79 Записывает в FrameData->WriterIndex значение AVIWriters.Num() - 1
80 Возвращает FrameData
```

<a id="sym-1476866"></a>

## UVideoCaptureProtocol::ProcessFrame

Source/Runtime/MovieSceneCapture/Private/VideoCaptureProtocol.cpp, строка 83 · function

```
void UVideoCaptureProtocol::ProcessFrame(FCapturedFrameData Frame)
```

AST · строки 83–104

```
85 Объявляет — FVideoFrameData* Payload = Frame.GetPayload<FVideoFrameData>();
87 Объявляет — const int32 WriterIndex = Payload->WriterIndex;
89 Если (WriterIndex >= 0)
91   Вызывает AVIWriters[WriterIndex]->DropFrames(Payload->Metrics.NumDroppedFrames)
92   Вызывает AVIWriters[WriterIndex]->Update(Payload->Metrics.TotalElapsedTime, MoveTemp(Frame.ColorBuffer))
95   Цикл — for (int32 Index = 0; Index < Payload->WriterIndex; ++Index)
97     Объявляет — TUniquePtr<FAVIWriter>& Writer = AVIWriters[Index];
98     Если (Writer->IsCapturing())
100       Вызывает Writer->Finalize()
```

<a id="sym-1476867"></a>

## UVideoCaptureProtocol::FinalizeImpl

Source/Runtime/MovieSceneCapture/Private/VideoCaptureProtocol.cpp, строка 106 · function

```
void UVideoCaptureProtocol::FinalizeImpl()
```

AST · строки 106–119

```
108 Перебор — for (TUniquePtr<FAVIWriter>& Writer : AVIWriters)
110   Если (Writer->IsCapturing())
112     Вызывает Writer->Finalize()
116 Вызывает AVIWriters.Empty()
118 Вызывает Super::FinalizeImpl()
```

<a id="sym-1476868"></a>

## UVideoCaptureProtocol::CanWriteToFileImpl

Source/Runtime/MovieSceneCapture/Private/VideoCaptureProtocol.cpp, строка 121 · function

```
bool UVideoCaptureProtocol::CanWriteToFileImpl(const TCHAR * InFilename,bool bOverwriteExisting) const
```

AST · строки 121–140

```
126 Если (!bOverwriteExisting)
128   Перебор — for (const TUniquePtr<FAVIWriter>& Writer : AVIWriters)
130     Если (Writer->Options.OutputFilename == InFilename)
132       Возвращает true
136   Возвращает IFileManager::Get().FileSize(InFilename) == -1
139 Возвращает true
```

<a id="sym-1476869"></a>

## FViewportSurfaceReader::FViewportSurfaceReader

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 17 · prototype

```
FViewportSurfaceReader::FViewportSurfaceReader(EPixelFormat InPixelFormat,FIntPoint InBufferSize)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476714)

Комментарий исходника

```
Constructor
```

<a id="sym-1476870"></a>

## FViewportSurfaceReader::~FViewportSurfaceReader

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 20 · prototype

```
FViewportSurfaceReader::~FViewportSurfaceReader()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476715)

Комментарий исходника

```
Destructor
```

<a id="sym-1476871"></a>

## FViewportSurfaceReader::Initialize

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 23 · prototype

```
void FViewportSurfaceReader::Initialize()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476716)

Комментарий исходника

```
Initialize this reader so that it can be waited on.
```

<a id="sym-1476872"></a>

## FViewportSurfaceReader::BlockUntilAvailable

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 26 · prototype

```
void FViewportSurfaceReader::BlockUntilAvailable()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476719)

Комментарий исходника

```
Wait for this reader to become available, if it's currently in use
```

<a id="sym-1476873"></a>

## FViewportSurfaceReader::Reset

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 31 · prototype

```
void FViewportSurfaceReader::Reset()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476720)

Комментарий исходника

```
Safely resets the state of the wait event. When doing latent surface reading sometimes we may want to just bail on reading a given frame.
Should only be performed after flushing rendering commands.
```

<a id="sym-1476874"></a>

## FViewportSurfaceReader::ResolveRenderTarget

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 39 · prototype

```
void FViewportSurfaceReader::ResolveRenderTarget(FViewportSurfaceReader * RenderToReadback,const FTextureRHIRef & BackBuffer,TFunction<void (FColor *,int32,int32)> Callback)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476721)

Комментарий исходника

```
Resolve the specified viewport RHI, calling the specified callback with the result.

@param	BackBuffer		The backbuffer to resolve
@param	Callback 		Callback to call with the locked texture data. This will be called on an undefined thread.
```

<a id="sym-1476875"></a>

## FViewportSurfaceReader::GetCurrentSize

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 42 · prototype

```
FIntPoint FViewportSurfaceReader::GetCurrentSize() const
```

Комментарий исходника

```
Get the current size of the texture
```

<a id="sym-1476876"></a>

## FViewportSurfaceReader::SetCaptureRect

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 45 · function

```
void FViewportSurfaceReader::SetCaptureRect(FIntRect InCaptureRect)
```

Выполняет присваивание CaptureRect из InCaptureRect. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в CaptureRect значение InCaptureRect
```

<a id="sym-1476877"></a>

## FViewportSurfaceReader::SetWindowSize

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 48 · function

```
void FViewportSurfaceReader::SetWindowSize(FIntPoint InWindowSize)
```

Выполняет присваивание WindowSize из InWindowSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в WindowSize значение InWindowSize
```

<a id="sym-1476878"></a>

## FViewportSurfaceReader::WasEverQueued

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 50 · function

```
bool FViewportSurfaceReader::WasEverQueued() const
```

AST · строки 50–50

```
50 Возвращает bQueuedForCapture
```

<a id="sym-1476879"></a>

## FViewportSurfaceReader::Resize

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 55 · prototype

```
void FViewportSurfaceReader::Resize(uint32 Width,uint32 Height)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476717)

Комментарий исходника

```
Set up this surface to the specified width/height
```

<a id="sym-1476880"></a>

## IFramePayload::~IFramePayload

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 83 · prototype

```
IFramePayload::~IFramePayload()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1476881"></a>

## IFramePayload::OnFrameReady_RenderThread

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 89 · function

```
bool IFramePayload::OnFrameReady_RenderThread(FColor * ColorBuffer,FIntPoint BufferSize,FIntPoint TargetSize) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 89–89

```
89 Возвращает true
```

<a id="sym-1476882"></a>

## FCapturedFrameData::FCapturedFrameData

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 97 · function

```
FCapturedFrameData::FCapturedFrameData(FIntPoint InBufferSize,FFramePayloadPtr InPayload)
```

AST · строки 97–97

```
97 Инициализирует — : BufferSize(InBufferSize), Payload(MoveTemp(InPayload))
97 Пустое тело функции.
```

<a id="sym-1476883"></a>

## FCapturedFrameData::FCapturedFrameData

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 99 · function

```
FCapturedFrameData::FCapturedFrameData(FCapturedFrameData && In)
```

AST · строки 99–99

```
99 Инициализирует — : ColorBuffer(MoveTemp(In.ColorBuffer)), BufferSize(In.BufferSize), Payload(MoveTemp(In.Payload))
99 Пустое тело функции.
```

<a id="sym-1476884"></a>

## FCapturedFrameData::operator =

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 100 · function

```
FCapturedFrameData & FCapturedFrameData::operator =(FCapturedFrameData && In)
```

Границы Ctags · строки 100–100

```
100 Записывает в ColorBuffer значение MoveTemp(In.ColorBuffer)
100 Записывает в BufferSize значение In.BufferSize
100 Записывает в Payload значение MoveTemp(In.Payload)
100 Возвращает *this
```

<a id="sym-1476885"></a>

## FCapturedFrameData::GetPayload

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 103 · function

```
T * FCapturedFrameData::GetPayload()
```

AST · строки 103–103

```
103 Возвращает static_cast<T*>(Payload.Get())
```

<a id="sym-1476886"></a>

## FCapturedFrameData::FCapturedFrameData

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 115 · prototype

```
FCapturedFrameData::FCapturedFrameData(const FCapturedFrameData & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1476887"></a>

## FCapturedFrameData::operator =

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 116 · prototype

```
FCapturedFrameData & FCapturedFrameData::operator =(const FCapturedFrameData & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1476888"></a>

## FFrameGrabber::FFrameGrabber

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 136 · prototype

```
FFrameGrabber::FFrameGrabber(TSharedRef<FSceneViewport> Viewport,FIntPoint DesiredBufferSize,EPixelFormat InPixelFormat=PF_B8G8R8A8,uint32 NumSurfaces=3)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476722)

Комментарий исходника

```
Construct this frame grabber

@param InViewport			The viewport we are to grab frames for
@param DesiredBufferSize		The desired size of captured frames
@param InPixelFormat			The desired pixel format to store captured frames as
@param InNumSurfaces			The number of destination surfaces contained in our buffer
```

<a id="sym-1476889"></a>

## FFrameGrabber::~FFrameGrabber

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 139 · prototype

```
FFrameGrabber::~FFrameGrabber()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476723)

Комментарий исходника

```
Destructor
```

<a id="sym-1476890"></a>

## FFrameGrabber::StartCapturingFrames

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 144 · prototype

```
void FFrameGrabber::StartCapturingFrames()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476724)

Комментарий исходника

```
Instruct the frame grabber to start capturing frames
```

<a id="sym-1476891"></a>

## FFrameGrabber::IsCapturingFrames

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 147 · prototype

```
bool FFrameGrabber::IsCapturingFrames() const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476725)

Комментарий исходника

```
Check whether we're capturing frames or not
```

<a id="sym-1476892"></a>

## FFrameGrabber::CaptureThisFrame

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 150 · prototype

```
void FFrameGrabber::CaptureThisFrame(FFramePayloadPtr Payload)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476726)

Комментарий исходника

```
Instruct the frame grabber capture this frame, when it receives an event from slate
```

<a id="sym-1476893"></a>

## FFrameGrabber::StopCapturingFrames

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 153 · prototype

```
void FFrameGrabber::StopCapturingFrames()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476728)

Комментарий исходника

```
Stop capturing frames
```

<a id="sym-1476894"></a>

## FFrameGrabber::Shutdown

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 156 · prototype

```
void FFrameGrabber::Shutdown()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476729)

Комментарий исходника

```
Shut down this grabber, ensuring that any threaded operations are finished
```

<a id="sym-1476895"></a>

## FFrameGrabber::HasOutstandingFrames

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 161 · prototype

```
bool FFrameGrabber::HasOutstandingFrames() const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476730)

Комментарий исходника

```
Check whether we have any outstanding frames or not
```

<a id="sym-1476896"></a>

## FFrameGrabber::GetCapturedFrames

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 164 · prototype

```
TArray<FCapturedFrameData> FFrameGrabber::GetCapturedFrames()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476731)

Комментарий исходника

```
Retrieve any frames we may have captured
```

<a id="sym-1476897"></a>

## FFrameGrabber::OnBackBufferReadyToPresentCallback

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 169 · prototype

```
void FFrameGrabber::OnBackBufferReadyToPresentCallback(SWindow & SlateWindow,ISlateViewportProvider & ViewportProvider)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476732)

Комментарий исходника

```
Callback for when a backbuffer is ready for reading (called on render thread)
```

<a id="sym-1476898"></a>

## FFrameGrabber::OnFrameReady

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 172 · prototype

```
void FFrameGrabber::OnFrameReady(int32 SurfaceIndex,FColor * ColorBuffer,int32 Width,int32 Height)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476734)

Комментарий исходника

```
Called when the specified surface index has been locked for reading with the render target data (called on render thread)
```

<a id="sym-1476899"></a>

## FFrameGrabber::FFrameGrabber

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 177 · prototype

```
FFrameGrabber::FFrameGrabber(const FFrameGrabber &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1476900"></a>

## FFrameGrabber::operator =

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 178 · prototype

```
FFrameGrabber & FFrameGrabber::operator =(const FFrameGrabber &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1476901"></a>

## FFrameGrabber::FResolveSurface::FResolveSurface

Source/Runtime/MovieSceneCapture/Public/FrameGrabber.h, строка 199 · function

```
FFrameGrabber::FResolveSurface::FResolveSurface(EPixelFormat InPixelFormat,FIntPoint BufferSize)
```

AST · строки 199–199

```
199 Инициализирует — : Surface(InPixelFormat, BufferSize)
199 Пустое тело функции.
```

<a id="sym-1476902"></a>

## IMovieSceneCaptureInterface::Initialize

Source/Runtime/MovieSceneCapture/Public/IMovieSceneCapture.h, строка 28 · prototype

```
void IMovieSceneCaptureInterface::Initialize(TSharedPtr<FSceneViewport> Viewport,int32 PIEInstance=-1)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476903"></a>

## IMovieSceneCaptureInterface::StartCapturing

Source/Runtime/MovieSceneCapture/Public/IMovieSceneCapture.h, строка 31 · prototype

```
void IMovieSceneCaptureInterface::StartCapturing()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476904"></a>

## IMovieSceneCaptureInterface::Close

Source/Runtime/MovieSceneCapture/Public/IMovieSceneCapture.h, строка 34 · prototype

```
void IMovieSceneCaptureInterface::Close()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476905"></a>

## IMovieSceneCaptureInterface::GetHandle

Source/Runtime/MovieSceneCapture/Public/IMovieSceneCapture.h, строка 37 · prototype

```
FMovieSceneCaptureHandle IMovieSceneCaptureInterface::GetHandle() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476906"></a>

## IMovieSceneCaptureInterface::GetSettings

Source/Runtime/MovieSceneCapture/Public/IMovieSceneCapture.h, строка 40 · prototype

```
const FMovieSceneCaptureSettings & IMovieSceneCaptureInterface::GetSettings() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476907"></a>

## IMovieSceneCaptureInterface::GetFrameNumberOffset

Source/Runtime/MovieSceneCapture/Public/IMovieSceneCapture.h, строка 43 · prototype

```
const int32 IMovieSceneCaptureInterface::GetFrameNumberOffset() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476908"></a>

## ULevelCapture::ULevelCapture

Source/Runtime/MovieSceneCapture/Public/LevelCapture.h, строка 18 · prototype

```
ULevelCapture::ULevelCapture(const FObjectInitializer &)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476757)

<a id="sym-1476909"></a>

## ULevelCapture::SetPrerequisiteActor

Source/Runtime/MovieSceneCapture/Public/LevelCapture.h, строка 27 · prototype

```
void ULevelCapture::SetPrerequisiteActor(AActor * Prereq)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476758)

Комментарий исходника

```
Specify a prerequisite actor that must be set up before we start capturing
```

<a id="sym-1476910"></a>

## ULevelCapture::Initialize

Source/Runtime/MovieSceneCapture/Public/LevelCapture.h, строка 29 · prototype

```
void ULevelCapture::Initialize(TSharedPtr<FSceneViewport> InViewport,int32 PIEInstance=-1)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476759)

<a id="sym-1476911"></a>

## ULevelCapture::OnTick

Source/Runtime/MovieSceneCapture/Public/LevelCapture.h, строка 30 · prototype

```
void ULevelCapture::OnTick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476760)

<a id="sym-1476912"></a>

## FCachedMetrics::FCachedMetrics

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 23 · function

```
FCachedMetrics::FCachedMetrics()
```

AST · строки 23–23

```
23 Инициализирует — : Width(0), Height(0), Frame(0), ElapsedSeconds(0.f), PreviousFrame(INDEX_NONE)
23 Пустое тело функции.
```

<a id="sym-1476913"></a>

## UMovieSceneCapture::UMovieSceneCapture

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 40 · prototype

```
UMovieSceneCapture::UMovieSceneCapture(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476764)

<a id="sym-1476914"></a>

## UMovieSceneCapture::PostInitProperties

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 47 · prototype

```
void UMovieSceneCapture::PostInitProperties()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476765)

<a id="sym-1476915"></a>

## UMovieSceneCapture::Initialize

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 52 · prototype

```
void UMovieSceneCapture::Initialize(TSharedPtr<FSceneViewport> InSceneViewport,int32 PIEInstance=-1)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476770)

Комментарий исходника

```
Begin IMovieSceneCaptureInterface
```

<a id="sym-1476916"></a>

## UMovieSceneCapture::StartCapturing

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 53 · function

```
void UMovieSceneCapture::StartCapturing()
```

Передаёт управление StartCapture без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–53

```
53 Вызывает StartCapture()
```

<a id="sym-1476917"></a>

## UMovieSceneCapture::Close

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 54 · function

```
void UMovieSceneCapture::Close()
```

Передаёт управление Finalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–54

```
54 Вызывает Finalize()
```

<a id="sym-1476918"></a>

## UMovieSceneCapture::GetHandle

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 55 · function

```
FMovieSceneCaptureHandle UMovieSceneCapture::GetHandle() const
```

AST · строки 55–55

```
55 Возвращает Handle
```

<a id="sym-1476919"></a>

## UMovieSceneCapture::GetSettings

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 56 · function

```
const FMovieSceneCaptureSettings & UMovieSceneCapture::GetSettings() const
```

Границы Ctags · строки 56–56

```
56 Возвращает Settings
```

<a id="sym-1476920"></a>

## UMovieSceneCapture::GetFrameNumberOffset

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 57 · function

```
const int32 UMovieSceneCapture::GetFrameNumberOffset() const
```

AST · строки 57–57

```
57 Возвращает FrameNumberOffset
```

<a id="sym-1476921"></a>

## UMovieSceneCapture::LoadFromConfig

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 61 · prototype

```
void UMovieSceneCapture::LoadFromConfig()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476778)

Комментарий исходника

```
Load save from config helpers
```

<a id="sym-1476922"></a>

## UMovieSceneCapture::SaveToConfig

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 62 · prototype

```
void UMovieSceneCapture::SaveToConfig()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476779)

<a id="sym-1476923"></a>

## UMovieSceneCapture::SerializeJson

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 65 · prototype

```
void UMovieSceneCapture::SerializeJson(FJsonObject & Object)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476780)

Комментарий исходника

```
Serialize additional json data for this capture
```

<a id="sym-1476924"></a>

## UMovieSceneCapture::DeserializeJson

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 68 · prototype

```
void UMovieSceneCapture::DeserializeJson(const FJsonObject & Object)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476781)

Комментарий исходника

```
Deserialize additional json data for this capture
```

<a id="sym-1476925"></a>

## UMovieSceneCapture::SerializeAdditionalJson

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 73 · function

```
void UMovieSceneCapture::SerializeAdditionalJson(FJsonObject & Object)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1476926"></a>

## UMovieSceneCapture::DeserializeAdditionalJson

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 76 · function

```
void UMovieSceneCapture::DeserializeAdditionalJson(const FJsonObject & Object)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1476927"></a>

## UMovieSceneCapture::IsAudioPassIfNeeded

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 79 · prototype

```
bool UMovieSceneCapture::IsAudioPassIfNeeded() const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476783)

Комментарий исходника

```
Returns true if this is currently the audio pass, or if an audio pass is not needed. Shorthand for checking if we're in a state where we should finish capture.
```

<a id="sym-1476928"></a>

## UMovieSceneCapture::DECLARE_EVENT

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 118 · prototype

```
UMovieSceneCapture::DECLARE_EVENT(UMovieSceneCapture,FOnCaptureFinished)
```

Явное объявление · строки 118–118

```
Объявляет событие. Аргументы объявления — (UMovieSceneCapture,FOnCaptureFinished). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1476929"></a>

## UMovieSceneCapture::OnCaptureFinished

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 119 · function

```
FOnCaptureFinished & UMovieSceneCapture::OnCaptureFinished()
```

Границы Ctags · строки 119–119

```
119 Возвращает OnCaptureFinishedDelegate
```

<a id="sym-1476930"></a>

## UMovieSceneCapture::GetMetrics

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 124 · function

```
const FCachedMetrics & UMovieSceneCapture::GetMetrics() const
```

Границы Ctags · строки 124–124

```
124 Возвращает CachedMetrics
```

<a id="sym-1476931"></a>

## UMovieSceneCapture::GetImageCaptureProtocol

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 128 · function

```
UMovieSceneCaptureProtocolBase * UMovieSceneCapture::GetImageCaptureProtocol()
```

AST · строки 128–128

```
128 Возвращает ImageCaptureProtocol
```

<a id="sym-1476932"></a>

## UMovieSceneCapture::GetAudioCaptureProtocol

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 130 · function

```
UMovieSceneCaptureProtocolBase * UMovieSceneCapture::GetAudioCaptureProtocol()
```

AST · строки 130–130

```
130 Возвращает AudioCaptureProtocol
```

<a id="sym-1476933"></a>

## UMovieSceneCapture::SetImageCaptureProtocolType

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 134 · prototype

```
void UMovieSceneCapture::SetImageCaptureProtocolType(TSubclassOf<UMovieSceneCaptureProtocolBase> ProtocolType)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476766)

<a id="sym-1476934"></a>

## UMovieSceneCapture::SetAudioCaptureProtocolType

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 136 · prototype

```
void UMovieSceneCapture::SetAudioCaptureProtocolType(TSubclassOf<UMovieSceneCaptureProtocolBase> ProtocolType)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476767)

<a id="sym-1476935"></a>

## UMovieSceneCapture::StartWarmup

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 142 · prototype

```
void UMovieSceneCapture::StartWarmup()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476771)

Комментарий исходника

```
Starts warming up.  May be optionally called before StartCapture().  This can be used to start rendering frames early, before
any files are captured or written out
```

<a id="sym-1476936"></a>

## UMovieSceneCapture::StartCapture

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 145 · prototype

```
void UMovieSceneCapture::StartCapture()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476772)

Комментарий исходника

```
Initialize the capture so that it is able to start capturing frames
```

<a id="sym-1476937"></a>

## UMovieSceneCapture::CaptureThisFrame

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 148 · prototype

```
void UMovieSceneCapture::CaptureThisFrame(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476773)

Комментарий исходника

```
Indicate that this frame should be captured - must be called before the movie scene capture is ticked
```

<a id="sym-1476938"></a>

## UMovieSceneCapture::FinalizeWhenReady

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 151 · prototype

```
void UMovieSceneCapture::FinalizeWhenReady()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476775)

Комментарий исходника

```
Automatically finalizes the capture when all currently pending frames are dealt with
```

<a id="sym-1476939"></a>

## UMovieSceneCapture::ShouldFinalize

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 154 · prototype

```
bool UMovieSceneCapture::ShouldFinalize() const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476782)

Комментарий исходника

```
Check whether we should automatically finalize this capture
```

<a id="sym-1476940"></a>

## UMovieSceneCapture::Finalize

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 157 · prototype

```
void UMovieSceneCapture::Finalize()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476776)

Комментарий исходника

```
Finalize the capturing process, assumes all frames have been processed.
```

<a id="sym-1476941"></a>

## UMovieSceneCapture::Tick

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 162 · prototype

```
void UMovieSceneCapture::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476774)

Комментарий исходника

```
Called at the end of a frame, before a frame is presented by slate
```

<a id="sym-1476942"></a>

## UMovieSceneCapture::ResolveFileFormat

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 166 · prototype

```
FString UMovieSceneCapture::ResolveFileFormat(const FString & Format,const FFrameMetrics & FrameMetrics) const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476777)

Комментарий исходника

```
Resolve the specified format using the user supplied formatting rules.
```

<a id="sym-1476943"></a>

## UMovieSceneCapture::GetEstimatedCaptureDurationSeconds

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 169 · function

```
double UMovieSceneCapture::GetEstimatedCaptureDurationSeconds() const
```

AST · строки 169–169

```
169 Возвращает 0.0
```

<a id="sym-1476944"></a>

## UMovieSceneCapture::GetCaptureFrameRate

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 172 · function

```
FFrameRate UMovieSceneCapture::GetCaptureFrameRate() const
```

Возвращает результат Settings.GetFrameRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает Settings.GetFrameRate()
```

<a id="sym-1476945"></a>

## UMovieSceneCapture::GetCaptureStrategy

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 173 · function

```
const ICaptureStrategy & UMovieSceneCapture::GetCaptureStrategy() const
```

Границы Ctags · строки 173–173

```
173 Возвращает *CaptureStrategy
```

<a id="sym-1476946"></a>

## UMovieSceneCapture::AddFormatMappings

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 178 · function

```
void UMovieSceneCapture::AddFormatMappings(TMap<FString,FStringFormatArg> & OutFormatMappings,const FFrameMetrics & FrameMetrics) const
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-1476947"></a>

## UMovieSceneCapture::InitializeCaptureProtocols

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 182 · prototype

```
void UMovieSceneCapture::InitializeCaptureProtocols()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476769)

Комментарий исходника

```
Initialize the settings structure for the current capture type
```

<a id="sym-1476948"></a>

## UMovieSceneCapture::ForciblyReinitializeCaptureProtocols

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 184 · prototype

```
void UMovieSceneCapture::ForciblyReinitializeCaptureProtocols()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476768)

<a id="sym-1476949"></a>

## UMovieSceneCapture::OnTick

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 187 · function

```
void UMovieSceneCapture::OnTick(float DeltaSeconds)
```

Передаёт управление CaptureThisFrame с аргументами DeltaSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 187–187

```
187 Вызывает CaptureThisFrame(DeltaSeconds)
```

<a id="sym-1476950"></a>

## UMovieSceneCapture::PostEditChangeProperty

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 191 · prototype

```
void UMovieSceneCapture::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476784)

<a id="sym-1476951"></a>

## FFixedTimeStepCaptureStrategy::FFixedTimeStepCaptureStrategy

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 224 · prototype

```
FFixedTimeStepCaptureStrategy::FFixedTimeStepCaptureStrategy(FFrameRate InFrameRate)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476785)

<a id="sym-1476952"></a>

## FFixedTimeStepCaptureStrategy::OnInitialize

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 226 · prototype

```
void FFixedTimeStepCaptureStrategy::OnInitialize()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476786)

<a id="sym-1476953"></a>

## FFixedTimeStepCaptureStrategy::OnStop

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 227 · prototype

```
void FFixedTimeStepCaptureStrategy::OnStop()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476787)

<a id="sym-1476954"></a>

## FFixedTimeStepCaptureStrategy::ShouldPresent

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 228 · prototype

```
bool FFixedTimeStepCaptureStrategy::ShouldPresent(double CurrentTimeSeconds,uint32 FrameIndex) const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476788)

<a id="sym-1476955"></a>

## FFixedTimeStepCaptureStrategy::GetDroppedFrames

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 229 · prototype

```
int32 FFixedTimeStepCaptureStrategy::GetDroppedFrames(double CurrentTimeSeconds,uint32 FrameIndex) const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476789)

<a id="sym-1476956"></a>

## FRealTimeCaptureStrategy::FRealTimeCaptureStrategy

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 238 · prototype

```
FRealTimeCaptureStrategy::FRealTimeCaptureStrategy(FFrameRate InFrameRate)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476790)

<a id="sym-1476957"></a>

## FRealTimeCaptureStrategy::OnInitialize

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 240 · prototype

```
void FRealTimeCaptureStrategy::OnInitialize()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476791)

<a id="sym-1476958"></a>

## FRealTimeCaptureStrategy::OnStop

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 241 · prototype

```
void FRealTimeCaptureStrategy::OnStop()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476792)

<a id="sym-1476959"></a>

## FRealTimeCaptureStrategy::ShouldSynchronizeFrames

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 242 · function

```
bool FRealTimeCaptureStrategy::ShouldSynchronizeFrames() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 242–242

```
242 Возвращает false
```

<a id="sym-1476960"></a>

## FRealTimeCaptureStrategy::ShouldPresent

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 243 · prototype

```
bool FRealTimeCaptureStrategy::ShouldPresent(double CurrentTimeSeconds,uint32 FrameIndex) const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476793)

<a id="sym-1476961"></a>

## FRealTimeCaptureStrategy::GetDroppedFrames

Source/Runtime/MovieSceneCapture/Public/MovieSceneCapture.h, строка 244 · prototype

```
int32 FRealTimeCaptureStrategy::GetDroppedFrames(double CurrentTimeSeconds,uint32 FrameIndex) const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476794)

<a id="sym-1476962"></a>

## UMovieSceneCaptureEnvironment::GetCaptureFrameNumber

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureEnvironment.h, строка 21 · prototype

```
int32 UMovieSceneCaptureEnvironment::GetCaptureFrameNumber()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476795)

Комментарий исходника

```
Get the frame number of the current capture
```

<a id="sym-1476963"></a>

## UMovieSceneCaptureEnvironment::GetCaptureElapsedTime

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureEnvironment.h, строка 25 · prototype

```
float UMovieSceneCaptureEnvironment::GetCaptureElapsedTime()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476796)

Комментарий исходника

```
Get the total elapsed time of the current capture in seconds
```

<a id="sym-1476964"></a>

## UMovieSceneCaptureEnvironment::IsCaptureInProgress

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureEnvironment.h, строка 32 · prototype

```
bool UMovieSceneCaptureEnvironment::IsCaptureInProgress()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476797)

Комментарий исходника

```
Return true if there is any capture currently active (even in a warm-up state).
Useful for checking whether to do certain operations in BeginPlay
```

<a id="sym-1476965"></a>

## UMovieSceneCaptureEnvironment::FindImageCaptureProtocol

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureEnvironment.h, строка 38 · prototype

```
UMovieSceneImageCaptureProtocolBase * UMovieSceneCaptureEnvironment::FindImageCaptureProtocol()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476798)

Комментарий исходника

```
Attempt to locate a capture protocol - may not be in a capturing state
```

<a id="sym-1476966"></a>

## UMovieSceneCaptureEnvironment::FindAudioCaptureProtocol

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureEnvironment.h, строка 44 · prototype

```
UMovieSceneAudioCaptureProtocolBase * UMovieSceneCaptureEnvironment::FindAudioCaptureProtocol()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476799)

Комментарий исходника

```
Attempt to locate a capture protocol - may not be in a capturing state
```

<a id="sym-1476967"></a>

## FMovieSceneCaptureHandle::FMovieSceneCaptureHandle

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureHandle.h, строка 10 · function

```
FMovieSceneCaptureHandle::FMovieSceneCaptureHandle()
```

AST · строки 10–10

```
10 Инициализирует — : ID(0)
10 Пустое тело функции.
```

<a id="sym-1476968"></a>

## operator ==

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureHandle.h, строка 13 · function

```
bool operator ==(const FMovieSceneCaptureHandle & A,const FMovieSceneCaptureHandle & B)
```

Результат определяет оператор == для левого операнда A.ID и правого операнда B.ID.

AST · строки 13–13

```
13 Возвращает A.ID == B.ID
```

<a id="sym-1476969"></a>

## operator !=

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureHandle.h, строка 16 · function

```
bool operator !=(const FMovieSceneCaptureHandle & A,const FMovieSceneCaptureHandle & B)
```

Результат определяет оператор != для левого операнда A.ID и правого операнда B.ID.

AST · строки 16–16

```
16 Возвращает A.ID != B.ID
```

<a id="sym-1476970"></a>

## FMovieSceneCaptureHandle::IsValid

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureHandle.h, строка 19 · function

```
bool FMovieSceneCaptureHandle::IsValid() const
```

Результат определяет оператор > для левого операнда ID и правого операнда 0.

AST · строки 19–19

```
19 Возвращает ID > 0
```

<a id="sym-1476971"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureModule.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMovieSceneCapture,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1476972"></a>

## IMovieSceneCaptureModule::Get

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureModule.h, строка 18 · function

```
IMovieSceneCaptureModule & IMovieSceneCaptureModule::Get()
```

Границы Ctags · строки 18–22

```
20 Объявляет — static const FName ModuleName("MovieSceneCapture");
21 Возвращает FModuleManager::LoadModuleChecked< IMovieSceneCaptureModule >(ModuleName)
```

<a id="sym-1476973"></a>

## IMovieSceneCaptureModule::InitializeFromCommandLine

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureModule.h, строка 24 · prototype

```
IMovieSceneCaptureInterface * IMovieSceneCaptureModule::InitializeFromCommandLine()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476974"></a>

## IMovieSceneCaptureModule::CreateMovieSceneCapture

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureModule.h, строка 25 · prototype

```
IMovieSceneCaptureInterface * IMovieSceneCaptureModule::CreateMovieSceneCapture(TSharedPtr<FSceneViewport> Viewport)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476975"></a>

## IMovieSceneCaptureModule::GetFirstActiveMovieSceneCapture

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureModule.h, строка 26 · prototype

```
IMovieSceneCaptureInterface * IMovieSceneCaptureModule::GetFirstActiveMovieSceneCapture()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476976"></a>

## IMovieSceneCaptureModule::RetrieveMovieSceneInterface

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureModule.h, строка 28 · prototype

```
IMovieSceneCaptureInterface * IMovieSceneCaptureModule::RetrieveMovieSceneInterface(FMovieSceneCaptureHandle Handle)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476977"></a>

## IMovieSceneCaptureModule::DestroyMovieSceneCapture

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureModule.h, строка 29 · prototype

```
void IMovieSceneCaptureModule::DestroyMovieSceneCapture(FMovieSceneCaptureHandle Handle)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476978"></a>

## IMovieSceneCaptureModule::DestroyAllActiveCaptures

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureModule.h, строка 31 · prototype

```
void IMovieSceneCaptureModule::DestroyAllActiveCaptures()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476979"></a>

## IMovieSceneCaptureModule::IsStereoAllowed

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureModule.h, строка 32 · prototype

```
bool IMovieSceneCaptureModule::IsStereoAllowed()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1476980"></a>

## FCaptureProtocolInitSettings::FromSlateViewport

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 37 · prototype

```
FCaptureProtocolInitSettings FCaptureProtocolInitSettings::FromSlateViewport(TSharedRef<FSceneViewport> InSceneViewport)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476829)

Комментарий исходника

```
Capture from a slate viewport, using the specified custom protocol settings
```

<a id="sym-1476981"></a>

## FCaptureProtocolInitSettings::FCaptureProtocolInitSettings

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 46 · function

```
FCaptureProtocolInitSettings::FCaptureProtocolInitSettings()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1476982"></a>

## UMovieSceneCaptureProtocolBase::UMovieSceneCaptureProtocolBase

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 63 · prototype

```
UMovieSceneCaptureProtocolBase::UMovieSceneCaptureProtocolBase(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476813)

<a id="sym-1476983"></a>

## UMovieSceneCaptureProtocolBase::GetState

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 71 · function

```
EMovieSceneCaptureProtocolState UMovieSceneCaptureProtocolBase::GetState() const
```

AST · строки 71–71

```
71 Возвращает State
```

<a id="sym-1476984"></a>

## UMovieSceneCaptureProtocolBase::IsCapturing

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 77 · function

```
bool UMovieSceneCaptureProtocolBase::IsCapturing() const
```

AST · строки 77–77

```
77 Возвращает State == EMovieSceneCaptureProtocolState::Capturing || bFrameRequested[GFrameCounter%2] == true
```

<a id="sym-1476985"></a>

## UMovieSceneCaptureProtocolBase::Setup

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 85 · prototype

```
bool UMovieSceneCaptureProtocolBase::Setup(const FCaptureProtocolInitSettings & InSettings,const ICaptureProtocolHost * Host)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476814)

Комментарий исходника

```
Setup this capture protocol

@param InSettings		The initial initialization settings to use for the capture
@param Host				The client that is initializing this protocol
```

<a id="sym-1476986"></a>

## UMovieSceneCaptureProtocolBase::GetWorld

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 92 · prototype

```
class:UWorld * UMovieSceneCaptureProtocolBase::GetWorld() const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476815)

Комментарий исходника

```
Get the UWorld associated with this Capture Protocol. This is not valid until
Setup has been called with a valid Slate viewport. Will return nullptr when
the protocol has been created but the game world is not running (ie: in UI).
```

<a id="sym-1476987"></a>

## UMovieSceneCaptureProtocolBase::PreTick

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 98 · prototype

```
void UMovieSceneCaptureProtocolBase::PreTick()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476820)

Комментарий исходника

```
Called on the main thread before the movie capture itself is updated to reset per-frame state
```

<a id="sym-1476988"></a>

## UMovieSceneCaptureProtocolBase::Tick

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 103 · prototype

```
void UMovieSceneCaptureProtocolBase::Tick()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476821)

Комментарий исходника

```
Called on the main thread to do any additional processing
```

<a id="sym-1476989"></a>

## UMovieSceneCaptureProtocolBase::WarmUp

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 108 · prototype

```
void UMovieSceneCaptureProtocolBase::WarmUp()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476816)

Комментарий исходника

```
Start warming up this capture protocol - called any time the process enters a warming-up state
```

<a id="sym-1476990"></a>

## UMovieSceneCaptureProtocolBase::StartCapture

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 115 · prototype

```
bool UMovieSceneCaptureProtocolBase::StartCapture()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476817)

Комментарий исходника

```
Called when this protocol should start capturing

@return true if the operation was successful, false otherwise
```

<a id="sym-1476991"></a>

## UMovieSceneCaptureProtocolBase::CaptureFrame

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 123 · prototype

```
void UMovieSceneCaptureProtocolBase::CaptureFrame(const FFrameMetrics & FrameMetrics)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476818)

Комментарий исходника

```
Instruct this protocol to capture a frame relating to the specified metrics

@param FrameMetrics		Frame metrics relating to the current frame
@param Host				The client that is initializing this protocol
```

<a id="sym-1476992"></a>

## UMovieSceneCaptureProtocolBase::BeginFinalize

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 128 · prototype

```
void UMovieSceneCaptureProtocolBase::BeginFinalize()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476822)

Комментарий исходника

```
Called when we have finished capturing and we should start finalizing the capture
```

<a id="sym-1476993"></a>

## UMovieSceneCaptureProtocolBase::HasFinishedProcessing

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 134 · prototype

```
bool UMovieSceneCaptureProtocolBase::HasFinishedProcessing() const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476819)

Комментарий исходника

```
Check whether this protocol has any processing left to do, or whether it should be finalized.
Only called when the capture has been asked to end.
```

<a id="sym-1476994"></a>

## UMovieSceneCaptureProtocolBase::Finalize

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 139 · prototype

```
void UMovieSceneCaptureProtocolBase::Finalize()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476823)

Комментарий исходника

```
Called when this protocol should tear down and finalize all its processing. Only called if HasFinishedProcessing is true.
```

<a id="sym-1476995"></a>

## UMovieSceneCaptureProtocolBase::AddFormatMappings

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 146 · prototype

```
void UMovieSceneCaptureProtocolBase::AddFormatMappings(TMap<FString,FStringFormatArg> & FormatMappings) const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476824)

Комментарий исходника

```
Called when generating formatting filename to add any additional format mappings

@param FormatMappings	Map to add additional format rules to
```

<a id="sym-1476996"></a>

## UMovieSceneCaptureProtocolBase::OnReleaseConfig

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 151 · prototype

```
void UMovieSceneCaptureProtocolBase::OnReleaseConfig(FMovieSceneCaptureSettings & InSettings)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476825)

Комментарий исходника

```
Called when this protocol has been released
```

<a id="sym-1476997"></a>

## UMovieSceneCaptureProtocolBase::OnLoadConfig

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 156 · prototype

```
void UMovieSceneCaptureProtocolBase::OnLoadConfig(FMovieSceneCaptureSettings & InSettings)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476826)

Комментарий исходника

```
Called when this protocol has been loaded
```

<a id="sym-1476998"></a>

## UMovieSceneCaptureProtocolBase::CanWriteToFile

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 166 · prototype

```
bool UMovieSceneCaptureProtocolBase::CanWriteToFile(const TCHAR * InFilename,bool bOverwriteExisting) const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476827)

Комментарий исходника

```
Test whether this capture protocol thinks the file should be written to. Only called when we're not overwriting existing files.
By default, we simply test for the file's existence, however this can be overridden to afford complex behaviour like
writing out multiple video files for different file names
@param InFilename 			The filename to test
@param bOverwriteExisting	Whether we are allowed to overwrite existing files
@return Whether we should deem this file writable or not
```

<a id="sym-1476999"></a>

## UMovieSceneCaptureProtocolBase::SetupImpl

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 173 · function

```
bool UMovieSceneCaptureProtocolBase::SetupImpl()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 173–176

```
175 Возвращает true
```

<a id="sym-1477000"></a>

## UMovieSceneCaptureProtocolBase::PreTickImpl

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 181 · function

```
void UMovieSceneCaptureProtocolBase::PreTickImpl()
```

AST · строки 181–181

```
181 Пустое тело функции.
```

