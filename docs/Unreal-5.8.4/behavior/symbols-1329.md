# Записи 1328001–1329000

[По модулям](README.md) · [Предыдущий том](symbols-1328.md) · [Следующий том](symbols-1330.md)

<a id="sym-1328001"></a>

## AGameMode::PostSeamlessTravel

Source/Runtime/Engine/Private/GameMode.cpp, строка 780 · function

```
void AGameMode::PostSeamlessTravel()
```

AST · строки 780–824

```
782 Если (GameSession)
784   Вызывает GameSession->PostSeamlessTravel()
789 Объявляет — TArray<AController*> OldControllerList;
790 Цикл — for (auto It = GetWorld()->GetControllerIterator(); It; ++It)
792   Вызывает OldControllerList.Add(It->Get())
796 Перебор — for( AController* Controller : OldControllerList )
798   Если (Controller->PlayerState)
800     Объявляет — APlayerController* PlayerController = Cast<APlayerController>(Controller);
801     Если (PlayerController == nullptr)
803       Вызывает HandleSeamlessTravelPlayer(Controller)
805     Иначе
807       Если (MustSpectate(PlayerController))
811         Операция — NumSpectators++
813       Иначе
815         Операция — NumTravellingPlayers++
817       Если (PlayerController->HasClientLoadedCurrentWorld())
819         Вызывает HandleSeamlessTravelPlayer(Controller)
```

<a id="sym-1328002"></a>

## AGameMode::IsHandlingReplays

Source/Runtime/Engine/Private/GameMode.cpp, строка 826 · function

```
bool AGameMode::IsHandlingReplays()
```

AST · строки 826–835

```
829 Если (GetWorld() != nullptr && GetWorld()->IsPlayInEditor())
831   Возвращает false
834 Возвращает bHandleDedicatedServerReplays && GetNetMode() == ENetMode::NM_DedicatedServer
```

<a id="sym-1328003"></a>

## AGameMode::PreCommitMapChange

Source/Runtime/Engine/Private/GameMode.cpp, строка 837 · function

```
void AGameMode::PreCommitMapChange(const FString & PreviousMapName,const FString & NextMapName)
```

AST · строки 837–837

```
837 Пустое тело функции.
```

<a id="sym-1328004"></a>

## AGameMode::PostCommitMapChange

Source/Runtime/Engine/Private/GameMode.cpp, строка 839 · function

```
void AGameMode::PostCommitMapChange()
```

AST · строки 839–839

```
839 Пустое тело функции.
```

<a id="sym-1328005"></a>

## AGameMode::NotifyPendingConnectionLost

Source/Runtime/Engine/Private/GameMode.cpp, строка 841 · function

```
void AGameMode::NotifyPendingConnectionLost(const FUniqueNetIdRepl & ConnectionUniqueId)
```

AST · строки 841–841

```
841 Пустое тело функции.
```

<a id="sym-1328006"></a>

## AGameMode::HandleDisconnect

Source/Runtime/Engine/Private/GameMode.cpp, строка 843 · function

```
void AGameMode::HandleDisconnect(UWorld * InWorld,UNetDriver * NetDriver)
```

Передаёт управление AbortMatch без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 843–846

```
845 Вызывает AbortMatch()
```

<a id="sym-1328007"></a>

## AGameMode::SpawnPlayerFromSimulate

Source/Runtime/Engine/Private/GameMode.cpp, строка 848 · function

```
bool AGameMode::SpawnPlayerFromSimulate(const FVector & NewLocation,const FRotator & NewRotation)
```

AST · строки 848–860

```
850 Ветка препроцессора — #if WITH_EDITOR
851   Объявляет — APlayerController* PC = GetGameInstance()->GetFirstLocalPlayerController();
852   Если (PC != nullptr)
854     Вызывает RemovePlayerControllerFromPlayerCount(PC)
855     Операция — NumPlayers++
859 Возвращает Super::SpawnPlayerFromSimulate(NewLocation, NewRotation)
```

<a id="sym-1328008"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 36 · prototype

```
DEFINE_LOG_CATEGORY(LogGameMode)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1328009"></a>

## AGameModeBase::AGameModeBase

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 64 · function

```
AGameModeBase::AGameModeBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 64–80

```
65 Инициализирует — : Super(ObjectInitializer.DoNotCreateDefaultSubobject(TEXT("Sprite")))
67 Записывает в bNetLoadOnClient значение false
68 Записывает в bPauseable значение true
69 Записывает в bStartPlayersAsSpectators значение false
71 Записывает в DefaultPawnClass значение ADefaultPawn::StaticClass()
72 Записывает в PlayerControllerClass значение APlayerController::StaticClass()
73 Записывает в PlayerStateClass значение APlayerState::StaticClass()
74 Записывает в GameStateClass значение AGameStateBase::StaticClass()
75 Записывает в HUDClass значение AHUD::StaticClass()
76 Записывает в GameSessionClass значение AGameSession::StaticClass()
77 Записывает в SpectatorClass значение ASpectatorPawn::StaticClass()
78 Записывает в ReplaySpectatorPlayerControllerClass значение APlayerController::StaticClass()
79 Записывает в ServerStatReplicatorClass значение AServerStatReplicator::StaticClass()
```

<a id="sym-1328010"></a>

## AGameModeBase::InitGame

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 82 · function

```
void AGameModeBase::InitGame(const FString & MapName,const FString & Options,FString & ErrorMessage)
```

AST · строки 82–105

```
84 Объявляет — UWorld* World = GetWorld();
87 Записывает в OptionsString значение Options
89 Объявляет — FActorSpawnParameters SpawnInfo;
90 Записывает в SpawnInfo.Instigator значение GetInstigator()
91 Обновляет SpawnInfo.ObjectFlags операцией |= с RF_Transient
92 Записывает в GameSession значение World->SpawnActor<AGameSession>(GetGameSessionClass(), SpawnInfo)
93 Вызывает GameSession->InitOptions(Options)
95 Вызывает FGameModeEvents::GameModeInitializedEvent.Broadcast(this)
96 Если (GetNetMode() != NM_Standalone)
99   Если (!UOnlineEngineInterface::Get()->DoesSessionExist(World, GameSession->SessionName) && !GameSession->ProcessAutoLogin())
102     Вызывает GameSession->RegisterServer()
```

<a id="sym-1328011"></a>

## AGameModeBase::InitGameState

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 107 · function

```
void AGameModeBase::InitGameState()
```

AST · строки 107–114

```
109 Записывает в GameState->GameModeClass значение GetClass()
110 Вызывает GameState->ReceivedGameModeClass()
112 Записывает в GameState->SpectatorClass значение SpectatorClass
113 Вызывает GameState->ReceivedSpectatorClass()
```

<a id="sym-1328012"></a>

## AGameModeBase::PreInitializeComponents

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 116 · function

```
void AGameModeBase::PreInitializeComponents()
```

AST · строки 116–144

```
118 Вызывает Super::PreInitializeComponents()
120 Объявляет — FActorSpawnParameters SpawnInfo;
121 Записывает в SpawnInfo.Instigator значение GetInstigator()
122 Обновляет SpawnInfo.ObjectFlags операцией |= с RF_Transient
125 Если (GameStateClass == nullptr)
127   Вызывает UE_LOGF(LogGameMode, Warning, "No GameStateClass was specified in %ls (%ls)", *GetName(), *GetClass()->GetName())
128   Записывает в GameStateClass значение AGameStateBase::StaticClass()
131 Объявляет — UWorld* World = GetWorld();
132 Записывает в GameState значение World->SpawnActor<AGameStateBase>(GameStateClass, SpawnInfo)
133 Вызывает World->SetGameState(GameState)
134 Если (GameState)
136   Записывает в GameState->AuthorityGameMode значение this
140 Объявляет — AWorldSettings* WorldSettings = World->GetWorldSettings();
141 Записывает в World->NetworkManager значение WorldSettings->GameNetworkManagerClass ? World->SpawnActor<AGameNetworkManager>(WorldSettings->GameNetworkManagerClass, SpawnInfo) : nullptr
143 Вызывает InitGameState()
```

<a id="sym-1328013"></a>

## AGameModeBase::GetGameSessionClass

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 146 · function

```
TSubclassOf<AGameSession> AGameModeBase::GetGameSessionClass() const
```

AST · строки 146–154

```
148 Если (UClass* Class = GameSessionClass.Get())
150   Возвращает Class
153 Возвращает AGameSession::StaticClass()
```

<a id="sym-1328014"></a>

## AGameModeBase::GetDefaultPawnClassForController_Implementation

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 158 · function

```
UClass * AGameModeBase::GetDefaultPawnClassForController_Implementation(AController * InController)
```

AST · строки 158–172

```
160 Ветка препроцессора — #if WITH_EDITOR && DO_CHECK
161   Объявляет — UClass* DefaultClass = DefaultPawnClass.DebugAccessRawClassPtr();
162   Если (DefaultClass)
164     Если (FBlueprintSupport::IsClassPlaceholder(DefaultClass))
166       Вызывает ensureMsgf(false, TEXT("Trying to spawn class that is, directly or indirectly, a placeholder"))
167       Возвращает ADefaultPawn::StaticClass()
171 Возвращает DefaultPawnClass
```

<a id="sym-1328015"></a>

## AGameModeBase::GetNumPlayers

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 176 · function

```
int32 AGameModeBase::GetNumPlayers()
```

AST · строки 176–188

```
178 Объявляет — int32 PlayerCount = 0;
179 Цикл — for (FConstPlayerControllerIterator Iterator = GetWorld()->GetPlayerControllerIterator(); Iterator; ++Iterator)
181   Объявляет — APlayerController* PlayerActor = Iterator->Get();
182   Если (PlayerActor && PlayerActor->PlayerState && !MustSpectate(PlayerActor))
184     Операция — PlayerCount++
187 Возвращает PlayerCount
```

<a id="sym-1328016"></a>

## AGameModeBase::GetNumSpectators

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 190 · function

```
int32 AGameModeBase::GetNumSpectators()
```

AST · строки 190–202

```
192 Объявляет — int32 PlayerCount = 0;
193 Цикл — for (FConstPlayerControllerIterator Iterator = GetWorld()->GetPlayerControllerIterator(); Iterator; ++Iterator)
195   Объявляет — APlayerController* PlayerActor = Iterator->Get();
196   Если (PlayerActor && PlayerActor->PlayerState && MustSpectate(PlayerActor))
198     Операция — PlayerCount++
201 Возвращает PlayerCount
```

<a id="sym-1328017"></a>

## AGameModeBase::StartPlay

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 204 · function

```
void AGameModeBase::StartPlay()
```

Передаёт управление GameState->HandleBeginPlay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает GameState->HandleBeginPlay()
```

<a id="sym-1328018"></a>

## AGameModeBase::HasMatchStarted

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 209 · function

```
bool AGameModeBase::HasMatchStarted() const
```

AST · строки 209–212

```
211 Возвращает GameState && GameState->HasMatchStarted()
```

<a id="sym-1328019"></a>

## AGameModeBase::HasMatchEnded

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 214 · function

```
bool AGameModeBase::HasMatchEnded() const
```

AST · строки 214–217

```
216 Возвращает GameState && GameState->HasMatchEnded()
```

<a id="sym-1328020"></a>

## AGameModeBase::SetPause

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 219 · function

```
bool AGameModeBase::SetPause(APlayerController * PC,FCanUnpause CanUnpauseDelegate)
```

AST · строки 219–235

```
221 Если (AllowPausing(PC))
224   Вызывает Pausers.Add(CanUnpauseDelegate)
227   Объявляет — AWorldSettings * WorldSettings = GetWorldSettings();
228   Если (WorldSettings->GetPauserPlayerState() == nullptr)
230     Вызывает WorldSettings->SetPauserPlayerState(PC->PlayerState)
232   Возвращает true
234 Возвращает false
```

<a id="sym-1328021"></a>

## AGameModeBase::ClearPause

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 237 · function

```
bool AGameModeBase::ClearPause()
```

AST · строки 237–274

```
239 Объявляет — bool bPauseCleared = false;
241 Если (!AllowPausing() && Pausers.Num() > 0)
243   Вызывает UE_LOGF(LogGameMode, Log, "Clearing list of UnPause delegates for %ls because game type is not pauseable", *GetFName().ToString())
244   Вызывает Pausers.Reset()
245   Записывает в bPauseCleared значение true
248 Цикл — for (int32 Index = Pausers.Num() - 1; Index >= 0; --Index)
250   Объявляет — FCanUnpause CanUnpauseCriteriaMet = Pausers[Index];
251   Если (CanUnpauseCriteriaMet.IsBound())
253     Объявляет — const bool bResult = CanUnpauseCriteriaMet.Execute();
254     Если (bResult)
256       Вызывает Pausers.RemoveAtSwap(Index, EAllowShrinking::No)
257       Записывает в bPauseCleared значение true
260   Иначе
262     Вызывает Pausers.RemoveAtSwap(Index, EAllowShrinking::No)
263     Записывает в bPauseCleared значение true
268 Если (Pausers.Num() == 0)
270   Вызывает GetWorldSettings()->SetPauserPlayerState(nullptr)
273 Возвращает bPauseCleared
```

<a id="sym-1328022"></a>

## AGameModeBase::ForceClearUnpauseDelegates

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 276 · function

```
void AGameModeBase::ForceClearUnpauseDelegates(AActor * PauseActor)
```

AST · строки 276–321

```
278 Если (PauseActor != nullptr)
280   Объявляет — bool bUpdatePausedState = false;
281   Цикл — for (int32 PauserIdx = Pausers.Num() - 1; PauserIdx >= 0; PauserIdx--)
283     Объявляет — FCanUnpause& CanUnpauseDelegate = Pausers[PauserIdx];
284     Если (CanUnpauseDelegate.GetUObject() == PauseActor)
286       Вызывает Pausers.RemoveAt(PauserIdx)
287       Записывает в bUpdatePausedState значение true
292   Если (bUpdatePausedState)
294     Вызывает ClearPause()
297   Объявляет — APlayerController* PC = Cast<APlayerController>(PauseActor);
298   Объявляет — AWorldSettings * WorldSettings = GetWorldSettings();
299   Если (PC != nullptr && PC->PlayerState != nullptr && WorldSettings != nullptr && WorldSettings->GetPauserPlayerState() == PC->PlayerState)
302     Цикл — for (FConstPlayerControllerIterator Iterator = GetWorld()->GetPlayerControllerIterator(); Iterator; ++Iterator)
304       Объявляет — APlayerController* Player = Iterator->Get();
305       Если (Player && Player->PlayerState != nullptr && Player->PlayerState != PC->PlayerState && !Player->IsPendingKillPending() && !Player->PlayerState->IsPendingKillPending())
309         Вызывает WorldSettings->SetPauserPlayerState(Player->PlayerState)
310         Выходит из ближайшего цикла или switch — break;
315     Если (WorldSettings->GetPauserPlayerState() == PC->PlayerState)
317       Вызывает WorldSettings->SetPauserPlayerState(nullptr)
```

<a id="sym-1328023"></a>

## AGameModeBase::AllowPausing

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 323 · function

```
bool AGameModeBase::AllowPausing(APlayerController * PC)
```

AST · строки 323–326

```
325 Возвращает bPauseable || GetNetMode() == NM_Standalone
```

<a id="sym-1328024"></a>

## AGameModeBase::IsPaused

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 328 · function

```
bool AGameModeBase::IsPaused() const
```

AST · строки 328–331

```
330 Возвращает Pausers.Num() > 0
```

<a id="sym-1328025"></a>

## AGameModeBase::Reset

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 333 · function

```
void AGameModeBase::Reset()
```

AST · строки 333–337

```
335 Вызывает Super::Reset()
336 Вызывает InitGameState()
```

<a id="sym-1328026"></a>

## AGameModeBase::ShouldReset_Implementation

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 341 · function

```
bool AGameModeBase::ShouldReset_Implementation(AActor * ActorToReset)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 341–344

```
343 Возвращает true
```

<a id="sym-1328027"></a>

## AGameModeBase::ResetLevel

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 348 · function

```
void AGameModeBase::ResetLevel()
```

AST · строки 348–383

```
350 Вызывает UE_LOGF(LogGameMode, Verbose, "Reset %ls", *GetName())
353 Цикл — for (FConstControllerIterator Iterator = GetWorld()->GetControllerIterator(); Iterator; ++Iterator)
355   Объявляет — AController* Controller = Iterator->Get();
356   Объявляет — APlayerController* PlayerController = Cast<APlayerController>(Controller);
357   Если (PlayerController)
359     Вызывает PlayerController->ClientReset()
361   Вызывает Controller->Reset()
365 Цикл — for (FActorIterator It(GetWorld()); It; ++It)
367   Объявляет — AActor* A = *It;
368   Если (IsValid(A) && A != this && !A->IsA<AController>() && ShouldReset(A))
370     Вызывает A->Reset()
375 Вызывает Reset()
378 Объявляет — ALevelScriptActor* LevelScript = GetWorld()->GetLevelScriptActor();
379 Если (LevelScript)
381   Вызывает LevelScript->LevelReset()
```

<a id="sym-1328028"></a>

## AGameModeBase::ReturnToMainMenuHost

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 385 · function

```
void AGameModeBase::ReturnToMainMenuHost()
```

AST · строки 385–391

```
387 Если (GameSession)
389   Вызывает GameSession->ReturnToMainMenuHost()
```

<a id="sym-1328029"></a>

## AGameModeBase::ProcessClientTravel

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 393 · function

```
APlayerController * AGameModeBase::ProcessClientTravel(FString & FURL,bool bSeamless,bool bAbsolute)
```

AST · строки 393–435

```
396 Объявляет — APlayerController* LocalPlayerController = nullptr;
397 Цикл — for (FConstPlayerControllerIterator Iterator = GetWorld()->GetPlayerControllerIterator(); Iterator; ++Iterator)
399   Если (APlayerController* PlayerController = Iterator->Get())
401     Если (Cast<UNetConnection>(PlayerController->Player) != nullptr)
403       Объявляет — FString ClientUrl = FURL;
404       Если (!UE::GameModeBase::Private::bAllowListenParamSentToClient)
409         Объявляет — static FString ListenString = "?listen";
410         Объявляет — int32 ListenIndex = ClientUrl.Find(ListenString, ESearchCase::IgnoreCase);
411         Если (ListenIndex >= 0)
414           Объявляет — int32 NextIndex = ListenIndex + ListenString.Len();
415           Если (NextIndex >= ClientUrl.Len() || ClientUrl[NextIndex] == TEXT('#') || ClientUrl[NextIndex] == TEXT('?'))
417             Вызывает ClientUrl.RemoveAt(ListenIndex, ListenString.Len())
423       Вызывает PlayerController->ClientTravel(ClientUrl, TRAVEL_Relative, bSeamless)
425     Иначе
428       Записывает в LocalPlayerController значение PlayerController
429       Вызывает PlayerController->PreClientTravel(FURL, bAbsolute ? TRAVEL_Absolute : TRAVEL_Relative, bSeamless)
434 Возвращает LocalPlayerController
```

<a id="sym-1328030"></a>

## AGameModeBase::CanServerTravel

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 437 · function

```
bool AGameModeBase::CanServerTravel(const FString & FURL,bool bAbsolute)
```

AST · строки 437–475

```
439 Объявляет — UWorld* World = GetWorld();
441 Вызывает check(World)
443 Если (FURL.Contains(TEXT("%")))
445   Вызывает UE_LOGF(LogGameMode, Error, "CanServerTravel: FURL %ls Contains illegal character '%%'.", *FURL)
446   Возвращает false
449 Если (FURL.Contains(TEXT(":")) || FURL.Contains(TEXT("\\")))
451   Вызывает UE_LOGF(LogGameMode, Error, "CanServerTravel: FURL %ls blocked, contains : or \\", *FURL)
452   Возвращает false
455 Объявляет — FString MapName;
456 Объявляет — int32 OptionStart = FURL.Find(TEXT("?"));
457 Если (OptionStart == INDEX_NONE)
459   Записывает в MapName значение FURL
461 Иначе
463   Записывает в MapName значение FURL.Left(OptionStart)
467 Объявляет — FText InvalidPackageError;
468 Если (MapName.StartsWith(TEXT("/")) && !FPackageName::IsValidLongPackageName(MapName, true, &InvalidPackageError))
470   Вызывает UE_LOGF(LogGameMode, Log, "CanServerTravel: FURL %ls blocked (%ls)", *FURL, *InvalidPackageError.ToString())
471   Возвращает false
474 Возвращает true
```

<a id="sym-1328031"></a>

## AGameModeBase::ProcessServerTravel

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 477 · function

```
void AGameModeBase::ProcessServerTravel(const FString & URL,bool bAbsolute)
```

AST · строки 477–537

```
479 Ветка препроцессора — #if WITH_SERVER_CODE
480   Вызывает StartToLeaveMap()
482   Вызывает UE_LOGF(LogGameMode, Log, "ProcessServerTravel: %ls", *URL)
483   Объявляет — UWorld* World = GetWorld();
484   Вызывает check(World)
485   Объявляет — FWorldContext& WorldContext = GEngine->GetWorldContextFromWorldChecked(World);
488   Объявляет — bool bSeamless = (bUseSeamlessTravel && GetWorld()->TimeSeconds < 172800.0f);
491   Объявляет — FURL NextURL = FURL(&WorldContext.LastURL, *URL, bAbsolute ? TRAVEL_Absolute : TRAVEL_Relative);
494   Если (NextURL.HasOption(TEXT("SeamlessTravel")))
496     Записывает в bSeamless значение true
498   Иначе
498     Если (NextURL.HasOption(TEXT("NoSeamlessTravel")))
500       Записывает в bSeamless значение false
504   Если (World->WorldType == EWorldType::PIE && bSeamless && !FParse::Param(FCommandLine::Get(), TEXT("MultiprocessOSS")))
506     Если (!UE::GameModeBase::Private::bAllowPIESeamlessTravel)
508       Вызывает UE_LOGF(LogGameMode, Warning, "ProcessServerTravel: Seamless travel is disabled in PIE, set net.AllowPIESeamlessTravel=1 to enable.")
509       Записывает в bSeamless значение false
514   Объявляет — FString URLMod = NextURL.ToString();
515   Объявляет — APlayerController* LocalPlayer = ProcessClientTravel(URLMod, bSeamless, bAbsolute);
517   Записывает в World->NextURL значение URLMod
518   Объявляет — ENetMode NetMode = GetNetMode();
520   Если (bSeamless)
522     Вызывает World->SeamlessTravel(World->NextURL, bAbsolute)
523     Записывает в World->NextURL значение TEXT("")
525   Иначе
528     Если (NetMode != NM_DedicatedServer && NetMode != NM_ListenServer)
530       Записывает в World->NextSwitchCountdown значение 0.0f
533     Вызывает GEngine->IncrementGlobalNetTravelCount()
534     Вызывает GEngine->SaveConfig()
```

<a id="sym-1328032"></a>

## AGameModeBase::GetSeamlessTravelActorList

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 539 · function

```
void AGameModeBase::GetSeamlessTravelActorList(bool bToTransition,TArray<AActor * > & ActorList)
```

AST · строки 539–559

```
542 Объявляет — const int32 ActorsToAddCount = GameState->PlayerArray.Num() + (bToTransition ? 3 : 0);
543 Вызывает ActorList.Reserve(ActorsToAddCount)
546 Вызывает ActorList.Append(GameState->PlayerArray)
548 Если (bToTransition)
551   Вызывает ActorList.Add(this)
553   Вызывает ActorList.Add(GameState)
555   Вызывает ActorList.Add(GameSession)
```

<a id="sym-1328033"></a>

## AGameModeBase::SwapPlayerControllers

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 561 · function

```
void AGameModeBase::SwapPlayerControllers(APlayerController * OldPC,APlayerController * NewPC)
```

AST · строки 561–593

```
563 Если (IsValid(OldPC) && IsValid(NewPC) && OldPC->Player != nullptr)
566   Объявляет — UPlayer* Player = OldPC->Player;
567   Записывает в NewPC->NetPlayerIndex значение OldPC->NetPlayerIndex
568   Записывает в NewPC->NetConnection значение OldPC->NetConnection
569   Вызывает NewPC->SetReplicates(OldPC->GetIsReplicated())
570   Вызывает NewPC->SetPlayer(Player)
571   Вызывает NewPC->CopyRemoteRoleFrom(OldPC)
573   Вызывает K2_OnSwapPlayerControllers(OldPC, NewPC)
576   Если (Cast<ULocalPlayer>(Player))
578     Вызывает GetWorld()->DestroyActor(OldPC)
580   Иначе
582     Записывает в OldPC->PendingSwapConnection значение Cast<UNetConnection>(Player)
589 Иначе
591   Вызывает UE_LOGF(LogGameMode, Warning, "SwapPlayerControllers: Invalid OldPC, invalid NewPC, or OldPC has no Player!")
```

<a id="sym-1328034"></a>

## AGameModeBase::GetPlayerControllerClassToSpawnForSeamlessTravel

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 595 · function

```
TSubclassOf<APlayerController> AGameModeBase::GetPlayerControllerClassToSpawnForSeamlessTravel(APlayerController * PreviousPC)
```

AST · строки 595–605

```
597 Объявляет — UClass* PCClassToSpawn = PlayerControllerClass;
599 Если (PreviousPC && ReplaySpectatorPlayerControllerClass && PreviousPC->PlayerState && PreviousPC->PlayerState->IsOnlyASpectator())
601   Записывает в PCClassToSpawn значение ReplaySpectatorPlayerControllerClass
604 Возвращает PCClassToSpawn
```

<a id="sym-1328035"></a>

## AGameModeBase::HandleSeamlessTravelPlayer

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 607 · function

```
void AGameModeBase::HandleSeamlessTravelPlayer(AController * & C)
```

AST · строки 607–642

```
610 Объявляет — APlayerController* PC = Cast<APlayerController>(C);
611 Если (PC && PC->Player)
614   Объявляет — UClass* PCClassToSpawn = GetPlayerControllerClassToSpawnForSeamlessTravel(PC);
615   Объявляет — APlayerController* const NewPC = SpawnPlayerControllerCommon(PC->IsLocalPlayerController() ? ROLE_SimulatedProxy : ROLE_AutonomousProxy, PC->GetFocalLocation(), PC->GetControlRotation(), PCClassToSpawn);
616   Если (NewPC)
618     Вызывает PC->SeamlessTravelTo(NewPC)
619     Вызывает NewPC->SeamlessTravelFrom(PC)
620     Вызывает SwapPlayerControllers(PC, NewPC)
621     Записывает в PC значение NewPC
622     Записывает в C значение NewPC
624   Иначе
626     Вызывает UE_LOGF(LogGameMode, Warning, "HandleSeamlessTravelPlayer: Failed to spawn new PlayerController for %ls (old class %ls)", *PC->GetHumanReadableName(), *PC->GetClass()->GetName())
627     Вызывает PC->Destroy()
628     Завершает вызов без значения
632 Вызывает InitSeamlessTravelPlayer(C)
635 Вызывает GenericPlayerInitialization(C)
637 Если (PC)
640   Вызывает HandleStartingNewPlayer(PC)
```

<a id="sym-1328036"></a>

## AGameModeBase::PostSeamlessTravel

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 644 · function

```
void AGameModeBase::PostSeamlessTravel()
```

AST · строки 644–672

```
646 Если (GameSession)
648   Вызывает GameSession->PostSeamlessTravel()
653 Объявляет — TArray<AController*> OldControllerList;
654 Цикл — for (auto It = GetWorld()->GetControllerIterator(); It; ++It)
656   Вызывает OldControllerList.Add(It->Get())
660 Перебор — for (AController* Controller : OldControllerList)
662   Если (Controller->PlayerState)
664     Объявляет — APlayerController* PlayerController = Cast<APlayerController>(Controller);
665     Если (!PlayerController || PlayerController->HasClientLoadedCurrentWorld())
668       Вызывает HandleSeamlessTravelPlayer(Controller)
```

<a id="sym-1328037"></a>

## AGameModeBase::StartToLeaveMap

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 674 · function

```
void AGameModeBase::StartToLeaveMap()
```

AST · строки 674–677

```
675 Пустое тело функции.
```

<a id="sym-1328038"></a>

## AGameModeBase::GameWelcomePlayer

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 679 · function

```
void AGameModeBase::GameWelcomePlayer(UNetConnection * Connection,FString & RedirectURL)
```

AST · строки 679–682

```
680 Пустое тело функции.
```

<a id="sym-1328039"></a>

## AGameModeBase::PreLogin

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 684 · function

```
void AGameModeBase::PreLogin(const FString & Options,const FString & Address,const FUniqueNetIdRepl & UniqueId,FString & ErrorMessage)
```

AST · строки 684–698

```
687 Объявляет — const bool bUniqueIdCheckOk = (!UniqueId.IsValid() || UOnlineEngineInterface::Get()->IsCompatibleUniqueNetId(UniqueId));
688 Если (bUniqueIdCheckOk)
690   Записывает в ErrorMessage значение GameSession->ApproveLogin(Options)
692 Иначе
694   Записывает в ErrorMessage значение TEXT("incompatible_unique_net_id")
697 Вызывает FGameModeEvents::GameModePreLoginEvent.Broadcast(this, UniqueId, ErrorMessage)
```

<a id="sym-1328040"></a>

## AGameModeBase::PreLoginAsync

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 700 · function

```
void AGameModeBase::PreLoginAsync(const FString & Options,const FString & Address,const FUniqueNetIdRepl & UniqueId,const FOnPreLoginCompleteDelegate & OnComplete)
```

AST · строки 700–705

```
702 Объявляет — FString ErrorMessage;
703 Вызывает PreLogin(Options, Address, UniqueId, ErrorMessage)
704 Вызывает OnComplete.ExecuteIfBound(ErrorMessage)
```

<a id="sym-1328041"></a>

## AGameModeBase::Login

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 707 · function

```
APlayerController * AGameModeBase::Login(UPlayer * NewPlayer,ENetRole InRemoteRole,const FString & Portal,const FString & Options,const FUniqueNetIdRepl & UniqueId,FString & ErrorMessage)
```

AST · строки 707–739

```
709 Если (GameSession == nullptr)
711   Записывает в ErrorMessage значение TEXT("Failed to spawn player controller, GameSession is null")
712   Возвращает nullptr
715 Записывает в ErrorMessage значение GameSession->ApproveLogin(Options)
716 Если (!ErrorMessage.IsEmpty())
718   Возвращает nullptr
721 Объявляет — APlayerController* const NewPlayerController = SpawnPlayerController(InRemoteRole, Options);
722 Если (NewPlayerController == nullptr)
725   Вызывает UE_LOGF(LogGameMode, Log, "Login: Couldn't spawn player controller of class %ls", PlayerControllerClass ? *PlayerControllerClass->GetName() : TEXT("NULL"))
726   Записывает в ErrorMessage значение FString::Printf(TEXT("Failed to spawn player controller"))
727   Возвращает nullptr
731 Записывает в ErrorMessage значение InitNewPlayer(NewPlayerController, UniqueId, Options, Portal)
732 Если (!ErrorMessage.IsEmpty())
734   Вызывает NewPlayerController->Destroy()
735   Возвращает nullptr
738 Возвращает NewPlayerController
```

<a id="sym-1328042"></a>

## AGameModeBase::SpawnPlayerController

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 741 · function

```
APlayerController * AGameModeBase::SpawnPlayerController(ENetRole InRemoteRole,const FString & Options)
```

AST · строки 741–749

```
743 Если (Options.Contains(FString("SpectatorOnly=1")) && ReplaySpectatorPlayerControllerClass != nullptr)
745   Возвращает SpawnPlayerControllerCommon(InRemoteRole, FVector::ZeroVector, FRotator::ZeroRotator, ReplaySpectatorPlayerControllerClass)
748 Возвращает SpawnPlayerControllerCommon(InRemoteRole, FVector::ZeroVector, FRotator::ZeroRotator, PlayerControllerClass)
```

<a id="sym-1328043"></a>

## AGameModeBase::SpawnPlayerControllerCommon

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 751 · function

```
APlayerController * AGameModeBase::SpawnPlayerControllerCommon(ENetRole InRemoteRole,FVector const & SpawnLocation,FRotator const & SpawnRotation,TSubclassOf<APlayerController> InPlayerControllerClass)
```

AST · строки 751–770

```
753 Объявляет — FActorSpawnParameters SpawnInfo;
754 Записывает в SpawnInfo.Instigator значение GetInstigator()
755 Обновляет SpawnInfo.ObjectFlags операцией |= с RF_Transient
756 Записывает в SpawnInfo.bDeferConstruction значение true
757 Объявляет — APlayerController* NewPC = GetWorld()->SpawnActor<APlayerController>(InPlayerControllerClass, SpawnLocation, SpawnRotation, SpawnInfo);
758 Если (NewPC)
760   Если (InRemoteRole == ROLE_SimulatedProxy)
763     Вызывает NewPC->SetAsLocalPlayerController()
766   Вызывает UGameplayStatics::FinishSpawningActor(NewPC, FTransform(SpawnRotation, SpawnLocation))
769 Возвращает NewPC
```

<a id="sym-1328044"></a>

## AGameModeBase::InitNewPlayer

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 772 · function

```
FString AGameModeBase::InitNewPlayer(APlayerController * NewPlayerController,const FUniqueNetIdRepl & UniqueId,const FString & Options,const FString & Portal)
```

AST · строки 772–809

```
774 Вызывает check(NewPlayerController)
777 Если (NewPlayerController->PlayerState == nullptr)
779   Возвращает FString("PlayerState is null")
783 Вызывает GameSession->RegisterPlayer(NewPlayerController, UniqueId, UGameplayStatics::HasOption(Options, TEXT("bIsFromInvite")))
786 Объявляет — FString ErrorMessage;
787 Если (!UpdatePlayerStartSpot(NewPlayerController, Portal, ErrorMessage))
789   Вызывает UE_LOGF(LogGameMode, Warning, "InitNewPlayer: %ls", *ErrorMessage)
793 Объявляет — bool bSpectator = FCString::Stricmp(*UGameplayStatics::ParseOption(Options, TEXT("SpectatorOnly")), TEXT("1")) == 0;
794 Если (bSpectator || MustSpectate(NewPlayerController))
796   Вызывает NewPlayerController->StartSpectatingOnly()
800 Объявляет — FString InName = UGameplayStatics::ParseOption(Options, TEXT("Name")).Left(20);
801 Если (InName.IsEmpty())
803   Записывает в InName значение FString::Printf(TEXT("%s%i"), *DefaultPlayerName.ToString(), NewPlayerController->PlayerState->GetPlayerId())
806 Вызывает ChangeName(NewPlayerController, InName, false)
808 Возвращает ErrorMessage
```

<a id="sym-1328045"></a>

## AGameModeBase::InitSeamlessTravelPlayer

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 811 · function

```
void AGameModeBase::InitSeamlessTravelPlayer(AController * NewController)
```

AST · строки 811–836

```
813 Объявляет — APlayerController* NewPC = Cast<APlayerController>(NewController);
815 Объявляет — FString ErrorMessage;
816 Если (!UpdatePlayerStartSpot(NewController, TEXT(""), ErrorMessage))
818   Вызывает UE_LOGF(LogGameMode, Warning, "InitSeamlessTravelPlayer: %ls", *ErrorMessage)
821 Если (NewPC != nullptr)
823   Вызывает NewPC->PostSeamlessTravel()
825   Если (MustSpectate(NewPC))
827     Вызывает NewPC->StartSpectatingOnly()
829   Иначе
831     Записывает в NewPC->bPlayerIsWaiting значение true
832     Вызывает NewPC->ChangeState(NAME_Spectating)
833     Вызывает NewPC->ClientGotoState(NAME_Spectating)
```

<a id="sym-1328046"></a>

## AGameModeBase::UpdatePlayerStartSpot

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 838 · function

```
bool AGameModeBase::UpdatePlayerStartSpot(AController * Player,const FString & Portal,FString & OutErrorMessage)
```

AST · строки 838–855

```
840 Вызывает OutErrorMessage.Reset()
842 Объявляет — AActor* const StartSpot = FindPlayerStart(Player, Portal);
843 Если (StartSpot != nullptr)
845   Объявляет — FRotator StartRotation(0, StartSpot->GetActorRotation().Yaw, 0);
846   Вызывает Player->SetInitialLocationAndRotation(StartSpot->GetActorLocation(), StartRotation)
848   Записывает в Player->StartSpot значение StartSpot
850   Возвращает true
853 Записывает в OutErrorMessage значение FString::Printf(TEXT("Could not find a starting spot"))
854 Возвращает false
```

<a id="sym-1328047"></a>

## AGameModeBase::ShouldStartInCinematicMode

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 857 · function

```
bool AGameModeBase::ShouldStartInCinematicMode(APlayerController * Player,bool & OutHidePlayer,bool & OutHideHUD,bool & OutDisableMovement,bool & OutDisableTurning)
```

AST · строки 857–885

```
859 Объявляет — ULocalPlayer* LocPlayer = Player->GetLocalPlayer();
860 Если (!LocPlayer)
862   Возвращает false
865 Ветка препроцессора — #if WITH_EDITOR
867   Если (LocPlayer->ViewportClient && LocPlayer->ViewportClient->Viewport)
869     Если (auto* MovieSceneCapture = IMovieSceneCaptureModule::Get().GetFirstActiveMovieSceneCapture())
871       Объявляет — const FMovieSceneCaptureSettings& Settings = MovieSceneCapture->GetSettings();
872       Если (Settings.bCinematicMode)
874         Записывает в OutDisableMovement значение !Settings.bAllowMovement
875         Записывает в OutDisableTurning значение !Settings.bAllowTurning
876         Записывает в OutHidePlayer значение !Settings.bShowPlayer
877         Записывает в OutHideHUD значение !Settings.bShowHUD
878         Возвращает true
884 Возвращает false
```

<a id="sym-1328048"></a>

## AGameModeBase::InitializeHUDForPlayer_Implementation

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 889 · function

```
void AGameModeBase::InitializeHUDForPlayer_Implementation(APlayerController * NewPlayer)
```

Передаёт управление NewPlayer->ClientSetHUD с аргументами HUDClass. Сам вызов записан как отдельная инструкция.

AST · строки 889–893

```
892 Вызывает NewPlayer->ClientSetHUD(HUDClass)
```

<a id="sym-1328049"></a>

## AGameModeBase::UpdateGameplayMuteList

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 897 · function

```
void AGameModeBase::UpdateGameplayMuteList(APlayerController * aPlayer)
```

AST · строки 897–904

```
899 Если (aPlayer)
901   Записывает в aPlayer->MuteList.bHasVoiceHandshakeCompleted значение true
902   Вызывает aPlayer->ClientVoiceHandshakeComplete()
```

<a id="sym-1328050"></a>

## AGameModeBase::ReplicateStreamingStatus

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 906 · function

```
void AGameModeBase::ReplicateStreamingStatus(APlayerController * PC)
```

AST · строки 906–971

```
908 Объявляет — UWorld* MyWorld = GetWorld();
910 Если (MyWorld->GetWorldSettings()->bUseClientSideLevelStreamingVolumes)
913   Завершает вызов без значения
917 Если (Cast<ULocalPlayer>(PC->Player) == nullptr && Cast<UChildConnection>(PC->Player) == nullptr)
920   Если (MyWorld->CommittedPersistentLevelName != NAME_None)
922     Вызывает PC->ClientPrepareMapChange(MyWorld->CommittedPersistentLevelName, true, true)
924     Вызывает PC->ClientCommitMapChange()
927   Если (MyWorld->GetStreamingLevels().Num() > 0)
930     Объявляет — TArray<FUpdateLevelStreamingLevelStatus> LevelStatuses;
931     Перебор — for (ULevelStreaming* TheLevel : MyWorld->GetStreamingLevels())
933       Если (TheLevel && TheLevel->CanReplicateStreamingStatus())
935         Объявляет — const ULevel* LoadedLevel = TheLevel->GetLoadedLevel();
937         Объявляет — const bool bTheLevelShouldBeVisible = TheLevel->ShouldBeVisible();
938         Объявляет — const bool bTheLevelShouldBeLoaded = TheLevel->ShouldBeLoaded();
940         Вызывает UE_LOGF(LogGameMode, Verbose, "ReplicateStreamingStatus: %ls %i %i %i %ls %i", *TheLevel->GetWorldAssetPackageName(), bTheLevelShouldBeVisible, LoadedLevel && LoadedLevel->bIsVisible, bTheLevelShouldBeLoaded, *GetNameSafe(LoadedLevel), TheLevel->HasLoadRequestPending())
948         Объявляет — FUpdateLevelStreamingLevelStatus& LevelStatus = *new( LevelStatuses ) FUpdateLevelStreamingLevelStatus();
949         Записывает в LevelStatus.PackageName значение PC->NetworkRemapPath(TheLevel->GetWorldAssetPackageFName(), false)
950         Записывает в LevelStatus.bNewShouldBeLoaded значение bTheLevelShouldBeLoaded
951         Записывает в LevelStatus.bNewShouldBeVisible значение bTheLevelShouldBeVisible
952         Записывает в LevelStatus.bNewShouldBlockOnLoad значение TheLevel->bShouldBlockOnLoad
953         Записывает в LevelStatus.bNewShouldBlockOnUnload значение TheLevel->bShouldBlockOnUnload
954         Записывает в LevelStatus.LODIndex значение TheLevel->GetLevelLODIndex()
957     Вызывает PC->ClientUpdateMultipleLevelsStreamingStatus( LevelStatuses )
958     Вызывает PC->ClientFlushLevelStreaming()
962   Если (MyWorld->PreparingLevelNames.Num() > 0)
964     Цикл — for (int32 LevelIndex = 0; LevelIndex < MyWorld->PreparingLevelNames.Num(); LevelIndex++)
966       Вызывает PC->ClientPrepareMapChange(MyWorld->PreparingLevelNames[LevelIndex], LevelIndex == 0, LevelIndex == MyWorld->PreparingLevelNames.Num() - 1)
```

<a id="sym-1328051"></a>

## AGameModeBase::GenericPlayerInitialization

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 973 · function

```
void AGameModeBase::GenericPlayerInitialization(AController * C)
```

AST · строки 973–999

```
975 Объявляет — APlayerController* PC = Cast<APlayerController>(C);
976 Если (PC != nullptr)
978   Вызывает InitializeHUDForPlayer(PC)
981   Вызывает UpdateGameplayMuteList(PC)
983   Если (GameSession != nullptr)
986     Вызывает PC->ClientEnableNetworkVoice(!GameSession->RequiresPushToTalk())
989   Вызывает ReplicateStreamingStatus(PC)
991   Объявляет — bool HidePlayer = false, HideHUD = false, DisableMovement = false, DisableTurning = false;
994   Если (ShouldStartInCinematicMode(PC, HidePlayer, HideHUD, DisableMovement, DisableTurning))
996     Вызывает PC->SetCinematicMode(true, HidePlayer, HideHUD, DisableMovement, DisableTurning)
```

<a id="sym-1328052"></a>

## AGameModeBase::PostLogin

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1001 · function

```
void AGameModeBase::PostLogin(APlayerController * NewPlayer)
```

AST · строки 1001–1036

```
1005 Вызывает GenericPlayerInitialization(NewPlayer)
1009 Объявляет — UWorld* World = GetWorld();
1011 Вызывает NewPlayer->ClientCapBandwidth(NewPlayer->Player->CurrentNetSpeed)
1013 Если (MustSpectate(NewPlayer))
1015   Вызывает NewPlayer->ClientGotoState(NAME_Spectating)
1017 Иначе
1020   Объявляет — const FUniqueNetIdRepl& NewPlayerStateUniqueId = NewPlayer->PlayerState->GetUniqueId();
1021   Если (NewPlayerStateUniqueId.IsValid() && NewPlayerStateUniqueId.IsV1())
1023     Вызывает GetGameInstance()->AddUserToReplay(NewPlayerStateUniqueId.ToString())
1027 Если (GameSession)
1029   Вызывает GameSession->PostLogin(NewPlayer)
1032 Вызывает OnPostLogin(NewPlayer)
1035 Вызывает HandleStartingNewPlayer(NewPlayer)
```

<a id="sym-1328053"></a>

## AGameModeBase::DispatchPostLogin

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1038 · function

```
void AGameModeBase::DispatchPostLogin(AController * NewPlayer)
```

AST · строки 1038–1040

```
1039 Пустое тело функции.
```

<a id="sym-1328054"></a>

## AGameModeBase::OnPostLogin

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1042 · function

```
void AGameModeBase::OnPostLogin(AController * NewPlayer)
```

AST · строки 1042–1049

```
1044 Если (APlayerController* NewPC = Cast<APlayerController>(NewPlayer))
1046   Вызывает K2_PostLogin(NewPC)
1047   Вызывает FGameModeEvents::GameModePostLoginEvent.Broadcast(this, NewPC)
```

<a id="sym-1328055"></a>

## AGameModeBase::Logout

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1051 · function

```
void AGameModeBase::Logout(AController * Exiting)
```

AST · строки 1051–1064

```
1053 Объявляет — APlayerController* PC = Cast<APlayerController>(Exiting);
1054 Если (PC != nullptr)
1056   Вызывает FGameModeEvents::GameModeLogoutEvent.Broadcast(this, Exiting)
1057   Вызывает K2_OnLogout(Exiting)
1059   Если (GameSession)
1061     Вызывает GameSession->NotifyLogout(PC)
```

<a id="sym-1328056"></a>

## AGameModeBase::HandleStartingNewPlayer_Implementation

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1068 · function

```
void AGameModeBase::HandleStartingNewPlayer_Implementation(APlayerController * NewPlayer)
```

AST · строки 1068–1076

```
1071 Если (!bStartPlayersAsSpectators && !MustSpectate(NewPlayer) && PlayerCanRestart(NewPlayer))
1074   Вызывает RestartPlayer(NewPlayer)
```

<a id="sym-1328057"></a>

## AGameModeBase::MustSpectate_Implementation

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1078 · function

```
bool AGameModeBase::MustSpectate_Implementation(APlayerController * NewPlayerController) const
```

AST · строки 1078–1086

```
1080 Если (!NewPlayerController || !NewPlayerController->PlayerState)
1082   Возвращает false
1085 Возвращает NewPlayerController->PlayerState->IsOnlyASpectator()
```

<a id="sym-1328058"></a>

## AGameModeBase::CanSpectate_Implementation

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1088 · function

```
bool AGameModeBase::CanSpectate_Implementation(APlayerController * Viewer,APlayerState * ViewTarget)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1088–1091

```
1090 Возвращает true
```

<a id="sym-1328059"></a>

## AGameModeBase::ChoosePlayerStart_Implementation

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1093 · function

```
AActor * AGameModeBase::ChoosePlayerStart_Implementation(AController * Player)
```

AST · строки 1093–1138

```
1096 Объявляет — APlayerStart* FoundPlayerStart = nullptr;
1097 Объявляет — UClass* PawnClass = GetDefaultPawnClassForController(Player);
1098 Объявляет — APawn* PawnToFit = PawnClass ? PawnClass->GetDefaultObject<APawn>() : nullptr;
1099 Объявляет — TArray<APlayerStart*> UnOccupiedStartPoints;
1100 Объявляет — TArray<APlayerStart*> OccupiedStartPoints;
1101 Объявляет — UWorld* World = GetWorld();
1102 Цикл — for (TActorIterator<APlayerStart> It(World); It; ++It)
1104   Объявляет — APlayerStart* PlayerStart = *It;
1106   Если (PlayerStart->IsA<APlayerStartPIE>())
1109     Записывает в FoundPlayerStart значение PlayerStart
1110     Выходит из ближайшего цикла или switch — break;
1112   Иначе
1114     Объявляет — FVector ActorLocation = PlayerStart->GetActorLocation();
1115     Объявляет — const FRotator ActorRotation = PlayerStart->GetActorRotation();
1116     Если (!World->EncroachingBlockingGeometry(PawnToFit, ActorLocation, ActorRotation))
1118       Вызывает UnOccupiedStartPoints.Add(PlayerStart)
1120     Иначе
1120       Если (World->FindTeleportSpot(PawnToFit, ActorLocation, ActorRotation))
1122         Вызывает OccupiedStartPoints.Add(PlayerStart)
1126 Если (FoundPlayerStart == nullptr)
1128   Если (UnOccupiedStartPoints.Num() > 0)
1130     Записывает в FoundPlayerStart значение UnOccupiedStartPoints[FMath::RandRange(0, UnOccupiedStartPoints.Num() - 1)]
1132   Иначе
1132     Если (OccupiedStartPoints.Num() > 0)
1134       Записывает в FoundPlayerStart значение OccupiedStartPoints[FMath::RandRange(0, OccupiedStartPoints.Num() - 1)]
1137 Возвращает FoundPlayerStart
```

<a id="sym-1328060"></a>

## AGameModeBase::ShouldSpawnAtStartSpot

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1142 · function

```
bool AGameModeBase::ShouldSpawnAtStartSpot(AController * Player)
```

AST · строки 1142–1145

```
1144 Возвращает (Player != nullptr && Player->StartSpot != nullptr)
```

<a id="sym-1328061"></a>

## AGameModeBase::FindPlayerStart_Implementation

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1149 · function

```
AActor * AGameModeBase::FindPlayerStart_Implementation(AController * Player,const FString & IncomingName)
```

AST · строки 1149–1192

```
1151 Объявляет — UWorld* World = GetWorld();
1154 Если (!IncomingName.IsEmpty())
1156   Объявляет — const FName IncomingPlayerStartTag = FName(*IncomingName);
1157   Цикл — for (TActorIterator<APlayerStart> It(World); It; ++It)
1159     Объявляет — APlayerStart* Start = *It;
1160     Если (Start && Start->PlayerStartTag == IncomingPlayerStartTag)
1162       Возвращает Start
1168 Если (ShouldSpawnAtStartSpot(Player))
1170   Если (AActor* PlayerStartSpot = Player->StartSpot.Get())
1172     Возвращает PlayerStartSpot
1174   Иначе
1176     Вызывает UE_LOGF(LogGameMode, Error, "FindPlayerStart: ShouldSpawnAtStartSpot returned true but the Player StartSpot was null.")
1180 Объявляет — AActor* BestStart = ChoosePlayerStart(Player);
1181 Если (BestStart == nullptr)
1184   Вызывает UE_LOGF(LogGameMode, Log, "FindPlayerStart: PATHS NOT DEFINED or NO PLAYERSTART with positive rating")
1188   Записывает в BestStart значение World->GetWorldSettings()
1191 Возвращает BestStart
```

<a id="sym-1328062"></a>

## AGameModeBase::K2_FindPlayerStart

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1196 · function

```
AActor * AGameModeBase::K2_FindPlayerStart(AController * Player,const FString & IncomingName)
```

Возвращает результат FindPlayerStart с аргументами Player, IncomingName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1196–1199

```
1198 Возвращает FindPlayerStart(Player, IncomingName)
```

<a id="sym-1328063"></a>

## AGameModeBase::PlayerCanRestart_Implementation

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1203 · function

```
bool AGameModeBase::PlayerCanRestart_Implementation(APlayerController * Player)
```

AST · строки 1203–1212

```
1205 Если (Player == nullptr || Player->IsPendingKillPending())
1207   Возвращает false
1211 Возвращает Player->CanRestartPlayer()
```

<a id="sym-1328064"></a>

## AGameModeBase::SpawnDefaultPawnFor_Implementation

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1214 · function

```
APawn * AGameModeBase::SpawnDefaultPawnFor_Implementation(AController * NewPlayer,AActor * StartSpot)
```

AST · строки 1214–1223

```
1217 Объявляет — FRotator StartRotation(ForceInit);
1218 Записывает в StartRotation.Yaw значение StartSpot->GetActorRotation().Yaw
1219 Объявляет — FVector StartLocation = StartSpot->GetActorLocation();
1221 Объявляет — FTransform Transform = FTransform(StartRotation, StartLocation);
1222 Возвращает SpawnDefaultPawnAtTransform(NewPlayer, Transform)
```

<a id="sym-1328065"></a>

## AGameModeBase::SpawnDefaultPawnAtTransform_Implementation

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1225 · function

```
APawn * AGameModeBase::SpawnDefaultPawnAtTransform_Implementation(AController * NewPlayer,const FTransform & SpawnTransform)
```

AST · строки 1225–1237

```
1227 Объявляет — FActorSpawnParameters SpawnInfo;
1228 Записывает в SpawnInfo.Instigator значение GetInstigator()
1229 Обновляет SpawnInfo.ObjectFlags операцией |= с RF_Transient
1230 Объявляет — UClass* PawnClass = GetDefaultPawnClassForController(NewPlayer);
1231 Объявляет — APawn* ResultPawn = GetWorld()->SpawnActor<APawn>(PawnClass, SpawnTransform, SpawnInfo);
1232 Если (!ResultPawn)
1234   Вызывает UE_LOGF(LogGameMode, Warning, "SpawnDefaultPawnAtTransform: Couldn't spawn Pawn of type %ls at %ls", *GetNameSafe(PawnClass), *SpawnTransform.ToHumanReadableString())
1236 Возвращает ResultPawn
```

<a id="sym-1328066"></a>

## AGameModeBase::RestartPlayer

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1241 · function

```
void AGameModeBase::RestartPlayer(AController * NewPlayer)
```

AST · строки 1241–1262

```
1243 Если (NewPlayer == nullptr || NewPlayer->IsPendingKillPending())
1245   Завершает вызов без значения
1248 Объявляет — AActor* StartSpot = FindPlayerStart(NewPlayer);
1251 Если (StartSpot == nullptr)
1254   Если (NewPlayer->StartSpot != nullptr)
1256     Записывает в StartSpot значение NewPlayer->StartSpot.Get()
1257     Вызывает UE_LOGF(LogGameMode, Warning, "RestartPlayer: Player start not found, using last start spot")
1261 Вызывает RestartPlayerAtPlayerStart(NewPlayer, StartSpot)
```

<a id="sym-1328067"></a>

## AGameModeBase::RestartPlayerAtPlayerStart

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1264 · function

```
void AGameModeBase::RestartPlayerAtPlayerStart(AController * NewPlayer,AActor * StartSpot)
```

AST · строки 1264–1313

```
1266 Если (NewPlayer == nullptr || NewPlayer->IsPendingKillPending())
1268   Завершает вызов без значения
1271 Если (!StartSpot)
1273   Вызывает UE_LOGF(LogGameMode, Warning, "RestartPlayerAtPlayerStart: Player start not found")
1274   Завершает вызов без значения
1277 Объявляет — FRotator SpawnRotation = StartSpot->GetActorRotation();
1279 Вызывает UE_LOGF(LogGameMode, Verbose, "RestartPlayerAtPlayerStart %ls", (NewPlayer && NewPlayer->PlayerState) ? *NewPlayer->PlayerState->GetPlayerName() : TEXT("Unknown"))
1281 Если (MustSpectate(Cast<APlayerController>(NewPlayer)))
1283   Вызывает UE_LOGF(LogGameMode, Verbose, "RestartPlayerAtPlayerStart: Tried to restart a spectator-only player!")
1284   Завершает вызов без значения
1287 Если (NewPlayer->GetPawn() != nullptr)
1290   Записывает в SpawnRotation значение NewPlayer->GetPawn()->GetActorRotation()
1292 Иначе
1292   Если (GetDefaultPawnClassForController(NewPlayer) != nullptr)
1295     Объявляет — APawn* NewPawn = SpawnDefaultPawnFor(NewPlayer, StartSpot);
1296     Если (IsValid(NewPawn))
1298       Вызывает NewPlayer->SetPawn(NewPawn)
1302 Если (!IsValid(NewPlayer->GetPawn()))
1304   Вызывает FailedToRestartPlayer(NewPlayer)
1306 Иначе
1309   Вызывает InitStartSpot(StartSpot, NewPlayer)
1311   Вызывает FinishRestartPlayer(NewPlayer, SpawnRotation)
```

<a id="sym-1328068"></a>

## AGameModeBase::RestartPlayerAtTransform

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1315 · function

```
void AGameModeBase::RestartPlayerAtTransform(AController * NewPlayer,const FTransform & SpawnTransform)
```

AST · строки 1315–1355

```
1317 Если (NewPlayer == nullptr || NewPlayer->IsPendingKillPending())
1319   Завершает вызов без значения
1322 Вызывает UE_LOGF(LogGameMode, Verbose, "RestartPlayerAtTransform %ls", (NewPlayer && NewPlayer->PlayerState) ? *NewPlayer->PlayerState->GetPlayerName() : TEXT("Unknown"))
1324 Если (MustSpectate(Cast<APlayerController>(NewPlayer)))
1326   Вызывает UE_LOGF(LogGameMode, Verbose, "RestartPlayerAtTransform: Tried to restart a spectator-only player!")
1327   Завершает вызов без значения
1330 Объявляет — FRotator SpawnRotation = SpawnTransform.GetRotation().Rotator();
1332 Если (NewPlayer->GetPawn() != nullptr)
1335   Записывает в SpawnRotation значение NewPlayer->GetPawn()->GetActorRotation()
1337 Иначе
1337   Если (GetDefaultPawnClassForController(NewPlayer) != nullptr)
1340     Объявляет — APawn* NewPawn = SpawnDefaultPawnAtTransform(NewPlayer, SpawnTransform);
1341     Если (IsValid(NewPawn))
1343       Вызывает NewPlayer->SetPawn(NewPawn)
1347 Если (!IsValid(NewPlayer->GetPawn()))
1349   Вызывает FailedToRestartPlayer(NewPlayer)
1351 Иначе
1353   Вызывает FinishRestartPlayer(NewPlayer, SpawnRotation)
```

<a id="sym-1328069"></a>

## AGameModeBase::FailedToRestartPlayer

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1357 · function

```
void AGameModeBase::FailedToRestartPlayer(AController * NewPlayer)
```

Передаёт управление NewPlayer->FailedToSpawnPawn без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1357–1360

```
1359 Вызывает NewPlayer->FailedToSpawnPawn()
```

<a id="sym-1328070"></a>

## AGameModeBase::FinishRestartPlayer

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1362 · function

```
void AGameModeBase::FinishRestartPlayer(AController * NewPlayer,const FRotator & StartRotation)
```

AST · строки 1362–1384

```
1364 Вызывает NewPlayer->Possess(NewPlayer->GetPawn())
1367 Если (!IsValid(NewPlayer->GetPawn()))
1369   Вызывает FailedToRestartPlayer(NewPlayer)
1371 Иначе
1374   Вызывает NewPlayer->ClientSetRotation(NewPlayer->GetPawn()->GetActorRotation(), true)
1376   Объявляет — FRotator NewControllerRot = StartRotation;
1377   Записывает в NewControllerRot.Roll значение 0.f
1378   Вызывает NewPlayer->SetControlRotation(NewControllerRot)
1380   Вызывает SetPlayerDefaults(NewPlayer->GetPawn())
1382   Вызывает K2_OnRestartPlayer(NewPlayer)
```

<a id="sym-1328071"></a>

## AGameModeBase::InitStartSpot_Implementation

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1388 · function

```
void AGameModeBase::InitStartSpot_Implementation(AActor * StartSpot,AController * NewPlayer)
```

AST · строки 1388–1391

```
1389 Пустое тело функции.
```

<a id="sym-1328072"></a>

## AGameModeBase::SetPlayerDefaults

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1396 · function

```
void AGameModeBase::SetPlayerDefaults(APawn * PlayerPawn)
```

Передаёт управление PlayerPawn->SetPlayerDefaults без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1396–1399

```
1398 Вызывает PlayerPawn->SetPlayerDefaults()
```

<a id="sym-1328073"></a>

## AGameModeBase::ChangeName

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1401 · function

```
void AGameModeBase::ChangeName(AController * Other,const FString & S,bool bNameChange)
```

AST · строки 1401–1409

```
1403 Если (Other && !S.IsEmpty())
1405   Вызывает Other->PlayerState->SetPlayerName(S)
1407   Вызывает K2_OnChangeName(Other, S, bNameChange)
```

<a id="sym-1328074"></a>

## AGameModeBase::AllowCheats

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1411 · function

```
bool AGameModeBase::AllowCheats(APlayerController * P)
```

AST · строки 1411–1414

```
1413 Возвращает (GetNetMode() == NM_Standalone || GIsEditor)
```

<a id="sym-1328075"></a>

## AGameModeBase::IsHandlingReplays

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1416 · function

```
bool AGameModeBase::IsHandlingReplays()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1416–1419

```
1418 Возвращает false
```

<a id="sym-1328076"></a>

## AGameModeBase::SpawnPlayerFromSimulate

Source/Runtime/Engine/Private/GameModeBase.cpp, строка 1421 · function

```
bool AGameModeBase::SpawnPlayerFromSimulate(const FVector & NewLocation,const FRotator & NewRotation)
```

AST · строки 1421–1466

```
1423 Ветка препроцессора — #if WITH_EDITOR
1424   Объявляет — APlayerController* PC = GetGameInstance()->GetFirstLocalPlayerController();
1425   Если (PC != nullptr)
1427     Вызывает PC->PlayerState->SetIsOnlyASpectator(false)
1429     Объявляет — bool bNeedsRestart = true;
1430     Если (PC->GetPawn() == nullptr)
1433       Перебор — for (APawn* Pawn : TActorRange<APawn>(GetWorld()))
1435         Если (Pawn->AutoPossessPlayer == EAutoReceiveInput::Player0)
1437           Если (Pawn->GetController() == nullptr)
1439             Вызывает PC->Possess(Pawn)
1440             Записывает в bNeedsRestart значение false
1442           Выходит из ближайшего цикла или switch — break;
1447     Если (bNeedsRestart)
1449       Вызывает RestartPlayer(PC)
1451       Если (PC->GetPawn())
1454         Если (PC->StartSpot == nullptr || Cast<AWorldSettings>(PC->StartSpot.Get()))
1456           Объявляет — const FVector Location = NewLocation;
1457           Объявляет — const FRotator Rotation = NewRotation;
1458           Вызывает PC->SetControlRotation(Rotation)
1459           Вызывает PC->GetPawn()->TeleportTo(Location, Rotation)
1465 Возвращает true
```

<a id="sym-1328077"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/GameNetworkManager.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGameNetworkManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1328078"></a>

## AGameNetworkManager::AGameNetworkManager

Source/Runtime/Engine/Private/GameNetworkManager.cpp, строка 20 · function

```
AGameNetworkManager::AGameNetworkManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–55

```
21 Инициализирует — : Super(ObjectInitializer)
23 Записывает в BadPacketLossThreshold значение 0.05f
24 Записывает в SeverePacketLossThreshold значение 0.15f
25 Записывает в BadPingThreshold значение 200
26 Записывает в SeverePingThreshold значение 500
28 Записывает в MoveRepSize значение 42.0f
29 Записывает в MAXPOSITIONERRORSQUARED значение 3.0f
30 Записывает в MAXNEARZEROVELOCITYSQUARED значение 9.0f
31 Записывает в CLIENTADJUSTUPDATECOST значение 180.0f
32 Записывает в MAXCLIENTUPDATEINTERVAL значение 0.25f
33 Записывает в MaxClientForcedUpdateDuration значение 1.0f
34 Записывает в ServerForcedUpdateHitchThreshold значение 0.150f
35 Записывает в ServerForcedUpdateHitchCooldown значение 0.100f
36 Записывает в MaxMoveDeltaTime значение 0.125f
37 Записывает в MaxClientSmoothingDeltaTime значение 0.50f
38 Записывает в ClientNetSendMoveDeltaTime значение 0.0166f
39 Записывает в ClientNetSendMoveDeltaTimeThrottled значение 0.0222f
40 Записывает в ClientNetSendMoveDeltaTimeStationary значение 0.0166f
41 Записывает в ClientNetSendMoveThrottleAtNetSpeed значение 10000
42 Записывает в ClientNetSendMoveThrottleOverPlayerCount значение 10
43 Записывает в ClientAuthorativePosition значение false
44 Записывает в ClientErrorUpdateRateLimit значение 0.0f
45 Записывает в ClientNetCamUpdateDeltaTime значение 0.0166f
46 Записывает в ClientNetCamUpdatePositionLimit значение 1000.0f
47 Записывает в bMovementTimeDiscrepancyDetection значение false
48 Записывает в bMovementTimeDiscrepancyResolution значение false
49 Записывает в MovementTimeDiscrepancyMaxTimeMargin значение 0.25f
50 Записывает в MovementTimeDiscrepancyMinTimeMargin значение -0.25f
51 Записывает в MovementTimeDiscrepancyResolutionRate значение 1.0f
52 Записывает в MovementTimeDiscrepancyDriftAllowance значение 0.0f
53 Записывает в bMovementTimeDiscrepancyForceCorrectionsDuringResolution значение false
54 Записывает в bUseDistanceBasedRelevancy значение true
```

<a id="sym-1328079"></a>

## AGameNetworkManager::EnableStandbyCheatDetection

Source/Runtime/Engine/Private/GameNetworkManager.cpp, строка 57 · function

```
void AGameNetworkManager::EnableStandbyCheatDetection(bool bIsEnabled)
```

AST · строки 57–83

```
59 Объявляет — UNetDriver* Driver = GetWorld()->GetNetDriver();
60 Если (Driver)
63   Если (bIsEnabled)
65     Записывает в Driver->bHasStandbyCheatTriggered значение false
66     Записывает в Driver->StandbyRxCheatTime значение StandbyRxCheatTime
67     Записывает в Driver->StandbyTxCheatTime значение StandbyTxCheatTime
68     Записывает в Driver->BadPingThreshold значение BadPingThreshold
69     Записывает в Driver->PercentMissingForRxStandby значение PercentMissingForRxStandby
70     Записывает в Driver->PercentMissingForTxStandby значение PercentMissingForTxStandby
71     Записывает в Driver->PercentForBadPing значение PercentForBadPing
72     Записывает в Driver->JoinInProgressStandbyWaitTime значение JoinInProgressStandbyWaitTime
75   Записывает в Driver->bIsStandbyCheckingEnabled значение bIsEnabled && StandbyRxCheatTime > 0.f
76   Вызывает UE_LOGF(LogGameNetworkManager, Log, "Standby check is %ls with RxTime (%f), TxTime (%f), PingThreshold (%d), JoinInProgressStandbyWaitTime (%f)", Driver->bIsStandbyCheckingEnabled ? TEXT("enabled") : TEXT("disabled"), StandbyRxCheatTime, StandbyTxCheatTime, BadPingThreshold, JoinInProgressStandbyWaitTime)
```

<a id="sym-1328080"></a>

## AGameNetworkManager::PostInitializeComponents

Source/Runtime/Engine/Private/GameNetworkManager.cpp, строка 85 · function

```
void AGameNetworkManager::PostInitializeComponents()
```

AST · строки 85–89

```
87 Вызывает Super::PostInitializeComponents()
88 Записывает в AdjustedNetSpeed значение MaxDynamicBandwidth
```

<a id="sym-1328081"></a>

## AGameNetworkManager::UpdateNetSpeedsTimer

Source/Runtime/Engine/Private/GameNetworkManager.cpp, строка 91 · function

```
void AGameNetworkManager::UpdateNetSpeedsTimer()
```

Передаёт управление UpdateNetSpeeds с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает UpdateNetSpeeds(false)
```

<a id="sym-1328082"></a>

## AGameNetworkManager::IsInLowBandwidthMode

Source/Runtime/Engine/Private/GameNetworkManager.cpp, строка 96 · function

```
bool AGameNetworkManager::IsInLowBandwidthMode()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–99

```
98 Возвращает false
```

<a id="sym-1328083"></a>

## AGameNetworkManager::UpdateNetSpeeds

Source/Runtime/Engine/Private/GameNetworkManager.cpp, строка 101 · function

```
void AGameNetworkManager::UpdateNetSpeeds(bool bIsLanMatch)
```

AST · строки 101–132

```
104 Объявляет — ENetMode NetMode = GetNetMode();
105 Если ( (NetMode == NM_DedicatedServer) || (NetMode == NM_Standalone) || bIsLanMatch )
107   Завершает вызов без значения
110 Если ( GetWorld()->TimeSeconds - LastNetSpeedUpdateTime < 1.0f )
112   Вызывает GetWorldTimerManager().SetTimer(TimerHandle_UpdateNetSpeedsTimer, this, &AGameNetworkManager::UpdateNetSpeedsTimer, 1.0f)
113   Завершает вызов без значения
116 Записывает в LastNetSpeedUpdateTime значение GetWorld()->TimeSeconds
118 Объявляет — int32 NewNetSpeed = CalculatedNetSpeed();
119 Вызывает UE_LOGF(LogNet, Log, "New Dynamic NetSpeed %i vs old %i", NewNetSpeed, AdjustedNetSpeed)
121 Если ( AdjustedNetSpeed != NewNetSpeed )
123   Записывает в AdjustedNetSpeed значение NewNetSpeed
124   Цикл — for( FConstPlayerControllerIterator Iterator = GetWorld()->GetPlayerControllerIterator(); Iterator; ++Iterator )
126     Если (APlayerController* PC = Iterator->Get())
128       Вызывает PC->SetNetSpeed(AdjustedNetSpeed)
```

<a id="sym-1328084"></a>

## AGameNetworkManager::CalculatedNetSpeed

Source/Runtime/Engine/Private/GameNetworkManager.cpp, строка 134 · function

```
int32 AGameNetworkManager::CalculatedNetSpeed()
```

AST · строки 134–145

```
136 Объявляет — int32 NumPlayers = 1;
137 Объявляет — AGameModeBase* GameMode = GetWorld()->GetAuthGameMode();
139 Если (GameMode)
141   Записывает в NumPlayers значение FMath::Max(GameMode->GetNumPlayers(), 1)
144 Возвращает FMath::Clamp(TotalNetBandwidth/NumPlayers, MinDynamicBandwidth, MaxDynamicBandwidth)
```

<a id="sym-1328085"></a>

## AGameNetworkManager::StandbyCheatDetected

Source/Runtime/Engine/Private/GameNetworkManager.cpp, строка 147 · function

```
void AGameNetworkManager::StandbyCheatDetected(EStandbyType StandbyType)
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-1328086"></a>

## AGameNetworkManager::WithinUpdateDelayBounds

Source/Runtime/Engine/Private/GameNetworkManager.cpp, строка 149 · function

```
bool AGameNetworkManager::WithinUpdateDelayBounds(APlayerController * PC,float LastUpdateTime) const
```

AST · строки 149–164

```
151 Если (!PC || !PC->Player)
152   Возвращает false
154 Объявляет — const float TimeSinceUpdate = PC->GetWorld()->GetTimeSeconds() - LastUpdateTime;
155 Если (ClientErrorUpdateRateLimit > 0.f && TimeSinceUpdate < ClientErrorUpdateRateLimit)
157   Возвращает true
159 Иначе
159   Если (TimeSinceUpdate < GetDefault<AGameNetworkManager>(GetClass())->CLIENTADJUSTUPDATECOST/PC->Player->CurrentNetSpeed)
161     Возвращает true
163 Возвращает false
```

<a id="sym-1328087"></a>

## AGameNetworkManager::ExceedsAllowablePositionError

Source/Runtime/Engine/Private/GameNetworkManager.cpp, строка 166 · function

```
bool AGameNetworkManager::ExceedsAllowablePositionError(FVector LocDiff) const
```

AST · строки 166–169

```
168 Возвращает (LocDiff | LocDiff) > GetDefault<AGameNetworkManager>(GetClass())->MAXPOSITIONERRORSQUARED
```

<a id="sym-1328088"></a>

## AGameNetworkManager::NetworkVelocityNearZero

Source/Runtime/Engine/Private/GameNetworkManager.cpp, строка 171 · function

```
bool AGameNetworkManager::NetworkVelocityNearZero(FVector InVelocity) const
```

AST · строки 171–174

```
173 Возвращает InVelocity.SizeSquared() < GetDefault<AGameNetworkManager>(GetClass())->MAXNEARZEROVELOCITYSQUARED
```

<a id="sym-1328089"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/GameSession.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogGameSession)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1328090"></a>

## GetPlayerControllerFromNetId

Source/Runtime/Engine/Private/GameSession.cpp, строка 23 · function

```
APlayerController * GetPlayerControllerFromNetId(UWorld * World,const FUniqueNetId & PlayerNetId)
```

AST · строки 23–26

```
25 Возвращает GetPlayerControllerFromNetId(World, FUniqueNetIdRepl(PlayerNetId.AsShared()))
```

<a id="sym-1328091"></a>

## GetPlayerControllerFromNetId

Source/Runtime/Engine/Private/GameSession.cpp, строка 28 · function

```
APlayerController * GetPlayerControllerFromNetId(UWorld * World,const FUniqueNetIdRepl & PlayerNetId)
```

AST · строки 28–49

```
30 Если (PlayerNetId.IsValid())
33   Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
35     Объявляет — APlayerController* PlayerController = Iterator->Get();
37     Если (PlayerController && PlayerController->PlayerState && PlayerController->PlayerState->GetUniqueId().IsValid())
40       Если (PlayerController->PlayerState->GetUniqueId() == PlayerNetId)
42         Возвращает PlayerController
48 Возвращает nullptr
```

<a id="sym-1328092"></a>

## AGameSession::AGameSession

Source/Runtime/Engine/Private/GameSession.cpp, строка 51 · function

```
AGameSession::AGameSession(const FObjectInitializer & ObjectInitializer)
```

AST · строки 51–55

```
52 Инициализирует — : Super(ObjectInitializer), MaxPartySize(INDEX_NONE)
54 Пустое тело функции.
```

<a id="sym-1328093"></a>

## AGameSession::HandleMatchIsWaitingToStart

Source/Runtime/Engine/Private/GameSession.cpp, строка 57 · function

```
void AGameSession::HandleMatchIsWaitingToStart()
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-1328094"></a>

## AGameSession::HandleMatchHasStarted

Source/Runtime/Engine/Private/GameSession.cpp, строка 61 · function

```
void AGameSession::HandleMatchHasStarted()
```

AST · строки 61–87

```
63 Объявляет — UWorld* World = GetWorld();
64 Если (UOnlineEngineInterface::Get()->DoesSessionExist(World, SessionName))
66   Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
68     Объявляет — APlayerController* PlayerController = Iterator->Get();
69     Если (PlayerController && !PlayerController->IsLocalController())
71       Вызывает PlayerController->ClientStartOnlineSession()
75   Объявляет — FOnlineSessionStartComplete CompletionDelegate = FOnlineSessionStartComplete::CreateUObject(this, &AGameSession::OnStartSessionComplete);
76   Вызывает UOnlineEngineInterface::Get()->StartSession(World, SessionName, CompletionDelegate)
79 Если (STATS && !UE_BUILD_SHIPPING)
81   Если (FParse::Param(FCommandLine::Get(), TEXT("MatchAutoStatCapture")))
83     Вызывает UE_LOGF(LogGameSession, Log, "Match has started - begin automatic stat capture")
84     Вызывает GEngine->Exec(GetWorld(), TEXT("stat startfile"))
```

<a id="sym-1328095"></a>

## AGameSession::OnStartSessionComplete

Source/Runtime/Engine/Private/GameSession.cpp, строка 89 · function

```
void AGameSession::OnStartSessionComplete(FName InSessionName,bool bWasSuccessful)
```

AST · строки 89–92

```
91 Вызывает UE_LOGF(LogGameSession, Verbose, "OnStartSessionComplete %ls bSuccess: %d", *InSessionName.ToString(), bWasSuccessful)
```

<a id="sym-1328096"></a>

## AGameSession::HandleMatchHasEnded

Source/Runtime/Engine/Private/GameSession.cpp, строка 94 · function

```
void AGameSession::HandleMatchHasEnded()
```

AST · строки 94–120

```
96 Если (STATS && !UE_BUILD_SHIPPING)
98   Если (FParse::Param(FCommandLine::Get(), TEXT("MatchAutoStatCapture")))
100     Вызывает UE_LOGF(LogGameSession, Log, "Match has ended - end automatic stat capture")
101     Вызывает GEngine->Exec(GetWorld(), TEXT("stat stopfile"))
105 Объявляет — UWorld* World = GetWorld();
106 Если (UOnlineEngineInterface::Get()->DoesSessionExist(World, SessionName))
108   Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
110     Объявляет — APlayerController* PlayerController = Iterator->Get();
111     Если (PlayerController && !PlayerController->IsLocalController())
113       Вызывает PlayerController->ClientEndOnlineSession()
117   Объявляет — FOnlineSessionStartComplete CompletionDelegate = FOnlineSessionEndComplete::CreateUObject(this, &AGameSession::OnEndSessionComplete);
118   Вызывает UOnlineEngineInterface::Get()->EndSession(World, SessionName, CompletionDelegate)
```

<a id="sym-1328097"></a>

## AGameSession::OnEndSessionComplete

Source/Runtime/Engine/Private/GameSession.cpp, строка 122 · function

```
void AGameSession::OnEndSessionComplete(FName InSessionName,bool bWasSuccessful)
```

AST · строки 122–125

```
124 Вызывает UE_LOGF(LogGameSession, Verbose, "OnEndSessionComplete %ls bSuccess: %d", *InSessionName.ToString(), bWasSuccessful)
```

<a id="sym-1328098"></a>

## AGameSession::PostReloadConfig

Source/Runtime/Engine/Private/GameSession.cpp, строка 127 · function

```
void AGameSession::PostReloadConfig(FProperty * PropertyThatWasLoaded)
```

AST · строки 127–143

```
129 Вызывает Super::PostReloadConfig(PropertyThatWasLoaded)
131 Если (!IsTemplate())
133   Если (MaxPlayersOptionOverride.IsSet())
135     Записывает в MaxPlayers значение *MaxPlayersOptionOverride
138   Если (MaxSpectatorsOptionOverride.IsSet())
140     Записывает в MaxSpectators значение *MaxSpectatorsOptionOverride
```

<a id="sym-1328099"></a>

## AGameSession::HandleStartMatchRequest

Source/Runtime/Engine/Private/GameSession.cpp, строка 145 · function

```
bool AGameSession::HandleStartMatchRequest()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 145–148

```
147 Возвращает false
```

<a id="sym-1328100"></a>

## AGameSession::InitOptions

Source/Runtime/Engine/Private/GameSession.cpp, строка 150 · function

```
void AGameSession::InitOptions(const FString & Options)
```

AST · строки 150–181

```
152 Объявляет — UWorld* const World = GetWorld();
153 Вызывает check(World)
154 Объявляет — AGameModeBase* const GameMode = World ? World->GetAuthGameMode() : nullptr;
156 Если (UGameplayStatics::HasOption(Options, TEXT("MaxPlayers")))
158   Записывает в MaxPlayers значение UGameplayStatics::GetIntOption(Options, TEXT("MaxPlayers"), MaxPlayers)
159   Записывает в MaxPlayersOptionOverride значение MaxPlayers
162 Если (UGameplayStatics::HasOption(Options, TEXT("MaxSpectators")))
164   Записывает в MaxSpectators значение UGameplayStatics::GetIntOption(Options, TEXT("MaxSpectators"), MaxSpectators)
165   Записывает в MaxSpectatorsOptionOverride значение MaxSpectators
168 Если (GameMode)
170   Объявляет — UClass* PlayerStateClass = GameMode->PlayerStateClass;
171   Объявляет — APlayerState const* const DefaultPlayerState = (PlayerStateClass ? GetDefault<APlayerState>(PlayerStateClass) : nullptr);
172   Если (DefaultPlayerState)
174     Записывает в SessionName значение DefaultPlayerState->SessionName
176   Иначе
178     Вызывает UE_LOGF(LogGameSession, Error, "Player State class is invalid for game mode: %ls!", *GameMode->GetName())
```

<a id="sym-1328101"></a>

## AGameSession::ProcessAutoLogin

Source/Runtime/Engine/Private/GameSession.cpp, строка 183 · function

```
bool AGameSession::ProcessAutoLogin()
```

AST · строки 183–196

```
185 Объявляет — UWorld* World = GetWorld();
187 Объявляет — FOnlineAutoLoginComplete CompletionDelegate = FOnlineAutoLoginComplete::CreateUObject(this, &ThisClass::OnAutoLoginComplete);
188 Если (UOnlineEngineInterface::Get()->AutoLogin(World, 0, CompletionDelegate))
191   Возвращает true
195 Возвращает false
```

<a id="sym-1328102"></a>

## AGameSession::OnAutoLoginComplete

Source/Runtime/Engine/Private/GameSession.cpp, строка 198 · function

```
void AGameSession::OnAutoLoginComplete(int32 LocalUserNum,bool bWasSuccessful,const FString & Error)
```

AST · строки 198–209

```
200 Объявляет — UWorld* World = GetWorld();
201 Если (UOnlineEngineInterface::Get()->IsLoggedIn(World, LocalUserNum))
203   Вызывает RegisterServer()
205 Иначе
207   Вызывает RegisterServerFailed()
```

<a id="sym-1328103"></a>

## AGameSession::RegisterServer

Source/Runtime/Engine/Private/GameSession.cpp, строка 211 · function

```
void AGameSession::RegisterServer()
```

AST · строки 211–213

```
212 Пустое тело функции.
```

<a id="sym-1328104"></a>

## AGameSession::RegisterServerFailed

Source/Runtime/Engine/Private/GameSession.cpp, строка 215 · function

```
void AGameSession::RegisterServerFailed()
```

Передаёт управление UE_LOGF с аргументами LogGameSession, Warning, "Autologin attempt failed, unable to register server!". Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает UE_LOGF(LogGameSession, Warning, "Autologin attempt failed, unable to register server!")
```

<a id="sym-1328105"></a>

## AGameSession::ApproveLogin

Source/Runtime/Engine/Private/GameSession.cpp, строка 220 · function

```
FString AGameSession::ApproveLogin(const FString & Options)
```

AST · строки 220–246

```
222 Объявляет — UWorld* const World = GetWorld();
223 Вызывает check(World)
225 Объявляет — AGameModeBase* const GameMode = World->GetAuthGameMode();
226 Вызывает check(GameMode)
228 Объявляет — int32 SpectatorOnly = 0;
229 Записывает в SpectatorOnly значение UGameplayStatics::GetIntOption(Options, TEXT("SpectatorOnly"), SpectatorOnly)
231 Если (AtCapacity(SpectatorOnly == 1))
233   Возвращает TEXT( "Server full." )
236 Объявляет — int32 SplitscreenCount = 0;
237 Записывает в SplitscreenCount значение UGameplayStatics::GetIntOption(Options, TEXT("SplitscreenCount"), SplitscreenCount)
239 Если (SplitscreenCount > MaxSplitscreensPerConnection)
241   Вызывает UE_LOGF(LogGameSession, Warning, "ApproveLogin: A maximum of %i splitscreen players are allowed", MaxSplitscreensPerConnection)
242   Возвращает TEXT("Maximum splitscreen players")
245 Возвращает TEXT("")
```

<a id="sym-1328106"></a>

## AGameSession::PostLogin

Source/Runtime/Engine/Private/GameSession.cpp, строка 248 · function

```
void AGameSession::PostLogin(APlayerController * NewPlayer)
```

AST · строки 248–250

```
249 Пустое тело функции.
```

<a id="sym-1328107"></a>

## AGameSession::GetNextPlayerID

Source/Runtime/Engine/Private/GameSession.cpp, строка 252 · function

```
int32 AGameSession::GetNextPlayerID()
```

AST · строки 252–268

```
255 Объявляет — static constexpr int32 MinPlayerId = 256;
256 Объявляет — static constexpr int32 MaxPlayerId = TNumericLimits<int32>::Max() - 1;
258 Объявляет — static int32 NextPlayerID = MinPlayerId;
261 Если (NextPlayerID >= MaxPlayerId)
263   Вызывает UE_LOGF(LogGameSession, Warning, "AGameSession::GetNextPlayerID had to wrap the Player ID, this probably shouldn't have happened. PlayerID collisions may occur! Is this function being called incorrectly in a loop?")
264   Записывает в NextPlayerID значение MinPlayerId
267 Возвращает NextPlayerID++
```

<a id="sym-1328108"></a>

## AGameSession::RegisterPlayer

Source/Runtime/Engine/Private/GameSession.cpp, строка 270 · function

```
void AGameSession::RegisterPlayer(APlayerController * NewPlayer,const FUniqueNetIdRepl & UniqueId,bool bWasFromInvite)
```

AST · строки 270–280

```
272 Если (NewPlayer != NULL)
275   Вызывает check(NewPlayer->PlayerState)
276   Вызывает NewPlayer->PlayerState->SetPlayerId(GetNextPlayerID())
277   Вызывает NewPlayer->PlayerState->SetUniqueId(UniqueId)
278   Вызывает NewPlayer->PlayerState->RegisterPlayerWithSession(bWasFromInvite)
```

<a id="sym-1328109"></a>

## AGameSession::UnregisterPlayer

Source/Runtime/Engine/Private/GameSession.cpp, строка 282 · function

```
void AGameSession::UnregisterPlayer(FName InSessionName,const FUniqueNetIdRepl & UniqueId)
```

AST · строки 282–292

```
284 Объявляет — UWorld* World = GetWorld();
285 Если (GetNetMode() != NM_Standalone && UniqueId.IsValid() && UOnlineEngineInterface::Get()->DoesSessionExist(World, InSessionName))
290   Вызывает UOnlineEngineInterface::Get()->UnregisterPlayer(World, InSessionName, UniqueId)
```

<a id="sym-1328110"></a>

## AGameSession::UnregisterPlayers

Source/Runtime/Engine/Private/GameSession.cpp, строка 294 · function

```
void AGameSession::UnregisterPlayers(FName InSessionName,const TArray<FUniqueNetIdRepl> & Players)
```

AST · строки 294–309

```
296 Объявляет — UWorld * World = GetWorld();
297 Если (GetNetMode() != NM_Standalone && Players.Num() > 0 && UOnlineEngineInterface::Get()->DoesSessionExist(World, InSessionName))
302   Объявляет — TArray<FUniqueNetIdWrapper> PlayerIdsAsWrappers;
303   Перебор — for (const FUniqueNetIdRepl& PlayerId : Players)
305     Вызывает PlayerIdsAsWrappers.Emplace(PlayerId)
307   Вызывает UOnlineEngineInterface::Get()->UnregisterPlayers(World, InSessionName, PlayerIdsAsWrappers)
```

<a id="sym-1328111"></a>

## AGameSession::UnregisterPlayer

Source/Runtime/Engine/Private/GameSession.cpp, строка 311 · function

```
void AGameSession::UnregisterPlayer(const APlayerController * ExitingPlayer)
```

AST · строки 311–320

```
313 Если (GetNetMode() != NM_Standalone && ExitingPlayer != NULL && ExitingPlayer->PlayerState && ExitingPlayer->PlayerState->GetUniqueId().IsValid())
318   Вызывает UnregisterPlayer(ExitingPlayer->PlayerState->SessionName, ExitingPlayer->PlayerState->GetUniqueId())
```

<a id="sym-1328112"></a>

## AGameSession::AtCapacity

Source/Runtime/Engine/Private/GameSession.cpp, строка 322 · function

```
bool AGameSession::AtCapacity(bool bSpectator)
```

AST · строки 322–342

```
324 Если ( GetNetMode() == NM_Standalone )
326   Возвращает false
329 Объявляет — AGameModeBase* GameMode = GetWorld()->GetAuthGameMode();
331 Если ( bSpectator )
333   Возвращает ( (GameMode->GetNumSpectators() >= MaxSpectators) && ((GetNetMode() != NM_ListenServer) || (GameMode->GetNumPlayers() > 0)) )
336 Иначе
338   Объявляет — const int32 MaxPlayersToUse = CVarMaxPlayersOverride.GetValueOnGameThread() > 0 ? CVarMaxPlayersOverride.GetValueOnGameThread() : MaxPlayers;
340   Возвращает ( (MaxPlayersToUse>0) && (GameMode->GetNumPlayers() >= MaxPlayersToUse) )
```

<a id="sym-1328113"></a>

## AGameSession::NotifyLogout

Source/Runtime/Engine/Private/GameSession.cpp, строка 344 · function

```
void AGameSession::NotifyLogout(FName InSessionName,const FUniqueNetIdRepl & UniqueId)
```

Передаёт управление UnregisterPlayer с аргументами InSessionName, UniqueId. Сам вызов записан как отдельная инструкция.

AST · строки 344–348

```
347 Вызывает UnregisterPlayer(InSessionName, UniqueId)
```

<a id="sym-1328114"></a>

## AGameSession::NotifyLogout

Source/Runtime/Engine/Private/GameSession.cpp, строка 350 · function

```
void AGameSession::NotifyLogout(const APlayerController * PC)
```

Передаёт управление UnregisterPlayer с аргументами PC. Сам вызов записан как отдельная инструкция.

AST · строки 350–354

```
353 Вызывает UnregisterPlayer(PC)
```

<a id="sym-1328115"></a>

## AGameSession::AddAdmin

Source/Runtime/Engine/Private/GameSession.cpp, строка 356 · function

```
void AGameSession::AddAdmin(APlayerController * AdminPlayer)
```

AST · строки 356–358

```
357 Пустое тело функции.
```

<a id="sym-1328116"></a>

## AGameSession::RemoveAdmin

Source/Runtime/Engine/Private/GameSession.cpp, строка 360 · function

```
void AGameSession::RemoveAdmin(APlayerController * AdminPlayer)
```

AST · строки 360–362

```
361 Пустое тело функции.
```

<a id="sym-1328117"></a>

## AGameSession::KickPlayer

Source/Runtime/Engine/Private/GameSession.cpp, строка 364 · function

```
bool AGameSession::KickPlayer(APlayerController * KickedPlayer,const FText & KickReason)
```

AST · строки 364–384

```
367 Если (KickedPlayer != NULL && Cast<UNetConnection>(KickedPlayer->Player) != NULL)
369   Если (KickedPlayer->GetPawn() != NULL)
371     Вызывает KickedPlayer->GetPawn()->Destroy()
374   Вызывает KickedPlayer->ClientWasKicked(KickReason)
376   Если (KickedPlayer != NULL)
378     Вызывает KickedPlayer->Destroy()
381   Возвращает true
383 Возвращает false
```

<a id="sym-1328118"></a>

## AGameSession::BanPlayer

Source/Runtime/Engine/Private/GameSession.cpp, строка 386 · function

```
bool AGameSession::BanPlayer(class APlayerController * BannedPlayer,const FText & BanReason)
```

Возвращает результат KickPlayer с аргументами BannedPlayer, BanReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–389

```
388 Возвращает KickPlayer(BannedPlayer, BanReason)
```

<a id="sym-1328119"></a>

## AGameSession::ReturnToMainMenuHost

Source/Runtime/Engine/Private/GameSession.cpp, строка 391 · function

```
void AGameSession::ReturnToMainMenuHost()
```

AST · строки 391–418

```
393 Объявляет — const FText RemoteReturnReason = NSLOCTEXT("NetworkErrors", "HostHasLeft", "Host has left the game.");
394 Объявляет — const FText LocalReturnReason = FText::GetEmpty();
396 Объявляет — APlayerController* Controller = NULL;
397 Объявляет — FConstPlayerControllerIterator Iterator = GetWorld()->GetPlayerControllerIterator();
398 Цикл — for(; Iterator; ++Iterator)
400   Записывает в Controller значение Iterator->Get()
401   Если (Controller && !Controller->IsLocalPlayerController() && Controller->IsPrimaryPlayer())
404     Вызывает Controller->ClientReturnToMainMenuWithTextReason(RemoteReturnReason)
408 Вызывает Iterator.Reset()
409 Цикл — for(; Iterator; ++Iterator)
411   Записывает в Controller значение Iterator->Get()
412   Если (Controller && Controller->IsLocalPlayerController() && Controller->IsPrimaryPlayer())
414     Вызывает Controller->ClientReturnToMainMenuWithTextReason(LocalReturnReason)
415     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1328120"></a>

## AGameSession::PostSeamlessTravel

Source/Runtime/Engine/Private/GameSession.cpp, строка 420 · function

```
void AGameSession::PostSeamlessTravel()
```

AST · строки 420–422

```
421 Пустое тело функции.
```

<a id="sym-1328121"></a>

## AGameSession::DumpSessionState

Source/Runtime/Engine/Private/GameSession.cpp, строка 424 · function

```
void AGameSession::DumpSessionState()
```

AST · строки 424–430

```
426 Вызывает UE_LOGF(LogGameSession, Log, "  MaxPlayers: %i", MaxPlayers)
427 Вызывает UE_LOGF(LogGameSession, Log, "  MaxSpectators: %i", MaxSpectators)
429 Вызывает UOnlineEngineInterface::Get()->DumpSessionState(GetWorld())
```

<a id="sym-1328122"></a>

## AGameSession::CanRestartGame

Source/Runtime/Engine/Private/GameSession.cpp, строка 432 · function

```
bool AGameSession::CanRestartGame()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 432–435

```
434 Возвращает true
```

<a id="sym-1328123"></a>

## AGameSession::GetSessionJoinability

Source/Runtime/Engine/Private/GameSession.cpp, строка 437 · function

```
bool AGameSession::GetSessionJoinability(FName InSessionName,FJoinabilitySettings & OutSettings)
```

AST · строки 437–445

```
439 Объявляет — UWorld* const World = GetWorld();
440 Вызывает check(World)
442 Записывает в OutSettings.MaxPlayers значение MaxPlayers
443 Записывает в OutSettings.MaxPartySize значение MaxPartySize
444 Возвращает UOnlineEngineInterface::Get()->GetSessionJoinability(World, InSessionName, OutSettings)
```

<a id="sym-1328124"></a>

## AGameSession::UpdateSessionJoinability

Source/Runtime/Engine/Private/GameSession.cpp, строка 447 · function

```
void AGameSession::UpdateSessionJoinability(FName InSessionName,bool bPublicSearchable,bool bAllowInvites,bool bJoinViaPresence,bool bJoinViaPresenceFriendsOnly)
```

AST · строки 447–453

```
449 Если (GetNetMode() != NM_Standalone)
451   Вызывает UOnlineEngineInterface::Get()->UpdateSessionJoinability(GetWorld(), InSessionName, bPublicSearchable, bAllowInvites, bJoinViaPresence, bJoinViaPresenceFriendsOnly)
```

<a id="sym-1328125"></a>

## AGameState::AGameState

Source/Runtime/Engine/Private/GameState.cpp, строка 18 · function

```
AGameState::AGameState(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–23

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в MatchState значение MatchState::EnteringMap
22 Записывает в PreviousMatchState значение MatchState::EnteringMap
```

<a id="sym-1328126"></a>

## AGameState::ReceivedGameModeClass

Source/Runtime/Engine/Private/GameState.cpp, строка 25 · function

```
void AGameState::ReceivedGameModeClass()
```

AST · строки 25–33

```
27 Вызывает Super::ReceivedGameModeClass()
29 Если (!GameModeClass->IsChildOf<AGameMode>())
31   Вызывает UE_LOGF(LogGameState, Error, "Mixing AGameState with AGameModeBase is not compatible. Change AGameModeBase subclass (%ls) to derive from AGameMode, or make both derive from Base", *GameModeClass->GetName())
```

<a id="sym-1328127"></a>

## AGameState::DefaultTimer

Source/Runtime/Engine/Private/GameState.cpp, строка 35 · function

```
void AGameState::DefaultTimer()
```

AST · строки 35–47

```
37 Если (IsMatchInProgress())
39   Операция — ++ElapsedTime
40   Если (GetNetMode() != NM_DedicatedServer)
42     Вызывает OnRep_ElapsedTime()
46 Вызывает GetWorldTimerManager().SetTimer(TimerHandle_DefaultTimer, this, &AGameState::DefaultTimer, GetWorldSettings()->GetEffectiveTimeDilation() / GetWorldSettings()->DemoPlayTimeDilation, true)
```

<a id="sym-1328128"></a>

## AGameState::PostInitializeComponents

Source/Runtime/Engine/Private/GameState.cpp, строка 49 · function

```
void AGameState::PostInitializeComponents()
```

AST · строки 49–55

```
51 Вызывает Super::PostInitializeComponents()
53 Объявляет — FTimerManager& TimerManager = GetWorldTimerManager();
54 Вызывает TimerManager.SetTimer(TimerHandle_DefaultTimer, this, &AGameState::DefaultTimer, GetWorldSettings()->GetEffectiveTimeDilation() / GetWorldSettings()->DemoPlayTimeDilation, true)
```

<a id="sym-1328129"></a>

## AGameState::HandleMatchIsWaitingToStart

Source/Runtime/Engine/Private/GameState.cpp, строка 57 · function

```
void AGameState::HandleMatchIsWaitingToStart()
```

AST · строки 57–67

```
59 Если (GetLocalRole() != ROLE_Authority)
61   Объявляет — FMoviePlayerProxyBlock MoviePlayerBlock;
63   Вызывает GetWorldSettings()->NotifyBeginPlay()
66 Вызывает FCoreDelegates::GameStateClassChanged.Broadcast(GetClass()->GetName())
```

<a id="sym-1328130"></a>

## AGameState::HandleMatchHasStarted

Source/Runtime/Engine/Private/GameState.cpp, строка 69 · function

```
void AGameState::HandleMatchHasStarted()
```

AST · строки 69–81

```
71 Если (GetLocalRole() != ROLE_Authority)
74   Вызывает GetWorldSettings()->NotifyMatchStarted()
76 Иначе
79   Записывает в bReplicatedHasBegunPlay значение true
```

<a id="sym-1328131"></a>

## AGameState::HandleMatchHasEnded

Source/Runtime/Engine/Private/GameState.cpp, строка 83 · function

```
void AGameState::HandleMatchHasEnded()
```

AST · строки 83–86

```
84 Пустое тело функции.
```

<a id="sym-1328132"></a>

## AGameState::HandleLeavingMap

Source/Runtime/Engine/Private/GameState.cpp, строка 88 · function

```
void AGameState::HandleLeavingMap()
```

AST · строки 88–91

```
89 Пустое тело функции.
```

<a id="sym-1328133"></a>

## AGameState::HasMatchStarted

Source/Runtime/Engine/Private/GameState.cpp, строка 93 · function

```
bool AGameState::HasMatchStarted() const
```

AST · строки 93–101

```
95 Если (GetMatchState() == MatchState::EnteringMap || GetMatchState() == MatchState::WaitingToStart)
97   Возвращает false
100 Возвращает true
```

<a id="sym-1328134"></a>

## AGameState::HandleBeginPlay

Source/Runtime/Engine/Private/GameState.cpp, строка 103 · function

```
void AGameState::HandleBeginPlay()
```

AST · строки 103–106

```
104 Пустое тело функции.
```

<a id="sym-1328135"></a>

## AGameState::IsMatchInProgress

Source/Runtime/Engine/Private/GameState.cpp, строка 108 · function

```
bool AGameState::IsMatchInProgress() const
```

AST · строки 108–116

```
110 Если (GetMatchState() == MatchState::InProgress)
112   Возвращает true
115 Возвращает false
```

<a id="sym-1328136"></a>

## AGameState::HasMatchEnded

Source/Runtime/Engine/Private/GameState.cpp, строка 118 · function

```
bool AGameState::HasMatchEnded() const
```

AST · строки 118–126

```
120 Если (GetMatchState() == MatchState::WaitingPostMatch || GetMatchState() == MatchState::LeavingMap)
122   Возвращает true
125 Возвращает false
```

<a id="sym-1328137"></a>

## AGameState::SetMatchState

Source/Runtime/Engine/Private/GameState.cpp, строка 128 · function

```
void AGameState::SetMatchState(FName NewState)
```

AST · строки 128–139

```
130 Если (GetLocalRole() == ROLE_Authority)
132   Вызывает UE_LOGF(LogGameState, Log, "Match State Changed from %ls to %ls", *MatchState.ToString(), *NewState.ToString())
134   Записывает в MatchState значение NewState
137   Вызывает OnRep_MatchState()
```

<a id="sym-1328138"></a>

## AGameState::OnRep_MatchState

Source/Runtime/Engine/Private/GameState.cpp, строка 141 · function

```
void AGameState::OnRep_MatchState()
```

AST · строки 141–163

```
143 Если (MatchState == MatchState::WaitingToStart || PreviousMatchState == MatchState::EnteringMap)
146   Вызывает HandleMatchIsWaitingToStart()
149 Если (MatchState == MatchState::InProgress)
151   Вызывает HandleMatchHasStarted()
153 Иначе
153   Если (MatchState == MatchState::WaitingPostMatch)
155     Вызывает HandleMatchHasEnded()
157   Иначе
157     Если (MatchState == MatchState::LeavingMap)
159       Вызывает HandleLeavingMap()
162 Записывает в PreviousMatchState значение MatchState
```

<a id="sym-1328139"></a>

## AGameState::OnRep_ElapsedTime

Source/Runtime/Engine/Private/GameState.cpp, строка 165 · function

```
void AGameState::OnRep_ElapsedTime()
```

AST · строки 165–168

```
166 Пустое тело функции.
```

<a id="sym-1328140"></a>

## AGameState::GetPlayerStartTime

Source/Runtime/Engine/Private/GameState.cpp, строка 170 · function

```
float AGameState::GetPlayerStartTime(class AController * Controller) const
```

AST · строки 170–173

```
172 Возвращает ElapsedTime
```

<a id="sym-1328141"></a>

## AGameState::GetPlayerRespawnDelay

Source/Runtime/Engine/Private/GameState.cpp, строка 175 · function

```
float AGameState::GetPlayerRespawnDelay(class AController * Controller) const
```

AST · строки 175–185

```
177 Объявляет — const AGameMode* GameMode = GetDefaultGameMode<AGameMode>();
179 Если (GameMode)
181   Возвращает GameMode->MinRespawnDelay
184 Возвращает Super::GetPlayerRespawnDelay(Controller)
```

<a id="sym-1328142"></a>

## AGameState::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/GameState.cpp, строка 189 · function

```
void AGameState::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 189–195

```
191 Вызывает Super::GetLifetimeReplicatedProps( OutLifetimeProps )
193 Вызывает DOREPLIFETIME( AGameState, MatchState )
194 Вызывает DOREPLIFETIME_CONDITION( AGameState, ElapsedTime, COND_InitialOnly )
```

<a id="sym-1328143"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogGameState)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1328144"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 18 · prototype

```
DEFINE_STAT(STAT_GetPlayerStateFromUniqueId)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1328145"></a>

## AGameStateBase::AGameStateBase

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 20 · function

```
AGameStateBase::AGameStateBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–42

```
21 Инициализирует — : Super(ObjectInitializer .DoNotCreateDefaultSubobject(TEXT("Sprite")) )
24 Вызывает SetRemoteRoleForBackwardsCompat(ROLE_SimulatedProxy)
25 Записывает в bReplicates значение true
26 Записывает в bAlwaysRelevant значение true
27 Вызывает SetReplicatingMovement(false)
33 Записывает в bNetLoadOnClient значение false
36 Записывает в ServerWorldTimeSecondsUpdateFrequency значение 0.1f
38 Записывает в SumServerWorldTimeSecondsDelta значение 0.0
39 Записывает в NumServerWorldTimeSecondsDeltas значение 0
41 Записывает в NetPriority значение 10.f
```

<a id="sym-1328146"></a>

## AGameStateBase::GetDefaultGameMode

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 44 · function

```
const AGameModeBase * AGameStateBase::GetDefaultGameMode() const
```

AST · строки 44–52

```
46 Если ( GameModeClass )
48   Объявляет — AGameModeBase* const DefaultGameActor = GameModeClass->GetDefaultObject<AGameModeBase>();
49   Возвращает DefaultGameActor
51 Возвращает nullptr
```

<a id="sym-1328147"></a>

## AGameStateBase::PostInitializeComponents

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 54 · function

```
void AGameStateBase::PostInitializeComponents()
```

AST · строки 54–75

```
56 Вызывает Super::PostInitializeComponents()
58 Объявляет — UWorld* World = GetWorld();
59 Вызывает World->SetGameState(this)
61 Объявляет — FTimerManager& TimerManager = GetWorldTimerManager();
62 Если (World->IsGameWorld() && GetLocalRole() == ROLE_Authority)
64   Вызывает UpdateServerTimeSeconds()
65   Если (ServerWorldTimeSecondsUpdateFrequency > 0.f)
67     Вызывает TimerManager.SetTimer(TimerHandle_UpdateServerTimeSeconds, this, &AGameStateBase::UpdateServerTimeSeconds, ServerWorldTimeSecondsUpdateFrequency, true)
71 Цикл — for (TActorIterator<APlayerState> It(World); It; ++It)
73   Вызывает AddPlayerState(*It)
```

<a id="sym-1328148"></a>

## AGameStateBase::OnRep_GameModeClass

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 77 · function

```
void AGameStateBase::OnRep_GameModeClass()
```

Передаёт управление ReceivedGameModeClass без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает ReceivedGameModeClass()
```

<a id="sym-1328149"></a>

## AGameStateBase::OnRep_SpectatorClass

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 82 · function

```
void AGameStateBase::OnRep_SpectatorClass()
```

Передаёт управление ReceivedSpectatorClass без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает ReceivedSpectatorClass()
```

<a id="sym-1328150"></a>

## AGameStateBase::ReceivedGameModeClass

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 87 · function

```
void AGameStateBase::ReceivedGameModeClass()
```

AST · строки 87–98

```
90 Цикл — for( FConstPlayerControllerIterator Iterator = GetWorld()->GetPlayerControllerIterator(); Iterator; ++Iterator )
92   Объявляет — APlayerController* const PlayerController = Iterator->Get();
93   Если (PlayerController)
95     Вызывает PlayerController->ReceivedGameModeClass(GameModeClass)
```

<a id="sym-1328151"></a>

## AGameStateBase::ReceivedSpectatorClass

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 100 · function

```
void AGameStateBase::ReceivedSpectatorClass()
```

AST · строки 100–111

```
103 Цикл — for (FConstPlayerControllerIterator Iterator = GetWorld()->GetPlayerControllerIterator(); Iterator; ++Iterator)
105   Объявляет — APlayerController* const PlayerController = Iterator->Get();
106   Если (PlayerController && PlayerController->IsLocalController())
108     Вызывает PlayerController->ReceivedSpectatorClass(SpectatorClass)
```

<a id="sym-1328152"></a>

## AGameStateBase::SeamlessTravelTransitionCheckpoint

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 113 · function

```
void AGameStateBase::SeamlessTravelTransitionCheckpoint(bool bToTransitionMap)
```

AST · строки 113–120

```
116 Цикл — for (int32 i = 0; i < PlayerArray.Num(); i++)
118   Вызывает PlayerArray[i]->SetIsFromPreviousLevel(true)
```

<a id="sym-1328153"></a>

## AGameStateBase::AddPlayerState

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 122 · function

```
void AGameStateBase::AddPlayerState(APlayerState * PlayerState)
```

AST · строки 122–130

```
125 Если (!PlayerState->IsInactive())
128   Вызывает PlayerArray.AddUnique(PlayerState)
```

<a id="sym-1328154"></a>

## AGameStateBase::RemovePlayerState

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 132 · function

```
void AGameStateBase::RemovePlayerState(APlayerState * PlayerState)
```

AST · строки 132–142

```
134 Цикл — for (int32 i=0; i<PlayerArray.Num(); i++)
136   Если (PlayerArray[i] == PlayerState)
138     Вызывает PlayerArray.RemoveAt(i,1)
139     Завершает вызов без значения
```

<a id="sym-1328155"></a>

## AGameStateBase::GetServerWorldTimeSeconds

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 144 · function

```
double AGameStateBase::GetServerWorldTimeSeconds() const
```

AST · строки 144–153

```
146 Объявляет — UWorld* World = GetWorld();
147 Если (World)
149   Возвращает World->GetTimeSeconds() + ServerWorldTimeSecondsDelta
152 Возвращает 0.
```

<a id="sym-1328156"></a>

## AGameStateBase::UpdateServerTimeSeconds

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 155 · function

```
void AGameStateBase::UpdateServerTimeSeconds()
```

AST · строки 155–162

```
157 Объявляет — UWorld* World = GetWorld();
158 Если (World)
160   Записывает в ReplicatedWorldTimeSecondsDouble значение World->GetTimeSeconds()
```

<a id="sym-1328157"></a>

## AGameStateBase::OnRep_ReplicatedWorldTimeSecondsDouble

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 164 · function

```
void AGameStateBase::OnRep_ReplicatedWorldTimeSecondsDouble()
```

AST · строки 164–194

```
166 Объявляет — UWorld* World = GetWorld();
167 Если (World)
169   Объявляет — const double ServerWorldTimeDelta = ReplicatedWorldTimeSecondsDouble - World->GetTimeSeconds();
172   Обновляет SumServerWorldTimeSecondsDelta операцией += с ServerWorldTimeDelta
173   Обновляет NumServerWorldTimeSecondsDeltas операцией += с 1
176   Если (NumServerWorldTimeSecondsDeltas > 250)
178     Обновляет SumServerWorldTimeSecondsDelta операцией /= с NumServerWorldTimeSecondsDeltas
179     Записывает в NumServerWorldTimeSecondsDeltas значение 1
182   Объявляет — double TargetWorldTimeSecondsDelta = SumServerWorldTimeSecondsDelta / NumServerWorldTimeSecondsDeltas;
185   Если (ServerWorldTimeSecondsDelta == 0.0)
187     Записывает в ServerWorldTimeSecondsDelta значение TargetWorldTimeSecondsDelta
189   Иначе
191     Обновляет ServerWorldTimeSecondsDelta операцией += с (TargetWorldTimeSecondsDelta - ServerWorldTimeSecondsDelta) * 0.5
```

<a id="sym-1328158"></a>

## AGameStateBase::OnRep_ReplicatedHasBegunPlay

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 196 · function

```
void AGameStateBase::OnRep_ReplicatedHasBegunPlay()
```

AST · строки 196–203

```
198 Если (bReplicatedHasBegunPlay && GetLocalRole() != ROLE_Authority)
200   Вызывает GetWorldSettings()->NotifyBeginPlay()
201   Вызывает GetWorldSettings()->NotifyMatchStarted()
```

<a id="sym-1328159"></a>

## AGameStateBase::HandleBeginPlay

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 205 · function

```
void AGameStateBase::HandleBeginPlay()
```

AST · строки 205–211

```
207 Записывает в bReplicatedHasBegunPlay значение true
209 Вызывает GetWorldSettings()->NotifyBeginPlay()
210 Вызывает GetWorldSettings()->NotifyMatchStarted()
```

<a id="sym-1328160"></a>

## AGameStateBase::HasBegunPlay

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 213 · function

```
bool AGameStateBase::HasBegunPlay() const
```

AST · строки 213–222

```
215 Объявляет — UWorld* World = GetWorld();
216 Если (World)
218   Возвращает World->GetBegunPlay()
221 Возвращает false
```

<a id="sym-1328161"></a>

## AGameStateBase::HasMatchStarted

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 224 · function

```
bool AGameStateBase::HasMatchStarted() const
```

AST · строки 224–233

```
226 Объявляет — UWorld* World = GetWorld();
227 Если (World)
229   Возвращает World->bMatchStarted
232 Возвращает false
```

<a id="sym-1328162"></a>

## AGameStateBase::HasMatchEnded

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 235 · function

```
bool AGameStateBase::HasMatchEnded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 235–238

```
237 Возвращает false
```

<a id="sym-1328163"></a>

## AGameStateBase::GetPlayerStartTime

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 240 · function

```
float AGameStateBase::GetPlayerStartTime(AController * Controller) const
```

Возвращает результат GetServerWorldTimeSeconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает GetServerWorldTimeSeconds()
```

<a id="sym-1328164"></a>

## AGameStateBase::GetPlayerRespawnDelay

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 245 · function

```
float AGameStateBase::GetPlayerRespawnDelay(AController * Controller) const
```

AST · строки 245–248

```
247 Возвращает 1.0f
```

<a id="sym-1328165"></a>

## AGameStateBase::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 250 · function

```
void AGameStateBase::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 250–263

```
252 Вызывает Super::GetLifetimeReplicatedProps( OutLifetimeProps )
254 Вызывает DOREPLIFETIME( AGameStateBase, SpectatorClass )
256 Вызывает DOREPLIFETIME_CONDITION( AGameStateBase, GameModeClass, COND_InitialOnly )
257 Вызывает DOREPLIFETIME( AGameStateBase, ReplicatedWorldTimeSecondsDouble )
259 Объявляет — FDoRepLifetimeParams Params;
260 Записывает в Params.bIsPushBased значение true
262 Вызывает DOREPLIFETIME( AGameStateBase, bReplicatedHasBegunPlay )
```

<a id="sym-1328166"></a>

## AGameStateBase::GetPlayerStateFromUniqueNetId

Source/Runtime/Engine/Private/GameStateBase.cpp, строка 265 · function

```
APlayerState * AGameStateBase::GetPlayerStateFromUniqueNetId(const FUniqueNetIdWrapper & InPlayerId) const
```

AST · строки 265–278

```
267 Вызывает SCOPE_CYCLE_COUNTER(STAT_GetPlayerStateFromUniqueId)
268 Объявляет — const TArray<APlayerState*>& Players = PlayerArray;
269 Перебор — for (APlayerState* Player : Players)
271   Если (Player && Player->GetUniqueId() == InPlayerId)
273     Возвращает Player
277 Возвращает nullptr
```

<a id="sym-1328167"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGameUserSettings,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1328168"></a>

## GetWindowModeType

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 32 · prototype

```
EWindowMode::Type GetWindowModeType(EWindowMode::Type WindowMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1328169"></a>

## UGameUserSettings::UGameUserSettings

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 46 · function

```
UGameUserSettings::UGameUserSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 46–51

```
47 Инициализирует — : Super(ObjectInitializer)
50 Вызывает SetToDefaults()
```

<a id="sym-1328170"></a>

## UGameUserSettings::GetScreenResolution

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 53 · function

```
FIntPoint UGameUserSettings::GetScreenResolution() const
```

Возвращает результат FIntPoint с аргументами ResolutionSizeX, ResolutionSizeY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает FIntPoint(ResolutionSizeX, ResolutionSizeY)
```

<a id="sym-1328171"></a>

## UGameUserSettings::GetLastConfirmedScreenResolution

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 58 · function

```
FIntPoint UGameUserSettings::GetLastConfirmedScreenResolution() const
```

Возвращает результат FIntPoint с аргументами LastUserConfirmedResolutionSizeX, LastUserConfirmedResolutionSizeY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает FIntPoint(LastUserConfirmedResolutionSizeX, LastUserConfirmedResolutionSizeY)
```

<a id="sym-1328172"></a>

## UGameUserSettings::GetDesktopResolution

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 63 · function

```
FIntPoint UGameUserSettings::GetDesktopResolution() const
```

AST · строки 63–93

```
65 Объявляет — FDisplayMetrics DisplayMetrics;
66 Если (FSlateApplication::IsInitialized())
68   Вызывает FSlateApplication::Get().GetCachedDisplayMetrics(DisplayMetrics)
70 Иначе
72   Если (FApp::CanEverRender())
74     Вызывает FDisplayMetrics::RebuildDisplayMetrics(DisplayMetrics)
76   Иначе
79     Записывает в DisplayMetrics.PrimaryDisplayWidth значение 0
80     Записывает в DisplayMetrics.PrimaryDisplayHeight значение 0
84 Объявляет — FIntPoint Resolution = FIntPoint(DisplayMetrics.PrimaryDisplayWidth, DisplayMetrics.PrimaryDisplayHeight);
85 Объявляет — const int32 MonitorIndex = DisplayMetrics.GetClosestMonitorFromIDAndIndex(DisplayID, DisplayIndex);
86 Если (DisplayMetrics.MonitorInfo.IsValidIndex(MonitorIndex))
88   Объявляет — const FPlatformRect& DisplayRect = DisplayMetrics.MonitorInfo[MonitorIndex].DisplayRect;
89   Записывает в Resolution.X значение DisplayRect.Right - DisplayRect.Left
90   Записывает в Resolution.Y значение DisplayRect.Bottom - DisplayRect.Top
92 Возвращает Resolution
```

<a id="sym-1328173"></a>

## UGameUserSettings::SetScreenResolution

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 95 · function

```
void UGameUserSettings::SetScreenResolution(FIntPoint Resolution)
```

AST · строки 95–103

```
97 Если (ResolutionSizeX != Resolution.X || ResolutionSizeY != Resolution.Y)
99   Записывает в ResolutionSizeX значение Resolution.X
100   Записывает в ResolutionSizeY значение Resolution.Y
101   Вызывает UpdateResolutionQuality()
```

<a id="sym-1328174"></a>

## GetPlatformFullscreenMode

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 105 · function

```
EWindowMode::Type GetPlatformFullscreenMode(int InFullscreenMode)
```

AST · строки 105–110

```
107 Объявляет — EWindowMode::Type Mode = EWindowMode::ConvertIntToWindowMode(InFullscreenMode);
109 Возвращает (!FPlatformProperties::SupportsWindowedMode()) ? EWindowMode::Fullscreen : Mode
```

<a id="sym-1328175"></a>

## UGameUserSettings::GetFullscreenMode

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 112 · function

```
EWindowMode::Type UGameUserSettings::GetFullscreenMode() const
```

Возвращает результат GetPlatformFullscreenMode с аргументами FullscreenMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает GetPlatformFullscreenMode(FullscreenMode)
```

<a id="sym-1328176"></a>

## UGameUserSettings::GetLastConfirmedFullscreenMode

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 117 · function

```
EWindowMode::Type UGameUserSettings::GetLastConfirmedFullscreenMode() const
```

Возвращает результат GetPlatformFullscreenMode с аргументами LastConfirmedFullscreenMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает GetPlatformFullscreenMode(LastConfirmedFullscreenMode)
```

<a id="sym-1328177"></a>

## UGameUserSettings::SetFullscreenMode

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 122 · function

```
void UGameUserSettings::SetFullscreenMode(EWindowMode::Type InFullscreenMode)
```

AST · строки 122–147

```
124 Если (FPlatformProperties::HasFixedResolution())
126   Завершает вызов без значения
129 Если (FullscreenMode != InFullscreenMode)
131   Выбор ветви — switch (InFullscreenMode)
133     Ветка EWindowMode::Fullscreen
134       Записывает в FullscreenMode значение 0
135       Выходит из ближайшего цикла или switch — break;
136     Ветка EWindowMode::WindowedFullscreen
137       Записывает в FullscreenMode значение 1
138       Выходит из ближайшего цикла или switch — break;
139     Ветка EWindowMode::Windowed
140     Ветка default
141       Записывает в FullscreenMode значение 2
142       Выходит из ближайшего цикла или switch — break;
145   Вызывает UpdateResolutionQuality()
```

<a id="sym-1328178"></a>

## UGameUserSettings::GetPreferredFullscreenMode

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 149 · function

```
EWindowMode::Type UGameUserSettings::GetPreferredFullscreenMode() const
```

AST · строки 149–152

```
151 Возвращает PreferredFullscreenMode == 0 ? EWindowMode::Fullscreen : EWindowMode::WindowedFullscreen
```

<a id="sym-1328179"></a>

## UGameUserSettings::GetDisplayID

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 154 · function

```
FString UGameUserSettings::GetDisplayID() const
```

AST · строки 154–157

```
156 Возвращает DisplayID
```

<a id="sym-1328180"></a>

## UGameUserSettings::GetLastConfirmedDisplayID

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 159 · function

```
FString UGameUserSettings::GetLastConfirmedDisplayID() const
```

AST · строки 159–162

```
161 Возвращает LastUserConfirmedDisplayID
```

<a id="sym-1328181"></a>

## UGameUserSettings::GetDisplayIndex

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 164 · function

```
int32 UGameUserSettings::GetDisplayIndex() const
```

AST · строки 164–167

```
166 Возвращает DisplayIndex
```

<a id="sym-1328182"></a>

## UGameUserSettings::GetLastConfirmedDisplayIndex

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 169 · function

```
int32 UGameUserSettings::GetLastConfirmedDisplayIndex() const
```

AST · строки 169–172

```
171 Возвращает LastUserConfirmedDisplayIndex
```

<a id="sym-1328183"></a>

## GetClosestMonitorFromIDAndIndex

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 174 · function

```
int32 GetClosestMonitorFromIDAndIndex(const FString & DisplayID,int32 DisplayIndex)
```

AST · строки 174–186

```
176 Объявляет — int32 MonitorIndex = -1;
178 Если (!DisplayID.IsEmpty() || (DisplayIndex != -1))
180   Объявляет — FDisplayMetrics DisplayMetrics;
181   Вызывает FDisplayMetrics::RebuildDisplayMetrics(DisplayMetrics)
182   Записывает в MonitorIndex значение DisplayMetrics.GetClosestMonitorFromIDAndIndex(DisplayID, DisplayIndex)
185 Возвращает MonitorIndex
```

<a id="sym-1328184"></a>

## UGameUserSettings::GetClosestMonitorIndex

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 188 · function

```
int32 UGameUserSettings::GetClosestMonitorIndex() const
```

Возвращает результат GetClosestMonitorFromIDAndIndex с аргументами DisplayID, DisplayIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает GetClosestMonitorFromIDAndIndex(DisplayID, DisplayIndex)
```

<a id="sym-1328185"></a>

## UGameUserSettings::SetDisplayProperties

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 193 · function

```
void UGameUserSettings::SetDisplayProperties(const FString & ID,int32 Index)
```

AST · строки 193–197

```
195 Записывает в DisplayID значение ID
196 Записывает в DisplayIndex значение Index
```

<a id="sym-1328186"></a>

## UGameUserSettings::SetVSyncEnabled

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 199 · function

```
void UGameUserSettings::SetVSyncEnabled(bool bEnable)
```

Выполняет присваивание bUseVSync из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–202

```
201 Записывает в bUseVSync значение bEnable
```

<a id="sym-1328187"></a>

## UGameUserSettings::IsVSyncEnabled

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 204 · function

```
bool UGameUserSettings::IsVSyncEnabled() const
```

AST · строки 204–207

```
206 Возвращает bUseVSync
```

<a id="sym-1328188"></a>

## UGameUserSettings::SetDynamicResolutionEnabled

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 209 · function

```
void UGameUserSettings::SetDynamicResolutionEnabled(bool bEnable)
```

Выполняет присваивание bUseDynamicResolution из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 209–212

```
211 Записывает в bUseDynamicResolution значение bEnable
```

<a id="sym-1328189"></a>

## UGameUserSettings::IsDynamicResolutionEnabled

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 214 · function

```
bool UGameUserSettings::IsDynamicResolutionEnabled() const
```

AST · строки 214–217

```
216 Возвращает bUseDynamicResolution
```

<a id="sym-1328190"></a>

## UGameUserSettings::IsScreenResolutionDirty

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 219 · function

```
bool UGameUserSettings::IsScreenResolutionDirty() const
```

AST · строки 219–227

```
221 Объявляет — bool bIsDirty = false;
222 Если (GEngine && GEngine->GameViewport && GEngine->GameViewport->Viewport)
224   Записывает в bIsDirty значение (ResolutionSizeX != GSystemResolution.ResX || ResolutionSizeY != GSystemResolution.ResY) ? true : false
226 Возвращает bIsDirty
```

<a id="sym-1328191"></a>

## UGameUserSettings::IsFullscreenModeDirty

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 229 · function

```
bool UGameUserSettings::IsFullscreenModeDirty() const
```

AST · строки 229–239

```
231 Объявляет — bool bIsDirty = false;
232 Если (GEngine && GEngine->GameViewport && GEngine->GameViewport->Viewport)
234   Объявляет — EWindowMode::Type CurrentFullscreenMode = GEngine->GameViewport->Viewport->GetWindowMode();
235   Объявляет — EWindowMode::Type NewFullscreenMode = GetFullscreenMode();
236   Записывает в bIsDirty значение (CurrentFullscreenMode != NewFullscreenMode)
238 Возвращает bIsDirty
```

<a id="sym-1328192"></a>

## UGameUserSettings::IsVSyncDirty

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 241 · function

```
bool UGameUserSettings::IsVSyncDirty() const
```

AST · строки 241–250

```
243 Объявляет — bool bIsDirty = false;
244 Если (GEngine && GEngine->GameViewport && GEngine->GameViewport->Viewport)
246   Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VSync"));
247   Записывает в bIsDirty значение (bUseVSync != (CVar->GetValueOnAnyThread() != 0))
249 Возвращает bIsDirty
```

<a id="sym-1328193"></a>

## UGameUserSettings::IsDynamicResolutionDirty

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 252 · function

```
bool UGameUserSettings::IsDynamicResolutionDirty() const
```

AST · строки 252–260

```
254 Объявляет — bool bIsDirty = false;
255 Если (GEngine && GEngine->GameViewport && GEngine->GameViewport->Viewport)
257   Записывает в bIsDirty значение (bUseDynamicResolution != GEngine->GetDynamicResolutionUserSetting())
259 Возвращает bIsDirty
```

<a id="sym-1328194"></a>

## UGameUserSettings::IsDirty

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 262 · function

```
bool UGameUserSettings::IsDirty() const
```

AST · строки 262–265

```
264 Возвращает IsScreenResolutionDirty() || IsFullscreenModeDirty() || IsVSyncDirty() || IsDynamicResolutionDirty()
```

<a id="sym-1328195"></a>

## UGameUserSettings::ConfirmVideoMode

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 267 · function

```
void UGameUserSettings::ConfirmVideoMode()
```

AST · строки 267–274

```
269 Записывает в LastConfirmedFullscreenMode значение FullscreenMode
270 Записывает в LastUserConfirmedResolutionSizeX значение ResolutionSizeX
271 Записывает в LastUserConfirmedResolutionSizeY значение ResolutionSizeY
272 Записывает в LastUserConfirmedDisplayID значение DisplayID
273 Записывает в LastUserConfirmedDisplayIndex значение DisplayIndex
```

<a id="sym-1328196"></a>

## UGameUserSettings::RevertVideoMode

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 276 · function

```
void UGameUserSettings::RevertVideoMode()
```

AST · строки 276–285

```
278 Записывает в FullscreenMode значение LastConfirmedFullscreenMode
279 Записывает в ResolutionSizeX значение LastUserConfirmedResolutionSizeX
280 Записывает в ResolutionSizeY значение LastUserConfirmedResolutionSizeY
281 Записывает в DisplayID значение LastUserConfirmedDisplayID
282 Записывает в DisplayIndex значение LastUserConfirmedDisplayIndex
284 Вызывает OnGameUserSettingsVideoRevert.Broadcast()
```

<a id="sym-1328197"></a>

## UGameUserSettings::SetToDefaults

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 287 · function

```
void UGameUserSettings::SetToDefaults()
```

AST с фрагментами · строки 287–335

```
289 Записывает в ResolutionSizeX значение LastUserConfirmedResolutionSizeX = GetDefaultResolution().X
290 Записывает в ResolutionSizeY значение LastUserConfirmedResolutionSizeY = GetDefaultResolution().Y
291 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS WindowPosX_DEPRECATED = GetDefaultWindowPosition().X;
293 Записывает в WindowPosY_DEPRECATED значение GetDefaultWindowPosition().Y
294 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS WindowPositions.Reset();
296 Записывает в FullscreenMode значение GetDefaultWindowMode()
297 Записывает в FrameRateLimit значение 0.0f
298 Записывает в DynamicResolutionFrameTarget значение 0.0f
299 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MinResolutionScale = Scalability::MinResolutionScale;
301 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS DesiredScreenWidth = 1280;
303 Записывает в DesiredScreenHeight значение 720
304 Записывает в LastUserConfirmedDesiredScreenWidth значение DesiredScreenWidth
305 Записывает в LastUserConfirmedDesiredScreenHeight значение DesiredScreenHeight
306 Записывает в LastCPUBenchmarkResult значение -1.0f
307 Записывает в LastGPUBenchmarkResult значение -1.0f
308 Вызывает LastCPUBenchmarkSteps.Empty()
309 Вызывает LastGPUBenchmarkSteps.Empty()
310 Записывает в LastGPUBenchmarkMultiplier значение 1.0f
311 Записывает в LastRecommendedScreenWidth значение -1.0f
312 Записывает в LastRecommendedScreenHeight значение -1.0f
314 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.FullScreenMode"));
315 Записывает в PreferredFullscreenMode значение CVar->GetValueOnGameThread()
317 Вызывает DisplayID.Empty()
318 Записывает в DisplayIndex значение -1
319 Записывает в LastUserConfirmedDisplayID значение DisplayID
320 Записывает в LastUserConfirmedDisplayIndex значение DisplayIndex
322 Вызывает ScalabilityQuality.SetDefaults()
324 Если (FApp::CanEverRender())
326   Вызывает UpdateResolutionQuality()
329 Записывает в bUseDynamicResolution значение false
330 Записывает в bUseHDRDisplayOutput значение FPlatformMisc::UseHDRByDefault()
331 Записывает в HDRDisplayOutputNits значение 1000
332 Записывает в HDRPaperWhiteNits значение 203.f
333 Записывает в HDRUILuminanceNits значение 203.f
334 Записывает в bIsHDRUILuminanceSeparate значение false
```

<a id="sym-1328198"></a>

## UGameUserSettings::IsVersionValid

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 337 · function

```
bool UGameUserSettings::IsVersionValid()
```

AST · строки 337–340

```
339 Возвращает (Version == UE_GAMEUSERSETTINGS_VERSION)
```

<a id="sym-1328199"></a>

## UGameUserSettings::UpdateVersion

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 342 · function

```
void UGameUserSettings::UpdateVersion()
```

Выполняет присваивание Version из UE_GAMEUSERSETTINGS_VERSION. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 342–345

```
344 Записывает в Version значение UE_GAMEUSERSETTINGS_VERSION
```

<a id="sym-1328200"></a>

## UGameUserSettings::UpdateResolutionQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 347 · function

```
void UGameUserSettings::UpdateResolutionQuality()
```

AST с фрагментами · строки 347–361

```
349 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MinResolutionScale = Scalability::MinResolutionScale;
351 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
357 Операция — else { ScalabilityQuality.ResolutionQuality = FMath::Max(ScalabilityQuality.ResolutionQuality, Scalability::MinResolutionScale); }
```

<a id="sym-1328201"></a>

## UGameUserSettings::GetDefaultResolutionScale

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 363 · function

```
float UGameUserSettings::GetDefaultResolutionScale()
```

AST · строки 363–372

```
365 Объявляет — const int32 ScreenWidth = (FullscreenMode == EWindowMode::WindowedFullscreen) ? GetDesktopResolution().X : ResolutionSizeX;
366 Объявляет — const int32 ScreenHeight = (FullscreenMode == EWindowMode::WindowedFullscreen) ? GetDesktopResolution().Y : ResolutionSizeY;
367 Объявляет — const int32 ClampedWidth = (ScreenWidth > 0 && DesiredScreenWidth > ScreenWidth) ? ScreenWidth : DesiredScreenWidth;
368 Объявляет — const int32 ClampedHeight = (ScreenHeight > 0 && DesiredScreenHeight > ScreenHeight) ? ScreenHeight : DesiredScreenHeight;
370 Объявляет — const float DesiredResQuality = FindResolutionQualityForScreenSize(ClampedWidth, ClampedHeight);
371 Возвращает FMath::Max(DesiredResQuality, Scalability::MinResolutionScale)
```

<a id="sym-1328202"></a>

## UGameUserSettings::GetRecommendedResolutionScale

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 374 · function

```
float UGameUserSettings::GetRecommendedResolutionScale()
```

AST · строки 374–379

```
376 Объявляет — const float RecommendedResQuality = FindResolutionQualityForScreenSize(LastRecommendedScreenWidth, LastRecommendedScreenHeight);
378 Возвращает FMath::Max(RecommendedResQuality, Scalability::MinResolutionScale)
```

<a id="sym-1328203"></a>

## UGameUserSettings::FindResolutionQualityForScreenSize

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 381 · function

```
float UGameUserSettings::FindResolutionQualityForScreenSize(float Width,float Height)
```

AST · строки 381–411

```
383 Объявляет — float ResolutionQuality = 100.0f;
385 Объявляет — const FIntPoint ScreenSize = (FullscreenMode == EWindowMode::WindowedFullscreen) ? GetDesktopResolution() : FIntPoint(ResolutionSizeX, ResolutionSizeY);
386 Объявляет — const float ScreenAspectRatio = (float)ScreenSize.X / (float)ScreenSize.Y;
387 Объявляет — const float AspectRatio = Width / Height;
390 Если (!FMath::IsNearlyEqual(ScreenAspectRatio, AspectRatio))
392   Если (ScreenAspectRatio < AspectRatio)
395     Записывает в Height значение (Height * AspectRatio) / ScreenAspectRatio
397   Иначе
400     Записывает в Height значение FMath::Sqrt((Height * Height * AspectRatio) / ScreenAspectRatio)
402   Записывает в Width значение Height * AspectRatio
405 Если (Height < ScreenSize.Y)
407   Записывает в ResolutionQuality значение ((float)Height / (float)ScreenSize.Y) * 100.0f
410 Возвращает ResolutionQuality
```

<a id="sym-1328204"></a>

## UGameUserSettings::SetFrameRateLimitCVar

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 413 · function

```
void UGameUserSettings::SetFrameRateLimitCVar(float InLimit)
```

AST · строки 413–416

```
415 Вызывает GEngine->SetMaxFPS(FMath::Max(InLimit, 0.0f))
```

<a id="sym-1328205"></a>

## UGameUserSettings::SetSyncTypeCVar

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 418 · function

```
void UGameUserSettings::SetSyncTypeCVar(int32 InType)
```

AST · строки 418–425

```
420 Объявляет — static IConsoleVariable* SyncIntervalCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.GTSyncType"));
421 Если (ensure(SyncIntervalCVar))
423   Вызывает SyncIntervalCVar->Set(InType, ECVF_SetByCode)
```

<a id="sym-1328206"></a>

## UGameUserSettings::GetEffectiveFrameRateLimit

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 427 · function

```
float UGameUserSettings::GetEffectiveFrameRateLimit()
```

AST · строки 427–430

```
429 Возвращает FrameRateLimit
```

<a id="sym-1328207"></a>

## UGameUserSettings::SetPreferredFullscreenMode

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 432 · function

```
void UGameUserSettings::SetPreferredFullscreenMode(int32 Mode)
```

AST · строки 432–441

```
434 Записывает в PreferredFullscreenMode значение Mode
436 Объявляет — auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.FullScreenMode"));
437 Если (CVar)
439   Вызывает CVar->Set(Mode, ECVF_SetByGameSetting)
```

<a id="sym-1328208"></a>

## UGameUserSettings::ValidateSettings

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 443 · function

```
void UGameUserSettings::ValidateSettings()
```

AST · строки 443–504

```
446 Если (!IsVersionValid())
449   Вызывает LoadSettings(true)
452   Если (!IsVersionValid())
455     Вызывает SetToDefaults()
456     Объявляет — static const auto CVarVSync = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VSync"));
457     Вызывает SetVSyncEnabled(CVarVSync->GetValueOnGameThread() != 0)
459     Если (GEngine)
461       Вызывает SetDynamicResolutionEnabled(GEngine->GetDynamicResolutionUserSetting())
464     Объявляет — FConfigBranch* Branch = GConfig->FindBranch(FName("GameUserSettings"), FString());
465     Вызывает Branch->Delete()
467     Вызывает LoadSettings(true)
471 Если (ResolutionSizeX <= 0 || ResolutionSizeY <= 0)
473   Вызывает SetScreenResolution(FIntPoint(GSystemResolution.ResX, GSystemResolution.ResY))
476   Записывает в LastConfirmedFullscreenMode значение FullscreenMode
477   Записывает в LastUserConfirmedResolutionSizeX значение ResolutionSizeX
478   Записывает в LastUserConfirmedResolutionSizeY значение ResolutionSizeY
479   Записывает в LastUserConfirmedDisplayID значение DisplayID
480   Записывает в LastUserConfirmedDisplayIndex значение DisplayIndex
483 Объявляет — const int32 ScreenWidth = (FullscreenMode == EWindowMode::WindowedFullscreen) ? GetDesktopResolution().X : ResolutionSizeX;
484 Объявляет — const int32 ScreenHeight = (FullscreenMode == EWindowMode::WindowedFullscreen) ? GetDesktopResolution().Y : ResolutionSizeY;
485 Объявляет — const int32 ClampedWidth = (ScreenWidth > 0 && DesiredScreenWidth > ScreenWidth) ? ScreenWidth : DesiredScreenWidth;
486 Объявляет — const int32 ClampedHeight = (ScreenHeight > 0 && DesiredScreenHeight > ScreenHeight) ? ScreenHeight : DesiredScreenHeight;
488 Записывает в LastUserConfirmedDesiredScreenWidth значение DesiredScreenWidth
489 Записывает в LastUserConfirmedDesiredScreenHeight значение DesiredScreenHeight
492 Если (!FPlatformMisc::UseHDRByDefault())
494   Если (bUseHDRDisplayOutput && !SupportsHDRDisplayOutput())
496     Записывает в bUseHDRDisplayOutput значение false
500 Записывает в LastConfirmedAudioQualityLevel значение AudioQualityLevel
503 Вызывает UpdateVersion()
```

<a id="sym-1328209"></a>

## UGameUserSettings::ApplyNonResolutionSettings

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 506 · function

```
void UGameUserSettings::ApplyNonResolutionSettings()
```

AST · строки 506–561

```
508 Вызывает QUICK_SCOPE_CYCLE_COUNTER(GameUserSettings_ApplyNonResolutionSettings)
510 Вызывает ValidateSettings()
514 Объявляет — FString ConfigSection = "SystemSettings";
515 Ветка препроцессора — #if WITH_EDITOR
516   Если (GIsEditor)
518     Записывает в ConfigSection значение TEXT("SystemSettingsEditor")
521 Объявляет — int32 VSyncValue = 0;
522 Если (GConfig->GetInt(*ConfigSection, TEXT("r.Vsync"), VSyncValue, GEngineIni))
526 Иначе
528   Объявляет — static auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.VSync"));
529   Вызывает CVar->Set(IsVSyncEnabled(), ECVF_SetByGameSetting)
533 Вызывает GEngine->SetDynamicResolutionUserSetting(IsDynamicResolutionEnabled())
535 Если (!IsRunningDedicatedServer())
537   Вызывает SetFrameRateLimitCVar(GetEffectiveFrameRateLimit())
541 Если (GEngine->IsInitialized())
543   Если (bEnableScalabilitySettings)
545     Вызывает Scalability::SetQualityLevels(ScalabilityQuality)
549 Объявляет — FAudioDeviceHandle AudioDevice = GEngine->GetMainAudioDevice();
550 Если (AudioDevice)
552   Объявляет — FAudioQualitySettings AudioSettings = AudioDevice->GetQualityLevelSettings();
553   Вызывает AudioDevice->SetMaxChannels(AudioSettings.MaxChannels)
556 Вызывает IConsoleManager::Get().CallAllConsoleVariableSinks()
558 Объявляет — bool bEnableHDR = (IsHDRAllowed() && bUseHDRDisplayOutput);
560 Вызывает EnableHDRDisplayOutputInternal(bEnableHDR, HDRDisplayOutputNits, true)
```

<a id="sym-1328210"></a>

## UGameUserSettings::ApplyResolutionSettings

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 563 · function

```
void UGameUserSettings::ApplyResolutionSettings(bool bCheckForCommandLineOverrides)
```

AST · строки 563–588

```
565 Ветка препроцессора — #if !UE_SERVER
566   Вызывает QUICK_SCOPE_CYCLE_COUNTER(GameUserSettings_ApplyResolutionSettings)
568   Если (FPlatformProperties::HasFixedResolution())
570     Завершает вызов без значения
573   Вызывает ValidateSettings()
575   Объявляет — EWindowMode::Type NewFullscreenMode = GetFullscreenMode();
578   Объявляет — const int32 MonitorIndex = GetClosestMonitorIndex();
579   Вызывает RequestResolutionChange(ResolutionSizeX, ResolutionSizeY, NewFullscreenMode, bCheckForCommandLineOverrides, MonitorIndex)
581   Если (NewFullscreenMode == EWindowMode::Fullscreen || NewFullscreenMode == EWindowMode::WindowedFullscreen)
583     Вызывает SetPreferredFullscreenMode(NewFullscreenMode == EWindowMode::Fullscreen ? 0 : 1)
586   Вызывает IConsoleManager::Get().CallAllConsoleVariableSinks()
```

<a id="sym-1328211"></a>

## UGameUserSettings::ApplySettings

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 590 · function

```
void UGameUserSettings::ApplySettings(bool bCheckForCommandLineOverrides)
```

AST · строки 590–601

```
594 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
595 Вызывает ApplyResolutionSettings(bCheckForCommandLineOverrides)
596 Вызывает ApplyNonResolutionSettings()
598 Вызывает RequestUIUpdate()
600 Вызывает SaveSettings()
```

<a id="sym-1328212"></a>

## UGameUserSettings::LoadSettings

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 603 · function

```
void UGameUserSettings::LoadSettings(bool bForceReload)
```

AST с фрагментами · строки 603–654

```
605 Вызывает QUICK_SCOPE_CYCLE_COUNTER(GameUserSettings_LoadSettings)
607 Если (bForceReload)
609   Если (OnUpdateGameUserSettingsFileFromCloud.IsBound())
611     Объявляет — FString IniFileLocation = FPaths::GeneratedConfigDir() + UGameplayStatics::GetPlatformName() + "/" + GGameUserSettingsIni + ".ini";
612     Вызывает UE_LOGF(LogGameUserSettings, Verbose, "%ls", *IniFileLocation)
614     Если (!OnUpdateGameUserSettingsFileFromCloud.Execute(FString(*IniFileLocation)))
616       Вызывает UE_LOGF(LogGameUserSettings, Warning, "Failed to read the ini file from the Cloud interface %ls", *IniFileLocation)
620   Вызывает LoadConfigIni(bForceReload)
622 Вызывает LoadConfig(GetClass(), *GGameUserSettingsIni)
625 Записывает в ScalabilityQuality значение Scalability::GetQualityLevels()
628 Объявляет — bool bDetectingResolution = ResolutionSizeX == 0 || ResolutionSizeY == 0;
630 Если (bDetectingResolution)
632   Вызывает ConfirmVideoMode()
636 Вызывает SetPreferredFullscreenMode(PreferredFullscreenMode)
639 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FIntPoint OldWindowPosition(WindowPosX_DEPRECATED, WindowPosY_DEPRECATED);
641 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (OldWindowPosition != GetDefaultWindowPosition())
645 Если (WindowPositions.IsEmpty())
647   Вызывает WindowPositions.SetNum(1)
649 Записывает в WindowPositions[0] значение OldWindowPosition
652 Вызывает SaveConfig(CPF_Config, *GGameUserSettingsIni)
```

<a id="sym-1328213"></a>

## UGameUserSettings::RequestResolutionChange

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 656 · function

```
void UGameUserSettings::RequestResolutionChange(int32 InResolutionX,int32 InResolutionY,EWindowMode::Type InWindowMode,bool bInDoOverrides,int32 MonitorIndex)
```

AST · строки 656–670

```
658 Если (FPlatformProperties::HasFixedResolution())
660   Завершает вызов без значения
663 Если (bInDoOverrides)
665   Вызывает UGameEngine::ConditionallyOverrideSettings(InResolutionX, InResolutionY, InWindowMode, MonitorIndex)
668 Вызывает FSystemResolution::SetMonitorIndex(MonitorIndex)
669 Вызывает FSystemResolution::RequestResolutionChange(InResolutionX, InResolutionY, InWindowMode)
```

<a id="sym-1328214"></a>

## UGameUserSettings::SaveSettings

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 672 · function

```
void UGameUserSettings::SaveSettings()
```

AST · строки 672–698

```
674 Вызывает QUICK_SCOPE_CYCLE_COUNTER(GameUserSettings_SaveSettings)
677 Если (bEnableScalabilitySettings)
679   Вызывает Scalability::SaveState(GIsEditor ? GEditorSettingsIni : GGameUserSettingsIni)
682 Вызывает ReloadWindowPositions()
683 Вызывает SaveConfig(CPF_Config, *GGameUserSettingsIni)
685 Если (OnUpdateCloudDataFromGameUserSettings.IsBound())
687   Объявляет — FString IniFileLocation = FPaths::GeneratedConfigDir() + UGameplayStatics::GetPlatformName() + "/" + GGameUserSettingsIni + ".ini";
688   Вызывает UE_LOGF(LogGameUserSettings, Verbose, "%ls", *IniFileLocation)
690   Объявляет — bool bDidSucceed = false;
691   Записывает в bDidSucceed значение OnUpdateCloudDataFromGameUserSettings.Execute(FString(*IniFileLocation))
693   Если (!bDidSucceed)
695     Вызывает UE_LOGF(LogGameUserSettings, Warning, "Failed to load the ini file from the Cloud interface %ls", *IniFileLocation)
```

<a id="sym-1328215"></a>

## UGameUserSettings::LoadConfigIni

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 700 · function

```
void UGameUserSettings::LoadConfigIni(bool bForceReload)
```

AST · строки 700–744

```
702 Ветка препроцессора — #if PLATFORM_WINDOWS
704   Объявляет — static const bool bShouldAutomigrateUserData = FPaths::ShouldSaveToUserDir() && FWindowsPlatformProcess::ShouldExpectLowIntegrityLevel() && (WINDOWS_LOWINTEGRITYLEVEL_AUTOMIGRATE_USERDATA || FParse::Param(FCommandLine::Get(), TEXT("AutomigrateUserDataToLowIntegrity")));
707   Если (bShouldAutomigrateUserData)
709     Объявляет — static bool bAttemptedSettingsMigration = false;
710     Если (!bAttemptedSettingsMigration)
712       Записывает в bAttemptedSettingsMigration значение true
715       Объявляет — const FString LowIntegrityPath = FConfigCacheIni::GetDestIniFilename(*GGameUserSettingsIni, nullptr, *FPaths::GeneratedConfigDir());
716       Если (LowIntegrityPath.StartsWith(FWindowsPlatformProcess::UserSettingsDir()))
719         Объявляет — const FString MediumIntegrityPath = LowIntegrityPath.Replace(FWindowsPlatformProcess::UserSettingsDir(), FWindowsPlatformProcess::UserSettingsDirMediumIntegrity());
722         Если (FPaths::FileExists(MediumIntegrityPath))
724           Объявляет — FDateTime MediumIntegrityTimestamp, LowIntegrityTimestamp;
725           Вызывает IFileManager::Get().GetTimeStampPair(*MediumIntegrityPath, *LowIntegrityPath, MediumIntegrityTimestamp, LowIntegrityTimestamp)
726           Если (MediumIntegrityTimestamp > LowIntegrityTimestamp)
728             Вызывает UE_LOGF(LogGameUserSettings, Log, "Migrating config file to low integrity. %ls to %ls", *MediumIntegrityPath, *LowIntegrityPath)
729             Вызывает IFileManager::Get().Copy(*LowIntegrityPath, *MediumIntegrityPath, true)
731           Иначе
733             Вызывает UE_LOGF(LogGameUserSettings, Log, "Skipping config file migration to low integrity. %ls is newer than %ls", *LowIntegrityPath, *MediumIntegrityPath)
741 Объявляет — FConfigContext Context = FConfigContext::ReadIntoGConfig();
742 Записывает в Context.bForceReload значение bForceReload
743 Вызывает Context.Load(TEXT("GameUserSettings"), GGameUserSettingsIni)
```

<a id="sym-1328216"></a>

## UGameUserSettings::PreloadResolutionSettings

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 746 · function

```
void UGameUserSettings::PreloadResolutionSettings(bool bAllowCmdLineOverrides)
```

AST · строки 746–819

```
750 Вызывает LoadConfigIni()
752 Объявляет — FString ScriptEngineCategory = "/Script/Engine.Engine";
753 Объявляет — FString GameUserSettingsCategory = "/Script/Engine.GameUserSettings";
755 Вызывает GConfig->GetString(*ScriptEngineCategory, TEXT("GameUserSettingsClassName"), GameUserSettingsCategory, GEngineIni)
757 Объявляет — int32 ResolutionX = GetDefaultResolution().X;
758 Объявляет — int32 ResolutionY = GetDefaultResolution().Y;
759 Объявляет — EWindowMode::Type WindowMode = GetDefaultWindowMode();
760 Объявляет — bool bUseDesktopResolution = false;
761 Объявляет — bool bUseHDR = FPlatformMisc::UseHDRByDefault();
762 Объявляет — FString DisplayID;
763 Объявляет — int32 DisplayIndex = -1;
765 Объявляет — int32 Version = 0;
766 Если (GConfig->GetInt(*GameUserSettingsCategory, TEXT("Version"), Version, GGameUserSettingsIni) && Version == UE_GAMEUSERSETTINGS_VERSION)
768   Вызывает GConfig->GetBool(*GameUserSettingsCategory, TEXT("bUseDesktopResolution"), bUseDesktopResolution, GGameUserSettingsIni)
770   Объявляет — int32 WindowModeInt = (int32)WindowMode;
771   Вызывает GConfig->GetInt(*GameUserSettingsCategory, TEXT("FullscreenMode"), WindowModeInt, GGameUserSettingsIni)
772   Записывает в WindowMode значение EWindowMode::ConvertIntToWindowMode(WindowModeInt)
774   Вызывает GConfig->GetInt(*GameUserSettingsCategory, TEXT("ResolutionSizeX"), ResolutionX, GGameUserSettingsIni)
775   Вызывает GConfig->GetInt(*GameUserSettingsCategory, TEXT("ResolutionSizeY"), ResolutionY, GGameUserSettingsIni)
777   Вызывает GConfig->GetString(*GameUserSettingsCategory, TEXT("DisplayID"), DisplayID, GGameUserSettingsIni)
778   Вызывает GConfig->GetInt(*GameUserSettingsCategory, TEXT("DisplayIndex"), DisplayIndex, GGameUserSettingsIni)
780   Ветка препроцессора — #if PLATFORM_DESKTOP
781     Если (bUseDesktopResolution && ResolutionX == 0 && ResolutionY == 0 && WindowMode != EWindowMode::Windowed)
784       Объявляет — FDisplayMetrics DisplayMetrics;
785       Вызывает FDisplayMetrics::RebuildDisplayMetrics(DisplayMetrics)
786       Объявляет — const int32 MonitorIndex = DisplayMetrics.GetClosestMonitorFromIDAndIndex(DisplayID, DisplayIndex);
787       Если (DisplayMetrics.MonitorInfo.IsValidIndex(MonitorIndex))
789         Записывает в ResolutionX значение DisplayMetrics.MonitorInfo[MonitorIndex].NativeWidth
790         Записывает в ResolutionY значение DisplayMetrics.MonitorInfo[MonitorIndex].NativeHeight
792       Иначе
794         Записывает в ResolutionX значение DisplayMetrics.PrimaryDisplayWidth
795         Записывает в ResolutionY значение DisplayMetrics.PrimaryDisplayHeight
800   Вызывает GConfig->GetBool(*GameUserSettingsCategory, TEXT("bUseHDRDisplayOutput"), bUseHDR, GGameUserSettingsIni)
803 Ветка препроцессора — #if !PLATFORM_MANAGES_HDR_SETTING
804   Если (IsHDRAllowed())
807     Объявляет — static auto CVarHDROutputEnabled = IConsoleManager::Get().FindConsoleVariable(TEXT("r.HDR.EnableHDROutput"));
808     Если (CVarHDROutputEnabled)
810       Вызывает CVarHDROutputEnabled->Set(bUseHDR ? 1 : 0, ECVF_SetByGameSetting)
815 Объявляет — const int32 MonitorIndex = GetClosestMonitorFromIDAndIndex(DisplayID, DisplayIndex);
816 Вызывает RequestResolutionChange(ResolutionX, ResolutionY, WindowMode, bAllowCmdLineOverrides, MonitorIndex)
818 Вызывает IConsoleManager::Get().CallAllConsoleVariableSinks()
```

<a id="sym-1328217"></a>

## UGameUserSettings::GetDefaultResolution

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 821 · function

```
FIntPoint UGameUserSettings::GetDefaultResolution()
```

AST · строки 821–824

```
823 Возвращает FIntPoint::ZeroValue
```

<a id="sym-1328218"></a>

## UGameUserSettings::GetDefaultWindowPosition

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 826 · function

```
FIntPoint UGameUserSettings::GetDefaultWindowPosition()
```

Возвращает результат FIntPoint с аргументами -1, -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 826–829

```
828 Возвращает FIntPoint(-1, -1)
```

<a id="sym-1328219"></a>

## UGameUserSettings::GetDefaultWindowMode

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 831 · function

```
EWindowMode::Type UGameUserSettings::GetDefaultWindowMode()
```

AST · строки 831–835

```
834 Возвращает EWindowMode::WindowedFullscreen
```

<a id="sym-1328220"></a>

## UGameUserSettings::GetSyncInterval

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 837 · function

```
int32 UGameUserSettings::GetSyncInterval()
```

AST · строки 837–848

```
839 Объявляет — static IConsoleVariable* SyncIntervalCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("rhi.syncinterval"));
840 Если (ensure(SyncIntervalCVar))
842   Возвращает SyncIntervalCVar->GetInt()
844 Иначе
846   Возвращает 0
```

<a id="sym-1328221"></a>

## UGameUserSettings::GetFramePace

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 850 · function

```
int32 UGameUserSettings::GetFramePace()
```

Возвращает результат FPlatformRHIFramePacer::GetFramePace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 850–853

```
852 Возвращает FPlatformRHIFramePacer::GetFramePace()
```

<a id="sym-1328222"></a>

## UGameUserSettings::ResetToCurrentSettings

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 855 · function

```
void UGameUserSettings::ResetToCurrentSettings()
```

AST · строки 855–885

```
857 Если (GEngine && GEngine->GameViewport && GEngine->GameViewport->GetWindow().IsValid())
860   Вызывает SetFullscreenMode(GetWindowModeType(GEngine->GameViewport->GetWindow()->GetWindowMode()))
863   Вызывает SetScreenResolution(FIntPoint(GSystemResolution.ResX, GSystemResolution.ResY))
866   Объявляет — static const auto CVarVSync = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VSync"));
867   Вызывает SetVSyncEnabled(CVarVSync->GetValueOnGameThread() != 0)
870   Вызывает SetDynamicResolutionEnabled(GEngine->GetDynamicResolutionUserSetting())
873   Вызывает ConfirmVideoMode()
874   Записывает в LastUserConfirmedDesiredScreenWidth значение DesiredScreenWidth
875   Записывает в LastUserConfirmedDesiredScreenHeight значение DesiredScreenHeight
878   Записывает в ScalabilityQuality значение Scalability::GetQualityLevels()
881   Записывает в AudioQualityLevel значение LastConfirmedAudioQualityLevel
883   Вызывает UpdateResolutionQuality()
```

<a id="sym-1328223"></a>

## UGameUserSettings::SetWindowPosition

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 887 · function

```
void UGameUserSettings::SetWindowPosition(int32 WinX,int32 WinY,int32 SaveSlotIndex)
```

AST · строки 887–904

```
889 Если (SaveSlotIndex >= 0 && SaveSlotIndex < CVar_GameUserSettings_WindowPositionsMaxSize.GetValueOnAnyThread())
891   Объявляет — const int32 NumToAdd = FMath::Max(0, SaveSlotIndex - WindowPositions.Num() + 1);
892   Цикл — for (int32 i = 0; i < NumToAdd; ++i)
894     Вызывает WindowPositions.Add(GetDefaultWindowPosition())
896   Записывает в WindowPositions[SaveSlotIndex].X значение WinX
897   Записывает в WindowPositions[SaveSlotIndex].Y значение WinY
899 Иначе
901   Вызывает UE_LOGF(LogGameUserSettings, Warning, "UGameUserSettings::SetWindowPosition attempted to save window position in invalid slot %d. Maximum slot index is %d.", SaveSlotIndex, CVar_GameUserSettings_WindowPositionsMaxSize.GetValueOnAnyThread() - 1)
```

<a id="sym-1328224"></a>

## UGameUserSettings::SetWindowPosition

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 906 · function

```
void UGameUserSettings::SetWindowPosition(int32 WinX,int32 WinY)
```

Передаёт управление SetWindowPosition с аргументами WinX, WinY, 0. Сам вызов записан как отдельная инструкция.

AST · строки 906–909

```
908 Вызывает SetWindowPosition(WinX, WinY, 0)
```

<a id="sym-1328225"></a>

## UGameUserSettings::GetWindowPosition

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 911 · function

```
FIntPoint UGameUserSettings::GetWindowPosition(int32 SaveSlotIndex)
```

AST · строки 911–919

```
913 Если (WindowPositions.IsValidIndex(SaveSlotIndex))
915   Возвращает FIntPoint(WindowPositions[SaveSlotIndex].X, WindowPositions[SaveSlotIndex].Y)
918 Возвращает GetDefaultWindowPosition()
```

<a id="sym-1328226"></a>

## UGameUserSettings::GetWindowPosition

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 921 · function

```
FIntPoint UGameUserSettings::GetWindowPosition()
```

Возвращает результат GetWindowPosition с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 921–924

```
923 Возвращает GetWindowPosition(0)
```

<a id="sym-1328227"></a>

## UGameUserSettings::ReloadWindowPositions

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 926 · function

```
void UGameUserSettings::ReloadWindowPositions()
```

AST · строки 926–934

```
928 Объявляет — FProperty* WindowPositionsProperty = GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UGameUserSettings, WindowPositions));
929 Если (WindowPositionsProperty != nullptr)
931   Вызывает LoadConfigIni(false)
932   Вызывает ReloadConfig(GetClass(), *GGameUserSettingsIni, UE::LCPF_None, WindowPositionsProperty)
```

<a id="sym-1328228"></a>

## UGameUserSettings::GetMaxNumWindowPositionSaveSlots

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 936 · function

```
int32 UGameUserSettings::GetMaxNumWindowPositionSaveSlots() const
```

Возвращает результат CVar_GameUserSettings_WindowPositionsMaxSize.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 936–939

```
938 Возвращает CVar_GameUserSettings_WindowPositionsMaxSize.GetValueOnAnyThread()
```

<a id="sym-1328229"></a>

## UGameUserSettings::SetBenchmarkFallbackValues

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 941 · function

```
void UGameUserSettings::SetBenchmarkFallbackValues()
```

Передаёт управление ScalabilityQuality.SetBenchmarkFallback без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 941–944

```
943 Вызывает ScalabilityQuality.SetBenchmarkFallback()
```

<a id="sym-1328230"></a>

## UGameUserSettings::SetAudioQualityLevel

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 946 · function

```
void UGameUserSettings::SetAudioQualityLevel(int32 QualityLevel)
```

AST · строки 946–954

```
948 Если (AudioQualityLevel != QualityLevel)
950   Записывает в AudioQualityLevel значение QualityLevel
952   Вызывает USoundCue::StaticAudioQualityChanged(QualityLevel)
```

<a id="sym-1328231"></a>

## UGameUserSettings::SetFrameRateLimit

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 956 · function

```
void UGameUserSettings::SetFrameRateLimit(float NewLimit)
```

Выполняет присваивание FrameRateLimit из NewLimit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 956–959

```
958 Записывает в FrameRateLimit значение NewLimit
```

<a id="sym-1328232"></a>

## UGameUserSettings::GetFrameRateLimit

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 961 · function

```
float UGameUserSettings::GetFrameRateLimit() const
```

AST · строки 961–964

```
963 Возвращает FrameRateLimit
```

<a id="sym-1328233"></a>

## UGameUserSettings::SetOverallScalabilityLevel

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 966 · function

```
void UGameUserSettings::SetOverallScalabilityLevel(int32 Value)
```

Передаёт управление ScalabilityQuality.SetFromSingleQualityLevel с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 966–969

```
968 Вызывает ScalabilityQuality.SetFromSingleQualityLevel(Value)
```

<a id="sym-1328234"></a>

## UGameUserSettings::GetOverallScalabilityLevel

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 971 · function

```
int32 UGameUserSettings::GetOverallScalabilityLevel() const
```

Возвращает результат ScalabilityQuality.GetSingleQualityLevel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 971–974

```
973 Возвращает ScalabilityQuality.GetSingleQualityLevel()
```

<a id="sym-1328235"></a>

## UGameUserSettings::GetResolutionScaleInformationEx

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 976 · function

```
void UGameUserSettings::GetResolutionScaleInformationEx(float & CurrentScaleNormalized,float & CurrentScaleValue,float & MinScaleValue,float & MaxScaleValue) const
```

AST · строки 976–982

```
978 Записывает в CurrentScaleValue значение ScalabilityQuality.ResolutionQuality
979 Записывает в MinScaleValue значение Scalability::MinResolutionScale
980 Записывает в MaxScaleValue значение Scalability::MaxResolutionScale
981 Записывает в CurrentScaleNormalized значение ((float)CurrentScaleValue - (float)MinScaleValue) / (float)(MaxScaleValue - MinScaleValue)
```

<a id="sym-1328236"></a>

## UGameUserSettings::GetResolutionScaleNormalized

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 984 · function

```
float UGameUserSettings::GetResolutionScaleNormalized() const
```

AST · строки 984–990

```
986 Объявляет — float CurrentScaleNormalized, CurrentScaleValue, MinScaleValue, MaxScaleValue;
987 Вызывает GetResolutionScaleInformationEx(CurrentScaleNormalized, CurrentScaleValue, MinScaleValue, MaxScaleValue)
989 Возвращает CurrentScaleNormalized
```

<a id="sym-1328237"></a>

## UGameUserSettings::SetResolutionScaleValueEx

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 992 · function

```
void UGameUserSettings::SetResolutionScaleValueEx(float NewScaleValue)
```

AST · строки 992–999

```
994 Записывает в ScalabilityQuality.ResolutionQuality значение FMath::Clamp(NewScaleValue, Scalability::MinResolutionScale, Scalability::MaxResolutionScale)
995 Объявляет — const int32 ScreenWidth = (FullscreenMode == EWindowMode::WindowedFullscreen) ? GetDesktopResolution().X : ResolutionSizeX;
996 Объявляет — const int32 ScreenHeight = (FullscreenMode == EWindowMode::WindowedFullscreen) ? GetDesktopResolution().Y : ResolutionSizeY;
997 Записывает в DesiredScreenWidth значение ScreenWidth * ScalabilityQuality.ResolutionQuality / 100.0f
998 Записывает в DesiredScreenHeight значение ScreenHeight * ScalabilityQuality.ResolutionQuality / 100.0f
```

<a id="sym-1328238"></a>

## UGameUserSettings::SetResolutionScaleNormalized

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1001 · function

```
void UGameUserSettings::SetResolutionScaleNormalized(float NewScaleNormalized)
```

AST · строки 1001–1005

```
1003 Объявляет — const float RemappedValue = FMath::Lerp((float)Scalability::MinResolutionScale, (float)Scalability::MaxResolutionScale, NewScaleNormalized);
1004 Вызывает SetResolutionScaleValueEx(RemappedValue)
```

<a id="sym-1328239"></a>

## UGameUserSettings::SetViewDistanceQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1007 · function

```
void UGameUserSettings::SetViewDistanceQuality(int32 Value)
```

Передаёт управление ScalabilityQuality.SetViewDistanceQuality с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 1007–1010

```
1009 Вызывает ScalabilityQuality.SetViewDistanceQuality(Value)
```

<a id="sym-1328240"></a>

## UGameUserSettings::GetViewDistanceQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1012 · function

```
int32 UGameUserSettings::GetViewDistanceQuality() const
```

AST · строки 1012–1015

```
1014 Возвращает ScalabilityQuality.ViewDistanceQuality
```

<a id="sym-1328241"></a>

## UGameUserSettings::SetShadowQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1017 · function

```
void UGameUserSettings::SetShadowQuality(int32 Value)
```

Передаёт управление ScalabilityQuality.SetShadowQuality с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 1017–1020

```
1019 Вызывает ScalabilityQuality.SetShadowQuality(Value)
```

<a id="sym-1328242"></a>

## UGameUserSettings::GetShadowQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1022 · function

```
int32 UGameUserSettings::GetShadowQuality() const
```

AST · строки 1022–1025

```
1024 Возвращает ScalabilityQuality.ShadowQuality
```

<a id="sym-1328243"></a>

## UGameUserSettings::SetGlobalIlluminationQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1027 · function

```
void UGameUserSettings::SetGlobalIlluminationQuality(int32 Value)
```

Передаёт управление ScalabilityQuality.SetGlobalIlluminationQuality с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 1027–1030

```
1029 Вызывает ScalabilityQuality.SetGlobalIlluminationQuality(Value)
```

<a id="sym-1328244"></a>

## UGameUserSettings::GetGlobalIlluminationQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1032 · function

```
int32 UGameUserSettings::GetGlobalIlluminationQuality() const
```

AST · строки 1032–1035

```
1034 Возвращает ScalabilityQuality.GlobalIlluminationQuality
```

<a id="sym-1328245"></a>

## UGameUserSettings::SetReflectionQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1037 · function

```
void UGameUserSettings::SetReflectionQuality(int32 Value)
```

Передаёт управление ScalabilityQuality.SetReflectionQuality с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 1037–1040

```
1039 Вызывает ScalabilityQuality.SetReflectionQuality(Value)
```

<a id="sym-1328246"></a>

## UGameUserSettings::GetReflectionQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1042 · function

```
int32 UGameUserSettings::GetReflectionQuality() const
```

AST · строки 1042–1045

```
1044 Возвращает ScalabilityQuality.ReflectionQuality
```

<a id="sym-1328247"></a>

## UGameUserSettings::SetAntiAliasingQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1047 · function

```
void UGameUserSettings::SetAntiAliasingQuality(int32 Value)
```

Передаёт управление ScalabilityQuality.SetAntiAliasingQuality с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 1047–1050

```
1049 Вызывает ScalabilityQuality.SetAntiAliasingQuality(Value)
```

<a id="sym-1328248"></a>

## UGameUserSettings::GetAntiAliasingQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1052 · function

```
int32 UGameUserSettings::GetAntiAliasingQuality() const
```

AST · строки 1052–1055

```
1054 Возвращает ScalabilityQuality.AntiAliasingQuality
```

<a id="sym-1328249"></a>

## UGameUserSettings::SetTextureQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1057 · function

```
void UGameUserSettings::SetTextureQuality(int32 Value)
```

Передаёт управление ScalabilityQuality.SetTextureQuality с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 1057–1060

```
1059 Вызывает ScalabilityQuality.SetTextureQuality(Value)
```

<a id="sym-1328250"></a>

## UGameUserSettings::GetTextureQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1062 · function

```
int32 UGameUserSettings::GetTextureQuality() const
```

AST · строки 1062–1065

```
1064 Возвращает ScalabilityQuality.TextureQuality
```

<a id="sym-1328251"></a>

## UGameUserSettings::SetVisualEffectQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1067 · function

```
void UGameUserSettings::SetVisualEffectQuality(int32 Value)
```

Передаёт управление ScalabilityQuality.SetEffectsQuality с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 1067–1070

```
1069 Вызывает ScalabilityQuality.SetEffectsQuality(Value)
```

<a id="sym-1328252"></a>

## UGameUserSettings::GetVisualEffectQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1072 · function

```
int32 UGameUserSettings::GetVisualEffectQuality() const
```

AST · строки 1072–1075

```
1074 Возвращает ScalabilityQuality.EffectsQuality
```

<a id="sym-1328253"></a>

## UGameUserSettings::SetPostProcessingQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1077 · function

```
void UGameUserSettings::SetPostProcessingQuality(int32 Value)
```

Передаёт управление ScalabilityQuality.SetPostProcessQuality с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 1077–1080

```
1079 Вызывает ScalabilityQuality.SetPostProcessQuality(Value)
```

<a id="sym-1328254"></a>

## UGameUserSettings::GetPostProcessingQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1082 · function

```
int32 UGameUserSettings::GetPostProcessingQuality() const
```

AST · строки 1082–1085

```
1084 Возвращает ScalabilityQuality.PostProcessQuality
```

<a id="sym-1328255"></a>

## UGameUserSettings::SetFoliageQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1087 · function

```
void UGameUserSettings::SetFoliageQuality(int32 Value)
```

Передаёт управление ScalabilityQuality.SetFoliageQuality с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 1087–1090

```
1089 Вызывает ScalabilityQuality.SetFoliageQuality(Value)
```

<a id="sym-1328256"></a>

## UGameUserSettings::GetFoliageQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1092 · function

```
int32 UGameUserSettings::GetFoliageQuality() const
```

AST · строки 1092–1095

```
1094 Возвращает ScalabilityQuality.FoliageQuality
```

<a id="sym-1328257"></a>

## UGameUserSettings::SetShadingQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1097 · function

```
void UGameUserSettings::SetShadingQuality(int32 Value)
```

Передаёт управление ScalabilityQuality.SetShadingQuality с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 1097–1100

```
1099 Вызывает ScalabilityQuality.SetShadingQuality(Value)
```

<a id="sym-1328258"></a>

## UGameUserSettings::GetShadingQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1102 · function

```
int32 UGameUserSettings::GetShadingQuality() const
```

AST · строки 1102–1105

```
1104 Возвращает ScalabilityQuality.ShadingQuality
```

<a id="sym-1328259"></a>

## UGameUserSettings::SetLandscapeQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1107 · function

```
void UGameUserSettings::SetLandscapeQuality(int32 Value)
```

Передаёт управление ScalabilityQuality.SetLandscapeQuality с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 1107–1110

```
1109 Вызывает ScalabilityQuality.SetLandscapeQuality(Value)
```

<a id="sym-1328260"></a>

## UGameUserSettings::GetLandscapeQuality

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1112 · function

```
int32 UGameUserSettings::GetLandscapeQuality() const
```

AST · строки 1112–1115

```
1114 Возвращает ScalabilityQuality.LandscapeQuality
```

<a id="sym-1328261"></a>

## UGameUserSettings::GetGameUserSettings

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1117 · function

```
UGameUserSettings * UGameUserSettings::GetGameUserSettings()
```

Возвращает результат GEngine->GetGameUserSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1117–1120

```
1119 Возвращает GEngine->GetGameUserSettings()
```

<a id="sym-1328262"></a>

## UGameUserSettings::RunHardwareBenchmark

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1122 · function

```
void UGameUserSettings::RunHardwareBenchmark(int32 WorkScale,float CPUMultiplier,float GPUMultiplier)
```

AST · строки 1122–1130

```
1124 Записывает в ScalabilityQuality значение Scalability::BenchmarkQualityLevels(WorkScale, CPUMultiplier, GPUMultiplier)
1125 Записывает в LastCPUBenchmarkResult значение ScalabilityQuality.CPUBenchmarkResults
1126 Записывает в LastGPUBenchmarkResult значение ScalabilityQuality.GPUBenchmarkResults
1127 Записывает в LastCPUBenchmarkSteps значение ScalabilityQuality.CPUBenchmarkSteps
1128 Записывает в LastGPUBenchmarkSteps значение ScalabilityQuality.GPUBenchmarkSteps
1129 Записывает в LastGPUBenchmarkMultiplier значение GPUMultiplier
```

<a id="sym-1328263"></a>

## UGameUserSettings::ApplyHardwareBenchmarkResults

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1132 · function

```
void UGameUserSettings::ApplyHardwareBenchmarkResults()
```

AST · строки 1132–1143

```
1135 Вызывает Scalability::SetQualityLevels(ScalabilityQuality)
1137 Если (bEnableScalabilitySettings)
1139   Вызывает Scalability::SaveState(GGameUserSettingsIni)
1142 Вызывает SaveSettings()
```

<a id="sym-1328264"></a>

## UGameUserSettings::SupportsHDRDisplayOutput

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1145 · function

```
bool UGameUserSettings::SupportsHDRDisplayOutput() const
```

AST · строки 1145–1152

```
1147 Ветка препроцессора — #if PLATFORM_USES_DYNAMIC_HDR_SETTING
1148   Возвращает true
1149   Ветка препроцессора — #else
1150     Возвращает GRHISupportsHDROutput
```

<a id="sym-1328265"></a>

## UGameUserSettings::EnableHDRDisplayOutput

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1154 · function

```
void UGameUserSettings::EnableHDRDisplayOutput(bool bEnable,int32 DisplayNits)
```

Передаёт управление EnableHDRDisplayOutputInternal с аргументами bEnable, DisplayNits, false. Сам вызов записан как отдельная инструкция.

AST · строки 1154–1157

```
1156 Вызывает EnableHDRDisplayOutputInternal(bEnable, DisplayNits, false)
```

<a id="sym-1328266"></a>

## UGameUserSettings::EnableHDRDisplayOutputInternal

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1159 · function

```
void UGameUserSettings::EnableHDRDisplayOutputInternal(bool bEnable,int32 DisplayNits,bool bFromUserSettings)
```

AST · строки 1159–1190

```
1161 Объявляет — static IConsoleVariable* CVarHDROutputEnabled = IConsoleManager::Get().FindConsoleVariable(TEXT("r.HDR.EnableHDROutput"));
1163 Если (CVarHDROutputEnabled)
1165   Если (bEnable && (!SupportsHDRDisplayOutput() || !IsHDRAllowed()))
1167     Вызывает UE_LOGF(LogGameUserSettings, Display, "Tried to enable HDR display output but unsupported or disallowed, forcing off.")
1168     Записывает в bEnable значение false
1172   Если (bEnable)
1174     Вызывает CVarHDROutputEnabled->Set(1, bFromUserSettings ? ECVF_SetByGameSetting : ECVF_SetByCode)
1178   Если (!bEnable)
1180     Вызывает CVarHDROutputEnabled->Set(0, bFromUserSettings ? ECVF_SetByGameSetting : ECVF_SetByCode)
1184   Ветка препроцессора — #if !PLATFORM_USES_FIXED_HDR_SETTING
1186     Записывает в bUseHDRDisplayOutput значение bEnable
1188   Записывает в HDRDisplayOutputNits значение DisplayNits
```

<a id="sym-1328267"></a>

## UGameUserSettings::GetCurrentHDRDisplayNits

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1192 · function

```
int32 UGameUserSettings::GetCurrentHDRDisplayNits() const
```

Выбирает возвращаемое выражение по условию bUseHDRDisplayOutput. При истинном условии вычисляется HDRDisplayOutputNits, при ложном — 0.

AST · строки 1192–1195

```
1194 Возвращает bUseHDRDisplayOutput ? HDRDisplayOutputNits : 0
```

<a id="sym-1328268"></a>

## UGameUserSettings::SetMaximumHDRDisplayNits

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1197 · function

```
void UGameUserSettings::SetMaximumHDRDisplayNits(int32 DisplayNits)
```

Выполняет присваивание HDRDisplayOutputNits из DisplayNits. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1197–1200

```
1199 Записывает в HDRDisplayOutputNits значение DisplayNits
```

<a id="sym-1328269"></a>

## UGameUserSettings::GetMaximumHDRDisplayNits

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1202 · function

```
int32 UGameUserSettings::GetMaximumHDRDisplayNits() const
```

AST · строки 1202–1205

```
1204 Возвращает HDRDisplayOutputNits
```

<a id="sym-1328270"></a>

## UGameUserSettings::SetHDRCalibrationUsed

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1207 · function

```
void UGameUserSettings::SetHDRCalibrationUsed(bool bUseCalibration)
```

Выполняет присваивание bUseHDRDisplayCalibration из bUseCalibration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1207–1210

```
1209 Записывает в bUseHDRDisplayCalibration значение bUseCalibration
```

<a id="sym-1328271"></a>

## UGameUserSettings::IsHDRCalibrationUsed

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1212 · function

```
bool UGameUserSettings::IsHDRCalibrationUsed() const
```

AST · строки 1212–1215

```
1214 Возвращает bUseHDRDisplayCalibration
```

<a id="sym-1328272"></a>

## UGameUserSettings::SetHDRPaperWhiteNits

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1217 · function

```
void UGameUserSettings::SetHDRPaperWhiteNits(float Nits)
```

Выполняет присваивание HDRPaperWhiteNits из Nits. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1217–1220

```
1219 Записывает в HDRPaperWhiteNits значение Nits
```

<a id="sym-1328273"></a>

## UGameUserSettings::GetHDRPaperWhiteNits

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1222 · function

```
float UGameUserSettings::GetHDRPaperWhiteNits() const
```

AST · строки 1222–1225

```
1224 Возвращает HDRPaperWhiteNits
```

<a id="sym-1328274"></a>

## UGameUserSettings::SetHDRUILuminanceNits

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1227 · function

```
void UGameUserSettings::SetHDRUILuminanceNits(float Nits)
```

Выполняет присваивание HDRUILuminanceNits из Nits. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1227–1230

```
1229 Записывает в HDRUILuminanceNits значение Nits
```

<a id="sym-1328275"></a>

## UGameUserSettings::GetHDRUILuminanceNits

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1232 · function

```
float UGameUserSettings::GetHDRUILuminanceNits() const
```

AST · строки 1232–1235

```
1234 Возвращает HDRUILuminanceNits
```

<a id="sym-1328276"></a>

## UGameUserSettings::SetHDRUILuminanceSeparate

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1237 · function

```
void UGameUserSettings::SetHDRUILuminanceSeparate(bool bIndependent)
```

Выполняет присваивание bIsHDRUILuminanceSeparate из bIndependent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1237–1240

```
1239 Записывает в bIsHDRUILuminanceSeparate значение bIndependent
```

<a id="sym-1328277"></a>

## UGameUserSettings::IsHDRUILuminanceSeparate

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1242 · function

```
bool UGameUserSettings::IsHDRUILuminanceSeparate() const
```

AST · строки 1242–1245

```
1244 Возвращает bIsHDRUILuminanceSeparate
```

<a id="sym-1328278"></a>

## UGameUserSettings::SetHDREnabled

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1247 · function

```
void UGameUserSettings::SetHDREnabled(bool bEnableHDR)
```

Передаёт управление EnableHDRDisplayOutputInternal с аргументами bEnableHDR, HDRDisplayOutputNits, true. Сам вызов записан как отдельная инструкция.

AST · строки 1247–1250

```
1249 Вызывает EnableHDRDisplayOutputInternal(bEnableHDR, HDRDisplayOutputNits, true)
```

<a id="sym-1328279"></a>

## UGameUserSettings::IsHDREnabled

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1252 · function

```
bool UGameUserSettings::IsHDREnabled() const
```

AST · строки 1252–1255

```
1254 Возвращает bUseHDRDisplayOutput
```

<a id="sym-1328280"></a>

## UGameUserSettings::IsGlobalIlluminationAllowed

Source/Runtime/Engine/Private/GameUserSettings.cpp, строка 1257 · function

```
bool UGameUserSettings::IsGlobalIlluminationAllowed(UObject * WorldContextObject) const
```

AST · строки 1257–1269

```
1259 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::ReturnNull);
1261 Объявляет — const EShaderPlatform ShaderPlatform = World && World->Scene ? World->Scene->GetShaderPlatform() : GMaxRHIShaderPlatform;
1263 Объявляет — static const auto CVarLumenAllowed = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Lumen.DiffuseIndirect.Allow"));
1265 Объявляет — const bool bLumenAllowed = CVarLumenAllowed->GetValueOnGameThread() && DoesPlatformSupportLumenGI(ShaderPlatform);
1268 Возвращает bLumenAllowed
```

<a id="sym-1328281"></a>

## __anon35194a510102

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 149 · function

```
__anon35194a510102(const UWorld* InWorld)
```

Лямбда AST · строки 149–156

```
148 Захват лямбды — []
150 Объявляет — UGameViewportClient* Client = InWorld->GetGameViewport();
151 Если (!Client)
153   Завершает вызов без значения
155 Вызывает Client->SSSwapControllers()
```

<a id="sym-1328282"></a>

## FCsvLocalPlayer::FCsvLocalPlayer

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 179 · function

```
FCsvLocalPlayer::FCsvLocalPlayer()
```

AST · строки 179–185

```
181 Записывает в CategoryIndex значение INDEX_NONE
182 Записывает в PrevViewOrigin значение FVector::ZeroVector
183 Записывает в LastFrame значение 0
184 Записывает в PrevTime значение 0.0
```

<a id="sym-1328283"></a>

## UGameViewportClient::EnableCsvPlayerStats

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 195 · function

```
void UGameViewportClient::EnableCsvPlayerStats(int32 LocalPlayerCount)
```

AST · строки 195–217

```
197 Ветка препроцессора — #if CSV_PROFILER_STATS
198   Если (GCsvLocalPlayers.Num() < LocalPlayerCount)
200     Цикл — for (int PlayerIndex = GCsvLocalPlayers.Num(); PlayerIndex < LocalPlayerCount; PlayerIndex++)
202       Объявляет — FCsvLocalPlayer& CsvData = GCsvLocalPlayers.Add(PlayerIndex);
203       Объявляет — uint32 index = GCsvLocalPlayers.Num() - 1;
204       Объявляет — FString CategoryName = (PlayerIndex == 0) ? TEXT("View") : FString::Printf(TEXT("View%d"), index);
205       Записывает в CsvData.CategoryIndex значение FCsvProfiler::Get()->RegisterCategory(CategoryName, (PlayerIndex == 0) ? true : false, false)
209   Объявляет — int32 PlayerIndex = 0;
210   Перебор — for (auto& KV : GCsvLocalPlayers)
212     Объявляет — FCsvLocalPlayer& value = KV.Value;
213     Вызывает FCsvProfiler::Get()->EnableCategoryByIndex(value.CategoryIndex, PlayerIndex < LocalPlayerCount)
214     Операция — PlayerIndex++
```

<a id="sym-1328284"></a>

## UGameViewportClient::UpdateCsvCameraStats

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 219 · function

```
void UGameViewportClient::UpdateCsvCameraStats(const TMap<ULocalPlayer *,FSceneView * > & PlayerViewMap)
```

AST · строки 219–279

```
221 Ветка препроцессора — #if CSV_PROFILER_STATS
222   Объявляет — UWorld* MyWorld = GetWorld();
223   Если (!ensure(World))
225     Завершает вызов без значения
228   Цикл — for (TMap<ULocalPlayer*, FSceneView*>::TConstIterator It(PlayerViewMap); It; ++It)
230     Объявляет — ULocalPlayer* LocalPlayer = It.Key();
231     Объявляет — FSceneView* SceneView = It.Value();
233     Объявляет — uint32 PlayerIndex = ConvertLocalPlayerToGamePlayerIndex(LocalPlayer);
234     Если (PlayerIndex != INDEX_NONE)
236       Объявляет — FCsvLocalPlayer& CsvData = GCsvLocalPlayers.FindOrAdd(PlayerIndex);
237       Если (CsvData.CategoryIndex == INDEX_NONE)
239         Объявляет — uint32 index = GCsvLocalPlayers.Num() - 1;
240         Объявляет — FString CategoryName = LocalPlayer->IsPrimaryPlayer() ? TEXT("View") : FString::Printf(TEXT("View%d"), index);
241         Записывает в CsvData.CategoryIndex значение FCsvProfiler::Get()->RegisterCategory(CategoryName, (index == 0) ? true : false, false)
244       Объявляет — FVector ViewOrigin = SceneView->ViewMatrices.GetViewOrigin();
245       Объявляет — FVector Diff = ViewOrigin - CsvData.PrevViewOrigin;
246       Объявляет — float CurrentTime = MyWorld->GetRealTimeSeconds();
247       Объявляет — float DeltaT = CurrentTime - CsvData.PrevTime;
248       Записывает в CsvData.PrevViewOrigin значение ViewOrigin
249       Записывает в CsvData.LastFrame значение GFrameNumber
250       Записывает в CsvData.PrevTime значение CurrentTime
252       Вызывает FCsvProfiler::RecordCustomStat("PosX", CsvData.CategoryIndex, ViewOrigin.X, ECsvCustomStatOp::Set)
253       Вызывает FCsvProfiler::RecordCustomStat("PosY", CsvData.CategoryIndex, ViewOrigin.Y, ECsvCustomStatOp::Set)
254       Вызывает FCsvProfiler::RecordCustomStat("PosZ", CsvData.CategoryIndex, ViewOrigin.Z, ECsvCustomStatOp::Set)
256       Если (!FMath::IsNearlyZero(DeltaT))
258         Объявляет — FVector Velocity = Diff / float(DeltaT);
259         Объявляет — float CameraSpeed = Velocity.Size();
260         Объявляет — float CameraSpeed2D = Velocity.Size2D();
262         Вызывает FCsvProfiler::RecordCustomStat("Speed", CsvData.CategoryIndex, CameraSpeed, ECsvCustomStatOp::Set)
263         Вызывает FCsvProfiler::RecordCustomStat("Speed2D", CsvData.CategoryIndex, CameraSpeed2D, ECsvCustomStatOp::Set)
266       Ветка препроцессора — #if !UE_BUILD_SHIPPING
267         Объявляет — FVector ForwardVec = SceneView->ViewMatrices.GetOverriddenTranslatedViewMatrix().GetColumn(2);
268         Объявляет — FVector UpVec = SceneView->ViewMatrices.GetOverriddenTranslatedViewMatrix().GetColumn(1);
269         Вызывает FCsvProfiler::RecordCustomStat("ForwardX", CsvData.CategoryIndex, ForwardVec.X, ECsvCustomStatOp::Set)
270         Вызывает FCsvProfiler::RecordCustomStat("ForwardY", CsvData.CategoryIndex, ForwardVec.Y, ECsvCustomStatOp::Set)
271         Вызывает FCsvProfiler::RecordCustomStat("ForwardZ", CsvData.CategoryIndex, ForwardVec.Z, ECsvCustomStatOp::Set)
272         Вызывает FCsvProfiler::RecordCustomStat("UpX", CsvData.CategoryIndex, UpVec.X, ECsvCustomStatOp::Set)
273         Вызывает FCsvProfiler::RecordCustomStat("UpY", CsvData.CategoryIndex, UpVec.Y, ECsvCustomStatOp::Set)
274         Вызывает FCsvProfiler::RecordCustomStat("UpZ", CsvData.CategoryIndex, UpVec.Z, ECsvCustomStatOp::Set)
```

<a id="sym-1328285"></a>

## UGameViewportClient::UGameViewportClient

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 282 · function

```
UGameViewportClient::UGameViewportClient(const FObjectInitializer & ObjectInitializer)
```

AST · строки 282–388

```
283 Инициализирует — : Super(ObjectInitializer) , EngineShowFlags(ESFIM_Game) , Viewport(nullptr) , CurrentBufferVisualizationMode(NAME_None) , CurrentNaniteVisualizationMode(NAME_None) , CurrentLumenVisualizationMode(NAME_None) , CurrentMegaLightsVisualizationMode(NAME_None) , CurrentSubstrateVisualizationMode(NAME_None) , CurrentGroomVisualizationMode(NAME_None) , CurrentVirtualShadowMapVisualizationMode(NAME_None) , HighResScreenshotDialog(nullptr) , bUseSoftwareCursorWidgets(true) , bIgnoreInput(false) , MouseCaptureMode(EMouseCaptureMode::CapturePermanently) , bHideCursorDuringCapture(false) , MouseLockMode(EMouseLockMode::LockOnCapture) , bIsMouseOverClient(false) #if WITH_EDITOR , bUseMouseForTouchInEditor(false)
305 Записывает в bIsPlayInEditorViewport значение false
306 Записывает в ViewModeIndex значение VMI_Lit
308 Вызывает SplitscreenInfo.Init(FSplitscreenData(), ESplitScreenType::SplitTypeCount)
310 Объявляет — static float OneOverThree = 1.0f / 3.0f;
311 Объявляет — static float TwoOverThree = 2.0f / 3.0f;
313 Вызывает SplitscreenInfo[ESplitScreenType::None].PlayerData.Add(FPerPlayerSplitscreenData(1.0f, 1.0f, 0.0f, 0.0f))
315 Вызывает SplitscreenInfo[ESplitScreenType::TwoPlayer_Horizontal].PlayerData.Add(FPerPlayerSplitscreenData(1.0f, 0.5f, 0.0f, 0.0f))
316 Вызывает SplitscreenInfo[ESplitScreenType::TwoPlayer_Horizontal].PlayerData.Add(FPerPlayerSplitscreenData(1.0f, 0.5f, 0.0f, 0.5f))
318 Вызывает SplitscreenInfo[ESplitScreenType::TwoPlayer_Vertical].PlayerData.Add(FPerPlayerSplitscreenData(0.5f, 1.0f, 0.0f, 0.0f))
319 Вызывает SplitscreenInfo[ESplitScreenType::TwoPlayer_Vertical].PlayerData.Add(FPerPlayerSplitscreenData(0.5f, 1.0f, 0.5f, 0.0f))
321 Вызывает SplitscreenInfo[ESplitScreenType::ThreePlayer_FavorTop].PlayerData.Add(FPerPlayerSplitscreenData(1.0f, 0.5f, 0.0f, 0.0f))
322 Вызывает SplitscreenInfo[ESplitScreenType::ThreePlayer_FavorTop].PlayerData.Add(FPerPlayerSplitscreenData(0.5f, 0.5f, 0.0f, 0.5f))
323 Вызывает SplitscreenInfo[ESplitScreenType::ThreePlayer_FavorTop].PlayerData.Add(FPerPlayerSplitscreenData(0.5f, 0.5f, 0.5f, 0.5f))
325 Вызывает SplitscreenInfo[ESplitScreenType::ThreePlayer_FavorBottom].PlayerData.Add(FPerPlayerSplitscreenData(0.5f, 0.5f, 0.0f, 0.0f))
326 Вызывает SplitscreenInfo[ESplitScreenType::ThreePlayer_FavorBottom].PlayerData.Add(FPerPlayerSplitscreenData(0.5f, 0.5f, 0.5f, 0.0f))
327 Вызывает SplitscreenInfo[ESplitScreenType::ThreePlayer_FavorBottom].PlayerData.Add(FPerPlayerSplitscreenData(1.0f, 0.5f, 0.0f, 0.5f))
329 Вызывает SplitscreenInfo[ESplitScreenType::ThreePlayer_Vertical].PlayerData.Add(FPerPlayerSplitscreenData(OneOverThree, 1.0f, 0.0f, 0.0f))
330 Вызывает SplitscreenInfo[ESplitScreenType::ThreePlayer_Vertical].PlayerData.Add(FPerPlayerSplitscreenData(OneOverThree, 1.0f, OneOverThree, 0.0f))
331 Вызывает SplitscreenInfo[ESplitScreenType::ThreePlayer_Vertical].PlayerData.Add(FPerPlayerSplitscreenData(OneOverThree, 1.0f, TwoOverThree, 0.0f))
333 Вызывает SplitscreenInfo[ESplitScreenType::ThreePlayer_Horizontal].PlayerData.Add(FPerPlayerSplitscreenData(1.0f, OneOverThree, 0.0f, 0.0f))
334 Вызывает SplitscreenInfo[ESplitScreenType::ThreePlayer_Horizontal].PlayerData.Add(FPerPlayerSplitscreenData(1.0f, OneOverThree, 0.0f, OneOverThree))
335 Вызывает SplitscreenInfo[ESplitScreenType::ThreePlayer_Horizontal].PlayerData.Add(FPerPlayerSplitscreenData(1.0f, OneOverThree, 0.0f, TwoOverThree))
337 Вызывает SplitscreenInfo[ESplitScreenType::ThreePlayer_Grid].PlayerData.Add(FPerPlayerSplitscreenData(0.5f, 0.5f, 0.0f, 0.0f))
338 Вызывает SplitscreenInfo[ESplitScreenType::ThreePlayer_Grid].PlayerData.Add(FPerPlayerSplitscreenData(0.5f, 0.5f, 0.5f, 0.0f))
339 Вызывает SplitscreenInfo[ESplitScreenType::ThreePlayer_Grid].PlayerData.Add(FPerPlayerSplitscreenData(0.5f, 0.5f, 0.0f, 0.5f))
342 Вызывает SplitscreenInfo[ESplitScreenType::FourPlayer_Grid].PlayerData.Add(FPerPlayerSplitscreenData(0.5f, 0.5f, 0.0f, 0.0f))
343 Вызывает SplitscreenInfo[ESplitScreenType::FourPlayer_Grid].PlayerData.Add(FPerPlayerSplitscreenData(0.5f, 0.5f, 0.5f, 0.0f))
344 Вызывает SplitscreenInfo[ESplitScreenType::FourPlayer_Grid].PlayerData.Add(FPerPlayerSplitscreenData(0.5f, 0.5f, 0.0f, 0.5f))
345 Вызывает SplitscreenInfo[ESplitScreenType::FourPlayer_Grid].PlayerData.Add(FPerPlayerSplitscreenData(0.5f, 0.5f, 0.5f, 0.5f))
347 Вызывает SplitscreenInfo[ESplitScreenType::FourPlayer_Vertical].PlayerData.Add(FPerPlayerSplitscreenData(0.25f, 1.0f, 0.0f, 0.0f))
348 Вызывает SplitscreenInfo[ESplitScreenType::FourPlayer_Vertical].PlayerData.Add(FPerPlayerSplitscreenData(0.25f, 1.0f, 0.25f, 0.0f))
349 Вызывает SplitscreenInfo[ESplitScreenType::FourPlayer_Vertical].PlayerData.Add(FPerPlayerSplitscreenData(0.25f, 1.0f, 0.5f, 0.0f))
350 Вызывает SplitscreenInfo[ESplitScreenType::FourPlayer_Vertical].PlayerData.Add(FPerPlayerSplitscreenData(0.25f, 1.0f, 0.75f, 0.0f))
352 Вызывает SplitscreenInfo[ESplitScreenType::FourPlayer_Horizontal].PlayerData.Add(FPerPlayerSplitscreenData(1.f, 0.25f, 0.0f, 0.0f))
353 Вызывает SplitscreenInfo[ESplitScreenType::FourPlayer_Horizontal].PlayerData.Add(FPerPlayerSplitscreenData(1.f, 0.25f, 0.0f, 0.25f))
354 Вызывает SplitscreenInfo[ESplitScreenType::FourPlayer_Horizontal].PlayerData.Add(FPerPlayerSplitscreenData(1.f, 0.25f, 0.0f, 0.5f))
355 Вызывает SplitscreenInfo[ESplitScreenType::FourPlayer_Horizontal].PlayerData.Add(FPerPlayerSplitscreenData(1.f, 0.25f, 0.0f, 0.75f))
357 Записывает в bSuppressTransitionMessage значение true
359 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
361   Записывает в StatUnitData значение new FStatUnitData()
362   Записывает в StatThermalsData значение new FStatThermalsData()
363   Записывает в StatHitchesData значение new FStatHitchesData()
364   Вызывает FCoreDelegates::StatCheckEnabled.AddUObject(this, &UGameViewportClient::HandleViewportStatCheckEnabled)
365   Вызывает FCoreDelegates::StatEnabled.AddUObject(this, &UGameViewportClient::HandleViewportStatEnabled)
366   Вызывает FCoreDelegates::StatDisabled.AddUObject(this, &UGameViewportClient::HandleViewportStatDisabled)
367   Вызывает FCoreDelegates::StatDisableAll.AddUObject(this, &UGameViewportClient::HandleViewportStatDisableAll)
369   Если (FSlateApplication::IsInitialized())
371     Вызывает FSlateApplication::Get().OnRegularWindowMovedOrResized().AddUObject(this, &UGameViewportClient::HandleRegularWindowMovedOrResized)
372     Ветка препроцессора — #if WITH_EDITOR
373       Если (GIsEditor)
375         Вызывает FSlateApplication::Get().OnWindowDPIScaleChanged().AddUObject(this, &UGameViewportClient::HandleWindowDPIScaleChanged)
380   Записывает в AudioDeviceDestroyedHandle значение FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.AddLambda([this](const Audio::FDeviceId InDeviceId) { if (InDeviceId == AudioDevice.GetDeviceID()) { AudioDevice.Reset(); } })
```

<a id="sym-1328286"></a>

## UGameViewportClient::UGameViewportClient::__anon35194a510202

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 381 · function

```
UGameViewportClient::UGameViewportClient::__anon35194a510202(const Audio::FDeviceId InDeviceId)
```

Лямбда AST · строки 381–386

```
380 Захват лямбды — [this]
382 Если (InDeviceId == AudioDevice.GetDeviceID())
384   Вызывает AudioDevice.Reset()
```

<a id="sym-1328287"></a>

## UGameViewportClient::UGameViewportClient

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 390 · function

```
UGameViewportClient::UGameViewportClient(FVTableHelper & Helper)
```

AST · строки 390–409

```
391 Инициализирует — : Super(Helper) , bEnablePlayersSplitRT(false) , EngineShowFlags(ESFIM_Game) , Viewport(nullptr) , CurrentBufferVisualizationMode(NAME_None) , CurrentNaniteVisualizationMode(NAME_None) , CurrentLumenVisualizationMode(NAME_None) , CurrentMegaLightsVisualizationMode(NAME_None) , CurrentSubstrateVisualizationMode(NAME_None) , CurrentGroomVisualizationMode(NAME_None) , CurrentVirtualShadowMapVisualizationMode(NAME_None) , HighResScreenshotDialog(nullptr) , bIgnoreInput(false) , MouseCaptureMode(EMouseCaptureMode::CapturePermanently) , bHideCursorDuringCapture(false) , MouseLockMode(EMouseLockMode::LockOnCapture)
407 Пустое тело функции.
```

<a id="sym-1328288"></a>

## UGameViewportClient::~UGameViewportClient

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 411 · function

```
UGameViewportClient::~UGameViewportClient()
```

AST · строки 411–455

```
413 Если (EngineShowFlags.Collision)
416   Записывает в World значение nullptr
418   Вызывает EngineShowFlags.SetCollision(false)
419   Вызывает ToggleShowCollision()
422 Вызывает FCoreDelegates::StatCheckEnabled.RemoveAll(this)
423 Вызывает FCoreDelegates::StatEnabled.RemoveAll(this)
424 Вызывает FCoreDelegates::StatDisabled.RemoveAll(this)
425 Вызывает FCoreDelegates::StatDisableAll.RemoveAll(this)
427 Если (FSlateApplication::IsInitialized())
429   Вызывает FSlateApplication::Get().OnRegularWindowMovedOrResized().RemoveAll(this)
430   Ветка препроцессора — #if WITH_EDITOR
431     Если (GIsEditor)
433       Вызывает FSlateApplication::Get().OnWindowDPIScaleChanged().RemoveAll(this)
438 Если (StatHitchesData)
440   Операция — delete StatHitchesData
441   Записывает в StatHitchesData значение NULL
444 Если (StatUnitData)
446   Операция — delete StatUnitData
447   Записывает в StatUnitData значение NULL
450 Если (StatThermalsData)
452   Операция — delete StatThermalsData
453   Записывает в StatThermalsData значение NULL
```

<a id="sym-1328289"></a>

## UGameViewportClient::PostInitProperties

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 457 · function

```
void UGameViewportClient::PostInitProperties()
```

AST · строки 457–461

```
459 Вызывает Super::PostInitProperties()
460 Записывает в EngineShowFlags значение FEngineShowFlags(ESFIM_Game)
```

<a id="sym-1328290"></a>

## UGameViewportClient::BeginDestroy

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 463 · function

```
void UGameViewportClient::BeginDestroy()
```

AST · строки 463–474

```
465 Если (AudioDeviceDestroyedHandle.IsValid())
467   Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.Remove(AudioDeviceDestroyedHandle)
468   Вызывает AudioDeviceDestroyedHandle.Reset()
470 Вызывает AudioDevice.Reset()
472 Вызывает RemoveAllViewportWidgets()
473 Вызывает Super::BeginDestroy()
```

<a id="sym-1328291"></a>

## UGameViewportClient::DetachViewportClient

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 476 · function

```
void UGameViewportClient::DetachViewportClient()
```

AST · строки 476–482

```
478 Записывает в ViewportConsole значение NULL
479 Вызывает ResetHardwareCursorStates()
480 Вызывает RemoveAllViewportWidgets()
481 Вызывает RemoveFromRoot()
```

<a id="sym-1328292"></a>

## UGameViewportClient::CreateViewport

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 484 · function

```
TSharedRef<FSceneViewport> UGameViewportClient::CreateViewport(TSharedPtr<SViewport> InViewportWidget)
```

Возвращает результат FSceneViewport::Create с аргументами this, InViewportWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–487

```
486 Возвращает FSceneViewport::Create(this, InViewportWidget)
```

<a id="sym-1328293"></a>

## UGameViewportClient::CreateGameViewport

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 489 · function

```
FSceneViewport * UGameViewportClient::CreateGameViewport(TSharedPtr<SViewport> InViewportWidget)
```

AST · строки 489–494

```
491 Объявляет — FSceneViewport* Result = new FSceneViewport(InViewportWidget);
492 Вызывает Result->SetViewportClient(this)
493 Возвращает Result
```

<a id="sym-1328294"></a>

## UGameViewportClient::GetGameViewport

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 496 · function

```
FSceneViewport * UGameViewportClient::GetGameViewport()
```

AST · строки 496–499

```
498 Возвращает Viewport
```

<a id="sym-1328295"></a>

## UGameViewportClient::GetGameViewport

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 501 · function

```
const FSceneViewport * UGameViewportClient::GetGameViewport() const
```

AST · строки 501–504

```
503 Возвращает Viewport
```

<a id="sym-1328296"></a>

## UGameViewportClient::GetGameViewportWidget

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 507 · function

```
TSharedPtr<class SViewport> UGameViewportClient::GetGameViewportWidget() const
```

AST · строки 507–517

```
509 Объявляет — const FSceneViewport* SceneViewport = GetGameViewport();
510 Если (SceneViewport != nullptr)
512   Объявляет — TWeakPtr<SViewport> WeakViewportWidget = SceneViewport->GetViewportWidget();
513   Объявляет — TSharedPtr<SViewport> ViewportWidget = WeakViewportWidget.Pin();
514   Возвращает ViewportWidget
516 Возвращает nullptr
```

<a id="sym-1328297"></a>

## UGameViewportClient::Tick

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 519 · function

```
void UGameViewportClient::Tick(float DeltaTime)
```

Передаёт управление TickDelegate.Broadcast с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 519–522

```
521 Вызывает TickDelegate.Broadcast(DeltaTime)
```

<a id="sym-1328298"></a>

## UGameViewportClient::ConsoleCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 524 · function

```
FString UGameViewportClient::ConsoleCommand(const FString & Command)
```

AST · строки 524–530

```
526 Объявляет — FString TruncatedCommand = Command.Left(1000);
527 Объявляет — FConsoleOutputDevice ConsoleOut(ViewportConsole);
528 Вызывает Exec( GetWorld(), *TruncatedCommand,ConsoleOut)
529 Возвращает *ConsoleOut
```

<a id="sym-1328299"></a>

## UGameViewportClient::SetEnabledStats

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 532 · function

```
void UGameViewportClient::SetEnabledStats(const TArray<FString> & InEnabledStats)
```

AST · строки 532–552

```
534 Если (FPlatformProcess::SupportsMultithreading())
536   Записывает в EnabledStats значение InEnabledStats
538 Иначе
540   Вызывает UE_LOGF(LogPlayerManagement, Warning, "WARNING: Stats disabled for non multi-threading platforms")
543 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
544   Если (UWorld* MyWorld = GetWorld())
546     Если (FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager())
548       Вызывает Audio::FAudioDebugger::ResolveDesiredStats(this)
```

<a id="sym-1328300"></a>

## UGameViewportClient::Init

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 555 · function

```
void UGameViewportClient::Init(struct FWorldContext & WorldContext,UGameInstance * OwningGameInstance,bool bCreateNewAudioDevice)
```

AST · строки 555–644

```
558 Вызывает WorldContext.AddRef(static_cast<UWorld*&>(World))
561 Записывает в GameInstance значение OwningGameInstance
564 Записывает в MouseCaptureMode значение GetDefault<UInputSettings>()->DefaultViewportMouseCaptureMode
565 Объявляет — FString DefaultViewportMouseCaptureMode;
566 Если (FParse::Value(FCommandLine::Get(), TEXT("DefaultViewportMouseCaptureMode="), DefaultViewportMouseCaptureMode))
568   Объявляет — const UEnum* EnumPtr = StaticEnum<EMouseCaptureMode>();
569   Вызывает checkf(EnumPtr, TEXT("Unable to find EMouseCaptureMode enum"))
570   Если (EnumPtr)
572     Объявляет — int64 EnumValue = EnumPtr->GetValueByName(FName(*DefaultViewportMouseCaptureMode));
573     Если (EnumValue != INDEX_NONE)
575       Записывает в MouseCaptureMode значение static_cast<EMouseCaptureMode>(EnumValue)
577     Иначе
579       Вызывает UE_LOGF(LogInit, Warning, "Unknown DefaultViewportMouseCaptureMode %ls. Command line setting will be ignored.", *DefaultViewportMouseCaptureMode)
583 Записывает в MouseLockMode значение GetDefault<UInputSettings>()->DefaultViewportMouseLockMode
586 Если (!FApp::CanEverRender())
588   Записывает в MouseCaptureMode значение EMouseCaptureMode::NoCapture
589   Записывает в MouseLockMode значение EMouseLockMode::DoNotLock
593 Если (FSlateApplication::Get().IsRenderingOffScreen())
594   Записывает в MouseLockMode значение EMouseLockMode::DoNotLock
598 Объявляет — const UUserInterfaceSettings* UISettings = GetDefault<UUserInterfaceSettings>(UUserInterfaceSettings::StaticClass());
600 Если (GEngine)
602   Объявляет — FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager();
603   Если (AudioDeviceManager)
606     Объявляет — FAudioDeviceParams DeviceParams = AudioDeviceManager->GetDefaultParamsForNewWorld();
607     Записывает в DeviceParams.AssociatedWorld значение World
609     Записывает в AudioDevice значение AudioDeviceManager->RequestAudioDevice(DeviceParams)
611     Если (AudioDevice.IsValid())
613       Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
614         Вызывает Audio::FAudioDebugger::ResolveDesiredStats(this)
618       Если (World)
620         Вызывает AudioDevice.GetAudioDevice()->SetDefaultBaseSoundMix(World->GetWorldSettings()->DefaultBaseSoundMix)
623         Вызывает World->SetAudioDevice(AudioDevice)
628       Записывает в WorldContext.AudioDeviceID значение AudioDevice.GetDeviceID()
634 Перебор — for ( auto& Entry : UISettings->SoftwareCursors )
636   Вызывает SetSoftwareCursorFromClassPath(Entry.Key, Entry.Value)
640 Перебор — for ( auto& Entry : UISettings->HardwareCursors )
642   Вызывает SetHardwareCursor(Entry.Key, Entry.Value.CursorPath, Entry.Value.HotSpot)
```

<a id="sym-1328301"></a>

## UGameViewportClient::RebuildCursors

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 646 · function

```
void UGameViewportClient::RebuildCursors()
```

AST · строки 646–660

```
648 Объявляет — const UUserInterfaceSettings* UISettings = GetDefault<UUserInterfaceSettings>(UUserInterfaceSettings::StaticClass());
650 Перебор — for (auto& Entry : UISettings->SoftwareCursors)
652   Вызывает SetSoftwareCursorFromClassPath(Entry.Key, Entry.Value)
656 Перебор — for (auto& Entry : UISettings->HardwareCursors)
658   Вызывает SetHardwareCursor(Entry.Key, Entry.Value.CursorPath, Entry.Value.HotSpot)
```

<a id="sym-1328302"></a>

## UGameViewportClient::GetWorld

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 662 · function

```
UWorld * UGameViewportClient::GetWorld() const
```

AST · строки 662–665

```
664 Возвращает World
```

<a id="sym-1328303"></a>

## UGameViewportClient::GetGameInstance

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 667 · function

```
UGameInstance * UGameViewportClient::GetGameInstance() const
```

AST · строки 667–670

```
669 Возвращает GameInstance
```

<a id="sym-1328304"></a>

## UGameViewportClient::TryToggleFullscreenOnInputKey

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 672 · function

```
bool UGameViewportClient::TryToggleFullscreenOnInputKey(FKey Key,EInputEvent EventType)
```

AST · строки 672–682

```
674 Если ((Key == EKeys::Enter && EventType == EInputEvent::IE_Pressed && FSlateApplication::Get().GetModifierKeys().IsAltDown() && GetDefault<UInputSettings>()->bAltEnterTogglesFullscreen) || (IsRunningGame() && Key == EKeys::F11 && EventType == EInputEvent::IE_Pressed && GetDefault<UInputSettings>()->bF11TogglesFullscreen && !FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Control | EModifierKey::Alt)))
677   Вызывает HandleToggleFullscreenCommand()
678   Возвращает true
681 Возвращает false
```

<a id="sym-1328305"></a>

## UGameViewportClient::RemapControllerInput

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 684 · function

```
void UGameViewportClient::RemapControllerInput(FInputKeyEventArgs & InOutEventArgs)
```

AST · строки 684–723

```
686 Объявляет — const int32 NumLocalPlayers = World ? World->GetGameInstance()->GetNumLocalPlayers() : 0;
688 Если (NumLocalPlayers > 1 && InOutEventArgs.Key.IsGamepadKey() && GetDefault<UGameMapsSettings>()->bOffsetPlayerGamepadIds)
691   Если (CVarRemapDeviceIdForOffsetPlayerGamepadIds.GetValueOnAnyThread())
693     Объявляет — const TArray<ULocalPlayer*>& CurrentLocalPlayers = World->GetGameInstance()->GetLocalPlayers();
694     Если (CurrentLocalPlayers.IsValidIndex(InOutEventArgs.ControllerId) && CurrentLocalPlayers.IsValidIndex(InOutEventArgs.ControllerId + 1))
696       Объявляет — const FPlatformUserId DesiredPlatformUser = CurrentLocalPlayers[InOutEventArgs.ControllerId + 1]->GetPlatformUserId();
698       Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
701       Объявляет — FInputDeviceId DesiredInputDeviceId = DeviceMapper.GetPrimaryInputDeviceForUser(DesiredPlatformUser);
702       Если (!DesiredInputDeviceId.IsValid())
705         Записывает в DesiredInputDeviceId значение DeviceMapper.AllocateNewInputDeviceId()
708         Вызывает DeviceMapper.Internal_MapInputDeviceToUser(DesiredInputDeviceId, DesiredPlatformUser, EInputDeviceConnectionState::Connected)
712       Записывает в InOutEventArgs.InputDevice значение DesiredInputDeviceId
717   Операция — InOutEventArgs.ControllerId++
719 Иначе
719   Если (InOutEventArgs.Viewport->IsPlayInEditorViewport() && InOutEventArgs.Key.IsGamepadKey())
721     Вызывает GEngine->RemapGamepadControllerIdForPIE(this, InOutEventArgs.ControllerId)
```

<a id="sym-1328306"></a>

## UGameViewportClient::InputKey

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 725 · function

```
bool UGameViewportClient::InputKey(const FInputKeyEventArgs & InEventArgs)
```

AST · строки 725–811

```
727 Объявляет — FInputKeyEventArgs EventArgs = InEventArgs;
729 Если (TryToggleFullscreenOnInputKey(EventArgs.Key, EventArgs.Event))
731   Возвращает true
734 Если (EventArgs.Key == EKeys::LeftMouseButton && EventArgs.Event == EInputEvent::IE_Pressed)
736   Вызывает GEngine->SetFlashIndicatorLatencyMarker(GFrameCounter)
739 Вызывает RemapControllerInput(EventArgs)
742 Ветка препроцессора — #if WITH_EDITOR
743   Если (EventArgs.Key.IsGamepadKey())
748     Объявляет — const FViewportClient* InViewportClient = InEventArgs.Viewport != nullptr ? InEventArgs.Viewport->GetClient() : nullptr;
749     Если (InViewportClient == this)
751       Объявляет — const ULevelEditorPlaySettings* PlayInSettings = GetDefault<ULevelEditorPlaySettings>();
752       Объявляет — const bool CanRouteGamepadToSecondWindow = [&PlayInSettings] { bool RouteGamepadToSecondWindow(false); return (PlayInSettings->GetRouteGamepadToSecondWindow(RouteGamepadToSecondWindow) && RouteGamepadToSecondWindow); }();
753       Объявляет — const bool CanRunUnderOneProcess = [&PlayInSettings] { bool RunUnderOneProcess(false); return (PlayInSettings->GetRunUnderOneProcess(RunUnderOneProcess) && RunUnderOneProcess); }();
754       Если (CanRouteGamepadToSecondWindow && CanRunUnderOneProcess && InEventArgs.Viewport->IsPlayInEditorViewport())
756         Если (UGameViewportClient* NextViewport = GEngine->GetNextPIEViewport(this))
758           Объявляет — const bool bResult = NextViewport->InputKey(InEventArgs);
759           Возвращает false
767 Если (IgnoreInput())
769   Возвращает ViewportConsole ? ViewportConsole->InputKey(EventArgs.InputDevice, EventArgs.Key, EventArgs.Event, EventArgs.AmountDepressed, EventArgs.IsGamepad()) : false
772 Вызывает OnInputKeyEvent.Broadcast(EventArgs)
774 Ветка препроцессора — #if WITH_EDITOR
776   Если (GameViewportInputKeyDelegate.IsBound())
778     Если ( GameViewportInputKeyDelegate.Execute(EventArgs.Key, FSlateApplication::Get().GetModifierKeys(), EventArgs.Event) )
780       Возвращает true
786 Объявляет — bool bResult = ( ViewportConsole ? ViewportConsole->InputKey(EventArgs.InputDevice, EventArgs.Key, EventArgs.Event, EventArgs.AmountDepressed, EventArgs.IsGamepad()) : false );
789 Если (!bResult && OnOverrideInputKeyEvent.IsBound())
791   Записывает в bResult значение OnOverrideInputKeyEvent.Execute(EventArgs)
794 Если (!bResult)
796   Объявляет — ULocalPlayer* const TargetPlayer = GEngine->GetLocalPlayerFromInputDevice(this, EventArgs.InputDevice);
797   Если (TargetPlayer && TargetPlayer->PlayerController)
799     Записывает в bResult значение TargetPlayer->PlayerController->InputKey(EventArgs)
803   Если (!bResult && EventArgs.Key.IsMouseButton())
805     Записывает в bResult значение true
810 Возвращает bResult
```

<a id="sym-1328307"></a>

## UGameViewportClient::InputKey::__anon35194a510302

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 752 · function

```
UGameViewportClient::InputKey::__anon35194a510302
```

Лямбда AST · строки 752–752

```
752 Захват лямбды — [&PlayInSettings]
752 Объявляет — bool RouteGamepadToSecondWindow(false);
752 Возвращает (PlayInSettings->GetRouteGamepadToSecondWindow(RouteGamepadToSecondWindow) && RouteGamepadToSecondWindow)
```

<a id="sym-1328308"></a>

## UGameViewportClient::InputKey::__anon35194a510402

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 753 · function

```
UGameViewportClient::InputKey::__anon35194a510402
```

Лямбда AST · строки 753–753

```
753 Захват лямбды — [&PlayInSettings]
753 Объявляет — bool RunUnderOneProcess(false);
753 Возвращает (PlayInSettings->GetRunUnderOneProcess(RunUnderOneProcess) && RunUnderOneProcess)
```

<a id="sym-1328309"></a>

## UGameViewportClient::InputAxis

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 813 · function

```
bool UGameViewportClient::InputAxis(const FInputKeyEventArgs & InArgs)
```

AST · строки 813–894

```
815 Если (IgnoreInput())
817   Возвращает false
821 Объявляет — FInputKeyEventArgs MutableEventArgs = InArgs;
823 Объявляет — FViewport* InViewport = MutableEventArgs.Viewport;
824 Объявляет — const bool bGamepad = MutableEventArgs.IsGamepad();
825 Объявляет — float Delta = MutableEventArgs.AmountDepressed;
827 Вызывает RemapControllerInput(MutableEventArgs)
829 Ветка препроцессора — #if WITH_EDITOR
830   Если (bGamepad && InViewport)
835     Объявляет — const FViewportClient* InViewportClient = InViewport->GetClient();
836     Если (InViewportClient == this)
838       Объявляет — const ULevelEditorPlaySettings* PlayInSettings = GetDefault<ULevelEditorPlaySettings>();
839       Объявляет — const bool CanRouteGamepadToSecondWindow = [&PlayInSettings] { bool RouteGamepadToSecondWindow(false); return (PlayInSettings->GetRouteGamepadToSecondWindow(RouteGamepadToSecondWindow) && RouteGamepadToSecondWindow); }();
840       Объявляет — const bool CanRunUnderOneProcess = [&PlayInSettings] { bool RunUnderOneProcess(false); return (PlayInSettings->GetRunUnderOneProcess(RunUnderOneProcess) && RunUnderOneProcess); }();
841       Если (CanRouteGamepadToSecondWindow && CanRunUnderOneProcess && InViewport->IsPlayInEditorViewport())
843         Если (UGameViewportClient* NextViewport = GEngine->GetNextPIEViewport(this))
845           Объявляет — const bool bResult = NextViewport->InputAxis(MutableEventArgs);
846           Возвращает false
853 Вызывает OnInputAxisEvent.Broadcast(InViewport, MutableEventArgs.ControllerId, MutableEventArgs.Key, Delta, MutableEventArgs.DeltaTime, MutableEventArgs.NumSamples, MutableEventArgs.IsGamepad())
855 Объявляет — bool bResult = false;
860 Если (InViewport)
862   Если ( !( InViewport->IsSlateViewport() && InViewport->IsPlayInEditorViewport() ) || ViewportConsole == nullptr || !ViewportConsole->ConsoleActive() )
865     Если (ViewportConsole != nullptr)
867       Записывает в bResult значение ViewportConsole->InputAxis(MutableEventArgs.InputDevice, MutableEventArgs.Key, Delta, MutableEventArgs.DeltaTime, MutableEventArgs.NumSamples, MutableEventArgs.IsGamepad())
871     Если (!bResult && OnOverrideInputAxisEvent.IsBound())
873       Записывает в bResult значение OnOverrideInputAxisEvent.Execute(MutableEventArgs, Delta, MutableEventArgs.DeltaTime, MutableEventArgs.NumSamples)
876     Если (!bResult)
878       Объявляет — ULocalPlayer* const TargetPlayer = GEngine->GetLocalPlayerFromInputDevice(this, MutableEventArgs.InputDevice);
879       Если (TargetPlayer && TargetPlayer->PlayerController)
881         Записывает в bResult значение TargetPlayer->PlayerController->InputKey(MutableEventArgs)
885     Если ( InViewport->IsSlateViewport() && InViewport->IsPlayInEditorViewport() )
888       Записывает в bResult значение true
893 Возвращает bResult
```

<a id="sym-1328310"></a>

## UGameViewportClient::InputAxis::__anon35194a510502

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 839 · function

```
UGameViewportClient::InputAxis::__anon35194a510502
```

Лямбда AST · строки 839–839

```
839 Захват лямбды — [&PlayInSettings]
839 Объявляет — bool RouteGamepadToSecondWindow(false);
839 Возвращает (PlayInSettings->GetRouteGamepadToSecondWindow(RouteGamepadToSecondWindow) && RouteGamepadToSecondWindow)
```

<a id="sym-1328311"></a>

## UGameViewportClient::InputAxis::__anon35194a510602

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 840 · function

```
UGameViewportClient::InputAxis::__anon35194a510602
```

Лямбда AST · строки 840–840

```
840 Захват лямбды — [&PlayInSettings]
840 Объявляет — bool RunUnderOneProcess(false);
840 Возвращает (PlayInSettings->GetRunUnderOneProcess(RunUnderOneProcess) && RunUnderOneProcess)
```

<a id="sym-1328312"></a>

## UGameViewportClient::InputChar

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 897 · function

```
bool UGameViewportClient::InputChar(FViewport * InViewport,int32 ControllerId,TCHAR Character)
```

AST · строки 897–918

```
900 Объявляет — FString CharacterString;
901 Обновляет CharacterString операцией += с Character
904 Объявляет — bool bResult = (ViewportConsole ? ViewportConsole->InputChar(FInputDeviceId::CreateFromInternalId(ControllerId), CharacterString) : false);
906 Если (IgnoreInput())
908   Возвращает bResult
912 Если (!bResult)
914   Записывает в bResult значение Super::InputChar(InViewport, ControllerId, Character)
917 Возвращает bResult
```

<a id="sym-1328313"></a>

## UGameViewportClient::InputTouch

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 920 · function

```
bool UGameViewportClient::InputTouch(FViewport * const InViewport,const FTouchId TouchId,const ETouchType::Type Type,const FVector2D & TouchLocation,const float Force,const uint64 Timestamp)
```

AST · строки 920–945

```
928 Если (IgnoreInput())
930   Возвращает false
934 Объявляет — bool bResult = (ViewportConsole ? ViewportConsole->InputTouch(TouchId, Type, TouchLocation, Force, Timestamp) : false);
935 Если (!bResult)
937   Объявляет — ULocalPlayer* const TargetPlayer = GEngine->GetLocalPlayerFromInputDevice(this, TouchId.GetDeviceId());
938   Если (TargetPlayer && TargetPlayer->PlayerController)
940     Записывает в bResult значение TargetPlayer->PlayerController->InputTouch(TouchId, Type, TouchLocation, Force, Timestamp)
944 Возвращает bResult
```

<a id="sym-1328314"></a>

## UGameViewportClient::InputMotion

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 947 · function

```
bool UGameViewportClient::InputMotion(FViewport * InViewport,const FInputDeviceId DeviceId,const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration,const uint64 Timestamp)
```

AST · строки 947–964

```
949 Если (IgnoreInput() || !GetDefault<UInputSettings>()->bEnableMotionControls)
951   Возвращает false
955 Объявляет — bool bResult = false;
957 Объявляет — ULocalPlayer* const TargetPlayer = GEngine->GetLocalPlayerFromInputDevice(this, DeviceId);
958 Если (TargetPlayer && TargetPlayer->PlayerController)
960   Записывает в bResult значение TargetPlayer->PlayerController->InputMotion(DeviceId, Tilt, RotationRate, Gravity, Acceleration, Timestamp)
963 Возвращает bResult
```

<a id="sym-1328315"></a>

## UGameViewportClient::InputGesture

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 966 · function

```
bool UGameViewportClient::InputGesture(FViewport * InViewport,const FInputDeviceId DeviceId,EGestureEvent GestureType,EGesturePhase GesturePhase,const FVector2D & GestureDelta,bool bIsDirectionInvertedFromDevice,const uint64 Timestamp)
```

AST · строки 966–982

```
968 Если (IgnoreInput())
970   Возвращает false
973 Объявляет — bool bResult = false;
975 Объявляет — ULocalPlayer* const TargetPlayer = GEngine->GetLocalPlayerFromInputDevice(this, DeviceId);
976 Если (TargetPlayer && TargetPlayer->PlayerController)
978   Записывает в bResult значение TargetPlayer->PlayerController->InputGesture(DeviceId, GestureType, GesturePhase, GestureDelta, bIsDirectionInvertedFromDevice, Timestamp)
981 Возвращает bResult
```

<a id="sym-1328316"></a>

## UGameViewportClient::SetIsSimulateInEditorViewport

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 984 · function

```
void UGameViewportClient::SetIsSimulateInEditorViewport(bool bInIsSimulateInEditorViewport)
```

AST · строки 984–1005

```
986 Если (FPlatformMisc::DesktopTouchScreen() && GetUseMouseForTouch())
988   Вызывает FSlateApplication::Get().SetGameIsFakingTouchEvents(!bInIsSimulateInEditorViewport)
991 Перебор — for (ULocalPlayer* LocalPlayer : GetOuterUEngine()->GetGamePlayers(this))
993   Если (LocalPlayer->PlayerController)
995     Если (bInIsSimulateInEditorViewport)
997       Вызывает LocalPlayer->PlayerController->CleanupGameViewport()
999     Иначе
1001       Вызывает LocalPlayer->PlayerController->CreateTouchInterface()
```

<a id="sym-1328317"></a>

## UGameViewportClient::UpdateViewportClientWindowDPIScale

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1007 · function

```
float UGameViewportClient::UpdateViewportClientWindowDPIScale() const
```

AST · строки 1007–1019

```
1009 Объявляет — TSharedPtr<SWindow> PinnedWindow = GetWindow();
1011 Объявляет — float DPIScale = 1.0f;
1013 Если (PinnedWindow.IsValid() && PinnedWindow->GetNativeWindow().IsValid())
1015   Записывает в DPIScale значение PinnedWindow->GetNativeWindow()->GetDPIScaleFactor()
1018 Возвращает DPIScale
```

<a id="sym-1328318"></a>

## UGameViewportClient::MouseEnter

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1021 · function

```
void UGameViewportClient::MouseEnter(FViewport * InViewport,int32 x,int32 y)
```

AST · строки 1021–1041

```
1023 Вызывает Super::MouseEnter(InViewport, x, y)
1025 Если (FPlatformMisc::DesktopTouchScreen() && InViewport && GetUseMouseForTouch() && GetGameViewport() && !GetGameViewport()->GetPlayInEditorIsSimulate())
1027   Вызывает FSlateApplication::Get().SetGameIsFakingTouchEvents(true)
1031 Объявляет — TSharedPtr<ICursor> PlatformCursor = FSlateApplication::Get().GetPlatformCursor();
1032 Если ( ICursor* Cursor = PlatformCursor.Get() )
1034   Перебор — for ( auto& Entry : HardwareCursors )
1036     Вызывает Cursor->SetTypeShape(Entry.Key, Entry.Value)
1040 Записывает в bIsMouseOverClient значение true
```

<a id="sym-1328319"></a>

## UGameViewportClient::MouseLeave

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1043 · function

```
void UGameViewportClient::MouseLeave(FViewport * InViewport)
```

AST · строки 1043–1079

```
1045 Вызывает Super::MouseLeave(InViewport)
1047 Если (InViewport && GetUseMouseForTouch())
1050   Если ( !FSlateApplication::Get().IsDragDropping() )
1052     Объявляет — FIntPoint LastViewportCursorPos;
1053     Вызывает InViewport->GetMousePos(LastViewportCursorPos, false)
1055     Если (FPlatformMisc::DesktopTouchScreen())
1057       Объявляет — TSharedPtr<class SViewport> ViewportWidget = GetGameViewportWidget();
1058       Если (ViewportWidget.IsValid() && !ViewportWidget->HasFocusedDescendants())
1060         Объявляет — FVector2D CursorPos(LastViewportCursorPos.X, LastViewportCursorPos.Y);
1061         Вызывает FSlateApplication::Get().SetGameIsFakingTouchEvents(false, &CursorPos)
1067 Ветка препроцессора — #if WITH_EDITOR
1072   Если ( !FSlateApplication::Get().IsDragDropping() )
1074     Записывает в bIsMouseOverClient значение false
1075     Вызывает ResetHardwareCursorStates()
```

<a id="sym-1328320"></a>

## UGameViewportClient::ResetHardwareCursorStates

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1081 · function

```
void UGameViewportClient::ResetHardwareCursorStates()
```

AST · строки 1081–1092

```
1084 Объявляет — TSharedPtr<ICursor> PlatformCursor = FSlateApplication::Get().GetPlatformCursor();
1085 Если (ICursor* Cursor = PlatformCursor.Get())
1087   Перебор — for (auto& Entry : HardwareCursors)
1089     Вызывает Cursor->SetTypeShape(Entry.Key, nullptr)
```

<a id="sym-1328321"></a>

## UGameViewportClient::GetMousePosition

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1094 · function

```
bool UGameViewportClient::GetMousePosition(FVector2D & MousePosition) const
```

AST · строки 1094–1110

```
1096 Объявляет — bool bGotMousePosition = false;
1098 Если (Viewport && FSlateApplication::Get().IsMouseAttached())
1100   Объявляет — FIntPoint MousePos;
1101   Вызывает Viewport->GetMousePos(MousePos)
1102   Если (MousePos.X >= 0 && MousePos.Y >= 0)
1104     Записывает в MousePosition значение FVector2D(MousePos)
1105     Записывает в bGotMousePosition значение true
1109 Возвращает bGotMousePosition
```

<a id="sym-1328322"></a>

## UGameViewportClient::RequiresUncapturedAxisInput

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1112 · function

```
bool UGameViewportClient::RequiresUncapturedAxisInput() const
```

AST · строки 1112–1128

```
1114 Объявляет — bool bRequired = false;
1115 Если (Viewport != NULL && Viewport->HasFocus())
1117   Если (ViewportConsole && ViewportConsole->ConsoleActive())
1119     Записывает в bRequired значение true
1121   Иначе
1121     Если (GameInstance && GameInstance->GetFirstLocalPlayerController())
1123       Записывает в bRequired значение GameInstance->GetFirstLocalPlayerController()->ShouldShowMouseCursor()
1127 Возвращает bRequired
```

<a id="sym-1328323"></a>

## UGameViewportClient::GetCursor

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1131 · function

```
EMouseCursor::Type UGameViewportClient::GetCursor(FViewport * InViewport,int32 X,int32 Y)
```

AST · строки 1131–1152

```
1134 Если (!FSlateApplication::Get().IsActive())
1136   Возвращает EMouseCursor::Default
1138 Иначе
1138   Если (!InViewport->HasMouseCapture() && !InViewport->HasFocus())
1140     Возвращает EMouseCursor::Default
1142   Иначе
1142     Если (ViewportConsole && ViewportConsole->ConsoleActive())
1144       Возвращает EMouseCursor::Default
1146     Иначе
1146       Если (GameInstance && GameInstance->GetFirstLocalPlayerController())
1148         Возвращает GameInstance->GetFirstLocalPlayerController()->GetMouseCursor()
1151 Возвращает FViewportClient::GetCursor(InViewport, X, Y)
```

<a id="sym-1328324"></a>

## UGameViewportClient::SetVirtualCursorWidget

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1154 · function

```
void UGameViewportClient::SetVirtualCursorWidget(EMouseCursor::Type Cursor,UUserWidget * UserWidget)
```

AST · строки 1154–1164

```
1156 Если (UserWidget)
1158   Вызывает SetSoftwareCursorWidget(Cursor, UserWidget)
1160 Иначе
1162   Вызывает CursorWidgets.Remove(Cursor)
```

<a id="sym-1328325"></a>

## UGameViewportClient::AddSoftwareCursorFromSlateWidget

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1166 · function

```
void UGameViewportClient::AddSoftwareCursorFromSlateWidget(EMouseCursor::Type InCursorType,TSharedPtr<SWidget> CursorWidgetPtr)
```

AST · строки 1166–1173

```
1169 Если (CursorWidgetPtr.IsValid())
1171   Вызывает SetSoftwareCursorWidget(InCursorType, CursorWidgetPtr)
```

<a id="sym-1328326"></a>

## UGameViewportClient::AddSoftwareCursor

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1175 · function

```
void UGameViewportClient::AddSoftwareCursor(EMouseCursor::Type Cursor,const FSoftClassPath & CursorClass)
```

Передаёт управление SetSoftwareCursorFromClassPath с аргументами Cursor, CursorClass. Сам вызов записан как отдельная инструкция.

AST · строки 1175–1178

```
1177 Вызывает SetSoftwareCursorFromClassPath(Cursor, CursorClass)
```

<a id="sym-1328327"></a>

## UGameViewportClient::SetSoftwareCursorFromClassPath

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1180 · function

```
void UGameViewportClient::SetSoftwareCursorFromClassPath(EMouseCursor::Type Cursor,const FSoftClassPath & CursorClass)
```

AST · строки 1180–1198

```
1182 Если (CursorClass.IsValid())
1184   Если (UClass* Class = CursorClass.TryLoadClass<UUserWidget>())
1186     Объявляет — UUserWidget* UserWidget = CreateWidget(GetGameInstance(), Class);
1187     Вызывает SetSoftwareCursorWidget(Cursor, UserWidget)
1189   Иначе
1191     Вызывает FMessageLog("PIE").Warning(FText::Format(LOCTEXT("SetSoftwareCursorFromClassPath:LoadFailed", "UGameViewportClient::SetSoftwareCursorFromClassPath: Could not load cursor class '{0}'."), FText::FromString(CursorClass.GetAssetName())))
1194 Иначе
1196   Вызывает FMessageLog("PIE").Warning(LOCTEXT("SetSoftwareCursorFromClassPath:InvalidClass", "UGameViewportClient::SetSoftwareCursorFromClassPath: Invalid class specified."))
```

<a id="sym-1328328"></a>

## UGameViewportClient::SetSoftwareCursorWidget

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1200 · function

```
void UGameViewportClient::SetSoftwareCursorWidget(EMouseCursor::Type InCursorType,TSharedPtr<SWidget> CursorWidgetPtr)
```

AST · строки 1200–1210

```
1202 Если (CursorWidgetPtr.IsValid())
1204   Вызывает CursorWidgets.Emplace(InCursorType, CursorWidgetPtr)
1206 Иначе
1208   Вызывает CursorWidgets.Remove(InCursorType)
```

<a id="sym-1328329"></a>

## UGameViewportClient::SetSoftwareCursorWidget

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1212 · function

```
void UGameViewportClient::SetSoftwareCursorWidget(EMouseCursor::Type InCursorType,class UUserWidget * UserWidget)
```

AST · строки 1212–1222

```
1214 Если (UserWidget)
1216   Вызывает SetSoftwareCursorWidget(InCursorType, UserWidget->TakeWidget())
1218 Иначе
1220   Вызывает CursorWidgets.Remove(InCursorType)
```

<a id="sym-1328330"></a>

## UGameViewportClient::GetSoftwareCursorWidget

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1224 · function

```
TSharedPtr<SWidget> UGameViewportClient::GetSoftwareCursorWidget(EMouseCursor::Type Cursor) const
```

AST · строки 1224–1235

```
1226 Если (CursorWidgets.Contains(Cursor))
1228   Объявляет — const TSharedPtr<SWidget> CursorWidgetPtr = CursorWidgets.FindRef(Cursor);
1229   Если (CursorWidgetPtr.IsValid())
1231     Возвращает CursorWidgetPtr
1234 Возвращает nullptr
```

<a id="sym-1328331"></a>

## UGameViewportClient::HasSoftwareCursor

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1237 · function

```
bool UGameViewportClient::HasSoftwareCursor(EMouseCursor::Type Cursor) const
```

Возвращает результат CursorWidgets.Contains с аргументами Cursor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1237–1240

```
1239 Возвращает CursorWidgets.Contains(Cursor)
```

<a id="sym-1328332"></a>

## UGameViewportClient::AddCursorWidget

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1242 · function

```
void UGameViewportClient::AddCursorWidget(EMouseCursor::Type Cursor,class UUserWidget * CursorWidget)
```

AST · строки 1242–1249

```
1245 Если (CursorWidget)
1247   Вызывает SetSoftwareCursorWidget(Cursor, CursorWidget->TakeWidget())
```

<a id="sym-1328333"></a>

## UGameViewportClient::MapCursor

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1251 · function

```
TOptional<TSharedRef<SWidget>> UGameViewportClient::MapCursor(FViewport * InViewport,const FCursorReply & CursorReply)
```

AST · строки 1251–1271

```
1253 Если (bUseSoftwareCursorWidgets)
1255   Если (CursorReply.GetCursorType() != EMouseCursor::None)
1257     Объявляет — const TSharedPtr<SWidget> CursorWidgetPtr = CursorWidgets.FindRef(CursorReply.GetCursorType());
1259     Если (CursorWidgetPtr.IsValid())
1261       Возвращает CursorWidgetPtr.ToSharedRef()
1263     Иначе
1265       Вызывает UE_LOGF(LogPlayerManagement, Warning, "UGameViewportClient::MapCursor: Could not find cursor to map to %d.", int32(CursorReply.GetCursorType()))
1270 Возвращает TOptional<TSharedRef<SWidget>>()
```

<a id="sym-1328334"></a>

## UGameViewportClient::SetViewport

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1273 · function

```
void UGameViewportClient::SetViewport(FSceneViewport * InViewport)
```

AST · строки 1273–1283

```
1275 Объявляет — FSceneViewport* PreviousViewport = Viewport;
1276 Записывает в Viewport значение InViewport
1278 Если ( PreviousViewport == NULL && Viewport != NULL )
1281   Вызывает LayoutPlayers()
```

<a id="sym-1328335"></a>

## UGameViewportClient::AddAssociation

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1285 · function

```
void UGameViewportClient::AddAssociation(FViewport & InViewport)
```

AST с фрагментами · строки 1285–1328

```
1287 Объявляет — FSceneViewport* SceneViewport = InViewport.AsSceneViewport();
1288 Если (!SceneViewport || Viewport == SceneViewport)
1290   Завершает вызов без значения
1293 Если (Viewport)
1296   Завершает вызов без значения
1298 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SetViewport(SceneViewport);
1300 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (!GameLayerManager.IsValid())
1304 Операция — SAssignNew(GameLayerManager, SGameLayerManager) .SceneViewport(SceneViewport) [ SAssignNew(ViewportOverlayWidget, SOverlay) ]
1310 Вызывает GameLayerManager->SetSceneViewport(SceneViewport)
1312 Если (TSharedPtr<SViewport> ViewportWidget = SceneViewport->GetViewportWidget().Pin())
1315   Если (TSharedPtr<SWidget> Child = ViewportWidget->GetContent())
1317     Если (Child->GetWidgetClass().GetWidgetType() == SOverlay::StaticWidgetClass().GetWidgetType())
1319       Операция — StaticCastSharedPtr<SOverlay>(Child)->AddSlot(0) [ GameLayerManager->AsWidget() ]
1323       Завершает вызов без значения
1326   Вызывает ViewportWidget->SetContent(GameLayerManager->AsWidget())
```

<a id="sym-1328336"></a>

## UGameViewportClient::RemoveAssociation

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1330 · function

```
void UGameViewportClient::RemoveAssociation(FViewport & InViewport)
```

AST с фрагментами · строки 1330–1366

```
1332 Если (Viewport != &InViewport)
1334   Завершает вызов без значения
1337 Объявляет — FSceneViewport* SceneViewport = InViewport.AsSceneViewport();
1338 Если (SceneViewport && GameLayerManager.IsValid())
1340   Объявляет — TSharedPtr<SViewport> SlateViewport = SceneViewport->GetViewportWidget().Pin();
1341   Если (SlateViewport.IsValid())
1343     Если (SlateViewport->GetContent() == GameLayerManager->AsWidget())
1345       Вызывает SlateViewport->SetContent(SNullWidget::NullWidget)
1347     Иначе
1347       Если (SlateViewport->GetContent().IsValid() && SlateViewport->GetContent()->GetWidgetClass().GetWidgetType() == SOverlay::StaticWidgetClass().GetWidgetType())
1349         Объявляет — TSharedPtr<SOverlay> Overlay = StaticCastSharedPtr<SOverlay>(SlateViewport->GetContent());
1350         Вызывает Overlay->RemoveSlot(GameLayerManager->AsWidget())
1354   Вызывает GameLayerManager->SetSceneViewport(nullptr)
1358 Если (FGenericPlatformMisc::DesktopTouchScreen())
1360   Вызывает FSlateApplication::Get().SetGameIsFakingTouchEvents(false)
1363 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SetViewport(nullptr);
1365 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1328337"></a>

## UGameViewportClient::GetWindow

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1368 · function

```
TSharedPtr<SWindow> UGameViewportClient::GetWindow() const
```

AST · строки 1368–1384

```
1370 Если (TSharedPtr<SWindow> Pinned = Window.Pin())
1372   Возвращает Pinned
1374 Если (Viewport)
1376   Если (TSharedPtr<SViewport> ViewportWidget = Viewport->GetViewportWidget().Pin())
1378     Объявляет — TSharedPtr<SWindow> Found = FSlateApplication::Get().FindWidgetWindow(ViewportWidget.ToSharedRef());
1379     Записывает в Window значение Found.ToWeakPtr()
1380     Возвращает Found
1383 Возвращает nullptr
```

<a id="sym-1328338"></a>

## UGameViewportClient::SetViewportOverlayWidget

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1386 · function

```
void UGameViewportClient::SetViewportOverlayWidget(TSharedPtr<SWindow> InWindow,TSharedRef<SOverlay> InViewportOverlayWidget)
```

AST · строки 1386–1390

```
1388 Записывает в Window значение InWindow
1389 Записывает в ViewportOverlayWidget значение InViewportOverlayWidget
```

<a id="sym-1328339"></a>

## UGameViewportClient::SetGameLayerManager

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1392 · function

```
void UGameViewportClient::SetGameLayerManager(TSharedPtr<IGameLayerManager> LayerManager)
```

Выполняет присваивание GameLayerManager из LayerManager. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1392–1395

```
1394 Записывает в GameLayerManager значение LayerManager
```

<a id="sym-1328340"></a>

## UGameViewportClient::GetViewportSize

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1397 · function

```
void UGameViewportClient::GetViewportSize(FVector2D & out_ViewportSize) const
```

AST · строки 1397–1404

```
1399 Если ( Viewport != NULL )
1401   Записывает в out_ViewportSize.X значение Viewport->GetSizeXY().X
1402   Записывает в out_ViewportSize.Y значение Viewport->GetSizeXY().Y
```

<a id="sym-1328341"></a>

## UGameViewportClient::IsFullScreenViewport

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1406 · function

```
bool UGameViewportClient::IsFullScreenViewport() const
```

AST · строки 1406–1414

```
1408 Если (Viewport != nullptr)
1410   Возвращает Viewport->IsFullscreen()
1413 Возвращает false
```

<a id="sym-1328342"></a>

## UGameViewportClient::IsExclusiveFullscreenViewport

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1416 · function

```
bool UGameViewportClient::IsExclusiveFullscreenViewport() const
```

AST · строки 1416–1424

```
1418 Если (Viewport != nullptr)
1420   Возвращает Viewport->IsExclusiveFullscreen()
1423 Возвращает false
```

<a id="sym-1328343"></a>

## UGameViewportClient::ShouldForceFullscreenViewport

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1426 · function

```
bool UGameViewportClient::ShouldForceFullscreenViewport() const
```

AST · строки 1426–1453

```
1428 Объявляет — bool bResult = false;
1429 Если ( GForceFullscreen )
1431   Записывает в bResult значение true
1433 Иначе
1433   Если ( GetOuterUEngine()->GetNumGamePlayers(this) == 0 )
1435     Записывает в bResult значение true
1437   Иначе
1437     Если ( UWorld* MyWorld = GetWorld() )
1439       Если ( MyWorld->bIsDefaultLevel )
1441         Записывает в bResult значение true
1443       Иначе
1443         Если ( GameInstance )
1445           Объявляет — APlayerController* PlayerController = GameInstance->GetFirstLocalPlayerController();
1446           Если ( ( PlayerController ) && ( PlayerController->bCinematicMode ) )
1448             Записывает в bResult значение true
1452 Возвращает bResult
```

<a id="sym-1328344"></a>

## GetCanvasByName

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1456 · function

```
UCanvas * GetCanvasByName(FName CanvasName)
```

AST · строки 1456–1475

```
1459 Объявляет — static TMap<FName, UCanvas*> CanvasMap;
1460 Объявляет — UCanvas** FoundCanvas = CanvasMap.Find(CanvasName);
1461 Если (!FoundCanvas)
1463   Объявляет — UCanvas* CanvasObject = FindObject<UCanvas>(GetTransientPackage(),*CanvasName.ToString());
1464   Если ( !CanvasObject )
1466     Записывает в CanvasObject значение NewObject<UCanvas>(GetTransientPackage(), CanvasName)
1467     Вызывает CanvasObject->AddToRoot()
1470   Вызывает CanvasMap.Add(CanvasName, CanvasObject)
1471   Возвращает CanvasObject
1474 Возвращает *FoundCanvas
```

<a id="sym-1328345"></a>

## UGameViewportClient::GetViewStatusForScreenPercentage

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1477 · function

```
EViewStatusForScreenPercentage UGameViewportClient::GetViewStatusForScreenPercentage() const
```

AST · строки 1477–1495

```
1479 Если (EngineShowFlags.PathTracing)
1481   Возвращает EViewStatusForScreenPercentage::PathTracer
1483 Иначе
1483   Если (EngineShowFlags.StereoRendering)
1485     Возвращает EViewStatusForScreenPercentage::VR
1487   Иначе
1487     Если (World && World->GetFeatureLevel() == ERHIFeatureLevel::ES3_1)
1489       Возвращает EViewStatusForScreenPercentage::Mobile
1491     Иначе
1493       Возвращает EViewStatusForScreenPercentage::Desktop
```

<a id="sym-1328346"></a>

## UGameViewportClient::Draw

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 1497 · function

```
void UGameViewportClient::Draw(FViewport * InViewport,FCanvas * SceneCanvas)
```

AST · строки 1497–2273

```
1500 Вызывает check(SceneCanvas)
1501 Вызывает check(GEngine)
1503 Если (Viewport)
1505   Если (TSharedPtr<SViewport> ViewportWidget = Viewport->GetViewportWidget().Pin())
1507     Записывает в Window значение FSlateApplication::Get().FindWidgetWindow(ViewportWidget.ToSharedRef())
1511 Вызывает BeginDrawDelegate.Broadcast()
1513 Объявляет — const bool bStereoRendering = GEngine->IsStereoscopic3D(InViewport);
1514 Объявляет — FCanvas* DebugCanvas = InViewport->GetDebugCanvas();
1517 Объявляет — static FName CanvasObjectName("CanvasObject");
1518 Объявляет — UCanvas* CanvasObject = GetCanvasByName(CanvasObjectName);
1519 Записывает в CanvasObject->Canvas значение SceneCanvas
1522 Объявляет — FIntPoint DebugCanvasSize = InViewport->GetSizeXY();
1523 Если (bStereoRendering && GEngine->XRSystem.IsValid() && GEngine->XRSystem->GetHMDDevice())
1525   Записывает в DebugCanvasSize значение GEngine->XRSystem->GetHMDDevice()->GetIdealDebugCanvasRenderTargetSize()
1528 Объявляет — static FName DebugCanvasObjectName("DebugCanvasObject");
1529 Объявляет — UCanvas* DebugCanvasObject = GetCanvasByName(DebugCanvasObjectName);
1530 Вызывает DebugCanvasObject->Init(DebugCanvasSize.X, DebugCanvasSize.Y, NULL, DebugCanvas)
1532 Если (DebugCanvas)
1534   Вызывает DebugCanvas->SetScaledToRenderTarget(bStereoRendering)
1535   Вызывает DebugCanvas->SetStereoRendering(bStereoRendering)
1537 Если (SceneCanvas)
1539   Вызывает SceneCanvas->SetScaledToRenderTarget(bStereoRendering)
1540   Вызывает SceneCanvas->SetStereoRendering(bStereoRendering)
1543 Объявляет — UWorld* MyWorld = GetWorld();
1544 Если (MyWorld == nullptr)
1546   Завершает вызов без значения
1550 Объявляет — bool bRequireMultiView = false;
1551 Если (GEngine->IsStereoscopic3D())
1553   Объявляет — const UE::StereoRenderUtils::FStereoShaderAspects Aspects(MyWorld->Scene->GetShaderPlatform());
1554   Записывает в bRequireMultiView значение Aspects.IsMobileMultiViewEnabled()
1557 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( InViewport, MyWorld->Scene, EngineShowFlags) .SetRealtimeUpdate(true) .SetRequireMobileMultiView(bRequireMultiView));
1564 Записывает в ViewFamily.DebugDPIScale значение GetDPIScale()
1567 Если (GIsHighResScreenshot)
1569   Записывает в ViewFamily.FinalResolutionScale значение GetHighResScreenshotConfig().ResolutionMultiplier
1572 Ветка препроцессора — #if WITH_EDITOR
1573   Если (GIsEditor && ViewFamily.SupportsScreenPercentage())
1576     Записывает в ViewFamily.EngineShowFlags.ScreenPercentage значение true
1580 Объявляет — FSceneViewExtensionContext ViewExtensionContext(InViewport);
1581 Записывает в ViewExtensionContext.bStereoEnabled значение true
1582 Записывает в ViewFamily.ViewExtensions значение GEngine->ViewExtensions->GatherActiveExtensions(ViewExtensionContext)
1584 Перебор — for (auto ViewExt : ViewFamily.ViewExtensions)
1586   Вызывает ViewExt->SetupViewFamily(ViewFamily)
1589 Объявляет — uint32 StereoMobilePrimaryScalingMode = 0;
1590 Если (bStereoRendering)
1593   Если (GEngine->XRSystem.IsValid() && GEngine->XRSystem->GetHMDDevice())
1595     Вызывает GEngine->XRSystem->GetHMDDevice()->UpdateScreenSettings(Viewport)
1599   Объявляет — static const bool bEmulateStereo = FParse::Param(FCommandLine::Get(), TEXT("emulatestereo"));
1600   Записывает в EngineShowFlags.StereoRendering значение bEmulateStereo ? true : ViewFamily.EngineShowFlags.StereoRendering
1603   Если (World && World->GetFeatureLevel() == ERHIFeatureLevel::ES3_1)
1605     Объявляет — static const IConsoleVariable* StereoMobilePrimaryScalingModeCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("xr.MobilePrimaryScalingMode"));
1606     Если (StereoMobilePrimaryScalingModeCVar)
1608       Записывает в StereoMobilePrimaryScalingMode значение StereoMobilePrimaryScalingModeCVar->GetInt()
1609       Если (StereoMobilePrimaryScalingMode < 0 || StereoMobilePrimaryScalingMode > 2)
1611         Вызывает ensureMsgf(false, TEXT("Supported values for xr.MobilePrimaryScalingMode are 0-2, %d is unsupported. Using value 0 instead."), StereoMobilePrimaryScalingMode)
1612         Записывает в StereoMobilePrimaryScalingMode значение 0
1618 Объявляет — ESplitScreenType::Type SplitScreenConfig = GetCurrentSplitscreenConfiguration();
1619 Записывает в ViewFamily.ViewMode значение EViewModeIndex(ViewModeIndex)
1620 Вызывает EngineShowFlagOverride(ESFIM_Game, ViewFamily.ViewMode, ViewFamily.EngineShowFlags, false)
1622 Если (ViewFamily.EngineShowFlags.VisualizeBuffer && AllowDebugViewmodes())
1625   Объявляет — FName NewBufferVisualizationMode = NAME_None;
1626   Объявляет — static IConsoleVariable* ICVar = IConsoleManager::Get().FindConsoleVariable(FBufferVisualizationData::GetVisualizationTargetConsoleCommandName());
1627   Если (ICVar)
1629     Объявляет — static const FName OverviewName = "Overview";
1630     Объявляет — FString ModeNameString = ICVar->GetString();
1631     Объявляет — FName ModeName = *ModeNameString;
1632     Если (ModeNameString.IsEmpty() || ModeName == OverviewName || ModeName == NAME_None)
1634       Записывает в NewBufferVisualizationMode значение NAME_None
1636     Иначе
1638       Если (GetBufferVisualizationData().GetMaterial(ModeName) == nullptr)
1641         Вызывает UE_LOGF(LogConsoleResponse, Warning, "Buffer visualization mode '%ls' does not exist", *ModeNameString)
1642         Записывает в NewBufferVisualizationMode значение CurrentBufferVisualizationMode
1644         Вызывает ICVar->Set(*NewBufferVisualizationMode.GetPlainNameString(), ECVF_SetByCode)
1646       Иначе
1648         Записывает в NewBufferVisualizationMode значение ModeName
1653   Если (NewBufferVisualizationMode != CurrentBufferVisualizationMode)
1655     Записывает в CurrentBufferVisualizationMode значение NewBufferVisualizationMode
1660 Объявляет — bool bFinalScreenPercentageShowFlag;
1661 Объявляет — bool bUsesDynamicResolution = false;
1663 Вызывает checkf(ViewFamily.GetScreenPercentageInterface() == nullptr, TEXT("Some code has tried to set up an alien screen percentage driver, that could be wrong if not supported very well by the RHI."))
1668 Если (!bStereoRendering && ViewFamily.SupportsScreenPercentage())
1670   Объявляет — float CustomSecondaryScreenPercentage = CVarSecondaryScreenPercentage.GetValueOnGameThread();
1672   Если (CustomSecondaryScreenPercentage > 0.0)
1675     Записывает в ViewFamily.SecondaryViewFraction значение FMath::Min(CustomSecondaryScreenPercentage / 100.0f, 1.0f)
1677   Иначе
1680     Записывает в ViewFamily.SecondaryViewFraction значение GetDPIDerivedResolutionFraction()
1683   Вызывает check(ViewFamily.SecondaryViewFraction > 0.0f)
1686 Ветка препроцессора — #if WITH_DYNAMIC_RESOLUTION
1689   Объявляет — bool bDynamicResolutionScalingViaHMDRuntime = false;
1690   Объявляет — bool bAllResolutionScalingViaHMDRuntime = false;
1691   Выбор ветви — switch (StereoMobilePrimaryScalingMode)
1693     Ветка 0
1694       Записывает в bDynamicResolutionScalingViaHMDRuntime значение false
1695       Записывает в bAllResolutionScalingViaHMDRuntime значение false
1696       Выходит из ближайшего цикла или switch — break;
1697     Ветка 1
1698       Записывает в bDynamicResolutionScalingViaHMDRuntime значение true
1699       Записывает в bAllResolutionScalingViaHMDRuntime значение false
1700       Выходит из ближайшего цикла или switch — break;
1701     Ветка 2
1702       Записывает в bDynamicResolutionScalingViaHMDRuntime значение true
1703       Записывает в bAllResolutionScalingViaHMDRuntime значение true
1704       Выходит из ближайшего цикла или switch — break;
1705     Ветка default
1706       Вызывает checkNoEntry()
1707       Выходит из ближайшего цикла или switch — break;
1710   Если (ViewFamily.EngineShowFlags.ScreenPercentage || bDynamicResolutionScalingViaHMDRuntime)
1712     Объявляет — FDynamicResolutionStateInfos DynamicResolutionStateInfos;
1713     Вызывает GEngine->GetDynamicResolutionCurrentStateInfos(/* out */ DynamicResolutionStateInfos)
1717     Если (DynamicResolutionStateInfos.Status == EDynamicResolutionStatus::Enabled)
1719       Вызывает GEngine->GetDynamicResolutionState()->SetupMainViewFamily(ViewFamily)
1721       Записывает в bUsesDynamicResolution значение ViewFamily.GetScreenPercentageInterface() != nullptr
1723     Иначе
1723       Если (DynamicResolutionStateInfos.Status == EDynamicResolutionStatus::DebugForceEnabled)
1725         Записывает в ViewFamily.EngineShowFlags.ScreenPercentage значение true
1726         Вызывает ViewFamily.SetScreenPercentageInterface(new FLegacyScreenPercentageDriver( ViewFamily, DynamicResolutionStateInfos.ResolutionFractionApproximations[GDynamicPrimaryResolutionFraction], DynamicResolutionStateInfos.ResolutionFractionUpperBounds[GDynamicPrimaryResolutionFraction]))
1731         Записывает в bUsesDynamicResolution значение true
1735     Ветка препроцессора — #if CSV_PROFILER
1736       Если (DynamicResolutionStateInfos.ResolutionFractionApproximations[GDynamicPrimaryResolutionFraction] >= 0.0f)
1739         Вызывает CSV_CUSTOM_STAT_MINIMAL_GLOBAL(DynamicResolutionPercentage, DynamicResolutionStateInfos.ResolutionFractionApproximations[GDynamicPrimaryResolutionFraction] * 100.0f, ECsvCustomStatOp::Set)
1740         Вызывает CSV_CUSTOM_STAT_GLOBAL(DynamicResolutionPercentageMax, DynamicResolutionStateInfos.ResolutionFractionUpperBounds[GDynamicPrimaryResolutionFraction] * 100.0f, ECsvCustomStatOp::Set)
1742       Цикл — for (TLinkedList<DynamicRenderScaling::FBudget*>::TIterator BudgetIt(DynamicRenderScaling::FBudget::GetGlobalList()); BudgetIt; BudgetIt.Next())
1744         Объявляет — const DynamicRenderScaling::FBudget& Budget = **BudgetIt;
1745         Если (Budget == GDynamicPrimaryResolutionFraction)
1747           Переходит к следующей итерации — continue;
1750         Объявляет — float Value = DynamicResolutionStateInfos.ResolutionFractionApproximations[Budget] * 100.0f;
1751         Объявляет — const char* NameChar = Budget.GetAnsiName();
1753         Вызывает TRACE_CSV_PROFILER_INLINE_STAT(NameChar, CSV_CATEGORY_INDEX_GLOBAL)
1754         Вызывает FCsvProfiler::RecordCustomStat(NameChar, CSV_CATEGORY_INDEX_GLOBAL, Value, ECsvCustomStatOp::Set)
1759   Записывает в ViewFamily.EngineShowFlags.ScreenPercentage значение ViewFamily.EngineShowFlags.ScreenPercentage || bUsesDynamicResolution || bAllResolutionScalingViaHMDRuntime
1762 Записывает в bFinalScreenPercentageShowFlag значение ViewFamily.EngineShowFlags.ScreenPercentage
1765 Объявляет — TMap<ULocalPlayer*,FSceneView*> PlayerViewMap;
1766 Объявляет — TArray<FSceneView*> Views;
1767 Объявляет — bool bAnyPlayerCameraCut = false;
1769 Цикл — for (FLocalPlayerIterator Iterator(GEngine, MyWorld); Iterator; ++Iterator)
1771   Объявляет — ULocalPlayer* LocalPlayer = *Iterator;
1772   Если (LocalPlayer && LocalPlayer->GetViewportClient() == this)
1774     Объявляет — APlayerController* PlayerController = LocalPlayer->PlayerController;
1776     Объявляет — const int32 NumViews = bStereoRendering ? GEngine->StereoRenderingDevice->GetDesiredNumberOfViews(bStereoRendering) : (LocalPlayer->bEmulateSplitscreen ? 2 : 1);
1780     Вызывает checkf(!bStereoRendering || !LocalPlayer->bEmulateSplitscreen, TEXT("r.ScreenshotTest.EmulateSplitscreenMode is unsupported when using stereo rendering."))
1782     Цикл — for (int32 ViewIndex = 0; ViewIndex < NumViews; ++ViewIndex)
1785       Объявляет — FVector ViewLocation;
1786       Объявляет — FRotator ViewRotation;
1788       Объявляет — FSceneView* View = LocalPlayer->CalcSceneView(&ViewFamily, ViewLocation, ViewRotation, InViewport, nullptr, (bStereoRendering || LocalPlayer->bEmulateSplitscreen) ? ViewIndex : INDEX_NONE);
1790       Если (View)
1792         Вызывает Views.Add(View)
1794         Если (View->Family->EngineShowFlags.Wireframe)
1797           Записывает в View->DiffuseOverrideParameter значение FVector4f(0.f, 0.f, 0.f, 0.f)
1798           Записывает в View->SpecularOverrideParameter значение FVector4f(0.f, 0.f, 0.f, 0.f)
1800         Иначе
1800           Если (View->Family->EngineShowFlags.OverrideDiffuseAndSpecular)
1802             Записывает в View->DiffuseOverrideParameter значение FVector4f(GEngine->LightingOnlyBrightness.R, GEngine->LightingOnlyBrightness.G, GEngine->LightingOnlyBrightness.B, 0.0f)
1803             Записывает в View->SpecularOverrideParameter значение FVector4f(.1f, .1f, .1f, 0.0f)
1805           Иначе
1805             Если (View->Family->EngineShowFlags.LightingOnlyOverride)
1807               Записывает в View->DiffuseOverrideParameter значение FVector4f(GEngine->LightingOnlyBrightness.R, GEngine->LightingOnlyBrightness.G, GEngine->LightingOnlyBrightness.B, 0.0f)
1808               Записывает в View->SpecularOverrideParameter значение FVector4f(0.f, 0.f, 0.f, 0.f)
1810             Иначе
1810               Если (View->Family->EngineShowFlags.ReflectionOverride)
1812                 Записывает в View->DiffuseOverrideParameter значение FVector4f(0.f, 0.f, 0.f, 0.f)
1813                 Записывает в View->SpecularOverrideParameter значение FVector4f(1, 1, 1, 0.0f)
1814                 Записывает в View->NormalOverrideParameter значение FVector4f(0, 0, 1, 0.0f)
1815                 Записывает в View->RoughnessOverrideParameter значение FVector2f(0.0f, 0.0f)
1818         Если (!View->Family->EngineShowFlags.Diffuse)
1820           Записывает в View->DiffuseOverrideParameter значение FVector4f(0.f, 0.f, 0.f, 0.f)
1823         Если (!View->Family->EngineShowFlags.Specular)
1825           Записывает в View->SpecularOverrideParameter значение FVector4f(0.f, 0.f, 0.f, 0.f)
1828         Если (!ViewFamily.EngineShowFlags.MaterialNormal)
1830           Записывает в View->NormalOverrideParameter значение FVector4f(0.0f, 0.0f, 1.0f, 0.0f)
1833         Если (!ViewFamily.EngineShowFlags.MaterialAmbientOcclusion)
1835           Записывает в View->AmbientOcclusionOverrideParameter значение FVector2f(1.0f, 0.0f)
1838         Записывает в View->CurrentBufferVisualizationMode значение CurrentBufferVisualizationMode
1839         Записывает в View->CurrentNaniteVisualizationMode значение CurrentNaniteVisualizationMode
1840         Записывает в View->CurrentLumenVisualizationMode значение CurrentLumenVisualizationMode
1841         Записывает в View->CurrentMegaLightsVisualizationMode значение CurrentMegaLightsVisualizationMode
1842         Записывает в View->CurrentSubstrateVisualizationMode значение CurrentSubstrateVisualizationMode
1843         Записывает в View->CurrentGroomVisualizationMode значение CurrentGroomVisualizationMode
1844         Записывает в View->CurrentVirtualShadowMapVisualizationMode значение CurrentVirtualShadowMapVisualizationMode
1846         Записывает в View->CameraConstrainedViewRect значение View->UnscaledViewRect
1849         Если (ViewIndex == 0)
1852           Записывает в LocalPlayer->LastViewLocation значение ViewLocation
1854           Вызывает PlayerViewMap.Add(LocalPlayer, View)
1857           Если (AudioDevice && PlayerController != NULL)
1859             Объявляет — bool bUpdateListenerPosition = true;
1863             Если (GEngine)
1865               Объявляет — FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager();
1868               Если (AudioDeviceManager->GetNumMainAudioDeviceWorlds() > 1)
1870                 Объявляет — Audio::FDeviceId MainAudioDeviceID = GEngine->GetMainAudioDeviceID();
1871                 Если (AudioDevice->DeviceID == MainAudioDeviceID && !bHasAudioFocus)
1873                   Записывает в bUpdateListenerPosition значение false
1878             Если (bUpdateListenerPosition)
1880               Объявляет — FVector Location;
1881               Объявляет — FVector ProjFront;
1882               Объявляет — FVector ProjRight;
1883               Вызывает PlayerController->GetAudioListenerPosition(/*out*/ Location, /*out*/ ProjFront, /*out*/ ProjRight)
1885               Объявляет — FTransform ListenerTransform(FRotationMatrix::MakeFromXY(ProjFront, ProjRight));
1888               Если (GEngine->XRSystem.IsValid() && GEngine->StereoRenderingDevice.IsValid() && GEngine->StereoRenderingDevice->IsStereoEnabled())
1890                 Объявляет — const FVector Offset = GEngine->XRSystem->GetAudioListenerOffset();
1891                 Обновляет Location операцией += с ListenerTransform.TransformPositionNoScale(Offset)
1894               Вызывает ListenerTransform.SetTranslation(Location)
1895               Вызывает ListenerTransform.NormalizeRotation()
1897               Объявляет — uint32 ViewportIndex = PlayerViewMap.Num() - 1;
1898               Вызывает AudioDevice->SetListener(MyWorld, ViewportIndex, ListenerTransform, (View->bCameraCut ? 0.f : MyWorld->GetDeltaSeconds()))
1900               Объявляет — FVector OverrideAttenuation;
1901               Если (PlayerController->GetAudioListenerAttenuationOverridePosition(OverrideAttenuation))
1903                 Вызывает AudioDevice->SetListenerAttenuationOverride(ViewportIndex, OverrideAttenuation)
1905               Иначе
1907                 Вызывает AudioDevice->ClearListenerAttenuationOverride(ViewportIndex)
1913         Вызывает AddStreamingViewInfo(*World, *View)
1914         Записывает в World->LastRenderTime значение World->GetTimeSeconds()
1918     Если (PlayerController)
1920       Если (APlayerCameraManager* const CameraManager = PlayerController->PlayerCameraManager)
1922         Записывает в bAnyPlayerCameraCut значение bAnyPlayerCameraCut || CameraManager->bGameCameraCutThisFrame
1924         Записывает в CameraManager->bGameCameraCutThisFrame значение false
1930 Вызывает InViewport->SetCameraCut(bAnyPlayerCameraCut)
1932 Ветка препроцессора — #if CSV_PROFILER_STATS
1933   Вызывает UpdateCsvCameraStats(PlayerViewMap)
1936 Ветка препроцессора — #if OBJECT_TRACE_ENABLED
1937   Цикл — for (TMap<ULocalPlayer*, FSceneView*>::TConstIterator It(PlayerViewMap); It; ++It)
1939     Объявляет — ULocalPlayer* LocalPlayer = It.Key();
1940     Объявляет — FSceneView* SceneView = It.Value();
1941     Вызывает TRACE_VIEW(LocalPlayer, SceneView)
1945 Вызывает FinalizeViews(&ViewFamily, PlayerViewMap)
1948 Объявляет — uint32 MinX=InViewport->GetSizeXY().X, MinY=InViewport->GetSizeXY().Y, MaxX=0, MaxY=0;
1949 Объявляет — uint32 TotalArea = 0;
1951 Цикл — for( int32 ViewIndex = 0; ViewIndex < ViewFamily.Views.Num(); ++ViewIndex )
1953   Объявляет — const FSceneView* View = ViewFamily.Views[ViewIndex];
1955   Объявляет — FIntRect UpscaledViewRect = View->UnscaledViewRect;
1957   Записывает в MinX значение FMath::Min<uint32>(UpscaledViewRect.Min.X, MinX)
1958   Записывает в MinY значение FMath::Min<uint32>(UpscaledViewRect.Min.Y, MinY)
1959   Записывает в MaxX значение FMath::Max<uint32>(UpscaledViewRect.Max.X, MaxX)
1960   Записывает в MaxY значение FMath::Max<uint32>(UpscaledViewRect.Max.Y, MaxY)
1961   Обновляет TotalArea операцией += с UpscaledViewRect.Width() * UpscaledViewRect.Height()
1966 Объявляет — int32 BlackBorders = FMath::Clamp(CVarSetBlackBordersEnabled.GetValueOnGameThread(), 0, 10);
1968 Если (ViewFamily.Views.Num() == 1 && BlackBorders)
1970   Обновляет MinX операцией += с BlackBorders
1971   Обновляет MinY операцией += с BlackBorders
1972   Обновляет MaxX операцией -= с BlackBorders
1973   Обновляет MaxY операцией -= с BlackBorders
1974   Записывает в TotalArea значение (MaxX - MinX) * (MaxY - MinY)
1980 Объявляет — bool bBufferCleared = false;
1981 Объявляет — bool bStereoscopicPass = (ViewFamily.Views.Num() != 0 && IStereoRendering::IsStereoEyeView(*ViewFamily.Views[0]));
1982 Объявляет — bool bTransparentViewportClear = CVarTransparentViewportClear.GetValueOnAnyThread();
1983 Если (ViewFamily.Views.Num() == 0 || TotalArea != (MaxX-MinX)*(MaxY-MinY) || bDisableWorldRendering || bStereoscopicPass || bTransparentViewportClear)
1985   Если (bDisableWorldRendering || !bStereoscopicPass || bTransparentViewportClear)
1987     Вызывает SceneCanvas->Clear(FLinearColor::Transparent)
1990   Записывает в bBufferCleared значение true
1995 Если (ViewFamily.GetScreenPercentageInterface() == nullptr)
1997   Объявляет — float GlobalResolutionFraction = 1.0f;
1999   Если (ViewFamily.EngineShowFlags.ScreenPercentage && !bDisableWorldRendering && ViewFamily.Views.Num() > 0)
2002     Объявляет — FStaticResolutionFractionHeuristic StaticHeuristic;
2003     Вызывает StaticHeuristic.Settings.PullRunTimeRenderingSettings(GetViewStatusForScreenPercentage())
2004     Вызывает StaticHeuristic.PullViewFamilyRenderingSettings(ViewFamily)
2005     Записывает в StaticHeuristic.DPIScale значение GetDPIScale()
2007     Записывает в GlobalResolutionFraction значение StaticHeuristic.ResolveResolutionFraction()
2010   Вызывает ViewFamily.SetScreenPercentageInterface(new FLegacyScreenPercentageDriver( ViewFamily, GlobalResolutionFraction))
2014 Вызывает check(ViewFamily.GetScreenPercentageInterface() != nullptr)
2017 Если (bStereoRendering)
2019   Объявляет — bool bUsingRawOutput = false;
2020   Выбор ветви — switch (StereoMobilePrimaryScalingMode)
2022     Ветка 0
2023       Записывает в bUsingRawOutput значение false
2024       Выходит из ближайшего цикла или switch — break;
2025     Ветка 1
2026       Записывает в bUsingRawOutput значение !ViewFamily.SupportsScreenPercentage() && bUsesDynamicResolution
2027       Выходит из ближайшего цикла или switch — break;
2028     Ветка 2
2029       Записывает в bUsingRawOutput значение !ViewFamily.SupportsScreenPercentage() && ViewFamily.EngineShowFlags.ScreenPercentage
2030       Выходит из ближайшего цикла или switch — break;
2031     Ветка default
2032       Вызывает checkNoEntry()
2033       Выходит из ближайшего цикла или switch — break;
2036   Если (bUsingRawOutput)
2038     Перебор — for (FSceneView* View : Views)
2040       Объявляет — static bool bWarnOnce = true;
2042       Если (bWarnOnce && View->PrimaryScreenPercentageMethod == EPrimaryScreenPercentageMethod::TemporalUpscale)
2044         Вызывает UE_LOGF(LogViewport, Warning, "Temporal upscaling is unsupported when redirecting primary scaling to the HMD runtime. The HMD runtime's spatial scaling will be used instead.")
2045         Записывает в bWarnOnce значение false
2048       Записывает в View->PrimaryScreenPercentageMethod значение EPrimaryScreenPercentageMethod::RawOutput
2054 Записывает в ViewFamily.EngineShowFlags.ScreenPercentage значение bFinalScreenPercentageShowFlag
2058 Вызывает checkf(!(ViewFamily.EngineShowFlags.ScreenPercentage && !ViewFamily.SupportsScreenPercentage()), TEXT("Screen percentage is not supported, but show flag was incorectly set to true."))
2061 Записывает в ViewFamily.bIsHDR значение GetWindow().IsValid() ? GetWindow().Get()->GetIsHDR() : false
2063 Записывает в ViewFamily.bSplitScreenDebugAllowed значение true
2064 Записывает в ViewFamily.bIsMainViewFamily значение true
2067 Если (!bDisableWorldRendering && PlayerViewMap.Num() > 0 && FSlateApplication::Get().GetPlatformApplication()->IsAllowedToRender())
2071   Вызывает GetRendererModule().BeginRenderingViewFamily(SceneCanvas, &ViewFamily)
2073 Иначе
2075   Вызывает GetRendererModule().PerFrameCleanupIfSkipRenderer()
2079 Если (!bBufferCleared)
2081   Объявляет — const FLinearColor ClearColor = bTransparentViewportClear ? FLinearColor::Transparent : FLinearColor::Black;
2084   Если ( MinX > 0 )
2086     Вызывает SceneCanvas->DrawTile(0,0,MinX,InViewport->GetSizeXY().Y,0.0f,0.0f,1.0f,1.f,ClearColor,NULL,false)
2089   Если ( MaxX < (uint32)InViewport->GetSizeXY().X )
2091     Вызывает SceneCanvas->DrawTile(MaxX,0,InViewport->GetSizeXY().X,InViewport->GetSizeXY().Y,0.0f,0.0f,1.0f,1.f,ClearColor,NULL,false)
2094   Если ( MinY > 0 )
2096     Вызывает SceneCanvas->DrawTile(MinX,0,MaxX,MinY,0.0f,0.0f,1.0f,1.f,ClearColor,NULL,false)
2099   Если ( MaxY < (uint32)InViewport->GetSizeXY().Y )
2101     Вызывает SceneCanvas->DrawTile(MinX,MaxY,MaxX,InViewport->GetSizeXY().Y,0.0f,0.0f,1.0f,1.f,ClearColor,NULL,false)
2106 Объявляет — constexpr const UWorld::ELineBatcherType LineBatchersToFlush[] = { UWorld::ELineBatcherType::World, UWorld::ELineBatcherType::Foreground };
2107 Вызывает MyWorld->FlushLineBatchers(LineBatchersToFlush)
2110 Если (MyWorld->FXSystem)
2112   Вызывает MyWorld->FXSystem->DrawDebug(SceneCanvas)
2115 Ветка препроцессора — #if WITH_STATE_STREAM
2116   Если (IStateStreamManager* Manager = MyWorld->GetStateStreamManager())
2118     Объявляет — class FStateStreamDebugRenderer : public IStateStreamDebugRenderer { public: FStateStreamDebugRenderer(FViewport* V, UCanvas* C) : Viewport(V), Canvas(C) {} virtual void DrawText(const FStringView& Text, const FColor& Color) override { Canvas->SetDrawColor(Color); Canvas->DrawText(GEngine->GetSmallFont(), Text, 100, Y); Y += 20; } virtual void DrawText(uint32 InX, uint32 InY, const FStringView& Text, const FColor& Color) override { Canvas->SetDrawColor(Color); Canvas->DrawText(GEngine->GetSmallFont(), Text, InX, InY); } uint32 Y = 200; FViewport* Viewport; UCanvas* Canvas; } StateStreamDebugRenderer(InViewport, DebugCanvasObject);
2140     Вызывает Manager->Game_DebugRender(StateStreamDebugRenderer, 0)
2145 Если (FSlateApplication::Get().GetPlatformApplication()->IsAllowedToRender())
2147   Вызывает SCOPE_CYCLE_COUNTER(STAT_UIDrawingTime)
2148   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(UI)
2151   Объявляет — bool bDisplayedSubtitles = false;
2152   Цикл — for( FConstPlayerControllerIterator Iterator = MyWorld->GetPlayerControllerIterator(); Iterator; ++Iterator )
2154     Объявляет — APlayerController* PlayerController = Iterator->Get();
2155     Если (PlayerController)
2157       Объявляет — ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(PlayerController->Player);
2158       Если ( LocalPlayer )
2160         Объявляет — FSceneView* View = PlayerViewMap.FindRef(LocalPlayer);
2161         Если (View != NULL)
2164           Объявляет — FVector CanvasOrigin(FMath::TruncToFloat((float)View->UnscaledViewRect.Min.X), FMath::TruncToFloat((float)View->UnscaledViewRect.Min.Y), 0.f);
2166           Вызывает CanvasObject->Init(View->UnscaledViewRect.Width(), View->UnscaledViewRect.Height(), View, SceneCanvas)
2169           Вызывает check(SceneCanvas)
2170           Вызывает SceneCanvas->PushAbsoluteTransform(FTranslationMatrix(CanvasOrigin))
2171           Вызывает CanvasObject->ApplySafeZoneTransform()
2174           Если ( PlayerController->MyHUD )
2176             Вызывает SCOPE_CYCLE_COUNTER(STAT_HudTime)
2178             Записывает в DebugCanvasObject->SceneView значение View
2179             Вызывает PlayerController->MyHUD->SetCanvas(CanvasObject, DebugCanvasObject)
2181             Вызывает PlayerController->MyHUD->PostRender()
2185             Записывает в CanvasObject->Canvas значение SceneCanvas
2186             Записывает в DebugCanvasObject->Canvas значение DebugCanvas
2189             Если (IsValid(PlayerController))
2191               Вызывает PlayerController->MyHUD->SetCanvas(NULL, NULL)
2195           Если (DebugCanvas != nullptr)
2197             Вызывает DebugCanvas->PushAbsoluteTransform(FTranslationMatrix(CanvasOrigin))
2198             Вызывает UDebugDrawService::Draw(ViewFamily.EngineShowFlags, InViewport, View, DebugCanvas, DebugCanvasObject, PlayerController)
2199             Вызывает DebugCanvas->PopTransform()
2202           Вызывает CanvasObject->PopSafeZoneTransform()
2203           Вызывает SceneCanvas->PopTransform()
2206           Если (!bDisplayedSubtitles)
2208             Объявляет — FVector2D MinPos(0.f, 0.f);
2209             Объявляет — FVector2D MaxPos(1.f, 1.f);
2210             Вызывает GetSubtitleRegion(MinPos, MaxPos)
2212             Объявляет — const uint32 SizeX = SceneCanvas->GetRenderTarget()->GetSizeXY().X;
2213             Объявляет — const uint32 SizeY = SceneCanvas->GetRenderTarget()->GetSizeXY().Y;
2214             Объявляет — FIntRect SubtitleRegion(FMath::TruncToInt(SizeX * MinPos.X), FMath::TruncToInt(SizeY * MinPos.Y), FMath::TruncToInt(SizeX * MaxPos.X), FMath::TruncToInt(SizeY * MaxPos.Y));
2215             Вызывает FSubtitleManager::GetSubtitleManager()->DisplaySubtitles( SceneCanvas, SubtitleRegion, MyWorld->GetAudioTimeSeconds() )
2216             Записывает в bDisplayedSubtitles значение true
2224   Вызывает SceneCanvas->Flush_GameThread()
2226   Вызывает DrawnDelegate.Broadcast()
2229   Вызывает PostRender(DebugCanvasObject)
2234 Объявляет — FVector PlayerCameraLocation = FVector::ZeroVector;
2235 Объявляет — FRotator PlayerCameraRotation = FRotator::ZeroRotator;
2237 Цикл — for( FConstPlayerControllerIterator Iterator = MyWorld->GetPlayerControllerIterator(); Iterator; ++Iterator )
2239   Если (APlayerController* PC = Iterator->Get())
2241     Вызывает PC->GetPlayerViewPoint(PlayerCameraLocation, PlayerCameraRotation)
2246 Если (DebugCanvas)
2250   Вызывает DebugCanvasObject->Init(DebugCanvasSize.X, DebugCanvasSize.Y, NULL, DebugCanvas)
2252   Вызывает DrawStatsHUD( MyWorld, InViewport, DebugCanvas, DebugCanvasObject, DebugProperties, PlayerCameraLocation, PlayerCameraRotation )
2254   Если (GEngine->IsStereoscopic3D(InViewport))
2256     Ветка препроцессора — #if 0 //!UE_BUILD_SHIPPING
2258       Если (GEngine->XRSystem.IsValid())
2260         Вызывает GEngine->XRSystem->DrawDebug(DebugCanvasObject)
2266   Если (ViewportConsole)
2268     Вызывает ViewportConsole->PostRender_Console(DebugCanvasObject)
2272 Вызывает EndDrawDelegate.Broadcast()
```

<a id="sym-1328347"></a>

## UGameViewportClient::Draw::FStateStreamDebugRenderer::FStateStreamDebugRenderer

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2121 · function

```
UGameViewportClient::Draw::FStateStreamDebugRenderer::FStateStreamDebugRenderer(FViewport * V,UCanvas * C)
```

AST · строки 2121–2121

```
2121 Инициализирует — : Viewport(V), Canvas(C)
2121 Пустое тело функции.
```

<a id="sym-1328348"></a>

## UGameViewportClient::Draw::FStateStreamDebugRenderer::DrawText

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2123 · function

```
void UGameViewportClient::Draw::FStateStreamDebugRenderer::DrawText(const FStringView & Text,const FColor & Color)
```

AST · строки 2123–2128

```
2125 Вызывает Canvas->SetDrawColor(Color)
2126 Вызывает Canvas->DrawText(GEngine->GetSmallFont(), Text, 100, Y)
2127 Обновляет Y операцией += с 20
```

<a id="sym-1328349"></a>

## UGameViewportClient::Draw::FStateStreamDebugRenderer::DrawText

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2130 · function

```
void UGameViewportClient::Draw::FStateStreamDebugRenderer::DrawText(uint32 InX,uint32 InY,const FStringView & Text,const FColor & Color)
```

AST · строки 2130–2134

```
2132 Вызывает Canvas->SetDrawColor(Color)
2133 Вызывает Canvas->DrawText(GEngine->GetSmallFont(), Text, InX, InY)
```

<a id="sym-1328350"></a>

## ProcessScreenshotData

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2276 · function

```
bool ProcessScreenshotData(TArray<FColorType> & Bitmap,FIntVector Size,TChannelType OpaqueAlphaValue,bool bHdrEnabled,bool bIsUI,const TCHAR * ToExtension)
```

AST · строки 2276–2367

```
2278 Объявляет — bool bIsScreenshotSaved = false;
2280 Объявляет — FString ScreenShotName = FScreenshotRequest::GetFilename();
2281 Если (GIsDumpingMovie && ScreenShotName.IsEmpty())
2284   Объявляет — const bool bShowUI = false;
2285   Объявляет — const bool bAddFilenameSuffix = true;
2286   Вызывает FScreenshotRequest::RequestScreenshot(FString(), bShowUI, bAddFilenameSuffix, bHdrEnabled)
2287   Записывает в ScreenShotName значение FScreenshotRequest::GetFilename()
2294 Если (GIsHighResScreenshot && !bIsUI)
2296   Вызывает GetHighResScreenshotConfig().MergeMaskIntoAlpha(Bitmap, FIntRect(0, 0, 0, 0))
2298 Иначе
2302   Перебор — for (auto& Color : Bitmap)
2304     Записывает в Color.A значение OpaqueAlphaValue
2308 Объявляет — FIntRect SourceRect(0, 0, GScreenshotResolutionX, GScreenshotResolutionY);
2309 Если (GIsHighResScreenshot)
2311   Записывает в SourceRect значение GetHighResScreenshotConfig().CaptureRegion
2315 Если (!SourceRect.IsEmpty())
2317   Объявляет — const int32 OldWidth = Size.X;
2318   Объявляет — const int32 OldHeight = Size.Y;
2321   Объявляет — int CaptureMinX = FMath::Clamp(SourceRect.Min.X, 0, OldWidth);
2322   Объявляет — int CaptureMinY = FMath::Clamp(SourceRect.Min.Y, 0, OldHeight);
2324   Объявляет — int CaptureMaxX = FMath::Clamp(SourceRect.Max.X, 0, OldWidth);
2325   Объявляет — int CaptureMaxY = FMath::Clamp(SourceRect.Max.Y, 0, OldHeight);
2327   Объявляет — int32 NewWidth = CaptureMaxX - CaptureMinX;
2328   Объявляет — int32 NewHeight = CaptureMaxY - CaptureMinY;
2330   Если (NewWidth > 0 && NewHeight > 0 && ((NewWidth != OldWidth) || (NewHeight != OldHeight)))
2332     Объявляет — FColorType* const Data = Bitmap.GetData();
2334     Цикл — for (int32 Row = 0; Row < NewHeight; Row++)
2336       Вызывает FMemory::Memmove(Data + Row * NewWidth, Data + (Row + CaptureMinY) * OldWidth + CaptureMinX, NewWidth * sizeof(*Data))
2339     Вызывает Bitmap.RemoveAt(NewWidth * NewHeight, OldWidth * OldHeight - NewWidth * NewHeight, EAllowShrinking::No)
2340     Записывает в Size значение FIntVector(NewWidth, NewHeight, 0)
2344 Если (FPaths::GetExtension(ScreenShotName).IsEmpty())
2346   Обновляет ScreenShotName операцией += с ToExtension
2349 Объявляет — bool bSuppressWritingToFile = false;
2350 Ветка препроцессора — #if UE_SCREENSHOT_TRACE_ENABLED
2351   Если (SHOULD_TRACE_SCREENSHOT())
2353     Записывает в bSuppressWritingToFile значение FTraceScreenshot::ShouldSuppressWritingToFile()
2354     Вызывает FTraceScreenshot::TraceScreenshot(Size.X, Size.Y, Bitmap, ScreenShotName)
2359 Если (!bSuppressWritingToFile)
2361   Объявляет — FImageView Image((const FColorType*)Bitmap.GetData(), Size.X, Size.Y);
2362   Записывает в bIsScreenshotSaved значение FImageUtils::SaveImageByExtension(*ScreenShotName, Image)
2366 Возвращает bIsScreenshotSaved
```

<a id="sym-1328351"></a>

## UGameViewportClient::ProcessScreenShots

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2369 · function

```
bool UGameViewportClient::ProcessScreenShots(FViewport * InViewport)
```

AST · строки 2369–2590

```
2371 Объявляет — bool bIsScreenshotSaved = false;
2373 Если (GIsDumpingMovie || FScreenshotRequest::IsScreenshotRequested() || GIsHighResScreenshot)
2375   Объявляет — TArray<FColor> Bitmap;
2376   Объявляет — TArray<FLinearColor> BitmapHDR;
2378   Объявляет — bool bShowUI = false;
2379   Объявляет — TSharedPtr<SWindow> WindowPtr = GetWindow();
2380   Если (!GIsDumpingMovie && (FScreenshotRequest::ShouldShowUI() && WindowPtr.IsValid()))
2382     Записывает в bShowUI значение true
2385   Объявляет — bool bScreenshotSuccessful = false;
2386   Объявляет — bool bIsUI = false;
2387   Объявляет — FIntVector Size(InViewport->GetRenderTargetTextureSizeXY().X, InViewport->GetRenderTargetTextureSizeXY().Y, 0);
2389   Объявляет — EDisplayOutputFormat ViewportOutputFormat = InViewport->GetDisplayOutputFormat();
2390   Объявляет — bool bHdrEnabled = InViewport->GetSceneHDREnabled();
2392   Если ( bShowUI && FSlateApplication::IsInitialized() )
2394     Вызывает ensureMsgf(FScreenshotRequest::GetViewRect().IsEmpty(), TEXT("Specifying a screenshot view rect is not supported for slate widget screenshots (bShowUI=true). Using the full window size."))
2396     Объявляет — TSharedRef<SWidget> WindowRef = WindowPtr.ToSharedRef();
2397     Если (FScreenshotRequest::ShouldRestrictToGameViewport())
2399       Объявляет — TSharedPtr<SViewport> GameViewportWidgetPtr = GetGameViewportWidget();
2400       Если (GameViewportWidgetPtr.IsValid())
2402         Записывает в WindowRef значение GameViewportWidgetPtr.ToSharedRef()
2406     Если (bHdrEnabled)
2408       Записывает в bScreenshotSuccessful значение FSlateApplication::Get().TakeHDRScreenshot(WindowRef, BitmapHDR, Size)
2409       Вызывает ConvertPixelDataToSCRGB(BitmapHDR, ViewportOutputFormat)
2411     Иначе
2413       Записывает в bScreenshotSuccessful значение FSlateApplication::Get().TakeScreenshot(WindowRef, Bitmap, Size)
2415     Записывает в GScreenshotResolutionX значение Size.X
2416     Записывает в GScreenshotResolutionY значение Size.Y
2417     Записывает в bIsUI значение true
2419   Иначе
2422     Объявляет — FIntRect ViewRect = FScreenshotRequest::GetViewRect();
2423     Если (ViewRect.IsEmpty())
2426       Записывает в ViewRect значение FIntRect(0, 0, Size.X, Size.Y)
2428     Иначе
2428       Если (!FIntRect(0, 0, Size.X, Size.Y).Contains(ViewRect))
2430         Вызывает ensureMsgf(false, TEXT("Requested a screenshot with view rect %s, which does not fit within the viewport size of %dx%d. Using the full viewport size."), *ViewRect.ToString(), Size.X, Size.Y)
2431         Записывает в ViewRect значение FIntRect(0, 0, Size.X, Size.Y)
2433       Иначе
2436         Записывает в Size.X значение ViewRect.Width()
2437         Записывает в Size.Y значение ViewRect.Height()
2440     Вызывает check(FIntPoint(Size.X, Size.Y) == ViewRect.Size())
2443     Если (bHdrEnabled)
2445       Записывает в bScreenshotSuccessful значение GetViewportScreenShotHDR(InViewport, BitmapHDR, ViewRect)
2446       Вызывает ConvertPixelDataToSCRGB(BitmapHDR, ViewportOutputFormat)
2448     Иначе
2448       Если (InViewport->GetShaderResourceTexture() && InViewport->GetShaderResourceTexture()->GetDesc().Dimension == ETextureDimension::Texture2DArray)
2451         Объявляет — FReadSurfaceDataFlags ReadSurfaceFlags = FReadSurfaceDataFlags();
2452         Объявляет — const int32 ScreenshotTextureArrayMode = CVarScreenshotTextureArrayMode.GetValueOnAnyThread();
2453         Объявляет — const int32 ArraySize = InViewport->GetShaderResourceTexture()->GetDesc().ArraySize;
2455         Вызывает ensureAlwaysMsgf(ScreenshotTextureArrayMode >= 0 && ScreenshotTextureArrayMode < 3, TEXT("r.Screenshot.TextureArrayMode %d is not a valid mode. Defaulting to mode 0."), ScreenshotTextureArrayMode)
2458         Если (ScreenshotTextureArrayMode == 1 || ScreenshotTextureArrayMode == 2)
2460           Объявляет — TArray<TArray<FColor>> BitmapArray;
2461           Вызывает BitmapArray.SetNum(ArraySize)
2463           Цикл — for (int CurrentArrayIndex = 0; CurrentArrayIndex < ArraySize; CurrentArrayIndex++)
2465             Вызывает ReadSurfaceFlags.SetArrayIndex(CurrentArrayIndex)
2466             Записывает в bScreenshotSuccessful значение GetViewportScreenShot(InViewport, BitmapArray[CurrentArrayIndex], ViewRect, ReadSurfaceFlags)
2468             Если (!bScreenshotSuccessful)
2470               Выходит из ближайшего цикла или switch — break;
2474           Если (bScreenshotSuccessful)
2476             Объявляет — const int32 NumPixelsPerSlice = Size.X * Size.Y;
2477             Объявляет — const int32 NumPixelsTotal = NumPixelsPerSlice * ArraySize;
2479             Вызывает Bitmap.Reset()
2480             Вызывает Bitmap.SetNumUninitialized(NumPixelsTotal)
2483             Если (ScreenshotTextureArrayMode == 1)
2485               Цикл — for (int CurrentPixel = 0; CurrentPixel < NumPixelsTotal; CurrentPixel++)
2488                 Объявляет — const int32 CurrentRow = CurrentPixel / (ArraySize * Size.X);
2489                 Объявляет — const int32 CurrentColumn = CurrentPixel % Size.X;
2491                 Объявляет — const int32 ArrayIndex = (CurrentPixel / Size.X) % ArraySize;
2492                 Объявляет — const int32 PixelIndex = CurrentColumn + CurrentRow * Size.X;
2493                 Записывает в Bitmap[CurrentPixel] значение BitmapArray[ArrayIndex][PixelIndex]
2496               Обновляет Size.X операцией *= с ArraySize
2497               Записывает в GScreenshotResolutionX значение Size.X
2501             Иначе
2503               Цикл — for (int CurrentPixel = 0; CurrentPixel < NumPixelsTotal; CurrentPixel++)
2506                 Объявляет — const int32 ArrayIndex = CurrentPixel / NumPixelsPerSlice;
2507                 Объявляет — const int32 PixelIndex = CurrentPixel % NumPixelsPerSlice;
2508                 Записывает в Bitmap[CurrentPixel] значение BitmapArray[ArrayIndex][PixelIndex]
2511               Обновляет Size.Y операцией *= с ArraySize
2512               Записывает в GScreenshotResolutionY значение Size.Y
2518         Иначе
2520           Объявляет — int32 ArrayIndex = CVarScreenshotTextureArrayIndex.GetValueOnAnyThread();
2521           Объявляет — const int32 ClampedArrayIndex = FMath::Clamp(ArrayIndex, 0, ArraySize - 1);
2523           Если (ArrayIndex != ClampedArrayIndex)
2525             Вызывает ensureAlwaysMsgf(false, TEXT("r.Screenshot.TextureArrayIndex %d is out of range for the current viewport, which has %d texture array slices. Defaulting to slice %d."), ArrayIndex, ArraySize, ClampedArrayIndex)
2526             Записывает в ArrayIndex значение ClampedArrayIndex
2529           Вызывает ReadSurfaceFlags.SetArrayIndex(ArrayIndex)
2530           Записывает в bScreenshotSuccessful значение GetViewportScreenShot(InViewport, Bitmap, ViewRect, ReadSurfaceFlags)
2533       Иначе
2535         Записывает в bScreenshotSuccessful значение GetViewportScreenShot(InViewport, Bitmap, ViewRect)
2539   Если (bScreenshotSuccessful)
2541     Если (Bitmap.Num() > 0)
2543       Если (ScreenshotCapturedDelegate.IsBound() && CVarScreenshotDelegate.GetValueOnGameThread())
2546         Перебор — for (FColor& Color : Bitmap)
2548           Записывает в Color.A значение 255
2552         Вызывает ScreenshotCapturedDelegate.Broadcast(Size.X, Size.Y, Bitmap)
2554       Иначе
2556         Записывает в bIsScreenshotSaved значение ProcessScreenshotData(Bitmap, Size, 255, bHdrEnabled, bIsUI, TEXT(".png"))
2559     Иначе
2561       Если (HDRScreenshotCapturedDelegate.IsBound() && CVarScreenshotDelegate.GetValueOnGameThread())
2564         Перебор — for (FLinearColor& LinearColor : BitmapHDR)
2566           Записывает в LinearColor.A значение 1.0f
2570         Вызывает HDRScreenshotCapturedDelegate.Broadcast(Size.X, Size.Y, BitmapHDR)
2572       Иначе
2574         Записывает в bIsScreenshotSaved значение ProcessScreenshotData(BitmapHDR, Size, 1.0f, bHdrEnabled, bIsUI, TEXT(".exr"))
2579   Вызывает FScreenshotRequest::Reset()
2580   Ветка препроцессора — #if UE_SCREENSHOT_TRACE_ENABLED
2581     Вызывает FTraceScreenshot::Reset()
2583   Вызывает FScreenshotRequest::OnScreenshotRequestProcessed().Broadcast()
2586   Записывает в GAreScreenMessagesEnabled значение GScreenMessagesRestoreState
2589 Возвращает bIsScreenshotSaved
```

<a id="sym-1328352"></a>

## UGameViewportClient::Precache

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2592 · function

```
void UGameViewportClient::Precache()
```

AST · строки 2592–2616

```
2594 Если (!GIsEditor)
2597   Если (AudioDevice)
2599     Вызывает UE_LOGF(LogPlayerManagement, Log, "Precaching sounds...")
2600     Цикл — for(TObjectIterator<USoundWave> It;It;++It)
2602       Объявляет — USoundWave* SoundWave = *It;
2603       Вызывает AudioDevice->Precache( SoundWave, false, false, false )
2605     Вызывает UE_LOGF(LogPlayerManagement, Log, "Precaching sounds completed...")
2610 Объявляет — static bool bIsFirstCallOfFunction = true;
2611 Если ( bIsFirstCallOfFunction )
2613   Вызывает UE_LOGF(LogPlayerManagement, Log, "%5.2f seconds passed since startup.",FPlatformTime::Seconds()-GStartTime)
2614   Записывает в bIsFirstCallOfFunction значение false
```

<a id="sym-1328353"></a>

## UGameViewportClient::QueryShowFocus

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2618 · function

```
TOptional<bool> UGameViewportClient::QueryShowFocus(const EFocusCause InFocusCause) const
```

AST · строки 2618–2630

```
2620 Объявляет — const UUserInterfaceSettings* UISettings = GetDefault<UUserInterfaceSettings>(UUserInterfaceSettings::StaticClass());
2622 Если ( UISettings->RenderFocusRule == ERenderFocusRule::Never || (UISettings->RenderFocusRule == ERenderFocusRule::NonPointer && InFocusCause == EFocusCause::Mouse) || (UISettings->RenderFocusRule == ERenderFocusRule::NavigationOnly && InFocusCause != EFocusCause::Navigation))
2626   Возвращает false
2629 Возвращает true
```

<a id="sym-1328354"></a>

## UGameViewportClient::LostFocus

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2632 · function

```
void UGameViewportClient::LostFocus(FViewport * InViewport)
```

AST · строки 2632–2655

```
2636 Объявляет — UWorld* const ViewportWorld = GetWorld();
2637 Объявляет — const bool bShouldFlush = GetDefault<UInputSettings>()->bShouldFlushPressedKeysOnViewportFocusLost;
2639 Если (ViewportWorld && !ViewportWorld->bIsTearingDown)
2641   Цикл — for (FConstPlayerControllerIterator Iterator = ViewportWorld->GetPlayerControllerIterator(); Iterator; ++Iterator)
2643     Объявляет — APlayerController* const PlayerController = Iterator->Get();
2644     Если (PlayerController && (bShouldFlush || PlayerController->ShouldFlushKeysWhenViewportFocusChanges()))
2646       Вызывает PlayerController->FlushPressedKeys()
2651 Если (GEngine && GEngine->GetAudioDeviceManager())
2653   Записывает в bHasAudioFocus значение false
```

<a id="sym-1328355"></a>

## UGameViewportClient::ReceivedFocus

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2657 · function

```
void UGameViewportClient::ReceivedFocus(FViewport * InViewport)
```

AST · строки 2657–2669

```
2659 Если (FPlatformMisc::DesktopTouchScreen() && GetUseMouseForTouch() && GetGameViewport() && !GetGameViewport()->GetPlayInEditorIsSimulate())
2661   Вызывает FSlateApplication::Get().SetGameIsFakingTouchEvents(true)
2664 Если (GEngine && GEngine->GetAudioDeviceManager())
2666   Вызывает GEngine->GetAudioDeviceManager()->SetActiveDevice(AudioDevice.GetDeviceID())
2667   Записывает в bHasAudioFocus значение true
```

<a id="sym-1328356"></a>

## UGameViewportClient::Activated

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2671 · function

```
void UGameViewportClient::Activated(FViewport * InViewport,const FWindowActivateEvent & InActivateEvent)
```

Передаёт управление ReceivedFocus с аргументами InViewport. Сам вызов записан как отдельная инструкция.

AST · строки 2671–2674

```
2673 Вызывает ReceivedFocus(InViewport)
```

<a id="sym-1328357"></a>

## UGameViewportClient::Deactivated

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2676 · function

```
void UGameViewportClient::Deactivated(FViewport * InViewport,const FWindowActivateEvent & InActivateEvent)
```

Передаёт управление LostFocus с аргументами InViewport. Сам вызов записан как отдельная инструкция.

AST · строки 2676–2679

```
2678 Вызывает LostFocus(InViewport)
```

<a id="sym-1328358"></a>

## UGameViewportClient::IsInPermanentCapture

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2681 · function

```
bool UGameViewportClient::IsInPermanentCapture()
```

AST · строки 2681–2689

```
2683 Объявляет — bool bIsInPermanentCapture = FViewportClient::IsInPermanentCapture();
2684 Если (ViewportConsole)
2686   Записывает в bIsInPermanentCapture значение !ViewportConsole->ConsoleActive() && bIsInPermanentCapture
2688 Возвращает bIsInPermanentCapture
```

<a id="sym-1328359"></a>

## UGameViewportClient::WindowCloseRequested

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2691 · function

```
bool UGameViewportClient::WindowCloseRequested()
```

AST · строки 2691–2694

```
2693 Возвращает !WindowCloseRequestedDelegate.IsBound() || WindowCloseRequestedDelegate.Execute()
```

<a id="sym-1328360"></a>

## UGameViewportClient::CloseRequested

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2696 · function

```
void UGameViewportClient::CloseRequested(FViewport * InViewport)
```

AST · строки 2696–2715

```
2698 Вызывает check(InViewport == Viewport)
2701 Вызывает CloseRequestedDelegate.Broadcast(InViewport)
2704 Если (InViewport)
2706   Вызывает RemoveAssociation(*InViewport)
2710 Если (HighResScreenshotDialog.IsValid())
2712   Вызывает HighResScreenshotDialog.Pin()->RequestDestroyWindow()
2713   Записывает в HighResScreenshotDialog значение NULL
```

<a id="sym-1328361"></a>

## UGameViewportClient::IsOrtho

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2717 · function

```
bool UGameViewportClient::IsOrtho() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2717–2720

```
2719 Возвращает false
```

<a id="sym-1328362"></a>

## UGameViewportClient::PostRender

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2722 · function

```
void UGameViewportClient::PostRender(UCanvas * Canvas)
```

AST · строки 2722–2729

```
2724 Ветка препроцессора — #if WITH_EDITOR
2725   Вызывает DrawTitleSafeArea(Canvas)
2728 Вызывает DrawTransition(Canvas)
```

<a id="sym-1328363"></a>

## UGameViewportClient::PeekTravelFailureMessages

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2731 · function

```
void UGameViewportClient::PeekTravelFailureMessages(UWorld * InWorld,ETravelFailure::Type FailureType,const FString & ErrorString)
```

AST · строки 2731–2734

```
2733 Вызывает UE_LOGF(LogNet, Warning, "Travel Failure: [%ls]: %ls", ETravelFailure::ToString(FailureType), *ErrorString)
```

<a id="sym-1328364"></a>

## UGameViewportClient::PeekNetworkFailureMessages

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2736 · function

```
void UGameViewportClient::PeekNetworkFailureMessages(UWorld * InWorld,UNetDriver * NetDriver,ENetworkFailure::Type FailureType,const FString & ErrorString)
```

AST · строки 2736–2744

```
2738 Объявляет — static double LastTimePrinted = 0.0f;
2739 Если (FPlatformTime::Seconds() - LastTimePrinted > GEngine->NetErrorLogInterval)
2741   Вызывает UE_LOGF(LogNet, Warning, "Network Failure: %ls[%ls]: %ls", NetDriver ? *NetDriver->NetDriverName.ToString() : TEXT("NULL"), ENetworkFailure::ToString(FailureType), *ErrorString)
2742   Записывает в LastTimePrinted значение FPlatformTime::Seconds()
```

<a id="sym-1328365"></a>

## UGameViewportClient::SSSwapControllers

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2746 · function

```
void UGameViewportClient::SSSwapControllers()
```

AST · строки 2746–2764

```
2748 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2749   Объявляет — UEngine* const Engine = GetOuterUEngine();
2751   Объявляет — int32 const NumPlayers = Engine ? Engine->GetNumGamePlayers(this) : 0;
2752   Если (NumPlayers > 1)
2754     Объявляет — ULocalPlayer* const LP = Engine ? Engine->GetFirstGamePlayer(this) : nullptr;
2755     Объявляет — const int32 TmpControllerID = LP ? LP->GetControllerId() : 0;
2757     Цикл — for (int32 Idx = 0; Idx<NumPlayers-1; ++Idx)
2759       Вызывает Engine->GetGamePlayer(this, Idx)->SetControllerId(Engine->GetGamePlayer(this, Idx + 1)->GetControllerId())
2761     Вызывает Engine->GetGamePlayer(this, NumPlayers-1)->SetControllerId(TmpControllerID)
```

<a id="sym-1328366"></a>

## UGameViewportClient::ShowTitleSafeArea

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2766 · function

```
void UGameViewportClient::ShowTitleSafeArea()
```

AST · строки 2766–2781

```
2768 Объявляет — static IConsoleVariable* DebugSafeZoneModeCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.DebugSafeZone.Mode"));
2769 Если (DebugSafeZoneModeCvar)
2771   Объявляет — const int32 DebugSafeZoneMode = DebugSafeZoneModeCvar->GetInt();
2772   Если (DebugSafeZoneMode != 1)
2774     Вызывает DebugSafeZoneModeCvar->Set(1)
2776   Иначе
2778     Вызывает DebugSafeZoneModeCvar->Set(0)
```

<a id="sym-1328367"></a>

## UGameViewportClient::SetConsoleTarget

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2783 · function

```
void UGameViewportClient::SetConsoleTarget(int32 PlayerIndex)
```

AST · строки 2783–2798

```
2785 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2786   Если (ViewportConsole)
2788     Если (PlayerIndex >= 0 && PlayerIndex < GetOuterUEngine()->GetNumGamePlayers(this))
2790       Записывает в ViewportConsole->ConsoleTargetPlayer значение GetOuterUEngine()->GetGamePlayer(this, PlayerIndex)
2792     Иначе
2794       Записывает в ViewportConsole->ConsoleTargetPlayer значение NULL
```

<a id="sym-1328368"></a>

## UGameViewportClient::SetupInitialLocalPlayer

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2801 · function

```
ULocalPlayer * UGameViewportClient::SetupInitialLocalPlayer(FString & OutError)
```

AST · строки 2801–2827

```
2803 Вызывает check(GetOuterUEngine()->ConsoleClass != NULL)
2805 Записывает в ActiveSplitscreenType значение ESplitScreenType::None
2807 Ветка препроцессора — #if ALLOW_CONSOLE
2809   Записывает в ViewportConsole значение NewObject<UConsole>(this, GetOuterUEngine()->ConsoleClass)
2811   Вызывает GLog->AddOutputDevice(ViewportConsole)
2815 Вызывает GEngine->OnTravelFailure().AddUObject(this, &UGameViewportClient::PeekTravelFailureMessages)
2816 Вызывает GEngine->OnNetworkFailure().AddUObject(this, &UGameViewportClient::PeekNetworkFailureMessages)
2818 Объявляет — UGameInstance * ViewportGameInstance = GEngine->GetWorldContextFromGameViewportChecked(this).OwningGameInstance;
2820 Если ( !ensure( ViewportGameInstance != NULL ) )
2822   Возвращает NULL
2826 Возвращает ViewportGameInstance->CreateInitialPlayer(OutError)
```

<a id="sym-1328369"></a>

## UGameViewportClient::UpdateActiveSplitscreenType

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2829 · function

```
void UGameViewportClient::UpdateActiveSplitscreenType()
```

AST · строки 2829–2943

```
2831 Объявляет — ESplitScreenType::Type SplitType = ESplitScreenType::None;
2833 Объявляет — int32 NumPlayers = 0;
2834 Перебор — for (ULocalPlayer* LocalPlayer : GEngine->GetGamePlayers(this))
2836   Если (LocalPlayer && LocalPlayer->GetViewportClient() == this)
2838     Операция — ++NumPlayers
2841 Объявляет — const UGameMapsSettings* Settings = GetDefault<UGameMapsSettings>();
2843 Объявляет — const bool bAllowSplitScreen = !bDisableSplitScreenOverride;
2845 Если (Settings->bUseSplitscreen && bAllowSplitScreen)
2847   Выбор ветви — switch (NumPlayers)
2849     Ветка 0
2850     Ветка 1
2851       Записывает в SplitType значение ESplitScreenType::None
2852       Выходит из ближайшего цикла или switch — break;
2854     Ветка 2
2855       Если (bEnablePlayersSplitRT)
2857         Записывает в SplitType значение ESplitScreenType::TwoPlayer_Horizontal
2859       Иначе
2861         Выбор ветви — switch (Settings->TwoPlayerSplitscreenLayout)
2863           Ветка ETwoPlayerSplitScreenType::Horizontal
2864             Записывает в SplitType значение ESplitScreenType::TwoPlayer_Horizontal
2865             Выходит из ближайшего цикла или switch — break;
2867           Ветка ETwoPlayerSplitScreenType::Vertical
2868             Записывает в SplitType значение ESplitScreenType::TwoPlayer_Vertical
2869             Выходит из ближайшего цикла или switch — break;
2871           Ветка default
2872             Вызывает check(0)
2875       Выходит из ближайшего цикла или switch — break;
2877     Ветка 3
2878       Если (bEnablePlayersSplitRT)
2880         Записывает в SplitType значение ESplitScreenType::ThreePlayer_Grid
2882       Иначе
2884         Выбор ветви — switch (Settings->ThreePlayerSplitscreenLayout)
2886           Ветка EThreePlayerSplitScreenType::FavorTop
2887             Записывает в SplitType значение ESplitScreenType::ThreePlayer_FavorTop
2888             Выходит из ближайшего цикла или switch — break;
2890           Ветка EThreePlayerSplitScreenType::FavorBottom
2891             Записывает в SplitType значение ESplitScreenType::ThreePlayer_FavorBottom
2892             Выходит из ближайшего цикла или switch — break;
2894           Ветка EThreePlayerSplitScreenType::Vertical
2895             Записывает в SplitType значение ESplitScreenType::ThreePlayer_Vertical
2896             Выходит из ближайшего цикла или switch — break;
2898           Ветка EThreePlayerSplitScreenType::Horizontal
2899             Записывает в SplitType значение ESplitScreenType::ThreePlayer_Horizontal
2900             Выходит из ближайшего цикла или switch — break;
2902           Ветка default
2903             Вызывает check(0)
2906       Выходит из ближайшего цикла или switch — break;
2908     Ветка default
2909       Вызывает ensure(NumPlayers == 4)
2910       Если (bEnablePlayersSplitRT)
2912         Записывает в SplitType значение ESplitScreenType::FourPlayer_Grid
2914       Иначе
2916         Выбор ветви — switch (Settings->FourPlayerSplitscreenLayout)
2918           Ветка EFourPlayerSplitScreenType::Grid
2919             Записывает в SplitType значение ESplitScreenType::FourPlayer_Grid
2920             Выходит из ближайшего цикла или switch — break;
2922           Ветка EFourPlayerSplitScreenType::Vertical
2923             Записывает в SplitType значение ESplitScreenType::FourPlayer_Vertical
2924             Выходит из ближайшего цикла или switch — break;
2926           Ветка EFourPlayerSplitScreenType::Horizontal
2927             Записывает в SplitType значение ESplitScreenType::FourPlayer_Horizontal
2928             Выходит из ближайшего цикла или switch — break;
2930           Ветка default
2931             Вызывает check(0)
2934       Выходит из ближайшего цикла или switch — break;
2937 Иначе
2939   Записывает в SplitType значение ESplitScreenType::None
2942 Записывает в ActiveSplitscreenType значение SplitType
```

<a id="sym-1328370"></a>

## UGameViewportClient::LayoutPlayers

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2945 · function

```
void UGameViewportClient::LayoutPlayers()
```

AST · строки 2945–2975

```
2947 Вызывает UpdateActiveSplitscreenType()
2948 Объявляет — const ESplitScreenType::Type SplitType = GetCurrentSplitscreenConfiguration();
2951 Объявляет — const TArray<ULocalPlayer*>& PlayerList = GetOuterUEngine()->GetGamePlayers(this);
2953 Цикл — for ( int32 PlayerIdx = 0; PlayerIdx < PlayerList.Num(); PlayerIdx++ )
2955   Если (!PlayerList[PlayerIdx] || PlayerList[PlayerIdx]->GetViewportClient() != this)
2957     Переходит к следующей итерации — continue;
2960   Если ( SplitType < SplitscreenInfo.Num() && PlayerIdx < SplitscreenInfo[SplitType].PlayerData.Num() )
2962     Записывает в PlayerList[PlayerIdx]->Size.X значение SplitscreenInfo[SplitType].PlayerData[PlayerIdx].SizeX
2963     Записывает в PlayerList[PlayerIdx]->Size.Y значение SplitscreenInfo[SplitType].PlayerData[PlayerIdx].SizeY
2964     Записывает в PlayerList[PlayerIdx]->Origin.X значение SplitscreenInfo[SplitType].PlayerData[PlayerIdx].OriginX
2965     Записывает в PlayerList[PlayerIdx]->Origin.Y значение SplitscreenInfo[SplitType].PlayerData[PlayerIdx].OriginY
2967   Иначе
2969     Записывает в PlayerList[PlayerIdx]->Size.X значение 0.f
2970     Записывает в PlayerList[PlayerIdx]->Size.Y значение 0.f
2971     Записывает в PlayerList[PlayerIdx]->Origin.X значение 0.f
2972     Записывает в PlayerList[PlayerIdx]->Origin.Y значение 0.f
```

<a id="sym-1328371"></a>

## UGameViewportClient::SetForceDisableSplitscreen

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2977 · function

```
void UGameViewportClient::SetForceDisableSplitscreen(const bool bDisabled)
```

AST · строки 2977–2981

```
2979 Записывает в bDisableSplitScreenOverride значение bDisabled
2980 Вызывает LayoutPlayers()
```

<a id="sym-1328372"></a>

## UGameViewportClient::GetSubtitleRegion

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2983 · function

```
void UGameViewportClient::GetSubtitleRegion(FVector2D & MinPos,FVector2D & MaxPos)
```

AST · строки 2983–2987

```
2985 Записывает в MaxPos.X значение 1.0f
2986 Записывает в MaxPos.Y значение (GetOuterUEngine()->GetNumGamePlayers(this) == 1) ? 0.9f : 0.5f
```

<a id="sym-1328373"></a>

## UGameViewportClient::ConvertLocalPlayerToGamePlayerIndex

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2990 · function

```
int32 UGameViewportClient::ConvertLocalPlayerToGamePlayerIndex(ULocalPlayer * LPlayer)
```

AST · строки 2990–2993

```
2992 Возвращает GetOuterUEngine()->GetGamePlayers(this).Find( LPlayer )
```

<a id="sym-1328374"></a>

## UGameViewportClient::HasTopSafeZone

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 2995 · function

```
bool UGameViewportClient::HasTopSafeZone(int32 LocalPlayerIndex)
```

AST · строки 2995–3017

```
2997 Выбор ветви — switch ( GetCurrentSplitscreenConfiguration() )
2999   Ветка ESplitScreenType::None
3000   Ветка ESplitScreenType::TwoPlayer_Vertical
3001   Ветка ESplitScreenType::ThreePlayer_Vertical
3002   Ветка ESplitScreenType::FourPlayer_Vertical
3003     Возвращает true
3005   Ветка ESplitScreenType::TwoPlayer_Horizontal
3006   Ветка ESplitScreenType::ThreePlayer_FavorTop
3007   Ветка ESplitScreenType::ThreePlayer_Horizontal
3008   Ветка ESplitScreenType::FourPlayer_Horizontal
3009     Возвращает (LocalPlayerIndex == 0)
3011   Ветка ESplitScreenType::ThreePlayer_FavorBottom
3012   Ветка ESplitScreenType::FourPlayer_Grid
3013     Возвращает (LocalPlayerIndex < 2)
3016 Возвращает false
```

<a id="sym-1328375"></a>

## UGameViewportClient::HasBottomSafeZone

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3019 · function

```
bool UGameViewportClient::HasBottomSafeZone(int32 LocalPlayerIndex)
```

AST · строки 3019–3043

```
3021 Выбор ветви — switch ( GetCurrentSplitscreenConfiguration() )
3023   Ветка ESplitScreenType::None
3024   Ветка ESplitScreenType::TwoPlayer_Vertical
3025   Ветка ESplitScreenType::ThreePlayer_Vertical
3026   Ветка ESplitScreenType::FourPlayer_Vertical
3027     Возвращает true
3029   Ветка ESplitScreenType::TwoPlayer_Horizontal
3030   Ветка ESplitScreenType::ThreePlayer_FavorTop
3031     Возвращает (LocalPlayerIndex > 0)
3033   Ветка ESplitScreenType::ThreePlayer_FavorBottom
3034   Ветка ESplitScreenType::FourPlayer_Grid
3035   Ветка ESplitScreenType::ThreePlayer_Horizontal
3036     Возвращает (LocalPlayerIndex > 1)
3038   Ветка ESplitScreenType::FourPlayer_Horizontal
3039     Возвращает (LocalPlayerIndex > 2)
3042 Возвращает false
```

<a id="sym-1328376"></a>

## UGameViewportClient::HasLeftSafeZone

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3045 · function

```
bool UGameViewportClient::HasLeftSafeZone(int32 LocalPlayerIndex)
```

AST · строки 3045–3069

```
3047 Выбор ветви — switch ( GetCurrentSplitscreenConfiguration() )
3049   Ветка ESplitScreenType::None
3050   Ветка ESplitScreenType::TwoPlayer_Horizontal
3051   Ветка ESplitScreenType::ThreePlayer_Horizontal
3052   Ветка ESplitScreenType::FourPlayer_Horizontal
3053     Возвращает true
3055   Ветка ESplitScreenType::TwoPlayer_Vertical
3056   Ветка ESplitScreenType::ThreePlayer_Vertical
3057   Ветка ESplitScreenType::FourPlayer_Vertical
3058     Возвращает (LocalPlayerIndex == 0)
3060   Ветка ESplitScreenType::ThreePlayer_FavorTop
3061     Возвращает (LocalPlayerIndex < 2) ? true : false
3063   Ветка ESplitScreenType::ThreePlayer_FavorBottom
3064   Ветка ESplitScreenType::FourPlayer_Grid
3065     Возвращает (LocalPlayerIndex == 0 || LocalPlayerIndex == 2)
3068 Возвращает false
```

<a id="sym-1328377"></a>

## UGameViewportClient::HasRightSafeZone

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3071 · function

```
bool UGameViewportClient::HasRightSafeZone(int32 LocalPlayerIndex)
```

AST · строки 3071–3099

```
3073 Выбор ветви — switch ( GetCurrentSplitscreenConfiguration() )
3075   Ветка ESplitScreenType::None
3076   Ветка ESplitScreenType::TwoPlayer_Horizontal
3077   Ветка ESplitScreenType::ThreePlayer_Horizontal
3078   Ветка ESplitScreenType::FourPlayer_Horizontal
3079     Возвращает true
3081   Ветка ESplitScreenType::TwoPlayer_Vertical
3082   Ветка ESplitScreenType::ThreePlayer_FavorBottom
3083     Возвращает (LocalPlayerIndex > 0)
3085   Ветка ESplitScreenType::ThreePlayer_FavorTop
3086     Возвращает (LocalPlayerIndex != 1)
3088   Ветка ESplitScreenType::ThreePlayer_Vertical
3089     Возвращает (LocalPlayerIndex == 2)
3091   Ветка ESplitScreenType::FourPlayer_Vertical
3092     Возвращает (LocalPlayerIndex == 3)
3094   Ветка ESplitScreenType::FourPlayer_Grid
3095     Возвращает (LocalPlayerIndex == 1 || LocalPlayerIndex == 3)
3098 Возвращает false
```

<a id="sym-1328378"></a>

## UGameViewportClient::GetPixelSizeOfScreen

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3102 · function

```
void UGameViewportClient::GetPixelSizeOfScreen(float & Width,float & Height,UCanvas * Canvas,int32 LocalPlayerIndex)
```

AST · строки 3102–3161

```
3104 Выбор ветви — switch ( GetCurrentSplitscreenConfiguration() )
3106   Ветка ESplitScreenType::None
3107     Записывает в Width значение Canvas->ClipX
3108     Записывает в Height значение Canvas->ClipY
3109     Завершает вызов без значения
3110   Ветка ESplitScreenType::TwoPlayer_Horizontal
3111     Записывает в Width значение Canvas->ClipX
3112     Записывает в Height значение Canvas->ClipY * 2
3113     Завершает вызов без значения
3114   Ветка ESplitScreenType::TwoPlayer_Vertical
3115     Записывает в Width значение Canvas->ClipX * 2
3116     Записывает в Height значение Canvas->ClipY
3117     Завершает вызов без значения
3118   Ветка ESplitScreenType::ThreePlayer_FavorTop
3119     Если (LocalPlayerIndex == 0)
3121       Записывает в Width значение Canvas->ClipX
3123     Иначе
3125       Записывает в Width значение Canvas->ClipX * 2
3127     Записывает в Height значение Canvas->ClipY * 2
3128     Завершает вызов без значения
3129   Ветка ESplitScreenType::ThreePlayer_FavorBottom
3130     Если (LocalPlayerIndex == 2)
3132       Записывает в Width значение Canvas->ClipX
3134     Иначе
3136       Записывает в Width значение Canvas->ClipX * 2
3138     Записывает в Height значение Canvas->ClipY * 2
3139     Завершает вызов без значения
3140   Ветка ESplitScreenType::ThreePlayer_Vertical
3141     Записывает в Width значение Canvas->ClipX * 3
3142     Записывает в Height значение Canvas->ClipY
3143     Завершает вызов без значения
3144   Ветка ESplitScreenType::ThreePlayer_Horizontal
3145     Записывает в Width значение Canvas->ClipX
3146     Записывает в Height значение Canvas->ClipY * 3
3147     Завершает вызов без значения
3148   Ветка ESplitScreenType::FourPlayer_Grid
3149     Записывает в Width значение Canvas->ClipX * 2
3150     Записывает в Height значение Canvas->ClipY * 2
3151     Завершает вызов без значения
3152   Ветка ESplitScreenType::FourPlayer_Vertical
3153     Записывает в Width значение Canvas->ClipX * 4
3154     Записывает в Height значение Canvas->ClipY
3155     Завершает вызов без значения
3156   Ветка ESplitScreenType::FourPlayer_Horizontal
3157     Записывает в Width значение Canvas->ClipX
3158     Записывает в Height значение Canvas->ClipY * 4
3159     Завершает вызов без значения
```

<a id="sym-1328379"></a>

## UGameViewportClient::CalculateSafeZoneValues

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3163 · function

```
void UGameViewportClient::CalculateSafeZoneValues(FMargin & InSafeZone,UCanvas * Canvas,int32 LocalPlayerIndex,bool bUseMaxPercent)
```

AST · строки 3163–3170

```
3165 Объявляет — float ScreenWidth, ScreenHeight;
3166 Вызывает GetPixelSizeOfScreen(ScreenWidth, ScreenHeight, Canvas, LocalPlayerIndex)
3168 Объявляет — FVector2D ScreenSize(ScreenWidth, ScreenHeight);
3169 Вызывает FSlateApplication::Get().GetSafeZoneSize(InSafeZone, ScreenSize)
```

<a id="sym-1328380"></a>

## UGameViewportClient::CalculateDeadZoneForAllSides

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3173 · function

```
bool UGameViewportClient::CalculateDeadZoneForAllSides(ULocalPlayer * LPlayer,UCanvas * Canvas,float & fTopSafeZone,float & fBottomSafeZone,float & fLeftSafeZone,float & fRightSafeZone,bool bUseMaxPercent)
```

AST · строки 3173–3236

```
3176 Объявляет — FMargin SafeZone;
3177 Если ( LPlayer != NULL )
3179   Объявляет — int32 LocalPlayerIndex = ConvertLocalPlayerToGamePlayerIndex( LPlayer );
3181   Если ( LocalPlayerIndex != -1 )
3184     Объявляет — bool bHasTopSafeZone = HasTopSafeZone( LocalPlayerIndex );
3185     Объявляет — bool bHasBottomSafeZone = HasBottomSafeZone( LocalPlayerIndex );
3186     Объявляет — bool bHasLeftSafeZone = HasLeftSafeZone( LocalPlayerIndex );
3187     Объявляет — bool bHasRightSafeZone = HasRightSafeZone( LocalPlayerIndex );
3190     Если ( bHasTopSafeZone || bHasBottomSafeZone || bHasLeftSafeZone || bHasRightSafeZone)
3193       Вызывает CalculateSafeZoneValues(SafeZone, Canvas, LocalPlayerIndex, bUseMaxPercent )
3195       Если (bHasTopSafeZone)
3197         Записывает в fTopSafeZone значение SafeZone.Top
3199       Иначе
3201         Записывает в fTopSafeZone значение 0.f
3204       Если (bHasBottomSafeZone)
3206         Записывает в fBottomSafeZone значение SafeZone.Bottom
3208       Иначе
3210         Записывает в fBottomSafeZone значение 0.f
3213       Если (bHasLeftSafeZone)
3215         Записывает в fLeftSafeZone значение SafeZone.Left
3217       Иначе
3219         Записывает в fLeftSafeZone значение 0.f
3222       Если (bHasRightSafeZone)
3224         Записывает в fRightSafeZone значение SafeZone.Right
3226       Иначе
3228         Записывает в fRightSafeZone значение 0.f
3231       Возвращает true
3235 Возвращает false
```

<a id="sym-1328381"></a>

## UGameViewportClient::DrawTitleSafeArea

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3238 · function

```
void UGameViewportClient::DrawTitleSafeArea(UCanvas * Canvas)
```

AST · строки 3238–3309

```
3240 Ветка препроцессора — #if WITH_EDITOR
3242   Объявляет — APlayerController* FirstPlayerController = GetWorld()->GetFirstPlayerController();
3243   Если (FirstPlayerController && FirstPlayerController->GetHUD())
3245     Завершает вызов без значения
3249   Объявляет — static IConsoleVariable* SafeZoneModeCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.DebugSafeZone.Mode"));
3250   Если (SafeZoneModeCvar && (SafeZoneModeCvar->GetInt() != 1))
3252     Завершает вызов без значения
3255   Объявляет — FMargin SafeZone;
3256   Объявляет — const ULevelEditorPlaySettings* PlayInSettings = GetDefault<ULevelEditorPlaySettings>();
3258   Объявляет — float Width, Height;
3259   Вызывает GetPixelSizeOfScreen(Width, Height, Canvas, 0)
3261   Объявляет — FLinearColor UnsafeZoneColor(1.0f, 0.0f, 0.0f, 0.25f);
3262   Объявляет — static IConsoleVariable* AlphaCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.DebugSafeZone.OverlayAlpha"));
3263   Если (AlphaCvar)
3265     Записывает в UnsafeZoneColor.A значение AlphaCvar->GetFloat()
3268   Объявляет — FCanvasTileItem TileItem(FVector2D::ZeroVector, GWhiteTexture, UnsafeZoneColor);
3269   Записывает в TileItem.BlendMode значение SE_BLEND_Translucent
3272   Если (FDisplayMetrics::GetDebugTitleSafeZoneRatio() < 1.f)
3274     Вызывает CalculateSafeZoneValues(SafeZone, Canvas, 0, false)
3275     Объявляет — const float HeightOfSides = Height - SafeZone.GetTotalSpaceAlong<Orient_Vertical>();
3277     Записывает в TileItem.Position значение FVector2D::ZeroVector
3278     Записывает в TileItem.Size значение FVector2D(Width, SafeZone.Top)
3279     Вызывает Canvas->DrawItem(TileItem)
3282     Записывает в TileItem.Position значение FVector2D(0.0f, Height - SafeZone.Bottom)
3283     Записывает в TileItem.Size значение FVector2D(Width, SafeZone.Bottom)
3284     Вызывает Canvas->DrawItem(TileItem)
3287     Записывает в TileItem.Position значение FVector2D(0.0f, SafeZone.Top)
3288     Записывает в TileItem.Size значение FVector2D(SafeZone.Left, HeightOfSides)
3289     Вызывает Canvas->DrawItem(TileItem)
3292     Записывает в TileItem.Position значение FVector2D(Width - SafeZone.Right, SafeZone.Top)
3293     Записывает в TileItem.Size значение FVector2D(SafeZone.Right, HeightOfSides)
3294     Вызывает Canvas->DrawItem(TileItem)
3296   Иначе
3296     Если (FSlateApplication::Get().IsCustomSafeZoneSet())
3298       Объявляет — ULevelEditorPlaySettings* PlaySettings = GetMutableDefault<ULevelEditorPlaySettings>();
3299       Вызывает PlaySettings->CalculateCustomUnsafeZones(PlaySettings->CustomUnsafeZoneStarts, PlaySettings->CustomUnsafeZoneDimensions, PlaySettings->DeviceToEmulate, FVector2D(Width, Height))
3301       Цикл — for (int ZoneIndex = 0; ZoneIndex < PlaySettings->CustomUnsafeZoneStarts.Num(); ZoneIndex++)
3303         Записывает в TileItem.Position значение PlaySettings->CustomUnsafeZoneStarts[ZoneIndex]
3304         Записывает в TileItem.Size значение PlaySettings->CustomUnsafeZoneDimensions[ZoneIndex]
3305         Вызывает Canvas->DrawItem(TileItem)
```

<a id="sym-1328382"></a>

## UGameViewportClient::DrawTransition

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3311 · function

```
void UGameViewportClient::DrawTransition(UCanvas * Canvas)
```

AST · строки 3311–3337

```
3313 Если (bSuppressTransitionMessage == false)
3315   Выбор ветви — switch (GetOuterUEngine()->TransitionType)
3317     Ветка ETransitionType::Loading
3318       Вызывает DrawTransitionMessage(Canvas, NSLOCTEXT("GameViewportClient", "LoadingMessage", "LOADING").ToString())
3319       Выходит из ближайшего цикла или switch — break;
3320     Ветка ETransitionType::Saving
3321       Вызывает DrawTransitionMessage(Canvas, NSLOCTEXT("GameViewportClient", "SavingMessage", "SAVING").ToString())
3322       Выходит из ближайшего цикла или switch — break;
3323     Ветка ETransitionType::Connecting
3324       Вызывает DrawTransitionMessage(Canvas, NSLOCTEXT("GameViewportClient", "ConnectingMessage", "CONNECTING").ToString())
3325       Выходит из ближайшего цикла или switch — break;
3326     Ветка ETransitionType::Precaching
3327       Вызывает DrawTransitionMessage(Canvas, NSLOCTEXT("GameViewportClient", "PrecachingMessage", "PRECACHING").ToString())
3328       Выходит из ближайшего цикла или switch — break;
3329     Ветка ETransitionType::Paused
3330       Вызывает DrawTransitionMessage(Canvas, NSLOCTEXT("GameViewportClient", "PausedMessage", "PAUSED").ToString())
3331       Выходит из ближайшего цикла или switch — break;
3332     Ветка ETransitionType::WaitingToConnect
3333       Вызывает DrawTransitionMessage(Canvas, TEXT("Waiting to connect..."))
3334       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1328383"></a>

## UGameViewportClient::DrawTransitionMessage

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3339 · function

```
void UGameViewportClient::DrawTransitionMessage(UCanvas * Canvas,const FString & Message)
```

AST · строки 3339–3348

```
3341 Объявляет — UFont* Font = GEngine->GetLargeFont();
3342 Объявляет — FCanvasTextItem TextItem( FVector2D::ZeroVector, FText::GetEmpty(), Font, FLinearColor::Blue);
3343 Вызывает TextItem.EnableShadow( FLinearColor::Black )
3344 Записывает в TextItem.Text значение FText::FromString(Message)
3345 Объявляет — float XL, YL;
3346 Вызывает Canvas->StrLen( Font , Message, XL, YL )
3347 Вызывает Canvas->DrawItem( TextItem, 0.5f * (Canvas->ClipX - XL), 0.66f * Canvas->ClipY - YL * 0.5f )
```

<a id="sym-1328384"></a>

## UGameViewportClient::NotifyPlayerAdded

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3350 · function

```
void UGameViewportClient::NotifyPlayerAdded(int32 PlayerIndex,ULocalPlayer * AddedPlayer)
```

AST · строки 3350–3362

```
3352 Вызывает LayoutPlayers()
3354 Вызывает FSlateApplication::Get().SetUserFocusToGameViewport(PlayerIndex)
3356 Если ( GameLayerManager.IsValid() )
3358   Вызывает GameLayerManager->NotifyPlayerAdded(PlayerIndex, AddedPlayer)
3361 Вызывает PlayerAddedDelegate.Broadcast( PlayerIndex )
```

<a id="sym-1328385"></a>

## UGameViewportClient::NotifyPlayerRemoved

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3364 · function

```
void UGameViewportClient::NotifyPlayerRemoved(int32 PlayerIndex,ULocalPlayer * RemovedPlayer)
```

AST · строки 3364–3374

```
3366 Вызывает LayoutPlayers()
3368 Если ( GameLayerManager.IsValid() )
3370   Вызывает GameLayerManager->NotifyPlayerRemoved(PlayerIndex, RemovedPlayer)
3373 Вызывает PlayerRemovedDelegate.Broadcast( PlayerIndex )
```

<a id="sym-1328386"></a>

## UGameViewportClient::AddViewportWidgetContent

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3376 · function

```
void UGameViewportClient::AddViewportWidgetContent(TSharedRef<SWidget> ViewportContent,const int32 ZOrder)
```

AST · строки 3376–3385

```
3378 Если (ensure(ViewportOverlayWidget.IsValid()))
3380   Операция — ViewportOverlayWidget->AddSlot( ZOrder ) [ ViewportContent ]
```

<a id="sym-1328387"></a>

## UGameViewportClient::RemoveViewportWidgetContent

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3387 · function

```
void UGameViewportClient::RemoveViewportWidgetContent(TSharedRef<SWidget> ViewportContent)
```

AST · строки 3387–3393

```
3389 Если (ViewportOverlayWidget.IsValid())
3391   Вызывает ViewportOverlayWidget->RemoveSlot(ViewportContent)
```

<a id="sym-1328388"></a>

## UGameViewportClient::AddViewportWidgetForPlayer

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3395 · function

```
void UGameViewportClient::AddViewportWidgetForPlayer(ULocalPlayer * Player,TSharedRef<SWidget> ViewportContent,const int32 ZOrder)
```

AST · строки 3395–3405

```
3397 Если (ensure(Player))
3399   Если (GameLayerManager.IsValid())
3401     Вызывает GameLayerManager->AddWidgetForPlayer(Player, ViewportContent, ZOrder)
```

<a id="sym-1328389"></a>

## UGameViewportClient::RemoveViewportWidgetForPlayer

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3407 · function

```
void UGameViewportClient::RemoveViewportWidgetForPlayer(ULocalPlayer * Player,TSharedRef<SWidget> ViewportContent)
```

AST · строки 3407–3413

```
3409 Если ( GameLayerManager.IsValid() )
3411   Вызывает GameLayerManager->RemoveWidgetForPlayer(Player, ViewportContent)
```

<a id="sym-1328390"></a>

## UGameViewportClient::RemoveAllViewportWidgets

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3415 · function

```
void UGameViewportClient::RemoveAllViewportWidgets()
```

AST · строки 3415–3428

```
3417 Вызывает CursorWidgets.Empty()
3419 Если (ViewportOverlayWidget.IsValid())
3421   Вызывает ViewportOverlayWidget->ClearChildren()
3424 Если ( GameLayerManager.IsValid() )
3426   Вызывает GameLayerManager->ClearWidgets()
```

<a id="sym-1328391"></a>

## UGameViewportClient::AddGameLayerWidget

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3430 · function

```
void UGameViewportClient::AddGameLayerWidget(TSharedRef<SWidget> ViewportContent,const int32 ZOrder)
```

AST · строки 3430–3436

```
3432 Если (GameLayerManager.IsValid())
3434   Вызывает GameLayerManager->AddGameLayer(ViewportContent, ZOrder)
```

<a id="sym-1328392"></a>

## UGameViewportClient::RemoveGameLayerWidget

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3438 · function

```
void UGameViewportClient::RemoveGameLayerWidget(TSharedRef<SWidget> ViewportContent)
```

AST · строки 3438–3444

```
3440 Если (GameLayerManager.IsValid())
3442   Вызывает GameLayerManager->RemoveGameLayer(ViewportContent)
```

<a id="sym-1328393"></a>

## UGameViewportClient::VerifyPathRenderingComponents

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3446 · function

```
void UGameViewportClient::VerifyPathRenderingComponents()
```

AST · строки 3446–3456

```
3448 Объявляет — const bool bShowPaths = !!EngineShowFlags.Navigation;
3450 Объявляет — UWorld* const ViewportWorld = GetWorld();
3452 Если (ViewportWorld)
3454   Вызывает FNavigationSystem::VerifyNavigationRenderingComponents(*ViewportWorld, bShowPaths)
```

<a id="sym-1328394"></a>

## UGameViewportClient::SetMouseCaptureMode

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3458 · function

```
void UGameViewportClient::SetMouseCaptureMode(EMouseCaptureMode Mode)
```

AST · строки 3458–3469

```
3460 Если (MouseCaptureMode != Mode)
3462   Вызывает UE_LOGF(LogViewport, Display, "Viewport MouseCaptureMode Changed, %ls -> %ls", *StaticEnum<EMouseCaptureMode>()->GetNameStringByValue((uint64)MouseCaptureMode), *StaticEnum<EMouseCaptureMode>()->GetNameStringByValue((uint64)Mode) )
3467   Записывает в MouseCaptureMode значение Mode
```

<a id="sym-1328395"></a>

## UGameViewportClient::GetMouseCaptureMode

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3471 · function

```
EMouseCaptureMode UGameViewportClient::GetMouseCaptureMode() const
```

AST · строки 3471–3474

```
3473 Возвращает MouseCaptureMode
```

<a id="sym-1328396"></a>

## UGameViewportClient::CaptureMouseOnLaunch

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3476 · function

```
bool UGameViewportClient::CaptureMouseOnLaunch()
```

AST · строки 3476–3480

```
3479 Возвращает !FApp::CanEverRender() ? false : GetDefault<UInputSettings>()->bCaptureMouseOnLaunch
```

<a id="sym-1328397"></a>

## UGameViewportClient::SetMouseLockMode

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3482 · function

```
void UGameViewportClient::SetMouseLockMode(EMouseLockMode InMouseLockMode)
```

AST · строки 3482–3493

```
3484 Если (MouseLockMode != InMouseLockMode)
3486   Вызывает UE_LOGF(LogViewport, Display, "Viewport MouseLockMode Changed, %ls -> %ls", *StaticEnum<EMouseLockMode>()->GetNameStringByValue((uint64)MouseLockMode), *StaticEnum<EMouseLockMode>()->GetNameStringByValue((uint64)InMouseLockMode) )
3491   Записывает в MouseLockMode значение InMouseLockMode
```

<a id="sym-1328398"></a>

## UGameViewportClient::GetMouseLockMode

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3495 · function

```
EMouseLockMode UGameViewportClient::GetMouseLockMode() const
```

AST · строки 3495–3498

```
3497 Возвращает MouseLockMode
```

<a id="sym-1328399"></a>

## UGameViewportClient::SetHideCursorDuringCapture

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3500 · function

```
void UGameViewportClient::SetHideCursorDuringCapture(bool InHideCursorDuringCapture)
```

AST · строки 3500–3511

```
3502 Если (bHideCursorDuringCapture != InHideCursorDuringCapture)
3504   Вызывает UE_LOGF(LogViewport, Display, "Viewport HideCursorDuringCapture Changed, %ls -> %ls", bHideCursorDuringCapture ? TEXT("True") : TEXT("False"), InHideCursorDuringCapture ? TEXT("True") : TEXT("False") )
3509   Записывает в bHideCursorDuringCapture значение InHideCursorDuringCapture
```

<a id="sym-1328400"></a>

## UGameViewportClient::Exec

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3514 · function

```
bool UGameViewportClient::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 3514–3536

```
3516 Если (FExec::Exec(InWorld, Cmd, Ar))
3518   Возвращает true
3520 Иначе
3520   Если (ProcessConsoleExec(Cmd, Ar, NULL))
3522     Возвращает true
3524   Иначе
3524     Если (GameInstance && (GameInstance->Exec(InWorld, Cmd, Ar) || GameInstance->ProcessConsoleExec(Cmd, Ar, nullptr)))
3526       Возвращает true
3528     Иначе
3528       Если (GEngine->Exec(InWorld, Cmd, Ar))
3530         Возвращает true
3532       Иначе
3534         Возвращает false
```

<a id="sym-1328401"></a>

## UGameViewportClient::Exec_Runtime

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3539 · function

```
bool UGameViewportClient::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 3539–3641

```
3541 Если ( FParse::Command(&Cmd,TEXT("FORCEFULLSCREEN")) )
3543   Возвращает HandleForceFullscreenCommand( Cmd, Ar )
3545 Иначе
3545   Если ( FParse::Command(&Cmd,TEXT("SHOW")) )
3547     Возвращает HandleShowCommand( Cmd, Ar, InWorld )
3549   Иначе
3549     Если ( FParse::Command(&Cmd,TEXT("SHOWLAYER")) )
3551       Возвращает HandleShowLayerCommand( Cmd, Ar, InWorld )
3553     Иначе
3553       Если (FParse::Command(&Cmd,TEXT("VIEWMODE")))
3555         Возвращает HandleViewModeCommand( Cmd, Ar, InWorld )
3557       Иначе
3557         Если (FParse::Command(&Cmd, TEXT("NEXTVIEWMODE")))
3559           Возвращает HandleNextViewModeCommand( Cmd, Ar, InWorld )
3561         Иначе
3561           Если (FParse::Command(&Cmd, TEXT("PREVVIEWMODE")))
3563             Возвращает HandlePrevViewModeCommand( Cmd, Ar, InWorld )
3565           Иначе
3565             Если ( FParse::Command(&Cmd,TEXT("PRECACHE")) )
3567               Возвращает HandlePreCacheCommand( Cmd, Ar )
3569             Иначе
3569               Если ( FParse::Command(&Cmd,TEXT("TOGGLE_FULLSCREEN")) || FParse::Command(&Cmd,TEXT("FULLSCREEN")) )
3571                 Возвращает HandleToggleFullscreenCommand()
3573               Иначе
3573                 Если ( FParse::Command(&Cmd,TEXT("SETRES")) )
3575                   Возвращает HandleSetResCommand( Cmd, Ar )
3577                 Иначе
3577                   Если ( FParse::Command(&Cmd,TEXT("HighResShot")) )
3579                     Возвращает HandleHighresScreenshotCommand( Cmd, Ar )
3581                   Иначе
3581                     Если ( FParse::Command(&Cmd,TEXT("HighResShotUI")) )
3583                       Возвращает HandleHighresScreenshotUICommand( Cmd, Ar )
3585                     Иначе
3585                       Если ( FParse::Command(&Cmd,TEXT("SHOT")) || FParse::Command(&Cmd,TEXT("SCREENSHOT")) )
3587                         Возвращает HandleScreenshotCommand( Cmd, Ar )
3589                       Иначе
3589                         Если ( FParse::Command(&Cmd, TEXT("BUGSCREENSHOTWITHHUDINFO")) )
3591                           Возвращает HandleBugScreenshotwithHUDInfoCommand( Cmd, Ar )
3593                         Иначе
3593                           Если ( FParse::Command(&Cmd,TEXT("BUGSCREENSHOT")) )
3595                             Возвращает HandleBugScreenshotCommand( Cmd, Ar )
3597                           Иначе
3597                             Если ( FParse::Command(&Cmd,TEXT("KILLPARTICLES")) )
3599                               Возвращает HandleKillParticlesCommand( Cmd, Ar )
3601                             Иначе
3601                               Если ( FParse::Command(&Cmd,TEXT("FORCESKELLOD")) )
3603                                 Возвращает HandleForceSkelLODCommand( Cmd, Ar, InWorld )
3605                               Иначе
3605                                 Если (FParse::Command(&Cmd, TEXT("DISPLAY")))
3607                                   Возвращает HandleDisplayCommand( Cmd, Ar )
3609                                 Иначе
3609                                   Если (FParse::Command(&Cmd, TEXT("DISPLAYALL")))
3611                                     Возвращает HandleDisplayAllCommand( Cmd, Ar )
3613                                   Иначе
3613                                     Если (FParse::Command(&Cmd, TEXT("DISPLAYALLLOCATION")))
3615                                       Возвращает HandleDisplayAllLocationCommand( Cmd, Ar )
3617                                     Иначе
3617                                       Если (FParse::Command(&Cmd, TEXT("DISPLAYALLROTATION")))
3619                                         Возвращает HandleDisplayAllRotationCommand( Cmd, Ar )
3621                                       Иначе
3621                                         Если (FParse::Command(&Cmd, TEXT("DISPLAYCLEAR")))
3623                                           Возвращает HandleDisplayClearCommand( Cmd, Ar )
3625                                         Иначе
3625                                           Если (FParse::Command(&Cmd, TEXT("GETALLLOCATION")))
3627                                             Возвращает HandleGetAllLocationCommand(Cmd, Ar)
3629                                           Иначе
3629                                             Если (FParse::Command(&Cmd, TEXT("GETALLROTATION")))
3631                                               Возвращает HandleGetAllRotationCommand(Cmd, Ar)
3633                                             Иначе
3633                                               Если (FParse::Command(&Cmd, TEXT("TEXTUREDEFRAG")))
3635                                                 Возвращает HandleTextureDefragCommand( Cmd, Ar )
3637                                               Иначе
3639                                                 Возвращает false
```

<a id="sym-1328402"></a>

## UGameViewportClient::HandleForceFullscreenCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3643 · function

```
bool UGameViewportClient::HandleForceFullscreenCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 3643–3647

```
3645 Записывает в GForceFullscreen значение !GForceFullscreen
3646 Возвращает true
```

<a id="sym-1328403"></a>

## UGameViewportClient::HandleShowCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3649 · function

```
bool UGameViewportClient::HandleShowCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 3649–3798

```
3651 Ветка препроцессора — #if UE_BUILD_SHIPPING
3653   Если ( InWorld->GetNetMode() != NM_Standalone || (GEngine->GetWorldContextFromWorldChecked(InWorld).PendingNetGame != NULL) )
3655     Возвращает true
3658   Записывает в GDisallowNetworkTravel значение true
3663 Объявляет — bool bUpdateSkelMeshCompDebugFlags = false;
3664 Объявляет — static bool bShowPrePhysSkelBones = false;
3666 Если (FParse::Command(&Cmd,TEXT("PREPHYSBONES")))
3668   Записывает в bShowPrePhysSkelBones значение !bShowPrePhysSkelBones
3669   Записывает в bUpdateSkelMeshCompDebugFlags значение true
3673 Если (bUpdateSkelMeshCompDebugFlags)
3675   Цикл — for (TObjectIterator<USkeletalMeshComponent> It; It; ++It)
3677     Объявляет — USkeletalMeshComponent* SkelComp = *It;
3678     Если ( SkelComp->GetScene() == InWorld->Scene )
3680       Записывает в SkelComp->bShowPrePhysBones значение bShowPrePhysSkelBones
3681       Вызывает SkelComp->MarkRenderStateDirty()
3686   Возвращает true
3691 Объявляет — TArray<FString> ShowFlagsArgs;
3692 Если (!FString(Cmd).ParseIntoArray(ShowFlagsArgs, TEXT(" ")))
3694   Вызывает ShowFlagsArgs.Add(Cmd)
3697 Объявляет — int32 FlagIndex = FEngineShowFlags::FindIndexByName(*ShowFlagsArgs[0]);
3699 Если (FlagIndex != -1)
3701   Объявляет — bool bCanBeToggled = true;
3703   Если (GIsEditor)
3705     Если (!FEngineShowFlags::CanBeToggledInEditor(*ShowFlagsArgs[0]))
3707       Записывает в bCanBeToggled значение false
3711   Если (bCanBeToggled)
3713     Объявляет — bool bOldState = EngineShowFlags.GetSingleFlag(FlagIndex);
3715     Если (FEngineShowFlags::IsNameThere(*ShowFlagsArgs[0], TEXT("ActorColoration")))
3717       Если (ShowFlagsArgs.Num() > 1)
3719         Обновляет bOldState операцией &= с !FActorPrimitiveColorHandler::Get().SetActivePrimitiveColorHandler(*ShowFlagsArgs[1], InWorld)
3723     Вызывает EngineShowFlags.SetSingleFlag(FlagIndex, !bOldState)
3725     Если (FEngineShowFlags::IsNameThere(*ShowFlagsArgs[0], TEXT("Navigation,Cover")))
3727       Вызывает VerifyPathRenderingComponents()
3730     Если (FEngineShowFlags::IsNameThere(*ShowFlagsArgs[0], TEXT("Volumes")))
3733       Если (AllowDebugViewmodes())
3735         Вызывает ToggleShowVolumes()
3737       Иначе
3739         Вызывает Ar.Logf(TEXT("Debug viewmodes not allowed on consoles by default.  See AllowDebugViewmodes()."))
3744   Если (FEngineShowFlags::IsNameThere(*ShowFlagsArgs[0], TEXT("Collision")))
3746     Вызывает ToggleShowCollision()
3749   Возвращает true
3754 Объявляет — TSet<FString> LinesToSort;
3756 Операция — struct FIterSink { FIterSink(TSet<FString>& InLinesToSort, const FEngineShowFlags InEngineShowFlags) : LinesToSort(InLinesToSort), EngineShowFlags(InEngineShowFlags) { } bool HandleShowFlag(uint32 InIndex, const FString& InName) { FString Value = FString::Printf(TEXT("%s=%d"), *InName, EngineShowFlags.GetSingleFlag(InIndex) ? 1 : 0); LinesToSort.Add(Value); return true; } bool OnEngineShowFlag(uint32 InIndex, const FString& InName) { return HandleShowFlag(InIndex, InName); } bool OnCustomShowFlag(uint32 InIndex, const FString& InName) { return HandleShowFlag(InIndex, InName); } TSet<FString>& LinesToSort; const FEngineShowFlags EngineShowFlags; }
3783 Объявляет — FIterSink Sink(LinesToSort, EngineShowFlags);
3785 Вызывает FEngineShowFlags::IterateAllFlags(Sink)
3788 Вызывает LinesToSort.Sort( TLess<FString>() )
3790 Цикл — for(TSet<FString>::TConstIterator It(LinesToSort); It; ++It)
3792   Объявляет — const FString Value = *It;
3794   Вызывает Ar.Logf(TEXT("%s"), *Value)
3797 Возвращает true
```

<a id="sym-1328404"></a>

## UGameViewportClient::HandleShowCommand::FIterSink::FIterSink

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3758 · function

```
UGameViewportClient::HandleShowCommand::FIterSink::FIterSink(TSet<FString> & InLinesToSort,const FEngineShowFlags InEngineShowFlags)
```

AST · строки 3758–3760

```
3758 Инициализирует — : LinesToSort(InLinesToSort), EngineShowFlags(InEngineShowFlags)
3759 Пустое тело функции.
```

<a id="sym-1328405"></a>

## UGameViewportClient::HandleShowCommand::FIterSink::HandleShowFlag

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3762 · function

```
bool UGameViewportClient::HandleShowCommand::FIterSink::HandleShowFlag(uint32 InIndex,const FString & InName)
```

AST · строки 3762–3767

```
3764 Объявляет — FString Value = FString::Printf(TEXT("%s=%d"), *InName, EngineShowFlags.GetSingleFlag(InIndex) ? 1 : 0);
3765 Вызывает LinesToSort.Add(Value)
3766 Возвращает true
```

<a id="sym-1328406"></a>

## UGameViewportClient::HandleShowCommand::FIterSink::OnEngineShowFlag

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3769 · function

```
bool UGameViewportClient::HandleShowCommand::FIterSink::OnEngineShowFlag(uint32 InIndex,const FString & InName)
```

Возвращает результат HandleShowFlag с аргументами InIndex, InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3769–3772

```
3771 Возвращает HandleShowFlag(InIndex, InName)
```

<a id="sym-1328407"></a>

## UGameViewportClient::HandleShowCommand::FIterSink::OnCustomShowFlag

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3774 · function

```
bool UGameViewportClient::HandleShowCommand::FIterSink::OnCustomShowFlag(uint32 InIndex,const FString & InName)
```

Возвращает результат HandleShowFlag с аргументами InIndex, InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3774–3777

```
3776 Возвращает HandleShowFlag(InIndex, InName)
```

<a id="sym-1328408"></a>

## UGameViewportClient::OnQueryPopupMethod

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3800 · function

```
FPopupMethodReply UGameViewportClient::OnQueryPopupMethod() const
```

AST · строки 3800–3804

```
3802 Возвращает FPopupMethodReply::UseMethod(EPopupMethod::UseCurrentWindow) .SetShouldThrottle(EShouldThrottle::No)
```

<a id="sym-1328409"></a>

## UGameViewportClient::HandleNavigation

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3806 · function

```
bool UGameViewportClient::HandleNavigation(const uint32 InUserIndex,TSharedPtr<SWidget> InDestination)
```

AST · строки 3806–3813

```
3808 Если (CustomNavigationEvent.IsBound())
3810   Возвращает CustomNavigationEvent.Execute(InUserIndex, InDestination)
3812 Возвращает false
```

<a id="sym-1328410"></a>

## UGameViewportClient::ToggleShowVolumes

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3815 · function

```
void UGameViewportClient::ToggleShowVolumes()
```

AST · строки 3815–3849

```
3818 Если (EngineShowFlags.Volumes && EngineShowFlags.Collision)
3820   Вызывает EngineShowFlags.SetCollision(false)
3821   Вызывает ToggleShowCollision()
3825 Цикл — for (TObjectIterator<UBrushComponent> It; It; ++It)
3827   Объявляет — UBrushComponent* BrushComponent = *It;
3828   Объявляет — AVolume* Owner = Cast<AVolume>(BrushComponent->GetOwner());
3831   Если (Owner && BrushComponent->GetScene() == GetWorld()->Scene && !FActorEditorUtils::IsABuilderBrush(Owner))
3834     Вызывает check(Owner->GetWorld()->IsGameWorld())
3837     Если (BrushComponent->IsVisible())
3839       Вызывает BrushComponent->SetVisibility(false)
3840       Вызывает BrushComponent->SetHiddenInGame(true)
3842     Иначе
3844       Вызывает BrushComponent->SetVisibility(true)
3845       Вызывает BrushComponent->SetHiddenInGame(false)
```

<a id="sym-1328411"></a>

## UGameViewportClient::ToggleShowCollision

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3851 · function

```
void UGameViewportClient::ToggleShowCollision()
```

AST · строки 3851–3902

```
3854 Объявляет — const bool bIsShowingCollision = EngineShowFlags.Collision;
3856 Если (bIsShowingCollision)
3859   Если (EngineShowFlags.Volumes)
3861     Вызывает EngineShowFlags.SetVolumes(false)
3862     Вызывает ToggleShowVolumes()
3866 Ветка препроцессора — #if !UE_BUILD_SHIPPING
3867   Если (World != nullptr)
3870     Записывает в World->bCreateRenderStateForHiddenComponentsWithCollsion значение bIsShowingCollision
3873     Объявляет — FGlobalComponentRecreateRenderStateContext Recreate;
3878 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
3879   Если (EngineShowFlags.Collision)
3881     Цикл — for (FLocalPlayerIterator It((UEngine*)GetOuter(), World); It; ++It)
3883       Объявляет — APlayerController* PC = It->PlayerController;
3884       Если (PC != NULL && PC->GetPawn() != NULL)
3886         Вызывает PC->ClientMessage(FString::Printf(TEXT("!!!! Player Pawn %s Collision Info !!!!"), *PC->GetPawn()->GetName()))
3887         Если (const UObject* MovementBaseObject = PC->GetPawn()->GetMovementBaseObject())
3889           Вызывает PC->ClientMessage(FString::Printf(TEXT("Base %s"), *MovementBaseObject->GetName()))
3891         Объявляет — TSet<AActor*> TouchingActors;
3892         Вызывает PC->GetPawn()->GetOverlappingActors(TouchingActors)
3893         Объявляет — int32 i = 0;
3894         Перебор — for (AActor* TouchingActor : TouchingActors)
3896           Вызывает PC->ClientMessage(FString::Printf(TEXT("Touching %d: %s"), i++, *TouchingActor->GetName()))
```

<a id="sym-1328412"></a>

## UGameViewportClient::HandleShowLayerCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3904 · function

```
bool UGameViewportClient::HandleShowLayerCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 3904–3975

```
3906 Объявляет — FString LayerName = FParse::Token(Cmd, 0);
3908 Объявляет — FString SetModeParam = FParse::Token(Cmd, 0);
3910 Объявляет — int32 SetMode = -1;
3911 Если (SetModeParam != TEXT(""))
3913   Записывает в SetMode значение FCString::Atoi(*SetModeParam)
3916 Объявляет — bool bPrintValidEntries = false;
3918 Если (LayerName.IsEmpty())
3920   Вызывает Ar.Logf(TEXT("Missing layer name."))
3921   Записывает в bPrintValidEntries значение true
3923 Иначе
3925   Объявляет — int32 NumActorsToggled = 0;
3926   Объявляет — FName LayerFName = FName(*LayerName);
3928   Цикл — for (FActorIterator It(InWorld); It; ++It)
3930     Объявляет — AActor* Actor = *It;
3932     Если (Actor->Layers.Contains(LayerFName))
3934       Объявляет — const bool bHiddenLocal = Actor->IsHidden();
3937       Если ((SetMode == -1) || (SetMode == 0 && !bHiddenLocal) || (SetMode != 0 && bHiddenLocal))
3939         Операция — NumActorsToggled++
3941         Вызывает Actor->SetHidden(!bHiddenLocal)
3943         Вызывает Actor->MarkComponentsRenderStateDirty()
3948   Вызывает Ar.Logf(TEXT("Toggled visibility of %u actors"), NumActorsToggled)
3949   Записывает в bPrintValidEntries значение NumActorsToggled == 0
3952 Если (bPrintValidEntries)
3954   Объявляет — TArray<FName> LayerNames;
3956   Цикл — for (FActorIterator It(InWorld); It; ++It)
3958     Объявляет — AActor* Actor = *It;
3960     Цикл — for (int32 LayerIndex = 0; LayerIndex < Actor->Layers.Num(); LayerIndex++)
3962       Вызывает LayerNames.AddUnique(Actor->Layers[LayerIndex])
3966   Вызывает Ar.Logf(TEXT("Valid layer names:"))
3968   Цикл — for (int32 LayerIndex = 0; LayerIndex < LayerNames.Num(); LayerIndex++)
3970     Вызывает Ar.Logf(TEXT("   %s"), *LayerNames[LayerIndex].ToString())
3974 Возвращает true
```

<a id="sym-1328413"></a>

## UGameViewportClient::HandleViewModeCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 3977 · function

```
bool UGameViewportClient::HandleViewModeCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 3977–4040

```
3979 Ветка препроцессора — #if !UE_BUILD_DEBUG
3981   Объявляет — bool bCheatsEnabled = false;
3982   Цикл — for (FLocalPlayerIterator It((UEngine*)GetOuter(), InWorld); It; ++It)
3984     Если (It->PlayerController != NULL && It->PlayerController->CheatManager != NULL)
3986       Записывает в bCheatsEnabled значение true
3987       Выходит из ближайшего цикла или switch — break;
3990   Если (!bCheatsEnabled)
3992     Возвращает true
3995 Объявляет — FString ViewModeName = FParse::Token(Cmd, 0);
3997 Если (!ViewModeName.IsEmpty())
3999   Объявляет — uint32 i = 0;
4000   Цикл — for(; i < VMI_Max; ++i)
4002     Если (ViewModeName == GetViewModeName((EViewModeIndex)i))
4004       Записывает в ViewModeIndex значение i
4005       Вызывает Ar.Logf(TEXT("Set new viewmode: %s"), GetViewModeName((EViewModeIndex)ViewModeIndex))
4006       Выходит из ближайшего цикла или switch — break;
4009   Если (i == VMI_Max)
4011     Вызывает Ar.Logf(TEXT("Error: view mode not recognized: %s"), *ViewModeName)
4014 Иначе
4016   Вызывает Ar.Logf(TEXT("Current view mode: %s"), GetViewModeName((EViewModeIndex)ViewModeIndex))
4018   Объявляет — FString ViewModes;
4019   Цикл — for(uint32 i = 0; i < VMI_Max; ++i)
4021     Если (i != 0)
4023       Если ((i % 5) == 0)
4025         Обновляет ViewModes операцией += с TEXT("\n     ")
4027       Иначе
4029         Обновляет ViewModes операцией += с TEXT(", ")
4032     Обновляет ViewModes операцией += с GetViewModeName((EViewModeIndex)i)
4034   Вызывает Ar.Logf(TEXT("Available view modes: %s"), *ViewModes)
4037 Вызывает SetViewMode((EViewModeIndex)ViewModeIndex)
4039 Возвращает true
```

<a id="sym-1328414"></a>

## UGameViewportClient::HandleNextViewModeCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4042 · function

```
bool UGameViewportClient::HandleNextViewModeCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 4042–4071

```
4044 Ветка препроцессора — #if !UE_BUILD_DEBUG
4046   Объявляет — bool bCheatsEnabled = false;
4047   Цикл — for (FLocalPlayerIterator It((UEngine*)GetOuter(), InWorld); It; ++It)
4049     Если (It->PlayerController != NULL && It->PlayerController->CheatManager != NULL)
4051       Записывает в bCheatsEnabled значение true
4052       Выходит из ближайшего цикла или switch — break;
4055   Если (!bCheatsEnabled)
4057     Возвращает true
4060 Записывает в ViewModeIndex значение ViewModeIndex + 1
4063 Если (ViewModeIndex == VMI_Max)
4065   Записывает в ViewModeIndex значение 0
4068 Вызывает Ar.Logf(TEXT("New view mode: %s"), GetViewModeName((EViewModeIndex)ViewModeIndex))
4069 Вызывает ApplyViewMode((EViewModeIndex)ViewModeIndex, true, EngineShowFlags)
4070 Возвращает true
```

<a id="sym-1328415"></a>

## UGameViewportClient::HandlePrevViewModeCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4073 · function

```
bool UGameViewportClient::HandlePrevViewModeCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 4073–4102

```
4075 Ветка препроцессора — #if !UE_BUILD_DEBUG
4077   Объявляет — bool bCheatsEnabled = false;
4078   Цикл — for (FLocalPlayerIterator It((UEngine*)GetOuter(), InWorld); It; ++It)
4080     Если (It->PlayerController != NULL && It->PlayerController->CheatManager != NULL)
4082       Записывает в bCheatsEnabled значение true
4083       Выходит из ближайшего цикла или switch — break;
4086   Если (!bCheatsEnabled)
4088     Возвращает true
4091 Записывает в ViewModeIndex значение ViewModeIndex - 1
4094 Если (ViewModeIndex < 0)
4096   Записывает в ViewModeIndex значение VMI_Max - 1
4099 Вызывает Ar.Logf(TEXT("New view mode: %s"), GetViewModeName((EViewModeIndex)ViewModeIndex))
4100 Вызывает ApplyViewMode((EViewModeIndex)ViewModeIndex, true, EngineShowFlags)
4101 Возвращает true
```

<a id="sym-1328416"></a>

## UGameViewportClient::HandlePreCacheCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4104 · function

```
bool UGameViewportClient::HandlePreCacheCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 4104–4108

```
4106 Вызывает Precache()
4107 Возвращает true
```

<a id="sym-1328417"></a>

## UGameViewportClient::SetDisplayConfiguration

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4110 · function

```
bool UGameViewportClient::SetDisplayConfiguration(const FIntPoint * Dimensions,EWindowMode::Type WindowMode)
```

AST · строки 4110–4147

```
4112 Если (Viewport == nullptr)
4114   Возвращает true
4117 Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
4119 Если (GameEngine)
4121   Объявляет — UGameUserSettings* UserSettings = GameEngine->GetGameUserSettings();
4123   Вызывает UserSettings->SetFullscreenMode(WindowMode)
4125   Если (Dimensions)
4127     Вызывает UserSettings->SetScreenResolution(*Dimensions)
4130   Вызывает UserSettings->ApplySettings(false)
4132 Иначе
4134   Объявляет — int32 NewX = GSystemResolution.ResX;
4135   Объявляет — int32 NewY = GSystemResolution.ResY;
4137   Если (Dimensions)
4139     Записывает в NewX значение Dimensions->X
4140     Записывает в NewY значение Dimensions->Y
4143   Вызывает FSystemResolution::RequestResolutionChange(NewX, NewY, WindowMode)
4146 Возвращает true
```

<a id="sym-1328418"></a>

## UGameViewportClient::HandleToggleFullscreenCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4149 · function

```
bool UGameViewportClient::HandleToggleFullscreenCommand()
```

AST · строки 4149–4227

```
4151 Если (FPlatformProperties::SupportsWindowedMode())
4153   Если (!Viewport)
4155     Возвращает true
4158   Объявляет — static auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.FullScreenMode"));
4159   Вызывает check(CVar)
4160   Объявляет — EWindowMode::Type FullScreenMode = Viewport->IsFullscreen() ? EWindowMode::Windowed : (((CVar->GetValueOnGameThread() == 0) && Viewport->IsExclusiveFullscreenSupported()) ? EWindowMode::Fullscreen : EWindowMode::WindowedFullscreen);
4166   Объявляет — int32 ResolutionX = GSystemResolution.ResX;
4167   Объявляет — int32 ResolutionY = GSystemResolution.ResY;
4168   Объявляет — const int32 MonitorIndex = Viewport->GetCurrentMonitorIndex();
4169   Объявляет — bool bNewModeApplied = false;
4173   Объявляет — UGameEngine* const GameEngine = Cast<UGameEngine>( GEngine );
4174   Если (GameEngine != nullptr)
4176     Объявляет — UGameUserSettings* const UserSettings = GameEngine->GetGameUserSettings();
4177     Если (UserSettings != nullptr)
4179       Записывает в ResolutionX значение UserSettings->GetScreenResolution().X
4180       Записывает в ResolutionY значение UserSettings->GetScreenResolution().Y
4182       Объявляет — const FDisplayMetrics& DisplayMetrics = FSlateApplication::Get().GetCachedDisplayMetricsByRef();
4183       Если (DisplayMetrics.MonitorInfo.IsValidIndex(MonitorIndex))
4185         Объявляет — const FMonitorInfo& Monitor = DisplayMetrics.MonitorInfo[MonitorIndex];
4186         Если (FullScreenMode == EWindowMode::Fullscreen)
4188           Записывает в ResolutionX значение Monitor.MaxResolution.X
4189           Записывает в ResolutionY значение Monitor.MaxResolution.Y
4190           Если ((ResolutionX == 0) || (ResolutionY == 0))
4192             Записывает в ResolutionX значение Monitor.NativeWidth
4193             Записывает в ResolutionY значение Monitor.NativeHeight
4196         Иначе
4198           Объявляет — const FPlatformRect& DisplayRect = Monitor.DisplayRect;
4199           Записывает в ResolutionX значение DisplayRect.Right - DisplayRect.Left
4200           Записывает в ResolutionY значение DisplayRect.Bottom - DisplayRect.Top
4203         Вызывает UserSettings->SetDisplayProperties(Monitor.ID, MonitorIndex)
4207       Вызывает UGameEngine::DetermineGameWindowResolution(ResolutionX, ResolutionY, FullScreenMode, true, MonitorIndex)
4209       Вызывает UserSettings->SetScreenResolution(FIntPoint(ResolutionX, ResolutionY))
4210       Вызывает UserSettings->SetFullscreenMode(FullScreenMode)
4211       Вызывает UserSettings->ConfirmVideoMode()
4212       Вызывает UserSettings->ApplySettings(false)
4213       Записывает в bNewModeApplied значение true
4217   Если (!bNewModeApplied)
4219     Вызывает FSystemResolution::SetMonitorIndex(MonitorIndex)
4220     Вызывает FSystemResolution::RequestResolutionChange(ResolutionX, ResolutionY, FullScreenMode)
4223   Вызывает ToggleFullscreenDelegate.Broadcast(FullScreenMode != EWindowMode::Windowed)
4226 Возвращает true
```

<a id="sym-1328419"></a>

## UGameViewportClient::HandleSetResCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4229 · function

```
bool UGameViewportClient::HandleSetResCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 4229–4261

```
4231 Если (Viewport)
4233   Объявляет — int32 X=FCString::Atoi(Cmd);
4234   Объявляет — const TCHAR* CmdTemp = FCString::Strchr(Cmd,'x') ? FCString::Strchr(Cmd,'x')+1 : FCString::Strchr(Cmd,'X') ? FCString::Strchr(Cmd,'X')+1 : TEXT("");
4235   Объявляет — int32 Y=FCString::Atoi(CmdTemp);
4236   Записывает в Cmd значение CmdTemp
4237   Объявляет — EWindowMode::Type WindowMode = Viewport->GetWindowMode();
4239   Если (FCString::Strchr(Cmd,'w') || FCString::Strchr(Cmd,'W'))
4241     Если (FCString::Strchr(Cmd, 'f') || FCString::Strchr(Cmd, 'F'))
4243       Записывает в WindowMode значение EWindowMode::WindowedFullscreen
4245     Иначе
4247       Записывает в WindowMode значение EWindowMode::Windowed
4251   Иначе
4251     Если (FCString::Strchr(Cmd,'f') || FCString::Strchr(Cmd,'F'))
4253       Записывает в WindowMode значение EWindowMode::Fullscreen
4255   Если ( X && Y )
4257     Вызывает FSystemResolution::RequestResolutionChange(X, Y, WindowMode)
4260 Возвращает true
```

<a id="sym-1328420"></a>

## UGameViewportClient::HandleHighresScreenshotCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4263 · function

```
bool UGameViewportClient::HandleHighresScreenshotCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 4263–4273

```
4265 Если (Viewport)
4267   Если (GetHighResScreenshotConfig().ParseConsoleCommand(Cmd, Ar))
4269     Вызывает Viewport->TakeHighResScreenShot()
4272 Возвращает true
```

<a id="sym-1328421"></a>

## UGameViewportClient::HandleHighresScreenshotUICommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4275 · function

```
bool UGameViewportClient::HandleHighresScreenshotUICommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4275–4281

```
4280 Возвращает true
```

<a id="sym-1328422"></a>

## UGameViewportClient::HandleScreenshotCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4284 · function

```
bool UGameViewportClient::HandleScreenshotCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 4284–4307

```
4286 Если (Viewport)
4288   Объявляет — bool bShowUI = FParse::Command(&Cmd, TEXT("SHOWUI"));
4289   Объявляет — bool bAddFilenameSuffix = true;
4292   Объявляет — FString FileName;
4293   Записывает в bShowUI значение FParse::Param(Cmd, TEXT("showui")) || bShowUI
4294   Вызывает FParse::Value(Cmd, TEXT("filename="), FileName)
4296   Если (FParse::Param(Cmd, TEXT("nosuffix")))
4298     Записывает в bAddFilenameSuffix значение false
4301   Вызывает FScreenshotRequest::RequestScreenshot(FileName, bShowUI, bAddFilenameSuffix, Viewport->GetSceneHDREnabled())
4303   Записывает в GScreenshotResolutionX значение Viewport->GetRenderTargetTextureSizeXY().X
4304   Записывает в GScreenshotResolutionY значение Viewport->GetRenderTargetTextureSizeXY().Y
4306 Возвращает true
```

<a id="sym-1328423"></a>

## UGameViewportClient::HandleBugScreenshotwithHUDInfoCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4309 · function

```
bool UGameViewportClient::HandleBugScreenshotwithHUDInfoCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

Возвращает результат RequestBugScreenShot с аргументами Cmd, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4309–4312

```
4311 Возвращает RequestBugScreenShot(Cmd, true)
```

<a id="sym-1328424"></a>

## UGameViewportClient::HandleBugScreenshotCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4314 · function

```
bool UGameViewportClient::HandleBugScreenshotCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

Возвращает результат RequestBugScreenShot с аргументами Cmd, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4314–4317

```
4316 Возвращает RequestBugScreenShot(Cmd, false)
```

<a id="sym-1328425"></a>

## UGameViewportClient::HandleKillParticlesCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4319 · function

```
bool UGameViewportClient::HandleKillParticlesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST с фрагментами · строки 4319–4336

```
4322 Если ( !GIsEditor )
4324   Объявляет — extern ENGINE_API bool GIsAllowingParticles;
4326   Цикл — for( TObjectIterator<UParticleSystemComponent> It; It; ++It )
4328     Объявляет — UParticleSystemComponent* ParticleSystemComponent = *It;
4329     Вызывает ParticleSystemComponent->DeactivateSystem()
4330     Вызывает ParticleSystemComponent->KillParticlesForced()
4333   Записывает в GIsAllowingParticles значение false
4335 Возвращает true
```

<a id="sym-1328426"></a>

## UGameViewportClient::HandleForceSkelLODCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4338 · function

```
bool UGameViewportClient::HandleForceSkelLODCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 4338–4355

```
4340 Объявляет — int32 ForceLod = 0;
4341 Если (FParse::Value(Cmd,TEXT("LOD="),ForceLod))
4343   Операция — ForceLod++
4346 Цикл — for (TObjectIterator<USkeletalMeshComponent> It; It; ++It)
4348   Объявляет — USkeletalMeshComponent* SkelComp = *It;
4349   Если ( SkelComp->GetScene() == InWorld->Scene && !SkelComp->IsTemplate())
4351     Вызывает SkelComp->SetForcedLOD(ForceLod)
4354 Возвращает true
```

<a id="sym-1328427"></a>

## UGameViewportClient::HandleDisplayCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4357 · function

```
bool UGameViewportClient::HandleDisplayCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 4357–4384

```
4359 Объявляет — TCHAR ObjectName[256];
4360 Объявляет — TCHAR PropStr[256];
4361 Если ( FParse::Token(Cmd, ObjectName, UE_ARRAY_COUNT(ObjectName), true) && FParse::Token(Cmd, PropStr, UE_ARRAY_COUNT(PropStr), true) )
4364   Объявляет — UObject* Obj = FindFirstObject<UObject>(ObjectName, EFindFirstObjectOptions::NativeFirst, ELogVerbosity::Warning, TEXT("HandleDisplayCommand"));
4365   Если (Obj != nullptr)
4367     Объявляет — FName PropertyName(PropStr, FNAME_Find);
4368     Если (PropertyName != NAME_None && FindFProperty<FProperty>(Obj->GetClass(), PropertyName) != nullptr)
4370       Вызывает AddDebugDisplayProperty(Obj, nullptr, PropertyName)
4372     Иначе
4374       Вызывает Ar.Logf(TEXT("Property '%s' not found on object '%s'"), PropStr, *Obj->GetName())
4377   Иначе
4379     Вызывает Ar.Logf(TEXT("Object not found"))
4383 Возвращает true
```

<a id="sym-1328428"></a>

## UGameViewportClient::HandleDisplayAllCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4386 · function

```
bool UGameViewportClient::HandleDisplayAllCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 4386–4446

```
4388 Объявляет — TCHAR ClassName[256];
4389 Объявляет — TCHAR PropStr[256];
4390 Если (FParse::Token(Cmd, ClassName, UE_ARRAY_COUNT(ClassName), true))
4392   Объявляет — bool bValidClassToken = true;
4393   Объявляет — UClass* WithinClass = nullptr;
4395   Объявляет — FString ClassStr(ClassName);
4396   Объявляет — int32 DotIndex = ClassStr.Find(TEXT("."));
4397   Если (DotIndex != INDEX_NONE)
4400     Записывает в WithinClass значение FindFirstObject<UClass>(*ClassStr.Left(DotIndex), EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("HandleDisplayAllCommand"))
4401     Если (WithinClass == nullptr)
4403       Вызывает Ar.Logf(TEXT("Within class not found"))
4404       Записывает в bValidClassToken значение false
4406     Иначе
4408       Вызывает FCString::Strncpy(ClassName, *ClassStr.Right(ClassStr.Len() - DotIndex - 1), 256)
4409       Записывает в bValidClassToken значение FCString::Strlen(ClassName) > 0
4413   Если (bValidClassToken)
4415     Вызывает FParse::Token(Cmd, PropStr, UE_ARRAY_COUNT(PropStr), true)
4416     Объявляет — UClass* Cls = FindFirstObject<UClass>(ClassName, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("HandleDisplayAllCommand"));
4417     Если (Cls != nullptr)
4419       Объявляет — FName PropertyName(PropStr, FNAME_Find);
4420       Объявляет — FProperty* Prop = PropertyName != NAME_None ? FindFProperty<FProperty>(Cls, PropertyName) : nullptr;
4424       Цикл — for (TObjectIterator<UObject> It; It; ++It)
4426         Если (!GUObjectArray.IsDisregardForGC(*It))
4428           Выходит из ближайшего цикла или switch — break;
4430         Иначе
4430           Если (It->IsA(Cls) && !It->IsTemplate() && (WithinClass == nullptr || (It->GetOuter() != nullptr && It->GetOuter()->GetClass()->IsChildOf(WithinClass))))
4432             Вызывает AddDebugDisplayProperty(*It, nullptr, PropertyName, !Prop)
4435       Вызывает AddDebugDisplayProperty(Cls, WithinClass, PropertyName, !Prop)
4438     Иначе
4440       Вызывает Ar.Logf(TEXT("Object not found"))
4445 Возвращает true
```

<a id="sym-1328429"></a>

## UGameViewportClient::HandleDisplayAllLocationCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4448 · function

```
bool UGameViewportClient::HandleDisplayAllLocationCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 4448–4478

```
4450 Объявляет — TCHAR ClassName[256];
4451 Если (FParse::Token(Cmd, ClassName, UE_ARRAY_COUNT(ClassName), true))
4453   Объявляет — UClass* Cls = FindFirstObject<UClass>(ClassName, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("HandleDisplayAllLocationCommand"));
4454   Если (Cls != nullptr)
4458     Цикл — for (TObjectIterator<UObject> It(true); It; ++It)
4460       Если (!GUObjectArray.IsDisregardForGC(*It))
4462         Выходит из ближайшего цикла или switch — break;
4464       Иначе
4464         Если (It->IsA(Cls))
4466           Вызывает AddDebugDisplayProperty(*It, nullptr, NAME_Location, true)
4469     Вызывает AddDebugDisplayProperty(Cls, nullptr, NAME_Location, true)
4471   Иначе
4473     Вызывает Ar.Logf(TEXT("Object not found"))
4477 Возвращает true
```

<a id="sym-1328430"></a>

## UGameViewportClient::HandleDisplayAllRotationCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4480 · function

```
bool UGameViewportClient::HandleDisplayAllRotationCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 4480–4510

```
4482 Объявляет — TCHAR ClassName[256];
4483 Если (FParse::Token(Cmd, ClassName, UE_ARRAY_COUNT(ClassName), true))
4485   Объявляет — UClass* Cls = FindFirstObject<UClass>(ClassName, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("HandleDisplayAllRotationCommand"));
4486   Если (Cls != nullptr)
4490     Цикл — for (TObjectIterator<UObject> It(true); It; ++It)
4492       Если (!GUObjectArray.IsDisregardForGC(*It))
4494         Выходит из ближайшего цикла или switch — break;
4496       Иначе
4496         Если (It->IsA(Cls))
4498           Вызывает AddDebugDisplayProperty(*It, nullptr, NAME_Rotation, true)
4501     Вызывает AddDebugDisplayProperty(Cls, nullptr, NAME_Rotation, true)
4503   Иначе
4505     Вызывает Ar.Logf(TEXT("Object not found"))
4509 Возвращает true
```

<a id="sym-1328431"></a>

## UGameViewportClient::HandleDisplayClearCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4512 · function

```
bool UGameViewportClient::HandleDisplayClearCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 4512–4517

```
4514 Вызывает DebugProperties.Empty()
4516 Возвращает true
```

<a id="sym-1328432"></a>

## UGameViewportClient::HandleGetAllLocationCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4519 · function

```
bool UGameViewportClient::HandleGetAllLocationCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 4519–4545

```
4522 Объявляет — TCHAR ClassName[256];
4523 Объявляет — UClass* Class;
4525 Если (FParse::Token(Cmd, ClassName, UE_ARRAY_COUNT(ClassName), 1) && (Class = FindFirstObject<UClass>(ClassName, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("HandleGetAllLocationCommand"))) != nullptr)
4528   Объявляет — bool bShowPendingKills = FParse::Command(&Cmd, TEXT("SHOWPENDINGKILLS"));
4529   Объявляет — int32 cnt = 0;
4530   Цикл — for (TObjectIterator<AActor> It; It; ++It)
4532     Если ((bShowPendingKills || IsValid(*It)) && It->IsA(Class))
4534       Объявляет — FVector ActorLocation = It->GetActorLocation();
4535       Вызывает Ar.Logf(TEXT("%i) %s (%f, %f, %f)"), cnt++, *It->GetFullName(), ActorLocation.X, ActorLocation.Y, ActorLocation.Z)
4539 Иначе
4541   Вызывает Ar.Logf(TEXT("Unrecognized class %s"), ClassName)
4544 Возвращает true
```

<a id="sym-1328433"></a>

## UGameViewportClient::HandleGetAllRotationCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4547 · function

```
bool UGameViewportClient::HandleGetAllRotationCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 4547–4573

```
4550 Объявляет — TCHAR ClassName[256];
4551 Объявляет — UClass* Class;
4553 Если (FParse::Token(Cmd, ClassName, UE_ARRAY_COUNT(ClassName), 1) && (Class = FindFirstObject<UClass>(ClassName, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("HandleGetAllRotationCommand"))) != nullptr)
4556   Объявляет — bool bShowPendingKills = FParse::Command(&Cmd, TEXT("SHOWPENDINGKILLS"));
4557   Объявляет — int32 cnt = 0;
4558   Цикл — for (TObjectIterator<AActor> It; It; ++It)
4560     Если ((bShowPendingKills || IsValid(*It)) && It->IsA(Class))
4562       Объявляет — FRotator ActorRotation = It->GetActorRotation();
4563       Вызывает Ar.Logf(TEXT("%i) %s (%f, %f, %f)"), cnt++, *It->GetFullName(), ActorRotation.Yaw, ActorRotation.Pitch, ActorRotation.Roll)
4567 Иначе
4569   Вызывает Ar.Logf(TEXT("Unrecognized class %s"), ClassName)
4572 Возвращает true
```

<a id="sym-1328434"></a>

## UGameViewportClient::HandleTextureDefragCommand

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4575 · function

```
bool UGameViewportClient::HandleTextureDefragCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 4575–4580

```
4577 Объявляет — extern void appDefragmentTexturePool();
4578 Вызывает appDefragmentTexturePool()
4579 Возвращает true
```

<a id="sym-1328435"></a>

## UGameViewportClient::RequestBugScreenShot

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4582 · function

```
bool UGameViewportClient::RequestBugScreenShot(const TCHAR * Cmd,bool bDisplayHUDInfo)
```

AST · строки 4582–4626

```
4585 Объявляет — FString FileName = Cmd;
4588 Объявляет — bool bHDREnabled = (Viewport != NULL && Viewport->GetSceneHDREnabled());
4589 Объявляет — const TCHAR* ScreenshotExtension = bHDREnabled ? TEXT("exr") : TEXT("png");
4590 Если (FileName.Len() == 0)
4592   Записывает в FileName значение bHDREnabled ? TEXT("BugScreenShot.exr") : TEXT("BugScreenShot.png")
4596 Если (FileName.Contains(TEXT("/")) == false)
4599   Объявляет — const FString BaseFile = FString::Printf(TEXT("%s%s_"), *FPaths::BugItDir(), *FPaths::GetBaseFilename(FileName));
4602   Вызывает FFileHelper::GenerateNextBitmapFilename(BaseFile, ScreenshotExtension, FileName)
4605 Если (Viewport != NULL)
4607   Объявляет — UWorld* const ViewportWorld = GetWorld();
4608   Если (bDisplayHUDInfo && (ViewportWorld != nullptr))
4610     Цикл — for (FConstPlayerControllerIterator Iterator = ViewportWorld->GetPlayerControllerIterator(); Iterator; ++Iterator)
4612       Объявляет — APlayerController* PlayerController = Iterator->Get();
4613       Если (PlayerController && PlayerController->GetHUD())
4615         Вызывает PlayerController->GetHUD()->HandleBugScreenShot()
4620   Объявляет — const bool bShowUI = true;
4621   Объявляет — const bool bAddFilenameSuffix = false;
4622   Вызывает FScreenshotRequest::RequestScreenshot(FileName, true, bAddFilenameSuffix, bHDREnabled)
4625 Возвращает true
```

<a id="sym-1328436"></a>

## UGameViewportClient::HandleViewportStatCheckEnabled

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4628 · function

```
void UGameViewportClient::HandleViewportStatCheckEnabled(const TCHAR * InName,bool & bOutCurrentEnabled,bool & bOutOthersEnabled)
```

AST · строки 4628–4640

```
4631 Объявляет — const bool bEnabled = IsStatEnabled(InName);
4632 Если (GStatProcessingViewportClient == this && GEngine->GameViewport == this)
4634   Записывает в bOutCurrentEnabled значение bEnabled
4636 Иначе
4638   Обновляет bOutOthersEnabled операцией |= с bEnabled
```

<a id="sym-1328437"></a>

## UGameViewportClient::HandleViewportStatEnabled

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4642 · function

```
void UGameViewportClient::HandleViewportStatEnabled(const TCHAR * InName)
```

AST · строки 4642–4649

```
4645 Если (GStatProcessingViewportClient == this && GEngine->GameViewport == this)
4647   Вызывает SetStatEnabled(InName, true)
```

<a id="sym-1328438"></a>

## UGameViewportClient::HandleViewportStatDisabled

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4651 · function

```
void UGameViewportClient::HandleViewportStatDisabled(const TCHAR * InName)
```

AST · строки 4651–4658

```
4654 Если (GStatProcessingViewportClient == this && GEngine->GameViewport == this)
4656   Вызывает SetStatEnabled(InName, false)
```

<a id="sym-1328439"></a>

## UGameViewportClient::HandleViewportStatDisableAll

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4660 · function

```
void UGameViewportClient::HandleViewportStatDisableAll(const bool bInAnyViewport)
```

AST · строки 4660–4667

```
4663 Если (bInAnyViewport || (GStatProcessingViewportClient == this && GEngine->GameViewport == this))
4665   Вызывает SetStatEnabled(NULL, false, true)
```

<a id="sym-1328440"></a>

## UGameViewportClient::HandleRegularWindowMovedOrResized

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4669 · function

```
void UGameViewportClient::HandleRegularWindowMovedOrResized(TSharedRef<SWindow> InWindow)
```

AST · строки 4669–4694

```
4671 Если ((InWindow == GetWindow()) && Viewport)
4673   Объявляет — UGameEngine* const GameEngine = Cast<UGameEngine>(GEngine);
4674   Если (GameEngine)
4676     Объявляет — UGameUserSettings* const UserSettings = GameEngine->GetGameUserSettings();
4677     Если (UserSettings != nullptr)
4679       Объявляет — const FDisplayMetrics& DisplayMetrics = FSlateApplication::Get().GetCachedDisplayMetricsByRef();
4680       Объявляет — const int32 MonitorIndex = Viewport->GetCurrentMonitorIndex();
4681       Если (DisplayMetrics.MonitorInfo.IsValidIndex(MonitorIndex))
4683         Объявляет — const FString& DisplayID = DisplayMetrics.MonitorInfo[MonitorIndex].ID;
4684         Если (DisplayID != UserSettings->GetDisplayID())
4686           Вызывает UserSettings->SetDisplayProperties(DisplayID, MonitorIndex)
4688           Вызывает WindowDisplayChangedDelegate.Broadcast()
```

<a id="sym-1328441"></a>

## UGameViewportClient::HandleWindowDPIScaleChanged

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4696 · function

```
void UGameViewportClient::HandleWindowDPIScaleChanged(TSharedRef<SWindow> InWindow)
```

AST · строки 4696–4704

```
4698 Ветка препроцессора — #if WITH_EDITOR
4699   Если (InWindow == GetWindow())
4701     Вызывает RequestUpdateDPIScale()
```

<a id="sym-1328442"></a>

## UGameViewportClient::SetViewMode

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4706 · function

```
void UGameViewportClient::SetViewMode(EViewModeIndex ViewMode,FOutputDevice * Output)
```

AST · строки 4706–4775

```
4708 Записывает в ViewModeIndex значение ViewMode
4710 Если (ViewModeIndex == VMI_StationaryLightOverlap)
4712   Если (Output)
4714     Вызывает Output->Logf(TEXT("This view mode is currently not supported in game."))
4717   Записывает в ViewModeIndex значение VMI_Lit
4720 Если (FPlatformProperties::SupportsWindowedMode() == false)
4722   Если (ViewModeIndex == VMI_Unlit || ViewModeIndex == VMI_StationaryLightOverlap || ViewModeIndex == VMI_Lit_DetailLighting || ViewModeIndex == VMI_ReflectionOverride)
4727     Если (Output)
4729       Вызывает Output->Logf(TEXT("This view mode is currently not supported on consoles."))
4731     Записывает в ViewModeIndex значение VMI_Lit
4735 Ветка препроцессора — #if UE_BUILD_TEST || UE_BUILD_SHIPPING
4736   Если (Output)
4738     Вызывает Output->Logf(TEXT("Debug viewmodes not allowed in Test or Shipping builds."))
4740   Записывает в ViewModeIndex значение VMI_Lit
4741   Ветка препроцессора — #else
4743     Если ((ViewModeIndex != VMI_Lit && ViewModeIndex != VMI_ShaderComplexity) && !AllowDebugViewmodes())
4745       Если (Output)
4747         Вызывает Output->Logf(TEXT("Debug viewmodes not allowed on consoles by default.  See AllowDebugViewmodes()."))
4749       Записывает в ViewModeIndex значение VMI_Lit
4752     Если (!GRHISupportsRayTracing || !GRHISupportsRayTracingShaders)
4754       Если (ViewModeIndex == VMI_PathTracing)
4756         Если (Output)
4758           Вызывает Output->Logf(TEXT("Path Tracing view mode requires ray tracing support. It is not supported on this system."))
4760         Записывает в ViewModeIndex значение VMI_Lit
4763       Если (ViewModeIndex == VMI_RayTracingDebug)
4765         Если (Output)
4767           Вызывает Output->Logf(TEXT("Ray tracing view mode requires ray tracing support. It is not supported on this system."))
4769         Записывает в ViewModeIndex значение VMI_Lit
4774 Вызывает ApplyViewMode((EViewModeIndex)ViewModeIndex, true, EngineShowFlags)
```

<a id="sym-1328443"></a>

## UGameViewportClient::SetHardwareCursor

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4777 · function

```
bool UGameViewportClient::SetHardwareCursor(EMouseCursor::Type CursorShape,FName GameContentPath,FVector2D HotSpot)
```

AST · строки 4777–4819

```
4779 Объявляет — TSharedPtr<ICursor> PlatformCursor = FSlateApplication::Get().GetPlatformCursor();
4780 Если (!PlatformCursor)
4782   Возвращает false
4785 Объявляет — void* HardwareCursor = HardwareCursorCache.FindRef(GameContentPath);
4786 Если ( !HardwareCursor )
4789   Вызывает ensure(HotSpot.X >= 0.0f && HotSpot.X <= 1.0f)
4790   Вызывает ensure(HotSpot.Y >= 0.0f && HotSpot.Y <= 1.0f)
4791   Записывает в HotSpot.X значение FMath::Clamp(HotSpot.X, 0.0f, 1.0f)
4792   Записывает в HotSpot.Y значение FMath::Clamp(HotSpot.Y, 0.0f, 1.0f)
4795   Объявляет — FString CursorPath = FPaths::ProjectContentDir() / GameContentPath.ToString();
4796   Записывает в HardwareCursor значение PlatformCursor->CreateCursorFromFile(CursorPath, HotSpot)
4797   Если ( !HardwareCursor )
4800     Записывает в HardwareCursor значение LoadCursorFromPngs(*PlatformCursor, CursorPath, HotSpot)
4801     Если ( !HardwareCursor )
4803       Вызывает UE_LOGF(LogInit, Error, "Failed to load cursor '%ls'", *CursorPath)
4804       Возвращает false
4808   Вызывает HardwareCursorCache.Add(GameContentPath, HardwareCursor)
4811 Вызывает HardwareCursors.Add(CursorShape, HardwareCursor)
4813 Если ( bIsMouseOverClient )
4815   Вызывает PlatformCursor->SetTypeShape(CursorShape, HardwareCursor)
4818 Возвращает true
```

<a id="sym-1328444"></a>

## UGameViewportClient::IsSimulateInEditorViewport

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4821 · function

```
bool UGameViewportClient::IsSimulateInEditorViewport() const
```

AST · строки 4821–4826

```
4823 Объявляет — const FSceneViewport* GameViewport = GetGameViewport();
4825 Возвращает GameViewport ? GameViewport->GetPlayInEditorIsSimulate() : false
```

<a id="sym-1328445"></a>

## UGameViewportClient::GetUseMouseForTouch

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4828 · function

```
bool UGameViewportClient::GetUseMouseForTouch() const
```

AST · строки 4828–4835

```
4830 Ветка препроцессора — #if WITH_EDITOR
4831   Возвращает GetDefault<ULevelEditorPlaySettings>()->UseMouseForTouch || GetDefault<UInputSettings>()->bUseMouseForTouch
4832   Ветка препроцессора — #else
4833     Возвращает GetDefault<UInputSettings>()->bUseMouseForTouch
```

<a id="sym-1328446"></a>

## UGameViewportClient::LoadCursorFromPngs

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4837 · function

```
void * UGameViewportClient::LoadCursorFromPngs(ICursor & PlatformCursor,const FString & InPathToCursorWithoutExtension,FVector2D InHotSpot)
```

AST · строки 4837–4878

```
4839 Если (!PlatformCursor.IsCreateCursorFromRGBABufferSupported())
4841   Возвращает nullptr
4844 Объявляет — TArray<TSharedPtr<FPngFileData>> CursorPngFiles;
4845 Если (!LoadAvailableCursorPngs(CursorPngFiles, InPathToCursorWithoutExtension))
4847   Возвращает nullptr
4850 Вызывает check(CursorPngFiles.Num() > 0)
4851 Объявляет — TSharedPtr<FPngFileData> NearestCursor = CursorPngFiles[0];
4852 Объявляет — float PlatformScaleFactor = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(0, 0);
4853 Перебор — for (TSharedPtr<FPngFileData>& FileData : CursorPngFiles)
4855   Объявляет — const float NewDelta = FMath::Abs(FileData->ScaleFactor - PlatformScaleFactor);
4856   Если (NewDelta < FMath::Abs(NearestCursor->ScaleFactor - PlatformScaleFactor))
4858     Записывает в NearestCursor значение FileData
4862 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
4863 Объявляет — TSharedPtr<IImageWrapper>PngImageWrapper = ImageWrapperModule.CreateImageWrapper(EImageFormat::PNG);
4865 Если (PngImageWrapper.IsValid() && PngImageWrapper->SetCompressed(NearestCursor->FileData.GetData(), NearestCursor->FileData.Num()))
4867   Объявляет — TArray64<uint8> RawImageData;
4868   Если (PngImageWrapper->GetRaw(ERGBFormat::RGBA, 8, RawImageData))
4870     Объявляет — const int32 Width = PngImageWrapper->GetWidth();
4871     Объявляет — const int32 Height = PngImageWrapper->GetHeight();
4873     Возвращает PlatformCursor.CreateCursorFromRGBABuffer((FColor*) RawImageData.GetData(), Width, Height, InHotSpot)
4877 Возвращает nullptr
```

<a id="sym-1328447"></a>

## UGameViewportClient::AddDebugDisplayProperty

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4880 · function

```
void UGameViewportClient::AddDebugDisplayProperty(class UObject * Obj,TSubclassOf<class UObject> WithinClass,const FName & PropertyName,bool bSpecialProperty)
```

AST · строки 4880–4896

```
4883 Перебор — for (const FDebugDisplayProperty& Prop : DebugProperties)
4885   Если (Prop.Obj == Obj && Prop.PropertyName == PropertyName)
4887     Завершает вызов без значения
4891 Объявляет — FDebugDisplayProperty& NewProp = DebugProperties.AddDefaulted_GetRef();
4892 Записывает в NewProp.Obj значение Obj
4893 Записывает в NewProp.WithinClass значение WithinClass
4894 Записывает в NewProp.PropertyName значение PropertyName
4895 Записывает в NewProp.bSpecialProperty значение bSpecialProperty
```

<a id="sym-1328448"></a>

## UGameViewportClient::LoadAvailableCursorPngs

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4898 · function

```
bool UGameViewportClient::LoadAvailableCursorPngs(TArray<TSharedPtr<FPngFileData>> & Results,const FString & InPathToCursorWithoutExtension)
```

AST · строки 4898–4953

```
4900 Объявляет — FString CursorsWithSizeSearch = FPaths::GetCleanFilename(InPathToCursorWithoutExtension) + TEXT("*.png");
4902 Объявляет — TArray<FString> PngCursorFiles;
4903 Вызывает IFileManager::Get().FindFilesRecursive(PngCursorFiles, *FPaths::GetPath(InPathToCursorWithoutExtension), *CursorsWithSizeSearch, true, false, false)
4905 Объявляет — bool bFoundCursor = false;
4907 Перебор — for (const FString& FullCursorPath : PngCursorFiles)
4909   Объявляет — FString CursorFile = FPaths::GetBaseFilename(FullCursorPath);
4911   Объявляет — FString Dummy;
4912   Объявляет — FString ScaleFactorSection;
4913   Объявляет — FString ScaleFactor;
4915   Если (CursorFile.Split(TEXT("@"), &Dummy, &ScaleFactorSection, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
4917     Если (ScaleFactorSection.Split(TEXT("x"), &ScaleFactor, &Dummy) == false)
4919       Записывает в ScaleFactor значение ScaleFactorSection
4922   Иначе
4924     Записывает в ScaleFactor значение TEXT("1")
4927   Если (FCString::IsNumeric(*ScaleFactor) == false)
4929     Вызывает UE_LOGF(LogInit, Error, "Failed to load cursor '%ls', non-numeric characters in the scale factor.", *FullCursorPath)
4930     Переходит к следующей итерации — continue;
4933   Объявляет — TSharedPtr<FPngFileData> PngFileData = MakeShared<FPngFileData>();
4934   Записывает в PngFileData->FileName значение FullCursorPath
4935   Записывает в PngFileData->ScaleFactor значение FCString::Atof(*ScaleFactor)
4937   Если (FFileHelper::LoadFileToArray(PngFileData->FileData, *FullCursorPath, FILEREAD_Silent))
4939     Вызывает UE_LOGF(LogInit, Log, "Loading Cursor '%ls'.", *FullCursorPath)
4942   Вызывает Results.Add(PngFileData)
4944   Записывает в bFoundCursor значение true
4947 Вызывает Results.StableSort([](const TSharedPtr<FPngFileData>& InFirst, const TSharedPtr<FPngFileData>& InSecond) -> bool { return InFirst->ScaleFactor < InSecond->ScaleFactor; })
4952 Возвращает bFoundCursor
```

<a id="sym-1328449"></a>

## UGameViewportClient::LoadAvailableCursorPngs::__anon35194a510702

Source/Runtime/Engine/Private/GameViewportClient.cpp, строка 4948 · function

```
bool UGameViewportClient::LoadAvailableCursorPngs::__anon35194a510702(const TSharedPtr<FPngFileData>& InFirst, const TSharedPtr<FPngFileData>& InSecond)
```

Лямбда AST · строки 4948–4950

```
4947 Захват лямбды — []
4949 Возвращает InFirst->ScaleFactor < InSecond->ScaleFactor
```

<a id="sym-1328450"></a>

## GameplayStatics::GetActorOwnerFromWorldContextObject

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 69 · function

```
AActor * GameplayStatics::GetActorOwnerFromWorldContextObject(UObject * WorldContextObject)
```

AST · строки 69–76

```
71 Если (AActor* Actor = Cast<AActor>(WorldContextObject))
73   Возвращает Actor
75 Возвращает WorldContextObject->GetTypedOuter<AActor>()
```

<a id="sym-1328451"></a>

## GameplayStatics::GetActorOwnerFromWorldContextObject

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 77 · function

```
const AActor * GameplayStatics::GetActorOwnerFromWorldContextObject(const UObject * WorldContextObject)
```

AST · строки 77–84

```
79 Если (const AActor* Actor = Cast<const AActor>(WorldContextObject))
81   Возвращает Actor
83 Возвращает WorldContextObject->GetTypedOuter<AActor>()
```

<a id="sym-1328452"></a>

## FSaveGameHeader::FSaveGameHeader

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 116 · prototype

```
FSaveGameHeader::FSaveGameHeader()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328458)

<a id="sym-1328453"></a>

## FSaveGameHeader::FSaveGameHeader

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 117 · prototype

```
FSaveGameHeader::FSaveGameHeader(TSubclassOf<USaveGame> ObjectType)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328459)

<a id="sym-1328454"></a>

## FSaveGameHeader::Empty

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 119 · prototype

```
void FSaveGameHeader::Empty()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328460)

<a id="sym-1328455"></a>

## FSaveGameHeader::IsEmpty

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 120 · prototype

```
bool FSaveGameHeader::IsEmpty() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328461)

<a id="sym-1328456"></a>

## FSaveGameHeader::Read

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 122 · prototype

```
void FSaveGameHeader::Read(FMemoryReader & MemoryReader)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328462)

<a id="sym-1328457"></a>

## FSaveGameHeader::Write

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 123 · prototype

```
void FSaveGameHeader::Write(FMemoryWriter & MemoryWriter)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328463)

<a id="sym-1328458"></a>

## FSaveGameHeader::FSaveGameHeader

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 134 · function

```
FSaveGameHeader::FSaveGameHeader()
```

AST · строки 134–138

```
135 Инициализирует — : FileTypeTag(0) , SaveGameFileVersion(0) , CustomVersionFormat(static_cast<int32>(ECustomVersionSerializationFormat::Unknown))
138 Пустое тело функции.
```

<a id="sym-1328459"></a>

## FSaveGameHeader::FSaveGameHeader

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 140 · function

```
FSaveGameHeader::FSaveGameHeader(TSubclassOf<USaveGame> ObjectType)
```

AST · строки 140–148

```
141 Инициализирует — : FileTypeTag(UE_SAVEGAME_FILE_TYPE_TAG) , SaveGameFileVersion(FSaveGameFileVersion::LatestVersion) , PackageFileUEVersion(GPackageFileUEVersion) , SavedEngineVersion(FEngineVersion::Current()) , CustomVersionFormat(static_cast<int32>(ECustomVersionSerializationFormat::Latest)) , CustomVersions(FCurrentCustomVersions::GetAll()) , SaveGameClassName(ObjectType->GetPathName())
148 Пустое тело функции.
```

<a id="sym-1328460"></a>

## FSaveGameHeader::Empty

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 150 · function

```
void FSaveGameHeader::Empty()
```

AST · строки 150–159

```
152 Записывает в FileTypeTag значение 0
153 Записывает в SaveGameFileVersion значение 0
154 Вызывает PackageFileUEVersion.Reset()
155 Вызывает SavedEngineVersion.Empty()
156 Записывает в CustomVersionFormat значение (int32)ECustomVersionSerializationFormat::Unknown
157 Вызывает CustomVersions.Empty()
158 Вызывает SaveGameClassName.Empty()
```

<a id="sym-1328461"></a>

## FSaveGameHeader::IsEmpty

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 161 · function

```
bool FSaveGameHeader::IsEmpty() const
```

AST · строки 161–164

```
163 Возвращает (FileTypeTag == 0)
```

<a id="sym-1328462"></a>

## FSaveGameHeader::Read

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 166 · function

```
void FSaveGameHeader::Read(FMemoryReader & MemoryReader)
```

AST · строки 166–217

```
168 Вызывает Empty()
170 Операция — MemoryReader << FileTypeTag
172 Если (FileTypeTag != UE_SAVEGAME_FILE_TYPE_TAG)
176   Вызывает MemoryReader.Seek(0)
177   Записывает в SaveGameFileVersion значение FSaveGameFileVersion::InitialVersion
179 Иначе
182   Операция — MemoryReader << SaveGameFileVersion
185   Если (SaveGameFileVersion >= FSaveGameFileVersion::PackageFileSummaryVersionChange)
187     Операция — MemoryReader << PackageFileUEVersion
189   Иначе
191     Объявляет — int32 OldUe4Version;
192     Операция — MemoryReader << OldUe4Version
194     Записывает в PackageFileUEVersion значение FPackageFileVersion::CreateUE4Version(OldUe4Version)
197   Операция — MemoryReader << SavedEngineVersion
199   Вызывает MemoryReader.SetUEVer(PackageFileUEVersion)
200   Вызывает MemoryReader.SetEngineVer(SavedEngineVersion)
202   Если (SaveGameFileVersion >= FSaveGameFileVersion::AddedCustomVersions)
204     Операция — MemoryReader << CustomVersionFormat
206     Вызывает CustomVersions.Serialize(MemoryReader, static_cast<ECustomVersionSerializationFormat>(CustomVersionFormat))
207     Вызывает MemoryReader.SetCustomVersions(CustomVersions)
216 Операция — MemoryReader << SaveGameClassName
```

<a id="sym-1328463"></a>

## FSaveGameHeader::Write

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 219 · function

```
void FSaveGameHeader::Write(FMemoryWriter & MemoryWriter)
```

AST · строки 219–238

```
223 Операция — MemoryWriter << FileTypeTag
226 Операция — MemoryWriter << SaveGameFileVersion
229 Операция — MemoryWriter << PackageFileUEVersion
230 Операция — MemoryWriter << SavedEngineVersion
233 Операция — MemoryWriter << CustomVersionFormat
234 Вызывает CustomVersions.Serialize(MemoryWriter, static_cast<ECustomVersionSerializationFormat>(CustomVersionFormat))
237 Операция — MemoryWriter << SaveGameClassName
```

<a id="sym-1328464"></a>

## UGameplayStatics::UGameplayStatics

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 243 · function

```
UGameplayStatics::UGameplayStatics(const FObjectInitializer & ObjectInitializer)
```

AST · строки 243–246

```
244 Инициализирует — : Super(ObjectInitializer)
245 Пустое тело функции.
```

<a id="sym-1328465"></a>

## UGameplayStatics::GetGameInstance

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 248 · function

```
class:UGameInstance * UGameplayStatics::GetGameInstance(const UObject * WorldContextObject)
```

AST · строки 248–252

```
250 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
251 Возвращает World ? World->GetGameInstance() : nullptr
```

<a id="sym-1328466"></a>

## UGameplayStatics::GetNumPlayerStates

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 254 · function

```
int32 UGameplayStatics::GetNumPlayerStates(const UObject * WorldContextObject)
```

AST · строки 254–264

```
256 Объявляет — AGameStateBase* GameState = GetGameState(WorldContextObject);
258 Если (GameState)
260   Возвращает GameState->PlayerArray.Num()
263 Возвращает 0
```

<a id="sym-1328467"></a>

## UGameplayStatics::GetPlayerState

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 266 · function

```
class:APlayerState * UGameplayStatics::GetPlayerState(const UObject * WorldContextObject,int32 PlayerStateIndex)
```

AST · строки 266–276

```
268 Объявляет — AGameStateBase* GameState = GetGameState(WorldContextObject);
270 Если (GameState && GameState->PlayerArray.IsValidIndex(PlayerStateIndex))
272   Возвращает GameState->PlayerArray[PlayerStateIndex]
275 Возвращает nullptr
```

<a id="sym-1328468"></a>

## UGameplayStatics::GetPlayerStateFromUniqueNetId

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 278 · function

```
class:APlayerState * UGameplayStatics::GetPlayerStateFromUniqueNetId(const UObject * WorldContextObject,const FUniqueNetIdRepl & UniqueId)
```

AST · строки 278–288

```
280 Объявляет — AGameStateBase* GameState = GetGameState(WorldContextObject);
282 Если (GameState)
284   Возвращает GameState->GetPlayerStateFromUniqueNetId(UniqueId)
287 Возвращает nullptr
```

<a id="sym-1328469"></a>

## UGameplayStatics::GetNumPlayerControllers

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 290 · function

```
int32 UGameplayStatics::GetNumPlayerControllers(const UObject * WorldContextObject)
```

AST · строки 290–297

```
292 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
294   Возвращает World->GetNumPlayerControllers()
296 Возвращает 0
```

<a id="sym-1328470"></a>

## UGameplayStatics::GetNumLocalPlayerControllers

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 299 · function

```
int32 UGameplayStatics::GetNumLocalPlayerControllers(const UObject * WorldContextObject)
```

AST · строки 299–317

```
301 Объявляет — int32 Count = 0;
302 Объявляет — UGameInstance* GameInstance = GetGameInstance(WorldContextObject);
305 Если (GameInstance)
307   Объявляет — const TArray<ULocalPlayer*>& LocalPlayers = GameInstance->GetLocalPlayers();
308   Перебор — for (ULocalPlayer* LocalPlayer : LocalPlayers)
310     Если (APlayerController* PC = LocalPlayer->PlayerController)
312       Операция — Count++
316 Возвращает Count
```

<a id="sym-1328471"></a>

## UGameplayStatics::GetPlayerController

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 319 · function

```
class:APlayerController * UGameplayStatics::GetPlayerController(const UObject * WorldContextObject,int32 PlayerIndex)
```

AST · строки 319–388

```
325 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
327 Если (!World)
329   Возвращает nullptr
333 Объявляет — UGameInstance* GameInstance = World->GetGameInstance();
334 Объявляет — const bool bUseGameInstance = GameInstance && GameInstance->GetWorld() == World;
336 Объявляет — int32 Index = 0;
337 Если (bUseGameInstance)
339   Объявляет — const TArray<ULocalPlayer*>& LocalPlayers = GameInstance->GetLocalPlayers();
340   Перебор — for (ULocalPlayer* LocalPlayer : LocalPlayers)
343     Если (APlayerController* PC = LocalPlayer->PlayerController)
345       Если (Index == PlayerIndex)
347         Возвращает PC
349       Операция — Index++
355 Объявляет — AGameStateBase* GameState = World->GetGameState();
356 Если (GameState)
358   Перебор — for (APlayerState* PlayerState : GameState->PlayerArray)
361     Объявляет — APlayerController* PC = PlayerState ? PlayerState->GetPlayerController() : nullptr;
362     Если (PC && !(bUseGameInstance && PC->GetLocalPlayer()))
364       Если (Index == PlayerIndex)
366         Возвращает PC
368       Операция — Index++
374 Если (Index == 0)
376   Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
378     Объявляет — APlayerController* PlayerController = Iterator->Get();
379     Если (Index == PlayerIndex)
381       Возвращает PlayerController
383     Операция — Index++
387 Возвращает nullptr
```

<a id="sym-1328472"></a>

## UGameplayStatics::GetPlayerControllerFromID

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 390 · function

```
APlayerController * UGameplayStatics::GetPlayerControllerFromID(const UObject * WorldContextObject,int32 ControllerID)
```

AST · строки 390–393

```
392 Возвращает GetPlayerControllerFromPlatformUser(WorldContextObject, FGenericPlatformMisc::GetPlatformUserForUserIndex(ControllerID))
```

<a id="sym-1328473"></a>

## UGameplayStatics::GetPlayerControllerFromPlatformUser

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 395 · function

```
APlayerController * UGameplayStatics::GetPlayerControllerFromPlatformUser(const UObject * WorldContextObject,FPlatformUserId UserId)
```

AST · строки 395–410

```
397 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
399   Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
401     Объявляет — APlayerController* PlayerController = Iterator->Get();
402     Объявляет — FPlatformUserId PlayerControllerUserID = PlayerController->GetPlatformUserId();
403     Если (PlayerControllerUserID.IsValid() && PlayerControllerUserID == UserId)
405       Возвращает PlayerController
409 Возвращает nullptr
```

<a id="sym-1328474"></a>

## UGameplayStatics::GetPlayerCharacter

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 412 · function

```
ACharacter * UGameplayStatics::GetPlayerCharacter(const UObject * WorldContextObject,int32 PlayerIndex)
```

AST · строки 412–416

```
414 Объявляет — APlayerController* PC = GetPlayerController(WorldContextObject, PlayerIndex);
415 Возвращает PC ? Cast<ACharacter>(PC->GetPawn()) : nullptr
```

<a id="sym-1328475"></a>

## UGameplayStatics::GetPlayerPawn

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 418 · function

```
APawn * UGameplayStatics::GetPlayerPawn(const UObject * WorldContextObject,int32 PlayerIndex)
```

AST · строки 418–422

```
420 Объявляет — APlayerController* PC = GetPlayerController(WorldContextObject, PlayerIndex);
421 Возвращает PC ? PC->GetPawnOrSpectator() : nullptr
```

<a id="sym-1328476"></a>

## UGameplayStatics::GetPlayerCameraManager

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 424 · function

```
APlayerCameraManager * UGameplayStatics::GetPlayerCameraManager(const UObject * WorldContextObject,int32 PlayerIndex)
```

AST · строки 424–428

```
426 Объявляет — APlayerController* const PC = GetPlayerController(WorldContextObject, PlayerIndex);
427 Возвращает PC ? PC->PlayerCameraManager : nullptr
```

<a id="sym-1328477"></a>

## UGameplayStatics::IsAnyLocalPlayerCameraWithinRange

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 430 · function

```
bool UGameplayStatics::IsAnyLocalPlayerCameraWithinRange(const UObject * WorldContextObject,const FVector & Location,float MaximumRange)
```

AST · строки 430–465

```
432 Если (!GEngine || IsRunningDedicatedServer())
434   Возвращает false
437 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
438 Если (!World)
440   Возвращает false
443 Объявляет — const float MaximumRangeSq = MaximumRange * MaximumRange;
445 Цикл — for (FConstPlayerControllerIterator PlayerControllerIterator = World->GetPlayerControllerIterator(); PlayerControllerIterator; ++PlayerControllerIterator)
449   Объявляет — const APlayerController* PlayerController = PlayerControllerIterator->Get();
450   Если (!PlayerController || !PlayerController->IsLocalController())
452     Переходит к следующей итерации — continue;
455   Если (const APlayerCameraManager* PlayerCameraManager = PlayerController->PlayerCameraManager)
457     Если (FVector::DistSquared(PlayerCameraManager->GetCameraLocation(), Location) <= MaximumRangeSq)
459       Возвращает true
464 Возвращает false
```

<a id="sym-1328478"></a>

## UGameplayStatics::CreatePlayer

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 467 · function

```
APlayerController * UGameplayStatics::CreatePlayer(const UObject * WorldContextObject,int32 ControllerId,bool bSpawnPlayerController)
```

AST · строки 467–470

```
469 Возвращает CreatePlayerFromPlatformUser(WorldContextObject, FGenericPlatformMisc::GetPlatformUserForUserIndex(ControllerId), bSpawnPlayerController)
```

<a id="sym-1328479"></a>

## UGameplayStatics::CreatePlayerFromPlatformUser

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 472 · function

```
APlayerController * UGameplayStatics::CreatePlayerFromPlatformUser(const UObject * WorldContextObject,FPlatformUserId UserId,bool bSpawnPlayerController)
```

AST · строки 472–485

```
474 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
475 Объявляет — FString Error;
477 Объявляет — ULocalPlayer* LocalPlayer = World ? World->GetGameInstance()->CreateLocalPlayer(UserId, Error, bSpawnPlayerController) : nullptr;
479 Если (Error.Len() > 0)
481   Вызывает UE_LOGF(LogPlayerManagement, Error, "Failed to Create Player: %ls", *Error)
484 Возвращает (LocalPlayer ? LocalPlayer->PlayerController : nullptr)
```

<a id="sym-1328480"></a>

## UGameplayStatics::RemovePlayer

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 487 · function

```
void UGameplayStatics::RemovePlayer(APlayerController * PlayerController,bool bDestroyPawn)
```

AST · строки 487–503

```
489 Если (PlayerController)
491   Если (UWorld* World = PlayerController->GetWorld())
493     Если (ULocalPlayer* LocalPlayer = PlayerController->GetLocalPlayer())
495       Объявляет — APawn* PlayerPawn = (bDestroyPawn ? PlayerController->GetPawn().Get() : nullptr);
496       Если (World->GetGameInstance()->RemoveLocalPlayer(LocalPlayer) && PlayerPawn)
498         Вызывает PlayerPawn->Destroy()
```

<a id="sym-1328481"></a>

## UGameplayStatics::GetPlayerControllerID

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 505 · function

```
int32 UGameplayStatics::GetPlayerControllerID(APlayerController * PlayerController)
```

AST · строки 505–509

```
507 Объявляет — FPlatformUserId UserID = PlayerController ? PlayerController->GetPlatformUserId() : PLATFORMUSERID_NONE;
508 Возвращает FGenericPlatformMisc::GetUserIndexForPlatformUser(UserID)
```

<a id="sym-1328482"></a>

## UGameplayStatics::SetPlayerControllerID

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 511 · function

```
void UGameplayStatics::SetPlayerControllerID(APlayerController * PlayerController,int32 ControllerId)
```

AST · строки 511–514

```
513 Вызывает SetPlayerPlatformUserId(PlayerController, FPlatformMisc::GetPlatformUserForUserIndex(ControllerId))
```

<a id="sym-1328483"></a>

## UGameplayStatics::SetPlayerPlatformUserId

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 516 · function

```
void UGameplayStatics::SetPlayerPlatformUserId(APlayerController * PlayerController,FPlatformUserId UserId)
```

AST · строки 516–525

```
518 Если (PlayerController)
520   Если (ULocalPlayer* LocalPlayer = PlayerController->GetLocalPlayer())
522     Вызывает LocalPlayer->SetPlatformUserId(UserId)
```

<a id="sym-1328484"></a>

## UGameplayStatics::GetGameMode

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 527 · function

```
AGameModeBase * UGameplayStatics::GetGameMode(const UObject * WorldContextObject)
```

AST · строки 527–531

```
529 Объявляет — UWorld* const World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
530 Возвращает World ? World->GetAuthGameMode() : NULL
```

<a id="sym-1328485"></a>

## UGameplayStatics::GetGameState

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 533 · function

```
AGameStateBase * UGameplayStatics::GetGameState(const UObject * WorldContextObject)
```

AST · строки 533–537

```
535 Объявляет — UWorld* const World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
536 Возвращает World ? World->GetGameState() : nullptr
```

<a id="sym-1328486"></a>

## UGameplayStatics::GetObjectClass

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 539 · function

```
class:UClass * UGameplayStatics::GetObjectClass(const UObject * Object)
```

AST · строки 539–542

```
541 Возвращает Object ? Object->GetClass() : nullptr
```

<a id="sym-1328487"></a>

## UGameplayStatics::ObjectIsA

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 544 · function

```
bool UGameplayStatics::ObjectIsA(const UObject * Object,TSubclassOf<UObject> ObjectClass)
```

AST · строки 544–547

```
546 Возвращает (Object && ObjectClass) ? Object->IsA(ObjectClass) : false
```

<a id="sym-1328488"></a>

## UGameplayStatics::GetGlobalTimeDilation

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 549 · function

```
float UGameplayStatics::GetGlobalTimeDilation(const UObject * WorldContextObject)
```

AST · строки 549–553

```
551 Объявляет — UWorld* const World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
552 Возвращает World ? World->GetWorldSettings()->TimeDilation : 1.f
```

<a id="sym-1328489"></a>

## UGameplayStatics::SetGlobalTimeDilation

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 555 · function

```
void UGameplayStatics::SetGlobalTimeDilation(const UObject * WorldContextObject,float TimeDilation)
```

AST · строки 555–570

```
557 Объявляет — UWorld* const World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
558 Если (World != nullptr)
560   Объявляет — AWorldSettings* const WorldSettings = World->GetWorldSettings();
561   Если (WorldSettings != nullptr)
563     Объявляет — float const ActualTimeDilation = WorldSettings->SetTimeDilation(TimeDilation);
564     Если (TimeDilation != ActualTimeDilation)
566       Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "Time Dilation must be between %f and %f.  Clamped value to that range.", WorldSettings->MinGlobalTimeDilation, WorldSettings->MaxGlobalTimeDilation)
```

<a id="sym-1328490"></a>

## UGameplayStatics::SetGamePaused

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 572 · function

```
bool UGameplayStatics::SetGamePaused(const UObject * WorldContextObject,bool bPaused)
```

AST · строки 572–577

```
574 Объявляет — UGameInstance* const GameInstance = GetGameInstance( WorldContextObject );
575 Объявляет — APlayerController* const PC = GameInstance ? GameInstance->GetFirstLocalPlayerController() : nullptr;
576 Возвращает PC ? PC->SetPause(bPaused) : false
```

<a id="sym-1328491"></a>

## UGameplayStatics::IsGamePaused

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 579 · function

```
bool UGameplayStatics::IsGamePaused(const UObject * WorldContextObject)
```

AST · строки 579–583

```
581 Объявляет — UWorld* const World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
582 Возвращает World ? World->IsPaused() : false
```

<a id="sym-1328492"></a>

## UGameplayStatics::SetForceDisableSplitscreen

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 585 · function

```
void UGameplayStatics::SetForceDisableSplitscreen(const UObject * WorldContextObject,bool bDisable)
```

AST · строки 585–596

```
587 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
588 Если (World)
590   Объявляет — UGameViewportClient* GameViewportClient = World->GetGameViewport();
591   Если (GameViewportClient)
593     Вызывает GameViewportClient->SetForceDisableSplitscreen(bDisable)
```

<a id="sym-1328493"></a>

## UGameplayStatics::IsSplitscreenForceDisabled

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 598 · function

```
bool UGameplayStatics::IsSplitscreenForceDisabled(const UObject * WorldContextObject)
```

AST · строки 598–610

```
600 Объявляет — UWorld* const World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
601 Если (World)
603   Объявляет — UGameViewportClient* GameViewportClient = World->GetGameViewport();
604   Если (GameViewportClient)
606     Возвращает GameViewportClient->IsSplitscreenForceDisabled()
609 Возвращает false
```

<a id="sym-1328494"></a>

## UGameplayStatics::SetEnableWorldRendering

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 612 · function

```
void UGameplayStatics::SetEnableWorldRendering(const UObject * WorldContextObject,bool bEnable)
```

AST · строки 612–623

```
614 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
615 Если (World)
617   Объявляет — UGameViewportClient* GameViewportClient = World->GetGameViewport();
618   Если (GameViewportClient)
620     Записывает в GameViewportClient->bDisableWorldRendering значение !bEnable
```

<a id="sym-1328495"></a>

## UGameplayStatics::GetEnableWorldRendering

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 625 · function

```
bool UGameplayStatics::GetEnableWorldRendering(const UObject * WorldContextObject)
```

AST · строки 625–638

```
627 Объявляет — UWorld* const World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
628 Если (World)
630   Объявляет — UGameViewportClient* const GameViewportClient = World->GetGameViewport();
631   Если (GameViewportClient)
633     Возвращает !GameViewportClient->bDisableWorldRendering
637 Возвращает false
```

<a id="sym-1328496"></a>

## UGameplayStatics::GetViewportMouseCaptureMode

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 640 · function

```
EMouseCaptureMode UGameplayStatics::GetViewportMouseCaptureMode(const UObject * WorldContextObject)
```

AST · строки 640–653

```
642 Объявляет — UWorld* const World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
643 Если (World)
645   Объявляет — UGameViewportClient* const GameViewportClient = World->GetGameViewport();
646   Если (GameViewportClient)
648     Возвращает GameViewportClient->GetMouseCaptureMode()
652 Возвращает EMouseCaptureMode::NoCapture
```

<a id="sym-1328497"></a>

## UGameplayStatics::SetViewportMouseCaptureMode

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 655 · function

```
void UGameplayStatics::SetViewportMouseCaptureMode(const UObject * WorldContextObject,const EMouseCaptureMode MouseCaptureMode)
```

AST · строки 655–666

```
657 Объявляет — UWorld* const World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
658 Если (World)
660   Объявляет — UGameViewportClient* const GameViewportClient = World->GetGameViewport();
661   Если (GameViewportClient)
663     Вызывает GameViewportClient->SetMouseCaptureMode(MouseCaptureMode)
```

<a id="sym-1328498"></a>

## ComponentIsDamageableFrom

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 669 · function

```
bool ComponentIsDamageableFrom(UPrimitiveComponent * VictimComp,FVector const & Origin,AActor const * IgnoredActor,const TArray<AActor * > & IgnoreActors,ECollisionChannel TraceChannel,FHitResult & OutHitResult)
```

AST · строки 669–719

```
671 Объявляет — FCollisionQueryParams LineParams(SCENE_QUERY_STAT(ComponentIsVisibleFrom), true, IgnoredActor);
672 Вызывает LineParams.AddIgnoredActors( IgnoreActors )
675 Объявляет — UWorld* const World = VictimComp->GetWorld();
676 Вызывает check(World)
678 Объявляет — FVector const TraceEnd = VictimComp->Bounds.Origin;
679 Объявляет — FVector TraceStart = Origin;
680 Если (Origin == TraceEnd)
683   Обновляет TraceStart.Z операцией += с 0.01f
687 Если (TraceChannel != ECollisionChannel::ECC_MAX)
689   Объявляет — bool const bHadBlockingHit = World->LineTraceSingleByChannel(OutHitResult, TraceStart, TraceEnd, TraceChannel, LineParams);
693   Если (bHadBlockingHit)
695     Если (OutHitResult.Component == VictimComp)
698       Возвращает true
700     Иначе
703       Вызывает UE_LOGF(LogDamage, Log, "Radial Damage to %ls blocked by %ls (%ls)", *GetNameSafe(VictimComp), *OutHitResult.GetHitObjectHandle().GetName(), *GetNameSafe(OutHitResult.Component.Get()))
704       Возвращает false
708 Иначе
710   Вызывает UE_LOGF(LogDamage, Warning, "ECollisionChannel::ECC_MAX is not valid! No falloff is added to damage")
715 Объявляет — FVector const FakeHitLoc = VictimComp->GetComponentLocation();
716 Объявляет — FVector const FakeHitNorm = (Origin - FakeHitLoc).GetSafeNormal();
717 Записывает в OutHitResult значение FHitResult(VictimComp->GetOwner(), VictimComp, FakeHitLoc, FakeHitNorm)
718 Возвращает true
```

<a id="sym-1328499"></a>

## UGameplayStatics::ApplyRadialDamage

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 721 · function

```
bool UGameplayStatics::ApplyRadialDamage(const UObject * WorldContextObject,float BaseDamage,const FVector & Origin,float DamageRadius,TSubclassOf<UDamageType> DamageTypeClass,const TArray<AActor * > & IgnoreActors,AActor * DamageCauser,AController * InstigatedByController,bool bDoFullDamage,ECollisionChannel DamagePreventionChannel)
```

AST · строки 721–725

```
723 Объявляет — float DamageFalloff = bDoFullDamage ? 0.f : 1.f;
724 Возвращает ApplyRadialDamageWithFalloff(WorldContextObject, BaseDamage, 0.f, Origin, 0.f, DamageRadius, DamageFalloff, DamageTypeClass, IgnoreActors, DamageCauser, InstigatedByController, DamagePreventionChannel)
```

<a id="sym-1328500"></a>

## UGameplayStatics::ApplyRadialDamageWithFalloff

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 727 · function

```
bool UGameplayStatics::ApplyRadialDamageWithFalloff(const UObject * WorldContextObject,float BaseDamage,float MinimumDamage,const FVector & Origin,float DamageInnerRadius,float DamageOuterRadius,float DamageFalloff,TSubclassOf<class UDamageType> DamageTypeClass,const TArray<AActor * > & IgnoreActors,AActor * DamageCauser,AController * InstigatedByController,ECollisionChannel DamagePreventionChannel)
```

AST · строки 727–786

```
729 Объявляет — FCollisionQueryParams SphereParams(SCENE_QUERY_STAT(ApplyRadialDamage), false, DamageCauser);
731 Вызывает SphereParams.AddIgnoredActors(IgnoreActors)
734 Объявляет — TArray<FOverlapResult> Overlaps;
735 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
737   Вызывает World->OverlapMultiByObjectType(Overlaps, Origin, FQuat::Identity, FCollisionObjectQueryParams(FCollisionObjectQueryParams::InitType::AllDynamicObjects), FCollisionShape::MakeSphere(DamageOuterRadius), SphereParams)
741 Объявляет — TMap<AActor*, TArray<FHitResult> > OverlapComponentMap;
742 Перебор — for (const FOverlapResult& Overlap : Overlaps)
744   Объявляет — AActor* const OverlapActor = Overlap.OverlapObjectHandle.FetchActor();
746   Если (OverlapActor && OverlapActor->CanBeDamaged() && OverlapActor != DamageCauser && Overlap.Component.IsValid())
751     Объявляет — FHitResult Hit;
752     Если (ComponentIsDamageableFrom(Overlap.Component.Get(), Origin, DamageCauser, IgnoreActors, DamagePreventionChannel, Hit))
754       Объявляет — TArray<FHitResult>& HitList = OverlapComponentMap.FindOrAdd(OverlapActor);
755       Вызывает HitList.Add(Hit)
760 Объявляет — bool bAppliedDamage = false;
762 Если (OverlapComponentMap.Num() > 0)
765   Объявляет — TSubclassOf<UDamageType> const ValidDamageTypeClass = DamageTypeClass ? DamageTypeClass : TSubclassOf<UDamageType>(UDamageType::StaticClass());
767   Объявляет — FRadialDamageEvent DmgEvent;
768   Записывает в DmgEvent.DamageTypeClass значение ValidDamageTypeClass
769   Записывает в DmgEvent.Origin значение Origin
770   Записывает в DmgEvent.Params значение FRadialDamageParams(BaseDamage, MinimumDamage, DamageInnerRadius, DamageOuterRadius, DamageFalloff)
773   Цикл — for (TMap<AActor*, TArray<FHitResult> >::TIterator It(OverlapComponentMap); It; ++It)
775     Объявляет — AActor* const Victim = It.Key();
776     Объявляет — TArray<FHitResult> const& ComponentHits = It.Value();
777     Записывает в DmgEvent.ComponentHits значение ComponentHits
779     Вызывает Victim->TakeDamage(BaseDamage, DmgEvent, InstigatedByController, DamageCauser)
781     Записывает в bAppliedDamage значение true
785 Возвращает bAppliedDamage
```

<a id="sym-1328501"></a>

## UGameplayStatics::ApplyPointDamage

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 788 · function

```
float UGameplayStatics::ApplyPointDamage(AActor * DamagedActor,float BaseDamage,FVector const & HitFromDirection,FHitResult const & HitInfo,AController * EventInstigator,AActor * DamageCauser,TSubclassOf<UDamageType> DamageTypeClass)
```

AST · строки 788–800

```
790 Если (DamagedActor && BaseDamage != 0.f)
793   Объявляет — TSubclassOf<UDamageType> const ValidDamageTypeClass = DamageTypeClass ? DamageTypeClass : TSubclassOf<UDamageType>(UDamageType::StaticClass());
794   Объявляет — FPointDamageEvent PointDamageEvent(BaseDamage, HitInfo, HitFromDirection, ValidDamageTypeClass);
796   Возвращает DamagedActor->TakeDamage(BaseDamage, PointDamageEvent, EventInstigator, DamageCauser)
799 Возвращает 0.f
```

<a id="sym-1328502"></a>

## UGameplayStatics::ApplyDamage

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 802 · function

```
float UGameplayStatics::ApplyDamage(AActor * DamagedActor,float BaseDamage,AController * EventInstigator,AActor * DamageCauser,TSubclassOf<UDamageType> DamageTypeClass)
```

AST · строки 802–814

```
804 Если ( DamagedActor && (BaseDamage != 0.f) )
807   Объявляет — TSubclassOf<UDamageType> const ValidDamageTypeClass = DamageTypeClass ? DamageTypeClass : TSubclassOf<UDamageType>(UDamageType::StaticClass());
808   Объявляет — FDamageEvent DamageEvent(ValidDamageTypeClass);
810   Возвращает DamagedActor->TakeDamage(BaseDamage, DamageEvent, EventInstigator, DamageCauser)
813 Возвращает 0.f
```

<a id="sym-1328503"></a>

## UGameplayStatics::SpawnObject

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 816 · function

```
UObject * UGameplayStatics::SpawnObject(TSubclassOf<UObject> ObjectClass,UObject * Outer)
```

AST · строки 816–837

```
818 Если (*ObjectClass == nullptr)
820   Вызывает UE_LOGF(LogScript, Warning, "UGameplayStatics::SpawnObject no class specified")
821   Возвращает nullptr
824 Если (!Outer)
826   Вызывает UE_LOGF(LogScript, Warning, "UGameplayStatics::SpawnObject null outer")
827   Возвращает nullptr
830 Если (ObjectClass->ClassWithin && !Outer->IsA(ObjectClass->ClassWithin))
832   Вызывает UE_LOGF(LogScript, Warning, "UGameplayStatics::SpawnObject outer %ls is not %ls", *GetPathNameSafe(Outer), *GetPathNameSafe(ObjectClass->ClassWithin))
833   Возвращает nullptr
836 Возвращает NewObject<UObject>(Outer, ObjectClass, NAME_None, RF_StrongRefOnFrame)
```

<a id="sym-1328504"></a>

## UGameplayStatics::BeginSpawningActorFromBlueprint

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 839 · function

```
class:AActor * UGameplayStatics::BeginSpawningActorFromBlueprint(const UObject * WorldContextObject,const class UBlueprint * Blueprint,const FTransform & SpawnTransform,bool bNoCollisionFail)
```

AST · строки 839–854

```
841 Если (Blueprint && Blueprint->GeneratedClass)
843   Если ( Blueprint->GeneratedClass->IsChildOf(AActor::StaticClass()) )
845     Объявляет — ESpawnActorCollisionHandlingMethod const CollisionHandlingOverride = bNoCollisionFail ? ESpawnActorCollisionHandlingMethod::AdjustIfPossibleButDontSpawnIfColliding : ESpawnActorCollisionHandlingMethod::AlwaysSpawn;
846     Возвращает BeginDeferredActorSpawnFromClass(WorldContextObject, *Blueprint->GeneratedClass, SpawnTransform, CollisionHandlingOverride)
848   Иначе
850     Вызывает UE_LOGF(LogScript, Warning, "UGameplayStatics::BeginSpawningActorFromBlueprint: %ls is not an actor class", *Blueprint->GeneratedClass->GetName() )
853 Возвращает nullptr
```

<a id="sym-1328505"></a>

## UGameplayStatics::BeginDeferredActorSpawnFromClass

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 856 · function

```
class:AActor * UGameplayStatics::BeginDeferredActorSpawnFromClass(const UObject * WorldContextObject,TSubclassOf<AActor> ActorClass,const FTransform & SpawnTransform,ESpawnActorCollisionHandlingMethod CollisionHandlingOverride,AActor * Owner,ESpawnActorScaleMethod TransformScaleMethod)
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

AST · строки 856–889

```
858 Вызывает SCOPE_CYCLE_COUNTER(STAT_SpawnTime)
859 Если (UClass* Class = *ActorClass)
864   Объявляет — UObject* MutableWorldContextObject = const_cast<UObject*>(WorldContextObject);
865   Объявляет — APawn* AutoInstigator = Cast<APawn>(MutableWorldContextObject);
866   Если (AutoInstigator == nullptr)
868     Если (AActor* ContextActor = Cast<AActor>(MutableWorldContextObject))
870       Записывает в AutoInstigator значение ContextActor->GetInstigator()
874   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
876     Возвращает World->SpawnActorDeferred<AActor>(Class, SpawnTransform, Owner, AutoInstigator, CollisionHandlingOverride, TransformScaleMethod)
878   Иначе
881     Вызывает UE_LOGF(LogScript, Warning, "UGameplayStatics::BeginDeferredActorSpawnFromClass: %ls can not be spawned in NULL world", *Class->GetName())
884 Иначе
886   Вызывает UE_LOGF(LogScript, Warning, "UGameplayStatics::BeginDeferredActorSpawnFromClass: can not spawn an actor from a NULL class")
888 Возвращает nullptr
```

<a id="sym-1328506"></a>

## UGameplayStatics::FinishSpawningActor

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 891 · function

```
AActor * UGameplayStatics::FinishSpawningActor(AActor * Actor,const FTransform & SpawnTransform,ESpawnActorScaleMethod TransformScaleMethod)
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

AST · строки 891–900

```
893 Вызывает SCOPE_CYCLE_COUNTER(STAT_SpawnTime)
894 Если (Actor)
896   Вызывает Actor->FinishSpawning(SpawnTransform, false, nullptr, TransformScaleMethod)
899 Возвращает Actor
```

<a id="sym-1328507"></a>

## UGameplayStatics::LoadStreamLevel

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 902 · function

```
void UGameplayStatics::LoadStreamLevel(const UObject * WorldContextObject,FName LevelName,bool bMakeVisibleAfterLoad,bool bShouldBlockOnLoad,FLatentActionInfo LatentInfo)
```

AST · строки 902–913

```
904 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
906   Объявляет — FLatentActionManager& LatentManager = World->GetLatentActionManager();
907   Если (LatentManager.FindExistingAction<FStreamLevelAction>(LatentInfo.CallbackTarget, LatentInfo.UUID) == nullptr)
909     Объявляет — FStreamLevelAction* NewAction = new FStreamLevelAction(true, LevelName, bMakeVisibleAfterLoad, bShouldBlockOnLoad, LatentInfo, World);
910     Вызывает LatentManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, NewAction)
```

<a id="sym-1328508"></a>

## UGameplayStatics::LoadStreamLevelBySoftObjectPtr

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 915 · function

```
void UGameplayStatics::LoadStreamLevelBySoftObjectPtr(const UObject * WorldContextObject,const TSoftObjectPtr<UWorld> Level,bool bMakeVisibleAfterLoad,bool bShouldBlockOnLoad,FLatentActionInfo LatentInfo)
```

AST · строки 915–919

```
917 Объявляет — const FName LevelName = FName(*FPackageName::ObjectPathToPackageName(Level.ToString()));
918 Вызывает LoadStreamLevel(WorldContextObject, LevelName, bMakeVisibleAfterLoad, bShouldBlockOnLoad, LatentInfo)
```

<a id="sym-1328509"></a>

## UGameplayStatics::UnloadStreamLevel

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 921 · function

```
void UGameplayStatics::UnloadStreamLevel(const UObject * WorldContextObject,FName LevelName,FLatentActionInfo LatentInfo,bool bShouldBlockOnUnload)
```

AST · строки 921–932

```
923 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
925   Объявляет — FLatentActionManager& LatentManager = World->GetLatentActionManager();
926   Если (LatentManager.FindExistingAction<FStreamLevelAction>(LatentInfo.CallbackTarget, LatentInfo.UUID) == nullptr)
928     Объявляет — FStreamLevelAction* NewAction = new FStreamLevelAction(false, LevelName, false, bShouldBlockOnUnload, LatentInfo, World );
929     Вызывает LatentManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, NewAction )
```

<a id="sym-1328510"></a>

## UGameplayStatics::UnloadStreamLevelBySoftObjectPtr

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 934 · function

```
void UGameplayStatics::UnloadStreamLevelBySoftObjectPtr(const UObject * WorldContextObject,const TSoftObjectPtr<UWorld> Level,FLatentActionInfo LatentInfo,bool bShouldBlockOnUnload)
```

AST · строки 934–938

```
936 Объявляет — const FName LevelName = FName(*FPackageName::ObjectPathToPackageName(Level.ToString()));
937 Вызывает UnloadStreamLevel(WorldContextObject, LevelName, LatentInfo, bShouldBlockOnUnload)
```

<a id="sym-1328511"></a>

## UGameplayStatics::GetStreamingLevel

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 940 · function

```
ULevelStreaming * UGameplayStatics::GetStreamingLevel(const UObject * WorldContextObject,FName InPackageName)
```

AST · строки 940–966

```
942 Если (InPackageName != NAME_None)
944   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
946     Объявляет — FString SearchPackageName = FStreamLevelAction::MakeSafeLevelName(InPackageName, World);
947     Если (FPackageName::IsShortPackageName(SearchPackageName))
950       Записывает в SearchPackageName значение TEXT("/") + SearchPackageName
953     Перебор — for (ULevelStreaming* LevelStreaming : World->GetStreamingLevels())
957       Если (LevelStreaming && LevelStreaming->GetWorldAssetPackageName().EndsWith(SearchPackageName, ESearchCase::IgnoreCase))
959         Возвращает LevelStreaming
965 Возвращает NULL
```

<a id="sym-1328512"></a>

## UGameplayStatics::FlushLevelStreaming

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 968 · function

```
void UGameplayStatics::FlushLevelStreaming(const UObject * WorldContextObject)
```

AST · строки 968–974

```
970 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
972   Вызывает World->FlushLevelStreaming()
```

<a id="sym-1328513"></a>

## UGameplayStatics::CancelAsyncLoading

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 976 · function

```
void UGameplayStatics::CancelAsyncLoading()
```

AST · строки 976–979

```
977 Пустое тело функции.
```

<a id="sym-1328514"></a>

## UGameplayStatics::OpenLevel

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 981 · function

```
void UGameplayStatics::OpenLevel(const UObject * WorldContextObject,FName LevelName,bool bAbsolute,FString Options)
```

AST · строки 981–1007

```
983 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
984 Если (World == nullptr)
986   Завершает вызов без значения
989 Объявляет — const ETravelType TravelType = (bAbsolute ? TRAVEL_Absolute : TRAVEL_Relative);
990 Объявляет — FWorldContext &WorldContext = GEngine->GetWorldContextFromWorldChecked(World);
991 Объявляет — FString Cmd = LevelName.ToString();
992 Если (Options.Len() > 0)
994   Обновляет Cmd операцией += с FString("?") + Options
996 Объявляет — FURL TestURL(&WorldContext.LastURL, *Cmd, TravelType);
997 Если (TestURL.IsLocalInternal())
1000   Если (!GEngine->MakeSureMapNameIsValid(TestURL.Map))
1002     Вызывает UE_LOGF(LogLevel, Warning, "WARNING: The map '%ls' does not exist.", *TestURL.Map)
1006 Вызывает GEngine->SetClientTravel( World, *Cmd, TravelType )
```

<a id="sym-1328515"></a>

## UGameplayStatics::OpenLevelBySoftObjectPtr

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1009 · function

```
void UGameplayStatics::OpenLevelBySoftObjectPtr(const UObject * WorldContextObject,const TSoftObjectPtr<UWorld> Level,bool bAbsolute,FString Options)
```

AST · строки 1009–1013

```
1011 Объявляет — const FName LevelName = FName(*FPackageName::ObjectPathToPackageName(Level.ToString()));
1012 Вызывает UGameplayStatics::OpenLevel(WorldContextObject, LevelName, bAbsolute, Options)
```

<a id="sym-1328516"></a>

## UGameplayStatics::GetCurrentLevelName

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1015 · function

```
FString UGameplayStatics::GetCurrentLevelName(const UObject * WorldContextObject,bool bRemovePrefixString)
```

AST · строки 1015–1027

```
1017 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
1019   Объявляет — FString LevelName = World->GetMapName();
1020   Если (bRemovePrefixString)
1022     Вызывает LevelName.RemoveFromStart(World->StreamingLevelsPrefix)
1024   Возвращает LevelName
1026 Возвращает FString()
```

<a id="sym-1328517"></a>

## UGameplayStatics::GetActorArrayAverageLocation

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1029 · function

```
FVector UGameplayStatics::GetActorArrayAverageLocation(const TArray<AActor * > & Actors)
```

AST · строки 1029–1052

```
1031 Объявляет — FVector LocationSum(0,0,0);
1032 Объявляет — int32 ActorCount = 0;
1034 Цикл — for(int32 ActorIdx=0; ActorIdx<Actors.Num(); ActorIdx++)
1036   Объявляет — AActor* A = Actors[ActorIdx];
1038   Если (IsValid(A) && A->GetRootComponent())
1040     Обновляет LocationSum операцией += с A->GetActorLocation()
1041     Операция — ActorCount++
1046 Объявляет — FVector Average(0,0,0);
1047 Если (ActorCount > 0)
1049   Записывает в Average значение LocationSum/((float)ActorCount)
1051 Возвращает Average
```

<a id="sym-1328518"></a>

## UGameplayStatics::GetActorArrayBounds

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1054 · function

```
void UGameplayStatics::GetActorArrayBounds(const TArray<AActor * > & Actors,bool bOnlyCollidingComponents,FVector & Center,FVector & BoxExtent)
```

AST · строки 1054–1075

```
1056 Объявляет — FBox ActorBounds(ForceInit);
1058 Цикл — for(int32 ActorIdx=0; ActorIdx<Actors.Num(); ActorIdx++)
1060   Объявляет — AActor* A = Actors[ActorIdx];
1062   Если (IsValid(A))
1064     Обновляет ActorBounds операцией += с A->GetComponentsBoundingBox(!bOnlyCollidingComponents)
1069 Записывает в Center значение BoxExtent = FVector::ZeroVector
1070 Если (ActorBounds.IsValid)
1072   Записывает в Center значение ActorBounds.GetCenter()
1073   Записывает в BoxExtent значение ActorBounds.GetExtent()
```

<a id="sym-1328519"></a>

## UGameplayStatics::GetActorOfClass

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1077 · function

```
AActor * UGameplayStatics::GetActorOfClass(const UObject * WorldContextObject,TSubclassOf<AActor> ActorClass)
```

AST · строки 1077–1095

```
1079 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UGameplayStatics_GetActorOfClass)
1082 Если (ActorClass)
1084   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
1086     Если (TActorIterator<AActor> It(World, ActorClass); It)
1088       Объявляет — AActor* Actor = *It;
1089       Возвращает Actor
1094 Возвращает nullptr
```

<a id="sym-1328520"></a>

## UGameplayStatics::GetAllActorsOfClass

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1097 · function

```
void UGameplayStatics::GetAllActorsOfClass(const UObject * WorldContextObject,TSubclassOf<AActor> ActorClass,TArray<AActor * > & OutActors)
```

AST · строки 1097–1114

```
1099 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UGameplayStatics_GetAllActorsOfClass)
1100 Вызывает OutActors.Reset()
1103 Если (ActorClass)
1105   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
1107     Цикл — for (TActorIterator<AActor> It(World, ActorClass); It; ++It)
1109       Объявляет — AActor* Actor = *It;
1110       Вызывает OutActors.Add(Actor)
```

<a id="sym-1328521"></a>

## UGameplayStatics::GetAllActorsWithInterface

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1116 · function

```
void UGameplayStatics::GetAllActorsWithInterface(const UObject * WorldContextObject,TSubclassOf<UInterface> Interface,TArray<AActor * > & OutActors)
```

AST · строки 1116–1138

```
1118 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UGameplayStatics_GetAllActorsWithInterface)
1119 Вызывает OutActors.Reset()
1122 Если (!Interface)
1124   Завершает вызов без значения
1127 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
1129   Цикл — for (FActorIterator It(World); It; ++It)
1131     Объявляет — AActor* Actor = *It;
1132     Если (Actor->GetClass()->ImplementsInterface(Interface))
1134       Вызывает OutActors.Add(Actor)
```

<a id="sym-1328522"></a>

## UGameplayStatics::GetAllActorsWithTag

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1140 · function

```
void UGameplayStatics::GetAllActorsWithTag(const UObject * WorldContextObject,FName Tag,TArray<AActor * > & OutActors)
```

AST · строки 1140–1162

```
1142 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UGameplayStatics_GetAllActorsWithTag)
1143 Вызывает OutActors.Reset()
1146 Если (Tag.IsNone())
1148   Завершает вызов без значения
1151 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
1153   Цикл — for (FActorIterator It(World); It; ++It)
1155     Объявляет — AActor* Actor = *It;
1156     Если (Actor->ActorHasTag(Tag))
1158       Вызывает OutActors.Add(Actor)
```

<a id="sym-1328523"></a>

## UGameplayStatics::GetAllActorsOfClassWithTag

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1165 · function

```
void UGameplayStatics::GetAllActorsOfClassWithTag(const UObject * WorldContextObject,TSubclassOf<AActor> ActorClass,FName Tag,TArray<AActor * > & OutActors)
```

AST · строки 1165–1184

```
1167 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UGameplayStatics_GetAllActorsOfClass)
1168 Вызывает OutActors.Reset()
1170 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1173 Если (ActorClass && World)
1175   Цикл — for (TActorIterator<AActor> It(World, ActorClass); It; ++It)
1177     Объявляет — AActor* Actor = *It;
1178     Если (IsValid(Actor) && Actor->ActorHasTag(Tag))
1180       Вызывает OutActors.Add(Actor)
```

<a id="sym-1328524"></a>

## UGameplayStatics::FindNearestActor

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1186 · function

```
AActor * UGameplayStatics::FindNearestActor(FVector Origin,const TArray<AActor * > & ActorsToCheck,float & Distance)
```

AST · строки 1186–1210

```
1188 Объявляет — AActor* NearestActor = nullptr;
1189 Объявляет — float DistanceFromNearestActor = Distance = TNumericLimits<float>::Max();
1191 Перебор — for (AActor* ActorToCheck : ActorsToCheck)
1193   Если (ActorToCheck)
1195     Объявляет — const float DistanceFromActorToCheck = (Origin - ActorToCheck->GetActorLocation()).SizeSquared();
1196     Если (DistanceFromActorToCheck < DistanceFromNearestActor)
1198       Записывает в NearestActor значение ActorToCheck
1199       Записывает в DistanceFromNearestActor значение DistanceFromActorToCheck
1204 Если (NearestActor)
1206   Записывает в Distance значение FMath::Sqrt(DistanceFromNearestActor)
1209 Возвращает NearestActor
```

<a id="sym-1328525"></a>

## UGameplayStatics::PlayWorldCameraShake

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1213 · function

```
void UGameplayStatics::PlayWorldCameraShake(const UObject * WorldContextObject,TSubclassOf<class UCameraShakeBase> Shake,FVector Epicenter,float InnerRadius,float OuterRadius,float Falloff,bool bOrientShakeTowardsEpicenter)
```

AST · строки 1213–1220

```
1215 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1216 Если (World != nullptr)
1218   Вызывает APlayerCameraManager::PlayWorldCameraShake(World, Shake, Epicenter, InnerRadius, OuterRadius, Falloff, bOrientShakeTowardsEpicenter)
```

<a id="sym-1328526"></a>

## CreateParticleSystem

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1222 · function

```
UParticleSystemComponent * CreateParticleSystem(UParticleSystem * EmitterTemplate,UWorld * World,AActor * Actor,bool bAutoDestroy,EPSCPoolMethod PoolingMethod)
```

AST · строки 1222–1247

```
1225 Объявляет — UParticleSystemComponent* PSC = nullptr;
1227 Если (FApp::CanEverRender() && World && !World->IsNetMode(NM_DedicatedServer))
1229   Если (PoolingMethod != EPSCPoolMethod::None)
1232     Записывает в PSC значение World->GetPSCPool().CreateWorldParticleSystem(EmitterTemplate, World, PoolingMethod)
1234   Иначе
1236     Записывает в PSC значение NewObject<UParticleSystemComponent>((Actor ? Actor : (UObject*)World), NAME_None, RF_Transient)
1237     Записывает в PSC->bAutoDestroy значение bAutoDestroy
1238     Записывает в PSC->bAllowAnyoneToDestroyMe значение true
1239     Записывает в PSC->SecondsBeforeInactive значение 0.0f
1240     Записывает в PSC->bAutoActivate значение false
1241     Вызывает PSC->SetTemplate(EmitterTemplate)
1242     Записывает в PSC->bOverrideLODMethod значение false
1246 Возвращает PSC
```

<a id="sym-1328527"></a>

## UGameplayStatics::SpawnEmitterAtLocation

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1249 · function

```
UParticleSystemComponent * UGameplayStatics::SpawnEmitterAtLocation(const UObject * WorldContextObject,UParticleSystem * EmitterTemplate,FVector SpawnLocation,FRotator SpawnRotation,bool bAutoDestroy,EPSCPoolMethod PoolingMethod,bool bAutoActivateSystem)
```

AST · строки 1249–1252

```
1251 Возвращает SpawnEmitterAtLocation(WorldContextObject, EmitterTemplate, SpawnLocation, SpawnRotation, FVector(1.f), bAutoDestroy, PoolingMethod, bAutoActivateSystem)
```

<a id="sym-1328528"></a>

## UGameplayStatics::InternalSpawnEmitterAtLocation

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1254 · function

```
UParticleSystemComponent * UGameplayStatics::InternalSpawnEmitterAtLocation(UWorld * World,UParticleSystem * EmitterTemplate,FVector SpawnLocation,FRotator SpawnRotation,FVector SpawnScale,bool bAutoDestroy,EPSCPoolMethod PoolingMethod,bool bAutoActivateSystem)
```

AST · строки 1254–1291

```
1256 Вызывает check(World && EmitterTemplate)
1258 Объявляет — UParticleSystemComponent* PSC = CreateParticleSystem(EmitterTemplate, World, World->GetWorldSettings(), bAutoDestroy, PoolingMethod);
1259 Если (PSC)
1261   Вызывает PSC->SetUsingAbsoluteLocation(true)
1262   Вызывает PSC->SetUsingAbsoluteRotation(true)
1263   Вызывает PSC->SetUsingAbsoluteScale(true)
1264   Вызывает PSC->SetRelativeLocation_Direct(SpawnLocation)
1265   Вызывает PSC->SetRelativeRotation_Direct(SpawnRotation)
1266   Вызывает PSC->SetRelativeScale3D_Direct(SpawnScale)
1268   Вызывает PSC->RegisterComponentWithWorld(World)
1269   Если (bAutoActivateSystem)
1271     Вызывает PSC->ActivateSystem(true)
1276   Вызывает IStreamingManager::Get().NotifyPrimitiveUpdated(PSC)
1278   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1279     Если (PSC->Template && PSC->Template->IsImmortal())
1281       Вызывает UE_LOGF(LogParticles, Warning, "GameplayStatics::SpawnEmitterAtLocation spawned potentially immortal particle system! %ls (%ls) may stay in world despite never spawning particles after burst spawning is over.", *(PSC->GetPathName()), *(PSC->Template->GetPathName()) )
1287   Возвращает PSC
1290 Возвращает nullptr
```

<a id="sym-1328529"></a>

## UGameplayStatics::SpawnEmitterAtLocation

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1293 · function

```
UParticleSystemComponent * UGameplayStatics::SpawnEmitterAtLocation(const UObject * WorldContextObject,UParticleSystem * EmitterTemplate,FVector SpawnLocation,FRotator SpawnRotation,FVector SpawnScale,bool bAutoDestroy,EPSCPoolMethod PoolingMethod,bool bAutoActivateSystem)
```

AST · строки 1293–1304

```
1295 Объявляет — UParticleSystemComponent* PSC = nullptr;
1296 Если (EmitterTemplate)
1298   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
1300     Записывает в PSC значение InternalSpawnEmitterAtLocation(World, EmitterTemplate, SpawnLocation, SpawnRotation, SpawnScale, bAutoDestroy, PoolingMethod, bAutoActivateSystem)
1303 Возвращает PSC
```

<a id="sym-1328530"></a>

## UGameplayStatics::SpawnEmitterAtLocation

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1306 · function

```
UParticleSystemComponent * UGameplayStatics::SpawnEmitterAtLocation(UWorld * World,UParticleSystem * EmitterTemplate,const FTransform & SpawnTransform,bool bAutoDestroy,EPSCPoolMethod PoolingMethod,bool bAutoActivateSystem)
```

AST · строки 1306–1314

```
1308 Объявляет — UParticleSystemComponent* PSC = nullptr;
1309 Если (World && EmitterTemplate)
1311   Записывает в PSC значение InternalSpawnEmitterAtLocation(World, EmitterTemplate, SpawnTransform.GetLocation(), SpawnTransform.GetRotation().Rotator(), SpawnTransform.GetScale3D(), bAutoDestroy, PoolingMethod, bAutoActivateSystem)
1313 Возвращает PSC
```

<a id="sym-1328531"></a>

## UGameplayStatics::SpawnEmitterAttached

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1316 · function

```
UParticleSystemComponent * UGameplayStatics::SpawnEmitterAttached(UParticleSystem * EmitterTemplate,USceneComponent * AttachToComponent,FName AttachPointName,FVector Location,FRotator Rotation,EAttachLocation::Type LocationType,bool bAutoDestroy,EPSCPoolMethod PoolingMethod,bool bAutoActivateSystem)
```

AST · строки 1316–1319

```
1318 Возвращает SpawnEmitterAttached(EmitterTemplate, AttachToComponent, AttachPointName, Location, Rotation, FVector(1.f), LocationType, bAutoDestroy, PoolingMethod, bAutoActivateSystem)
```

<a id="sym-1328532"></a>

## UGameplayStatics::SpawnEmitterAttached

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1321 · function

```
UParticleSystemComponent * UGameplayStatics::SpawnEmitterAttached(UParticleSystem * EmitterTemplate,USceneComponent * AttachToComponent,FName AttachPointName,FVector Location,FRotator Rotation,FVector Scale,EAttachLocation::Type LocationType,bool bAutoDestroy,EPSCPoolMethod PoolingMethod,bool bAutoActivateSystem)
```

AST · строки 1321–1392

```
1323 Объявляет — UParticleSystemComponent* PSC = nullptr;
1324 Если (EmitterTemplate)
1326   Если (AttachToComponent == nullptr)
1328     Вызывает UE_LOGF(LogScript, Warning, "UGameplayStatics::SpawnEmitterAttached: NULL AttachComponent specified!")
1330   Иначе
1332     Объявляет — UWorld* const World = AttachToComponent->GetWorld();
1333     Если (World && !World->IsNetMode(NM_DedicatedServer))
1335       Записывает в PSC значение CreateParticleSystem(EmitterTemplate, World, AttachToComponent->GetOwner(), bAutoDestroy, PoolingMethod)
1337       Если (PSC != nullptr)
1339         Вызывает PSC->SetupAttachment(AttachToComponent, AttachPointName)
1341         Если (LocationType == EAttachLocation::KeepWorldPosition)
1343           Объявляет — const FTransform ParentToWorld = AttachToComponent->GetSocketTransform(AttachPointName);
1344           Объявляет — const FTransform ComponentToWorld(Rotation, Location, Scale);
1345           Объявляет — const FTransform RelativeTM = ComponentToWorld.GetRelativeTransform(ParentToWorld);
1346           Вызывает PSC->SetRelativeLocation_Direct(RelativeTM.GetLocation())
1347           Вызывает PSC->SetRelativeRotation_Direct(RelativeTM.GetRotation().Rotator())
1348           Вызывает PSC->SetRelativeScale3D_Direct(RelativeTM.GetScale3D())
1350         Иначе
1352           Вызывает PSC->SetRelativeLocation_Direct(Location)
1353           Вызывает PSC->SetRelativeRotation_Direct(Rotation)
1355           Если (LocationType == EAttachLocation::SnapToTarget)
1359             Объявляет — const FTransform ParentToWorld = AttachToComponent->GetSocketTransform(AttachPointName);
1360             Вызывает PSC->SetRelativeScale3D_Direct(Scale * ParentToWorld.GetSafeScaleReciprocal(ParentToWorld.GetScale3D()))
1362           Иначе
1364             Вызывает PSC->SetRelativeScale3D_Direct(Scale)
1368         Вызывает PSC->RegisterComponentWithWorld(World)
1369         Если (bAutoActivateSystem)
1371           Вызывает PSC->ActivateSystem(true)
1375         Вызывает IStreamingManager::Get().NotifyPrimitiveUpdated(PSC)
1377         Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1378           Если (PSC->Template && PSC->Template->IsImmortal())
1380             Объявляет — const FString OnScreenMessage = FString::Printf(TEXT("SpawnEmitterAttached spawned potentially immortal particle system! %s (%s) may stay in world despite never spawning particles after burst spawning is over."), *(PSC->GetPathName()), *(PSC->Template->GetName()));
1381             Вызывает GEngine->AddOnScreenDebugMessage((uint64)((PTRINT)AttachToComponent), 3.f, FColor::Red, OnScreenMessage)
1382             Вызывает UE_LOGF(LogParticles, Log, "GameplayStatics::SpawnEmitterAttached spawned potentially immortal particle system! %ls (%ls) may stay in world despite never spawning particles after burst spawning is over.", *(PSC->GetPathName()), *(PSC->Template->GetPathName()) )
1391 Возвращает PSC
```

<a id="sym-1328533"></a>

## UGameplayStatics::BreakHitResult

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1395 · function

```
void UGameplayStatics::BreakHitResult(const FHitResult & Hit,bool & bBlockingHit,bool & bInitialOverlap,float & Time,float & Distance,FVector & Location,FVector & ImpactPoint,FVector & Normal,FVector & ImpactNormal,UPhysicalMaterial * & PhysMat,AActor * & HitActor,UPrimitiveComponent * & HitComponent,FName & HitBoneName,FName & BoneName,int32 & HitItem,int32 & ElementIndex,int32 & FaceIndex,FVector & TraceStart,FVector & TraceEnd)
```

AST · строки 1395–1416

```
1397 Вызывает SCOPE_CYCLE_COUNTER(STAT_BreakHitResult)
1398 Записывает в bBlockingHit значение Hit.bBlockingHit
1399 Записывает в bInitialOverlap значение Hit.bStartPenetrating
1400 Записывает в Time значение Hit.Time
1401 Записывает в Distance значение Hit.Distance
1402 Записывает в Location значение Hit.Location
1403 Записывает в ImpactPoint значение Hit.ImpactPoint
1404 Записывает в Normal значение Hit.Normal
1405 Записывает в ImpactNormal значение Hit.ImpactNormal
1406 Записывает в PhysMat значение Hit.PhysMaterial.Get()
1407 Записывает в HitActor значение Hit.GetHitObjectHandle().FetchActor()
1408 Записывает в HitComponent значение Hit.GetComponent()
1409 Записывает в HitBoneName значение Hit.BoneName
1410 Записывает в BoneName значение Hit.MyBoneName
1411 Записывает в HitItem значение Hit.Item
1412 Записывает в ElementIndex значение Hit.ElementIndex
1413 Записывает в TraceStart значение Hit.TraceStart
1414 Записывает в TraceEnd значение Hit.TraceEnd
1415 Записывает в FaceIndex значение Hit.FaceIndex
```

<a id="sym-1328534"></a>

## UGameplayStatics::MakeHitResult

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1418 · function

```
FHitResult UGameplayStatics::MakeHitResult(bool bBlockingHit,bool bInitialOverlap,float Time,float Distance,FVector Location,FVector ImpactPoint,FVector Normal,FVector ImpactNormal,class UPhysicalMaterial * PhysMat,class AActor * HitActor,class UPrimitiveComponent * HitComponent,FName HitBoneName,FName BoneName,int32 HitItem,int32 ElementIndex,int32 FaceIndex,FVector TraceStart,FVector TraceEnd)
```

AST · строки 1418–1441

```
1420 Вызывает SCOPE_CYCLE_COUNTER(STAT_MakeHitResult)
1421 Объявляет — FHitResult Hit;
1422 Записывает в Hit.bBlockingHit значение bBlockingHit
1423 Записывает в Hit.bStartPenetrating значение bInitialOverlap
1424 Записывает в Hit.Time значение Time
1425 Записывает в Hit.Distance значение Distance
1426 Записывает в Hit.Location значение Location
1427 Записывает в Hit.ImpactPoint значение ImpactPoint
1428 Записывает в Hit.Normal значение Normal
1429 Записывает в Hit.ImpactNormal значение ImpactNormal
1430 Записывает в Hit.PhysMaterial значение PhysMat
1431 Записывает в Hit.HitObjectHandle значение FActorInstanceHandle(HitActor, HitComponent, HitItem)
1432 Записывает в Hit.Component значение HitComponent
1433 Записывает в Hit.BoneName значение HitBoneName
1434 Записывает в Hit.MyBoneName значение BoneName
1435 Записывает в Hit.Item значение HitItem
1436 Записывает в Hit.ElementIndex значение ElementIndex
1437 Записывает в Hit.TraceStart значение TraceStart
1438 Записывает в Hit.TraceEnd значение TraceEnd
1439 Записывает в Hit.FaceIndex значение FaceIndex
1440 Возвращает Hit
```

<a id="sym-1328535"></a>

## UGameplayStatics::GetSurfaceType

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1443 · function

```
EPhysicalSurface UGameplayStatics::GetSurfaceType(const struct FHitResult & Hit)
```

AST · строки 1443–1447

```
1445 Объявляет — UPhysicalMaterial* const HitPhysMat = Hit.PhysMaterial.Get();
1446 Возвращает UPhysicalMaterial::DetermineSurfaceType( HitPhysMat )
```

<a id="sym-1328536"></a>

## UGameplayStatics::FindCollisionUV

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1449 · function

```
bool UGameplayStatics::FindCollisionUV(const struct FHitResult & Hit,int32 UVChannel,FVector2D & UV)
```

AST · строки 1449–1473

```
1451 Объявляет — bool bSuccess = false;
1453 Если (!UPhysicsSettings::Get()->bSupportUVFromHitResults)
1455   Вызывает FMessageLog("PIE").Warning(LOCTEXT("CollisionUVNoSupport", "Calling FindCollisionUV but 'Support UV From Hit Results' is not enabled in project settings. This is required for finding UV for collision results."))
1457 Иначе
1459   Объявляет — UPrimitiveComponent* HitPrimComp = Hit.Component.Get();
1460   Если (HitPrimComp)
1462     Объявляет — UBodySetup* BodySetup = HitPrimComp->GetBodySetup();
1463     Если (BodySetup)
1465       Объявляет — const FVector LocalHitPos = HitPrimComp->GetComponentToWorld().InverseTransformPosition(Hit.Location);
1467       Записывает в bSuccess значение BodySetup->CalcUVAtLocation(LocalHitPos, Hit.FaceIndex, UVChannel, UV)
1472 Возвращает bSuccess
```

<a id="sym-1328537"></a>

## UGameplayStatics::AreAnyListenersWithinRange

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1475 · function

```
bool UGameplayStatics::AreAnyListenersWithinRange(const UObject * WorldContextObject,const FVector & Location,float MaximumRange)
```

AST · строки 1475–1495

```
1477 Если (!GEngine || !GEngine->UseSound())
1479   Возвращает false
1482 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1483 Если (!ThisWorld)
1485   Возвращает false
1489 Если (FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
1491   Возвращает AudioDevice->LocationIsAudible(Location, MaximumRange)
1494 Возвращает false
```

<a id="sym-1328538"></a>

## UGameplayStatics::GetClosestListenerLocation

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1497 · function

```
bool UGameplayStatics::GetClosestListenerLocation(const UObject * WorldContextObject,const FVector & Location,float MaximumRange,const bool bAllowAttenuationOverride,FVector & ListenerPosition)
```

AST · строки 1497–1525

```
1499 Если (!GEngine || !GEngine->UseSound())
1501   Возвращает false
1504 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1505 Если (!ThisWorld)
1507   Возвращает false
1511 Объявляет — FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice();
1512 Если (!AudioDevice)
1514   Возвращает false
1517 Объявляет — float OutDistSq;
1518 Объявляет — const int32 ClosestListenerIndex = AudioDevice->FindClosestListenerIndex(Location, OutDistSq, bAllowAttenuationOverride);
1519 Если (ClosestListenerIndex == INDEX_NONE || ((MaximumRange * MaximumRange) < OutDistSq))
1521   Возвращает false
1524 Возвращает AudioDevice->GetListenerPosition(ClosestListenerIndex, ListenerPosition, bAllowAttenuationOverride)
```

<a id="sym-1328539"></a>

## UGameplayStatics::SetGlobalPitchModulation

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1527 · function

```
void UGameplayStatics::SetGlobalPitchModulation(const UObject * WorldContextObject,float PitchModulation,float TimeSec)
```

AST · строки 1527–1544

```
1529 Если (!GEngine || !GEngine->UseSound())
1531   Завершает вызов без значения
1534 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1535 Если (!ThisWorld || !ThisWorld->bAllowAudioPlayback || ThisWorld->IsNetMode(NM_DedicatedServer))
1537   Завершает вызов без значения
1540 Если (FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
1542   Вызывает AudioDevice->SetGlobalPitchModulation(PitchModulation, TimeSec)
```

<a id="sym-1328540"></a>

## UGameplayStatics::SetSoundClassDistanceScale

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1546 · function

```
void UGameplayStatics::SetSoundClassDistanceScale(const UObject * WorldContextObject,USoundClass * SoundClass,float DistanceAttenuationScale,float TimeSec)
```

AST · строки 1546–1563

```
1548 Если (!GEngine || !GEngine->UseSound())
1550   Завершает вызов без значения
1553 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1554 Если (!ThisWorld || !ThisWorld->bAllowAudioPlayback || ThisWorld->IsNetMode(NM_DedicatedServer))
1556   Завершает вызов без значения
1559 Если (FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
1561   Вызывает AudioDevice->SetSoundClassDistanceScale(SoundClass, DistanceAttenuationScale, TimeSec)
```

<a id="sym-1328541"></a>

## UGameplayStatics::SetGlobalListenerFocusParameters

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1565 · function

```
void UGameplayStatics::SetGlobalListenerFocusParameters(const UObject * WorldContextObject,float FocusAzimuthScale,float NonFocusAzimuthScale,float FocusDistanceScale,float NonFocusDistanceScale,float FocusVolumeScale,float NonFocusVolumeScale,float FocusPriorityScale,float NonFocusPriorityScale)
```

AST · строки 1565–1592

```
1567 Если (!GEngine || !GEngine->UseSound())
1569   Завершает вызов без значения
1572 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1573 Если (!ThisWorld || !ThisWorld->bAllowAudioPlayback || ThisWorld->IsNetMode(NM_DedicatedServer))
1575   Завершает вызов без значения
1578 Если (FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
1580   Объявляет — FGlobalFocusSettings NewFocusSettings;
1581   Записывает в NewFocusSettings.FocusAzimuthScale значение FMath::Max(FocusAzimuthScale, 0.0f)
1582   Записывает в NewFocusSettings.NonFocusAzimuthScale значение FMath::Max(NonFocusAzimuthScale, 0.0f)
1583   Записывает в NewFocusSettings.FocusDistanceScale значение FMath::Max(FocusDistanceScale, 0.0f)
1584   Записывает в NewFocusSettings.NonFocusDistanceScale значение FMath::Max(NonFocusDistanceScale, 0.0f)
1585   Записывает в NewFocusSettings.FocusVolumeScale значение FMath::Max(FocusVolumeScale, 0.0f)
1586   Записывает в NewFocusSettings.NonFocusVolumeScale значение FMath::Max(NonFocusVolumeScale, 0.0f)
1587   Записывает в NewFocusSettings.FocusPriorityScale значение FMath::Max(FocusPriorityScale, 0.0f)
1588   Записывает в NewFocusSettings.NonFocusPriorityScale значение FMath::Max(NonFocusPriorityScale, 0.0f)
1590   Вызывает AudioDevice->SetGlobalFocusSettings(NewFocusSettings)
```

<a id="sym-1328542"></a>

## UGameplayStatics::PlaySound2D

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1594 · function

```
void UGameplayStatics::PlaySound2D(const UObject * WorldContextObject,USoundBase * Sound,float VolumeMultiplier,float PitchMultiplier,float StartTime,USoundConcurrency * ConcurrencySettings,const AActor * OwningActor,bool bIsUISound)
```

AST · строки 1594–1647

```
1596 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UGameplayStatics_PlaySound2D)
1598 Если (!Sound || !GEngine || !GEngine->UseSound())
1600   Завершает вызов без значения
1603 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1604 Если (!ThisWorld || !ThisWorld->bAllowAudioPlayback || ThisWorld->IsNetMode(NM_DedicatedServer))
1606   Завершает вызов без значения
1609 Если (FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
1611   Объявляет — FActiveSound NewActiveSound;
1612   Вызывает NewActiveSound.SetSound(Sound)
1613   Вызывает NewActiveSound.SetWorld(ThisWorld)
1615   Вызывает NewActiveSound.SetPitch(PitchMultiplier)
1616   Вызывает NewActiveSound.SetVolume(VolumeMultiplier)
1618   Записывает в NewActiveSound.RequestedStartTime значение FMath::Max(0.f, StartTime)
1620   Записывает в NewActiveSound.bIsUISound значение bIsUISound
1621   Записывает в NewActiveSound.bAllowSpatialization значение false
1623   Если (ConcurrencySettings)
1625     Вызывает NewActiveSound.ConcurrencySet.Add(ConcurrencySettings)
1628   Записывает в NewActiveSound.Priority значение Sound->Priority
1629   Записывает в NewActiveSound.SubtitlePriority значение Sound->GetSubtitlePriority()
1632   Объявляет — const AActor* ActiveSoundOwner = OwningActor ? OwningActor : GameplayStatics::GetActorOwnerFromWorldContextObject(WorldContextObject);
1634   Вызывает NewActiveSound.SetOwner(ActiveSoundOwner)
1636   Объявляет — TArray<FAudioParameter> Params;
1637   Вызывает UActorSoundParameterInterface::Fill(ActiveSoundOwner, Params)
1639   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1640     Объявляет — const FString* EventLogID = &Audio::Trace::EventLog::ID::PlayRequestSound2D;
1641     Ветка препроцессора — #else
1642       Объявляет — const FString* EventLogID = nullptr;
1645   Вызывает AudioDevice->AddNewActiveSound(NewActiveSound, &Params, EventLogID)
```

<a id="sym-1328543"></a>

## UGameplayStatics::CreateSound2D

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1649 · function

```
UAudioComponent * UGameplayStatics::CreateSound2D(const UObject * WorldContextObject,USoundBase * Sound,float VolumeMultiplier,float PitchMultiplier,float StartTime,USoundConcurrency * ConcurrencySettings,bool bPersistAcrossLevelTransition,bool bAutoDestroy)
```

AST · строки 1649–1689

```
1651 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UGameplayStatics_CreateSound2D)
1653 Если (!Sound || !GEngine || !GEngine->UseSound())
1655   Возвращает nullptr
1658 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1659 Если (!ThisWorld || !ThisWorld->bAllowAudioPlayback || ThisWorld->IsNetMode(NM_DedicatedServer))
1661   Возвращает nullptr
1665 Объявляет — AActor* WorldContextOwner = GameplayStatics::GetActorOwnerFromWorldContextObject(const_cast<UObject*>(WorldContextObject));
1667 Объявляет — FAudioDevice::FCreateComponentParams Params = bPersistAcrossLevelTransition ? FAudioDevice::FCreateComponentParams(ThisWorld->GetAudioDeviceRaw()) : FAudioDevice::FCreateComponentParams(ThisWorld, WorldContextOwner);
1671 Если (ConcurrencySettings)
1673   Вызывает Params.ConcurrencySet.Add(ConcurrencySettings)
1676 Объявляет — UAudioComponent* AudioComponent = FAudioDevice::CreateComponent(Sound, Params);
1677 Если (AudioComponent)
1679   Вызывает AudioComponent->SetVolumeMultiplier(VolumeMultiplier)
1680   Вызывает AudioComponent->SetPitchMultiplier(PitchMultiplier)
1681   Записывает в AudioComponent->bAllowSpatialization значение false
1682   Записывает в AudioComponent->bIsUISound значение true
1683   Записывает в AudioComponent->bAutoDestroy значение bAutoDestroy
1684   Записывает в AudioComponent->bIgnoreForFlushing значение bPersistAcrossLevelTransition
1685   Записывает в AudioComponent->SubtitlePriority значение Sound->GetSubtitlePriority()
1686   Записывает в AudioComponent->bStopWhenOwnerDestroyed значение false
1688 Возвращает AudioComponent
```

<a id="sym-1328544"></a>

## UGameplayStatics::SpawnSound2D

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1691 · function

```
UAudioComponent * UGameplayStatics::SpawnSound2D(const UObject * WorldContextObject,USoundBase * Sound,float VolumeMultiplier,float PitchMultiplier,float StartTime,USoundConcurrency * ConcurrencySettings,bool bPersistAcrossLevelTransition,bool bAutoDestroy)
```

AST · строки 1691–1699

```
1693 Объявляет — UAudioComponent* AudioComponent = CreateSound2D(WorldContextObject, Sound, VolumeMultiplier, PitchMultiplier, StartTime, ConcurrencySettings, bPersistAcrossLevelTransition, bAutoDestroy);
1694 Если (AudioComponent)
1696   Вызывает AudioComponent->Play(StartTime)
1698 Возвращает AudioComponent
```

<a id="sym-1328545"></a>

## UGameplayStatics::PlaySoundAtLocation

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1701 · function

```
void UGameplayStatics::PlaySoundAtLocation(const UObject * WorldContextObject,class USoundBase * Sound,FVector Location,FRotator Rotation,float VolumeMultiplier,float PitchMultiplier,float StartTime,class USoundAttenuation * AttenuationSettings,class USoundConcurrency * ConcurrencySettings,const AActor * OwningActor,const UInitialActiveSoundParams * InitialParams)
```

AST · строки 1701–1730

```
1703 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UGameplayStatics_PlaySoundAtLocation)
1705 Если (!Sound || !GEngine || !GEngine->UseSound())
1707   Завершает вызов без значения
1710 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1711 Если (!ThisWorld || !ThisWorld->bAllowAudioPlayback || ThisWorld->IsNetMode(NM_DedicatedServer))
1713   Завершает вызов без значения
1716 Если (FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
1718   Объявляет — TArray<FAudioParameter> Params;
1719   Если (InitialParams)
1721     Вызывает Params.Append(InitialParams->AudioParams)
1725   Объявляет — const AActor* ActiveSoundOwner = OwningActor ? OwningActor : GameplayStatics::GetActorOwnerFromWorldContextObject(WorldContextObject);
1726   Вызывает UActorSoundParameterInterface::Fill(ActiveSoundOwner, Params)
1728   Вызывает AudioDevice->PlaySoundAtLocation(Sound, ThisWorld, VolumeMultiplier, PitchMultiplier, StartTime, Location, Rotation, AttenuationSettings, ConcurrencySettings, MoveTemp(Params), ActiveSoundOwner)
```

<a id="sym-1328546"></a>

## UGameplayStatics::SpawnSoundAtLocation

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1732 · function

```
UAudioComponent * UGameplayStatics::SpawnSoundAtLocation(const UObject * WorldContextObject,USoundBase * Sound,FVector Location,FRotator Rotation,float VolumeMultiplier,float PitchMultiplier,float StartTime,USoundAttenuation * AttenuationSettings,USoundConcurrency * ConcurrencySettings,bool bAutoDestroy)
```

AST · строки 1732–1777

```
1734 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UGameplayStatics_SpawnSoundAtLocation)
1736 Если (!Sound || !GEngine || !GEngine->UseSound())
1738   Возвращает nullptr
1741 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1742 Если (!ThisWorld || !ThisWorld->bAllowAudioPlayback || ThisWorld->IsNetMode(NM_DedicatedServer))
1744   Возвращает nullptr
1747 Объявляет — const bool bIsInGameWorld = ThisWorld->IsGameWorld();
1750 Объявляет — AActor* WorldContextOwner = GameplayStatics::GetActorOwnerFromWorldContextObject(const_cast<UObject*>(WorldContextObject));
1752 Объявляет — FAudioDevice::FCreateComponentParams Params(ThisWorld, WorldContextOwner);
1753 Вызывает Params.SetLocation(Location)
1754 Записывает в Params.AttenuationSettings значение AttenuationSettings
1756 Если (ConcurrencySettings)
1758   Вызывает Params.ConcurrencySet.Add(ConcurrencySettings)
1761 Объявляет — UAudioComponent* AudioComponent = FAudioDevice::CreateComponent(Sound, Params);
1763 Если (AudioComponent)
1765   Вызывает AudioComponent->SetWorldLocationAndRotation(Location, Rotation)
1766   Вызывает AudioComponent->SetVolumeMultiplier(VolumeMultiplier)
1767   Вызывает AudioComponent->SetPitchMultiplier(PitchMultiplier)
1768   Записывает в AudioComponent->bAllowSpatialization значение Params.ShouldUseAttenuation()
1769   Записывает в AudioComponent->bIsUISound значение !bIsInGameWorld
1770   Записывает в AudioComponent->bAutoDestroy значение bAutoDestroy
1771   Записывает в AudioComponent->SubtitlePriority значение Sound->GetSubtitlePriority()
1772   Записывает в AudioComponent->bStopWhenOwnerDestroyed значение false
1773   Вызывает AudioComponent->Play(StartTime)
1776 Возвращает AudioComponent
```

<a id="sym-1328547"></a>

## UGameplayStatics::SpawnSoundAttached

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1779 · function

```
UAudioComponent * UGameplayStatics::SpawnSoundAttached(USoundBase * Sound,USceneComponent * AttachToComponent,FName AttachPointName,FVector Location,FRotator Rotation,EAttachLocation::Type LocationType,bool bStopWhenAttachedToDestroyed,float VolumeMultiplier,float PitchMultiplier,float StartTime,USoundAttenuation * AttenuationSettings,USoundConcurrency * ConcurrencySettings,bool bAutoDestroy)
```

AST · строки 1779–1865

```
1781 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UGameplayStatics_SpawnSoundAttached)
1783 Если (!Sound)
1785   Возвращает nullptr
1788 Если (!AttachToComponent)
1790   Вызывает UE_LOGF(LogScript, Warning, "UGameplayStatics::SpawnSoundAttached: NULL AttachComponent specified! Trying to spawn sound [%ls],", *Sound->GetName())
1791   Возвращает nullptr
1794 Объявляет — UWorld* const ThisWorld = AttachToComponent->GetWorld();
1795 Если (ThisWorld && ThisWorld->IsNetMode(NM_DedicatedServer))
1798   Возвращает nullptr
1802 Объявляет — FVector TestLocation = Location;
1803 Если (LocationType == EAttachLocation::KeepRelativeOffset)
1805   Если (AttachPointName != NAME_None)
1807     Записывает в TestLocation значение AttachToComponent->GetSocketTransform(AttachPointName).TransformPosition(Location)
1809   Иначе
1811     Записывает в TestLocation значение AttachToComponent->GetComponentTransform().TransformPosition(Location)
1814 Иначе
1814   Если (LocationType == EAttachLocation::SnapToTarget || LocationType == EAttachLocation::SnapToTargetIncludingScale)
1817     Записывает в TestLocation значение AttachToComponent->GetSocketLocation(AttachPointName)
1820 Объявляет — FAudioDevice::FCreateComponentParams Params(ThisWorld, AttachToComponent->GetOwner());
1821 Вызывает Params.SetLocation(TestLocation)
1822 Записывает в Params.bStopWhenOwnerDestroyed значение bStopWhenAttachedToDestroyed
1823 Записывает в Params.AttenuationSettings значение AttenuationSettings
1825 Если (ConcurrencySettings)
1827   Вызывает Params.ConcurrencySet.Add(ConcurrencySettings)
1830 Объявляет — UAudioComponent* AudioComponent = FAudioDevice::CreateComponent(Sound, Params);
1831 Если (AudioComponent)
1833   Если (UWorld* ComponentWorld = AudioComponent->GetWorld())
1835     Объявляет — const bool bIsInGameWorld = ComponentWorld->IsGameWorld();
1837     Если (LocationType == EAttachLocation::SnapToTarget || LocationType == EAttachLocation::SnapToTargetIncludingScale)
1839       Вызывает AudioComponent->AttachToComponent(AttachToComponent, FAttachmentTransformRules::SnapToTargetNotIncludingScale, AttachPointName)
1841     Иначе
1843       Вызывает AudioComponent->AttachToComponent(AttachToComponent, FAttachmentTransformRules::KeepRelativeTransform, AttachPointName)
1844       Если (LocationType == EAttachLocation::KeepWorldPosition)
1846         Вызывает AudioComponent->SetWorldLocationAndRotation(Location, Rotation)
1848       Иначе
1850         Вызывает AudioComponent->SetRelativeLocationAndRotation(Location, Rotation)
1854     Вызывает AudioComponent->SetVolumeMultiplier(VolumeMultiplier)
1855     Вызывает AudioComponent->SetPitchMultiplier(PitchMultiplier)
1856     Записывает в AudioComponent->bAllowSpatialization значение Params.ShouldUseAttenuation()
1857     Записывает в AudioComponent->bIsUISound значение !bIsInGameWorld
1858     Записывает в AudioComponent->bAutoDestroy значение bAutoDestroy
1859     Записывает в AudioComponent->SubtitlePriority значение Sound->GetSubtitlePriority()
1860     Вызывает AudioComponent->Play(StartTime)
1864 Возвращает AudioComponent
```

<a id="sym-1328548"></a>

## UGameplayStatics::PlayDialogue2D

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1867 · function

```
void UGameplayStatics::PlayDialogue2D(const UObject * WorldContextObject,UDialogueWave * Dialogue,const FDialogueContext & Context,float VolumeMultiplier,float PitchMultiplier,float StartTime)
```

AST · строки 1867–1873

```
1869 Если (Dialogue)
1871   Вызывает PlaySound2D(WorldContextObject, Dialogue->GetWaveFromContext(Context), VolumeMultiplier, PitchMultiplier, StartTime)
```

<a id="sym-1328549"></a>

## UGameplayStatics::SpawnDialogue2D

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1875 · function

```
UAudioComponent * UGameplayStatics::SpawnDialogue2D(const UObject * WorldContextObject,UDialogueWave * Dialogue,const FDialogueContext & Context,float VolumeMultiplier,float PitchMultiplier,float StartTime,bool bAutoDestroy)
```

AST · строки 1875–1882

```
1877 Если (Dialogue)
1879   Возвращает SpawnSound2D(WorldContextObject, Dialogue->GetWaveFromContext(Context), VolumeMultiplier, PitchMultiplier, StartTime, nullptr, false, bAutoDestroy)
1881 Возвращает nullptr
```

<a id="sym-1328550"></a>

## UGameplayStatics::PlayDialogueAtLocation

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1884 · function

```
void UGameplayStatics::PlayDialogueAtLocation(const UObject * WorldContextObject,UDialogueWave * Dialogue,const FDialogueContext & Context,FVector Location,FRotator Rotation,float VolumeMultiplier,float PitchMultiplier,float StartTime,USoundAttenuation * AttenuationSettings)
```

AST · строки 1884–1890

```
1886 Если (Dialogue)
1888   Вызывает PlaySoundAtLocation(WorldContextObject, Dialogue->GetWaveFromContext(Context), Location, Rotation, VolumeMultiplier, PitchMultiplier, StartTime, AttenuationSettings)
```

<a id="sym-1328551"></a>

## UGameplayStatics::SpawnDialogueAtLocation

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1892 · function

```
UAudioComponent * UGameplayStatics::SpawnDialogueAtLocation(const UObject * WorldContextObject,UDialogueWave * Dialogue,const FDialogueContext & Context,FVector Location,FRotator Rotation,float VolumeMultiplier,float PitchMultiplier,float StartTime,USoundAttenuation * AttenuationSettings,bool bAutoDestroy)
```

AST · строки 1892–1899

```
1894 Если (Dialogue)
1896   Возвращает SpawnSoundAtLocation(WorldContextObject, Dialogue->GetWaveFromContext(Context), Location, Rotation, VolumeMultiplier, PitchMultiplier, StartTime, AttenuationSettings, nullptr, bAutoDestroy)
1898 Возвращает nullptr
```

<a id="sym-1328552"></a>

## UGameplayStatics::SpawnDialogueAttached

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1901 · function

```
UAudioComponent * UGameplayStatics::SpawnDialogueAttached(UDialogueWave * Dialogue,const FDialogueContext & Context,USceneComponent * AttachToComponent,FName AttachPointName,FVector Location,FRotator Rotation,EAttachLocation::Type LocationType,bool bStopWhenAttachedToDestroyed,float VolumeMultiplier,float PitchMultiplier,float StartTime,USoundAttenuation * AttenuationSettings,bool bAutoDestroy)
```

AST · строки 1901–1908

```
1903 Если (Dialogue)
1905   Возвращает SpawnSoundAttached(Dialogue->GetWaveFromContext(Context), AttachToComponent, AttachPointName, Location, Rotation, LocationType, bStopWhenAttachedToDestroyed, VolumeMultiplier, PitchMultiplier, StartTime, AttenuationSettings, nullptr, bAutoDestroy)
1907 Возвращает nullptr
```

<a id="sym-1328553"></a>

## UGameplayStatics::SetSubtitlesEnabled

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1910 · function

```
void UGameplayStatics::SetSubtitlesEnabled(bool bEnabled)
```

AST · строки 1910–1916

```
1912 Если (GEngine)
1914   Записывает в GEngine->bSubtitlesEnabled значение bEnabled
```

<a id="sym-1328554"></a>

## UGameplayStatics::AreSubtitlesEnabled

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1918 · function

```
bool UGameplayStatics::AreSubtitlesEnabled()
```

AST · строки 1918–1925

```
1920 Если (GEngine)
1922   Возвращает GEngine->bSubtitlesEnabled
1924 Возвращает 0
```

<a id="sym-1328555"></a>

## UGameplayStatics::SetBaseSoundMix

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1927 · function

```
void UGameplayStatics::SetBaseSoundMix(const UObject * WorldContextObject,USoundMix * InSoundMix)
```

AST · строки 1927–1944

```
1929 Если (!InSoundMix || !GEngine || !GEngine->UseSound())
1931   Завершает вызов без значения
1934 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1935 Если (!ThisWorld || !ThisWorld->bAllowAudioPlayback)
1937   Завершает вызов без значения
1940 Если (FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
1942   Вызывает AudioDevice->SetBaseSoundMix(InSoundMix)
```

<a id="sym-1328556"></a>

## UGameplayStatics::PushSoundMixModifier

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1946 · function

```
void UGameplayStatics::PushSoundMixModifier(const UObject * WorldContextObject,USoundMix * InSoundMixModifier)
```

AST · строки 1946–1963

```
1948 Если (!InSoundMixModifier || !GEngine || !GEngine->UseSound())
1950   Завершает вызов без значения
1953 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1954 Если (!ThisWorld || !ThisWorld->bAllowAudioPlayback)
1956   Завершает вызов без значения
1959 Если (FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
1961   Вызывает AudioDevice->PushSoundMixModifier(InSoundMixModifier)
```

<a id="sym-1328557"></a>

## UGameplayStatics::PrimeSound

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1965 · function

```
void UGameplayStatics::PrimeSound(USoundBase * InSound)
```

AST · строки 1965–1987

```
1967 Если (!InSound || !GEngine || !GEngine->UseSound())
1969   Завершает вызов без значения
1972 Если (USoundCue* InSoundCue = Cast<USoundCue>(InSound))
1974   Вызывает InSoundCue->PrimeSoundCue()
1976 Иначе
1976   Если (USoundWave* InSoundWave = Cast<USoundWave>(InSound))
1978     Ветка препроцессора — #if WITH_EDITORONLY_DATA
1979       Вызывает InSoundWave->CachePlatformData(false)
1982     Если (InSoundWave->HasStreamingChunks() && InSoundWave->GetNumChunks() > 1)
1984       Вызывает IStreamingManager::Get().GetAudioStreamingManager().RequestChunk(InSoundWave->GetSoundWaveProxy()->GetSoundWaveDataRef(), 1, [](EAudioChunkLoadResult) {})
```

<a id="sym-1328558"></a>

## UGameplayStatics::PrimeSound::__anonb08af0a30102

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1984 · function

```
UGameplayStatics::PrimeSound::__anonb08af0a30102(EAudioChunkLoadResult)
```

Лямбда AST · строки 1984–1984

```
1984 Захват лямбды — []
1984 Пустое тело функции.
```

<a id="sym-1328559"></a>

## UGameplayStatics::GetAvailableSpatialPluginNames

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 1989 · function

```
TArray<FName> UGameplayStatics::GetAvailableSpatialPluginNames(const UObject * WorldContextObject)
```

AST · строки 1989–2000

```
1991 Если (const UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
1993   Если (FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
1995     Возвращает AudioDevice->GetAvailableSpatializationPluginNames()
1999 Возвращает {}
```

<a id="sym-1328560"></a>

## UGameplayStatics::GetActiveSpatialPluginName

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2002 · function

```
FName UGameplayStatics::GetActiveSpatialPluginName(const UObject * WorldContextObject)
```

AST · строки 2002–2013

```
2004 Если (const UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2006   Если (FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
2008     Возвращает AudioDevice->GetCurrentSpatializationPluginInterfaceInfo().PluginName
2012 Возвращает {}
```

<a id="sym-1328561"></a>

## UGameplayStatics::SetActiveSpatialPluginByName

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2015 · function

```
bool UGameplayStatics::SetActiveSpatialPluginByName(const UObject * WorldContextObject,FName InPluginName)
```

AST · строки 2015–2026

```
2017 Если (const UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2019   Если (FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
2021     Возвращает AudioDevice->SetCurrentSpatializationPlugin(InPluginName)
2025 Возвращает {}
```

<a id="sym-1328562"></a>

## UGameplayStatics::PrimeAllSoundsInSoundClass

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2028 · function

```
void UGameplayStatics::PrimeAllSoundsInSoundClass(class USoundClass * InSoundClass)
```

AST · строки 2028–2038

```
2030 Цикл — for (TObjectIterator<USoundWave> Itr; Itr; ++Itr)
2032   Объявляет — const USoundClass* SoundClass = Itr->GetSoundClass();
2033   Если (SoundClass && (SoundClass->GetName() == InSoundClass->GetName()))
2035     Вызывает PrimeSound(*Itr)
```

<a id="sym-1328563"></a>

## UGameplayStatics::UnRetainAllSoundsInSoundClass

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2040 · function

```
void UGameplayStatics::UnRetainAllSoundsInSoundClass(USoundClass * InSoundClass)
```

AST · строки 2040–2050

```
2042 Цикл — for (TObjectIterator<USoundWave> Itr; Itr; ++Itr)
2044   Объявляет — const USoundClass* SoundClass = Itr->GetSoundClass();
2045   Если (SoundClass && (SoundClass->GetName() == InSoundClass->GetName()))
2047     Вызывает Itr->ReleaseCompressedAudio()
```

<a id="sym-1328564"></a>

## UGameplayStatics::SetSoundMixClassOverride

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2052 · function

```
void UGameplayStatics::SetSoundMixClassOverride(const UObject * WorldContextObject,class USoundMix * InSoundMixModifier,class USoundClass * InSoundClass,float Volume,float Pitch,float FadeInTime,bool bApplyToChildren)
```

AST · строки 2052–2069

```
2054 Если (!InSoundMixModifier || !GEngine || !GEngine->UseSound())
2056   Завершает вызов без значения
2059 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2060 Если (!ThisWorld || !ThisWorld->bAllowAudioPlayback)
2062   Завершает вызов без значения
2065 Если (FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
2067   Вызывает AudioDevice->SetSoundMixClassOverride(InSoundMixModifier, InSoundClass, Volume, Pitch, FadeInTime, bApplyToChildren)
```

<a id="sym-1328565"></a>

## UGameplayStatics::ClearSoundMixClassOverride

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2071 · function

```
void UGameplayStatics::ClearSoundMixClassOverride(const UObject * WorldContextObject,class USoundMix * InSoundMixModifier,class USoundClass * InSoundClass,float FadeOutTime)
```

AST · строки 2071–2088

```
2073 Если (!InSoundMixModifier || !GEngine || !GEngine->UseSound())
2075   Завершает вызов без значения
2078 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2079 Если (!ThisWorld || !ThisWorld->bAllowAudioPlayback)
2081   Завершает вызов без значения
2084 Если (FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
2086   Вызывает AudioDevice->ClearSoundMixClassOverride(InSoundMixModifier, InSoundClass, FadeOutTime)
```

<a id="sym-1328566"></a>

## UGameplayStatics::PopSoundMixModifier

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2090 · function

```
void UGameplayStatics::PopSoundMixModifier(const UObject * WorldContextObject,USoundMix * InSoundMixModifier)
```

AST · строки 2090–2107

```
2092 Если (InSoundMixModifier == nullptr || GEngine == nullptr || !GEngine->UseSound())
2094   Завершает вызов без значения
2097 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2098 Если (ThisWorld == nullptr || !ThisWorld->bAllowAudioPlayback)
2100   Завершает вызов без значения
2103 Если (FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
2105   Вызывает AudioDevice->PopSoundMixModifier(InSoundMixModifier)
```

<a id="sym-1328567"></a>

## UGameplayStatics::ClearSoundMixModifiers

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2109 · function

```
void UGameplayStatics::ClearSoundMixModifiers(const UObject * WorldContextObject)
```

AST · строки 2109–2126

```
2111 Если (!GEngine || !GEngine->UseSound())
2113   Завершает вызов без значения
2116 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2117 Если (!ThisWorld || !ThisWorld->bAllowAudioPlayback)
2119   Завершает вызов без значения
2122 Если (FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
2124   Вызывает AudioDevice->ClearSoundMixModifiers()
```

<a id="sym-1328568"></a>

## UGameplayStatics::ActivateReverbEffect

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2128 · function

```
void UGameplayStatics::ActivateReverbEffect(const UObject * WorldContextObject,class UReverbEffect * ReverbEffect,FName TagName,float Priority,float Volume,float FadeTime)
```

AST · строки 2128–2145

```
2130 Если (ReverbEffect == nullptr || !GEngine || !GEngine->UseSound())
2132   Завершает вызов без значения
2135 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2136 Если (!ThisWorld || !ThisWorld->bAllowAudioPlayback)
2138   Завершает вызов без значения
2141 Если (FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
2143   Вызывает AudioDevice->ActivateReverbEffect(ReverbEffect, TagName, Priority, Volume, FadeTime)
```

<a id="sym-1328569"></a>

## UGameplayStatics::DeactivateReverbEffect

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2147 · function

```
void UGameplayStatics::DeactivateReverbEffect(const UObject * WorldContextObject,FName TagName)
```

AST · строки 2147–2164

```
2149 Если (GEngine == nullptr || !GEngine->UseSound())
2151   Завершает вызов без значения
2154 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2155 Если (!ThisWorld || !ThisWorld->bAllowAudioPlayback)
2157   Завершает вызов без значения
2160 Если (FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
2162   Вызывает AudioDevice->DeactivateReverbEffect(TagName)
```

<a id="sym-1328570"></a>

## UGameplayStatics::GetCurrentReverbEffect

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2166 · function

```
class:UReverbEffect * UGameplayStatics::GetCurrentReverbEffect(const UObject * WorldContextObject)
```

AST · строки 2166–2184

```
2168 Если (GEngine == nullptr || !GEngine->UseSound())
2170   Возвращает nullptr
2173 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2174 Если (!ThisWorld || !ThisWorld->bAllowAudioPlayback)
2176   Возвращает nullptr
2179 Если (FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
2181   Возвращает AudioDevice->GetCurrentReverbEffect()
2183 Возвращает nullptr
```

<a id="sym-1328571"></a>

## UGameplayStatics::SetMaxAudioChannelsScaled

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2186 · function

```
void UGameplayStatics::SetMaxAudioChannelsScaled(const UObject * WorldContextObject,float MaxChannelCountScale)
```

AST · строки 2186–2203

```
2188 Если (GEngine == nullptr || !GEngine->UseSound())
2190   Завершает вызов без значения
2193 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2194 Если (!ThisWorld || !ThisWorld->bAllowAudioPlayback)
2196   Завершает вызов без значения
2199 Если (FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
2201   Вызывает AudioDevice->SetMaxChannelsScaled(MaxChannelCountScale)
```

<a id="sym-1328572"></a>

## UGameplayStatics::GetMaxAudioChannelCount

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2205 · function

```
int32 UGameplayStatics::GetMaxAudioChannelCount(const UObject * WorldContextObject)
```

AST · строки 2205–2225

```
2207 Если (GEngine == nullptr || !GEngine->UseSound())
2209   Возвращает 0
2213 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2214 Если (!ThisWorld || !ThisWorld->bAllowAudioPlayback)
2216   Возвращает 0
2219 Если (FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
2221   Возвращает AudioDevice->GetMaxChannels()
2224 Возвращает 0
```

<a id="sym-1328573"></a>

## CreateDecalComponent

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2228 · function

```
UDecalComponent * CreateDecalComponent(class UMaterialInterface * DecalMaterial,FVector DecalSize,UWorld * World,AActor * Actor,float LifeSpan)
```

AST · строки 2228–2248

```
2230 Если (World == nullptr || World->GetNetMode() == NM_DedicatedServer)
2232   Возвращает nullptr
2235 Объявляет — UDecalComponent* DecalComp = NewObject<UDecalComponent>((Actor ? Actor : (UObject*)World));
2236 Записывает в DecalComp->bAllowAnyoneToDestroyMe значение true
2237 Вызывает DecalComp->SetDecalMaterial(DecalMaterial)
2238 Записывает в DecalComp->DecalSize значение DecalSize
2239 Вызывает DecalComp->SetUsingAbsoluteScale(true)
2240 Вызывает DecalComp->RegisterComponentWithWorld(World)
2242 Если (LifeSpan > 0.f)
2244   Вызывает DecalComp->SetLifeSpan(LifeSpan)
2247 Возвращает DecalComp
```

<a id="sym-1328574"></a>

## UGameplayStatics::SpawnDecalAtLocation

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2250 · function

```
UDecalComponent * UGameplayStatics::SpawnDecalAtLocation(const UObject * WorldContextObject,class UMaterialInterface * DecalMaterial,FVector DecalSize,FVector Location,FRotator Rotation,float LifeSpan)
```

AST · строки 2250–2265

```
2252 Если (DecalMaterial)
2254   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2256     Объявляет — UDecalComponent* DecalComp = CreateDecalComponent(DecalMaterial, DecalSize, World, World->GetWorldSettings(), LifeSpan);
2257     Если (DecalComp)
2259       Вызывает DecalComp->SetWorldLocationAndRotation(Location, Rotation)
2261     Возвращает DecalComp
2264 Возвращает nullptr
```

<a id="sym-1328575"></a>

## UGameplayStatics::SpawnDecalAttached

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2267 · function

```
UDecalComponent * UGameplayStatics::SpawnDecalAttached(class UMaterialInterface * DecalMaterial,FVector DecalSize,class USceneComponent * AttachToComponent,FName AttachPointName,FVector Location,FRotator Rotation,EAttachLocation::Type LocationType,float LifeSpan)
```

AST · строки 2267–2307

```
2269 Если (DecalMaterial)
2271   Если (!AttachToComponent)
2273     Вызывает UE_LOGF(LogScript, Warning, "UGameplayStatics::SpawnDecalAttached: NULL AttachComponent specified!")
2275   Иначе
2277     Объявляет — UPrimitiveComponent* AttachToPrimitive = Cast<UPrimitiveComponent>(AttachToComponent);
2278     Если (!AttachToPrimitive || AttachToPrimitive->bReceivesDecals)
2280       Если (AttachToPrimitive && Cast<AWorldSettings>(AttachToPrimitive->GetOwner()))
2283         Возвращает SpawnDecalAtLocation(AttachToPrimitive->GetOwner(), DecalMaterial, DecalSize, Location, Rotation, LifeSpan)
2285       Иначе
2287         Объявляет — UDecalComponent* DecalComp = CreateDecalComponent(DecalMaterial, DecalSize, AttachToComponent->GetWorld(), AttachToComponent->GetOwner(), LifeSpan);
2288         Если (DecalComp)
2290           Вызывает DecalComp->AttachToComponent(AttachToComponent, FAttachmentTransformRules::KeepRelativeTransform, AttachPointName)
2291           Если (LocationType == EAttachLocation::KeepWorldPosition)
2293             Вызывает DecalComp->SetWorldLocationAndRotation(Location, Rotation)
2295           Иначе
2297             Вызывает DecalComp->SetRelativeLocationAndRotation(Location, Rotation)
2301         Возвращает DecalComp
2306 Возвращает nullptr
```

<a id="sym-1328576"></a>

## CreateForceFeedbackComponent

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2309 · function

```
UForceFeedbackComponent * CreateForceFeedbackComponent(UForceFeedbackEffect * FeedbackEffect,AActor * Actor,const bool bLooping,const float IntensityMultiplier,UForceFeedbackAttenuation * AttenuationSettings,const bool bAutoDestroy)
```

AST · строки 2309–2321

```
2311 Объявляет — UForceFeedbackComponent* ForceFeedbackComp = NewObject<UForceFeedbackComponent>(Actor);
2312 Записывает в ForceFeedbackComp->bAutoActivate значение false
2313 Записывает в ForceFeedbackComp->bAutoDestroy значение bAutoDestroy
2314 Записывает в ForceFeedbackComp->bLooping значение bLooping
2315 Записывает в ForceFeedbackComp->ForceFeedbackEffect значение FeedbackEffect
2316 Записывает в ForceFeedbackComp->IntensityMultiplier значение IntensityMultiplier
2317 Записывает в ForceFeedbackComp->AttenuationSettings значение AttenuationSettings
2318 Вызывает ForceFeedbackComp->RegisterComponent()
2320 Возвращает ForceFeedbackComp
```

<a id="sym-1328577"></a>

## UGameplayStatics::SpawnForceFeedbackAtLocation

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2323 · function

```
UForceFeedbackComponent * UGameplayStatics::SpawnForceFeedbackAtLocation(const UObject * WorldContextObject,UForceFeedbackEffect * ForceFeedbackEffect,const FVector Location,const FRotator Rotation,const bool bLooping,const float IntensityMultiplier,const float StartTime,UForceFeedbackAttenuation * AttenuationSettings,const bool bAutoDestroy)
```

AST · строки 2323–2336

```
2325 Если (ForceFeedbackEffect)
2327   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2329     Объявляет — UForceFeedbackComponent* ForceFeedbackComp = CreateForceFeedbackComponent(ForceFeedbackEffect, World->GetWorldSettings(), bLooping, IntensityMultiplier, AttenuationSettings, bAutoDestroy);
2330     Вызывает ForceFeedbackComp->SetWorldLocationAndRotation(Location, Rotation)
2331     Вызывает ForceFeedbackComp->Play(StartTime)
2332     Возвращает ForceFeedbackComp
2335 Возвращает nullptr
```

<a id="sym-1328578"></a>

## UGameplayStatics::SpawnForceFeedbackAttached

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2338 · function

```
UForceFeedbackComponent * UGameplayStatics::SpawnForceFeedbackAttached(UForceFeedbackEffect * ForceFeedbackEffect,USceneComponent * AttachToComponent,FName AttachPointName,FVector Location,FRotator Rotation,EAttachLocation::Type LocationType,const bool bStopWhenAttachedToDestroyed,const bool bLooping,const float IntensityMultiplier,const float StartTime,UForceFeedbackAttenuation * AttenuationSettings,const bool bAutoDestroy)
```

AST · строки 2338–2357

```
2340 Если (ForceFeedbackEffect && AttachToComponent)
2342   Объявляет — UForceFeedbackComponent* ForceFeedbackComp = CreateForceFeedbackComponent(ForceFeedbackEffect, AttachToComponent->GetOwner(), bLooping, IntensityMultiplier, AttenuationSettings, bAutoDestroy);
2343   Записывает в ForceFeedbackComp->bStopWhenOwnerDestroyed значение bStopWhenAttachedToDestroyed
2344   Вызывает ForceFeedbackComp->AttachToComponent(AttachToComponent, FAttachmentTransformRules::KeepRelativeTransform, AttachPointName)
2345   Если (LocationType == EAttachLocation::KeepWorldPosition)
2347     Вызывает ForceFeedbackComp->SetWorldLocationAndRotation(Location, Rotation)
2349   Иначе
2351     Вызывает ForceFeedbackComp->SetRelativeLocationAndRotation(Location, Rotation)
2353   Вызывает ForceFeedbackComp->Play(StartTime)
2354   Возвращает ForceFeedbackComp
2356 Возвращает nullptr
```

<a id="sym-1328579"></a>

## UGameplayStatics::CreateSaveGameObject

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2361 · function

```
USaveGame * UGameplayStatics::CreateSaveGameObject(TSubclassOf<USaveGame> SaveGameClass)
```

AST · строки 2361–2369

```
2364 Если (*SaveGameClass && (*SaveGameClass != USaveGame::StaticClass()))
2366   Возвращает NewObject<USaveGame>(GetTransientPackage(), SaveGameClass)
2368 Возвращает nullptr
```

<a id="sym-1328580"></a>

## UGameplayStatics::SaveGameToMemory

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2371 · function

```
bool UGameplayStatics::SaveGameToMemory(USaveGame * SaveGameObject,TArray<uint8> & OutSaveData)
```

AST · строки 2371–2388

```
2373 Если (SaveGameObject)
2375   Объявляет — FMemoryWriter MemoryWriter(OutSaveData, true);
2377   Объявляет — FSaveGameHeader SaveHeader(SaveGameObject->GetClass());
2378   Вызывает SaveHeader.Write(MemoryWriter)
2381   Объявляет — FObjectAndNameAsStringProxyArchive Ar(MemoryWriter, false);
2382   Вызывает SaveGameObject->Serialize(Ar)
2384   Возвращает true
2387 Возвращает false
```

<a id="sym-1328581"></a>

## UGameplayStatics::SaveDataToSlot

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2390 · function

```
bool UGameplayStatics::SaveDataToSlot(const TArray<uint8> & InSaveData,const FString & SlotName,const int32 UserIndex)
```

AST · строки 2390–2401

```
2392 Объявляет — ISaveGameSystem* SaveSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem();
2394 Если (SaveSystem && InSaveData.Num() > 0 && SlotName.Len() > 0)
2397   Возвращает SaveSystem->SaveGame(false, *SlotName, UserIndex, InSaveData)
2400 Возвращает false
```

<a id="sym-1328582"></a>

## UGameplayStatics::AsyncSaveGameToSlot

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2403 · function

```
void UGameplayStatics::AsyncSaveGameToSlot(USaveGame * SaveGameObject,const FString & SlotName,const int32 UserIndex,FAsyncSaveGameToSlotDelegate SavedDelegate)
```

AST · строки 2403–2426

```
2405 Объявляет — ISaveGameSystem* SaveSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem();
2407 Объявляет — TSharedRef<TArray<uint8>> ObjectBytes(new TArray<uint8>());
2409 Если (SaveSystem && (SlotName.Len() > 0) && SaveGameToMemory(SaveGameObject, *ObjectBytes) && (ObjectBytes->Num() > 0) )
2412   Объявляет — FPlatformUserId PlatformUserId = FPlatformMisc::GetPlatformUserForUserIndex(UserIndex);
2414   Вызывает SaveSystem->SaveGameAsync(false, *SlotName, PlatformUserId, ObjectBytes, [SavedDelegate, UserIndex](const FString& SlotName, FPlatformUserId PlatformUserId, bool bSuccess) { check(IsInGameThread()); SavedDelegate.ExecuteIfBound(SlotName, UserIndex, bSuccess); } )
2422 Иначе
2424   Вызывает SavedDelegate.ExecuteIfBound(SlotName, UserIndex, false)
```

<a id="sym-1328583"></a>

## UGameplayStatics::AsyncSaveGameToSlot::__anonb08af0a30202

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2416 · function

```
UGameplayStatics::AsyncSaveGameToSlot::__anonb08af0a30202(const FString& SlotName, FPlatformUserId PlatformUserId, bool bSuccess)
```

Лямбда AST · строки 2416–2419

```
2415 Захват лямбды — [SavedDelegate, UserIndex]
2417 Вызывает check(IsInGameThread())
2418 Вызывает SavedDelegate.ExecuteIfBound(SlotName, UserIndex, bSuccess)
```

<a id="sym-1328584"></a>

## UGameplayStatics::SaveGameToSlot

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2428 · function

```
bool UGameplayStatics::SaveGameToSlot(USaveGame * SaveGameObject,const FString & SlotName,const int32 UserIndex)
```

AST · строки 2428–2437

```
2431 Объявляет — TArray<uint8> ObjectBytes;
2432 Если (SaveGameToMemory(SaveGameObject, ObjectBytes))
2434   Возвращает SaveDataToSlot(ObjectBytes, SlotName, UserIndex)
2436 Возвращает false
```

<a id="sym-1328585"></a>

## UGameplayStatics::DoesSaveGameExist

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2439 · function

```
bool UGameplayStatics::DoesSaveGameExist(const FString & SlotName,const int32 UserIndex)
```

AST · строки 2439–2446

```
2441 Если (ISaveGameSystem* SaveSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem())
2443   Возвращает SaveSystem->DoesSaveGameExist(*SlotName, UserIndex)
2445 Возвращает false
```

<a id="sym-1328586"></a>

## UGameplayStatics::DeleteGameInSlot

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2448 · function

```
bool UGameplayStatics::DeleteGameInSlot(const FString & SlotName,const int32 UserIndex)
```

AST · строки 2448–2455

```
2450 Если (ISaveGameSystem* SaveSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem())
2452   Возвращает SaveSystem->DeleteGame(false, *SlotName, UserIndex)
2454 Возвращает false
```

<a id="sym-1328587"></a>

## UGameplayStatics::LoadGameFromMemory

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2457 · function

```
USaveGame * UGameplayStatics::LoadGameFromMemory(const TArray<uint8> & InSaveData)
```

AST · строки 2457–2489

```
2459 Если (InSaveData.Num() == 0)
2462   Возвращает nullptr
2465 Объявляет — USaveGame* OutSaveGameObject = nullptr;
2467 Объявляет — FMemoryReader MemoryReader(InSaveData, true);
2469 Объявляет — FSaveGameHeader SaveHeader;
2470 Вызывает SaveHeader.Read(MemoryReader)
2473 Объявляет — UClass* SaveGameClass = UClass::TryFindTypeSlow<UClass>(SaveHeader.SaveGameClassName);
2474 Если (SaveGameClass == nullptr)
2476   Записывает в SaveGameClass значение LoadObject<UClass>(nullptr, *SaveHeader.SaveGameClassName)
2480 Если (SaveGameClass != nullptr)
2482   Записывает в OutSaveGameObject значение NewObject<USaveGame>(GetTransientPackage(), SaveGameClass)
2484   Объявляет — FObjectAndNameAsStringProxyArchive Ar(MemoryReader, true);
2485   Вызывает OutSaveGameObject->Serialize(Ar)
2488 Возвращает OutSaveGameObject
```

<a id="sym-1328588"></a>

## UGameplayStatics::LoadDataFromSlot

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2491 · function

```
bool UGameplayStatics::LoadDataFromSlot(TArray<uint8> & OutSaveData,const FString & SlotName,const int32 UserIndex)
```

AST · строки 2491–2506

```
2493 Объявляет — ISaveGameSystem* SaveSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem();
2495 Если (SaveSystem && (SlotName.Len() > 0))
2497   Если (SaveSystem->LoadGame(false, *SlotName, UserIndex, OutSaveData))
2499     Возвращает true
2504 Вызывает OutSaveData.Reset()
2505 Возвращает false
```

<a id="sym-1328589"></a>

## UGameplayStatics::AsyncLoadGameFromSlot

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2508 · function

```
void UGameplayStatics::AsyncLoadGameFromSlot(const FString & SlotName,const int32 UserIndex,FAsyncLoadGameFromSlotDelegate LoadedDelegate)
```

AST · строки 2508–2534

```
2510 Объявляет — ISaveGameSystem* SaveSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem();
2511 Если (SaveSystem && (SlotName.Len() > 0))
2513   Объявляет — FPlatformUserId PlatformUserId = FPlatformMisc::GetPlatformUserForUserIndex(UserIndex);
2515   Вызывает SaveSystem->LoadGameIfExistsAsync(false, *SlotName, PlatformUserId, [LoadedDelegate, UserIndex](const FString& SlotName, FPlatformUserId PlatformUserId, bool bSuccess, const TArray<uint8>& Data) { check(IsInGameThread()); USaveGame* LoadedGame = nullptr; if (bSuccess) { LoadedGame = LoadGameFromMemory(Data); } LoadedDelegate.ExecuteIfBound(SlotName, UserIndex, LoadedGame); } )
2530 Иначе
2532   Вызывает LoadedDelegate.ExecuteIfBound(SlotName, UserIndex, nullptr)
```

<a id="sym-1328590"></a>

## UGameplayStatics::AsyncLoadGameFromSlot::__anonb08af0a30302

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2517 · function

```
UGameplayStatics::AsyncLoadGameFromSlot::__anonb08af0a30302(const FString& SlotName, FPlatformUserId PlatformUserId, bool bSuccess, const TArray<uint8>& Data)
```

Лямбда AST · строки 2517–2527

```
2516 Захват лямбды — [LoadedDelegate, UserIndex]
2518 Вызывает check(IsInGameThread())
2520 Объявляет — USaveGame* LoadedGame = nullptr;
2521 Если (bSuccess)
2523   Записывает в LoadedGame значение LoadGameFromMemory(Data)
2526 Вызывает LoadedDelegate.ExecuteIfBound(SlotName, UserIndex, LoadedGame)
```

<a id="sym-1328591"></a>

## UGameplayStatics::LoadGameFromSlot

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2536 · function

```
USaveGame * UGameplayStatics::LoadGameFromSlot(const FString & SlotName,const int32 UserIndex)
```

AST · строки 2536–2546

```
2539 Объявляет — TArray<uint8> ObjectBytes;
2540 Если (LoadDataFromSlot(ObjectBytes, SlotName, UserIndex))
2542   Возвращает LoadGameFromMemory(ObjectBytes)
2545 Возвращает nullptr
```

<a id="sym-1328592"></a>

## UGameplayStatics::StripSaveGameHeader

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2548 · function

```
FMemoryReader UGameplayStatics::StripSaveGameHeader(const TArray<uint8> & SaveData)
```

AST · строки 2548–2556

```
2550 Объявляет — FMemoryReader MemoryReader(SaveData, /*bIsPersistent =*/true);
2552 Объявляет — FSaveGameHeader SaveHeader;
2553 Вызывает SaveHeader.Read(MemoryReader)
2555 Возвращает MemoryReader
```

<a id="sym-1328593"></a>

## UGameplayStatics::GetWorldDeltaSeconds

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2558 · function

```
double UGameplayStatics::GetWorldDeltaSeconds(const UObject * WorldContextObject)
```

AST · строки 2558–2562

```
2560 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2561 Возвращает World ? World->GetDeltaSeconds() : 0.0
```

<a id="sym-1328594"></a>

## UGameplayStatics::GetTimeSeconds

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2564 · function

```
double UGameplayStatics::GetTimeSeconds(const UObject * WorldContextObject)
```

AST · строки 2564–2568

```
2566 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2567 Возвращает World ? World->GetTimeSeconds() : 0.0
```

<a id="sym-1328595"></a>

## UGameplayStatics::GetUnpausedTimeSeconds

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2570 · function

```
double UGameplayStatics::GetUnpausedTimeSeconds(const UObject * WorldContextObject)
```

AST · строки 2570–2574

```
2572 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2573 Возвращает World ? World->GetUnpausedTimeSeconds() : 0.0
```

<a id="sym-1328596"></a>

## UGameplayStatics::GetRealTimeSeconds

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2576 · function

```
double UGameplayStatics::GetRealTimeSeconds(const UObject * WorldContextObject)
```

AST · строки 2576–2580

```
2578 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2579 Возвращает World ? World->GetRealTimeSeconds() : 0.0
```

<a id="sym-1328597"></a>

## UGameplayStatics::GetAudioTimeSeconds

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2582 · function

```
double UGameplayStatics::GetAudioTimeSeconds(const UObject * WorldContextObject)
```

AST · строки 2582–2586

```
2584 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2585 Возвращает World ? World->GetAudioTimeSeconds() : 0.0
```

<a id="sym-1328598"></a>

## UGameplayStatics::GetAccurateRealTime

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2588 · function

```
void UGameplayStatics::GetAccurateRealTime(int32 & Seconds,double & PartialSeconds)
```

AST · строки 2588–2593

```
2590 Объявляет — double TimeSeconds = FPlatformTime::Seconds() - GStartTime;
2591 Записывает в Seconds значение floor(TimeSeconds)
2592 Записывает в PartialSeconds значение TimeSeconds - double(Seconds)
```

<a id="sym-1328599"></a>

## UGameplayStatics::EnableLiveStreaming

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2595 · function

```
void UGameplayStatics::EnableLiveStreaming(bool Enable)
```

AST · строки 2595–2601

```
2597 Если (IDVRStreamingSystem* StreamingSystem = IPlatformFeaturesModule::Get().GetStreamingSystem())
2599   Вызывает StreamingSystem->EnableStreaming(Enable)
```

<a id="sym-1328600"></a>

## UGameplayStatics::GetPlatformName

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2603 · function

```
FString UGameplayStatics::GetPlatformName()
```

Возвращает результат FPlatformProperties::IniPlatformName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2603–2607

```
2606 Возвращает FPlatformProperties::IniPlatformName()
```

<a id="sym-1328601"></a>

## UGameplayStatics::BlueprintSuggestProjectileVelocity

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2609 · function

```
bool UGameplayStatics::BlueprintSuggestProjectileVelocity(const UObject * WorldContextObject,FVector & OutTossVelocity,FVector StartLocation,FVector EndLocation,float LaunchSpeed,float OverrideGravityZ,ESuggestProjVelocityTraceOption::Type TraceOption,float CollisionRadius,bool bFavorHighArc,bool bDrawDebug,bool bAcceptClosestOnNoSolutions)
```

AST · строки 2609–2621

```
2612 Объявляет — FSuggestProjectileVelocityParameters ProjectileParams = FSuggestProjectileVelocityParameters(WorldContextObject, StartLocation, EndLocation, LaunchSpeed);
2613 Записывает в ProjectileParams.bFavorHighArc значение bFavorHighArc
2614 Записывает в ProjectileParams.CollisionRadius значение CollisionRadius
2615 Записывает в ProjectileParams.OverrideGravityZ значение OverrideGravityZ
2616 Записывает в ProjectileParams.TraceOption значение TraceOption
2617 Записывает в ProjectileParams.bDrawDebug значение bDrawDebug
2618 Записывает в ProjectileParams.bAcceptClosestOnNoSolutions значение bAcceptClosestOnNoSolutions
2620 Возвращает SuggestProjectileVelocity(ProjectileParams, OutTossVelocity)
```

<a id="sym-1328602"></a>

## UGameplayStatics::SuggestProjectileVelocity

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2623 · function

```
bool UGameplayStatics::SuggestProjectileVelocity(const UObject * WorldContextObject,FVector & TossVelocity,FVector StartLocation,FVector EndLocation,float TossSpeed,bool bHighArc,float CollisionRadius,float OverrideGravityZ,ESuggestProjVelocityTraceOption::Type TraceOption,FCollisionResponseParams & ResponseParam,TArray<AActor * > ActorsToIgnore,bool bDrawDebug,bool bAcceptClosestOnNoSolutions)
```

AST · строки 2623–2636

```
2625 Объявляет — FSuggestProjectileVelocityParameters ProjectileParams = FSuggestProjectileVelocityParameters(WorldContextObject,StartLocation, EndLocation, TossSpeed);
2626 Записывает в ProjectileParams.bFavorHighArc значение bHighArc
2627 Записывает в ProjectileParams.CollisionRadius значение CollisionRadius
2628 Записывает в ProjectileParams.OverrideGravityZ значение OverrideGravityZ
2629 Записывает в ProjectileParams.TraceOption значение TraceOption
2630 Записывает в ProjectileParams.ResponseParam значение ResponseParam
2631 Записывает в ProjectileParams.ActorsToIgnore значение ActorsToIgnore
2632 Записывает в ProjectileParams.bDrawDebug значение bDrawDebug
2633 Записывает в ProjectileParams.bAcceptClosestOnNoSolutions значение bAcceptClosestOnNoSolutions
2635 Возвращает SuggestProjectileVelocity(ProjectileParams, TossVelocity)
```

<a id="sym-1328603"></a>

## UGameplayStatics::SuggestProjectileVelocity

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2640 · function

```
bool UGameplayStatics::SuggestProjectileVelocity(const FSuggestProjectileVelocityParameters & ProjectileParams,FVector & OutTossVelocity)
```

AST · строки 2640–2767

```
2642 Объявляет — const FVector FlightDelta = ProjectileParams.End - ProjectileParams.Start;
2643 Объявляет — const FVector DirXY = FlightDelta.GetSafeNormal2D();
2644 Объявляет — const float DeltaXY = FlightDelta.Size2D();
2646 Объявляет — const float DeltaZ = FlightDelta.Z;
2648 Объявляет — const float TossSpeedSq = FMath::Square(ProjectileParams.TossSpeed);
2650 Объявляет — const UWorld* const World = GEngine->GetWorldFromContextObject(ProjectileParams.WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2651 Если (World == nullptr)
2653   Возвращает false
2655 Объявляет — const float GravityZ = FMath::IsNearlyEqual(ProjectileParams.OverrideGravityZ, 0.0f) ? -World->GetGravityZ() : -ProjectileParams.OverrideGravityZ;
2657 Объявляет — FVector PrioritizedProjVelocities[2];
2658 Объявляет — int32 NumSolutions;
2661 Объявляет — const float InsideTheSqrt = FMath::Square(TossSpeedSq) - GravityZ * ((GravityZ * FMath::Square(DeltaXY)) + (2.f * DeltaZ * TossSpeedSq));
2663 Если (InsideTheSqrt < 0.f)
2665   Если (ProjectileParams.bAcceptClosestOnNoSolutions)
2667     Записывает в NumSolutions значение 1
2675     Объявляет — const FVector DirFlightDelta = FlightDelta.GetSafeNormal();
2676     Объявляет — const float AngleToTarget = FMath::Acos(FVector::DotProduct(DirFlightDelta, DirXY));
2677     Объявляет — const float AngleAlpha = UE_PI / 4 - (AngleToTarget / 2) + AngleToTarget;
2678     Объявляет — const FVector Cross = DirXY.Cross(FVector(0, 0, 1));
2679     Объявляет — const FVector TrajectoryHeading = DirXY.RotateAngleAxisRad(AngleAlpha, Cross);
2680     Записывает в PrioritizedProjVelocities[0] значение TrajectoryHeading * ProjectileParams.TossSpeed
2682   Иначе
2684     Возвращает false
2687 Иначе
2690   Записывает в NumSolutions значение 2
2692   Объявляет — const float SqrtPart = FMath::Sqrt(InsideTheSqrt);
2695   Объявляет — const float TanSolutionAngleA = (TossSpeedSq + SqrtPart) / (GravityZ * DeltaXY);
2697   Объявляет — const float TanSolutionAngleB = (TossSpeedSq - SqrtPart) / (GravityZ * DeltaXY);
2700   Объявляет — const float MagXYSq_A = TossSpeedSq / (FMath::Square(TanSolutionAngleA) + 1.f);
2701   Объявляет — const float MagXYSq_B = TossSpeedSq / (FMath::Square(TanSolutionAngleB) + 1.f);
2703   Объявляет — float PrioritizedSolutionsMagXYSq[2];
2704   Записывает в PrioritizedSolutionsMagXYSq[0] значение ProjectileParams.bFavorHighArc ? FMath::Min(MagXYSq_A, MagXYSq_B) : FMath::Max(MagXYSq_A, MagXYSq_B)
2705   Записывает в PrioritizedSolutionsMagXYSq[1] значение ProjectileParams.bFavorHighArc ? FMath::Max(MagXYSq_A, MagXYSq_B) : FMath::Min(MagXYSq_A, MagXYSq_B)
2707   Объявляет — float PrioritizedSolutionZSign[2];
2708   Записывает в PrioritizedSolutionZSign[0] значение ProjectileParams.bFavorHighArc ? (MagXYSq_A < MagXYSq_B) ? FMath::Sign(TanSolutionAngleA) : FMath::Sign(TanSolutionAngleB) : (MagXYSq_A > MagXYSq_B) ? FMath::Sign(TanSolutionAngleA) : FMath::Sign(TanSolutionAngleB)
2711   Записывает в PrioritizedSolutionZSign[1] значение ProjectileParams.bFavorHighArc ? (MagXYSq_A > MagXYSq_B) ? FMath::Sign(TanSolutionAngleA) : FMath::Sign(TanSolutionAngleB) : (MagXYSq_A < MagXYSq_B) ? FMath::Sign(TanSolutionAngleA) : FMath::Sign(TanSolutionAngleB)
2716   Цикл — for (int32 CurrentSolutionIdx = 0; (CurrentSolutionIdx < 2); ++CurrentSolutionIdx)
2718     Объявляет — const float MagXY = FMath::Sqrt(PrioritizedSolutionsMagXYSq[CurrentSolutionIdx]);
2719     Объявляет — const float MagZ = FMath::Sqrt(TossSpeedSq - PrioritizedSolutionsMagXYSq[CurrentSolutionIdx]);
2720     Объявляет — const float ZSign = PrioritizedSolutionZSign[CurrentSolutionIdx];
2722     Записывает в PrioritizedProjVelocities[CurrentSolutionIdx] значение (DirXY * MagXY) + (FVector::UpVector * MagZ * ZSign)
2727 Если (ProjectileParams.TraceOption == ESuggestProjVelocityTraceOption::DoNotTrace)
2729   Записывает в OutTossVelocity значение PrioritizedProjVelocities[0]
2730   Объявляет — const float MagXY = OutTossVelocity.Size2D();
2731   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2732     Если (ProjectileParams.bDrawDebug)
2734       Объявляет — static const float StepSize = 0.125f;
2735       Объявляет — FVector TraceStart = ProjectileParams.Start;
2736       Цикл — for (float Step = 0.f; Step < 1.f; Step += StepSize)
2738         Объявляет — const float TimeInFlight = (Step + StepSize) * DeltaXY / MagXY;
2741         Объявляет — const FVector TraceEnd = ProjectileParams.Start + OutTossVelocity * TimeInFlight + FVector(0.f, 0.f, 0.5f * -GravityZ * FMath::Square(TimeInFlight) - ProjectileParams.CollisionRadius);
2743         Вызывает DrawDebugLine(World, TraceStart, TraceEnd, FColor::Yellow, true)
2744         Записывает в TraceStart значение TraceEnd
2748   Возвращает true
2750 Иначе
2753   Объявляет — int32 ValidSolutionIdx = INDEX_NONE;
2755   Цикл — for (int32 SolutionIdx = 0; SolutionIdx < NumSolutions; ++SolutionIdx)
2758     Если (!IsProjectileTrajectoryBlocked(World, ProjectileParams.Start, PrioritizedProjVelocities[SolutionIdx], DeltaXY, GravityZ, ProjectileParams.CollisionRadius, ProjectileParams.TraceOption, ProjectileParams.ResponseParam, ProjectileParams.ActorsToIgnore, ProjectileParams.bDrawDebug))
2760       Записывает в OutTossVelocity значение PrioritizedProjVelocities[SolutionIdx]
2761       Возвращает true
2765   Возвращает false
```

<a id="sym-1328604"></a>

## UGameplayStatics::IsProjectileTrajectoryBlocked

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2769 · function

```
bool UGameplayStatics::IsProjectileTrajectoryBlocked(const UWorld * World,FVector StartLocation,FVector & ProjectileVelocity,float TargetDeltaXY,float GravityZ,float CollisionRadius,ESuggestProjVelocityTraceOption::Type TraceOption,const FCollisionResponseParams & ResponseParam,const TArray<AActor * > & ActorsToIgnore,bool bDrawDebug)
```

AST · строки 2769–2826

```
2773 Объявляет — static const float StepSize = 0.125f;
2774 Объявляет — const float MagXY = ProjectileVelocity.Size2D();
2775 Объявляет — FVector TraceStart = StartLocation;
2777 Цикл — for (float Step = 0.f; Step < 1.f; Step += StepSize)
2779   Объявляет — const float TimeInFlight = (Step + StepSize) * TargetDeltaXY / MagXY;
2782   Объявляет — const FVector TraceEnd = StartLocation + ProjectileVelocity * TimeInFlight + FVector(0.f, 0.f, 0.5f * -GravityZ * FMath::Square(TimeInFlight) - CollisionRadius);
2784   Если ((TraceOption == ESuggestProjVelocityTraceOption::OnlyTraceWhileAscending) && (TraceEnd.Z < TraceStart.Z))
2787     Если (!bDrawDebug)
2791       Выходит из ближайшего цикла или switch — break;
2794   Иначе
2796     Объявляет — FCollisionQueryParams QueryParams(SCENE_QUERY_STAT(SuggestProjVelTrace), true);
2797     Вызывает QueryParams.AddIgnoredActors(ActorsToIgnore)
2798     Если (World->SweepTestByChannel(TraceStart, TraceEnd, FQuat::Identity, ECC_WorldDynamic, FCollisionShape::MakeSphere(CollisionRadius), QueryParams, ResponseParam))
2802       Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2803         Если (bDrawDebug)
2806           Вызывает DrawDebugLine(World, TraceStart, TraceEnd, FColor::Red, true)
2810       Возвращает true
2814   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2815     Если (bDrawDebug)
2817       Вызывает DrawDebugLine(World, TraceStart, TraceEnd, FColor::Yellow, true)
2822   Записывает в TraceStart значение TraceEnd
2825 Возвращает false
```

<a id="sym-1328605"></a>

## UGameplayStatics::PredictProjectilePath

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2829 · function

```
bool UGameplayStatics::PredictProjectilePath(const UObject * WorldContextObject,const FPredictProjectilePathParams & PredictParams,FPredictProjectilePathResult & PredictResult)
```

AST · строки 2829–2938

```
2831 Вызывает PredictResult.Reset()
2832 Объявляет — bool bBlockingHit = false;
2834 Объявляет — UWorld const* const World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2835 Если (World && PredictParams.SimFrequency > UE_KINDA_SMALL_NUMBER)
2837   Объявляет — const float SubstepDeltaTime = 1.f / PredictParams.SimFrequency;
2838   Объявляет — const float GravityZ = FMath::IsNearlyEqual(PredictParams.OverrideGravityZ, 0.0f) ? World->GetGravityZ() : PredictParams.OverrideGravityZ;
2839   Объявляет — const float ProjectileRadius = PredictParams.ProjectileRadius;
2841   Объявляет — FCollisionQueryParams QueryParams(SCENE_QUERY_STAT(PredictProjectilePath), PredictParams.bTraceComplex);
2842   Объявляет — FCollisionObjectQueryParams ObjQueryParams;
2843   Объявляет — const bool bTraceWithObjectType = (PredictParams.ObjectTypes.Num() > 0);
2844   Объявляет — const bool bTracePath = PredictParams.bTraceWithCollision && (PredictParams.bTraceWithChannel || bTraceWithObjectType);
2845   Если (bTracePath)
2847     Вызывает QueryParams.AddIgnoredActors(PredictParams.ActorsToIgnore)
2848     Если (bTraceWithObjectType)
2850       Цикл — for (auto Iter = PredictParams.ObjectTypes.CreateConstIterator(); Iter; ++Iter)
2852         Объявляет — const ECollisionChannel& Channel = UCollisionProfile::Get()->ConvertToCollisionChannel(false, *Iter);
2853         Вызывает ObjQueryParams.AddObjectTypesToQuery(Channel)
2858   Объявляет — FVector CurrentVel = PredictParams.LaunchVelocity;
2859   Объявляет — FVector TraceStart = PredictParams.StartLocation;
2860   Объявляет — FVector TraceEnd = TraceStart;
2861   Объявляет — float CurrentTime = 0.f;
2862   Вызывает PredictResult.PathData.Reserve(FMath::Min(128, FMath::CeilToInt(PredictParams.MaxSimTime * PredictParams.SimFrequency)))
2863   Вызывает PredictResult.AddPoint(TraceStart, CurrentVel, CurrentTime)
2865   Объявляет — FHitResult ObjectTraceHit(NoInit);
2866   Объявляет — FHitResult ChannelTraceHit(NoInit);
2867   Записывает в ObjectTraceHit.Time значение 1.f
2868   Записывает в ChannelTraceHit.Time значение 1.f
2870   Объявляет — const float MaxSimTime = PredictParams.MaxSimTime;
2871   Цикл с условием — while (CurrentTime < MaxSimTime)
2874     Объявляет — const float PreviousTime = CurrentTime;
2875     Объявляет — const float ActualStepDeltaTime = FMath::Min(MaxSimTime - CurrentTime, SubstepDeltaTime);
2876     Обновляет CurrentTime операцией += с ActualStepDeltaTime
2879     Записывает в TraceStart значение TraceEnd
2880     Объявляет — FVector OldVelocity = CurrentVel;
2881     Записывает в CurrentVel значение OldVelocity + FVector(0.f, 0.f, GravityZ * ActualStepDeltaTime)
2882     Записывает в TraceEnd значение TraceStart + (OldVelocity + CurrentVel) * (0.5f * ActualStepDeltaTime)
2883     Вызывает PredictResult.LastTraceDestination.Set(TraceEnd, CurrentVel, CurrentTime)
2885     Если (bTracePath)
2887       Объявляет — bool bObjectHit = false;
2888       Объявляет — bool bChannelHit = false;
2889       Если (bTraceWithObjectType)
2891         Записывает в bObjectHit значение World->SweepSingleByObjectType(ObjectTraceHit, TraceStart, TraceEnd, FQuat::Identity, ObjQueryParams, FCollisionShape::MakeSphere(ProjectileRadius), QueryParams)
2893       Если (PredictParams.bTraceWithChannel)
2895         Записывает в bChannelHit значение World->SweepSingleByChannel(ChannelTraceHit, TraceStart, TraceEnd, FQuat::Identity, PredictParams.TraceChannel, FCollisionShape::MakeSphere(ProjectileRadius), QueryParams)
2899       Если (bObjectHit || bChannelHit)
2902         Записывает в PredictResult.HitResult значение (ObjectTraceHit.Time < ChannelTraceHit.Time) ? ObjectTraceHit : ChannelTraceHit
2903         Объявляет — const float HitTimeDelta = ActualStepDeltaTime * PredictResult.HitResult.Time;
2904         Объявляет — const float TotalTimeAtHit = PreviousTime + HitTimeDelta;
2905         Объявляет — const FVector VelocityAtHit = OldVelocity + FVector(0.f, 0.f, GravityZ * HitTimeDelta);
2906         Вызывает PredictResult.AddPoint(PredictResult.HitResult.Location, VelocityAtHit, TotalTimeAtHit)
2907         Записывает в bBlockingHit значение true
2908         Выходит из ближайшего цикла или switch — break;
2912     Вызывает PredictResult.AddPoint(TraceEnd, CurrentVel, CurrentTime)
2916   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2917     Если (PredictParams.DrawDebugType != EDrawDebugTrace::None)
2919       Объявляет — const bool bPersistent = PredictParams.DrawDebugType == EDrawDebugTrace::Persistent;
2920       Объявляет — const float LifeTime = (PredictParams.DrawDebugType == EDrawDebugTrace::ForDuration) ? PredictParams.DrawDebugTime : 0.f;
2921       Объявляет — const float DrawRadius = (ProjectileRadius > 0.f) ? ProjectileRadius : 5.f;
2924       Перебор — for (const FPredictProjectilePathPointData& PathPt : PredictResult.PathData)
2926         Вызывает ::DrawDebugSphere(World, PathPt.Location, DrawRadius, 12, FColor::Green, bPersistent, LifeTime)
2929       Если (bBlockingHit)
2931         Вызывает ::DrawDebugSphere(World, PredictResult.HitResult.Location, DrawRadius + 1.0f, 12, FColor::Red, bPersistent, LifeTime)
2937 Возвращает bBlockingHit
```

<a id="sym-1328606"></a>

## UGameplayStatics::Blueprint_PredictProjectilePath_Advanced

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2940 · function

```
bool UGameplayStatics::Blueprint_PredictProjectilePath_Advanced(const UObject * WorldContextObject,const FPredictProjectilePathParams & PredictParams,FPredictProjectilePathResult & PredictResult)
```

Возвращает результат PredictProjectilePath с аргументами WorldContextObject, PredictParams, PredictResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2940–2943

```
2942 Возвращает PredictProjectilePath(WorldContextObject, PredictParams, PredictResult)
```

<a id="sym-1328607"></a>

## UGameplayStatics::Blueprint_PredictProjectilePath_ByObjectType

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2946 · function

```
bool UGameplayStatics::Blueprint_PredictProjectilePath_ByObjectType(const UObject * WorldContextObject,FHitResult & OutHit,TArray<FVector> & OutPathPositions,FVector & OutLastTraceDestination,FVector StartPos,FVector LaunchVelocity,bool bTracePath,float ProjectileRadius,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,float DrawDebugTime,float SimFrequency,float MaxSimTime,float OverrideGravityZ)
```

AST · строки 2946–2988

```
2964 Объявляет — FPredictProjectilePathParams Params = FPredictProjectilePathParams(ProjectileRadius, StartPos, LaunchVelocity, MaxSimTime);
2965 Записывает в Params.bTraceWithCollision значение bTracePath
2966 Записывает в Params.bTraceComplex значение bTraceComplex
2967 Записывает в Params.ActorsToIgnore значение ActorsToIgnore
2968 Записывает в Params.DrawDebugType значение DrawDebugType
2969 Записывает в Params.DrawDebugTime значение DrawDebugTime
2970 Записывает в Params.SimFrequency значение SimFrequency
2971 Записывает в Params.OverrideGravityZ значение OverrideGravityZ
2972 Записывает в Params.ObjectTypes значение ObjectTypes
2973 Записывает в Params.bTraceWithChannel значение false
2976 Объявляет — FPredictProjectilePathResult PredictResult;
2977 Объявляет — bool bHit = PredictProjectilePath(WorldContextObject, Params, PredictResult);
2980 Записывает в OutHit значение PredictResult.HitResult
2981 Записывает в OutLastTraceDestination значение PredictResult.LastTraceDestination.Location
2982 Вызывает OutPathPositions.Empty(PredictResult.PathData.Num())
2983 Перебор — for (const FPredictProjectilePathPointData& PathPoint : PredictResult.PathData)
2985   Вызывает OutPathPositions.Add(PathPoint.Location)
2987 Возвращает bHit
```

<a id="sym-1328608"></a>

## UGameplayStatics::Blueprint_PredictProjectilePath_ByTraceChannel

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 2991 · function

```
bool UGameplayStatics::Blueprint_PredictProjectilePath_ByTraceChannel(const UObject * WorldContextObject,FHitResult & OutHit,TArray<FVector> & OutPathPositions,FVector & OutLastTraceDestination,FVector StartPos,FVector LaunchVelocity,bool bTracePath,float ProjectileRadius,TEnumAsByte<ECollisionChannel> TraceChannel,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,float DrawDebugTime,float SimFrequency,float MaxSimTime,float OverrideGravityZ)
```

AST · строки 2991–3032

```
3009 Объявляет — FPredictProjectilePathParams Params = FPredictProjectilePathParams(ProjectileRadius, StartPos, LaunchVelocity, MaxSimTime);
3010 Записывает в Params.bTraceWithCollision значение bTracePath
3011 Записывает в Params.bTraceComplex значение bTraceComplex
3012 Записывает в Params.ActorsToIgnore значение ActorsToIgnore
3013 Записывает в Params.DrawDebugType значение DrawDebugType
3014 Записывает в Params.DrawDebugTime значение DrawDebugTime
3015 Записывает в Params.SimFrequency значение SimFrequency
3016 Записывает в Params.OverrideGravityZ значение OverrideGravityZ
3017 Записывает в Params.TraceChannel значение TraceChannel
3020 Объявляет — FPredictProjectilePathResult PredictResult;
3021 Объявляет — bool bHit = PredictProjectilePath(WorldContextObject, Params, PredictResult);
3024 Записывает в OutHit значение PredictResult.HitResult
3025 Записывает в OutLastTraceDestination значение PredictResult.LastTraceDestination.Location
3026 Вызывает OutPathPositions.Empty(PredictResult.PathData.Num())
3027 Перебор — for (const FPredictProjectilePathPointData& PathPoint : PredictResult.PathData)
3029   Вызывает OutPathPositions.Add(PathPoint.Location)
3031 Возвращает bHit
```

<a id="sym-1328609"></a>

## UGameplayStatics::SuggestProjectileVelocity_CustomArc

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3035 · function

```
bool UGameplayStatics::SuggestProjectileVelocity_CustomArc(const UObject * WorldContextObject,FVector & OutLaunchVelocity,FVector StartPos,FVector EndPos,float OverrideGravityZ,float ArcParam)
```

AST · строки 3035–3071

```
3038 Объявляет — FVector const StartToEnd = EndPos - StartPos;
3039 Объявляет — float const StartToEndDist = StartToEnd.Size();
3041 Объявляет — UWorld const* const World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
3042 Если (World && StartToEndDist > UE_KINDA_SMALL_NUMBER)
3044   Объявляет — const float GravityZ = FMath::IsNearlyEqual(OverrideGravityZ, 0.0f) ? World->GetGravityZ() : OverrideGravityZ;
3047   Объявляет — FVector const StartToEndDir = StartToEnd / StartToEndDist;
3048   Объявляет — FVector LaunchDir = FMath::Lerp(FVector::UpVector, StartToEndDir, ArcParam).GetSafeNormal();
3052   Объявляет — FRotator const LaunchRot = LaunchDir.Rotation();
3053   Объявляет — float const Angle = FMath::DegreesToRadians(LaunchRot.Pitch);
3055   Объявляет — float const Dx = StartToEnd.Size2D();
3056   Объявляет — float const Dz = StartToEnd.Z;
3057   Объявляет — float const NumeratorInsideSqrt = (GravityZ * FMath::Square(Dx) * 0.5f);
3058   Объявляет — float const DenominatorInsideSqrt = (Dz - (Dx * FMath::Tan(Angle))) * FMath::Square(FMath::Cos(Angle));
3059   Объявляет — float const InsideSqrt = NumeratorInsideSqrt / DenominatorInsideSqrt;
3060   Если (InsideSqrt >= 0.f)
3063     Объявляет — float const Speed = FMath::Sqrt(InsideSqrt);
3064     Записывает в OutLaunchVelocity значение LaunchDir * Speed
3065     Возвращает true
3069 Записывает в OutLaunchVelocity значение FVector::ZeroVector
3070 Возвращает false
```

<a id="sym-1328610"></a>

## UGameplayStatics::SuggestProjectileVelocity_MovingTarget

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3073 · function

```
bool UGameplayStatics::SuggestProjectileVelocity_MovingTarget(const UObject * WorldContextObject,FVector & OutLaunchVelocity,FVector ProjectileStartLocation,AActor * TargetActor,FVector TargetLocationOffset,double GravityZOverride,double TimeToTarget,EDrawDebugTrace::Type DrawDebugType,float DrawDebugTime,FLinearColor DrawDebugColor)
```

AST · строки 3073–3178

```
3094 Если (!GEngine)
3096   Возвращает false
3099 Объявляет — const UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
3100 Если (!World)
3102   Возвращает false
3105 Если (!TargetActor)
3107   Возвращает false
3111 Записывает в TimeToTarget значение FMath::Clamp(TimeToTarget, 0.1, TimeToTarget)
3114 Объявляет — FVector TargetVelocity = TargetActor->GetVelocity();
3118 Если (ACharacter* TargetCharacter = Cast<ACharacter>(TargetActor))
3120   Если (UCharacterMovementComponent* TargetMovementComp = TargetCharacter->GetCharacterMovement())
3122     Объявляет — FFindFloorResult FloorResult = TargetMovementComp->CurrentFloor;
3123     Если (TargetMovementComp->IsMovingOnGround() || FloorResult.IsWalkableFloor())
3125       Объявляет — FHitResult FloorHit = FloorResult.HitResult;
3126       Объявляет — const double FloorAngleRadians = FMath::Acos(FloorHit.ImpactNormal.Z);
3129       Объявляет — const double ZMagnitude = TargetVelocity.Size2D() * FMath::Tan(FloorAngleRadians);
3130       Записывает в TargetVelocity.Z значение TargetVelocity.Dot(FloorHit.ImpactNormal) < 0.0 ? ZMagnitude : -ZMagnitude
3136 Объявляет — const FVector TargetCurrentLocationPlusOffset = TargetActor->GetActorLocation() + TargetLocationOffset;
3137 Объявляет — const double GravityZ = FMath::IsNearlyZero(GravityZOverride) ? World->GetGravityZ() : GravityZOverride;
3138 Объявляет — const FVector GravityVector = FVector(0.0, 0.0, GravityZ);
3140 Записывает в OutLaunchVelocity значение (TargetCurrentLocationPlusOffset + (TargetVelocity * TimeToTarget) - ProjectileStartLocation - (0.5 * GravityVector * FMath::Square(TimeToTarget))) / TimeToTarget
3142 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
3143   Если (DrawDebugType != EDrawDebugTrace::None)
3145     Объявляет — const bool bPersistentLines = DrawDebugType == EDrawDebugTrace::Persistent;
3146     Объявляет — const float LifeTime = (DrawDebugType == EDrawDebugTrace::ForDuration) ? DrawDebugTime : 0.f;
3149     Объявляет — const float BoxThickness = 2.f;
3150     Объявляет — const FQuat CurrentRotation = TargetActor->GetActorRotation().Quaternion();
3151     Объявляет — FBox BodyBox(ForceInit);
3152     Объявляет — FVector BoundingBoxExtent = FVector::ZeroVector;
3153     Объявляет — FVector BoundingBoxCenter = TargetActor->GetActorLocation();
3154     Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(TargetActor->GetRootComponent()))
3156       Записывает в BodyBox значение PrimitiveComponent->Bounds.GetBox()
3157       Вызывает BodyBox.GetCenterAndExtents(BoundingBoxCenter, BoundingBoxExtent)
3160     Вызывает DrawDebugBox(World, BoundingBoxCenter, BoundingBoxExtent, DrawDebugColor.ToFColor(true), bPersistentLines, LifeTime, 0, BoxThickness)
3163     Объявляет — const float DirectionalArrowLength = 30.f;
3164     Объявляет — const float DirectionalArrowsize = 5.f;
3165     Объявляет — const float DirectionalArrowThickness = 2.f;
3166     Вызывает DrawDebugDirectionalArrow(World, ProjectileStartLocation, ProjectileStartLocation + OutLaunchVelocity.GetSafeNormal() * DirectionalArrowLength, DirectionalArrowsize, DrawDebugColor.ToFColor(true), bPersistentLines, LifeTime, 0, DirectionalArrowThickness)
3169     Объявляет — const float SphereRadius = 16.f;
3170     Объявляет — const int32 SphereSegments = 16;
3171     Объявляет — const float SphereThickness = 2.f;
3172     Объявляет — const FVector TargetFinalLocation = TargetCurrentLocationPlusOffset + (TargetVelocity * TimeToTarget);
3173     Вызывает DrawDebugSphere(World, TargetFinalLocation, SphereRadius, SphereSegments, DrawDebugColor.ToFColor(true), bPersistentLines, LifeTime, 0, SphereThickness)
3177 Возвращает true
```

<a id="sym-1328611"></a>

## UGameplayStatics::GetWorldOriginLocation

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3180 · function

```
FIntVector UGameplayStatics::GetWorldOriginLocation(const UObject * WorldContextObject)
```

AST · строки 3180–3184

```
3182 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
3183 Возвращает World ? World->OriginLocation : FIntVector::ZeroValue
```

<a id="sym-1328612"></a>

## UGameplayStatics::SetWorldOriginLocation

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3186 · function

```
void UGameplayStatics::SetWorldOriginLocation(const UObject * WorldContextObject,FIntVector NewLocation)
```

AST · строки 3186–3193

```
3188 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
3189 Если ( World )
3191   Вызывает World->RequestNewWorldOrigin(NewLocation)
```

<a id="sym-1328613"></a>

## UGameplayStatics::RebaseLocalOriginOntoZero

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3195 · function

```
FVector UGameplayStatics::RebaseLocalOriginOntoZero(UObject * WorldContextObject,FVector WorldLocation)
```

AST · строки 3195–3198

```
3197 Возвращает FRepMovement::RebaseOntoZeroOrigin(WorldLocation, GetWorldOriginLocation(WorldContextObject))
```

<a id="sym-1328614"></a>

## UGameplayStatics::RebaseZeroOriginOntoLocal

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3200 · function

```
FVector UGameplayStatics::RebaseZeroOriginOntoLocal(UObject * WorldContextObject,FVector WorldLocation)
```

AST · строки 3200–3203

```
3202 Возвращает FRepMovement::RebaseOntoLocalOrigin(WorldLocation, GetWorldOriginLocation(WorldContextObject))
```

<a id="sym-1328615"></a>

## UGameplayStatics::GrassOverlappingSphereCount

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3205 · function

```
int32 UGameplayStatics::GrassOverlappingSphereCount(const UObject * WorldContextObject,const UStaticMesh * Mesh,FVector CenterPosition,float Radius)
```

AST · строки 3205–3232

```
3207 Объявляет — int32 Count = 0;
3209 Объявляет — UWorld* const World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
3210 Если (World)
3212   Объявляет — const FSphere Sphere(CenterPosition, Radius);
3215   Цикл — for (TActorIterator<ALandscapeProxy> It(World); It; ++It)
3217     Объявляет — ALandscapeProxy* L = *It;
3218     Если (L)
3220       Перебор — for (UHierarchicalInstancedStaticMeshComponent const* HComp : L->FoliageComponents)
3222         Если (HComp && (HComp->GetStaticMesh() == Mesh))
3224           Обновляет Count операцией += с HComp->GetOverlappingSphereCount(Sphere)
3231 Возвращает Count
```

<a id="sym-1328616"></a>

## UGameplayStatics::DeprojectScreenToWorld

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3235 · function

```
bool UGameplayStatics::DeprojectScreenToWorld(APlayerController const * Player,const FVector2D & ScreenPosition,FVector & WorldPosition,FVector & WorldDirection)
```

AST · строки 3235–3254

```
3237 Объявляет — ULocalPlayer* const LP = Player ? Player->GetLocalPlayer() : nullptr;
3238 Если (LP && LP->ViewportClient)
3241   Объявляет — FSceneViewProjectionData ProjectionData;
3242   Если (LP->GetProjectionData(LP->ViewportClient->Viewport, /*out*/ ProjectionData))
3244     Объявляет — FMatrix const InvViewProjMatrix = ProjectionData.ComputeViewProjectionMatrix().InverseFast();
3245     Вызывает FSceneView::DeprojectScreenToWorld(ScreenPosition, ProjectionData.GetConstrainedViewRect(), InvViewProjMatrix, /*out*/ WorldPosition, /*out*/ WorldDirection)
3246     Возвращает true
3251 Записывает в WorldPosition значение FVector::ZeroVector
3252 Записывает в WorldDirection значение FVector::ZeroVector
3253 Возвращает false
```

<a id="sym-1328617"></a>

## UGameplayStatics::DeprojectSceneCaptureToWorld

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3256 · function

```
bool UGameplayStatics::DeprojectSceneCaptureToWorld(ASceneCapture2D const * SceneCapture2D,const FVector2D & TargetUV,FVector & WorldPosition,FVector & WorldDirection)
```

AST · строки 3256–3267

```
3258 Если (SceneCapture2D)
3260   Возвращает DeprojectSceneCaptureComponentToWorld(SceneCapture2D->GetCaptureComponent2D(), TargetUV, WorldPosition, WorldDirection)
3264 Записывает в WorldPosition значение FVector::ZeroVector
3265 Записывает в WorldDirection значение FVector::ZeroVector
3266 Возвращает false
```

<a id="sym-1328618"></a>

## UGameplayStatics::DeprojectSceneCaptureComponentToWorld

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3269 · function

```
bool UGameplayStatics::DeprojectSceneCaptureComponentToWorld(USceneCaptureComponent2D * SceneCaptureComponent2D,const FVector2D & TargetUV,FVector & WorldPosition,FVector & WorldDirection)
```

AST · строки 3269–3317

```
3271 Если (SceneCaptureComponent2D)
3273   Если (SceneCaptureComponent2D->TextureTarget)
3275     Объявляет — FMinimalViewInfo ViewInfo;
3276     Вызывает SceneCaptureComponent2D->GetCameraView(0.0f, ViewInfo)
3278     Объявляет — FMatrix ProjectionMatrix;
3279     Если (SceneCaptureComponent2D->bUseCustomProjectionMatrix)
3281       Записывает в ProjectionMatrix значение AdjustProjectionMatrixForRHI(SceneCaptureComponent2D->CustomProjectionMatrix)
3283     Иначе
3285       Записывает в ProjectionMatrix значение AdjustProjectionMatrixForRHI(ViewInfo.CalculateProjectionMatrix())
3287     Объявляет — FMatrix InvProjectionMatrix = ProjectionMatrix.Inverse();
3293     Объявляет — FMatrix InvViewMatrix = FMatrix( FPlane(0, 1, 0, 0), FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 0, 0, 1)) * FRotationTranslationMatrix(ViewInfo.Rotation, ViewInfo.Location);
3299     Объявляет — FIntPoint TargetSize = FIntPoint(SceneCaptureComponent2D->TextureTarget->SizeX, SceneCaptureComponent2D->TextureTarget->SizeY);
3301     Вызывает FSceneView::DeprojectScreenToWorld( TargetUV * FVector2D(TargetSize), FIntRect(FIntPoint(0, 0), TargetSize), InvViewMatrix, InvProjectionMatrix, WorldPosition, WorldDirection)
3309     Возвращает true
3314 Записывает в WorldPosition значение FVector::ZeroVector
3315 Записывает в WorldDirection значение FVector::ZeroVector
3316 Возвращает false
```

<a id="sym-1328619"></a>

## UGameplayStatics::ProjectWorldToScreen

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3319 · function

```
bool UGameplayStatics::ProjectWorldToScreen(APlayerController const * Player,const FVector & WorldPosition,FVector2D & ScreenPosition,bool bPlayerViewportRelative)
```

AST · строки 3319–3343

```
3321 Объявляет — ULocalPlayer* const LP = Player ? Player->GetLocalPlayer() : nullptr;
3322 Если (LP && LP->ViewportClient)
3325   Объявляет — FSceneViewProjectionData ProjectionData;
3326   Если (LP->GetProjectionData(LP->ViewportClient->Viewport, /*out*/ ProjectionData))
3328     Объявляет — FMatrix const ViewProjectionMatrix = ProjectionData.ComputeViewProjectionMatrix();
3329     Объявляет — bool bResult = FSceneView::ProjectWorldToScreen(WorldPosition, ProjectionData.GetConstrainedViewRect(), ViewProjectionMatrix, ScreenPosition);
3331     Если (bPlayerViewportRelative)
3333       Обновляет ScreenPosition операцией -= с FVector2D(ProjectionData.GetConstrainedViewRect().Min)
3336     Записывает в bResult значение bResult && Player->PostProcessWorldToScreen(WorldPosition, ScreenPosition, bPlayerViewportRelative)
3337     Возвращает bResult
3341 Записывает в ScreenPosition значение FVector2D::ZeroVector
3342 Возвращает false
```

<a id="sym-1328620"></a>

## UGameplayStatics::TransformWorldToFirstPerson

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3345 · function

```
FVector UGameplayStatics::TransformWorldToFirstPerson(const FMinimalViewInfo & ViewInfo,const FVector & WorldPosition,bool bIgnoreFirstPersonScale)
```

Возвращает результат ViewInfo.TransformWorldToFirstPerson с аргументами WorldPosition, bIgnoreFirstPersonScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3345–3348

```
3347 Возвращает ViewInfo.TransformWorldToFirstPerson(WorldPosition, bIgnoreFirstPersonScale)
```

<a id="sym-1328621"></a>

## UGameplayStatics::TransformFirstPersonToWorld

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3350 · function

```
FVector UGameplayStatics::TransformFirstPersonToWorld(const FMinimalViewInfo & ViewInfo,const FVector & FirstPersonPosition,bool bScaleWasIgnoredOnInput)
```

Возвращает результат ViewInfo.TransformFirstPersonToWorld с аргументами FirstPersonPosition, bScaleWasIgnoredOnInput. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3350–3353

```
3352 Возвращает ViewInfo.TransformFirstPersonToWorld(FirstPersonPosition, bScaleWasIgnoredOnInput)
```

<a id="sym-1328622"></a>

## UGameplayStatics::CalculateViewProjectionMatricesFromViewTarget

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3355 · function

```
void UGameplayStatics::CalculateViewProjectionMatricesFromViewTarget(AActor * InViewTarget,FMatrix & OutViewMatrix,FMatrix & OutProjectionMatrix,FMatrix & OutViewProjectionMatrix)
```

AST · строки 3355–3377

```
3357 Если (InViewTarget)
3359   Объявляет — FMinimalViewInfo MinimalViewInfo;
3360   Вызывает InViewTarget->CalcCamera(0.f, MinimalViewInfo)
3363   Объявляет — TOptional<FMatrix> CustomProjectionMatrix;
3364   Если (ASceneCapture2D* SceneCapture2D = Cast<ASceneCapture2D>(InViewTarget))
3366     Если (USceneCaptureComponent2D* SceneCaptureComponent2D = SceneCapture2D->GetCaptureComponent2D())
3368       Если (SceneCaptureComponent2D && SceneCaptureComponent2D->bUseCustomProjectionMatrix)
3370         Записывает в CustomProjectionMatrix значение SceneCaptureComponent2D->CustomProjectionMatrix
3375   Вызывает CalculateViewProjectionMatricesFromMinimalView(MinimalViewInfo, CustomProjectionMatrix, OutViewMatrix, OutProjectionMatrix, OutViewProjectionMatrix)
```

<a id="sym-1328623"></a>

## UGameplayStatics::CalculateViewProjectionMatricesFromMinimalView

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3379 · function

```
void UGameplayStatics::CalculateViewProjectionMatricesFromMinimalView(const FMinimalViewInfo & MinimalViewInfo,const TOptional<FMatrix> & CustomProjectionMatrix,FMatrix & OutViewMatrix,FMatrix & OutProjectionMatrix,FMatrix & OutViewProjectionMatrix)
```

AST · строки 3379–3402

```
3381 Если (CustomProjectionMatrix.IsSet())
3383   Записывает в OutProjectionMatrix значение AdjustProjectionMatrixForRHI(CustomProjectionMatrix.GetValue())
3385 Иначе
3387   Записывает в OutProjectionMatrix значение AdjustProjectionMatrixForRHI(MinimalViewInfo.CalculateProjectionMatrix())
3390 Объявляет — FMatrix ViewRotationMatrix = FInverseRotationMatrix(MinimalViewInfo.Rotation) * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1));
3396 Записывает в OutViewMatrix значение FTranslationMatrix(-MinimalViewInfo.Location) * ViewRotationMatrix
3400 Записывает в OutViewProjectionMatrix значение OutViewMatrix * OutProjectionMatrix
```

<a id="sym-1328624"></a>

## UGameplayStatics::GetViewProjectionMatrix

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3404 · function

```
void UGameplayStatics::GetViewProjectionMatrix(FMinimalViewInfo DesiredView,FMatrix & ViewMatrix,FMatrix & ProjectionMatrix,FMatrix & ViewProjectionMatrix)
```

AST · строки 3404–3408

```
3406 Объявляет — TOptional<FMatrix> CustomMatrix;
3407 Вызывает CalculateViewProjectionMatricesFromMinimalView(DesiredView, CustomMatrix, ViewMatrix, ProjectionMatrix, ViewProjectionMatrix)
```

<a id="sym-1328625"></a>

## UGameplayStatics::GrabOption

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3410 · function

```
bool UGameplayStatics::GrabOption(FString & Options,FString & Result)
```

AST · строки 3410–3439

```
3412 Объявляет — FString QuestionMark("?");
3414 Если ( Options.Left(1).Equals(QuestionMark, ESearchCase::CaseSensitive) )
3417   Записывает в Result значение Options.Mid(1, MAX_int32)
3418   Объявляет — const int32 QMIdx = Result.Find(QuestionMark, ESearchCase::CaseSensitive);
3419   Если (QMIdx != INDEX_NONE)
3421     Вызывает Result.LeftInline(QMIdx, EAllowShrinking::No)
3425   Вызывает Options.MidInline(1, MAX_int32, EAllowShrinking::No)
3426   Если (Options.Contains(QuestionMark, ESearchCase::CaseSensitive))
3428     Вызывает Options.MidInline(Options.Find(QuestionMark, ESearchCase::CaseSensitive), MAX_int32, EAllowShrinking::No)
3430   Иначе
3432     Записывает в Options значение FString()
3435   Возвращает true
3438 Возвращает false
```

<a id="sym-1328626"></a>

## UGameplayStatics::GetKeyValue

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3441 · function

```
void UGameplayStatics::GetKeyValue(const FString & Pair,FString & Key,FString & Value)
```

AST · строки 3441–3454

```
3443 Объявляет — const int32 EqualSignIndex = Pair.Find(TEXT("="), ESearchCase::CaseSensitive);
3444 Если ( EqualSignIndex != INDEX_NONE )
3446   Записывает в Key значение Pair.Left(EqualSignIndex)
3447   Записывает в Value значение Pair.Mid(EqualSignIndex + 1, MAX_int32)
3449 Иначе
3451   Записывает в Key значение Pair
3452   Записывает в Value значение TEXT("")
```

<a id="sym-1328627"></a>

## UGameplayStatics::ParseOption

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3456 · function

```
FString UGameplayStatics::ParseOption(FString Options,const FString & Key)
```

AST · строки 3456–3470

```
3458 Объявляет — FString ReturnValue;
3459 Объявляет — FString Pair, PairKey, PairValue;
3460 Цикл с условием — while( GrabOption( Options, Pair ) )
3462   Вызывает GetKeyValue( Pair, PairKey, PairValue )
3463   Если (Key == PairKey)
3465     Записывает в ReturnValue значение MoveTemp(PairValue)
3466     Выходит из ближайшего цикла или switch — break;
3469 Возвращает ReturnValue
```

<a id="sym-1328628"></a>

## UGameplayStatics::HasOption

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3472 · function

```
bool UGameplayStatics::HasOption(FString Options,const FString & Key)
```

AST · строки 3472–3484

```
3474 Объявляет — FString Pair, PairKey, PairValue;
3475 Цикл с условием — while( GrabOption( Options, Pair ) )
3477   Вызывает GetKeyValue( Pair, PairKey, PairValue )
3478   Если (Key == PairKey)
3480     Возвращает true
3483 Возвращает false
```

<a id="sym-1328629"></a>

## UGameplayStatics::GetIntOption

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3486 · function

```
int32 UGameplayStatics::GetIntOption(const FString & Options,const FString & Key,int32 DefaultValue)
```

AST · строки 3486–3494

```
3488 Объявляет — const FString InOpt = ParseOption( Options, Key );
3489 Если ( !InOpt.IsEmpty() )
3491   Возвращает FCString::Atoi(*InOpt)
3493 Возвращает DefaultValue
```

<a id="sym-1328630"></a>

## UGameplayStatics::HasLaunchOption

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3496 · function

```
bool UGameplayStatics::HasLaunchOption(const FString & OptionToCheck)
```

AST · строки 3496–3499

```
3498 Возвращает FParse::Param(FCommandLine::Get(), *OptionToCheck)
```

<a id="sym-1328631"></a>

## UGameplayStatics::AnnounceAccessibleString

Source/Runtime/Engine/Private/GameplayStatics.cpp, строка 3501 · function

```
void UGameplayStatics::AnnounceAccessibleString(const FString & AnnouncementString)
```

AST · строки 3501–3509

```
3503 Ветка препроцессора — #if WITH_ACCESSIBILITY
3504   Если (!AnnouncementString.IsEmpty())
3506     Вызывает FSlateApplication::Get().GetAccessibleMessageHandler()->MakeAccessibleAnnouncement(AnnouncementString)
```

<a id="sym-1328632"></a>

## FGameplayViewportClient::InputChar

Source/Runtime/Engine/Private/GameplayViewportClient.cpp, строка 6 · function

```
bool FGameplayViewportClient::InputChar(FViewport * const Viewport,const int32 ControllerId,const TCHAR Character)
```

AST · строки 6–10

```
9 Возвращает Viewport->IsSlateViewport() && Viewport->IsPlayInEditorViewport()
```

<a id="sym-1328633"></a>

## FGameplayViewportClient::IsFocused

Source/Runtime/Engine/Private/GameplayViewportClient.cpp, строка 12 · function

```
bool FGameplayViewportClient::IsFocused(FViewport * Viewport)
```

AST · строки 12–15

```
14 Возвращает Viewport->HasFocus() || Viewport->HasMouseCapture()
```

<a id="sym-1328634"></a>

## FGameplayViewportClient::RequiresHitProxyStorage

Source/Runtime/Engine/Private/GameplayViewportClient.cpp, строка 17 · function

```
bool FGameplayViewportClient::RequiresHitProxyStorage()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–21

```
20 Возвращает false
```

<a id="sym-1328635"></a>

## FGameplayViewportClient::ShouldDPIScaleSceneCanvas

Source/Runtime/Engine/Private/GameplayViewportClient.cpp, строка 23 · function

```
bool FGameplayViewportClient::ShouldDPIScaleSceneCanvas() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–27

```
26 Возвращает false
```

<a id="sym-1328636"></a>

## UGeneratedBlueprintBinding::BindDynamicDelegates

Source/Runtime/Engine/Private/GeneratedBlueprintDelegateBinding.cpp, строка 8 · function

```
void UGeneratedBlueprintBinding::BindDynamicDelegates(UObject * InInstance) const
```

AST · строки 8–29

```
10 Если (!InInstance)
12   Завершает вызов без значения
15 Перебор — for(const FGeneratedBlueprintDelegateBinding& Binding : GeneratedBlueprintBindings)
17   Если (FMulticastDelegateProperty* MulticastDelegateProp = FindFProperty<FMulticastDelegateProperty>(InInstance->GetClass(), Binding.DelegatePropertyName))
20     Если (UFunction* FunctionToBind = InInstance->GetClass()->FindFunctionByName(Binding.FunctionNameToBind))
23       Объявляет — FScriptDelegate Delegate;
24       Вызывает Delegate.BindUFunction(InInstance, Binding.FunctionNameToBind)
25       Вызывает MulticastDelegateProp->AddDelegate(MoveTemp(Delegate), InInstance)
```

<a id="sym-1328637"></a>

## UGeneratedBlueprintBinding::UnbindDynamicDelegates

Source/Runtime/Engine/Private/GeneratedBlueprintDelegateBinding.cpp, строка 31 · function

```
void UGeneratedBlueprintBinding::UnbindDynamicDelegates(UObject * InInstance) const
```

AST · строки 31–48

```
33 Если (!InInstance)
35   Завершает вызов без значения
38 Перебор — for (const FGeneratedBlueprintDelegateBinding& Binding : GeneratedBlueprintBindings)
40   Если (FMulticastDelegateProperty* MulticastDelegateProp = FindFProperty<FMulticastDelegateProperty>(InInstance->GetClass(), Binding.DelegatePropertyName))
43     Объявляет — FScriptDelegate Delegate;
44     Вызывает Delegate.BindUFunction(InInstance, Binding.FunctionNameToBind)
45     Вызывает MulticastDelegateProp->RemoveDelegate(Delegate, InInstance)
```

<a id="sym-1328638"></a>

## UGeneratedBlueprintBinding::UnbindDynamicDelegatesForProperty

Source/Runtime/Engine/Private/GeneratedBlueprintDelegateBinding.cpp, строка 50 · function

```
void UGeneratedBlueprintBinding::UnbindDynamicDelegatesForProperty(UObject * InInstance,const FObjectProperty * InObjectProperty) const
```

Передаёт управление Super::UnbindDynamicDelegatesForProperty с аргументами InInstance, InObjectProperty. Сам вызов записан как отдельная инструкция.

AST · строки 50–54

```
53 Вызывает Super::UnbindDynamicDelegatesForProperty(InInstance, InObjectProperty)
```

<a id="sym-1328639"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/GenericQuadTree.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogQuadTree)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1328640"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/GeomTools.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGeomTools,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1328641"></a>

## GetVert

Source/Runtime/Engine/Private/GeomTools.cpp, строка 15 · function

```
FClipSMVertex GetVert(const UStaticMesh * StaticMesh,int32 VertIndex)
```

AST · строки 15–38

```
17 Объявляет — FClipSMVertex Result;
18 Объявляет — const FStaticMeshLODResources& LODModel = StaticMesh->GetRenderData()->LODResources[0];
19 Записывает в Result.Pos значение LODModel.VertexBuffers.PositionVertexBuffer.VertexPosition(VertIndex)
20 Записывает в Result.TangentX значение LODModel.VertexBuffers.StaticMeshVertexBuffer.VertexTangentX(VertIndex)
21 Записывает в Result.TangentY значение LODModel.VertexBuffers.StaticMeshVertexBuffer.VertexTangentY(VertIndex)
22 Записывает в Result.TangentZ значение LODModel.VertexBuffers.StaticMeshVertexBuffer.VertexTangentZ(VertIndex)
23 Объявляет — const int32 NumUVs = LODModel.VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords();
24 Цикл — for(int32 UVIndex = 0;UVIndex < NumUVs;UVIndex++)
26   Записывает в Result.UVs[UVIndex] значение FVector2D(LODModel.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(VertIndex,UVIndex))
28 Цикл — for(int32 UVIndex = NumUVs;UVIndex < UE_ARRAY_COUNT(Result.UVs);UVIndex++)
30   Записывает в Result.UVs[UVIndex] значение FVector2D::ZeroVector
32 Записывает в Result.Color значение FColor( 255, 255, 255 )
33 Если ( LODModel.VertexBuffers.ColorVertexBuffer.GetNumVertices() > 0 )
35   Записывает в Result.Color значение LODModel.VertexBuffers.ColorVertexBuffer.VertexColor(VertIndex)
37 Возвращает Result
```

<a id="sym-1328642"></a>

## InterpolateVert

Source/Runtime/Engine/Private/GeomTools.cpp, строка 41 · function

```
FClipSMVertex InterpolateVert(const FClipSMVertex & V0,const FClipSMVertex & V1,float Alpha)
```

AST · строки 41–66

```
43 Объявляет — FClipSMVertex Result;
46 Если (FMath::IsNaN(Alpha) || !FMath::IsFinite(Alpha))
48   Записывает в Result значение V1
49   Возвращает Result
52 Записывает в Result.Pos значение FMath::Lerp(V0.Pos, V1.Pos, Alpha)
53 Записывает в Result.TangentX значение FMath::Lerp(V0.TangentX,V1.TangentX,Alpha)
54 Записывает в Result.TangentY значение FMath::Lerp(V0.TangentY,V1.TangentY,Alpha)
55 Записывает в Result.TangentZ значение FMath::Lerp(V0.TangentZ,V1.TangentZ,Alpha)
56 Цикл — for(int32 i=0; i<8; i++)
58   Записывает в Result.UVs[i] значение FMath::Lerp(V0.UVs[i], V1.UVs[i], Alpha)
61 Записывает в Result.Color.R значение FMath::Clamp( FMath::TruncToInt(FMath::Lerp(float(V0.Color.R), float(V1.Color.R), Alpha)), 0, 255 )
62 Записывает в Result.Color.G значение FMath::Clamp( FMath::TruncToInt(FMath::Lerp(float(V0.Color.G), float(V1.Color.G), Alpha)), 0, 255 )
63 Записывает в Result.Color.B значение FMath::Clamp( FMath::TruncToInt(FMath::Lerp(float(V0.Color.B), float(V1.Color.B), Alpha)), 0, 255 )
64 Записывает в Result.Color.A значение FMath::Clamp( FMath::TruncToInt(FMath::Lerp(float(V0.Color.A), float(V1.Color.A), Alpha)), 0, 255 )
65 Возвращает Result
```

<a id="sym-1328643"></a>

## FGeomTools::GetClippableStaticMeshTriangles

Source/Runtime/Engine/Private/GeomTools.cpp, строка 69 · function

```
void FGeomTools::GetClippableStaticMeshTriangles(TArray<FClipSMTriangle> & OutClippableTriangles,const UStaticMesh * StaticMesh)
```

AST · строки 69–101

```
71 Объявляет — const FStaticMeshLODResources& RenderData = StaticMesh->GetRenderData()->LODResources[0];
72 Объявляет — FIndexArrayView Indices = RenderData.IndexBuffer.GetArrayView();
73 Цикл — for(int32 SectionIndex = 0;SectionIndex < RenderData.Sections.Num();SectionIndex++)
75   Объявляет — const FStaticMeshSection& Section = RenderData.Sections[SectionIndex];
76   Цикл — for(uint32 TriangleIndex = 0;TriangleIndex < Section.NumTriangles;TriangleIndex++)
78     Объявляет — FClipSMTriangle ClipTriangle(0);
81     Записывает в ClipTriangle.MaterialIndex значение Section.MaterialIndex
82     Записывает в ClipTriangle.NumUVs значение RenderData.VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords()
83     Записывает в ClipTriangle.SmoothingMask значение 0
84     Записывает в ClipTriangle.bOverrideTangentBasis значение true
87     Объявляет — const uint32 BaseIndex = Section.FirstIndex + TriangleIndex * 3;
88     Цикл — for(uint32 TriangleVertexIndex = 0;TriangleVertexIndex < 3;TriangleVertexIndex++)
90       Объявляет — const uint32 VertexIndex = Indices[BaseIndex + TriangleVertexIndex];
91       Записывает в ClipTriangle.Vertices[TriangleVertexIndex] значение GetVert(StaticMesh,VertexIndex)
95     Вызывает ClipTriangle.ComputeGradientsAndNormal()
98     Вызывает OutClippableTriangles.Add(ClipTriangle)
```

<a id="sym-1328644"></a>

## FGeomTools::ClipMeshWithPlane

Source/Runtime/Engine/Private/GeomTools.cpp, строка 104 · function

```
void FGeomTools::ClipMeshWithPlane(TArray<FClipSMTriangle> & OutTris,TArray<FUtilEdge3D> & OutClipEdges,const TArray<FClipSMTriangle> & InTris,const FPlane & Plane)
```

AST · строки 104–174

```
107 Цикл — for(int32 TriIdx=0; TriIdx<InTris.Num(); TriIdx++)
109   Объявляет — const FClipSMTriangle* SrcTri = &InTris[TriIdx];
112   Объявляет — float PlaneDist[3];
113   Цикл — for(int32 i=0; i<3; i++)
115     Записывает в PlaneDist[i] значение Plane.PlaneDot(FVector(SrcTri->Vertices[i].Pos))
118   Объявляет — TArray<FClipSMVertex> FinalVerts;
119   Объявляет — FUtilEdge3D NewClipEdge;
120   Объявляет — int32 ClippedEdges = 0;
122   Цикл — for(int32 EdgeIdx = 0; EdgeIdx < 3; EdgeIdx++)
124     Объявляет — int32 ThisVert = EdgeIdx;
127     Если (PlaneDist[ThisVert] < 0.0f)
129       Вызывает FinalVerts.Add( SrcTri->Vertices[ThisVert] )
133     Объявляет — int32 NextVert = (EdgeIdx+1)%3;
135     Если ((PlaneDist[EdgeIdx] < 0.0f) != (PlaneDist[NextVert] < 0.0f))
138       Объявляет — float Alpha = -PlaneDist[ThisVert] / (PlaneDist[NextVert] - PlaneDist[ThisVert]);
140       Объявляет — FClipSMVertex InterpVert = InterpolateVert(SrcTri->Vertices[ThisVert], SrcTri->Vertices[NextVert], FMath::Clamp(Alpha,0.0f,1.0f));
142       Вызывает FinalVerts.Add(InterpVert)
145       Если (ClippedEdges == 0)
147         Записывает в NewClipEdge.V0 значение InterpVert.Pos
149       Иначе
151         Записывает в NewClipEdge.V1 значение InterpVert.Pos
153       Операция — ClippedEdges++
158   Цикл — for(int32 VertexIndex = 2;VertexIndex < FinalVerts.Num();VertexIndex++)
160     Объявляет — FClipSMTriangle NewTri = *SrcTri;
161     Записывает в NewTri.Vertices[0] значение FinalVerts[0]
162     Записывает в NewTri.Vertices[1] значение FinalVerts[VertexIndex - 1]
163     Записывает в NewTri.Vertices[2] значение FinalVerts[VertexIndex]
164     Записывает в NewTri.bOverrideTangentBasis значение true
165     Вызывает OutTris.Add(NewTri)
169   Если (ClippedEdges == 2)
171     Вызывает OutClipEdges.Add(NewClipEdge)
```

<a id="sym-1328645"></a>

## FGeomTools::ProjectEdges

Source/Runtime/Engine/Private/GeomTools.cpp, строка 177 · function

```
void FGeomTools::ProjectEdges(TArray<FUtilEdge2D> & Out2DEdges,FMatrix & ToWorld,const TArray<FUtilEdge3D> & In3DEdges,const FPlane & InPlane)
```

AST · строки 177–196

```
180 Объявляет — FVector BasisX, BasisY, BasisZ;
181 Записывает в BasisZ значение InPlane
182 Вызывает BasisZ.FindBestAxisVectors(BasisX, BasisY)
183 Записывает в ToWorld значение FMatrix( BasisX, BasisY, InPlane, BasisZ * InPlane.W )
185 Вызывает Out2DEdges.AddUninitialized( In3DEdges.Num() )
186 Цикл — for(int32 i=0; i<In3DEdges.Num(); i++)
188   Объявляет — FVector P = ToWorld.InverseTransformPosition(FVector(In3DEdges[i].V0));
189   Записывает в Out2DEdges[i].V0.X значение P.X
190   Записывает в Out2DEdges[i].V0.Y значение P.Y
192   Записывает в P значение ToWorld.InverseTransformPosition(FVector(In3DEdges[i].V1))
193   Записывает в Out2DEdges[i].V1.X значение P.X
194   Записывает в Out2DEdges[i].V1.Y значение P.Y
```

<a id="sym-1328646"></a>

## FindNextEdge

Source/Runtime/Engine/Private/GeomTools.cpp, строка 202 · function

```
bool FindNextEdge(FUtilEdge2D & OutNextEdge,const FVector2D & Start,TArray<FUtilEdge2D> & InEdgeSet)
```

AST · строки 202–237

```
204 Объявляет — float ClosestDistSqr = UE_BIG_NUMBER;
205 Объявляет — int32 OutEdgeIndex = INDEX_NONE;
207 Цикл — for(int32 i=0; i<InEdgeSet.Num(); i++)
209   Объявляет — float DistSqr = (InEdgeSet[i].V0 - Start).SizeSquared();
210   Если (DistSqr < ClosestDistSqr)
212     Записывает в ClosestDistSqr значение DistSqr
213     Записывает в OutNextEdge значение InEdgeSet[i]
214     Записывает в OutEdgeIndex значение i
217   Записывает в DistSqr значение (InEdgeSet[i].V1 - Start).SizeSquared()
218   Если (DistSqr < ClosestDistSqr)
220     Записывает в ClosestDistSqr значение DistSqr
221     Записывает в OutNextEdge значение InEdgeSet[i]
222     Вызывает Swap(OutNextEdge.V0, OutNextEdge.V1)
223     Записывает в OutEdgeIndex значение i
228 Если (ClosestDistSqr < FMath::Square(EdgeMatchTolerance))
230   Вызывает check(OutEdgeIndex != INDEX_NONE)
231   Вызывает InEdgeSet.RemoveAt(OutEdgeIndex)
232   Возвращает true
236 Возвращает false
```

<a id="sym-1328647"></a>

## FixPolyWinding

Source/Runtime/Engine/Private/GeomTools.cpp, строка 243 · function

```
void FixPolyWinding(FUtilPoly2D & Poly)
```

AST · строки 243–284

```
245 Объявляет — float TotalAngle = 0.f;
246 Цикл — for(int32 i=Poly.Verts.Num()-1; i>=0; i--)
249   Объявляет — int32 AIndex = (i==0) ? Poly.Verts.Num()-1 : i-1;
250   Объявляет — int32 BIndex = i;
251   Объявляет — int32 CIndex = (i+1)%Poly.Verts.Num();
253   Объявляет — float ABDistSqr = (Poly.Verts[BIndex].Pos - Poly.Verts[AIndex].Pos).SizeSquared();
254   Объявляет — FVector2D ABEdge = (Poly.Verts[BIndex].Pos - Poly.Verts[AIndex].Pos).GetSafeNormal();
256   Объявляет — float BCDistSqr = (Poly.Verts[CIndex].Pos - Poly.Verts[BIndex].Pos).SizeSquared();
257   Объявляет — FVector2D BCEdge = (Poly.Verts[CIndex].Pos - Poly.Verts[BIndex].Pos).GetSafeNormal();
260   Если (ABDistSqr < 0.0001f || BCDistSqr < 0.0001f || ABEdge.Equals(BCEdge, 0.01f))
262     Вызывает Poly.Verts.RemoveAt(i)
264   Иначе
266     Обновляет TotalAngle операцией += с FMath::Asin(ABEdge ^ BCEdge)
271 Если (TotalAngle < 0.f)
273   Объявляет — int32 NumVerts = Poly.Verts.Num();
275   Объявляет — TArray<FUtilVertex2D> NewVerts;
276   Вызывает NewVerts.AddUninitialized(NumVerts)
278   Цикл — for(int32 i=0; i<NumVerts; i++)
280     Записывает в NewVerts[i] значение Poly.Verts[NumVerts-(1+i)]
282   Записывает в Poly.Verts значение NewVerts
```

<a id="sym-1328648"></a>

## FGeomTools::Buid2DPolysFromEdges

Source/Runtime/Engine/Private/GeomTools.cpp, строка 287 · function

```
void FGeomTools::Buid2DPolysFromEdges(TArray<FUtilPoly2D> & OutPolys,const TArray<FUtilEdge2D> & InEdges,const FColor & VertColor)
```

AST · строки 287–324

```
289 Объявляет — TArray<FUtilEdge2D> EdgeSet = InEdges;
292 Цикл с условием — while(EdgeSet.Num() > 0)
295   Объявляет — FUtilPoly2D NewPoly;
296   Объявляет — FUtilEdge2D FirstEdge = EdgeSet.Pop();
298   Вызывает NewPoly.Verts.Add(FUtilVertex2D(FirstEdge.V0, VertColor))
299   Вызывает NewPoly.Verts.Add(FUtilVertex2D(FirstEdge.V1, VertColor))
302   Объявляет — FVector2D PolyEnd = NewPoly.Verts[ NewPoly.Verts.Num()-1 ].Pos;
303   Объявляет — FUtilEdge2D NextEdge;
304   Цикл с условием — while( FindNextEdge(NextEdge, PolyEnd, EdgeSet) )
306     Вызывает NewPoly.Verts.Add(FUtilVertex2D(NextEdge.V1, VertColor))
307     Записывает в PolyEnd значение NewPoly.Verts[ NewPoly.Verts.Num()-1 ].Pos
311   Объявляет — float CloseDistSqr = (NewPoly.Verts[0].Pos - NewPoly.Verts[ NewPoly.Verts.Num()-1 ].Pos).SizeSquared();
312   Если (NewPoly.Verts.Num() >= 4 && CloseDistSqr < FMath::Square(EdgeMatchTolerance))
315     Вызывает NewPoly.Verts.RemoveAt( NewPoly.Verts.Num()-1 )
318     Вызывает FixPolyWinding(NewPoly)
321     Вызывает OutPolys.Add(NewPoly)
```

<a id="sym-1328649"></a>

## FGeomTools::VectorsOnSameSide

Source/Runtime/Engine/Private/GeomTools.cpp, строка 327 · function

```
bool FGeomTools::VectorsOnSameSide(const FVector3f & Vec,const FVector3f & A,const FVector3f & B,const float SameSideDotProductEpsilon)
```

AST · строки 327–333

```
329 Объявляет — const FVector3f CrossA = Vec ^ A;
330 Объявляет — const FVector3f CrossB = Vec ^ B;
331 Объявляет — float DotWithEpsilon = SameSideDotProductEpsilon + ( CrossA | CrossB );
332 Возвращает !(DotWithEpsilon < 0.0f)
```

<a id="sym-1328650"></a>

## FGeomTools::PointInTriangle

Source/Runtime/Engine/Private/GeomTools.cpp, строка 336 · function

```
bool FGeomTools::PointInTriangle(const FVector3f & A,const FVector3f & B,const FVector3f & C,const FVector3f & P,const float InsideTriangleDotProductEpsilon)
```

AST · строки 336–350

```
340 Если ( VectorsOnSameSide(B-A, P-A, C-A, InsideTriangleDotProductEpsilon) && VectorsOnSameSide(C-B, P-B, A-B, InsideTriangleDotProductEpsilon) && VectorsOnSameSide(A-C, P-C, B-C, InsideTriangleDotProductEpsilon) )
344   Возвращает true
346 Иначе
348   Возвращает false
```

<a id="sym-1328651"></a>

## VertsAreEqual

Source/Runtime/Engine/Private/GeomTools.cpp, строка 353 · function

```
bool VertsAreEqual(const FClipSMVertex & A,const FClipSMVertex & B)
```

AST · строки 353–389

```
355 Если ( !A.Pos.Equals(B.Pos, UE_THRESH_POINTS_ARE_SAME) )
357   Возвращает false
360 Если ( !A.TangentX.Equals(B.TangentX, UE_THRESH_NORMALS_ARE_SAME) )
362   Возвращает false
365 Если ( !A.TangentY.Equals(B.TangentY, UE_THRESH_NORMALS_ARE_SAME) )
367   Возвращает false
370 Если ( !A.TangentZ.Equals(B.TangentZ, UE_THRESH_NORMALS_ARE_SAME) )
372   Возвращает false
375 Если ( A.Color != B.Color )
377   Возвращает false
380 Цикл — for(int32 i=0; i<UE_ARRAY_COUNT(A.UVs); i++)
382   Если ( !A.UVs[i].Equals(B.UVs[i], 1.0f / 1024.0f) )
384     Возвращает false
388 Возвращает true
```

<a id="sym-1328652"></a>

## AreEdgesMergeable

Source/Runtime/Engine/Private/GeomTools.cpp, строка 392 · function

```
bool AreEdgesMergeable(const FClipSMVertex & V0,const FClipSMVertex & V1,const FClipSMVertex & V2)
```

AST · строки 392–414

```
398 Объявляет — const FVector3f MergedEdgeVector = V2.Pos - V0.Pos;
399 Объявляет — const float MergedEdgeLengthSquared = MergedEdgeVector.SizeSquared();
400 Если (MergedEdgeLengthSquared > UE_DELTA)
403   Объявляет — const float IntermediateVertexEdgeFraction = ((V2.Pos - V0.Pos) | (V1.Pos - V0.Pos)) / MergedEdgeLengthSquared;
405   Объявляет — const FClipSMVertex InterpolatedVertex = InterpolateVert(V0,V2,IntermediateVertexEdgeFraction);
408   Возвращает VertsAreEqual(InterpolatedVertex,V1)
410 Иначе
412   Возвращает true
```

<a id="sym-1328653"></a>

## FGeomTools::TriangulatePoly

Source/Runtime/Engine/Private/GeomTools.cpp, строка 417 · function

```
bool FGeomTools::TriangulatePoly(TArray<FClipSMTriangle> & OutTris,const FClipSMPolygon & InPoly,bool bKeepColinearVertices)
```

AST · строки 417–514

```
420 Если (InPoly.Vertices.Num() < 3)
423   Возвращает true
427 Объявляет — TArray<FClipSMVertex> PolyVerts = InPoly.Vertices;
430 Цикл с условием — while(true)
432   Если (!bKeepColinearVertices)
435     Цикл — for (int32 VertexIndex = 0; VertexIndex < PolyVerts.Num(); VertexIndex++)
437       Объявляет — const int32 I0 = (VertexIndex + 0) % PolyVerts.Num();
438       Объявляет — const int32 I1 = (VertexIndex + 1) % PolyVerts.Num();
439       Объявляет — const int32 I2 = (VertexIndex + 2) % PolyVerts.Num();
440       Если (AreEdgesMergeable(PolyVerts[I0], PolyVerts[I1], PolyVerts[I2]))
442         Вызывает PolyVerts.RemoveAt(I1)
443         Операция — VertexIndex--
448   Если (PolyVerts.Num() < 3)
450     Выходит из ближайшего цикла или switch — break;
452   Иначе
455     Объявляет — bool bFoundEar = false;
456     Цикл — for(int32 EarVertexIndex = 0;EarVertexIndex < PolyVerts.Num();EarVertexIndex++)
459       Объявляет — const int32 AIndex = (EarVertexIndex==0) ? PolyVerts.Num()-1 : EarVertexIndex-1;
460       Объявляет — const int32 BIndex = EarVertexIndex;
461       Объявляет — const int32 CIndex = (EarVertexIndex+1)%PolyVerts.Num();
464       Объявляет — const FVector3f ABEdge = PolyVerts[BIndex].Pos - PolyVerts[AIndex].Pos;
465       Объявляет — const FVector3f ACEdge = PolyVerts[CIndex].Pos - PolyVerts[AIndex].Pos;
466       Объявляет — const float TriangleDeterminant = (ABEdge ^ ACEdge) | (FVector3f)InPoly.FaceNormal;
467       Если (TriangleDeterminant < 0.0f)
469         Переходит к следующей итерации — continue;
472       Объявляет — bool bFoundVertInside = false;
474       Цикл — for(int32 VertexIndex = 0;VertexIndex < PolyVerts.Num();VertexIndex++)
476         Если ( VertexIndex != AIndex && VertexIndex != BIndex && VertexIndex != CIndex && PointInTriangle(PolyVerts[AIndex].Pos, PolyVerts[BIndex].Pos, PolyVerts[CIndex].Pos, PolyVerts[VertexIndex].Pos) )
479           Записывает в bFoundVertInside значение true
480           Выходит из ближайшего цикла или switch — break;
485       Если (!bFoundVertInside)
488         Объявляет — FClipSMTriangle NewTri(0);
489         Вызывает NewTri.CopyFace(InPoly)
490         Записывает в NewTri.Vertices[0] значение PolyVerts[AIndex]
491         Записывает в NewTri.Vertices[1] значение PolyVerts[BIndex]
492         Записывает в NewTri.Vertices[2] значение PolyVerts[CIndex]
493         Вызывает OutTris.Add(NewTri)
496         Вызывает PolyVerts.RemoveAt(EarVertexIndex)
498         Записывает в bFoundEar значение true
499         Выходит из ближайшего цикла или switch — break;
504     Если (!bFoundEar)
506       Вызывает UE_LOGF(LogGeomTools, Log, "Triangulation of poly failed.")
507       Вызывает OutTris.Empty()
508       Возвращает false
513 Возвращает true
```

<a id="sym-1328654"></a>

## FGeomTools::Transform2DPolygonToSMPolygon

Source/Runtime/Engine/Private/GeomTools.cpp, строка 518 · function

```
FClipSMPolygon FGeomTools::Transform2DPolygonToSMPolygon(const FUtilPoly2D & InPoly,const FMatrix & InMatrix)
```

AST · строки 518–537

```
520 Объявляет — FClipSMPolygon Result(0);
522 Цикл — for(int32 VertexIndex = 0;VertexIndex < InPoly.Verts.Num();VertexIndex++)
524   Объявляет — const FUtilVertex2D& InVertex = InPoly.Verts[VertexIndex];
526   Объявляет — FClipSMVertex* OutVertex = new(Result.Vertices) FClipSMVertex;
527   Вызывает FMemory::Memzero(OutVertex,sizeof(*OutVertex))
528   Записывает в OutVertex->Pos значение (FVector4f)InMatrix.TransformPosition( FVector(InVertex.Pos.X, InVertex.Pos.Y, 0.f) )
529   Записывает в OutVertex->Color значение InVertex.Color
530   Записывает в OutVertex->UVs[0] значение InVertex.UV
534 Записывает в Result.FaceNormal значение InMatrix.TransformVector(FVector(0,0,-1)).GetSafeNormal()
536 Возвращает Result
```

<a id="sym-1328655"></a>

## FGeomTools::GeneratePlanarFitPolyUVs

Source/Runtime/Engine/Private/GeomTools.cpp, строка 540 · function

```
void FGeomTools::GeneratePlanarFitPolyUVs(FUtilPoly2D & Polygon)
```

AST · строки 540–563

```
543 Объявляет — FVector2D Min(UE_BIG_NUMBER, UE_BIG_NUMBER);
544 Объявляет — FVector2D Max(-UE_BIG_NUMBER, -UE_BIG_NUMBER);
545 Цикл — for(int32 VertexIndex = 0;VertexIndex < Polygon.Verts.Num();VertexIndex++)
547   Объявляет — const FUtilVertex2D& Vertex = Polygon.Verts[VertexIndex];
548   Записывает в Min.X значение FMath::Min(Vertex.Pos.X, Min.X)
549   Записывает в Min.Y значение FMath::Min(Vertex.Pos.Y, Min.Y)
550   Записывает в Max.X значение FMath::Max(Vertex.Pos.X, Max.X)
551   Записывает в Max.Y значение FMath::Max(Vertex.Pos.Y, Max.Y)
554 Объявляет — const FVector2D Extent = Max - Min;
557 Цикл — for(int32 VertexIndex = 0;VertexIndex < Polygon.Verts.Num();VertexIndex++)
559   Объявляет — FUtilVertex2D& Vertex = Polygon.Verts[VertexIndex];
560   Записывает в Vertex.UV.X значение (Vertex.Pos.X - Min.X)/Extent.X
561   Записывает в Vertex.UV.Y значение (Vertex.Pos.Y - Min.Y)/Extent.Y
```

<a id="sym-1328656"></a>

## FGeomTools::GeneratePlanarTilingPolyUVs

Source/Runtime/Engine/Private/GeomTools.cpp, строка 565 · function

```
void FGeomTools::GeneratePlanarTilingPolyUVs(FUtilPoly2D & Polygon,float TileSize)
```

AST · строки 565–573

```
567 Цикл — for (int32 VertexIndex = 0; VertexIndex < Polygon.Verts.Num(); VertexIndex++)
569   Объявляет — FUtilVertex2D& Vertex = Polygon.Verts[VertexIndex];
570   Записывает в Vertex.UV.X значение Vertex.Pos.X / TileSize
571   Записывает в Vertex.UV.Y значение Vertex.Pos.Y / TileSize
```

<a id="sym-1328657"></a>

## ComputeTriangleParameterToAttribute

Source/Runtime/Engine/Private/GeomTools.cpp, строка 577 · function

```
FMatrix ComputeTriangleParameterToAttribute(const FVector AttributeV0,const FVector AttributeV1,const FVector AttributeV2)
```

AST · строки 577–592

```
583 Объявляет — const FVector AttributeOverS = AttributeV1 - AttributeV0;
584 Объявляет — const FVector AttributeOverT = AttributeV2 - AttributeV0;
585 Объявляет — const FVector AttributeOverNormal = (AttributeOverS ^ AttributeOverT).GetSafeNormal();
586 Возвращает FMatrix( FPlane( AttributeOverS.X, AttributeOverS.Y, AttributeOverS.Z, 0 ), FPlane( AttributeOverT.X, AttributeOverT.Y, AttributeOverT.Z, 0 ), FPlane( AttributeOverNormal.X, AttributeOverNormal.Y, AttributeOverNormal.Z, 0 ), FPlane( 0, 0, 0, 1 ) )
```

<a id="sym-1328658"></a>

## ColorToVector

Source/Runtime/Engine/Private/GeomTools.cpp, строка 595 · function

```
FVector ColorToVector(const FLinearColor & Color)
```

Возвращает результат FVector с аргументами Color.R,Color.G,Color.B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 595–598

```
597 Возвращает FVector(Color.R,Color.G,Color.B)
```

<a id="sym-1328659"></a>

## FClipSMTriangle::ComputeGradientsAndNormal

Source/Runtime/Engine/Private/GeomTools.cpp, строка 600 · function

```
void FClipSMTriangle::ComputeGradientsAndNormal()
```

AST · строки 600–633

```
603 Объявляет — const FMatrix ParameterToLocal = ComputeTriangleParameterToAttribute((FVector)Vertices[0].Pos, (FVector)Vertices[1].Pos, (FVector)Vertices[2].Pos);
604 Объявляет — const FMatrix LocalToParameter = ParameterToLocal.Inverse();
607 Записывает в FaceNormal значение ParameterToLocal.TransformVector(FVector(0,0,1))
610 Объявляет — const FMatrix ParameterToTangentX = ComputeTriangleParameterToAttribute((FVector)Vertices[0].TangentX, (FVector)Vertices[1].TangentX, (FVector)Vertices[2].TangentX);
611 Объявляет — const FMatrix ParameterToTangentY = ComputeTriangleParameterToAttribute((FVector)Vertices[0].TangentY, (FVector)Vertices[1].TangentY, (FVector)Vertices[2].TangentY);
612 Объявляет — const FMatrix ParameterToTangentZ = ComputeTriangleParameterToAttribute((FVector)Vertices[0].TangentZ, (FVector)Vertices[1].TangentZ, (FVector)Vertices[2].TangentZ);
613 Записывает в TangentXGradient значение LocalToParameter * ParameterToTangentX
614 Записывает в TangentYGradient значение LocalToParameter * ParameterToTangentY
615 Записывает в TangentZGradient значение LocalToParameter * ParameterToTangentZ
618 Объявляет — const FVector Color0 = ColorToVector(Vertices[0].Color);
619 Объявляет — const FVector Color1 = ColorToVector(Vertices[1].Color);
620 Объявляет — const FVector Color2 = ColorToVector(Vertices[2].Color);
621 Объявляет — const FMatrix ParameterToColor = ComputeTriangleParameterToAttribute(Color0,Color1,Color2);
622 Записывает в ColorGradient значение LocalToParameter * ParameterToColor
624 Цикл — for(int32 UVIndex = 0;UVIndex < NumUVs;UVIndex++)
627   Объявляет — const FVector UV0(Vertices[0].UVs[UVIndex],0);
628   Объявляет — const FVector UV1(Vertices[1].UVs[UVIndex],0);
629   Объявляет — const FVector UV2(Vertices[2].UVs[UVIndex],0);
630   Объявляет — const FMatrix ParameterToUV = ComputeTriangleParameterToAttribute(UV0,UV1,UV2);
631   Записывает в UVGradient[UVIndex] значение LocalToParameter * ParameterToUV
```

<a id="sym-1328660"></a>

## MergeTriangleIntoPolygon

Source/Runtime/Engine/Private/GeomTools.cpp, строка 636 · function

```
bool MergeTriangleIntoPolygon(FClipSMPolygon & Polygon,const FClipSMTriangle & Triangle)
```

AST · строки 636–715

```
641 Если (Polygon.MaterialIndex != Triangle.MaterialIndex)
643   Возвращает false
645 Если (Polygon.bOverrideTangentBasis != Triangle.bOverrideTangentBasis)
647   Возвращает false
649 Если (Polygon.NumUVs != Triangle.NumUVs)
651   Возвращает false
653 Если (!Polygon.bOverrideTangentBasis && Polygon.SmoothingMask != Triangle.SmoothingMask)
655   Возвращает false
659 Если (!Triangle.FaceNormal.Equals(Polygon.FaceNormal,UE_THRESH_NORMALS_ARE_SAME))
661   Возвращает false
665 Если (!Triangle.TangentXGradient.Equals(Polygon.TangentXGradient))
667   Возвращает false
669 Если (!Triangle.TangentYGradient.Equals(Polygon.TangentYGradient))
671   Возвращает false
673 Если (!Triangle.TangentZGradient.Equals(Polygon.TangentZGradient))
675   Возвращает false
677 Если (!Triangle.ColorGradient.Equals(Polygon.ColorGradient))
679   Возвращает false
681 Цикл — for(int32 UVIndex = 0;UVIndex < Triangle.NumUVs;UVIndex++)
683   Если (!Triangle.UVGradient[UVIndex].Equals(Polygon.UVGradient[UVIndex]))
685     Возвращает false
689 Цикл — for(int32 PolygonEdgeIndex = 0;PolygonEdgeIndex < Polygon.Vertices.Num();PolygonEdgeIndex++)
691   Объявляет — const uint32 PolygonEdgeVertex0 = PolygonEdgeIndex + 0;
692   Объявляет — const uint32 PolygonEdgeVertex1 = (PolygonEdgeIndex + 1) % Polygon.Vertices.Num();
694   Цикл — for(uint32 TriangleEdgeIndex = 0;TriangleEdgeIndex < 3;TriangleEdgeIndex++)
696     Объявляет — const uint32 TriangleEdgeVertex0 = TriangleEdgeIndex + 0;
697     Объявляет — const uint32 TriangleEdgeVertex1 = (TriangleEdgeIndex + 1) % 3;
701     Если ( VertsAreEqual(Polygon.Vertices[PolygonEdgeVertex0],Triangle.Vertices[TriangleEdgeVertex1]) && VertsAreEqual(Polygon.Vertices[PolygonEdgeVertex1],Triangle.Vertices[TriangleEdgeVertex0]))
705       Объявляет — const int32 TriangleOppositeVertexIndex = (TriangleEdgeIndex + 2) % 3;
706       Вызывает Polygon.Vertices.Insert(Triangle.Vertices[TriangleOppositeVertexIndex],PolygonEdgeVertex1)
708       Возвращает true
714 Возвращает false
```

<a id="sym-1328661"></a>

## FGeomTools::RemoveRedundantTriangles

Source/Runtime/Engine/Private/GeomTools.cpp, строка 718 · function

```
void FGeomTools::RemoveRedundantTriangles(TArray<FClipSMTriangle> & Tris)
```

AST · строки 718–758

```
720 Объявляет — TArray<FClipSMPolygon> Polygons;
723 Цикл с условием — while(Tris.Num() > 0)
726   Объявляет — const FClipSMTriangle InitialTriangle = Tris.Pop();
727   Объявляет — FClipSMPolygon MergedPolygon(0);
728   Вызывает MergedPolygon.CopyFace(InitialTriangle)
729   Вызывает MergedPolygon.Vertices.Add(InitialTriangle.Vertices[0])
730   Вызывает MergedPolygon.Vertices.Add(InitialTriangle.Vertices[1])
731   Вызывает MergedPolygon.Vertices.Add(InitialTriangle.Vertices[2])
734   Цикл — for(int32 CandidateTriangleIndex = 0;CandidateTriangleIndex < Tris.Num();CandidateTriangleIndex++)
736     Объявляет — const FClipSMTriangle& MergeCandidateTriangle = Tris[CandidateTriangleIndex];
737     Если (MergeTriangleIntoPolygon(MergedPolygon, MergeCandidateTriangle))
740       Вызывает Tris.RemoveAtSwap(CandidateTriangleIndex)
743       Записывает в CandidateTriangleIndex значение -1
748   Вызывает Polygons.Add(MergedPolygon)
752 Цикл — for(int32 PolygonIndex = 0;PolygonIndex < Polygons.Num();PolygonIndex++)
754   Объявляет — TArray<FClipSMTriangle> Triangles;
755   Вызывает TriangulatePoly(Triangles,Polygons[PolygonIndex])
756   Вызывает Tris.Append(Triangles)
```

<a id="sym-1328662"></a>

## FSplitLine2D::FSplitLine2D

Source/Runtime/Engine/Private/GeomTools.cpp, строка 767 · function

```
FSplitLine2D::FSplitLine2D()
```

AST · строки 767–768

```
768 Пустое тело функции.
```

<a id="sym-1328663"></a>

## FSplitLine2D::FSplitLine2D

Source/Runtime/Engine/Private/GeomTools.cpp, строка 770 · function

```
FSplitLine2D::FSplitLine2D(const FVector2D & InBase,const FVector2D & InNormal)
```

AST · строки 770–775

```
772 Записывает в X значение InNormal.X
773 Записывает в Y значение InNormal.Y
774 Записывает в W значение (InBase | InNormal)
```

<a id="sym-1328664"></a>

## FSplitLine2D::PlaneDot

Source/Runtime/Engine/Private/GeomTools.cpp, строка 778 · function

```
float FSplitLine2D::PlaneDot(const FVector2D & P) const
```

AST · строки 778–781

```
780 Возвращает X*P.X + Y*P.Y - W
```

<a id="sym-1328665"></a>

## FGeomTools::Split2DPolysWithPlane

Source/Runtime/Engine/Private/GeomTools.cpp, строка 785 · function

```
void FGeomTools::Split2DPolysWithPlane(FUtilPoly2DSet & PolySet,const FPlane & Plane,const FColor & ExteriorVertColor,const FColor & InteriorVertColor)
```

AST · строки 785–888

```
788 Объявляет — FVector WNormal = FVector(Plane.X, Plane.Y, Plane.Z);
789 Объявляет — FVector WBase = WNormal * Plane.W;
792 Объявляет — FVector LNormal = PolySet.PolyToWorld.InverseTransformVector(WNormal);
795 Если (FMath::Abs(LNormal.Z) > (1.f - 0.001f))
798   Объявляет — float Dist = Plane.PlaneDot(PolySet.PolyToWorld.GetOrigin());
800   Если (Dist > 0.f)
802     Вызывает PolySet.Polys.Empty()
805   Завершает вызов без значения
808 Объявляет — FVector LBase = PolySet.PolyToWorld.InverseTransformPosition(WBase);
811 Объявляет — FVector NormInOtherPlane = FVector(0,0,1) - (LNormal * (FVector(0,0,1) | LNormal));
819 Объявляет — FVector VEnd = LBase - (10.f * NormInOtherPlane);
821 Объявляет — FVector Intersect = FMath::LinePlaneIntersection(LBase, VEnd, FVector::ZeroVector, FVector(0,0,1));
822 Вызывает check(!Intersect.ContainsNaN())
825 Объявляет — FVector2D Normal2D = FVector2D(LNormal.X, LNormal.Y).GetSafeNormal();
826 Объявляет — FVector2D Base2D = FVector2D(Intersect.X, Intersect.Y);
827 Объявляет — FSplitLine2D Plane2D(Base2D, Normal2D);
829 Цикл — for(int32 PolyIndex=PolySet.Polys.Num()-1; PolyIndex>=0; PolyIndex--)
831   Объявляет — FUtilPoly2D& Poly = PolySet.Polys[PolyIndex];
832   Объявляет — int32 NumPVerts = Poly.Verts.Num();
835   Объявляет — TArray<float> PlaneDist;
836   Вызывает PlaneDist.AddZeroed(NumPVerts)
837   Цикл — for(int32 i=0; i<NumPVerts; i++)
839     Записывает в PlaneDist[i] значение Plane2D.PlaneDot(Poly.Verts[i].Pos)
842   Объявляет — TArray<FUtilVertex2D> FinalVerts;
843   Цикл — for(int32 ThisVert=0; ThisVert<NumPVerts; ThisVert++)
845     Объявляет — bool bStartInside = (PlaneDist[ThisVert] < 0.f);
847     Если (bStartInside)
849       Вызывает FinalVerts.Add( Poly.Verts[ThisVert] )
853     Объявляет — int32 NextVert = (ThisVert+1)%NumPVerts;
855     Если (PlaneDist[ThisVert] * PlaneDist[NextVert] < 0.f)
858       Объявляет — float Alpha = -PlaneDist[ThisVert] / (PlaneDist[NextVert] - PlaneDist[ThisVert]);
859       Объявляет — FVector2D NewVertPos = FMath::Lerp(Poly.Verts[ThisVert].Pos, Poly.Verts[NextVert].Pos, Alpha);
862       Объявляет — FColor NewVertColor = (Poly.Verts[ThisVert].bInteriorEdge) ? InteriorVertColor : ExteriorVertColor;
864       Объявляет — FUtilVertex2D NewVert = FUtilVertex2D(NewVertPos, NewVertColor);
867       Если (bStartInside || Poly.Verts[ThisVert].bInteriorEdge)
869         Записывает в NewVert.bInteriorEdge значение true
873       Вызывает FinalVerts.Add(NewVert)
878   Если (FinalVerts.Num() == 0)
880     Вызывает PolySet.Polys.RemoveAt(PolyIndex)
883   Иначе
885     Записывает в Poly.Verts значение FinalVerts
```

<a id="sym-1328666"></a>

## FGeomTools2D::IsPolygonWindingCCW

Source/Runtime/Engine/Private/GeomTools.cpp, строка 892 · function

```
bool FGeomTools2D::IsPolygonWindingCCW(const TArray<FVector2D> & Points)
```

AST · строки 892–903

```
894 Объявляет — float Sum = 0.0f;
895 Объявляет — const int PointCount = Points.Num();
896 Цикл — for (int PointIndex = 0; PointIndex < PointCount; ++PointIndex)
898   Объявляет — const FVector2D& A = Points[PointIndex];
899   Объявляет — const FVector2D& B = Points[(PointIndex + 1) % PointCount];
900   Обновляет Sum операцией += с (B.X - A.X) * (B.Y + A.Y)
902 Возвращает (Sum < 0.0f)
```

<a id="sym-1328667"></a>

## FGeomTools2D::IsPolygonWindingCCW

Source/Runtime/Engine/Private/GeomTools.cpp, строка 905 · function

```
bool FGeomTools2D::IsPolygonWindingCCW(const TArray<FIntPoint> & Points)
```

AST · строки 905–916

```
907 Объявляет — int32 Sum = 0;
908 Объявляет — const int PointCount = Points.Num();
909 Цикл — for (int PointIndex = 0; PointIndex < PointCount; ++PointIndex)
911   Объявляет — const FIntPoint& A = Points[PointIndex];
912   Объявляет — const FIntPoint& B = Points[(PointIndex + 1) % PointCount];
913   Обновляет Sum операцией += с (B.X - A.X) * (B.Y + A.Y)
915 Возвращает (Sum < 0)
```

<a id="sym-1328668"></a>

## IsPolygonConvex

Source/Runtime/Engine/Private/GeomTools.cpp, строка 919 · function

```
bool IsPolygonConvex(const TArray<FVector2D> & Points)
```

AST · строки 919–944

```
921 Объявляет — const int PointCount = Points.Num();
922 Объявляет — float Sign = 0;
923 Цикл — for (int32 PointIndex = 0; PointIndex < PointCount; ++PointIndex)
925   Объявляет — const FVector2D& A = Points[PointIndex];
926   Объявляет — const FVector2D& B = Points[(PointIndex + 1) % PointCount];
927   Объявляет — const FVector2D& C = Points[(PointIndex + 2) % PointCount];
928   Объявляет — float Det = (B.X - A.X) * (C.Y - B.Y) - (B.Y - A.Y) * (C.X - B.X);
929   Объявляет — float DetSign = FMath::Sign(Det);
930   Если (DetSign != 0)
932     Если (Sign == 0)
934       Записывает в Sign значение DetSign
936     Иначе
936       Если (Sign != DetSign)
938         Возвращает false
943 Возвращает true
```

<a id="sym-1328669"></a>

## IsAdditivePointInTriangle

Source/Runtime/Engine/Private/GeomTools.cpp, строка 947 · function

```
bool IsAdditivePointInTriangle(const FVector2D & TestPoint,const FVector2D & A,const FVector2D & B,const FVector2D & C)
```

AST · строки 947–962

```
949 Объявляет — const FVector2D AP = TestPoint - A;
950 Объявляет — const FVector2D BP = TestPoint - B;
951 Объявляет — const FVector2D AB = B - A;
952 Объявляет — const FVector2D AC = C - A;
953 Объявляет — const FVector2D BC = C - B;
954 Если (FVector2D::CrossProduct(AB, AP) <= 0.0f)
954   Возвращает false
955 Если (FVector2D::CrossProduct(AP, AC) <= 0.0f)
955   Возвращает false
956 Если (FVector2D::CrossProduct(BC, BP) <= 0.0f)
956   Возвращает false
957 Если (AP.SizeSquared() < 2.0f)
957   Возвращает false
958 Если (BP.SizeSquared() < 2.0f)
958   Возвращает false
959 Объявляет — const FVector2D CP = TestPoint - C;
960 Если (CP.SizeSquared() < 2.0f)
960   Возвращает false
961 Возвращает true
```

<a id="sym-1328670"></a>

## VectorSign

Source/Runtime/Engine/Private/GeomTools.cpp, строка 964 · function

```
float VectorSign(const FVector2D & Vec,const FVector2D & A,const FVector2D & B)
```

AST · строки 964–967

```
966 Возвращает FMath::Sign((B.X - A.X) * (Vec.Y - A.Y) - (B.Y - A.Y) * (Vec.X - A.X))
```

<a id="sym-1328671"></a>

## IsPointInTriangle

Source/Runtime/Engine/Private/GeomTools.cpp, строка 971 · function

```
bool IsPointInTriangle(const FVector2D & TestPoint,const FVector2D & A,const FVector2D & B,const FVector2D & C)
```

AST · строки 971–980

```
973 Объявляет — float BA = VectorSign(B, A, TestPoint);
974 Объявляет — float CB = VectorSign(C, B, TestPoint);
975 Объявляет — float AC = VectorSign(A, C, TestPoint);
979 Возвращает BA == CB && CB == AC
```

<a id="sym-1328672"></a>

## IsPointOnLineSegment

Source/Runtime/Engine/Private/GeomTools.cpp, строка 983 · function

```
bool IsPointOnLineSegment(const FVector2D & TestPoint,const FVector2D & A,const FVector2D & B)
```

AST · строки 983–994

```
985 Объявляет — FVector2D BA = B - A;
986 Объявляет — FVector2D PA = TestPoint - A;
987 Объявляет — double SizeSquaredBA = FVector2D::DotProduct(BA, BA);
988 Объявляет — double AreaCompareThreshold = UE_DOUBLE_KINDA_SMALL_NUMBER * SizeSquaredBA;
989 Объявляет — double ParallelogramArea = BA.X * PA.Y - BA.Y * PA.X;
991 Возвращает TestPoint.X >= FMath::Min(A.X, B.X) && TestPoint.X <= FMath::Max(A.X, B.X) && // X within AB.X, including ON A or B TestPoint.Y >= FMath::Min(A.Y, B.Y) && TestPoint.Y <= FMath::Max(A.Y, B.Y) && // Y within AB.Y, including ON A or B FMath::Abs(ParallelogramArea) < AreaCompareThreshold
```

<a id="sym-1328673"></a>

## JoinSubtractiveToAdditive

Source/Runtime/Engine/Private/GeomTools.cpp, строка 996 · function

```
void JoinSubtractiveToAdditive(TArray<FVector2D> & AdditivePoly,const TArray<FVector2D> & SubtractivePoly,const int AdditiveJoinIndex,const int SubtractiveJoinIndex)
```

AST · строки 996–1016

```
998 Объявляет — TArray<FVector2D> NewAdditivePoly;
999 Цикл — for (int AdditiveIndex = 0; AdditiveIndex < AdditivePoly.Num(); ++AdditiveIndex)
1001   Вызывает NewAdditivePoly.Add(AdditivePoly[AdditiveIndex])
1002   Если (AdditiveIndex == AdditiveJoinIndex)
1004     Цикл — for (int SubtractiveIndex = SubtractiveJoinIndex; SubtractiveIndex < SubtractivePoly.Num(); ++SubtractiveIndex)
1006       Вызывает NewAdditivePoly.Add(SubtractivePoly[SubtractiveIndex])
1008     Цикл — for (int SubtractiveIndex = 0; SubtractiveIndex <= SubtractiveJoinIndex; ++SubtractiveIndex)
1010       Вызывает NewAdditivePoly.Add(SubtractivePoly[SubtractiveIndex])
1012     Вызывает NewAdditivePoly.Add(AdditivePoly[AdditiveIndex])
1015 Записывает в AdditivePoly значение NewAdditivePoly
```

<a id="sym-1328674"></a>

## JoinMutuallyVisible

Source/Runtime/Engine/Private/GeomTools.cpp, строка 1019 · function

```
void JoinMutuallyVisible(TArray<FVector2D> & AdditivePoly,const TArray<FVector2D> & SubtractivePoly)
```

AST · строки 1019–1131

```
1021 Объявляет — const int NumAdditivePoly = AdditivePoly.Num();
1022 Объявляет — const int NumSubtractivePoly = SubtractivePoly.Num();
1023 Если (NumSubtractivePoly == 0)
1025   Завершает вызов без значения
1029 Объявляет — int IndexMaxX = 0;
1031 Объявляет — float MaxX = SubtractivePoly[0].X;
1032 Цикл — for (int Index = 1; Index < NumSubtractivePoly; ++Index)
1034   Если (SubtractivePoly[Index].X > MaxX)
1036     Записывает в MaxX значение SubtractivePoly[Index].X
1037     Записывает в IndexMaxX значение Index
1041 Объявляет — const FVector2D PointMaxX = SubtractivePoly[IndexMaxX];
1045 Объявляет — int EdgeStartPointIndex = 0;
1046 Объявляет — int EdgeEndPointIndex = 0;
1047 Объявляет — bool bIntersectedAtVertex = false;
1048 Объявляет — float LeftMostIntersectX = UE_MAX_FLT;
1049 Объявляет — const FVector2D A = PointMaxX;
1050 Объявляет — const FVector2D AB = FVector2D(1.0f, 0.0f);
1051 Цикл — for (int AdditiveIndex = 0; AdditiveIndex < NumAdditivePoly; ++AdditiveIndex)
1053   Объявляет — const FVector2D& C = AdditivePoly[AdditiveIndex];
1054   Объявляет — const FVector2D& D = AdditivePoly[(AdditiveIndex + 1) % NumAdditivePoly];
1055   Объявляет — const FVector2D CD = D - C;
1057   Если (CD.Y > 0.0f)
1059     Объявляет — const float DetS = AB.X * CD.Y - AB.Y * CD.X;
1060     Объявляет — const float DetT = CD.X * AB.Y - CD.Y * AB.X;
1061     Если (DetS != 0.0f && DetT != 0.0f)
1063       Объявляет — const float S = (A.Y * CD.X - C.Y * CD.X - A.X * CD.Y + C.X * CD.Y) / DetS;
1064       Объявляет — const float T = (C.Y * AB.X - A.Y * AB.X - C.X * AB.Y + A.X * AB.Y) / DetT;
1065       Если (S >= 0.0f && T >= 0.0f && T <= 1.0f)
1067         Объявляет — const float IntersectX = A.X + AB.X * S;
1068         Если (IntersectX < LeftMostIntersectX)
1070           Записывает в LeftMostIntersectX значение IntersectX
1071           Записывает в EdgeStartPointIndex значение AdditiveIndex
1072           Записывает в EdgeEndPointIndex значение (AdditiveIndex + 1) % NumAdditivePoly
1073           Если (T < FLT_EPSILON)
1075             Записывает в bIntersectedAtVertex значение true
1077           Иначе
1077             Если (T > 1.0f - FLT_EPSILON)
1079               Записывает в bIntersectedAtVertex значение true
1080               Записывает в EdgeStartPointIndex значение EdgeEndPointIndex
1089 Если (bIntersectedAtVertex)
1091   Вызывает JoinSubtractiveToAdditive(AdditivePoly, SubtractivePoly, EdgeStartPointIndex, IndexMaxX)
1092   Завершает вызов без значения
1096 Объявляет — const FVector2D Intersect(LeftMostIntersectX, PointMaxX.Y);
1097 Объявляет — const int IndexP = (AdditivePoly[EdgeStartPointIndex].X > AdditivePoly[EdgeEndPointIndex].X) ? EdgeStartPointIndex : EdgeEndPointIndex;
1098 Объявляет — const FVector2D P = AdditivePoly[IndexP];
1102 Объявляет — const FVector2D TriA = PointMaxX;
1103 Объявляет — const FVector2D TriB = (P.Y < Intersect.Y) ? P : Intersect;
1104 Объявляет — const FVector2D TriC = (P.Y < Intersect.Y) ? Intersect : P;
1105 Объявляет — float CosAngleMax = 0.0f;
1106 Объявляет — float DistanceMin = UE_MAX_FLT;
1107 Объявляет — int IndexR = -1;
1108 Цикл — for (int AdditiveIndex = 0; AdditiveIndex < NumAdditivePoly; ++AdditiveIndex)
1111   Если (AdditiveIndex == IndexP)
1113     Переходит к следующей итерации — continue;
1116   Если (IsAdditivePointInTriangle(AdditivePoly[AdditiveIndex], TriA, TriB, TriC))
1118     Объявляет — const FVector2D MR = AdditivePoly[AdditiveIndex] - PointMaxX;
1119     Объявляет — const float CosAngle = MR.X / MR.Size();
1120     Объявляет — const float DSq = MR.SizeSquared();
1121     Если (CosAngle > CosAngleMax || (CosAngle == CosAngleMax && DSq < DistanceMin))
1123       Записывает в CosAngleMax значение CosAngle
1124       Записывает в DistanceMin значение DSq
1125       Записывает в IndexR значение AdditiveIndex
1130 Вызывает JoinSubtractiveToAdditive(AdditivePoly, SubtractivePoly, (IndexR == -1) ? IndexP : IndexR, IndexMaxX)
```

<a id="sym-1328675"></a>

## MergeTriangleIntoPolygon

Source/Runtime/Engine/Private/GeomTools.cpp, строка 1136 · function

```
bool MergeTriangleIntoPolygon(TArray<FVector2D> & PolygonVertices,const FVector2D & TriangleVertexA,const FVector2D & TriangleVertexB,const FVector2D & TriangleVertexC,bool bConvex=false)
```

AST · строки 1136–1181

```
1141 Объявляет — FVector2D TriangleVertices[3] = { TriangleVertexA, TriangleVertexB, TriangleVertexC };
1143 Цикл — for (int32 PolygonEdgeIndex = 0; PolygonEdgeIndex < PolygonVertices.Num(); PolygonEdgeIndex++)
1145   Объявляет — const uint32 PolygonEdgeVertex0 = PolygonEdgeIndex + 0;
1146   Объявляет — const uint32 PolygonEdgeVertex1 = (PolygonEdgeIndex + 1) % PolygonVertices.Num();
1148   Цикл — for (uint32 TriangleEdgeIndex = 0; TriangleEdgeIndex < 3; TriangleEdgeIndex++)
1150     Объявляет — const uint32 TriangleEdgeVertex0 = TriangleEdgeIndex + 0;
1151     Объявляет — const uint32 TriangleEdgeVertex1 = (TriangleEdgeIndex + 1) % 3;
1155     Если (PolygonVertices[PolygonEdgeVertex0].Equals(TriangleVertices[TriangleEdgeVertex1], UE_THRESH_POINTS_ARE_SAME) && PolygonVertices[PolygonEdgeVertex1].Equals(TriangleVertices[TriangleEdgeVertex0], UE_THRESH_POINTS_ARE_SAME))
1158       Объявляет — bool bMergeTriangle = true;
1159       Если (bConvex)
1161         Объявляет — TArray<FVector2D> TmpPolygonVertcies = PolygonVertices;
1162         Объявляет — const int32 TriangleOppositeVertexIndex = (TriangleEdgeIndex + 2) % 3;
1163         Вызывает TmpPolygonVertcies.Insert(TriangleVertices[TriangleOppositeVertexIndex], PolygonEdgeVertex1)
1164         Записывает в bMergeTriangle значение IsPolygonConvex(TmpPolygonVertcies)
1167       Если (bMergeTriangle)
1170         Объявляет — const int32 TriangleOppositeVertexIndex = (TriangleEdgeIndex + 2) % 3;
1171         Вызывает PolygonVertices.Insert(TriangleVertices[TriangleOppositeVertexIndex], PolygonEdgeVertex1)
1173         Возвращает true
1180 Возвращает false
```

<a id="sym-1328676"></a>

## FGeomTools2D::ReducePolygons

Source/Runtime/Engine/Private/GeomTools.cpp, строка 1184 · function

```
TArray<TArray<FVector2D>> FGeomTools2D::ReducePolygons(const TArray<TArray<FVector2D>> & Polygons,const TArray<bool> & PolygonNegativeWinding)
```

AST · строки 1184–1276

```
1186 Объявляет — TArray<TArray<FVector2D>> ReturnPolygons;
1188 Объявляет — int NumPolygons = Polygons.Num();
1190 Объявляет — TArray<float> MaxXValues;
1191 Цикл — for (int PolyIndex = 0; PolyIndex < NumPolygons; ++PolyIndex)
1193   Объявляет — float MaxX = -UE_BIG_NUMBER;
1194   Объявляет — const TArray<FVector2D>& Vertices = Polygons[PolyIndex];
1195   Цикл — for (int VertexIndex = 0; VertexIndex < Vertices.Num(); ++VertexIndex)
1197     Записывает в MaxX значение FMath::Max(Vertices[VertexIndex].X, MaxX)
1199   Вызывает MaxXValues.Add(MaxX)
1203 Цикл — for (int PolyIndex = 0; PolyIndex < NumPolygons; ++PolyIndex)
1205   Если (!PolygonNegativeWinding[PolyIndex])
1207     Объявляет — TArray<FVector2D> Verts(Polygons[PolyIndex]);
1210     Объявляет — TArray<int> SubtractiveShapeIndices;
1211     Цикл — for (int J = 0; J < NumPolygons; ++J)
1213       Объявляет — const TArray<FVector2D>& CandidateShape = Polygons[J];
1214       Если (PolygonNegativeWinding[J])
1216         Если (IsPointInPolygon(CandidateShape[0], Verts))
1218           Вызывает SubtractiveShapeIndices.Add(J)
1224     Цикл — for (int J = 0; J < SubtractiveShapeIndices.Num();)
1226       Объявляет — const TArray<FVector2D>& ourShape = Polygons[SubtractiveShapeIndices[J]];
1227       Объявляет — bool bRemoveOurShape = false;
1228       Цикл — for (int K = 0; K < SubtractiveShapeIndices.Num(); ++K)
1230         Если (J == K)
1232           Переходит к следующей итерации — continue;
1234         Если (IsPointInPolygon(ourShape[0], Polygons[SubtractiveShapeIndices[K]]))
1236           Записывает в bRemoveOurShape значение true
1237           Выходит из ближайшего цикла или switch — break;
1240       Если (bRemoveOurShape)
1242         Вызывает SubtractiveShapeIndices.RemoveAt(J)
1244       Иначе
1246         Операция — ++J
1251     Объявляет — const int NumSubtractiveShapes = SubtractiveShapeIndices.Num();
1252     Цикл — for (int J = 0; J < NumSubtractiveShapes; ++J)
1254       Цикл — for (int K = J + 1; K < NumSubtractiveShapes; ++K)
1256         Если (MaxXValues[SubtractiveShapeIndices[J]] < MaxXValues[SubtractiveShapeIndices[K]])
1258           Объявляет — int tempIndex = SubtractiveShapeIndices[J];
1259           Записывает в SubtractiveShapeIndices[J] значение SubtractiveShapeIndices[K]
1260           Записывает в SubtractiveShapeIndices[K] значение tempIndex
1265     Цикл — for (int SubtractiveIndex = 0; SubtractiveIndex < NumSubtractiveShapes; ++SubtractiveIndex)
1267       Вызывает JoinMutuallyVisible(Verts, Polygons[SubtractiveShapeIndices[SubtractiveIndex]])
1271     Вызывает ReturnPolygons.Add(Verts)
1275 Возвращает ReturnPolygons
```

<a id="sym-1328677"></a>

## FGeomTools2D::CorrectPolygonWinding

Source/Runtime/Engine/Private/GeomTools.cpp, строка 1279 · function

```
void FGeomTools2D::CorrectPolygonWinding(TArray<FVector2D> & OutVertices,const TArray<FVector2D> & Vertices,const bool bNegativeWinding)
```

AST · строки 1279–1303

```
1281 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGeomTools2D::CorrectPolygonWinding)
1282 Если (Vertices.Num() >= 3)
1285   Если ((!bNegativeWinding && !IsPolygonWindingCCW(Vertices)) || (bNegativeWinding && IsPolygonWindingCCW(Vertices)))
1289     Цикл — for (int32 VertexIndex = Vertices.Num() - 1; VertexIndex >= 0; --VertexIndex)
1291       Операция — new (OutVertices) FVector2D(Vertices[VertexIndex])
1294   Иначе
1297     Цикл — for (int32 VertexIndex = 0; VertexIndex < Vertices.Num(); ++VertexIndex)
1299       Операция — new (OutVertices) FVector2D(Vertices[VertexIndex])
```

<a id="sym-1328678"></a>

## FGeomTools2D::ArePolygonsValid

Source/Runtime/Engine/Private/GeomTools.cpp, строка 1306 · function

```
bool FGeomTools2D::ArePolygonsValid(const TArray<TArray<FVector2D>> & Polygons)
```

AST · строки 1306–1392

```
1308 Объявляет — const int PolygonCount = Polygons.Num();
1311 Цикл — for (int PolygonIndexA = 0; PolygonIndexA < PolygonCount; ++PolygonIndexA)
1313   Объявляет — const TArray<FVector2D>& PolygonA = Polygons[PolygonIndexA];
1314   Объявляет — const bool bIsWindingA_CCW = IsPolygonWindingCCW(PolygonA);
1315   Цикл — for (int PolygonIndexB = PolygonIndexA + 1; PolygonIndexB < PolygonCount; ++PolygonIndexB)
1317     Объявляет — const TArray<FVector2D>& PolygonB = Polygons[PolygonIndexB];
1318     Объявляет — const bool bIsWindingB_CCW = IsPolygonWindingCCW(PolygonB);
1321     Если (bIsWindingA_CCW && bIsWindingB_CCW)
1323       Переходит к следующей итерации — continue;
1327     Цикл — for (int VertexA = 0; VertexA < PolygonA.Num(); ++VertexA)
1329       Объявляет — const FVector2D& A0 = PolygonA[VertexA];
1330       Объявляет — const FVector2D& A1 = PolygonA[(VertexA + 1) % PolygonA.Num()];
1331       Объявляет — const FVector2D A10 = A1 - A0;
1333       Цикл — for (int VertexB = 0; VertexB < PolygonB.Num(); ++VertexB)
1335         Объявляет — const FVector2D B0 = PolygonB[VertexB];
1336         Объявляет — const FVector2D B1 = PolygonB[(VertexB + 1) % PolygonB.Num()];
1337         Объявляет — const FVector2D B10 = B1 - B0;
1339         Объявляет — const float DetS = A10.X * B10.Y - A10.Y * B10.X;
1340         Объявляет — const float DetT = B10.X * A10.Y - B10.Y * A10.X;
1341         Если (DetS != 0.0f && DetT != 0.0f)
1343           Объявляет — const float S = (A0.Y * B10.X - B0.Y * B10.X - A0.X * B10.Y + B0.X * B10.Y) / DetS;
1344           Объявляет — const float T = (B0.Y * A10.X - A0.Y * A10.X - B0.X * A10.Y + A0.X * A10.Y) / DetT;
1345           Если (S >= 0.0f && S <= 1.0f && T >= 0.0f && T <= 1.0f)
1348             Вызывает UE_LOGF(LogGeomTools, Log, "Edges in polygon %d and %d intersect", PolygonIndexA, PolygonIndexB)
1349             Возвращает false
1391 Возвращает true
```

<a id="sym-1328679"></a>

## AreEdgesMergeable

Source/Runtime/Engine/Private/GeomTools.cpp, строка 1396 · function

```
bool AreEdgesMergeable(const FVector2D & V0,const FVector2D & V1,const FVector2D & V2)
```

AST · строки 1396–1413

```
1398 Объявляет — const FVector2D MergedEdgeVector = V2 - V0;
1399 Объявляет — const float MergedEdgeLengthSquared = MergedEdgeVector.SizeSquared();
1400 Если (MergedEdgeLengthSquared > UE_DELTA)
1403   Объявляет — const float IntermediateVertexEdgeFraction = ((V2 - V0) | (V1 - V0)) / MergedEdgeLengthSquared;
1404   Объявляет — const FVector2D InterpolatedVertex = V0 + (V2 - V0) * IntermediateVertexEdgeFraction;
1407   Возвращает InterpolatedVertex.Equals(V1, UE_THRESH_POINTS_ARE_SAME)
1409 Иначе
1411   Возвращает true
```

<a id="sym-1328680"></a>

## FGeomTools2D::TriangulatePoly

Source/Runtime/Engine/Private/GeomTools.cpp, строка 1418 · function

```
bool FGeomTools2D::TriangulatePoly(TArray<FVector2D> & OutTris,const TArray<FVector2D> & InPolyVerts,bool bKeepColinearVertices)
```

AST · строки 1418–1519

```
1420 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGeomTools2D::TriangulatePoly)
1422 Если (InPolyVerts.Num() < 3)
1425   Возвращает true
1429 Объявляет — TArray<FVector2D> PolyVerts = InPolyVerts;
1432 Цикл с условием — while (true)
1434   Если (!bKeepColinearVertices)
1437     Цикл — for (int32 VertexIndex = 0; VertexIndex < PolyVerts.Num(); VertexIndex++)
1439       Объявляет — const int32 I0 = (VertexIndex + 0) % PolyVerts.Num();
1440       Объявляет — const int32 I1 = (VertexIndex + 1) % PolyVerts.Num();
1441       Объявляет — const int32 I2 = (VertexIndex + 2) % PolyVerts.Num();
1442       Если (AreEdgesMergeable(PolyVerts[I0], PolyVerts[I1], PolyVerts[I2]))
1444         Вызывает PolyVerts.RemoveAt(I1)
1445         Операция — VertexIndex--
1450   Если (PolyVerts.Num() < 3)
1452     Выходит из ближайшего цикла или switch — break;
1454   Иначе
1457     Объявляет — bool bFoundEar = false;
1458     Цикл — for (int32 EarVertexIndex = 0; EarVertexIndex < PolyVerts.Num(); EarVertexIndex++)
1461       Объявляет — const int32 AIndex = (EarVertexIndex == 0) ? PolyVerts.Num() - 1 : EarVertexIndex - 1;
1462       Объявляет — const int32 BIndex = EarVertexIndex;
1463       Объявляет — const int32 CIndex = (EarVertexIndex + 1) % PolyVerts.Num();
1466       Объявляет — const FVector2D ABEdge = PolyVerts[BIndex] - PolyVerts[AIndex];
1467       Объявляет — const FVector2D ACEdge = PolyVerts[CIndex] - PolyVerts[AIndex];
1468       Если ((ABEdge ^ ACEdge) < 0.0f)
1470         Переходит к следующей итерации — continue;
1473       Объявляет — bool bFoundVertInside = false;
1475       Цикл — for (int32 VertexIndex = 0; VertexIndex < PolyVerts.Num(); VertexIndex++)
1477         Объявляет — const FVector2D& CurrentVertex = PolyVerts[VertexIndex];
1482         Если (VertexIndex != AIndex && VertexIndex != BIndex && VertexIndex != CIndex && CurrentVertex != PolyVerts[AIndex] && CurrentVertex != PolyVerts[BIndex] && CurrentVertex != PolyVerts[CIndex] && (IsPointInTriangle(CurrentVertex, PolyVerts[AIndex], PolyVerts[BIndex], PolyVerts[CIndex]) || IsPointOnLineSegment(CurrentVertex, PolyVerts[CIndex], PolyVerts[AIndex])))
1486           Записывает в bFoundVertInside значение true
1487           Выходит из ближайшего цикла или switch — break;
1492       Если (!bFoundVertInside)
1495         Вызывает OutTris.Add(PolyVerts[AIndex])
1496         Вызывает OutTris.Add(PolyVerts[BIndex])
1497         Вызывает OutTris.Add(PolyVerts[CIndex])
1500         Вызывает PolyVerts.RemoveAt(EarVertexIndex)
1502         Записывает в bFoundEar значение true
1503         Выходит из ближайшего цикла или switch — break;
1508     Если (!bFoundEar)
1511       Вызывает UE_LOGF(LogGeomTools, Log, "Triangulation of poly failed.")
1512       Вызывает OutTris.Empty()
1513       Возвращает false
1518 Возвращает true
```

<a id="sym-1328681"></a>

## FGeomTools2D::RemoveRedundantTriangles

Source/Runtime/Engine/Private/GeomTools.cpp, строка 1522 · function

```
void FGeomTools2D::RemoveRedundantTriangles(TArray<FVector2D> & OutTriangles,const TArray<FVector2D> & InTriangleVertices)
```

AST · строки 1522–1567

```
1524 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGeomTools2D::RemoveRedundantTriangles)
1525 Операция — struct FLocalTriangle { int VertexA, VertexB, VertexC; }
1530 Объявляет — TArray<FLocalTriangle> Triangles;
1531 Цикл — for (int32 TriangleVertexIndex = 0; TriangleVertexIndex < InTriangleVertices.Num(); TriangleVertexIndex += 3)
1533   Объявляет — FLocalTriangle* NewTriangle = new (Triangles) FLocalTriangle();
1534   Записывает в NewTriangle->VertexA значение TriangleVertexIndex + 0
1535   Записывает в NewTriangle->VertexB значение TriangleVertexIndex + 1
1536   Записывает в NewTriangle->VertexC значение TriangleVertexIndex + 2
1539 Цикл с условием — while (Triangles.Num() > 0)
1541   Объявляет — TArray<FVector2D> PolygonVertices;
1543   Объявляет — const FLocalTriangle InitialTriangle = Triangles.Pop(EAllowShrinking::No);
1544   Вызывает PolygonVertices.Add(InTriangleVertices[InitialTriangle.VertexA])
1545   Вызывает PolygonVertices.Add(InTriangleVertices[InitialTriangle.VertexB])
1546   Вызывает PolygonVertices.Add(InTriangleVertices[InitialTriangle.VertexC])
1549   Цикл — for (int32 CandidateTriangleIndex = 0; CandidateTriangleIndex < Triangles.Num(); ++CandidateTriangleIndex)
1551     Объявляет — const FLocalTriangle& MergeCandidateTriangle = Triangles[CandidateTriangleIndex];
1552     Если (MergeTriangleIntoPolygon(PolygonVertices, InTriangleVertices[MergeCandidateTriangle.VertexA], InTriangleVertices[MergeCandidateTriangle.VertexB], InTriangleVertices[MergeCandidateTriangle.VertexC]))
1555       Вызывает Triangles.RemoveAtSwap(CandidateTriangleIndex)
1558       Записывает в CandidateTriangleIndex значение -1
1563   Объявляет — TArray<FVector2D> TriangulatedPoly;
1564   Вызывает TriangulatePoly(/*out*/TriangulatedPoly, PolygonVertices)
1565   Вызывает OutTriangles.Append(TriangulatedPoly)
```

<a id="sym-1328682"></a>

## FGeomTools2D::GenerateConvexPolygonsFromTriangles

Source/Runtime/Engine/Private/GeomTools.cpp, строка 1570 · function

```
void FGeomTools2D::GenerateConvexPolygonsFromTriangles(TArray<TArray<FVector2D>> & OutPolygons,const TArray<FVector2D> & InTriangleVertices)
```

AST · строки 1570–1612

```
1572 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGeomTools2D::GenerateConvexPolygonsFromTriangles)
1573 Операция — struct FLocalTriangle { int VertexA, VertexB, VertexC; }
1578 Объявляет — TArray<FLocalTriangle> Triangles;
1579 Цикл — for (int32 TriangleVertexIndex = 0; TriangleVertexIndex < InTriangleVertices.Num(); TriangleVertexIndex += 3)
1581   Объявляет — FLocalTriangle* NewTriangle = new (Triangles) FLocalTriangle();
1582   Записывает в NewTriangle->VertexA значение TriangleVertexIndex + 0
1583   Записывает в NewTriangle->VertexB значение TriangleVertexIndex + 1
1584   Записывает в NewTriangle->VertexC значение TriangleVertexIndex + 2
1587 Цикл с условием — while (Triangles.Num() > 0)
1589   Объявляет — TArray<FVector2D> PolygonVertices;
1591   Объявляет — const FLocalTriangle InitialTriangle = Triangles.Pop(EAllowShrinking::No);
1592   Вызывает PolygonVertices.Add(InTriangleVertices[InitialTriangle.VertexA])
1593   Вызывает PolygonVertices.Add(InTriangleVertices[InitialTriangle.VertexB])
1594   Вызывает PolygonVertices.Add(InTriangleVertices[InitialTriangle.VertexC])
1597   Цикл — for (int32 CandidateTriangleIndex = 0; CandidateTriangleIndex < Triangles.Num(); ++CandidateTriangleIndex)
1599     Объявляет — const FLocalTriangle& MergeCandidateTriangle = Triangles[CandidateTriangleIndex];
1600     Если (MergeTriangleIntoPolygon(PolygonVertices, InTriangleVertices[MergeCandidateTriangle.VertexA], InTriangleVertices[MergeCandidateTriangle.VertexB], InTriangleVertices[MergeCandidateTriangle.VertexC], true))
1603       Вызывает Triangles.RemoveAtSwap(CandidateTriangleIndex)
1606       Записывает в CandidateTriangleIndex значение -1
1610   Вызывает OutPolygons.Add(PolygonVertices)
```

<a id="sym-1328683"></a>

## FGeomTools2D::GenerateConvexHullFromPoints

Source/Runtime/Engine/Private/GeomTools.cpp, строка 1615 · function

```
void FGeomTools2D::GenerateConvexHullFromPoints(TArray<FVector2D> & OutConvexHull,TArray<FVector2D> & SourcePoints)
```

AST · строки 1615–1631

```
1617 Объявляет — int SourcePointsCount = SourcePoints.Num();
1618 Если (SourcePointsCount < 3)
1620   Завершает вызов без значения
1623 Объявляет — TArray<int32> HullIndices;
1624 Вызывает ConvexHull2D::ComputeConvexHull(SourcePoints, HullIndices)
1625 Вызывает OutConvexHull.Empty(HullIndices.Num())
1627 Перебор — for (int32 HullIdx : HullIndices)
1629   Вызывает OutConvexHull.Add(SourcePoints[HullIdx])
```

<a id="sym-1328684"></a>

## FGeomTools2D::IsPointInPolygon

Source/Runtime/Engine/Private/GeomTools.cpp, строка 1633 · function

```
bool FGeomTools2D::IsPointInPolygon(const FVector2D & TestPoint,const TArray<FVector2D> & PolygonPoints)
```

AST · строки 1633–1645

```
1635 Объявляет — const int NumPoints = PolygonPoints.Num();
1636 Объявляет — float AngleSum = 0.0f;
1637 Цикл — for (int PointIndex = 0; PointIndex < NumPoints; ++PointIndex)
1639   Объявляет — const FVector2D& VecAB = PolygonPoints[PointIndex] - TestPoint;
1640   Объявляет — const FVector2D& VecAC = PolygonPoints[(PointIndex + 1) % NumPoints] - TestPoint;
1641   Объявляет — const float Angle = FMath::Sign(FVector2D::CrossProduct(VecAB, VecAC)) * FMath::Acos(FMath::Clamp(FVector2D::DotProduct(VecAB, VecAC) / (VecAB.Size() * VecAC.Size()), -1.0f, 1.0f));
1642   Обновляет AngleSum операцией += с Angle
1644 Возвращает (FMath::Abs(AngleSum) > 0.001f)
```

<a id="sym-1328685"></a>

## FGeometryCacheVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 27 · prototype

```
FGeometryCacheVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT(FGeometryCacheVertexFactoryShaderParameters,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1328686"></a>

## FGeometryCacheVertexFactoryShaderParameters::Bind

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 34 · function

```
void FGeometryCacheVertexFactoryShaderParameters::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 34–41

```
36 Вызывает MeshOrigin.Bind(ParameterMap, TEXT("MeshOrigin"))
37 Вызывает MeshExtension.Bind(ParameterMap, TEXT("MeshExtension"))
38 Вызывает MotionBlurDataOrigin.Bind(ParameterMap, TEXT("MotionBlurDataOrigin"))
39 Вызывает MotionBlurDataExtension.Bind(ParameterMap, TEXT("MotionBlurDataExtension"))
40 Вызывает MotionBlurPositionScale.Bind(ParameterMap, TEXT("MotionBlurPositionScale"))
```

<a id="sym-1328687"></a>

## FGeometryCacheVertexFactoryShaderParameters::GetElementShaderBindings

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 43 · function

```
void FGeometryCacheVertexFactoryShaderParameters::GetElementShaderBindings(const class FSceneInterface * Scene,const FSceneView * View,const class FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * GenericVertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 43–75

```
55 Вызывает check(GenericVertexFactory->GetType() == &FGeometryCacheVertexVertexFactory::StaticType)
56 Объявляет — const FGeometryCacheVertexVertexFactory* GCVertexFactory = static_cast<const FGeometryCacheVertexVertexFactory*>(GenericVertexFactory);
58 Объявляет — FGeometryCacheVertexFactoryUserData* BatchData = (FGeometryCacheVertexFactoryUserData*)BatchElement.VertexFactoryUserData;
61 Вызывает checkf(BatchData->PositionBuffer->IsInitialized(), TEXT("Batch position Vertex buffer was not initialized! Name %s"), *BatchData->PositionBuffer->GetFriendlyName())
62 Вызывает checkf(BatchData->MotionBlurDataBuffer->IsInitialized(), TEXT("Batch motion blur data buffer was not initialized! Name %s"), *BatchData->MotionBlurDataBuffer->GetFriendlyName())
64 Вызывает VertexStreams.Add(FVertexInputStream(GCVertexFactory->PositionStreamIndex, 0, BatchData->PositionBuffer->VertexBufferRHI))
65 Вызывает VertexStreams.Add(FVertexInputStream(GCVertexFactory->MotionBlurDataStreamIndex, 0, BatchData->MotionBlurDataBuffer->VertexBufferRHI))
67 Вызывает ShaderBindings.Add(MeshOrigin, BatchData->MeshOrigin)
68 Вызывает ShaderBindings.Add(MeshExtension, BatchData->MeshExtension)
69 Вызывает ShaderBindings.Add(MotionBlurDataOrigin, BatchData->MotionBlurDataOrigin)
70 Вызывает ShaderBindings.Add(MotionBlurDataExtension, BatchData->MotionBlurDataExtension)
71 Вызывает ShaderBindings.Add(MotionBlurPositionScale, BatchData->MotionBlurPositionScale)
73 Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FGeometryCacheVertexFactoryUniformBufferParameters>(), BatchData->UniformBuffer)
74 Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FGeometryCacheManualVertexFetchUniformBufferParameters>(), BatchData->ManualVertexFetchUniformBuffer)
```

<a id="sym-1328688"></a>

## FGeometryCacheVertexFactoryShaderParameters::LAYOUT_FIELD

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 78 · prototype

```
FGeometryCacheVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,MeshOrigin)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1328689"></a>

## FGeometryCacheVertexFactoryShaderParameters::LAYOUT_FIELD

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 79 · prototype

```
FGeometryCacheVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,MeshExtension)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1328690"></a>

## FGeometryCacheVertexFactoryShaderParameters::LAYOUT_FIELD

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 80 · prototype

```
FGeometryCacheVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,MotionBlurDataOrigin)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1328691"></a>

## FGeometryCacheVertexFactoryShaderParameters::LAYOUT_FIELD

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 81 · prototype

```
FGeometryCacheVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,MotionBlurDataExtension)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1328692"></a>

## FGeometryCacheVertexFactoryShaderParameters::LAYOUT_FIELD

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 82 · prototype

```
FGeometryCacheVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,MotionBlurPositionScale)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1328693"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 85 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FGeometryCacheVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1328694"></a>

## FGeometryCacheVertexVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 90 · function

```
void FGeometryCacheVertexVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 90–98

```
92 Вызывает Super::ModifyCompilationEnvironment(Parameters, OutEnvironment)
94 Объявляет — const bool bUseGPUScene = UseGPUScene(Parameters.Platform) && GetMaxSupportedFeatureLevel(Parameters.Platform) > ERHIFeatureLevel::ES3_1;
95 Объявляет — const bool bSupportsPrimitiveIdStream = Parameters.VertexFactoryType->SupportsPrimitiveIdStream();
97 Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), bSupportsPrimitiveIdStream && bUseGPUScene)
```

<a id="sym-1328695"></a>

## FGeometryCacheVertexVertexFactory::SetData

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 100 · function

```
void FGeometryCacheVertexVertexFactory::SetData(const FDataType & InData)
```

AST · строки 100–103

```
102 Вызывает SetData(FRHICommandListImmediate::Get(), InData)
```

<a id="sym-1328696"></a>

## FGeometryCacheVertexVertexFactory::SetData

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 105 · function

```
void FGeometryCacheVertexVertexFactory::SetData(FRHICommandListBase & RHICmdList,const FDataType & InData)
```

AST · строки 105–114

```
109 Вызывает check((InData.ColorComponent.Type == VET_None) || (InData.ColorComponent.Type == VET_Color))
111 Записывает в Data значение InData
113 Вызывает UpdateRHI(RHICmdList)
```

<a id="sym-1328697"></a>

## FDefaultGeometryCacheVertexBuffer::InitRHI

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 121 · function

```
void FDefaultGeometryCacheVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 121–139

```
123 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<FVector4f>(TEXT("DefaultGeometryCacheVertexBuffer"), 2) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask) .SetInitActionInitializer();
129 Объявляет — TRHIBufferInitializer<FVector4f> Initializer = RHICmdList.CreateBufferInitializer(CreateDesc);
130 Записывает в Initializer[0] значение FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
131 Записывает в Initializer[1] значение FVector4f(1.0f, 1.0f, 1.0f, 1.0f)
133 Записывает в VertexBufferRHI значение Initializer.Finalize()
134 Записывает в SRV значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_FLOAT))
```

<a id="sym-1328698"></a>

## FDefaultGeometryCacheVertexBuffer::ReleaseRHI

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 141 · function

```
void FDefaultGeometryCacheVertexBuffer::ReleaseRHI()
```

AST · строки 141–145

```
143 Вызывает SRV.SafeRelease()
144 Вызывает FVertexBuffer::ReleaseRHI()
```

<a id="sym-1328699"></a>

## FDummyTangentBuffer::InitRHI

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 154 · function

```
void FDummyTangentBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 154–172

```
156 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<FVector4f>(TEXT("DummyTangentBuffer"), 2) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask) .SetInitActionInitializer();
162 Объявляет — TRHIBufferInitializer<FVector4f> Initializer = RHICmdList.CreateBufferInitializer(CreateDesc);
163 Записывает в Initializer[0] значение FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
164 Записывает в Initializer[1] значение FVector4f(1.0f, 1.0f, 1.0f, 1.0f)
166 Записывает в VertexBufferRHI значение Initializer.Finalize()
167 Записывает в SRV значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R8G8B8A8_SNORM))
```

<a id="sym-1328700"></a>

## FDummyTangentBuffer::ReleaseRHI

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 174 · function

```
void FDummyTangentBuffer::ReleaseRHI()
```

AST · строки 174–178

```
176 Вызывает SRV.SafeRelease()
177 Вызывает FVertexBuffer::ReleaseRHI()
```

<a id="sym-1328701"></a>

## FGeometryCacheVertexVertexFactory::GetVertexElements

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 182 · function

```
void FGeometryCacheVertexVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,EVertexInputStreamType InputStreamType,FDataType & StreamComponentData,FVertexDeclarationElementList & OutElements,FVertexStreamList & InOutStreams,int32 & OutPositionStreamIndex,int32 & OutMotionBlurDataStreamIndex)
```

AST · строки 182–236

```
191 Вызывает check(InputStreamType == EVertexInputStreamType::Default)
193 Если (StreamComponentData.PositionComponent.VertexBuffer != NULL || StreamComponentData.bIsDummyData)
195   Вызывает OutElements.Add(AccessStreamComponent(StreamComponentData.PositionComponent, 0, InOutStreams))
196   Записывает в OutPositionStreamIndex значение OutElements.Last().StreamIndex
200 Объявляет — uint8 TangentBasisAttributes[2] = { 1, 2 };
201 Цикл — for (int32 AxisIndex = 0; AxisIndex < 2; AxisIndex++)
203   Если (StreamComponentData.TangentBasisComponents[AxisIndex].VertexBuffer != NULL || StreamComponentData.bIsDummyData)
205     Вызывает OutElements.Add(AccessStreamComponent(StreamComponentData.TangentBasisComponents[AxisIndex], TangentBasisAttributes[AxisIndex], InOutStreams))
209 Если (StreamComponentData.ColorComponent.VertexBuffer)
211   Вызывает OutElements.Add(AccessStreamComponent(StreamComponentData.ColorComponent, 3, InOutStreams))
213 Иначе
217   Объявляет — FVertexStreamComponent NullColorComponent(&GNullColorVertexBuffer, 0, 0, VET_Color);
218   Вызывает OutElements.Add(AccessStreamComponent(NullColorComponent, 3, InOutStreams))
221 Если (StreamComponentData.MotionBlurDataComponent.VertexBuffer || StreamComponentData.bIsDummyData)
223   Вызывает OutElements.Add(AccessStreamComponent(StreamComponentData.MotionBlurDataComponent, 4, InOutStreams))
225 Иначе
225   Если (StreamComponentData.PositionComponent.VertexBuffer != NULL)
227     Вызывает OutElements.Add(AccessStreamComponent(StreamComponentData.PositionComponent, 4, InOutStreams))
229 Записывает в OutMotionBlurDataStreamIndex значение OutElements.Last().StreamIndex
231 Если (StreamComponentData.TextureCoordinates.Num())
233   Объявляет — const int32 BaseTexCoordAttribute = 5;
234   Вызывает AddStaticMeshTextureCoordinateElements(BaseTexCoordAttribute, StreamComponentData.TextureCoordinates, OutElements, InOutStreams)
```

<a id="sym-1328702"></a>

## FGeometryCacheVertexVertexFactory::GetPSOPrecacheVertexFetchElements

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 238 · function

```
void FGeometryCacheVertexVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & OutElements)
```

AST · строки 238–282

```
240 Вызывает OutElements.Add(FVertexElement(0, 0, VET_Float3, 0, sizeof(float)*3u, false))
242 Если (VertexInputStreamType == EVertexInputStreamType::PositionAndNormalOnly)
245   Вызывает OutElements.Add(FVertexElement(1, 0, VET_PackedNormal, 1, sizeof(FPackedNormal) * 2u, false))
248 Выбор ветви — switch (VertexInputStreamType)
250   Ветка EVertexInputStreamType::Default
253     Объявляет — uint8 TangentBasisAttributes[2] = { 1, 2 };
254     Цикл — for (int32 AxisIndex = 0; AxisIndex < 2; AxisIndex++)
256       Вызывает OutElements.Add(FVertexElement(TangentBasisAttributes[AxisIndex], 0, VET_PackedNormal, TangentBasisAttributes[AxisIndex], sizeof(FPackedNormal), false))
258     Вызывает OutElements.Add(FVertexElement(3, 0, VET_Color, 3, sizeof(FColor), false))
259     Вызывает OutElements.Add(FVertexElement(4, 0, VET_Float3, 4, sizeof(FVector3f), false))
260     Цикл — for (int32 CoordinateIndex = 0; CoordinateIndex < MAX_STATIC_TEXCOORDS / 2; CoordinateIndex++)
262       Вызывает OutElements.Add(FVertexElement(5 + CoordinateIndex, 0, VET_Half4, 5 + CoordinateIndex, sizeof(FVector2f), false))
265     Вызывает OutElements.Add(FVertexElement(9, 0, VET_UInt, 13, sizeof(uint32), true))
267     Выходит из ближайшего цикла или switch — break;
269   Ветка EVertexInputStreamType::PositionOnly
271     Вызывает OutElements.Add(FVertexElement(1, 0, VET_UInt, 1, sizeof(uint32), true))
272     Выходит из ближайшего цикла или switch — break;
274   Ветка EVertexInputStreamType::PositionAndNormalOnly
276     Вызывает OutElements.Add(FVertexElement(2, 0, VET_UInt, 2, sizeof(uint32), true))
277     Выходит из ближайшего цикла или switch — break;
279   Ветка default
280     Вызывает checkNoEntry()
```

<a id="sym-1328703"></a>

## FGeometryCacheVertexVertexFactory::GetVertexElements

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 284 · function

```
void FGeometryCacheVertexVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,EVertexInputStreamType InputStreamType,FDataType & StreamComponentData,FVertexDeclarationElementList & OutElements)
```

AST · строки 284–296

```
286 Объявляет — FVertexStreamList VertexStreams;
287 Объявляет — int32 PositionStreamIndex = -1;
288 Объявляет — int32 MotionBlurDataStreamIndex = -1;
289 Вызывает GetVertexElements(FeatureLevel, InputStreamType, StreamComponentData, OutElements, VertexStreams, PositionStreamIndex, MotionBlurDataStreamIndex)
291 Если (UseGPUScene(GMaxRHIShaderPlatform) && !PlatformGPUSceneUsesUniformBufferView(GMaxRHIShaderPlatform))
294   Вызывает OutElements.Add(FVertexElement(VertexStreams.Num(), 0, VET_UInt, 13, sizeof(uint32), true))
```

<a id="sym-1328704"></a>

## FGeometryCacheVertexVertexFactory::InitRHI

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 298 · function

```
void FGeometryCacheVertexVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 298–338

```
301 Вызывает check(Data.PositionComponent.VertexBuffer != Data.TangentBasisComponents[0].VertexBuffer)
303 Вызывает check(Data.MotionBlurDataComponent.VertexBuffer != Data.TangentBasisComponents[0].VertexBuffer)
304 Вызывает check(Data.MotionBlurDataComponent.VertexBuffer != Data.PositionComponent.VertexBuffer)
308 Если (Data.PositionComponent.VertexBuffer != Data.TangentBasisComponents[0].VertexBuffer)
311   Объявляет — FVertexDeclarationElementList PositionOnlyStreamElements;
312   Вызывает PositionOnlyStreamElements.Add(AccessStreamComponent(Data.PositionComponent, 0, EVertexInputStreamType::PositionOnly))
313   Вызывает AddPrimitiveIdStreamElement(EVertexInputStreamType::PositionOnly, PositionOnlyStreamElements, 1, 1)
314   Вызывает InitDeclaration(PositionOnlyStreamElements, EVertexInputStreamType::PositionOnly)
318   Объявляет — FVertexDeclarationElementList PositionAndNormalOnlyStreamElements;
319   Вызывает PositionAndNormalOnlyStreamElements.Add(AccessStreamComponent(Data.PositionComponent, 0, EVertexInputStreamType::PositionAndNormalOnly))
320   Вызывает PositionAndNormalOnlyStreamElements.Add(AccessStreamComponent(Data.TangentBasisComponents[1], 1, EVertexInputStreamType::PositionAndNormalOnly))
321   Вызывает AddPrimitiveIdStreamElement(EVertexInputStreamType::PositionAndNormalOnly, PositionAndNormalOnlyStreamElements, 2, 2)
322   Вызывает InitDeclaration(PositionAndNormalOnlyStreamElements, EVertexInputStreamType::PositionAndNormalOnly)
326 Объявляет — FVertexDeclarationElementList Elements;
327 Вызывает GetVertexElements(GetFeatureLevel(), EVertexInputStreamType::Default, Data, Elements, Streams, PositionStreamIndex, MotionBlurDataStreamIndex)
328 Вызывает AddPrimitiveIdStreamElement(EVertexInputStreamType::Default, Elements, 13, 13)
330 Вызывает check(Streams.Num() > 0)
331 Вызывает check(PositionStreamIndex >= 0)
332 Вызывает check(MotionBlurDataStreamIndex >= 0)
333 Вызывает check(MotionBlurDataStreamIndex != PositionStreamIndex)
335 Вызывает InitDeclaration(Elements)
337 Вызывает check(IsValidRef(GetDeclaration()))
```

<a id="sym-1328705"></a>

## FGeometryCacheVertexVertexFactory::CreateManualVertexFetchUniformBuffer

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 340 · function

```
void FGeometryCacheVertexVertexFactory::CreateManualVertexFetchUniformBuffer(const FVertexBuffer * PositionBuffer,const FVertexBuffer * MotionBlurBuffer,FGeometryCacheVertexFactoryUserData & OutUserData) const
```

AST · строки 340–346

```
345 Вызывает CreateManualVertexFetchUniformBuffer(FRHICommandListImmediate::Get(), PositionBuffer, MotionBlurBuffer, OutUserData)
```

<a id="sym-1328706"></a>

## FGeometryCacheVertexVertexFactory::CreateManualVertexFetchUniformBuffer

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 348 · function

```
void FGeometryCacheVertexVertexFactory::CreateManualVertexFetchUniformBuffer(FRHICommandListBase & RHICmdList,const FVertexBuffer * PoistionBuffer,const FVertexBuffer * MotionBlurBuffer,FGeometryCacheVertexFactoryUserData & OutUserData) const
```

AST · строки 348–449

```
354 Объявляет — FGeometryCacheManualVertexFetchUniformBufferParameters ManualVertexFetchParameters;
356 Если (PoistionBuffer != NULL)
358   Записывает в OutUserData.PositionSRV значение RHICmdList.CreateShaderResourceView( PoistionBuffer->VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_FLOAT))
364   Записывает в ManualVertexFetchParameters.Position значение OutUserData.PositionSRV
366 Иначе
368   Записывает в ManualVertexFetchParameters.Position значение GDefaultGeometryCacheVertexBuffer.SRV
371 Если (Data.TangentBasisComponents[0].VertexBuffer != NULL)
373   Записывает в OutUserData.TangentXSRV значение RHICmdList.CreateShaderResourceView( Data.TangentBasisComponents[0].VertexBuffer->VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R8G8B8A8_SNORM))
378   Записывает в ManualVertexFetchParameters.TangentX значение OutUserData.TangentXSRV
380 Иначе
382   Записывает в ManualVertexFetchParameters.TangentX значение GDummyTangentBuffer.SRV
385 Если (Data.TangentBasisComponents[1].VertexBuffer != NULL)
387   Записывает в OutUserData.TangentZSRV значение RHICmdList.CreateShaderResourceView( Data.TangentBasisComponents[1].VertexBuffer->VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R8G8B8A8_SNORM))
392   Записывает в ManualVertexFetchParameters.TangentZ значение OutUserData.TangentZSRV
394 Иначе
396   Записывает в ManualVertexFetchParameters.TangentZ значение GDummyTangentBuffer.SRV
399 Если (Data.ColorComponent.VertexBuffer)
401   Записывает в OutUserData.ColorSRV значение RHICmdList.CreateShaderResourceView( Data.ColorComponent.VertexBuffer->VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_B8G8R8A8))
406   Записывает в ManualVertexFetchParameters.Color значение OutUserData.ColorSRV
408 Иначе
410   Записывает в OutUserData.ColorSRV значение GNullColorVertexBuffer.VertexBufferSRV
411   Записывает в ManualVertexFetchParameters.Color значение OutUserData.ColorSRV
414 Если (MotionBlurBuffer)
416   Записывает в OutUserData.MotionBlurDataSRV значение RHICmdList.CreateShaderResourceView( MotionBlurBuffer->VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_FLOAT))
421   Записывает в ManualVertexFetchParameters.MotionBlurData значение OutUserData.MotionBlurDataSRV
423 Иначе
423   Если (PoistionBuffer != NULL)
425     Записывает в ManualVertexFetchParameters.MotionBlurData значение OutUserData.PositionSRV
427   Иначе
429     Записывает в ManualVertexFetchParameters.MotionBlurData значение GDefaultGeometryCacheVertexBuffer.SRV
432 Если (Data.TextureCoordinates.Num())
434   Вызывает checkf(Data.TextureCoordinates.Num() <= 1, TEXT("We're assuming FGeometryCacheSceneProxy uses only one TextureCoordinates vertex buffer"))
435   Записывает в OutUserData.TexCoordsSRV значение RHICmdList.CreateShaderResourceView( Data.TextureCoordinates[0].VertexBuffer->VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_FLOAT))
441   Записывает в ManualVertexFetchParameters.TexCoords значение OutUserData.TexCoordsSRV
443 Иначе
445   Записывает в ManualVertexFetchParameters.TexCoords значение GDefaultGeometryCacheVertexBuffer.SRV
448 Записывает в OutUserData.ManualVertexFetchUniformBuffer значение FGeometryCacheManualVertexFetchUniformBufferParametersRef::CreateUniformBufferImmediate(ManualVertexFetchParameters, UniformBuffer_SingleFrame)
```

<a id="sym-1328707"></a>

## FGeometryCacheVertexVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 451 · function

```
bool FGeometryCacheVertexVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

AST · строки 451–457

```
456 Возвращает Parameters.MaterialParameters.bIsUsedWithGeometryCache || Parameters.MaterialParameters.bIsSpecialEngineMaterial
```

<a id="sym-1328708"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 459 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FGeometryCacheVertexVertexFactory,SF_Vertex,FGeometryCacheVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-1328709"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Source/Runtime/Engine/Private/GeometryCacheVertexFactory.cpp, строка 461 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FGeometryCacheVertexVertexFactory,SF_RayHitGroup,FGeometryCacheVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-1328710"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/GeometryCollectionRendering.cpp, строка 15 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FGeometryCollectionVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1328711"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Source/Runtime/Engine/Private/GeometryCollectionRendering.cpp, строка 20 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FGeometryCollectionVertexFactory,SF_Vertex,FGeometryCollectionVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-1328712"></a>

## FGeometryCollectionVertexFactory::UseShaderBoneTransform

Source/Runtime/Engine/Private/GeometryCollectionRendering.cpp, строка 35 · function

```
bool FGeometryCollectionVertexFactory::UseShaderBoneTransform(EShaderPlatform ShaderPlatform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsTypedBufferSRVs с аргументами ShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsTypedBufferSRVs(ShaderPlatform)
```

<a id="sym-1328713"></a>

## FGeometryCollectionVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Private/GeometryCollectionRendering.cpp, строка 40 · function

```
bool FGeometryCollectionVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

AST · строки 40–54

```
42 Если (!Parameters.MaterialParameters.bIsUsedWithGeometryCollections && !Parameters.MaterialParameters.bIsSpecialEngineMaterial)
44   Возвращает false
48 Если (Parameters.MaterialParameters.MaterialDomain == MD_UI)
50   Возвращает !!WITH_EDITOR
53 Возвращает true
```

<a id="sym-1328714"></a>

## FGeometryCollectionVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/GeometryCollectionRendering.cpp, строка 60 · function

```
void FGeometryCollectionVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 60–82

```
62 Объявляет — const FStaticFeatureLevel MaxSupportedFeatureLevel = GetMaxSupportedFeatureLevel(Parameters.Platform);
64 Объявляет — const bool bUseGPUScene = UseGPUScene(Parameters.Platform);
65 Объявляет — const bool bSupportsPrimitiveIdStream = Parameters.VertexFactoryType->SupportsPrimitiveIdStream();
67 Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), bSupportsPrimitiveIdStream && bUseGPUScene)
69 Если (RHISupportsManualVertexFetch(Parameters.Platform))
71   Вызывает OutEnvironment.SetDefineIfUnset(TEXT("MANUAL_VERTEX_FETCH"), TEXT("1"))
73 Иначе
73   Если (UseShaderBoneTransform(Parameters.Platform))
75     Вызывает OutEnvironment.SetDefineIfUnset(TEXT("USE_SHADER_BONE_TRANSFORM"), TEXT("1"))
79 Вызывает OutEnvironment.SetDefine(TEXT("USE_PER_VERTEX_HITPROXY_ID"), 1)
81 Вызывает OutEnvironment.SetDefine(TEXT("RAY_TRACING_DYNAMIC_MESH_IN_LOCAL_SPACE"), TEXT("1"))
```

<a id="sym-1328715"></a>

## FGeometryCollectionVertexFactory::ValidateCompiledResult

Source/Runtime/Engine/Private/GeometryCollectionRendering.cpp, строка 84 · function

```
void FGeometryCollectionVertexFactory::ValidateCompiledResult(const FVertexFactoryType * Type,EShaderPlatform Platform,const FShaderParameterMap & ParameterMap,TArray<FString> & OutErrors)
```

AST · строки 84–92

```
86 Если (Type->SupportsPrimitiveIdStream() && UseGPUScene(Platform) && ParameterMap.ContainsParameterAllocation(FPrimitiveUniformShaderParameters::FTypeInfo::GetStructMetadata()->GetShaderVariableName()))
90   Вызывает OutErrors.AddUnique(*FString::Printf(TEXT("Shader attempted to bind the Primitive uniform buffer even though Vertex Factory %s computes a PrimitiveId per-instance.  This will break auto-instancing.  Shaders should use GetPrimitiveData(Parameters).Member instead of Primitive.Member."), Type->GetName()))
```

<a id="sym-1328716"></a>

## FGeometryCollectionVertexFactory::GetPSOPrecacheVertexFetchElements

Source/Runtime/Engine/Private/GeometryCollectionRendering.cpp, строка 94 · function

```
void FGeometryCollectionVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

AST · строки 94–141

```
96 Объявляет — uint8 StreamIndex = 0;
97 Вызывает Elements.Add(FVertexElement(StreamIndex++, 0, VET_Float3, 0, 0, false))
99 Если (VertexInputStreamType == EVertexInputStreamType::PositionAndNormalOnly)
102   Вызывает Elements.Add(FVertexElement(StreamIndex++, 4, VET_PackedNormal, 2, 0, false))
106 Если (UseGPUScene(GMaxRHIShaderPlatform) && !PlatformGPUSceneUsesUniformBufferView(GMaxRHIShaderPlatform))
109   Если (VertexInputStreamType == EVertexInputStreamType::Default)
111     Вызывает Elements.Add(FVertexElement(StreamIndex++, 0, VET_UInt, 13, 0, true))
113   Иначе
115     Вызывает Elements.Add(FVertexElement(StreamIndex++, 0, VET_UInt, 1, 0, true))
119 Если (VertexInputStreamType == EVertexInputStreamType::Default && !RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
122   Вызывает Elements.Add(FVertexElement(StreamIndex, 0, VET_PackedNormal, 1, 0, false))
123   Вызывает Elements.Add(FVertexElement(StreamIndex++, 4, VET_PackedNormal, 2, 0, false))
126   Вызывает Elements.Add(FVertexElement(StreamIndex++, 0, VET_Color, 3, 0, false))
129   Объявляет — int8 UVStreamIndex = StreamIndex;
130   Вызывает Elements.Add(FVertexElement(StreamIndex, 0, VET_Half4, 4, 0, false))
131   Вызывает Elements.Add(FVertexElement(StreamIndex, 8, VET_Half4, 5, 0, false))
132   Вызывает Elements.Add(FVertexElement(StreamIndex, 16, VET_Half4, 6, 0, false))
133   Вызывает Elements.Add(FVertexElement(StreamIndex++, 24, VET_Half4, 7, 0, false))
136   Если (IsStaticLightingAllowed())
138     Вызывает Elements.Add(FVertexElement(UVStreamIndex, 0, VET_Half2, 15, 0, false))
```

<a id="sym-1328717"></a>

## FGeometryCollectionVertexFactory::InitRHI

Source/Runtime/Engine/Private/GeometryCollectionRendering.cpp, строка 143 · function

```
void FGeometryCollectionVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 143–291

```
145 Вызывает SCOPED_LOADTIMER(FGeometryCollectionVertexFactory_InitRHI)
148 Вызывает check(HasValidFeatureLevel())
152 Объявляет — const bool bCanUseGPUScene = UseGPUScene(GShaderPlatformForFeatureLevel[GetFeatureLevel()]);
153 Объявляет — const bool bUseManualVertexFetch = SupportsManualVertexFetch(GetFeatureLevel());
157 Если (Data.PositionComponent.VertexBuffer != Data.TangentBasisComponents[0].VertexBuffer)
159   Объявляет — auto AddDeclaration = [this](EVertexInputStreamType InputStreamType, bool bAddNormal) { FVertexDeclarationElementList StreamElements; StreamElements.Add(AccessStreamComponent(Data.PositionComponent, 0, InputStreamType)); bAddNormal = bAddNormal && Data.TangentBasisComponents[1].VertexBuffer != NULL; if (bAddNormal) { StreamElements.Add(AccessStreamComponent(Data.TangentBasisComponents[1], 2, InputStreamType)); } AddPrimitiveIdStreamElement(InputStreamType, StreamElements, 1, 1); InitDeclaration(StreamElements, InputStreamType); };
175   Вызывает AddDeclaration(EVertexInputStreamType::PositionOnly, false)
176   Вызывает AddDeclaration(EVertexInputStreamType::PositionAndNormalOnly, true)
179 Объявляет — FVertexDeclarationElementList Elements;
180 Если (Data.PositionComponent.VertexBuffer != nullptr)
182   Вызывает Elements.Add(AccessStreamComponent(Data.PositionComponent, 0))
185 Вызывает AddPrimitiveIdStreamElement(EVertexInputStreamType::Default, Elements, 13, 13)
188 Объявляет — uint8 TangentBasisAttributes[2] = { 1, 2 };
189 Цикл — for (int32 AxisIndex = 0; AxisIndex < 2; AxisIndex++)
191   Если (Data.TangentBasisComponents[AxisIndex].VertexBuffer != nullptr)
193     Вызывает Elements.Add(AccessStreamComponent(Data.TangentBasisComponents[AxisIndex], TangentBasisAttributes[AxisIndex]))
197 Если (Data.ColorComponentsSRV == nullptr)
199   Записывает в Data.ColorComponentsSRV значение GNullColorVertexBuffer.VertexBufferSRV
200   Записывает в Data.ColorIndexMask значение 0
203 Записывает в ColorStreamIndex значение INDEX_NONE
204 Если (Data.ColorComponent.VertexBuffer)
206   Вызывает Elements.Add(AccessStreamComponent(Data.ColorComponent, 3))
207   Записывает в ColorStreamIndex значение Elements.Last().StreamIndex
209 Иначе
213   Объявляет — FVertexStreamComponent NullColorComponent(&GNullColorVertexBuffer, 0, 0, VET_Color, EVertexStreamUsage::ManualFetch);
214   Вызывает Elements.Add(AccessStreamComponent(NullColorComponent, 3))
215   Записывает в ColorStreamIndex значение Elements.Last().StreamIndex
218 Если (Data.TextureCoordinates.Num())
220   Объявляет — const int32 BaseTexCoordAttribute = 4;
221   Вызывает AddStaticMeshTextureCoordinateElements(BaseTexCoordAttribute, Data.TextureCoordinates, Elements, Streams)
224 Если (IsStaticLightingAllowed())
226   Если (Data.LightMapCoordinateComponent.VertexBuffer)
228     Вызывает Elements.Add(AccessStreamComponent(Data.LightMapCoordinateComponent, 15))
230   Иначе
230     Если (Data.TextureCoordinates.Num())
232       Вызывает Elements.Add(AccessStreamComponent(Data.TextureCoordinates[0], 15))
236 Вызывает check(Streams.Num() > 0)
238 Вызывает InitDeclaration(Elements)
239 Вызывает check(IsValidRef(GetDeclaration()))
241 Объявляет — const int32 DefaultBaseVertexIndex = 0;
242 Объявляет — const int32 DefaultPreSkinBaseVertexIndex = 0;
244 Если (bCanUseGPUScene)
246   Вызывает SCOPED_LOADTIMER(FGeometryCollectionVertexFactory_InitRHI_CreateLocalVFUniformBuffer)
248   Объявляет — FGeometryCollectionVertexFactoryUniformShaderParameters UniformParameters;
250   Записывает в UniformParameters.LODLightmapDataIndex значение Data.LODLightmapDataIndex
251   Объявляет — int32 ColorIndexMask = 0;
253   Если (bUseManualVertexFetch)
255     Записывает в UniformParameters.VertexFetch_PositionBuffer значение GetPositionsSRV()
256     Записывает в UniformParameters.VertexFetch_PackedTangentsBuffer значение GetTangentsSRV()
257     Записывает в UniformParameters.VertexFetch_TexCoordBuffer значение GetTextureCoordinatesSRV()
259     Записывает в UniformParameters.VertexFetch_ColorComponentsBuffer значение GetColorComponentsSRV()
260     Записывает в ColorIndexMask значение (int32)GetColorIndexMask()
262   Иначе
264     Записывает в UniformParameters.VertexFetch_PositionBuffer значение GNullColorVertexBuffer.VertexBufferSRV
265     Записывает в UniformParameters.VertexFetch_PackedTangentsBuffer значение GNullColorVertexBuffer.VertexBufferSRV
266     Записывает в UniformParameters.VertexFetch_TexCoordBuffer значение GNullColorVertexBuffer.VertexBufferSRV
269   Если (!UniformParameters.VertexFetch_ColorComponentsBuffer)
271     Записывает в UniformParameters.VertexFetch_ColorComponentsBuffer значение GNullColorVertexBuffer.VertexBufferSRV
274   Объявляет — const int32 NumTexCoords = GetNumTexcoords();
275   Объявляет — const int32 LightMapCoordinateIndex = GetLightMapCoordinateIndex();
277   Записывает в UniformParameters.VertexFetch_Parameters значение { ColorIndexMask, NumTexCoords, LightMapCoordinateIndex, 0 }
279   Записывает в UniformBuffer значение TUniformBufferRef<FGeometryCollectionVertexFactoryUniformShaderParameters>::CreateUniformBufferImmediate(UniformParameters, UniformBuffer_MultiFrame)
281   Объявляет — FGCBoneLooseParameters LooseParameters;
283   Записывает в LooseParameters.VertexFetch_BoneTransformBuffer значение GetBoneTransformSRV()
284   Записывает в LooseParameters.VertexFetch_BonePrevTransformBuffer значение GetBonePrevTransformSRV()
285   Записывает в LooseParameters.VertexFetch_BoneMapBuffer значение GetBoneMapSRV()
287   Записывает в LooseParameterUniformBuffer значение FGCBoneLooseParametersRef::CreateUniformBufferImmediate(LooseParameters, UniformBuffer_MultiFrame)
290 Вызывает check(IsValidRef(GetDeclaration()))
```

<a id="sym-1328718"></a>

## FGeometryCollectionVertexFactory::InitRHI::__anon7df6d72e0102

Source/Runtime/Engine/Private/GeometryCollectionRendering.cpp, строка 160 · function

```
FGeometryCollectionVertexFactory::InitRHI::__anon7df6d72e0102(EVertexInputStreamType InputStreamType, bool bAddNormal)
```

Лямбда AST · строки 160–173

```
159 Захват лямбды — [this]
161 Объявляет — FVertexDeclarationElementList StreamElements;
162 Вызывает StreamElements.Add(AccessStreamComponent(Data.PositionComponent, 0, InputStreamType))
164 Записывает в bAddNormal значение bAddNormal && Data.TangentBasisComponents[1].VertexBuffer != NULL
165 Если (bAddNormal)
167   Вызывает StreamElements.Add(AccessStreamComponent(Data.TangentBasisComponents[1], 2, InputStreamType))
170 Вызывает AddPrimitiveIdStreamElement(InputStreamType, StreamElements, 1, 1)
172 Вызывает InitDeclaration(StreamElements, InputStreamType)
```

<a id="sym-1328719"></a>

## FGeometryCollectionVertexFactory::ReleaseRHI

Source/Runtime/Engine/Private/GeometryCollectionRendering.cpp, строка 293 · function

```
void FGeometryCollectionVertexFactory::ReleaseRHI()
```

AST · строки 293–298

```
295 Вызывает UniformBuffer.SafeRelease()
296 Вызывает LooseParameterUniformBuffer.SafeRelease()
297 Вызывает FVertexFactory::ReleaseRHI()
```

<a id="sym-1328720"></a>

## FGeometryCollectionVertexFactoryShaderParameters::GetElementShaderBindings

Source/Runtime/Engine/Private/GeometryCollectionRendering.cpp, строка 300 · function

```
void FGeometryCollectionVertexFactoryShaderParameters::GetElementShaderBindings(const FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 300–331

```
311 Вызывает check(VertexFactory->GetType() == &FGeometryCollectionVertexFactory::StaticType)
312 Объявляет — const auto* TypedVertexFactory = static_cast<const FGeometryCollectionVertexFactory*>(VertexFactory);
314 Объявляет — const bool bUseShaderBoneTransform = TypedVertexFactory->SupportsManualVertexFetch(FeatureLevel) || TypedVertexFactory->UseShaderBoneTransform(Scene->GetShaderPlatform());
316 Объявляет — FRHIUniformBuffer* VertexFactoryUniformBuffer = TypedVertexFactory->GetUniformBuffer();
318 Если (bUseShaderBoneTransform || UseGPUScene(GShaderPlatformForFeatureLevel[FeatureLevel]))
320   Вызывает check(VertexFactoryUniformBuffer != nullptr)
321   Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FGeometryCollectionVertexFactoryUniformShaderParameters>(), VertexFactoryUniformBuffer)
325 Если (bUseShaderBoneTransform)
327   Объявляет — FUniformBufferRHIRef LooseParameterBuffer = TypedVertexFactory->GetLooseParameterBuffer();
328   Вызывает check(LooseParameterBuffer != nullptr)
329   Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FGCBoneLooseParameters>(), LooseParameterBuffer)
```

<a id="sym-1328721"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Source/Runtime/Engine/Private/GeometryCollectionRendering.cpp, строка 334 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FGeometryCollectionVertexFactory,SF_RayHitGroup,FGeometryCollectionVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-1328722"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Source/Runtime/Engine/Private/GeometryCollectionRendering.cpp, строка 335 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FGeometryCollectionVertexFactory,SF_Compute,FGeometryCollectionVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-1328723"></a>

## FGestureRecognizer::DetectGestures

Source/Runtime/Engine/Private/GestureRecognizer.cpp, строка 12 · function

```
void FGestureRecognizer::DetectGestures(TArrayView<const UE::FTouchState> TouchStates,UPlayerInput * PlayerInput,float DeltaTime)
```

AST · строки 12–130

```
15 Объявляет — int32 TouchCount = 0;
16 Цикл — for (int32 TouchIndex = 0; TouchIndex < TouchStates.Num(); TouchIndex++)
18   Если (TouchStates[TouchIndex].Pressure != 0)
20     Операция — TouchCount++
25 Если (PreviousTouchCount != 0 || TouchCount != 0)
28   Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(AnchorPoints); Index++)
30     Если (PreviousTouchCount < Index + 1 && TouchCount >= Index + 1)
32       Записывает в AnchorPoints[Index] значение FVector2D(TouchStates[Index].ViewportRelativeLocation)
37   Если (TouchCount >= 2)
39     Объявляет — float* CurrentAlpha = CurrentGestureValues.Find(EKeys::Gesture_Pinch);
42     Объявляет — FVector2D CurrentPinchPoint_Start(TouchStates[0].ViewportRelativeLocation);
43     Объявляет — FVector2D CurrentPinchPoint_End(TouchStates[1].ViewportRelativeLocation);
44     Объявляет — const float PinchThreshold = 10000.0f;
46     Если (CurrentAlpha == nullptr)
49       Если (AnchorDistanceSq == 0 || (LastPinchPoint_Start - CurrentPinchPoint_Start).SizeSquared() > PinchThreshold || (LastPinchPoint_End - CurrentPinchPoint_End).SizeSquared() > PinchThreshold)
54         Вызывает SetAnchorDistanceSquared(CurrentPinchPoint_Start, CurrentPinchPoint_End)
58       Вызывает CurrentGestureValues.Add(EKeys::Gesture_Pinch, 1.0f)
59       Записывает в CurrentAlpha значение CurrentGestureValues.Find(EKeys::Gesture_Pinch)
63     Объявляет — float NewDistanceSq = (CurrentPinchPoint_Start - CurrentPinchPoint_End).SizeSquared();
64     Записывает в *CurrentAlpha значение NewDistanceSq / AnchorDistanceSq
65     Вызывает HandleGesture(PlayerInput, EKeys::Gesture_Pinch, true, false)
67     Записывает в LastPinchPoint_Start значение CurrentPinchPoint_Start
68     Записывает в LastPinchPoint_End значение CurrentPinchPoint_End
71     Объявляет — float NewAngle = FMath::Atan2(CurrentPinchPoint_Start.Y - CurrentPinchPoint_End.Y, CurrentPinchPoint_Start.X - CurrentPinchPoint_End.X);
72     Записывает в NewAngle значение FRotator::ClampAxis(FMath::RadiansToDegrees(NewAngle))
74     Объявляет — float* CurrentAngle = CurrentGestureValues.Find(EKeys::Gesture_Rotate);
75     Если (CurrentAngle == nullptr)
78       Записывает в StartAngle значение NewAngle
81       Вызывает CurrentGestureValues.Add(EKeys::Gesture_Rotate, 0.0f)
82       Вызывает HandleGesture(PlayerInput, EKeys::Gesture_Rotate, true, false)
84     Иначе
86       Записывает в *CurrentAngle значение NewAngle - StartAngle
89       Вызывает HandleGesture(PlayerInput, EKeys::Gesture_Rotate, true, false)
94   Если (PreviousTouchCount >= 2 && TouchCount < 2)
96     Вызывает HandleGesture(PlayerInput, EKeys::Gesture_Pinch, false, true)
97     Вызывает HandleGesture(PlayerInput, EKeys::Gesture_Rotate, false, true)
100   Если (PreviousTouchCount == 0 && TouchCount == 1)
103     Записывает в FlickTime значение 0.0f
105   Иначе
105     Если (PreviousTouchCount == 1 && TouchCount == 1)
108       Объявляет — const FVector2f& Loc0 = TouchStates[0].ViewportRelativeLocation;
109       Записывает в FlickCurrent значение FVector2D(Loc0)
110       Обновляет FlickTime операцией += с DeltaTime
112     Иначе
112       Если (PreviousTouchCount >= 1 && TouchCount == 0)
115         Если (FlickTime < 0.25f && (FlickCurrent - AnchorPoints[0]).SizeSquared() > 10000.f)
118           Объявляет — float Angle = FMath::Atan2(-(FlickCurrent.Y - AnchorPoints[0].Y), FlickCurrent.X - AnchorPoints[0].X);
119           Записывает в Angle значение FRotator::ClampAxis(FMath::RadiansToDegrees(Angle))
122           Вызывает CurrentGestureValues.Add(EKeys::Gesture_Flick, Angle)
123           Вызывает HandleGesture(PlayerInput, EKeys::Gesture_Flick, true, true)
129 Записывает в PreviousTouchCount значение TouchCount
```

<a id="sym-1328724"></a>

## FGestureRecognizer::SetAnchorDistanceSquared

Source/Runtime/Engine/Private/GestureRecognizer.cpp, строка 132 · function

```
void FGestureRecognizer::SetAnchorDistanceSquared(const FVector2D FirstPoint,const FVector2D SecontPoint)
```

AST · строки 132–135

```
134 Записывает в AnchorDistanceSq значение (FirstPoint - SecontPoint).SizeSquared()
```

<a id="sym-1328725"></a>

## FGestureRecognizer::HandleGesture

Source/Runtime/Engine/Private/GestureRecognizer.cpp, строка 137 · function

```
void FGestureRecognizer::HandleGesture(UPlayerInput * PlayerInput,FKey Gesture,bool bStarted,bool bEnded)
```

AST · строки 137–155

```
139 Объявляет — float* Value = CurrentGestureValues.Find(Gesture);
140 Если (Value)
142   Объявляет — const ULocalPlayer* OwningLP = PlayerInput->GetOwningLocalPlayer();
143   Объявляет — const FInputDeviceId DefaultDevice = IPlatformInputDeviceMapper::Get().GetPrimaryInputDeviceForUser(OwningLP ? OwningLP->GetPlatformUserId() : PLATFORMUSERID_NONE);
144   Объявляет — const uint64 CurrentTimestamp = FPlatformTime::Cycles64();
146   Объявляет — const EInputEvent GestureEvent = (bStarted ? IE_Pressed : bEnded ? IE_Released : IE_Repeat);
147   Вызывает PlayerInput->InputGesture(DefaultDevice, Gesture, GestureEvent, *Value, CurrentTimestamp)
150   Если (bEnded)
152     Вызывает CurrentGestureValues.Remove(Gesture)
```

<a id="sym-1328726"></a>

## IsGroomEnabled

Source/Runtime/Engine/Private/GroomVisualizationData.cpp, строка 18 · function

```
bool IsGroomEnabled()
```

AST · строки 18–21

```
20 Возвращает GHairStrandsPluginEnable > 0 && CVarHairStrandsGlobalEnable.GetValueOnAnyThread() > 0
```

<a id="sym-1328727"></a>

## SetGroomEnabled

Source/Runtime/Engine/Private/GroomVisualizationData.cpp, строка 23 · function

```
void SetGroomEnabled(bool In)
```

AST · строки 23–26

```
25 Записывает в GHairStrandsPluginEnable значение In ? 1 : 0
```

<a id="sym-1328728"></a>

## GetGroomViewMode

Source/Runtime/Engine/Private/GroomVisualizationData.cpp, строка 28 · function

```
EGroomViewMode GetGroomViewMode(const FSceneView & View)
```

AST · строки 28–103

```
30 Объявляет — EGroomViewMode Out = EGroomViewMode::None;
31 Если (IsGroomEnabled())
33   Объявляет — static TConsoleVariableData<int32>* CVarGroomViewMode = nullptr;
34   Если (CVarGroomViewMode == nullptr)
36     Если (IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(FGroomVisualizationData::GetVisualizeConsoleCommandName()))
38       Записывает в CVarGroomViewMode значение ConsoleVariable->AsVariableInt()
42   Если (CVarGroomViewMode)
44     Объявляет — const uint32 ViewMode = CVarGroomViewMode->GetValueOnRenderThread();
45     Выбор ветви — switch (ViewMode)
47       Ветка 1
47         Возвращает EGroomViewMode::MacroGroups
48       Ветка 2
48         Возвращает EGroomViewMode::LightBounds
49       Ветка 3
49         Возвращает EGroomViewMode::MacroGroupScreenRect
50       Ветка 4
50         Возвращает EGroomViewMode::DeepOpacityMaps
51       Ветка 5
51         Возвращает EGroomViewMode::SamplePerPixel
52       Ветка 6
52         Возвращает EGroomViewMode::TAAResolveType
53       Ветка 7
53         Возвращает EGroomViewMode::CoverageType
54       Ветка 8
54         Возвращает EGroomViewMode::VoxelsDensity
55       Ветка 9
55         Возвращает EGroomViewMode::None
56       Ветка 10
56         Возвращает EGroomViewMode::None
57       Ветка 11
57         Возвращает EGroomViewMode::None
58       Ветка 12
58         Возвращает EGroomViewMode::MeshProjection
59       Ветка 13
59         Возвращает EGroomViewMode::Coverage
60       Ветка 14
60         Возвращает EGroomViewMode::MaterialDepth
61       Ветка 15
61         Возвращает EGroomViewMode::MaterialBaseColor
62       Ветка 16
62         Возвращает EGroomViewMode::MaterialRoughness
63       Ветка 17
63         Возвращает EGroomViewMode::MaterialSpecular
64       Ветка 18
64         Возвращает EGroomViewMode::MaterialTangent
65       Ветка 19
65         Возвращает EGroomViewMode::Tile
66       Ветка 20
66         Возвращает EGroomViewMode::None
67       Ветка 21
67         Возвращает EGroomViewMode::SimHairStrands
68       Ветка 22
68         Возвращает EGroomViewMode::RenderHairStrands
69       Ветка 23
69         Возвращает EGroomViewMode::RootUV
70       Ветка 24
70         Возвращает EGroomViewMode::RootUDIM
71       Ветка 25
71         Возвращает EGroomViewMode::UV
72       Ветка 26
72         Возвращает EGroomViewMode::Seed
73       Ветка 27
73         Возвращает EGroomViewMode::Dimension
74       Ветка 28
74         Возвращает EGroomViewMode::RadiusVariation
75       Ветка 29
75         Возвращает EGroomViewMode::Color
76       Ветка 30
76         Возвращает EGroomViewMode::Roughness
77       Ветка 31
77         Возвращает EGroomViewMode::Cluster
78       Ветка 32
78         Возвращает EGroomViewMode::ClusterAABB
79       Ветка 33
79         Возвращает EGroomViewMode::Tangent
80       Ветка 34
80         Возвращает EGroomViewMode::ControlPoints
81       Ветка 35
81         Возвращает EGroomViewMode::Group
82       Ветка 36
82         Возвращает EGroomViewMode::LODColoration
83       Ветка 37
83         Возвращает EGroomViewMode::CardGuides
84       Ветка 38
84         Возвращает EGroomViewMode::AO
85       Ветка 39
85         Возвращает EGroomViewMode::ClumpID
86       Ветка 40
86         Возвращает EGroomViewMode::Memory
87       Ветка 41
87         Возвращает EGroomViewMode::Bounds
88       Ветка default
88         Выходит из ближайшего цикла или switch — break;
92   Объявляет — const FGroomVisualizationData& VisualizationData = GetGroomVisualizationData();
93   Если (View.Family && View.Family->EngineShowFlags.VisualizeGroom)
95     Записывает в Out значение VisualizationData.GetViewMode(View.CurrentGroomVisualizationMode)
97   Иначе
97     Если (View.Family && View.Family->EngineShowFlags.LODColoration)
99       Записывает в Out значение EGroomViewMode::LODColoration
102 Возвращает Out
```

<a id="sym-1328729"></a>

## GetGroomViewModeName

Source/Runtime/Engine/Private/GroomVisualizationData.cpp, строка 105 · function

```
const TCHAR * GetGroomViewModeName(EGroomViewMode In)
```

AST · строки 105–149

```
107 Выбор ветви — switch (In)
109   Ветка EGroomViewMode::None
109     Возвращает TEXT("NoneDebug")
110   Ветка EGroomViewMode::MacroGroups
110     Возвращает TEXT("MacroGroups")
111   Ветка EGroomViewMode::LightBounds
111     Возвращает TEXT("LightBounds")
112   Ветка EGroomViewMode::MacroGroupScreenRect
112     Возвращает TEXT("MacroGroupScreenRect")
113   Ветка EGroomViewMode::DeepOpacityMaps
113     Возвращает TEXT("DeepOpacityMaps")
114   Ветка EGroomViewMode::SamplePerPixel
114     Возвращает TEXT("SamplePerPixel")
115   Ветка EGroomViewMode::TAAResolveType
115     Возвращает TEXT("TAAResolveType")
116   Ветка EGroomViewMode::CoverageType
116     Возвращает TEXT("CoverageType")
117   Ветка EGroomViewMode::VoxelsDensity
117     Возвращает TEXT("VoxelsDensity")
118   Ветка EGroomViewMode::MeshProjection
118     Возвращает TEXT("MeshProjection")
119   Ветка EGroomViewMode::Coverage
119     Возвращает TEXT("Coverage")
120   Ветка EGroomViewMode::MaterialDepth
120     Возвращает TEXT("MaterialDepth")
121   Ветка EGroomViewMode::MaterialBaseColor
121     Возвращает TEXT("MaterialBaseColor")
122   Ветка EGroomViewMode::MaterialRoughness
122     Возвращает TEXT("MaterialRoughness")
123   Ветка EGroomViewMode::MaterialSpecular
123     Возвращает TEXT("MaterialSpecular")
124   Ветка EGroomViewMode::MaterialTangent
124     Возвращает TEXT("MaterialTangent")
125   Ветка EGroomViewMode::Tile
125     Возвращает TEXT("Tile")
126   Ветка EGroomViewMode::SimHairStrands
126     Возвращает TEXT("SimHairStrands")
127   Ветка EGroomViewMode::RenderHairStrands
127     Возвращает TEXT("RenderHairStrands")
128   Ветка EGroomViewMode::RootUV
128     Возвращает TEXT("RootUV")
129   Ветка EGroomViewMode::RootUDIM
129     Возвращает TEXT("RootUDIM")
130   Ветка EGroomViewMode::UV
130     Возвращает TEXT("UV")
131   Ветка EGroomViewMode::Seed
131     Возвращает TEXT("Seed")
132   Ветка EGroomViewMode::Dimension
132     Возвращает TEXT("Dimension")
133   Ветка EGroomViewMode::RadiusVariation
133     Возвращает TEXT("RadiusVariation")
134   Ветка EGroomViewMode::Color
134     Возвращает TEXT("Color")
135   Ветка EGroomViewMode::Roughness
135     Возвращает TEXT("Roughness")
136   Ветка EGroomViewMode::AO
136     Возвращает TEXT("AO")
137   Ветка EGroomViewMode::ClumpID
137     Возвращает TEXT("ClumpID")
138   Ветка EGroomViewMode::Cluster
138     Возвращает TEXT("Cluster")
139   Ветка EGroomViewMode::ClusterAABB
139     Возвращает TEXT("ClusterAABB")
140   Ветка EGroomViewMode::Tangent
140     Возвращает TEXT("Tangent")
141   Ветка EGroomViewMode::ControlPoints
141     Возвращает TEXT("ControlPoints")
142   Ветка EGroomViewMode::Group
142     Возвращает TEXT("Group")
143   Ветка EGroomViewMode::LODColoration
143     Возвращает TEXT("LODColoration")
144   Ветка EGroomViewMode::CardGuides
144     Возвращает TEXT("CardGuides")
145   Ветка EGroomViewMode::Memory
145     Возвращает TEXT("Memory")
146   Ветка EGroomViewMode::Bounds
146     Возвращает TEXT("Bounds")
148 Возвращает TEXT("None")
```

<a id="sym-1328730"></a>

## ConfigureConsoleCommand

Source/Runtime/Engine/Private/GroomVisualizationData.cpp, строка 153 · function

```
FString ConfigureConsoleCommand(FGroomVisualizationData::TModeMap & ModeMap)
```

AST · строки 153–174

```
155 Объявляет — FString AvailableVisualizationModes;
156 Цикл — for (FGroomVisualizationData::TModeMap::TConstIterator It = ModeMap.CreateConstIterator(); It; ++It)
158   Объявляет — const FGroomVisualizationData::FModeRecord& Record = It.Value();
159   Обновляет AvailableVisualizationModes операцией += с FString("\n  ")
160   Обновляет AvailableVisualizationModes операцией += с Record.ModeString
163 Объявляет — FString Out;
164 Записывает в Out значение TEXT("When the viewport view-mode is set to 'Groom Visualization', this command specifies which of the various channels to display. Values entered other than the allowed values shown below will be ignored.")
165 Обновляет Out операцией += с AvailableVisualizationModes
167 Вызывает IConsoleManager::Get().RegisterConsoleVariable( FGroomVisualizationData::GetVisualizeConsoleCommandName(), 0, *Out, ECVF_Cheat)
173 Возвращает Out
```

<a id="sym-1328731"></a>

## AddVisualizationMode

Source/Runtime/Engine/Private/GroomVisualizationData.cpp, строка 176 · function

```
void AddVisualizationMode(FGroomVisualizationData::TModeMap & ModeMap,bool DefaultComposited,const EGroomViewMode Mode,const FText & ModeText,const FText & ModeDesc)
```

AST · строки 176–193

```
183 Объявляет — const TCHAR* ModeString = GetGroomViewModeName(Mode);
184 Объявляет — const FName ModeName = FName(ModeString);
186 Объявляет — FGroomVisualizationData::FModeRecord& Record = ModeMap.Emplace(ModeName);
187 Записывает в Record.ModeString значение FString(ModeString)
188 Записывает в Record.ModeName значение ModeName
189 Записывает в Record.ModeText значение ModeText
190 Записывает в Record.ModeDesc значение ModeDesc
191 Записывает в Record.Mode значение Mode
192 Записывает в Record.DefaultComposited значение DefaultComposited
```

<a id="sym-1328732"></a>

## FGroomVisualizationData::Initialize

Source/Runtime/Engine/Private/GroomVisualizationData.cpp, строка 195 · function

```
void FGroomVisualizationData::Initialize()
```

AST · строки 195–242

```
197 Объявляет — UE::TScopeLock Lock(Mutex);
198 Если (!bIsInitialized && IsGroomEnabled())
200   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::None, LOCTEXT("NoneDebug", "None"), LOCTEXT("NoneDebugDesc", "No debug mode"))
201   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::MacroGroups, LOCTEXT("MacroGroups", "Instances"), LOCTEXT("MacroGroupsDesc", "Instances info"))
202   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::LightBounds, LOCTEXT("LightBounds", "Light Bound"), LOCTEXT("LightBoundsDesc", "All DOMs light bounds"))
203   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::MacroGroupScreenRect, LOCTEXT("MacroGroupScreenRect", "Screen Bounds"), LOCTEXT("MacroGroupScreenRectDesc", "Screen projected instances"))
204   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::DeepOpacityMaps, LOCTEXT("DeepOpacityMaps", "Deep Shadows"), LOCTEXT("DeepOpacityMapsDesc", "Deep opacity maps"))
205   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::SamplePerPixel, LOCTEXT("SamplePerPixel", "Sample Per Pixel"), LOCTEXT("SamplePerPixelDesc", "Sub-pixel sample count"))
206   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::TAAResolveType, LOCTEXT("TAAResolveType", "AA Type"), LOCTEXT("TAAResolveTypeDesc", "TAA resolve type (regular/responsive)"))
207   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::CoverageType, LOCTEXT("CoverageType", "Coverage Type"), LOCTEXT("CoverageTypeDesc", "Type of hair coverage - Fully covered : Green / Partially covered : Red"))
208   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::VoxelsDensity, LOCTEXT("VoxelsDensity", "Voxels"), LOCTEXT("VoxelsDensityDesc", "Hair density volume"))
209   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::MeshProjection, LOCTEXT("MeshProjection", "Root Bindings"), LOCTEXT("MeshProjectionDesc", "Hair mesh projection"))
210   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::Coverage, LOCTEXT("Coverage", "Coverage"), LOCTEXT("CoverageDesc", "Hair coverage"))
211   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::MaterialDepth, LOCTEXT("MaterialDepth", "Depth"), LOCTEXT("MaterialDepthDesc", "Hair material depth"))
212   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::MaterialBaseColor, LOCTEXT("MaterialBaseColor", "BaseColor"), LOCTEXT("MaterialBaseColorDesc", "Hair material base color"))
213   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::MaterialRoughness, LOCTEXT("MaterialRoughness", "Roughness"), LOCTEXT("MaterialRoughnessDesc", "Hair material roughness"))
214   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::MaterialSpecular, LOCTEXT("MaterialSpecular", "Specular"), LOCTEXT("MaterialSpecularDesc", "Hair material specular"))
215   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::MaterialTangent, LOCTEXT("MaterialTangent", "Tangent"), LOCTEXT("MaterialTangentDesc", "Hair material tangent"))
216   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::Tile, LOCTEXT("Tile", "Tile"), LOCTEXT("TileDesc", "Hair tile cotegorization"))
217   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::SimHairStrands, LOCTEXT("SimHairStrands", "Guides"), LOCTEXT("SimHairStrandsDesc", "Simulation strands"))
218   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::RenderHairStrands, LOCTEXT("RenderHairStrands", "Strands Guides Influences"), LOCTEXT("RenderHairStrandsDesc", "Rendering strands influences"))
219   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::CardGuides, LOCTEXT("CardGuides", "Cards Guides"), LOCTEXT("CardGuidesDesc", "Cards Guides"))
220   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::RootUV, LOCTEXT("RootUV", "Root UV"), LOCTEXT("RootUVDesc", "Roots UV"))
221   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::RootUDIM, LOCTEXT("RootUDIM", "Root UDIM"), LOCTEXT("RootUDIMDesc", "Roots UV UDIM texture index"))
222   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::UV, LOCTEXT("UV", "UV"), LOCTEXT("UVDesc", "Hair UV"))
223   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::Seed, LOCTEXT("Seed", "Seed"), LOCTEXT("SeedDesc", "Hair seed"))
224   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::Dimension, LOCTEXT("Dimension", "Dimension"), LOCTEXT("DimensionDesc", "Hair dimensions"))
225   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::RadiusVariation, LOCTEXT("RadiusVariation", "Radius Variation"), LOCTEXT("RadiusVariationDesc", "Hair radius variation"))
226   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::Tangent, LOCTEXT("Tangent", "Tangent"), LOCTEXT("TangentDesc", "Hair tangent"))
227   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::ControlPoints, LOCTEXT("ControlPoints", "Control Points"), LOCTEXT("ControlPointsDesc", "Hair control points"))
228   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::Color, LOCTEXT("Color", "Per-CV Color"), LOCTEXT("ColorDesc", "Control point color (optional)"))
229   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::Roughness, LOCTEXT("Roughness", "Per-CV Roughness"), LOCTEXT("RoughnessDesc", "Control point roughness  (optional)"))
230   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::Cluster, LOCTEXT("Cluster", "Clusters"), LOCTEXT("ClusterDesc", "Hair clusters"))
231   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::ClusterAABB, LOCTEXT("ClusterAABB", "Clusters Bounds"), LOCTEXT("ClusterAABBDesc", "Hair clusters AABBs"))
232   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::Group, LOCTEXT("Group", "Groups"), LOCTEXT("GroupDesc", "Hair groups"))
233   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::LODColoration, LOCTEXT("LODColoration", "LOD Color"), LOCTEXT("LODColorationDesc", "Hair LOD coloring"))
234   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::AO, LOCTEXT("AO", "Per-CV AO"), LOCTEXT("AODesc", "Control point AO  (optional)"))
235   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::ClumpID, LOCTEXT("ClumpID", "Clump ID"), LOCTEXT("ClumpIDDesc", "Curve clumpID  (optional)"))
236   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::Memory, LOCTEXT("Memory", "Memory"), LOCTEXT("MemoryDesc", "Memory"))
237   Вызывает AddVisualizationMode(ModeMap, true, EGroomViewMode::Bounds, LOCTEXT("Bounds", "Bounds"), LOCTEXT("BoundsDesc", "Bounds"))
239   Записывает в ConsoleDocumentationVisualizationMode значение ConfigureConsoleCommand(ModeMap)
241 Записывает в bIsInitialized значение true
```

<a id="sym-1328733"></a>

## FGroomVisualizationData::GetModeDisplayName

Source/Runtime/Engine/Private/GroomVisualizationData.cpp, строка 244 · function

```
FText FGroomVisualizationData::GetModeDisplayName(const FName & InModeName) const
```

AST · строки 244–254

```
246 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
248   Возвращает Record->ModeText
250 Иначе
252   Возвращает FText::GetEmpty()
```

<a id="sym-1328734"></a>

## FGroomVisualizationData::GetViewMode

Source/Runtime/Engine/Private/GroomVisualizationData.cpp, строка 256 · function

```
EGroomViewMode FGroomVisualizationData::GetViewMode(const FName & InModeName) const
```

AST · строки 256–266

```
258 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
260   Возвращает Record->Mode
262 Иначе
264   Возвращает EGroomViewMode::None
```

<a id="sym-1328735"></a>

## FGroomVisualizationData::GetModeDefaultComposited

Source/Runtime/Engine/Private/GroomVisualizationData.cpp, строка 268 · function

```
bool FGroomVisualizationData::GetModeDefaultComposited(const FName & InModeName) const
```

AST · строки 268–278

```
270 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
272   Возвращает Record->DefaultComposited
274 Иначе
276   Возвращает false
```

<a id="sym-1328736"></a>

## GetGroomVisualizationData

Source/Runtime/Engine/Private/GroomVisualizationData.cpp, строка 280 · function

```
FGroomVisualizationData & GetGroomVisualizationData()
```

Границы Ctags · строки 280–288

```
282 Если (!GGroomVisualizationData.IsInitialized())
284   Вызывает GGroomVisualizationData.Initialize()
287 Возвращает GGroomVisualizationData
```

<a id="sym-1328737"></a>

## FGrowOnlySpanAllocator::Allocate

Source/Runtime/Engine/Private/GrowOnlySpanAllocator.cpp, строка 8 · function

```
int32 FGrowOnlySpanAllocator::Allocate(int32 Num)
```

AST · строки 8–36

```
10 Объявляет — const int32 FoundIndex = SearchFreeList(Num);
13 Если (FoundIndex != INDEX_NONE)
15   Объявляет — FLinearAllocation FreeSpan = FreeSpans[FoundIndex];
17   Если (FreeSpan.Num > Num)
20     Записывает в FreeSpans[FoundIndex] значение FLinearAllocation(FreeSpan.StartOffset + Num, FreeSpan.Num - Num)
22   Иначе
25     Вызывает FreeSpans.RemoveAtSwap(FoundIndex)
28   Возвращает FreeSpan.StartOffset
32 Объявляет — int32 StartOffset = MaxSize;
33 Записывает в MaxSize значение MaxSize + Num
35 Возвращает StartOffset
```

<a id="sym-1328738"></a>

## FGrowOnlySpanAllocator::Free

Source/Runtime/Engine/Private/GrowOnlySpanAllocator.cpp, строка 39 · function

```
void FGrowOnlySpanAllocator::Free(int32 BaseOffset,int32 Num)
```

AST · строки 39–106

```
41 Вызывает check(BaseOffset + Num <= MaxSize)
43 Объявляет — FLinearAllocation NewFreeSpan(BaseOffset, Num);
46 Если (bDeferMerges)
48   Вызывает FreeSpans.Add(NewFreeSpan)
49   Завершает вызов без значения
52 Ветка препроцессора — #if DO_GUARD_SLOW
54   Цикл — for (int32 i = 0; i < FreeSpans.Num(); i++)
56     Объявляет — FLinearAllocation CurrentSpan = FreeSpans[i];
57     Вызывает checkSlow(!(CurrentSpan.Contains(NewFreeSpan)))
61 Объявляет — int32 SpanBeforeIndex = INDEX_NONE;
62 Объявляет — int32 SpanAfterIndex = INDEX_NONE;
65 Цикл — for (int32 i = 0; i < FreeSpans.Num(); i++)
67   Объявляет — FLinearAllocation CurrentSpan = FreeSpans[i];
69   Если (CurrentSpan.StartOffset == NewFreeSpan.StartOffset + NewFreeSpan.Num)
71     Записывает в SpanAfterIndex значение i
74   Если (CurrentSpan.StartOffset + CurrentSpan.Num == NewFreeSpan.StartOffset)
76     Записывает в SpanBeforeIndex значение i
80 Если (SpanBeforeIndex != INDEX_NONE)
83   Объявляет — FLinearAllocation& SpanBefore = FreeSpans[SpanBeforeIndex];
84   Обновляет SpanBefore.Num операцией += с NewFreeSpan.Num
86   Если (SpanAfterIndex != INDEX_NONE)
89     Объявляет — FLinearAllocation SpanAfter = FreeSpans[SpanAfterIndex];
90     Обновляет SpanBefore.Num операцией += с SpanAfter.Num
91     Вызывает FreeSpans.RemoveAtSwap(SpanAfterIndex)
94 Иначе
94   Если (SpanAfterIndex != INDEX_NONE)
97     Объявляет — FLinearAllocation& SpanAfter = FreeSpans[SpanAfterIndex];
98     Записывает в SpanAfter.StartOffset значение NewFreeSpan.StartOffset
99     Обновляет SpanAfter.Num операцией += с NewFreeSpan.Num
101   Иначе
104     Вызывает FreeSpans.Add(NewFreeSpan)
```

<a id="sym-1328739"></a>

## FGrowOnlySpanAllocator::BeginDeferMerges

Source/Runtime/Engine/Private/GrowOnlySpanAllocator.cpp, строка 109 · function

```
void FGrowOnlySpanAllocator::BeginDeferMerges()
```

AST · строки 109–114

```
111 Вызывает check(!bDeferMerges)
112 Записывает в bDeferMerges значение true
```

<a id="sym-1328740"></a>

## FGrowOnlySpanAllocator::EndDeferMerges

Source/Runtime/Engine/Private/GrowOnlySpanAllocator.cpp, строка 115 · function

```
void FGrowOnlySpanAllocator::EndDeferMerges()
```

AST · строки 115–147

```
117 Вызывает check(bDeferMerges)
118 Записывает в bDeferMerges значение false
122 Вызывает FreeSpans.Sort()
125 Объявляет — TArray<FLinearAllocation, TInlineAllocator<10>> FreeSpansTmp;
126 Вызывает FreeSpansTmp.Reset(FreeSpans.Num())
128 Объявляет — int32 PrevEndOffset = INDEX_NONE;
131 Цикл — for (int32 Index = 0; Index < FreeSpans.Num(); ++Index)
133   Объявляет — FLinearAllocation Alloc = FreeSpans[Index];
135   Если (PrevEndOffset == Alloc.StartOffset)
137     Обновляет FreeSpansTmp.Last().Num операцией += с Alloc.Num
139   Иначе
141     Вызывает FreeSpansTmp.Add(Alloc)
143   Записывает в PrevEndOffset значение FreeSpansTmp.Last().Num + FreeSpansTmp.Last().StartOffset
146 Вызывает Swap(FreeSpans, FreeSpansTmp)
```

<a id="sym-1328741"></a>

## FGrowOnlySpanAllocator::SearchFreeList

Source/Runtime/Engine/Private/GrowOnlySpanAllocator.cpp, строка 150 · function

```
int32 FGrowOnlySpanAllocator::SearchFreeList(int32 Num)
```

AST · строки 150–164

```
153 Цикл — for (int32 i = 0; i < FreeSpans.Num(); i++)
155   Объявляет — FLinearAllocation CurrentSpan = FreeSpans[i];
157   Если (CurrentSpan.Num >= Num)
159     Возвращает i
163 Возвращает INDEX_NONE
```

<a id="sym-1328742"></a>

## UHLODEngineSubsystem::Initialize

Source/Runtime/Engine/Private/HLOD/HLODEngineSubsystem.cpp, строка 24 · function

```
void UHLODEngineSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 24–31

```
26 Записывает в bDisableHLODCleanupOnLoad значение false
27 Записывает в bDisableHLODSpawningOnLoad значение false
29 Вызывает Super::Initialize(Collection)
30 Вызывает RegisterRecreateLODActorsDelegates()
```

<a id="sym-1328743"></a>

## UHLODEngineSubsystem::Deinitialize

Source/Runtime/Engine/Private/HLOD/HLODEngineSubsystem.cpp, строка 33 · function

```
void UHLODEngineSubsystem::Deinitialize()
```

AST · строки 33–37

```
35 Вызывает UnregisterRecreateLODActorsDelegates()
36 Вызывает Super::Deinitialize()
```

<a id="sym-1328744"></a>

## UHLODEngineSubsystem::DisableHLODCleanupOnLoad

Source/Runtime/Engine/Private/HLOD/HLODEngineSubsystem.cpp, строка 39 · function

```
void UHLODEngineSubsystem::DisableHLODCleanupOnLoad(bool bInDisableHLODCleanup)
```

Выполняет присваивание bDisableHLODCleanupOnLoad из bInDisableHLODCleanup. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в bDisableHLODCleanupOnLoad значение bInDisableHLODCleanup
```

<a id="sym-1328745"></a>

## UHLODEngineSubsystem::DisableHLODSpawningOnLoad

Source/Runtime/Engine/Private/HLOD/HLODEngineSubsystem.cpp, строка 44 · function

```
void UHLODEngineSubsystem::DisableHLODSpawningOnLoad(bool bInDisableHLODSpawning)
```

AST · строки 44–50

```
46 Записывает в bDisableHLODSpawningOnLoad значение bInDisableHLODSpawning
48 Вызывает UnregisterRecreateLODActorsDelegates()
49 Вызывает RegisterRecreateLODActorsDelegates()
```

<a id="sym-1328746"></a>

## UHLODEngineSubsystem::OnSaveLODActorsToHLODPackagesChanged

Source/Runtime/Engine/Private/HLOD/HLODEngineSubsystem.cpp, строка 52 · function

```
void UHLODEngineSubsystem::OnSaveLODActorsToHLODPackagesChanged()
```

AST · строки 52–56

```
54 Вызывает UnregisterRecreateLODActorsDelegates()
55 Вызывает RegisterRecreateLODActorsDelegates()
```

<a id="sym-1328747"></a>

## UHLODEngineSubsystem::UnregisterRecreateLODActorsDelegates

Source/Runtime/Engine/Private/HLOD/HLODEngineSubsystem.cpp, строка 58 · function

```
void UHLODEngineSubsystem::UnregisterRecreateLODActorsDelegates()
```

AST · строки 58–63

```
60 Вызывает FWorldDelegates::OnPostWorldInitialization.Remove(OnPostWorldInitializationDelegateHandle)
61 Вызывает FWorldDelegates::LevelAddedToWorld.Remove(OnLevelAddedToWorldDelegateHandle)
62 Вызывает FEditorDelegates::PreSaveWorldWithContext.Remove(OnPreSaveWorlDelegateHandle)
```

<a id="sym-1328748"></a>

## UHLODEngineSubsystem::RegisterRecreateLODActorsDelegates

Source/Runtime/Engine/Private/HLOD/HLODEngineSubsystem.cpp, строка 65 · function

```
void UHLODEngineSubsystem::RegisterRecreateLODActorsDelegates()
```

AST · строки 65–73

```
67 Если (GetDefault<UHierarchicalLODSettings>()->bSaveLODActorsToHLODPackages && !bDisableHLODSpawningOnLoad)
69   Записывает в OnPostWorldInitializationDelegateHandle значение FWorldDelegates::OnPostWorldInitialization.AddUObject(this, &UHLODEngineSubsystem::RecreateLODActorsForWorld)
70   Записывает в OnLevelAddedToWorldDelegateHandle значение FWorldDelegates::LevelAddedToWorld.AddUObject(this, &UHLODEngineSubsystem::RecreateLODActorsForLevel)
71   Записывает в OnPreSaveWorlDelegateHandle значение FEditorDelegates::PreSaveWorldWithContext.AddUObject(this, &UHLODEngineSubsystem::OnPreSaveWorld)
```

<a id="sym-1328749"></a>

## UHLODEngineSubsystem::RecreateLODActorsForWorld

Source/Runtime/Engine/Private/HLOD/HLODEngineSubsystem.cpp, строка 75 · function

```
void UHLODEngineSubsystem::RecreateLODActorsForWorld(UWorld * InWorld,const UWorld::InitializationValues InInitializationValues)
```

AST · строки 75–82

```
78 Перебор — for (ULevel* Level : InWorld->GetLevels())
80   Вызывает RecreateLODActorsForLevel(Level, InWorld)
```

<a id="sym-1328750"></a>

## UHLODEngineSubsystem::RecreateLODActorsForLevel

Source/Runtime/Engine/Private/HLOD/HLODEngineSubsystem.cpp, строка 84 · function

```
void UHLODEngineSubsystem::RecreateLODActorsForLevel(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 84–119

```
86 Объявляет — bool bShouldRecreateActors = InWorld && !InWorld->bIsTearingDown && !InWorld->IsPreviewWorld();
87 Если (!bShouldRecreateActors)
89   Завершает вызов без значения
92 Объявляет — FHierarchicalLODUtilitiesModule& Module = FModuleManager::LoadModuleChecked<FHierarchicalLODUtilitiesModule>("HierarchicalLODUtilities");
93 Объявляет — IHierarchicalLODUtilities* Utilities = Module.GetUtilities();
96 Если (!bDisableHLODCleanupOnLoad)
98   Вызывает CleanupHLODs(InLevel)
102 Если (InWorld->IsPartitionedWorld())
104   Завершает вызов без значения
108 Объявляет — int32 NumLODLevels = InLevel->GetWorldSettings()->GetHierarchicalLODSetup().Num();
109 Цикл — for (int32 LODIndex = 0; LODIndex < NumLODLevels; ++LODIndex)
112   Объявляет — UHLODProxy* HLODProxy = Utilities->RetrieveLevelHLODProxy(InLevel, LODIndex);
113   Если (HLODProxy)
116     Вызывает HLODProxy->SpawnLODActors(InLevel)
```

<a id="sym-1328751"></a>

## UHLODEngineSubsystem::CleanupHLODs

Source/Runtime/Engine/Private/HLOD/HLODEngineSubsystem.cpp, строка 121 · function

```
bool UHLODEngineSubsystem::CleanupHLODs(ULevel * InLevel)
```

AST · строки 121–134

```
123 Объявляет — bool bPerformedCleanup = false;
125 Перебор — for (AActor* Actor : InLevel->Actors)
127   Если (ALODActor* LODActor = Cast<ALODActor>(Actor))
129     Обновляет bPerformedCleanup операцией |= с CleanupHLOD(LODActor)
133 Возвращает bPerformedCleanup
```

<a id="sym-1328752"></a>

## UHLODEngineSubsystem::CleanupHLODs

Source/Runtime/Engine/Private/HLOD/HLODEngineSubsystem.cpp, строка 136 · function

```
bool UHLODEngineSubsystem::CleanupHLODs(UWorld * InWorld)
```

AST · строки 136–146

```
138 Объявляет — bool bPerformedCleanup = false;
140 Цикл — for (TActorIterator<ALODActor> It(InWorld); It; ++It)
142   Обновляет bPerformedCleanup операцией |= с CleanupHLOD(*It)
145 Возвращает bPerformedCleanup
```

<a id="sym-1328753"></a>

## UHLODEngineSubsystem::CleanupHLOD

Source/Runtime/Engine/Private/HLOD/HLODEngineSubsystem.cpp, строка 148 · function

```
bool UHLODEngineSubsystem::CleanupHLOD(ALODActor * InLODActor)
```

AST · строки 148–180

```
150 Объявляет — bool bShouldDestroyActor = false;
152 Если (InLODActor->GetLevel()->GetWorldSettings()->IsPartitionedWorld())
154   Вызывает UE_LOGF(LogEngine, Warning, "Deleting legacy LODActor %ls found in World Partition map. Resave %ls to silence warning.", *InLODActor->GetName(), *InLODActor->GetOutermost()->GetPathName())
155   Записывает в bShouldDestroyActor значение true
157 Если (InLODActor->GetLevel()->GetWorldSettings()->GetHierarchicalLODSetup().Num() == 0)
159   Вызывает UE_LOGF(LogEngine, Warning, "Deleting LODActor %ls found in map with no HLOD setup or disabled HLOD system. Resave %ls to silence warning.", *InLODActor->GetName(), *InLODActor->GetOutermost()->GetPathName())
160   Записывает в bShouldDestroyActor значение true
162 Иначе
162   Если (!InLODActor->GetProxy() || InLODActor->GetProxy()->GetMap() != TSoftObjectPtr<UWorld>(InLODActor->GetLevel()->GetTypedOuter<UWorld>()))
164     Вызывает UE_LOGF(LogEngine, Warning, "Deleting LODActor %ls with invalid HLODProxy. Resave %ls to silence warning.", *InLODActor->GetName(), *InLODActor->GetOutermost()->GetPathName())
165     Записывает в bShouldDestroyActor значение true
167   Иначе
167     Если (GetDefault<UHierarchicalLODSettings>()->bSaveLODActorsToHLODPackages)
170       Записывает в bShouldDestroyActor значение true
173 Если (bShouldDestroyActor)
175   Вызывает InLODActor->GetWorld()->EditorDestroyActor(InLODActor, true)
176   Вызывает ReleaseUniquelyNamedObject(InLODActor)
179 Возвращает bShouldDestroyActor
```

<a id="sym-1328754"></a>

## UHLODEngineSubsystem::OnPreSaveWorld

Source/Runtime/Engine/Private/HLOD/HLODEngineSubsystem.cpp, строка 182 · function

```
void UHLODEngineSubsystem::OnPreSaveWorld(UWorld * InWorld,FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 182–207

```
185 Если (InWorld && InWorld->PersistentLevel && ObjectSaveContext.IsCooking())
187   Перебор — for (AActor* Actor : InWorld->PersistentLevel->Actors)
189     Если (ALODActor* LODActor = Cast<ALODActor>(Actor))
191       Если (LODActor->WasBuiltFromHLODDesc())
193         Объявляет — EObjectFlags TransientFlags = EObjectFlags::RF_Transient | EObjectFlags::RF_DuplicateTransient;
194         Если (LODActor->HasAnyFlags(TransientFlags))
196           Вызывает LODActor->ClearFlags(TransientFlags)
198           Вызывает ForEachObjectWithOuter(LODActor, [TransientFlags](UObject* Subobject) { Subobject->ClearFlags(TransientFlags); }, EGetObjectsFlags::IncludeNestedObjects)
```

<a id="sym-1328755"></a>

## UHLODEngineSubsystem::OnPreSaveWorld::__anone048081a0102

Source/Runtime/Engine/Private/HLOD/HLODEngineSubsystem.cpp, строка 199 · function

```
UHLODEngineSubsystem::OnPreSaveWorld::__anone048081a0102(UObject* Subobject)
```

Лямбда AST · строки 199–201

```
198 Захват лямбды — [TransientFlags]
200 Вызывает Subobject->ClearFlags(TransientFlags)
```

<a id="sym-1328756"></a>

## FHLODDependencyGatherer::GatherDependencies

Source/Runtime/Engine/Private/HLOD/HLODEngineSubsystem.cpp, строка 212 · prototype

```
void FHLODDependencyGatherer::GatherDependencies(FGatherDependenciesContext & Context) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328757)

<a id="sym-1328757"></a>

## FHLODDependencyGatherer::GatherDependencies

Source/Runtime/Engine/Private/HLOD/HLODEngineSubsystem.cpp, строка 215 · function

```
void FHLODDependencyGatherer::GatherDependencies(FGatherDependenciesContext & Context) const
```

AST · строки 215–244

```
217 Если (!GetDefault<UHierarchicalLODSettings>()->bSaveLODActorsToHLODPackages)
219   Завершает вызов без значения
224 Объявляет — FHierarchicalLODUtilitiesModule& Module = FModuleManager::LoadModuleChecked<FHierarchicalLODUtilitiesModule>("HierarchicalLODUtilities");
225 Объявляет — IHierarchicalLODUtilities* Utilities = Module.GetUtilities();
229 Объявляет — FString Wildcard = Utilities->GetWildcardOfHLODPackagesForPackage(Context.GetAssetData().PackageName.ToString());
230 Объявляет — FARFilter PossibleAssetsFilter;
231 Вызывает PossibleAssetsFilter.PackagePaths.Add(FName(FPathViews::GetPath(Wildcard)))
232 Объявляет — TArray<FAssetData> FilteredAssets;
233 Вызывает Context.GetAssetRegistryState().GetAssets(Context.CompileFilter(PossibleAssetsFilter), {}, FilteredAssets)
234 Объявляет — FString PackageName;
235 Перебор — for (const FAssetData& FilteredAsset : FilteredAssets)
237   Вызывает FilteredAsset.PackageName.ToString(PackageName)
238   Если (PackageName.MatchesWildcard(Wildcard))
240     Вызывает Context.GetOutDependencies().Emplace(IAssetDependencyGatherer::FGathereredDependency{ FilteredAsset.PackageName, UE::AssetRegistry::EDependencyProperty::Game | UE::AssetRegistry::EDependencyProperty::Build })
```

<a id="sym-1328758"></a>

## REGISTER_ASSETDEPENDENCY_GATHERER

Source/Runtime/Engine/Private/HLOD/HLODEngineSubsystem.cpp, строка 245 · prototype

```
REGISTER_ASSETDEPENDENCY_GATHERER(FHLODDependencyGatherer,UWorld)
```

[Одноимённые определения макроса](macros.md#macro-1716)

<a id="sym-1328759"></a>

## FHLODISMComponentDesc::FHLODISMComponentDesc

Source/Runtime/Engine/Private/HLOD/HLODProxyDesc.cpp, строка 20 · function

```
FHLODISMComponentDesc::FHLODISMComponentDesc(const UInstancedStaticMeshComponent * InISMComponent)
```

AST · строки 20–51

```
22 Записывает в StaticMesh значение InISMComponent->GetStaticMesh()
23 Записывает в Material значение InISMComponent->GetMaterial(0)
25 Вызывает Instances.Reset(InISMComponent->GetInstanceCount())
27 Объявляет — const int32 NumCustomDataFloats = InISMComponent->NumCustomDataFloats;
29 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InISMComponent->GetInstanceCount(); ++InstanceIndex)
31   Объявляет — FTransform InstanceTransform;
32   Вызывает InISMComponent->GetInstanceTransform(InstanceIndex, InstanceTransform)
33   Вызывает Instances.Emplace(InstanceTransform)
35   Если (NumCustomDataFloats > 0)
37     Если (ensure(InISMComponent->PerInstanceSMCustomData.IsValidIndex(InstanceIndex * NumCustomDataFloats)))
39       Объявляет — FCustomPrimitiveData InstanceCustomData;
40       Вызывает InstanceCustomData.Data.SetNumUninitialized(NumCustomDataFloats)
42       Вызывает check(InISMComponent->PerInstanceSMCustomData.GetTypeSize() == InstanceCustomData.Data.GetTypeSize())
44       Объявляет — void* Dest = FMemory::Memcpy(InstanceCustomData.Data.GetData(), &InISMComponent->PerInstanceSMCustomData[InstanceIndex * NumCustomDataFloats], NumCustomDataFloats * InstanceCustomData.Data.GetTypeSize());
47       Вызывает InstancesCustomPrimitiveData.Emplace(MoveTemp(InstanceCustomData))
```

<a id="sym-1328760"></a>

## FHLODISMComponentDesc::operator ==

Source/Runtime/Engine/Private/HLOD/HLODProxyDesc.cpp, строка 53 · function

```
bool FHLODISMComponentDesc::operator ==(const FHLODISMComponentDesc & Other) const
```

AST · строки 53–94

```
55 Если (StaticMesh != Other.StaticMesh)
57   Возвращает false
60 Объявляет — UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(Material);
61 Объявляет — UMaterialInstance* OtherMaterialInstance = Cast<UMaterialInstance>(Other.Material);
62 Если (MaterialInstance && OtherMaterialInstance)
64   Если (!MaterialInstance->Equivalent(OtherMaterialInstance))
66     Возвращает false
69 Иначе
69   Если (Material != Other.Material)
71     Возвращает false
74 Если (Instances.Num() != Other.Instances.Num())
76   Возвращает false
79 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Instances.Num(); ++InstanceIdx)
81   Объявляет — const float Tolerance = 0.1f;
82   Если (!Instances[InstanceIdx].Equals(Other.Instances[InstanceIdx], Tolerance))
84     Возвращает false
88 Если (InstancesCustomPrimitiveData != Other.InstancesCustomPrimitiveData)
90   Возвращает false
93 Возвращает true
```

<a id="sym-1328761"></a>

## RemoveStreamingLevelTransform

Source/Runtime/Engine/Private/HLOD/HLODProxyDesc.cpp, строка 96 · function

```
FTransform RemoveStreamingLevelTransform(ULevel * InLevel,const FTransform InTransform)
```

AST · строки 96–105

```
98 Объявляет — ULevelStreaming* StreamingLevel = FLevelUtils::FindStreamingLevel(InLevel);
99 Если (StreamingLevel)
101   Возвращает InTransform.GetRelativeTransform(StreamingLevel->LevelTransform)
104 Возвращает InTransform
```

<a id="sym-1328762"></a>

## UHLODProxyDesc::UpdateFromLODActor

Source/Runtime/Engine/Private/HLOD/HLODProxyDesc.cpp, строка 107 · function

```
bool UHLODProxyDesc::UpdateFromLODActor(const ALODActor * InLODActor)
```

AST · строки 107–174

```
110 Если (!ShouldUpdateDesc(InLODActor))
112   Возвращает false
117 Вызывает Modify()
119 Вызывает SubActors.Reset(InLODActor->SubActors.Num())
120 Вызывает SubHLODDescs.Reset()
122 Перебор — for (AActor* SubActor : InLODActor->SubActors)
124   Если (ALODActor* SubLODActor = Cast<ALODActor>(SubActor))
126     Вызывает check(SubLODActor->ProxyDesc)
127     Вызывает SubHLODDescs.Emplace(SubLODActor->ProxyDesc)
129   Иначе
129     Если (SubActor)
131       Вызывает SubActors.Emplace(SubActor->GetFName())
136 Вызывает SubActors.Sort(FNameLexicalLess())
137 Вызывает SubHLODDescs.Sort(FSoftObjectPtrLexicalLess())
139 Записывает в StaticMesh значение InLODActor->StaticMeshComponent ? InLODActor->StaticMeshComponent->GetStaticMesh() : nullptr
141 Объявляет — const TMap<FHLODInstancingKey, TObjectPtr<UInstancedStaticMeshComponent>>& ISMComponents = InLODActor->InstancedStaticMeshComponents;
142 Вызывает ISMComponentsDesc.Reset(ISMComponents.Num())
143 Перебор — for (auto const& Pair : ISMComponents)
145   Если (Pair.Key.IsValid() && Pair.Value->GetInstanceCount() != 0)
147     Объявляет — FHLODISMComponentDesc& ISMComponentDesc = ISMComponentsDesc.Emplace_GetRef(Pair.Value);
151     Если (UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(ISMComponentDesc.Material))
153       Записывает в ISMComponentDesc.Material значение DuplicateObject<UMaterialInstanceDynamic>(MID, this)
158 Записывает в LODDrawDistance значение InLODActor->GetDrawDistance()
159 Записывает в bOverrideMaterialMergeSettings значение InLODActor->bOverrideMaterialMergeSettings
160 Записывает в MaterialSettings значение InLODActor->MaterialSettings
161 Записывает в bOverrideTransitionScreenSize значение InLODActor->bOverrideTransitionScreenSize
162 Записывает в TransitionScreenSize значение InLODActor->TransitionScreenSize
163 Записывает в bOverrideScreenSize значение InLODActor->bOverrideScreenSize
164 Записывает в ScreenSize значение InLODActor->ScreenSize
166 Записывает в LODLevel значение InLODActor->LODLevel
167 Записывает в LODActorTag значение InLODActor->LODActorTag
169 Записывает в Location значение RemoveStreamingLevelTransform(InLODActor->GetLevel(), FTransform(InLODActor->GetActorLocation())).GetTranslation()
171 Записывает в HLODBakingTransform значение InLODActor->GetWorldSettings()->HLODBakingTransform
173 Возвращает true
```

<a id="sym-1328763"></a>

## UHLODProxyDesc::ShouldUpdateDesc

Source/Runtime/Engine/Private/HLOD/HLODProxyDesc.cpp, строка 176 · function

```
bool UHLODProxyDesc::ShouldUpdateDesc(const ALODActor * InLODActor) const
```

AST · строки 176–289

```
178 Объявляет — TArray<FName> LocalSubActors;
179 Объявляет — TArray<TSoftObjectPtr<UHLODProxyDesc>> LocalSubHLODDescs;
181 Вызывает LocalSubActors.Reset(InLODActor->SubActors.Num())
182 Перебор — for (AActor* SubActor : InLODActor->SubActors)
184   Если (ALODActor* SubLODActor = Cast<ALODActor>(SubActor))
186     Вызывает check(SubLODActor->ProxyDesc)
187     Вызывает LocalSubHLODDescs.Emplace(SubLODActor->ProxyDesc)
189   Иначе
189     Если (SubActor)
191       Вызывает LocalSubActors.Emplace(SubActor->GetFName())
196 Вызывает LocalSubActors.Sort(FNameLexicalLess())
197 Вызывает LocalSubHLODDescs.Sort(FSoftObjectPtrLexicalLess())
199 Если (LocalSubActors != SubActors)
201   Возвращает true
204 Если (LocalSubHLODDescs != SubHLODDescs)
206   Возвращает true
209 Объявляет — UStaticMesh* LocalStaticMesh = InLODActor->StaticMeshComponent ? ToRawPtr(InLODActor->StaticMeshComponent->GetStaticMesh()) : nullptr;
210 Если (StaticMesh != LocalStaticMesh)
212   Возвращает true
215 Объявляет — TArray<FHLODISMComponentDesc> LocalISMComponentsDesc;
216 Объявляет — const TMap<FHLODInstancingKey, TObjectPtr<UInstancedStaticMeshComponent>>& ISMComponents = InLODActor->InstancedStaticMeshComponents;
217 Вызывает LocalISMComponentsDesc.Reset(ISMComponents.Num())
218 Перебор — for (auto const& Pair : ISMComponents)
220   Если (Pair.Key.IsValid())
222     Вызывает LocalISMComponentsDesc.Emplace(Pair.Value)
226 Если (LocalISMComponentsDesc != ISMComponentsDesc)
228   Возвращает true
231 Если (LODDrawDistance != InLODActor->GetDrawDistance())
233   Возвращает true
236 Если (bOverrideMaterialMergeSettings != InLODActor->bOverrideMaterialMergeSettings)
238   Возвращает true
241 Если (MaterialSettings != InLODActor->MaterialSettings)
243   Возвращает true
246 Если (bOverrideTransitionScreenSize != InLODActor->bOverrideTransitionScreenSize)
248   Возвращает true
251 Если (TransitionScreenSize != InLODActor->TransitionScreenSize)
253   Возвращает true
256 Если (bOverrideScreenSize != InLODActor->bOverrideScreenSize)
258   Возвращает true
261 Если (ScreenSize != InLODActor->ScreenSize)
263   Возвращает true
266 Если (LODLevel != InLODActor->LODLevel)
268   Возвращает true
271 Если (LODActorTag != InLODActor->LODActorTag)
273   Возвращает true
276 Объявляет — FVector LODActorLocation = RemoveStreamingLevelTransform(InLODActor->GetLevel(), FTransform(InLODActor->GetActorLocation())).GetTranslation();
277 Объявляет — const float Tolerance = 0.1f;
278 Если (!Location.Equals(LODActorLocation, Tolerance))
280   Возвращает true
283 Если (!HLODBakingTransform.Equals(InLODActor->GetWorldSettings()->HLODBakingTransform))
285   Возвращает true
288 Возвращает false
```

<a id="sym-1328764"></a>

## UHLODProxyDesc::SpawnLODActor

Source/Runtime/Engine/Private/HLOD/HLODProxyDesc.cpp, строка 291 · function

```
ALODActor * UHLODProxyDesc::SpawnLODActor(ULevel * InLevel) const
```

AST · строки 291–410

```
293 Объявляет — const bool bWasWorldPackageDirty = InLevel->GetOutermost()->IsDirty();
295 Объявляет — FActorSpawnParameters ActorSpawnParameters;
296 Записывает в ActorSpawnParameters.Name значение MakeUniqueObjectName(InLevel, ALODActor::StaticClass())
297 Записывает в ActorSpawnParameters.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
298 Записывает в ActorSpawnParameters.OverrideLevel значение InLevel
299 Записывает в ActorSpawnParameters.bHideFromSceneOutliner значение true
300 Записывает в ActorSpawnParameters.ObjectFlags значение EObjectFlags::RF_Transient | EObjectFlags::RF_DuplicateTransient
302 Объявляет — FTransform ActorTransform(Location);
306 Если (InLevel->bAlreadyMovedActors)
308   Объявляет — ULevelStreaming* StreamingLevel = FLevelUtils::FindStreamingLevel(InLevel);
309   Если (StreamingLevel)
311     Записывает в ActorTransform значение ActorTransform * StreamingLevel->LevelTransform
315 Объявляет — ALODActor* LODActor = InLevel->GetWorld()->SpawnActor<ALODActor>(ALODActor::StaticClass(), ActorTransform, ActorSpawnParameters);
316 Если (!LODActor)
318   Возвращает nullptr
321 Вызывает LODActor->SetStaticMesh(StaticMesh)
323 Перебор — for (const FHLODISMComponentDesc& ISMComponentDesc : ISMComponentsDesc)
325   Объявляет — UStaticMesh* ISMStaticMesh = ISMComponentDesc.StaticMesh;
326   Объявляет — UMaterialInterface* ISMMaterial = ISMComponentDesc.Material;
328   Если (!ISMStaticMesh || !ISMMaterial || ISMComponentDesc.Instances.IsEmpty())
330     Переходит к следующей итерации — continue;
333   Если (UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(ISMMaterial))
335     Записывает в ISMMaterial значение DuplicateObject<UMaterialInstanceDynamic>(MID, LODActor)
339   Объявляет — const bool bTransformInstances = !ActorTransform.Equals(FTransform::Identity);
340   Если (bTransformInstances)
342     Объявляет — TArray<FTransform> Transforms = ISMComponentDesc.Instances;
343     Перебор — for (FTransform& Transform : Transforms)
345       Обновляет Transform операцией *= с ActorTransform
348     Вызывает LODActor->AddInstances(ISMStaticMesh, ISMMaterial, Transforms, ISMComponentDesc.InstancesCustomPrimitiveData)
350   Иначе
352     Вызывает LODActor->AddInstances(ISMStaticMesh, ISMMaterial, ISMComponentDesc.Instances, ISMComponentDesc.InstancesCustomPrimitiveData)
356 Вызывает LODActor->SetDrawDistance(LODDrawDistance)
357 Записывает в LODActor->bOverrideMaterialMergeSettings значение bOverrideMaterialMergeSettings
358 Записывает в LODActor->MaterialSettings значение MaterialSettings
359 Записывает в LODActor->bOverrideTransitionScreenSize значение bOverrideTransitionScreenSize
360 Записывает в LODActor->TransitionScreenSize значение TransitionScreenSize
361 Записывает в LODActor->bOverrideScreenSize значение bOverrideScreenSize
362 Записывает в LODActor->ScreenSize значение ScreenSize
363 Записывает в LODActor->Key значение Key
364 Записывает в LODActor->LODLevel значение LODLevel
365 Записывает в LODActor->LODActorTag значение LODActorTag
367 Записывает в LODActor->CachedNumHLODLevels значение InLevel->GetWorldSettings()->GetNumHierarchicalLODLevels()
369 Объявляет — TArray<AActor*> SubActorsToAdd;
370 Вызывает SubActorsToAdd.Reset(SubActors.Num())
373 Перебор — for (AActor* Actor : InLevel->Actors)
375   Если (ALODActor* SubLODActor = Cast<ALODActor>(Actor))
377     Если (SubLODActor->ProxyDesc && SubHLODDescs.Contains(TSoftObjectPtr<UHLODProxyDesc>(SubLODActor->ProxyDesc.Get())))
379       Вызывает check(SubLODActor != LODActor)
380       Вызывает SubActorsToAdd.Add(SubLODActor)
386 Вызывает Algo::Transform(SubActors, SubActorsToAdd, [InLevel, LODActor](const FName& ActorName) { AActor* Actor = FindObjectFast<AActor>(InLevel, ActorName); check(Actor != LODActor); return Actor; })
394 Вызывает SubActorsToAdd.RemoveAll([](AActor* Actor) { return Actor == nullptr; })
396 Вызывает LODActor->AddSubActors(SubActorsToAdd)
398 Записывает в LODActor->ProxyDesc значение const_cast<UHLODProxyDesc*>(this)
399 Записывает в LODActor->bBuiltFromHLODDesc значение true
402 Если (!bWasWorldPackageDirty)
404   Вызывает InLevel->GetOutermost()->SetDirtyFlag(false)
407 Записывает в LODActor->GetWorldSettings()->HLODBakingTransform значение HLODBakingTransform
409 Возвращает LODActor
```

<a id="sym-1328765"></a>

## UHLODProxyDesc::SpawnLODActor::__anona03fd2b60102

Source/Runtime/Engine/Private/HLOD/HLODProxyDesc.cpp, строка 387 · function

```
UHLODProxyDesc::SpawnLODActor::__anona03fd2b60102(const FName& ActorName)
```

Лямбда AST · строки 387–391

```
386 Захват лямбды — [InLevel, LODActor]
388 Объявляет — AActor* Actor = FindObjectFast<AActor>(InLevel, ActorName);
389 Вызывает check(Actor != LODActor)
390 Возвращает Actor
```

<a id="sym-1328766"></a>

## UHLODProxyDesc::SpawnLODActor::__anona03fd2b60202

Source/Runtime/Engine/Private/HLOD/HLODProxyDesc.cpp, строка 394 · function

```
UHLODProxyDesc::SpawnLODActor::__anona03fd2b60202(AActor* Actor)
```

Лямбда AST · строки 394–394

```
394 Захват лямбды — []
394 Возвращает Actor == nullptr
```

<a id="sym-1328767"></a>

## FHLODProxyMesh::FHLODProxyMesh

Source/Runtime/Engine/Private/HLOD/HLODProxyMesh.cpp, строка 8 · function

```
FHLODProxyMesh::FHLODProxyMesh()
```

AST · строки 8–11

```
9 Инициализирует — : StaticMesh(nullptr)
10 Пустое тело функции.
```

<a id="sym-1328768"></a>

## FHLODProxyMesh::FHLODProxyMesh

Source/Runtime/Engine/Private/HLOD/HLODProxyMesh.cpp, строка 14 · function

```
FHLODProxyMesh::FHLODProxyMesh(ALODActor * InLODActor,UStaticMesh * InStaticMesh,const FName & InKey)
```

AST · строки 14–19

```
15 Инициализирует — : LODActor(InLODActor) , StaticMesh(InStaticMesh) , Key(InKey)
18 Пустое тело функции.
```

<a id="sym-1328769"></a>

## FHLODProxyMesh::FHLODProxyMesh

Source/Runtime/Engine/Private/HLOD/HLODProxyMesh.cpp, строка 21 · function

```
FHLODProxyMesh::FHLODProxyMesh(UStaticMesh * InStaticMesh,const FName & InKey)
```

AST · строки 21–25

```
22 Инициализирует — : StaticMesh(InStaticMesh) , Key(InKey)
24 Пустое тело функции.
```

<a id="sym-1328770"></a>

## FHLODProxyMesh::operator ==

Source/Runtime/Engine/Private/HLOD/HLODProxyMesh.cpp, строка 27 · function

```
bool FHLODProxyMesh::operator ==(const FHLODProxyMesh & InHLODProxyMesh) const
```

AST · строки 27–32

```
29 Возвращает LODActor == InHLODProxyMesh.LODActor && StaticMesh == InHLODProxyMesh.StaticMesh && Key == InHLODProxyMesh.Key
```

<a id="sym-1328771"></a>

## FHLODProxyMesh::GetStaticMesh

Source/Runtime/Engine/Private/HLOD/HLODProxyMesh.cpp, строка 35 · function

```
const UStaticMesh * FHLODProxyMesh::GetStaticMesh() const
```

AST · строки 35–38

```
37 Возвращает StaticMesh
```

<a id="sym-1328772"></a>

## FHLODProxyMesh::GetLODActor

Source/Runtime/Engine/Private/HLOD/HLODProxyMesh.cpp, строка 40 · function

```
const TLazyObjectPtr<ALODActor> & FHLODProxyMesh::GetLODActor() const
```

Границы Ctags · строки 40–43

```
42 Возвращает LODActor
```

<a id="sym-1328773"></a>

## FHLODProxyMesh::GetKey

Source/Runtime/Engine/Private/HLOD/HLODProxyMesh.cpp, строка 45 · function

```
const FName & FHLODProxyMesh::GetKey() const
```

Границы Ctags · строки 45–48

```
47 Возвращает Key
```

<a id="sym-1328774"></a>

## FHierarchicalSimplification::FHierarchicalSimplification

Source/Runtime/Engine/Private/HLOD/HLODSetup.cpp, строка 9 · function

```
FHierarchicalSimplification::FHierarchicalSimplification()
```

AST · строки 9–25

```
10 Инициализирует — : TransitionScreenSize(0.315f) , OverrideDrawDistance(10000) , bUseOverrideDrawDistance(false) , bAllowSpecificExclusion(false) , bOnlyGenerateClustersForVolumes(false) , bReusePreviousLevelClusters(false) , SimplificationMethod(EHierarchicalSimplificationMethod::Merge) , DesiredBoundRadius(2000) , DesiredFillingPercentage(50) , MinNumberOfActorsToBuild(2)
21 Записывает в MergeSetting.bMergeMaterials значение true
22 Записывает в MergeSetting.bGenerateLightMapUV значение true
23 Записывает в ProxySetting.MaterialSettings.MaterialMergeType значение EMaterialMergeType::MaterialMergeType_Simplygon
24 Записывает в ProxySetting.bCreateCollision значение false
```

<a id="sym-1328775"></a>

## FHierarchicalSimplification::Serialize

Source/Runtime/Engine/Private/HLOD/HLODSetup.cpp, строка 29 · function

```
bool FHierarchicalSimplification::Serialize(FArchive & Ar)
```

AST · строки 29–35

```
31 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
34 Возвращает false
```

<a id="sym-1328776"></a>

## FHierarchicalSimplification::PostSerialize

Source/Runtime/Engine/Private/HLOD/HLODSetup.cpp, строка 37 · function

```
void FHierarchicalSimplification::PostSerialize(const FArchive & Ar)
```

AST · строки 37–46

```
39 Если (Ar.IsLoading())
41   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::HierarchicalSimplificationMethodEnumAdded)
43     Записывает в SimplificationMethod значение bSimplifyMesh_DEPRECATED ? EHierarchicalSimplificationMethod::Simplify : EHierarchicalSimplificationMethod::Merge
```

<a id="sym-1328777"></a>

## FHierarchicalSimplification::GetSimplificationMethodMaterialSettings

Source/Runtime/Engine/Private/HLOD/HLODSetup.cpp, строка 50 · function

```
FMaterialProxySettings * FHierarchicalSimplification::GetSimplificationMethodMaterialSettings()
```

AST · строки 50–65

```
52 Выбор ветви — switch (SimplificationMethod)
54   Ветка EHierarchicalSimplificationMethod::Merge
55     Возвращает &MergeSetting.MaterialSettings
57   Ветка EHierarchicalSimplificationMethod::Simplify
58     Возвращает &ProxySetting.MaterialSettings
60   Ветка EHierarchicalSimplificationMethod::Approximate
61     Возвращает &ApproximateSettings.MaterialSettings
64 Возвращает nullptr
```

<a id="sym-1328778"></a>

## UHierarchicalLODSetup::UHierarchicalLODSetup

Source/Runtime/Engine/Private/HLOD/HLODSetup.cpp, строка 67 · function

```
UHierarchicalLODSetup::UHierarchicalLODSetup()
```

AST · строки 67–71

```
69 Вызывает HierarchicalLODSetup.AddDefaulted()
70 Записывает в OverrideBaseMaterial значение nullptr
```

<a id="sym-1328779"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHLODProxy,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1328780"></a>

## UHLODProxy::SetMap

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 38 · function

```
void UHLODProxy::SetMap(const UWorld * InMap)
```

AST · строки 38–41

```
40 Записывает в OwningMap значение const_cast<UWorld*>(InMap)
```

<a id="sym-1328781"></a>

## UHLODProxy::GetMap

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 43 · function

```
TSoftObjectPtr<UWorld> UHLODProxy::GetMap() const
```

AST · строки 43–46

```
45 Возвращает OwningMap
```

<a id="sym-1328782"></a>

## UHLODProxy::AddLODActor

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 48 · function

```
UHLODProxyDesc * UHLODProxy::AddLODActor(ALODActor * InLODActor)
```

AST · строки 48–65

```
50 Вызывает check(InLODActor->ProxyDesc == nullptr)
53 Объявляет — UHLODProxyDesc* HLODProxyDesc = NewObject<UHLODProxyDesc>(this);
54 Вызывает HLODProxyDesc->UpdateFromLODActor(InLODActor)
56 Записывает в InLODActor->Proxy значение this
57 Записывает в InLODActor->ProxyDesc значение HLODProxyDesc
58 Записывает в InLODActor->bBuiltFromHLODDesc значение true
60 Вызывает HLODActors.Emplace(HLODProxyDesc)
62 Вызывает MarkPackageDirty()
64 Возвращает HLODProxyDesc
```

<a id="sym-1328783"></a>

## UHLODProxy::AddMesh

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 67 · function

```
void UHLODProxy::AddMesh(ALODActor * InLODActor,UStaticMesh * InStaticMesh,const FName & InKey)
```

AST · строки 67–83

```
71 Если (GetDefault<UHierarchicalLODSettings>()->bSaveLODActorsToHLODPackages && HLODActors.Contains(InLODActor->ProxyDesc))
73   Вызывает check(InLODActor->Proxy == this)
74   Записывает в HLODActors[InLODActor->ProxyDesc] значение FHLODProxyMesh(InStaticMesh, InKey)
75   Вызывает InLODActor->UpdateProxyDesc()
77 Иначе
79   Записывает в InLODActor->Proxy значение this
80   Объявляет — FHLODProxyMesh NewProxyMesh(InLODActor, InStaticMesh, InKey);
81   Вызывает ProxyMeshes.AddUnique(NewProxyMesh)
```

<a id="sym-1328784"></a>

## UHLODProxy::Clean

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 85 · function

```
void UHLODProxy::Clean()
```

AST · строки 85–142

```
88 Вызывает check(OwningMap.IsNull() || OwningMap.ToSoftObjectPath().ResolveObject() != nullptr)
91 Объявляет — int32 NumRemoved = ProxyMeshes.RemoveAll([this](const FHLODProxyMesh& InProxyMesh) { TLazyObjectPtr<ALODActor> LODActor = InProxyMesh.GetLODActor(); bool bRemoveEntry = false; // Invalid actor means that it has been deleted so we shouldnt hold onto its data if(!LODActor.IsValid()) { bRemoveEntry = true; } else if(LODActor.Get()->Proxy == nullptr) { // No proxy means we are also invalid bRemoveEntry = true; } else if(!LODActor.Get()->Proxy->ContainsDataForActor(LODActor.Get())) { // actor and proxy are valid, but key differs (unbuilt) bRemoveEntry = true; } if (bRemoveEntry) { RemoveAssets(InProxyMesh); } return bRemoveEntry; });
122 Если (GetDefault<UHierarchicalLODSettings>()->bSaveLODActorsToHLODPackages)
124   Объявляет — UWorld* World = Cast<UWorld>(OwningMap.ToSoftObjectPath().ResolveObject());
127   Если (World && World->PersistentLevel->bIsVisible)
129     Вызывает UpdateHLODDescs(World->PersistentLevel)
132 Иначе
132   Если (HLODActors.Num() > 0)
134     Цикл — for (auto ItHLODActor = HLODActors.CreateIterator(); ItHLODActor; ++ItHLODActor)
136       Вызывает RemoveAssets(ItHLODActor.Value())
139     Вызывает HLODActors.Empty()
140     Вызывает Modify()
```

<a id="sym-1328785"></a>

## UHLODProxy::Clean::__anond3c17b610102

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 92 · function

```
UHLODProxy::Clean::__anond3c17b610102(const FHLODProxyMesh& InProxyMesh)
```

Лямбда AST · строки 92–119

```
91 Захват лямбды — [this]
93 Объявляет — TLazyObjectPtr<ALODActor> LODActor = InProxyMesh.GetLODActor();
95 Объявляет — bool bRemoveEntry = false;
98 Если (!LODActor.IsValid())
100   Записывает в bRemoveEntry значение true
102 Иначе
102   Если (LODActor.Get()->Proxy == nullptr)
105     Записывает в bRemoveEntry значение true
107   Иначе
107     Если (!LODActor.Get()->Proxy->ContainsDataForActor(LODActor.Get()))
110       Записывает в bRemoveEntry значение true
113 Если (bRemoveEntry)
115   Вызывает RemoveAssets(InProxyMesh)
118 Возвращает bRemoveEntry
```

<a id="sym-1328786"></a>

## UHLODProxy::IsEmpty

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 144 · function

```
bool UHLODProxy::IsEmpty() const
```

AST · строки 144–147

```
146 Возвращает HLODActors.Num() == 0 && ProxyMeshes.Num() == 0
```

<a id="sym-1328787"></a>

## UHLODProxy::DeletePackage

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 149 · function

```
void UHLODProxy::DeletePackage()
```

AST · строки 149–167

```
151 Объявляет — UPackage* Package = GetOutermost();
154 Объявляет — TArray<UObject*> ObjectsToDestroy;
155 Вызывает ForEachObjectWithOuter(Package, [&ObjectsToDestroy](UObject* InObject) { ObjectsToDestroy.Add(InObject); })
161 Перебор — for (UObject* ObjectToDestroy : ObjectsToDestroy)
163   Вызывает DestroyObject(ObjectToDestroy)
166 Вызывает ObjectTools::DeleteObjectsUnchecked({ Package })
```

<a id="sym-1328788"></a>

## UHLODProxy::DeletePackage::__anond3c17b610202

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 156 · function

```
UHLODProxy::DeletePackage::__anond3c17b610202(UObject* InObject)
```

Лямбда AST · строки 156–158

```
155 Захват лямбды — [&ObjectsToDestroy]
157 Вызывает ObjectsToDestroy.Add(InObject)
```

<a id="sym-1328789"></a>

## UHLODProxy::PreSave

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 169 · function

```
void UHLODProxy::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 169–199

```
171 Вызывает Super::PreSave(ObjectSaveContext)
173 Если (!OwningMap.IsValid())
175   Завершает вызов без значения
180 Если (!ObjectSaveContext.IsCooking())
182   Если (GetDefault<UHierarchicalLODSettings>()->bSaveLODActorsToHLODPackages)
184     Если (UWorld* World = Cast<UWorld>(OwningMap.ToSoftObjectPath().ResolveObject()))
186       Перебор — for (AActor* Actor : World->PersistentLevel->Actors)
188         Если (ALODActor* LODActor = Cast<ALODActor>(Actor))
190           Если (LODActor->ProxyDesc && LODActor->ProxyDesc->GetOutermost() == GetOutermost())
192             Записывает в LODActor->ProxyDesc->Key значение UHLODProxy::GenerateKeyForActor(LODActor)
```

<a id="sym-1328790"></a>

## UHLODProxy::UpdateHLODDescs

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 201 · function

```
void UHLODProxy::UpdateHLODDescs(const ULevel * InLevel)
```

AST · строки 201–235

```
204 Объявляет — TMap<const UHLODProxyDesc*, ALODActor*> LODActors;
205 Перебор — for (AActor* Actor : InLevel->Actors)
207   Если (ALODActor* LODActor = Cast<ALODActor>(Actor))
209     Если (LODActor->ProxyDesc && LODActor->ProxyDesc->GetOutermost() == GetOutermost())
211       Вызывает LODActors.Emplace(LODActor->ProxyDesc, LODActor)
218 Цикл — for (auto ItHLODActor = HLODActors.CreateIterator(); ItHLODActor; ++ItHLODActor)
220   Объявляет — UHLODProxyDesc* HLODProxyDesc = ItHLODActor.Key();
221   Объявляет — ALODActor** LODActor = LODActors.Find(HLODProxyDesc);
222   Если (LODActor)
224     Вызывает HLODProxyDesc->UpdateFromLODActor(*LODActor)
226   Иначе
229     Вызывает RemoveAssets(ItHLODActor.Value())
231     Вызывает Modify()
232     Вызывает ItHLODActor.RemoveCurrent()
```

<a id="sym-1328791"></a>

## UHLODProxy::FindFirstActor

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 237 · function

```
const AActor * UHLODProxy::FindFirstActor(const ALODActor * LODActor)
```

AST · строки 237–278

```
239 Объявляет — auto RecursiveFindFirstActor = [&](const ALODActor* InLODActor) { const AActor* FirstActor = InLODActor->SubActors.IsValidIndex(0) ? ToRawPtr(InLODActor->SubActors[0]) : nullptr; while (FirstActor != nullptr && FirstActor->IsA<ALODActor>()) { const ALODActor* SubLODActor = Cast<ALODActor>(FirstActor); if (SubLODActor) { FirstActor = SubLODActor->SubActors.IsValidIndex(0) ? ToRawPtr(SubLODActor->SubActors[0]) : nullptr; } else { // Unable to find a valid actor FirstActor = nullptr; } } return FirstActor; };
259 Объявляет — const AActor* FirstValidActor = nullptr;
261 Цикл — for (int32 Index = 0; Index < LODActor->SubActors.Num(); ++Index)
263   Объявляет — const AActor* SubActor = LODActor->SubActors[Index];
265   Если (const ALODActor* SubLODActor = Cast<ALODActor>(SubActor))
267     Записывает в SubActor значение RecursiveFindFirstActor(SubLODActor)
270   Если (SubActor != nullptr)
272     Записывает в FirstValidActor значение SubActor
273     Выходит из ближайшего цикла или switch — break;
277 Возвращает FirstValidActor
```

<a id="sym-1328792"></a>

## UHLODProxy::FindFirstActor::__anond3c17b610302

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 240 · function

```
UHLODProxy::FindFirstActor::__anond3c17b610302(const ALODActor* InLODActor)
```

Лямбда AST · строки 240–256

```
239 Захват лямбды — [&]
241 Объявляет — const AActor* FirstActor = InLODActor->SubActors.IsValidIndex(0) ? ToRawPtr(InLODActor->SubActors[0]) : nullptr;
242 Цикл с условием — while (FirstActor != nullptr && FirstActor->IsA<ALODActor>())
244   Объявляет — const ALODActor* SubLODActor = Cast<ALODActor>(FirstActor);
245   Если (SubLODActor)
247     Записывает в FirstActor значение SubLODActor->SubActors.IsValidIndex(0) ? ToRawPtr(SubLODActor->SubActors[0]) : nullptr
249   Иначе
252     Записывает в FirstActor значение nullptr
255 Возвращает FirstActor
```

<a id="sym-1328793"></a>

## UHLODProxy::ExtractStaticMeshComponentsFromLODActor

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 280 · function

```
void UHLODProxy::ExtractStaticMeshComponentsFromLODActor(const ALODActor * LODActor,TArray<UStaticMeshComponent * > & InOutComponents)
```

AST · строки 280–301

```
282 Вызывает check(LODActor)
284 Перебор — for (const AActor* ChildActor : LODActor->SubActors)
286   Если (ChildActor)
288     Объявляет — TArray<UStaticMeshComponent*> ChildComponents;
289     Если (ChildActor->IsA<ALODActor>())
291       Вызывает ExtractStaticMeshComponentsFromLODActor(Cast<ALODActor>(ChildActor), ChildComponents)
293     Иначе
295       Вызывает ChildActor->GetComponents(ChildComponents)
298     Вызывает InOutComponents.Append(ChildComponents)
```

<a id="sym-1328794"></a>

## UHLODProxy::ExtractComponents

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 303 · function

```
void UHLODProxy::ExtractComponents(const ALODActor * LODActor,TArray<UPrimitiveComponent * > & InOutComponents)
```

AST · строки 303–330

```
305 Вызывает check(LODActor)
307 Перебор — for (const AActor* Actor : LODActor->SubActors)
309   Если (Actor)
311     Объявляет — TArray<UStaticMeshComponent*> Components;
313     Если (Actor->IsA<ALODActor>())
315       Вызывает ExtractStaticMeshComponentsFromLODActor(Cast<ALODActor>(Actor), Components)
317     Иначе
319       Вызывает Actor->GetComponents(Components)
322     Вызывает Components.RemoveAll([&](UStaticMeshComponent* Val) { return Val->GetStaticMesh() == nullptr || !Val->ShouldGenerateAutoLOD(LODActor->LODLevel - 1); })
327     Вызывает InOutComponents.Append(Components)
```

<a id="sym-1328795"></a>

## UHLODProxy::ExtractComponents::__anond3c17b610402

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 323 · function

```
UHLODProxy::ExtractComponents::__anond3c17b610402(UStaticMeshComponent* Val)
```

Лямбда AST · строки 323–325

```
322 Захват лямбды — [&]
324 Возвращает Val->GetStaticMesh() == nullptr || !Val->ShouldGenerateAutoLOD(LODActor->LODLevel - 1)
```

<a id="sym-1328796"></a>

## UHLODProxy::GetCRC

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 332 · function

```
uint32 UHLODProxy::GetCRC(UMaterialInterface * InMaterialInterface,uint32 InCRC)
```

AST · строки 332–356

```
334 Объявляет — FArchiveCrc32 Ar(InCRC);
336 Объявляет — UMaterialInterface* MaterialInterface = InMaterialInterface;
337 Цикл с условием — while(MaterialInterface)
340   Если (UMaterialInstance* MI = Cast<UMaterialInstance>(MaterialInterface))
342     Если (UMaterialInstanceConstant* MIC = Cast<UMaterialInstanceConstant>(MI))
344       Операция — Ar << MIC->ParameterStateId
346     Записывает в MaterialInterface значение MI->Parent
348   Иначе
348     Если (UMaterial* Material = Cast<UMaterial>(MaterialInterface))
350       Операция — Ar << Material->StateId
351       Записывает в MaterialInterface значение nullptr
355 Возвращает Ar.GetCrc()
```

<a id="sym-1328797"></a>

## UHLODProxy::GetCRC

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 358 · function

```
uint32 UHLODProxy::GetCRC(UTexture * InTexture,uint32 InCRC)
```

AST · строки 358–384

```
361 Если (InTexture->GetRunningPlatformData() != nullptr)
363   Объявляет — FTexturePlatformData* PlatformData = *InTexture->GetRunningPlatformData();
364   Если (PlatformData != nullptr)
366     Если (const FString* KeyString = PlatformData->DerivedDataKey.TryGet<FString>())
368       Возвращает FCrc::StrCrc32(**KeyString, InCRC)
370     Иначе
370       Если (const UE::DerivedData::FCacheKeyProxy* KeyProxy = PlatformData->DerivedDataKey.TryGet<UE::DerivedData::FCacheKeyProxy>())
372         Объявляет — const UE::DerivedData::FCacheKey* Key = KeyProxy->AsCacheKey();
373         Объявляет — FAnsiStringView BucketStringView = Key->Bucket.ToString();
374         Объявляет — FArchiveCrc32 Ar(InCRC);
375         Вызывает Ar.Serialize(const_cast<ANSICHAR*>(BucketStringView.GetData()), BucketStringView.Len())
376         Вызывает Ar.Serialize(const_cast<FIoHash*>(&Key->Hash), sizeof(FIoHash))
377         Возвращает Ar.GetCrc()
383 Возвращает FCrc::StrCrc32(*InTexture->GetPathName(), InCRC)
```

<a id="sym-1328798"></a>

## UHLODProxy::GetCRC

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 386 · function

```
uint32 UHLODProxy::GetCRC(UStaticMesh * InStaticMesh,uint32 InCRC,bool bInConsiderPhysicData)
```

AST · строки 386–407

```
388 Объявляет — FArchiveCrc32 Ar(InCRC);
391 Объявляет — FString DerivedDataKey = InStaticMesh->GetRenderData() ? InStaticMesh->GetRenderData()->DerivedDataKey : InStaticMesh->GetPathName();
392 Операция — Ar << DerivedDataKey
394 Объявляет — int32 LightMapCoordinateIndex = InStaticMesh->GetLightMapCoordinateIndex();
395 Операция — Ar << LightMapCoordinateIndex
397 Если (bInConsiderPhysicData)
399   Если (UBodySetup* BodySetup = InStaticMesh->GetBodySetup())
402     Операция — Ar << InStaticMesh->GetBodySetup()->BodySetupGuid
406 Возвращает Ar.GetCrc()
```

<a id="sym-1328799"></a>

## AppendRoundedTransform

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 409 · function

```
void AppendRoundedTransform(const FRotator & ComponentRotation,const FVector & ComponentLocation,const FVector & ComponentScale,FArchive & Ar)
```

AST · строки 409–423

```
412 Объявляет — FIntVector Location(FMath::RoundToInt(ComponentLocation.X), FMath::RoundToInt(ComponentLocation.Y), FMath::RoundToInt(ComponentLocation.Z));
413 Операция — Ar << Location
415 Объявляет — FRotator Rotator(ComponentRotation.GetDenormalized());
416 Объявляет — const int32 MAX_DEGREES = 360;
417 Объявляет — FIntVector Rotation(FMath::RoundToInt(Rotator.Pitch) % MAX_DEGREES, FMath::RoundToInt(Rotator.Yaw) % MAX_DEGREES, FMath::RoundToInt(Rotator.Roll) % MAX_DEGREES);
418 Операция — Ar << Rotation
420 Объявляет — const float SCALE_FACTOR = 100;
421 Объявляет — FIntVector Scale(FMath::RoundToInt(ComponentScale.X * SCALE_FACTOR), FMath::RoundToInt(ComponentScale.Y * SCALE_FACTOR), FMath::RoundToInt(ComponentScale.Z * SCALE_FACTOR));
422 Операция — Ar << Scale
```

<a id="sym-1328800"></a>

## AppendRoundedTransform

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 425 · function

```
void AppendRoundedTransform(const FTransform & InTransform,FArchive & Ar)
```

AST · строки 425–428

```
427 Вызывает AppendRoundedTransform(InTransform.Rotator(), InTransform.GetLocation(), InTransform.GetScale3D(), Ar)
```

<a id="sym-1328801"></a>

## UHLODProxy::GetCRC

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 430 · function

```
uint32 UHLODProxy::GetCRC(const FTransform & InTransform,uint32 InCRC)
```

AST · строки 430–435

```
432 Объявляет — FArchiveCrc32 Ar(InCRC);
433 Вызывает AppendRoundedTransform(InTransform, Ar)
434 Возвращает Ar.GetCrc()
```

<a id="sym-1328802"></a>

## UHLODProxy::GetCRC

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 437 · function

```
uint32 UHLODProxy::GetCRC(UStaticMeshComponent * InComponent,uint32 InCRC,const FTransform & TransformComponents)
```

AST · строки 437–521

```
439 Объявляет — FArchiveCrc32 Ar(InCRC);
441 Объявляет — FVector ComponentLocation = InComponent->GetComponentLocation();
442 Объявляет — FRotator ComponentRotation = InComponent->GetComponentRotation();
443 Объявляет — FVector ComponentScale = InComponent->GetComponentScale();
445 Записывает в ComponentLocation значение TransformComponents.TransformPosition(ComponentLocation)
446 Записывает в ComponentRotation значение TransformComponents.TransformRotation(ComponentRotation.Quaternion()).Rotator()
447 Вызывает AppendRoundedTransform(ComponentRotation, ComponentLocation, ComponentScale, Ar)
448 Вызывает UE_LOGF(LogHLODProxy, VeryVerbose, "         - Transform = %x", Ar.GetCrc())
451 Операция — Ar << InComponent->ForcedLodModel
452 Вызывает UE_LOGF(LogHLODProxy, VeryVerbose, "         - ForcedLodModel = %x", Ar.GetCrc())
454 Операция — Ar << InComponent->HLODBatchingPolicy
455 Вызывает UE_LOGF(LogHLODProxy, VeryVerbose, "         - HLODBatchingPolicy = %x", Ar.GetCrc())
457 Объявляет — bool bCastShadow = InComponent->CastShadow;
458 Операция — Ar << bCastShadow
459 Вызывает UE_LOGF(LogHLODProxy, VeryVerbose, "         - bCastShadow = %x", Ar.GetCrc())
461 Объявляет — bool bCastStaticShadow = InComponent->bCastStaticShadow;
462 Операция — Ar << bCastStaticShadow
463 Вызывает UE_LOGF(LogHLODProxy, VeryVerbose, "         - bCastStaticShadow = %x", Ar.GetCrc())
465 Объявляет — bool bCastDynamicShadow = InComponent->bCastDynamicShadow;
466 Операция — Ar << bCastDynamicShadow
467 Вызывает UE_LOGF(LogHLODProxy, VeryVerbose, "         - bCastDynamicShadow = %x", Ar.GetCrc())
469 Объявляет — bool bCastFarShadow = InComponent->bCastFarShadow;
470 Операция — Ar << bCastFarShadow
471 Вызывает UE_LOGF(LogHLODProxy, VeryVerbose, "         - bCastFarShadow = %x", Ar.GetCrc())
473 Объявляет — int32 Width, Height;
474 Вызывает InComponent->GetLightMapResolution(Width, Height)
475 Операция — Ar << Width
476 Операция — Ar << Height
477 Вызывает UE_LOGF(LogHLODProxy, VeryVerbose, "         - LightMapResolution = %x", Ar.GetCrc())
479 Если (!InComponent->GetCustomPrimitiveData().Data.IsEmpty())
481   Операция — Ar << InComponent->GetCustomPrimitiveData()
482   Вызывает UE_LOGF(LogHLODProxy, VeryVerbose, "         - CustomPrimitiveData = %x", Ar.GetCrc())
486 Перебор — for(FStaticMeshComponentLODInfo& LODInfo : InComponent->LODData)
488   Если (LODInfo.OverrideVertexColors)
490     Вызывает Ar.Serialize((uint8*)LODInfo.OverrideVertexColors->GetVertexData(), LODInfo.OverrideVertexColors->GetNumVertices() * LODInfo.OverrideVertexColors->GetStride())
491     Вызывает UE_LOGF(LogHLODProxy, VeryVerbose, "         - OverrideVertexColors = %x", Ar.GetCrc())
496 Если (UInstancedStaticMeshComponent* ISMC = Cast<UInstancedStaticMeshComponent>(InComponent))
498   Перебор — for (const FInstancedStaticMeshInstanceData& InstanceData : ISMC->PerInstanceSMData)
500     Вызывает AppendRoundedTransform(FTransform(InstanceData.Transform), Ar)
501     Вызывает UE_LOGF(LogHLODProxy, VeryVerbose, "         - Instance Transform = %x", Ar.GetCrc())
504   Операция — Ar << ISMC->PerInstanceSMCustomData
505   Вызывает UE_LOGF(LogHLODProxy, VeryVerbose, "         - PerInstanceSMCustomData = %x", Ar.GetCrc())
507   Операция — Ar << ISMC->InstancingRandomSeed
508   Вызывает UE_LOGF(LogHLODProxy, VeryVerbose, "         - InstancingRandomSeed = %x", Ar.GetCrc())
510   Перебор — for (FInstancedStaticMeshRandomSeed& ISMCRandomSeed : ISMC->AdditionalRandomSeeds)
512     Операция — Ar << ISMCRandomSeed.StartInstanceIndex
513     Вызывает UE_LOGF(LogHLODProxy, VeryVerbose, "         - StartInstanceIndex = %x", Ar.GetCrc())
515     Операция — Ar << ISMCRandomSeed.RandomSeed
516     Вызывает UE_LOGF(LogHLODProxy, VeryVerbose, "         - RandomSeed = %x", Ar.GetCrc())
520 Возвращает Ar.GetCrc()
```

<a id="sym-1328803"></a>

## UHLODProxy::GenerateKeyForActor

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 526 · function

```
FName UHLODProxy::GenerateKeyForActor(const ALODActor * LODActor,bool bMustUndoLevelTransform)
```

AST · строки 526–694

```
528 Объявляет — FString Key = HLOD_PROXY_BASE_KEY;
530 Объявляет — UWorld* LODActorWorld = LODActor->GetLevel()->GetTypedOuter<UWorld>();
531 Объявляет — const TArray<FHierarchicalSimplification>& HierarchicalLODSetups = LODActorWorld->GetWorldSettings()->GetHierarchicalLODSetup();
534 Объявляет — bool bConsiderPhysicData = false;
535 Если (HierarchicalLODSetups.IsValidIndex(LODActor->LODLevel - 1))
537   Объявляет — const FHierarchicalSimplification& HLODSettings = HierarchicalLODSetups[LODActor->LODLevel - 1];
538   Выбор ветви — switch (HLODSettings.SimplificationMethod)
540     Ветка EHierarchicalSimplificationMethod::Simplify
541       Записывает в bConsiderPhysicData значение HLODSettings.ProxySetting.bCreateCollision
542       Выходит из ближайшего цикла или switch — break;
543     Ветка EHierarchicalSimplificationMethod::Merge
544       Записывает в bConsiderPhysicData значение HLODSettings.MergeSetting.bMergePhysicsData
545       Выходит из ближайшего цикла или switch — break;
546     Ветка default
547       Записывает в bConsiderPhysicData значение false
553 Объявляет — const UObject* Obj = LODActor->ProxyDesc ? ToRawPtr(Cast<const UObject>(LODActor->ProxyDesc)) : Cast<const UObject>(LODActor);
554 Объявляет — FUniqueObjectGuid ObjectGUID = FUniqueObjectGuid::GetOrCreateIDForObject(Obj);
555 Обновляет Key операцией += с TEXT("_")
556 Обновляет Key операцией += с ObjectGUID.GetGuid().ToString(EGuidFormats::Digits)
561 Объявляет — uint32 CRC = 0;
565 Объявляет — TArray<FHierarchicalSimplification>& BuildLODLevelSettings = LODActor->GetLevel()->GetWorldSettings()->GetHierarchicalLODSetup();
566 Если (BuildLODLevelSettings.IsValidIndex(LODActor->LODLevel - 1))
568   Объявляет — FArchiveCrc32 Ar(CRC);
569   Операция — Ar << BuildLODLevelSettings[LODActor->LODLevel - 1]
570   Записывает в CRC значение Ar.GetCrc()
575 Записывает в CRC значение GetCRC(LODActor->GetLevel()->GetWorldSettings()->HLODBakingTransform, CRC)
579 Если (LODActor->bOverrideScreenSize)
581   Записывает в CRC значение FCrc::MemCrc32(&LODActor->ScreenSize, sizeof(float), CRC)
587 Если (LODActor->bOverrideMaterialMergeSettings)
589   Объявляет — FArchiveCrc32 Ar(CRC);
590   Операция — Ar << const_cast<ALODActor*>(LODActor)->MaterialSettings
591   Записывает в CRC значение Ar.GetCrc()
595 Обновляет Key операцией += с TEXT("_")
596 Обновляет Key операцией += с BytesToHex((uint8*)&CRC, sizeof(uint32))
601 Объявляет — UMaterialInterface* BaseMaterial = LODActor->GetLevel()->GetWorldSettings()->GetHierarchicalLODBaseMaterial();
602 Объявляет — uint32 CRC = GetCRC(BaseMaterial);
603 Обновляет Key операцией += с TEXT("_")
604 Обновляет Key операцией += с BytesToHex((uint8*)&CRC, sizeof(uint32))
609 Объявляет — uint32 CRC = 0;
611 Объявляет — TArray<UPrimitiveComponent*> Components;
612 Вызывает ExtractComponents(LODActor, Components)
616 Объявляет — FTransform TransformComponents = FTransform::Identity;
617 Если (bMustUndoLevelTransform)
619   Объявляет — ULevelStreaming* SteamingLevel = FLevelUtils::FindStreamingLevel(LODActor->GetLevel());
620   Если (SteamingLevel)
622     Записывает в TransformComponents значение SteamingLevel->LevelTransform.Inverse()
627 Объявляет — TArray<uint32> ComponentsCRCs;
628 Перебор — for(UPrimitiveComponent* Component : Components)
630   Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component))
632     Объявляет — uint32 ComponentCRC = 0;
635     Записывает в ComponentCRC значение GetCRC(StaticMeshComponent, ComponentCRC, TransformComponents)
637     Если (UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh())
640       Записывает в ComponentCRC значение GetCRC(StaticMesh, ComponentCRC, bConsiderPhysicData)
643       Объявляет — const int32 NumMaterials = StaticMeshComponent->GetNumMaterials();
644       Цикл — for(int32 MaterialIndex = 0; MaterialIndex < NumMaterials; ++MaterialIndex)
646         Объявляет — UMaterialInterface* MaterialInterface = StaticMeshComponent->GetMaterial(MaterialIndex);
647         Если (MaterialInterface)
649           Записывает в ComponentCRC значение GetCRC(MaterialInterface, ComponentCRC)
651           Объявляет — TArray<UTexture*> Textures;
652           Вызывает MaterialInterface->GetUsedTextures(Textures)
653           Перебор — for (UTexture* Texture : Textures)
655             Записывает в ComponentCRC значение GetCRC(Texture, ComponentCRC)
661     Вызывает ComponentsCRCs.Add(ComponentCRC)
666 Вызывает ComponentsCRCs.Sort()
669 Перебор — for (uint32 ComponentCRC : ComponentsCRCs)
671   Записывает в CRC значение HashCombineFast(CRC, ComponentCRC)
674 Обновляет Key операцией += с TEXT("_")
675 Обновляет Key операцией += с BytesToHex((uint8*)&CRC, sizeof(uint32))
681 Объявляет — FString HLODMeshReductionModuleName;
682 Вызывает GConfig->GetString(TEXT("/Script/Engine.ProxyLODMeshSimplificationSettings"), TEXT("r.ProxyLODMeshReductionModule"), HLODMeshReductionModuleName, GEngineIni)
684 Если (HLODMeshReductionModuleName.IsEmpty())
686   Записывает в HLODMeshReductionModuleName значение TEXT("SimplygonMeshReduction")
689 Обновляет Key операцией += с TEXT("_")
690 Обновляет Key операцией += с HLODMeshReductionModuleName
693 Возвращает FName(*Key)
```

<a id="sym-1328804"></a>

## UHLODProxy::SpawnLODActors

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 696 · function

```
void UHLODProxy::SpawnLODActors(ULevel * InLevel)
```

AST · строки 696–707

```
698 Перебор — for (const auto& Pair : HLODActors)
701   Объявляет — ALODActor* LODActor = Pair.Key->SpawnLODActor(InLevel);
702   Если (LODActor)
704     Записывает в LODActor->Proxy значение this
```

<a id="sym-1328805"></a>

## UHLODProxy::PostLoad

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 709 · function

```
void UHLODProxy::PostLoad()
```

AST · строки 709–715

```
711 Вызывает Super::PostLoad()
714 Вызывает GetOutermost()->SetPackageFlags(PKG_ContainsMapData)
```

<a id="sym-1328806"></a>

## UHLODProxy::DestroyObject

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 717 · function

```
void UHLODProxy::DestroyObject(UObject * InObject)
```

AST · строки 717–733

```
719 Если (IsValid(InObject))
721   Вызывает InObject->MarkPackageDirty()
723   Вызывает InObject->ClearFlags(RF_Public | RF_Standalone)
724   Вызывает InObject->SetFlags(RF_Transient)
725   Вызывает InObject->Rename(nullptr, GetTransientPackage())
726   Вызывает InObject->MarkAsGarbage()
728   Если (InObject->IsRooted())
730     Вызывает InObject->RemoveFromRoot()
```

<a id="sym-1328807"></a>

## UHLODProxy::RemoveAssets

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 735 · function

```
void UHLODProxy::RemoveAssets(const FHLODProxyMesh & ProxyMesh)
```

AST · строки 735–780

```
737 Объявляет — UPackage* Outermost = GetOutermost();
740 Объявляет — UStaticMesh* StaticMesh = const_cast<UStaticMesh*>(ProxyMesh.GetStaticMesh());
741 Если (StaticMesh)
743   Объявляет — FStaticMeshComponentRecreateRenderStateContext RecreateRenderStateContext(StaticMesh);
746   Перебор — for (const FStaticMaterial& StaticMaterial : StaticMesh->GetStaticMaterials())
748     Объявляет — UMaterialInterface* Material = StaticMaterial.MaterialInterface;
750     Если (Material)
753       Объявляет — TArray<UTexture*> Textures;
754       Вызывает Material->GetUsedTextures(Textures)
755       Перебор — for (UTexture* Texture : Textures)
757         Если (Texture->GetOutermost() == Outermost)
759           Вызывает DestroyObject(Texture)
763       Если (Material->GetOutermost() == Outermost)
765         Вызывает DestroyObject(Material)
770   Если (StaticMesh->GetOutermost() == Outermost)
772     Вызывает DestroyObject(StaticMesh)
774     Вызывает Algo::ForEach(RecreateRenderStateContext.GetComponentsUsingMesh(StaticMesh), [](UStaticMeshComponent* Component) { Component->SetStaticMesh(nullptr); })
```

<a id="sym-1328808"></a>

## UHLODProxy::RemoveAssets::__anond3c17b610502

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 775 · function

```
UHLODProxy::RemoveAssets::__anond3c17b610502(UStaticMeshComponent* Component)
```

Лямбда AST · строки 775–777

```
774 Захват лямбды — []
776 Вызывает Component->SetStaticMesh(nullptr)
```

<a id="sym-1328809"></a>

## UHLODProxy::SetHLODBakingTransform

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 782 · function

```
bool UHLODProxy::SetHLODBakingTransform(const FTransform & InTransform)
```

AST · строки 782–801

```
784 Объявляет — bool bChanged = false;
786 Объявляет — int32 NewTransformCRC = GetCRC(InTransform);
788 Цикл — for (auto ItHLODActor = HLODActors.CreateIterator(); ItHLODActor; ++ItHLODActor)
790   Объявляет — UHLODProxyDesc* HLODProxyDesc = ItHLODActor.Key();
792   Объявляет — int32 OldTransformCRC = GetCRC(HLODProxyDesc->HLODBakingTransform);
793   Если (OldTransformCRC != NewTransformCRC)
795     Записывает в HLODProxyDesc->HLODBakingTransform значение InTransform
796     Записывает в bChanged значение true
800 Возвращает bChanged
```

<a id="sym-1328810"></a>

## UHLODProxy::ContainsDataForActor

Source/Runtime/Engine/Private/HLODProxy.cpp, строка 807 · function

```
bool UHLODProxy::ContainsDataForActor(const ALODActor * InLODActor) const
```

AST · строки 807–848

```
809 Ветка препроцессора — #if WITH_EDITOR
810   Объявляет — FName Key;
813   Если (InLODActor->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor))
815     Записывает в Key значение InLODActor->GetKey()
817   Иначе
819     Записывает в Key значение GenerateKeyForActor(InLODActor)
821   Ветка препроцессора — #else
822     Объявляет — FName Key = InLODActor->GetKey();
825 Если (Key == NAME_None)
827   Возвращает false
830 Перебор — for (const auto& Pair : HLODActors)
832   Объявляет — const FHLODProxyMesh& ProxyMesh = Pair.Value;
833   Если (ProxyMesh.GetKey() == Key)
835     Возвращает true
839 Перебор — for(const FHLODProxyMesh& ProxyMesh : ProxyMeshes)
841   Если (ProxyMesh.GetKey() == Key)
843     Возвращает true
847 Возвращает false
```

<a id="sym-1328811"></a>

## IMPLEMENT_HIT_PROXY

Source/Runtime/Engine/Private/HModel.cpp, строка 15 · prototype

```
IMPLEMENT_HIT_PROXY(HModel,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1328812"></a>

## FModelHitState::FModelHitState

Source/Runtime/Engine/Private/HModel.cpp, строка 33 · function

```
FModelHitState::FModelHitState(int32 InHitX,int32 InHitY)
```

AST · строки 33–39

```
33 Инициализирует — : SurfaceIndex(INDEX_NONE), SurfaceW(FLT_MAX), bHitSurface(false), HitX(InHitX), HitY(InHitY)
39 Пустое тело функции.
```

<a id="sym-1328813"></a>

## FModelHitRasterPolicy::FModelHitRasterPolicy

Source/Runtime/Engine/Private/HModel.cpp, строка 50 · function

```
FModelHitRasterPolicy::FModelHitRasterPolicy(uint32 InSurfaceIndex,FModelHitState & InHitState)
```

AST · строки 50–53

```
50 Инициализирует — : SurfaceIndex(InSurfaceIndex), HitState(InHitState)
53 Пустое тело функции.
```

<a id="sym-1328814"></a>

## FModelHitRasterPolicy::ProcessPixel

Source/Runtime/Engine/Private/HModel.cpp, строка 55 · function

```
void FModelHitRasterPolicy::ProcessPixel(int32 X,int32 Y,const FVector4 & Vertex,bool BackFacing)
```

AST · строки 55–64

```
57 Объявляет — const float InvW = 1.0f / Vertex.W;
58 Если (!BackFacing && InvW < HitState.SurfaceW)
60   Записывает в HitState.SurfaceW значение InvW
61   Записывает в HitState.SurfaceIndex значение SurfaceIndex
62   Записывает в HitState.bHitSurface значение true
```

<a id="sym-1328815"></a>

## FModelHitRasterPolicy::GetMinX

Source/Runtime/Engine/Private/HModel.cpp, строка 66 · function

```
int32 FModelHitRasterPolicy::GetMinX() const
```

AST · строки 66–66

```
66 Возвращает HitState.HitX
```

<a id="sym-1328816"></a>

## FModelHitRasterPolicy::GetMaxX

Source/Runtime/Engine/Private/HModel.cpp, строка 67 · function

```
int32 FModelHitRasterPolicy::GetMaxX() const
```

AST · строки 67–67

```
67 Возвращает HitState.HitX
```

<a id="sym-1328817"></a>

## FModelHitRasterPolicy::GetMinY

Source/Runtime/Engine/Private/HModel.cpp, строка 68 · function

```
int32 FModelHitRasterPolicy::GetMinY() const
```

AST · строки 68–68

```
68 Возвращает HitState.HitY
```

<a id="sym-1328818"></a>

## FModelHitRasterPolicy::GetMaxY

Source/Runtime/Engine/Private/HModel.cpp, строка 69 · function

```
int32 FModelHitRasterPolicy::GetMaxY() const
```

AST · строки 69–69

```
69 Возвращает HitState.HitY
```

<a id="sym-1328819"></a>

## HModel::ResolveSurface

Source/Runtime/Engine/Private/HModel.cpp, строка 76 · function

```
bool HModel::ResolveSurface(const FSceneView * View,int32 X,int32 Y,uint32 & OutSurfaceIndex) const
```

AST · строки 76–140

```
78 Объявляет — FModelHitState HitState(X,Y);
80 Цикл — for(int32 NodeIndex = 0;NodeIndex < Model->Nodes.Num();NodeIndex++)
82   Объявляет — FBspNode& Node = Model->Nodes[NodeIndex];
83   Объявляет — FBspSurf& Surf = Model->Surfs[Node.iSurf];
85   Объявляет — bool bIsHidden = false;
86   Ветка препроцессора — #if WITH_EDITOR
87     Записывает в bIsHidden значение (Surf.Actor && Surf.Actor->IsHiddenEd())
89   Объявляет — const bool bIsPortal = (Surf.PolyFlags & PF_Portal) != 0;
90   Если (!bIsPortal && !bIsHidden)
93     Объявляет — FPoly NodePolygon;
94     Цикл — for(int32 VertexIndex = 0;VertexIndex < Node.NumVertices;VertexIndex++)
96       Вызывает NodePolygon.Vertices.Add(Model->Points[Model->Verts[Node.iVertPool + VertexIndex].pVertex])
100     Если ( !View->bHasNearClippingPlane || NodePolygon.Split(-FVector3f(View->NearClippingPlane),FVector3f(View->NearClippingPlane * View->NearClippingPlane.W)))
103       Цикл — for(int32 LeadingVertexIndex = 2;LeadingVertexIndex < NodePolygon.Vertices.Num();LeadingVertexIndex++)
105         Объявляет — const int32 TriangleVertexIndices[3] = { 0, LeadingVertexIndex, LeadingVertexIndex - 1 };
106         Объявляет — FVector4 Vertices[3];
107         Цикл — for(uint32 VertexIndex = 0;VertexIndex < 3;VertexIndex++)
109           Объявляет — FVector4 ScreenPosition = View->WorldToScreen((FVector)NodePolygon.Vertices[TriangleVertexIndices[VertexIndex]]);
110           Объявляет — float InvW = 1.0f / ScreenPosition.W;
111           Объявляет — float SizeX = View->UnscaledViewRect.Width();
112           Объявляет — float SizeY = View->UnscaledViewRect.Height();
113           Записывает в Vertices[VertexIndex] значение FVector4( View->UnscaledViewRect.Min.X + (0.5f + ScreenPosition.X * 0.5f * InvW) * SizeX, View->UnscaledViewRect.Min.Y + (0.5f - ScreenPosition.Y * 0.5f * InvW) * SizeY, ScreenPosition.Z, InvW )
121         Объявляет — const FVector4 EdgeA = Vertices[2] - Vertices[0];
122         Объявляет — const FVector4 EdgeB = Vertices[1] - Vertices[0];
123         Объявляет — FTriangleRasterizer<FModelHitRasterPolicy> Rasterizer(FModelHitRasterPolicy((uint32)Node.iSurf,HitState));
124         Вызывает Rasterizer.DrawTriangle( Vertices[0], Vertices[1], Vertices[2], FVector2D(Vertices[0].X,Vertices[0].Y), FVector2D(Vertices[1].X,Vertices[1].Y), FVector2D(Vertices[2].X,Vertices[2].Y), (Surf.PolyFlags & PF_TwoSided) ? false : (EdgeA.X * EdgeB.Y - EdgeA.Y * EdgeB.X < 0.0f) // Check if a surface is twosided when it is selected in the editor viewport )
138 Записывает в OutSurfaceIndex значение HitState.SurfaceIndex
139 Возвращает HitState.bHitSurface
```

<a id="sym-1328820"></a>

## HModel::AddReferencedObjects

Source/Runtime/Engine/Private/HModel.cpp, строка 142 · function

```
void HModel::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 142–146

```
144 Вызывает Collector.AddReferencedObject(Component)
145 Вызывает Collector.AddReferencedObject(Model)
```

<a id="sym-1328821"></a>

## HModel::GetMouseCursor

Source/Runtime/Engine/Private/HModel.cpp, строка 148 · function

```
EMouseCursor::Type HModel::GetMouseCursor()
```

AST · строки 148–151

```
150 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-1328822"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/HUD.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHUD,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1328823"></a>

## AHUD::AHUD

Source/Runtime/Engine/Private/HUD.cpp, строка 65 · function

```
AHUD::AHUD(const FObjectInitializer & ObjectInitializer)
```

AST · строки 65–78

```
66 Инициализирует — : Super(ObjectInitializer)
68 Записывает в PrimaryActorTick.TickGroup значение TG_DuringPhysics
69 Записывает в PrimaryActorTick.bCanEverTick значение true
70 Вызывает SetHidden(true)
71 Записывает в bReplicates значение false
73 Записывает в bLostFocusPaused значение false
74 Записывает в bShowHUD значение true
76 Вызывает SetCanBeDamaged(false)
77 Записывает в bEnableDebugTextShadow значение false
```

<a id="sym-1328824"></a>

## AHUD::SetCanvas

Source/Runtime/Engine/Private/HUD.cpp, строка 80 · function

```
void AHUD::SetCanvas(class UCanvas * InCanvas,class UCanvas * InDebugCanvas)
```

AST · строки 80–84

```
82 Записывает в Canvas значение InCanvas
83 Записывает в DebugCanvas значение InDebugCanvas
```

<a id="sym-1328825"></a>

## AHUD::Draw3DLine

Source/Runtime/Engine/Private/HUD.cpp, строка 87 · function

```
void AHUD::Draw3DLine(FVector Start,FVector End,FColor LineColor)
```

AST · строки 87–93

```
89 Если (ULineBatchComponent* LineBatcher = GetWorld()->GetLineBatcher(UWorld::ELineBatcherType::World))
91   Вызывает LineBatcher->DrawLine(Start, End, LineColor, SDPG_World)
```

<a id="sym-1328826"></a>

## AHUD::Draw2DLine

Source/Runtime/Engine/Private/HUD.cpp, строка 95 · function

```
void AHUD::Draw2DLine(int32 X1,int32 Y1,int32 X2,int32 Y2,FColor LineColor)
```

AST · строки 95–102

```
97 Вызывает check(Canvas)
99 Объявляет — FCanvasLineItem LineItem(FVector2D(X1, Y1), FVector2D(X2, Y2));
100 Вызывает LineItem.SetColor(LineColor)
101 Вызывает LineItem.Draw(Canvas->Canvas)
```

<a id="sym-1328827"></a>

## AHUD::PostInitializeComponents

Source/Runtime/Engine/Private/HUD.cpp, строка 104 · function

```
void AHUD::PostInitializeComponents()
```

AST · строки 104–112

```
106 Вызывает Super::PostInitializeComponents()
108 Записывает в PlayerOwner значение Cast<APlayerController>(GetOwner())
111 Вызывает NotifyBindPostProcessEffects()
```

<a id="sym-1328828"></a>

## AHUD::NotifyBindPostProcessEffects

Source/Runtime/Engine/Private/HUD.cpp, строка 116 · function

```
void AHUD::NotifyBindPostProcessEffects()
```

AST · строки 116–119

```
117 Пустое тело функции.
```

<a id="sym-1328829"></a>

## AHUD::GetCoordinateOffset

Source/Runtime/Engine/Private/HUD.cpp, строка 121 · function

```
FVector2D AHUD::GetCoordinateOffset() const
```

AST · строки 121–149

```
123 Объявляет — FVector2D Offset(0.f, 0.f);
125 Объявляет — ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(GetOwningPlayerController()->Player);
127 Если (LocalPlayer)
130   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( LocalPlayer->ViewportClient->Viewport, GetWorld()->Scene, LocalPlayer->ViewportClient->EngineShowFlags) .SetRealtimeUpdate(true));
137   Объявляет — FVector ViewLocation;
138   Объявляет — FRotator ViewRotation;
139   Объявляет — FSceneView* SceneView = LocalPlayer->CalcSceneView(&ViewFamily, /*out*/ ViewLocation, /*out*/ ViewRotation, LocalPlayer->ViewportClient->Viewport);
141   Если (SceneView)
143     Записывает в Offset.X значение -SceneView->UnscaledViewRect.Min.X
144     Записывает в Offset.Y значение -SceneView->UnscaledViewRect.Min.Y
148 Возвращает Offset
```

<a id="sym-1328830"></a>

## AHUD::PostRender

Source/Runtime/Engine/Private/HUD.cpp, строка 151 · function

```
void AHUD::PostRender()
```

AST · строки 151–243

```
154 Если ((GetWorld() == nullptr) || (Canvas == nullptr))
156   Завершает вызов без значения
159 Записывает в RenderDelta значение GetWorld()->TimeSeconds - LastHUDRenderTime
161 Если (PlayerOwner != nullptr)
164   Вызывает DrawDebugTextList()
167 Если (bShowDebugInfo)
169   Если (DebugCanvas)
171     Вызывает DebugCanvas->DisplayDebugManager.Initialize(DebugCanvas, GEngine->GetTinyFont(), FVector2D(4.f, 50.f))
172     Вызывает ShowDebugInfo(DebugCanvas->DisplayDebugManager.GetMaxCharHeightRef(), DebugCanvas->DisplayDebugManager.GetYPosRef())
175 Иначе
175   Если (bShowHUD && FApp::CanEverRender())
177     Вызывает DrawHUD()
180     Если (HitBoxMap.Num() > 0)
182       Объявляет — ULocalPlayer* LocalPlayer = GetOwningPlayerController() ? Cast<ULocalPlayer>(GetOwningPlayerController()->Player) : nullptr;
184       Если (LocalPlayer && LocalPlayer->ViewportClient)
186         Объявляет — TArray<FVector2D> ContactPoints;
188         Если (!FSlateApplication::Get().IsFakingTouchEvents())
190           Объявляет — FVector2D MousePosition;
191           Если (LocalPlayer->ViewportClient->GetMousePosition(MousePosition))
193             Вызывает ContactPoints.Add(MousePosition)
197         Цикл — for (int32 FingerIndex = 0; FingerIndex < EKeys::NUM_TOUCH_KEYS; ++FingerIndex)
199           Объявляет — FVector2f TouchLocation;
200           Объявляет — bool bPressed = false;
202           Вызывает GetOwningPlayerController()->GetInputTouchState((ETouchIndex::Type)FingerIndex, TouchLocation.X, TouchLocation.Y, bPressed)
204           Если (bPressed)
206             Вызывает ContactPoints.Add((FVector2D)TouchLocation)
210         Объявляет — const FVector2D ContactPointOffset = GetCoordinateOffset();
212         Если (!ContactPointOffset.IsZero())
214           Перебор — for (FVector2D& ContactPoint : ContactPoints)
216             Обновляет ContactPoint операцией += с ContactPointOffset
219         Вызывает UpdateHitBoxCandidates(MoveTemp(ContactPoints))
222     Иначе
222       Если (HitBoxesOver.Num() > 0)
225         Перебор — for (const FName& HitBoxName : HitBoxesOver)
227           Вызывает NotifyHitBoxEndCursorOver(HitBoxName)
229         Вызывает HitBoxesOver.Reset()
233 Если (bShowHitBoxDebugInfo)
235   Вызывает RenderHitBoxes(Canvas->Canvas)
238 Вызывает DrawSafeZoneOverlay()
240 Вызывает OnHUDPostRender.Broadcast(this, DebugCanvas)
242 Записывает в LastHUDRenderTime значение GetWorld()->TimeSeconds
```

<a id="sym-1328831"></a>

## AHUD::DrawActorOverlays

Source/Runtime/Engine/Private/HUD.cpp, строка 245 · function

```
void AHUD::DrawActorOverlays(FVector Viewpoint,FRotator ViewRotation)
```

AST · строки 245–262

```
248 Объявляет — FVector ViewDir = ViewRotation.Vector();
249 Объявляет — int32 i = 0;
250 Цикл с условием — while (i < PostRenderedActors.Num())
252   Если (PostRenderedActors[i] != nullptr)
254     Вызывает PostRenderedActors[i]->PostRenderFor(PlayerOwner, Canvas, Viewpoint, ViewDir)
255     Операция — i++
257   Иначе
259     Вызывает PostRenderedActors.RemoveAt(i, 1)
```

<a id="sym-1328832"></a>

## AHUD::DrawSafeZoneOverlay

Source/Runtime/Engine/Private/HUD.cpp, строка 264 · function

```
void AHUD::DrawSafeZoneOverlay()
```

AST · строки 264–305

```
266 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
267   Объявляет — const int32 DebugSafeZoneMode = GSafeZoneVisualizationModeCVar.GetValueOnGameThread();
269   Если ((DebugSafeZoneMode > 0) && (DebugCanvas != nullptr) && (DebugCanvas->Canvas != nullptr))
272     Объявляет — const float Width = DebugCanvas->SizeX;
273     Объявляет — const float Height = DebugCanvas->SizeY;
274     Объявляет — FMargin SafeMargin;
275     Вызывает FSlateApplication::Get().GetSafeZoneSize(SafeMargin, FVector2D(Width, Height))
276     Объявляет — const float UnsafeZoneAlpha = GSafeZoneVisualizationAlphaCVar.GetValueOnGameThread();
277     Объявляет — const FLinearColor UnsafeZoneColor(1.0f, 0.5f, 0.5f, UnsafeZoneAlpha);
279     Объявляет — const float HeightOfSides = Height - SafeMargin.GetTotalSpaceAlong<Orient_Vertical>();
281     Объявляет — FCanvasTileItem TileItem(FVector2D::ZeroVector, GWhiteTexture, UnsafeZoneColor);
282     Записывает в TileItem.BlendMode значение SE_BLEND_Translucent
285     Записывает в TileItem.Position значение FVector2D::ZeroVector
286     Записывает в TileItem.Size значение FVector2D(Width, SafeMargin.Top)
287     Вызывает DebugCanvas->DrawItem(TileItem)
290     Записывает в TileItem.Position значение FVector2D(0.0f, Height - SafeMargin.Bottom)
291     Записывает в TileItem.Size значение FVector2D(Width, SafeMargin.Bottom)
292     Вызывает DebugCanvas->DrawItem(TileItem)
295     Записывает в TileItem.Position значение FVector2D(0.0f, SafeMargin.Top)
296     Записывает в TileItem.Size значение FVector2D(SafeMargin.Left, HeightOfSides)
297     Вызывает DebugCanvas->DrawItem(TileItem)
300     Записывает в TileItem.Position значение FVector2D(Width - SafeMargin.Right, SafeMargin.Top)
301     Записывает в TileItem.Size значение FVector2D(SafeMargin.Right, HeightOfSides)
302     Вызывает DebugCanvas->DrawItem(TileItem)
```

<a id="sym-1328833"></a>

## AHUD::RemovePostRenderedActor

Source/Runtime/Engine/Private/HUD.cpp, строка 307 · function

```
void AHUD::RemovePostRenderedActor(AActor * A)
```

AST · строки 307–317

```
309 Цикл — for (int32 i = 0; i < PostRenderedActors.Num(); i++)
311   Если (PostRenderedActors[i] == A)
313     Записывает в PostRenderedActors[i] значение nullptr
314     Завершает вызов без значения
```

<a id="sym-1328834"></a>

## AHUD::AddPostRenderedActor

Source/Runtime/Engine/Private/HUD.cpp, строка 319 · function

```
void AHUD::AddPostRenderedActor(AActor * A)
```

AST · строки 319–342

```
322 Цикл — for (int32 i = 0; i < PostRenderedActors.Num(); i++)
324   Если (PostRenderedActors[i] == A)
326     Завершает вызов без значения
331 Цикл — for (int32 i = 0; i < PostRenderedActors.Num(); i++)
333   Если (PostRenderedActors[i] == nullptr)
335     Записывает в PostRenderedActors[i] значение A
336     Завершает вызов без значения
341 Вызывает PostRenderedActors.Add(A)
```

<a id="sym-1328835"></a>

## AHUD::ShowHUD

Source/Runtime/Engine/Private/HUD.cpp, строка 344 · function

```
void AHUD::ShowHUD()
```

AST · строки 344–347

```
346 Записывает в bShowHUD значение !bShowHUD
```

<a id="sym-1328836"></a>

## AHUD::ShowDebug

Source/Runtime/Engine/Private/HUD.cpp, строка 357 · function

```
void AHUD::ShowDebug(FName DebugType)
```

AST · строки 357–401

```
359 Объявляет — const bool bPreviousShowDebugInfo = bShowDebugInfo;
361 Если (DebugType == NAME_None)
363   Записывает в bShowDebugInfo значение !bShowDebugInfo
365 Иначе
365   Если (DebugType == ShowDebugNames::HitBox)
367     Записывает в bShowHitBoxDebugInfo значение !bShowHitBoxDebugInfo
369   Иначе
369     Если (DebugType == ShowDebugNames::Reset)
371       Вызывает DebugDisplay.Reset()
372       Записывает в bShowDebugInfo значение false
373       Вызывает SaveConfig()
375     Иначе
377       Объявляет — bool bRemoved = false;
378       Если (bShowDebugInfo)
381         Если (0 != DebugDisplay.Remove(DebugType))
383           Записывает в bRemoved значение true
386       Если (!bRemoved)
389         Вызывает DebugDisplay.AddUnique(DebugType)
392       Записывает в bShowDebugInfo значение true
393       Вызывает SaveConfig()
397 Если (bShowDebugInfo != bPreviousShowDebugInfo)
399   Записывает в ShowDebugTargetActor значение nullptr
```

<a id="sym-1328837"></a>

## AHUD::ShowDebugToggleSubCategory

Source/Runtime/Engine/Private/HUD.cpp, строка 403 · function

```
void AHUD::ShowDebugToggleSubCategory(FName Category)
```

AST · строки 403–418

```
405 Если (Category == ShowDebugNames::Reset)
407   Вызывает ToggledDebugCategories.Reset()
408   Вызывает SaveConfig()
410 Иначе
412   Если (0 == ToggledDebugCategories.Remove(Category))
414     Вызывает ToggledDebugCategories.Add(Category)
416   Вызывает SaveConfig()
```

<a id="sym-1328838"></a>

## AHUD::ShowDebugForReticleTargetToggle

Source/Runtime/Engine/Private/HUD.cpp, строка 420 · function

```
void AHUD::ShowDebugForReticleTargetToggle(TSubclassOf<AActor> DesiredClass)
```

AST · строки 420–424

```
422 Записывает в bShowDebugForReticleTarget значение !bShowDebugForReticleTarget
423 Записывает в ShowDebugTargetDesiredClass значение DesiredClass
```

<a id="sym-1328839"></a>

## AHUD::ShouldDisplayDebug

Source/Runtime/Engine/Private/HUD.cpp, строка 426 · function

```
bool AHUD::ShouldDisplayDebug(const FName & DebugType) const
```

AST · строки 426–429

```
428 Возвращает bShowDebugInfo && DebugDisplay.Contains(DebugType)
```

<a id="sym-1328840"></a>

## AHUD::ShowDebugInfo

Source/Runtime/Engine/Private/HUD.cpp, строка 431 · function

```
void AHUD::ShowDebugInfo(float & YL,float & YPos)
```

AST · строки 431–486

```
433 Если (DebugCanvas != nullptr && DebugCanvas->Canvas != nullptr)
436   Объявляет — FLinearColor BackgroundColor(0.f, 0.f, 0.f, 0.2f);
437   Вызывает DebugCanvas->Canvas->DrawTile(0, 0, DebugCanvas->ClipX, DebugCanvas->ClipY, 0.f, 0.f, 0.f, 0.f, BackgroundColor)
439   Объявляет — FDebugDisplayInfo DisplayInfo(DebugDisplay, ToggledDebugCategories);
440   Записывает в ShowDebugTargetActor значение GetCurrentDebugTargetActor()
444   Объявляет — FDisplayDebugManager& DisplayDebugManager = DebugCanvas->DisplayDebugManager;
445   Вызывает DisplayDebugManager.SetDrawColor(FColor(255, 0, 0))
446   Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("Showing Debug for %s, Press [PageUp] and [PageDown] to cycle between targets."), *GetNameSafe(ShowDebugTargetActor)))
447   Вызывает DisplayDebugManager.DrawString(TEXT("Press [Right Shift] or [Left Shift] to move the debug menu a column over to see more of the debug menu"))
450   Если (IsValid(ShowDebugTargetActor))
453     Ветка препроцессора — #if ENABLE_DRAW_DEBUG
454       Если (GDrawCurrentDebugTargetBoundingBox.GetValueOnGameThread() > 0)
456         Объявляет — FVector BoundsOrigin, BoundsExtent;
457         Вызывает ShowDebugTargetActor->GetActorBounds(true, BoundsOrigin, BoundsExtent)
460         Обновляет BoundsExtent операцией *= с 1.1f
461         Вызывает DrawDebugBox(GetWorld(), BoundsOrigin, BoundsExtent, FColor::Green, false, -1.f, 0, 2.f)
464     Вызывает ShowDebugTargetActor->DisplayDebug(DebugCanvas, DisplayInfo, YL, YPos)
466     Если (!bShowDebugForReticleTarget && ShowDebugTargetActor->GetLocalRole() == ROLE_SimulatedProxy)
468       Вызывает PlayerOwner->DisplayDebug(DebugCanvas, DisplayInfo, YL, YPos)
472   Если (ShouldDisplayDebug(NAME_Game))
474     Объявляет — AGameModeBase* AuthGameMode = GetWorld()->GetAuthGameMode();
475     Если (AuthGameMode)
477       Вызывает AuthGameMode->DisplayDebug(DebugCanvas, DisplayInfo, YL, YPos)
481   Если (bShowDebugInfo)
483     Вызывает OnShowDebugInfo.Broadcast(this, DebugCanvas, DisplayInfo, YL, YPos)
```

<a id="sym-1328841"></a>

## AHUD::GetCurrentDebugTargetActor

Source/Runtime/Engine/Private/HUD.cpp, строка 488 · function

```
AActor * AHUD::GetCurrentDebugTargetActor()
```

AST · строки 488–526

```
490 Объявляет — AActor* DebugTargetActor = nullptr;
493 Если (bShowDebugForReticleTarget && PlayerOwner->PlayerCameraManager)
495   Объявляет — FRotator CamRot;
495   Объявляет — FVector CamLoc;
495   Вызывает PlayerOwner->GetPlayerViewPoint(CamLoc, CamRot)
497   Объявляет — FCollisionQueryParams TraceParams(NAME_None, FCollisionQueryParams::GetUnknownStatId(), true, PlayerOwner->PlayerCameraManager->ViewTarget.Target);
498   Объявляет — FHitResult Hit;
499   Объявляет — bool bHit = GetWorld()->LineTraceSingleByChannel(Hit, CamLoc, CamRot.Vector() * 100000.f + CamLoc, ECC_WorldDynamic, TraceParams);
500   Если (bHit)
502     Объявляет — AActor* HitActor = Hit.HitObjectHandle.FetchActor();
503     Если (HitActor && ((ShowDebugTargetDesiredClass == nullptr) || HitActor->IsA(ShowDebugTargetDesiredClass)))
505       Записывает в DebugTargetActor значение HitActor
511   Возвращает DebugTargetActor ? DebugTargetActor : ToRawPtr(ShowDebugTargetActor)
513 Иначе
516   Записывает в DebugTargetActor значение ShowDebugTargetActor
520 Если ((DebugTargetActor == nullptr) && PlayerOwner->PlayerCameraManager && PlayerOwner->PlayerCameraManager->ViewTarget.Target)
522   Записывает в DebugTargetActor значение PlayerOwner->PlayerCameraManager->ViewTarget.Target
525 Возвращает DebugTargetActor
```

<a id="sym-1328842"></a>

## AHUD::AddActorToDebugList

Source/Runtime/Engine/Private/HUD.cpp, строка 528 · function

```
void AHUD::AddActorToDebugList(AActor * InActor,TArray<AActor * > & InOutList,UWorld * InWorld)
```

AST · строки 528–535

```
531 Если (IsValid(InActor) && (InActor->GetWorld() == InWorld) && InActor->WasRecentlyRendered())
533   Вызывает InOutList.AddUnique(InActor)
```

<a id="sym-1328843"></a>

## AHUD::AddComponentOwnerToDebugList

Source/Runtime/Engine/Private/HUD.cpp, строка 537 · function

```
void AHUD::AddComponentOwnerToDebugList(UActorComponent * InComponent,TArray<AActor * > & InOutList,UWorld * InWorld)
```

AST · строки 537–543

```
539 Если (InComponent && InComponent->GetOwner())
541   Вызывает AddActorToDebugList(InComponent->GetOwner(), InOutList, InWorld)
```

<a id="sym-1328844"></a>

## AHUD::GetDebugActorList

Source/Runtime/Engine/Private/HUD.cpp, строка 545 · function

```
void AHUD::GetDebugActorList(TArray<AActor * > & InOutList)
```

AST · строки 545–575

```
547 Объявляет — UWorld* World = GetWorld();
550 Цикл — for (TActorIterator<APawn> It(World); It; ++It)
552   Вызывает AddActorToDebugList(*It, InOutList, World)
556 Если (ShouldDisplayDebug(ShowDebugNames::Animation))
558   Цикл — for (TObjectIterator<USkeletalMeshComponent> It; It; ++It)
560     Если (It->GetAnimInstance())
562       Вызывает AddComponentOwnerToDebugList(*It, InOutList, World)
568 Если (ShouldDisplayDebug(ShowDebugNames::Physics))
570   Цикл — for (TObjectIterator<UMovementComponent> It; It; ++It)
572     Вызывает AddComponentOwnerToDebugList(*It, InOutList, World)
```

<a id="sym-1328845"></a>

## AHUD::NextDebugTarget

Source/Runtime/Engine/Private/HUD.cpp, строка 577 · function

```
void AHUD::NextDebugTarget()
```

AST · строки 577–605

```
579 Объявляет — TArray<AActor*> Targets;
580 Вызывает GetDebugActorList(Targets)
584 Если (ShowDebugTargetActor)
586   Если (!Targets.IsValidIndex(CurrentTargetIndex) || (Targets[CurrentTargetIndex] != ShowDebugTargetActor))
588     Объявляет — int32 FoundIndex;
589     Если (Targets.Find(ShowDebugTargetActor, FoundIndex))
591       Записывает в CurrentTargetIndex значение FoundIndex
596 Записывает в CurrentTargetIndex значение Targets.Num() > 0 ? (CurrentTargetIndex + 1) % Targets.Num() : INDEX_NONE
597 Если (Targets.IsValidIndex(CurrentTargetIndex))
599   Записывает в ShowDebugTargetActor значение Targets[CurrentTargetIndex]
601 Иначе
601   Если (PlayerOwner->PlayerCameraManager && PlayerOwner->PlayerCameraManager->ViewTarget.Target)
603     Записывает в ShowDebugTargetActor значение PlayerOwner->PlayerCameraManager->ViewTarget.Target
```

<a id="sym-1328846"></a>

## AHUD::PreviousDebugTarget

Source/Runtime/Engine/Private/HUD.cpp, строка 607 · function

```
void AHUD::PreviousDebugTarget()
```

AST · строки 607–640

```
609 Объявляет — TArray<AActor*> Targets;
610 Вызывает GetDebugActorList(Targets)
614 Если (ShowDebugTargetActor)
616   Если (!Targets.IsValidIndex(CurrentTargetIndex) || (Targets[CurrentTargetIndex] != ShowDebugTargetActor))
618     Объявляет — int32 FoundIndex;
619     Если (Targets.Find(ShowDebugTargetActor, FoundIndex))
621       Записывает в CurrentTargetIndex значение FoundIndex
626 Операция — CurrentTargetIndex--
627 Если (CurrentTargetIndex < 0)
629   Записывает в CurrentTargetIndex значение Targets.Num() - 1
632 Если (Targets.IsValidIndex(CurrentTargetIndex))
634   Записывает в ShowDebugTargetActor значение Targets[CurrentTargetIndex]
636 Иначе
636   Если (PlayerOwner->PlayerCameraManager && PlayerOwner->PlayerCameraManager->ViewTarget.Target)
638     Записывает в ShowDebugTargetActor значение PlayerOwner->PlayerCameraManager->ViewTarget.Target
```

<a id="sym-1328847"></a>

## AHUD::DrawHUD

Source/Runtime/Engine/Private/HUD.cpp, строка 642 · function

```
void AHUD::DrawHUD()
```

AST · строки 642–656

```
644 Вызывает HitBoxMap.Reset()
645 Вызывает HitBoxHits.Reset()
646 Если (bShowOverlays && (PlayerOwner != nullptr))
648   Объявляет — FVector ViewPoint;
649   Объявляет — FRotator ViewRotation;
650   Вызывает PlayerOwner->GetPlayerViewPoint(ViewPoint, ViewRotation)
651   Вызывает DrawActorOverlays(ViewPoint, ViewRotation)
655 Вызывает ReceiveDrawHUD(Canvas->SizeX, Canvas->SizeY)
```

<a id="sym-1328848"></a>

## AHUD::GetFontFromSizeIndex

Source/Runtime/Engine/Private/HUD.cpp, строка 658 · function

```
UFont * AHUD::GetFontFromSizeIndex(int32 FontSizeIndex) const
```

AST · строки 658–669

```
660 Выбор ветви — switch (FontSizeIndex)
662   Ветка 0
662     Возвращает GEngine->GetTinyFont()
663   Ветка 1
663     Возвращает GEngine->GetSmallFont()
664   Ветка 2
664     Возвращает GEngine->GetMediumFont()
665   Ветка 3
665     Возвращает GEngine->GetLargeFont()
668 Возвращает GEngine->GetLargeFont()
```

<a id="sym-1328849"></a>

## AHUD::OnLostFocusPause

Source/Runtime/Engine/Private/HUD.cpp, строка 671 · function

```
void AHUD::OnLostFocusPause(bool bEnable)
```

AST · строки 671–681

```
673 Если (bLostFocusPaused == bEnable)
674   Завершает вызов без значения
676 Если (GetNetMode() != NM_Client)
678   Записывает в bLostFocusPaused значение bEnable
679   Вызывает PlayerOwner->SetPause(bEnable)
```

<a id="sym-1328850"></a>

## AHUD::DrawDebugTextList

Source/Runtime/Engine/Private/HUD.cpp, строка 683 · function

```
void AHUD::DrawDebugTextList()
```

AST · строки 683–773

```
685 Если ((DebugTextList.Num() > 0) && (DebugCanvas != nullptr) && (DebugCanvas->Canvas != nullptr))
687   Объявляет — FRotator CameraRot;
688   Объявляет — FVector CameraLoc;
689   Вызывает PlayerOwner->GetPlayerViewPoint(CameraLoc, CameraRot)
691   Объявляет — FCanvasTextItem TextItem(FVector2D::ZeroVector, FText::GetEmpty(), GEngine->GetSmallFont(), FLinearColor::White);
692   Цикл — for (int32 Idx = 0; Idx < DebugTextList.Num(); Idx++)
694     Если (DebugTextList[Idx].SrcActor == nullptr)
696       Вызывает DebugTextList.RemoveAt(Idx--, 1)
697       Переходит к следующей итерации — continue;
700     Если (DebugTextList[Idx].Font != nullptr)
702       Записывает в TextItem.Font значение DebugTextList[Idx].Font
704     Иначе
706       Записывает в TextItem.Font значение GEngine->GetSmallFont()
709     Объявляет — float const Alpha = FMath::IsNearlyZero(DebugTextList[Idx].Duration) ? 0.f : (1.f - (DebugTextList[Idx].TimeRemaining / DebugTextList[Idx].Duration));
710     Объявляет — FVector WorldTextLoc;
711     Если (DebugTextList[Idx].bAbsoluteLocation)
713       Записывает в WorldTextLoc значение FMath::Lerp(DebugTextList[Idx].SrcActorOffset, DebugTextList[Idx].SrcActorDesiredOffset, Alpha)
715     Иначе
717       Объявляет — FVector Offset = FMath::Lerp(DebugTextList[Idx].SrcActorOffset, DebugTextList[Idx].SrcActorDesiredOffset, Alpha);
719       Если (DebugTextList[Idx].bKeepAttachedToActor)
721         Записывает в WorldTextLoc значение DebugTextList[Idx].SrcActor->GetActorLocation() + Offset
723       Иначе
725         Записывает в WorldTextLoc значение DebugTextList[Idx].OrigActorLocation + Offset
729     Если (bEnableDebugTextShadow || DebugTextList[Idx].bDrawShadow)
731       Вызывает TextItem.EnableShadow(FLinearColor::Black)
733     Иначе
735       Вызывает TextItem.DisableShadow()
739     Если (((WorldTextLoc - CameraLoc) | CameraRot.Vector()) > 0.f)
741       Объявляет — FVector ScreenLoc = DebugCanvas->Project(WorldTextLoc);
742       Вызывает TextItem.SetColor(DebugTextList[Idx].TextColor)
743       Записывает в TextItem.Text значение FText::FromString(DebugTextList[Idx].DebugText)
744       Записывает в TextItem.Scale значение FVector2D(DebugTextList[Idx].FontScale, DebugTextList[Idx].FontScale)
745       Вызывает DebugCanvas->DrawItem(TextItem, FVector2D(FMath::CeilToFloat(ScreenLoc.X), FMath::CeilToFloat(ScreenLoc.Y)))
748     Вызывает UE_LOGF(LogHUD, VeryVerbose, "[%f] %ls: \"%ls\" Loc: [%ls] " , GetWorld()->GetTimeSeconds() , *GetNameSafe(DebugTextList[Idx].SrcActor) , *DebugTextList[Idx].DebugText , *WorldTextLoc.ToString())
755     Если (DebugTextList[Idx].TimeRemaining != -1.f)
757       Обновляет DebugTextList[Idx].TimeRemaining операцией -= с RenderDelta
762   Цикл — for (int32 Idx = DebugTextList.Num() - 1; Idx >= 0; --Idx)
764     Если (DebugTextList[Idx].TimeRemaining != -1.f)
766       Если (DebugTextList[Idx].TimeRemaining <= 0.f)
768         Вызывает DebugTextList.RemoveAt(Idx, 1)
```

<a id="sym-1328851"></a>

## AHUD::FindDebugTextListIntervalForActor

Source/Runtime/Engine/Private/HUD.cpp, строка 777 · function

```
int32 AHUD::FindDebugTextListIntervalForActor(AActor * InSrcActor,int32 & OutFirstIdx,int32 & OutLastIdx) const
```

AST · строки 777–793

```
779 Записывает в OutFirstIdx значение DebugTextList.IndexOfByPredicate([=](const FDebugTextInfo& Element) { return (Element.SrcActor == InSrcActor); })
780 Записывает в OutLastIdx значение OutFirstIdx
781 Если (OutFirstIdx == INDEX_NONE)
783   Возвращает 0
786 Объявляет — const int32 NumElements = DebugTextList.Num();
787 Цикл с условием — while (((OutLastIdx + 1) < NumElements) && (DebugTextList[OutLastIdx + 1].SrcActor == InSrcActor))
789   Операция — ++OutLastIdx
792 Возвращает (OutLastIdx - OutFirstIdx + 1)
```

<a id="sym-1328852"></a>

## AHUD::FindDebugTextListIntervalForActor::__anon3d111a990102

Source/Runtime/Engine/Private/HUD.cpp, строка 779 · function

```
AHUD::FindDebugTextListIntervalForActor::__anon3d111a990102(const FDebugTextInfo& Element)
```

Лямбда AST · строки 779–779

```
779 Захват лямбды — [=]
779 Возвращает (Element.SrcActor == InSrcActor)
```

<a id="sym-1328853"></a>

## AHUD::AddDebugText_Implementation

Source/Runtime/Engine/Private/HUD.cpp, строка 795 · function

```
void AHUD::AddDebugText_Implementation(const FString & DebugText,AActor * SrcActor,float Duration,FVector Offset,FVector DesiredOffset,FColor TextColor,bool bSkipOverwriteCheck,bool bAbsoluteLocation,bool bKeepAttachedToActor,UFont * InFont,float FontScale,bool bDrawShadow)
```

AST · строки 795–870

```
810 Если (TextColor == FColor::Transparent)
812   Записывает в TextColor значение FColor::White
816 Если (SrcActor != nullptr)
818   Если (DebugText.Len() == 0)
820     Вызывает RemoveDebugText(SrcActor)
822   Иначе
824     Объявляет — FDebugTextInfo* DebugTextInfo = nullptr;
827     Объявляет — int32 FirstIdx, LastIdx;
828     Объявляет — int32 NumElements = FindDebugTextListIntervalForActor(SrcActor, FirstIdx, LastIdx);
829     Если (NumElements > 0)
831       Если (!bSkipOverwriteCheck)
834         Записывает в DebugTextInfo значение &DebugTextList[FirstIdx]
836       Иначе
839         Объявляет — int32 MaxNumStrings = GMaxDebugTextStringsPerActorCVar.GetValueOnGameThread();
840         Если ((MaxNumStrings <= 0) || (NumElements < MaxNumStrings))
842           Записывает в DebugTextInfo значение &DebugTextList.EmplaceAt_GetRef(LastIdx + 1)
846     Иначе
848       Записывает в DebugTextInfo значение &DebugTextList.Emplace_GetRef()
851     Если (DebugTextInfo != nullptr)
854       Записывает в DebugTextInfo->SrcActor значение SrcActor
855       Записывает в DebugTextInfo->SrcActorOffset значение Offset
856       Записывает в DebugTextInfo->SrcActorDesiredOffset значение DesiredOffset
857       Записывает в DebugTextInfo->DebugText значение DebugText
858       Записывает в DebugTextInfo->TimeRemaining значение Duration
859       Записывает в DebugTextInfo->Duration значение Duration
860       Записывает в DebugTextInfo->TextColor значение TextColor
861       Записывает в DebugTextInfo->bAbsoluteLocation значение bAbsoluteLocation
862       Записывает в DebugTextInfo->bKeepAttachedToActor значение bKeepAttachedToActor
863       Записывает в DebugTextInfo->OrigActorLocation значение SrcActor->GetActorLocation()
864       Записывает в DebugTextInfo->Font значение InFont
865       Записывает в DebugTextInfo->FontScale значение FontScale
866       Записывает в DebugTextInfo->bDrawShadow значение bDrawShadow
```

<a id="sym-1328854"></a>

## AHUD::RemoveDebugText_Implementation

Source/Runtime/Engine/Private/HUD.cpp, строка 873 · function

```
void AHUD::RemoveDebugText_Implementation(AActor * SrcActor,bool bLeaveDurationText)
```

AST · строки 873–897

```
876 Объявляет — int32 FirstIdx, LastIdx;
877 Объявляет — int32 NumElements = FindDebugTextListIntervalForActor(SrcActor, FirstIdx, LastIdx);
878 Если (NumElements > 0)
880   Если (!bLeaveDurationText)
883     Вызывает DebugTextList.RemoveAt(FirstIdx, NumElements)
885   Иначе
888     Цикл — for (int32 Idx = LastIdx; Idx >= FirstIdx; --Idx)
890       Если (DebugTextList[Idx].TimeRemaining == -1.f)
892         Вызывает DebugTextList.RemoveAt(Idx, 1)
```

<a id="sym-1328855"></a>

## AHUD::RemoveAllDebugStrings_Implementation

Source/Runtime/Engine/Private/HUD.cpp, строка 900 · function

```
void AHUD::RemoveAllDebugStrings_Implementation()
```

Передаёт управление DebugTextList.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 900–903

```
902 Вызывает DebugTextList.Reset()
```

<a id="sym-1328856"></a>

## AHUD::NotifyHitBoxClick

Source/Runtime/Engine/Private/HUD.cpp, строка 907 · function

```
void AHUD::NotifyHitBoxClick(FName BoxName)
```

Передаёт управление ReceiveHitBoxClick с аргументами BoxName. Сам вызов записан как отдельная инструкция.

AST · строки 907–911

```
910 Вызывает ReceiveHitBoxClick(BoxName)
```

<a id="sym-1328857"></a>

## AHUD::NotifyHitBoxRelease

Source/Runtime/Engine/Private/HUD.cpp, строка 913 · function

```
void AHUD::NotifyHitBoxRelease(FName BoxName)
```

Передаёт управление ReceiveHitBoxRelease с аргументами BoxName. Сам вызов записан как отдельная инструкция.

AST · строки 913–917

```
916 Вызывает ReceiveHitBoxRelease(BoxName)
```

<a id="sym-1328858"></a>

## AHUD::NotifyHitBoxBeginCursorOver

Source/Runtime/Engine/Private/HUD.cpp, строка 919 · function

```
void AHUD::NotifyHitBoxBeginCursorOver(FName BoxName)
```

Передаёт управление ReceiveHitBoxBeginCursorOver с аргументами BoxName. Сам вызов записан как отдельная инструкция.

AST · строки 919–923

```
922 Вызывает ReceiveHitBoxBeginCursorOver(BoxName)
```

<a id="sym-1328859"></a>

## AHUD::NotifyHitBoxEndCursorOver

Source/Runtime/Engine/Private/HUD.cpp, строка 925 · function

```
void AHUD::NotifyHitBoxEndCursorOver(FName BoxName)
```

Передаёт управление ReceiveHitBoxEndCursorOver с аргументами BoxName. Сам вызов записан как отдельная инструкция.

AST · строки 925–929

```
928 Вызывает ReceiveHitBoxEndCursorOver(BoxName)
```

<a id="sym-1328860"></a>

## AHUD::GetTextSize

Source/Runtime/Engine/Private/HUD.cpp, строка 931 · function

```
void AHUD::GetTextSize(const FString & Text,float & OutWidth,float & OutHeight,class UFont * Font,float Scale) const
```

AST · строки 931–937

```
933 Если (IsCanvasValid_WarnIfNot())
935   Вызывает Canvas->TextSize(Font ? Font : GEngine->GetMediumFont(), Text, OutWidth, OutHeight, Scale, Scale)
```

<a id="sym-1328861"></a>

## AHUD::DrawText

Source/Runtime/Engine/Private/HUD.cpp, строка 939 · function

```
void AHUD::DrawText(FString const & Text,FLinearColor Color,float ScreenX,float ScreenY,UFont * Font,float Scale,bool bScalePosition)
```

AST · строки 939–952

```
941 Если (IsCanvasValid_WarnIfNot())
943   Если (bScalePosition)
945     Обновляет ScreenX операцией *= с Scale
946     Обновляет ScreenY операцией *= с Scale
948   Объявляет — FCanvasTextItem TextItem(FVector2D(ScreenX, ScreenY), FText::FromString(Text), Font ? Font : GEngine->GetMediumFont(), Color);
949   Записывает в TextItem.Scale значение FVector2D(Scale, Scale)
950   Вызывает Canvas->DrawItem(TextItem)
```

<a id="sym-1328862"></a>

## AHUD::DrawMaterial

Source/Runtime/Engine/Private/HUD.cpp, строка 954 · function

```
void AHUD::DrawMaterial(UMaterialInterface * Material,float ScreenX,float ScreenY,float ScreenW,float ScreenH,float MaterialU,float MaterialV,float MaterialUWidth,float MaterialVHeight,float Scale,bool bScalePosition,float Rotation,FVector2D RotPivot)
```

AST · строки 954–967

```
956 Если (IsCanvasValid_WarnIfNot() && Material)
958   Объявляет — FCanvasTileItem TileItem(FVector2D(ScreenX, ScreenY), Material->GetRenderProxy(), FVector2D(ScreenW, ScreenH) * Scale, FVector2D(MaterialU, MaterialV), FVector2D(MaterialU + MaterialUWidth, MaterialV + MaterialVHeight));
959   Записывает в TileItem.Rotation значение FRotator(0, Rotation, 0)
960   Записывает в TileItem.PivotPoint значение RotPivot
961   Если (bScalePosition)
963     Обновляет TileItem.Position операцией *= с Scale
965   Вызывает Canvas->DrawItem(TileItem)
```

<a id="sym-1328863"></a>

## AHUD::DrawMaterialSimple

Source/Runtime/Engine/Private/HUD.cpp, строка 969 · function

```
void AHUD::DrawMaterialSimple(UMaterialInterface * Material,float ScreenX,float ScreenY,float ScreenW,float ScreenH,float Scale,bool bScalePosition)
```

AST · строки 969–980

```
971 Если (IsCanvasValid_WarnIfNot() && Material)
973   Объявляет — FCanvasTileItem TileItem(FVector2D(ScreenX, ScreenY), Material->GetRenderProxy(), FVector2D(ScreenW, ScreenH) * Scale);
974   Если (bScalePosition)
976     Обновляет TileItem.Position операцией *= с Scale
978   Вызывает Canvas->DrawItem(TileItem)
```

<a id="sym-1328864"></a>

## AHUD::DrawTexture

Source/Runtime/Engine/Private/HUD.cpp, строка 982 · function

```
void AHUD::DrawTexture(UTexture * Texture,float ScreenX,float ScreenY,float ScreenW,float ScreenH,float TextureU,float TextureV,float TextureUWidth,float TextureVHeight,FLinearColor Color,EBlendMode BlendMode,float Scale,bool bScalePosition,float Rotation,FVector2D RotPivot)
```

AST · строки 982–996

```
984 Если (IsCanvasValid_WarnIfNot() && Texture)
986   Объявляет — FCanvasTileItem TileItem(FVector2D(ScreenX, ScreenY), Texture->GetResource(), FVector2D(ScreenW, ScreenH) * Scale, FVector2D(TextureU, TextureV), FVector2D(TextureU + TextureUWidth, TextureV + TextureVHeight), Color);
987   Записывает в TileItem.Rotation значение FRotator(0, Rotation, 0)
988   Записывает в TileItem.PivotPoint значение RotPivot
989   Если (bScalePosition)
991     Обновляет TileItem.Position операцией *= с Scale
993   Записывает в TileItem.BlendMode значение FCanvas::BlendToSimpleElementBlend(BlendMode)
994   Вызывает Canvas->DrawItem(TileItem)
```

<a id="sym-1328865"></a>

## AHUD::DrawTextureSimple

Source/Runtime/Engine/Private/HUD.cpp, строка 998 · function

```
void AHUD::DrawTextureSimple(UTexture * Texture,float ScreenX,float ScreenY,float Scale,bool bScalePosition)
```

AST · строки 998–1012

```
1000 Если (IsCanvasValid_WarnIfNot() && Texture)
1002   Объявляет — FCanvasTileItem TileItem(FVector2D(ScreenX, ScreenY), Texture->GetResource(), FLinearColor::White);
1003   Если (bScalePosition)
1005     Обновляет TileItem.Position операцией *= с Scale
1008   Обновляет TileItem.Size операцией *= с Scale
1009   Записывает в TileItem.BlendMode значение SE_BLEND_Translucent
1010   Вызывает Canvas->DrawItem(TileItem)
```

<a id="sym-1328866"></a>

## AHUD::DrawMaterialTriangle

Source/Runtime/Engine/Private/HUD.cpp, строка 1014 · function

```
void AHUD::DrawMaterialTriangle(UMaterialInterface * Material,FVector2D V0_Pos,FVector2D V1_Pos,FVector2D V2_Pos,FVector2D V0_UV,FVector2D V1_UV,FVector2D V2_UV,FLinearColor V0_Color,FLinearColor V1_Color,FLinearColor V2_Color)
```

AST · строки 1014–1025

```
1016 Если (IsCanvasValid_WarnIfNot() && Material)
1018   Объявляет — FCanvasTriangleItem TriangleItem(V0_Pos, V1_Pos, V2_Pos, V0_UV, V1_UV, V2_UV, nullptr);
1019   Записывает в TriangleItem.TriangleList[0].V0_Color значение V0_Color
1020   Записывает в TriangleItem.TriangleList[0].V1_Color значение V1_Color
1021   Записывает в TriangleItem.TriangleList[0].V2_Color значение V2_Color
1022   Записывает в TriangleItem.MaterialRenderProxy значение Material->GetRenderProxy()
1023   Вызывает Canvas->DrawItem(TriangleItem)
```

<a id="sym-1328867"></a>

## AHUD::Project

Source/Runtime/Engine/Private/HUD.cpp, строка 1027 · function

```
FVector AHUD::Project(FVector Location,bool bClampToZeroPlane) const
```

AST · строки 1027–1034

```
1029 Если (IsCanvasValid_WarnIfNot())
1031   Возвращает Canvas->Project(Location, bClampToZeroPlane)
1033 Возвращает FVector(0, 0, 0)
```

<a id="sym-1328868"></a>

## AHUD::Deproject

Source/Runtime/Engine/Private/HUD.cpp, строка 1036 · function

```
void AHUD::Deproject(float ScreenX,float ScreenY,FVector & WorldPosition,FVector & WorldDirection) const
```

AST · строки 1036–1043

```
1038 Записывает в WorldPosition значение WorldDirection = FVector(0, 0, 0)
1039 Если (IsCanvasValid_WarnIfNot())
1041   Вызывает Canvas->Deproject(FVector2D(ScreenX, ScreenY), WorldPosition, WorldDirection)
```

<a id="sym-1328869"></a>

## AHUD::GetActorsInSelectionRectangle

Source/Runtime/Engine/Private/HUD.cpp, строка 1046 · function

```
void AHUD::GetActorsInSelectionRectangle(TSubclassOf<class AActor> ClassFilter,const FVector2D & FirstPoint,const FVector2D & SecondPoint,TArray<AActor * > & OutActors,bool bIncludeNonCollidingComponents,bool bActorMustBeFullyEnclosed)
```

AST · строки 1046–1119

```
1050 Вызывает OutActors.Reset()
1053 Объявляет — FBox2D SelectionRectangle(ForceInit);
1057 Обновляет SelectionRectangle операцией += с FirstPoint
1058 Обновляет SelectionRectangle операцией += с SecondPoint
1062 Объявляет — const FVector BoundsPointMapping[8] = { FVector(1.f, 1.f, 1.f), FVector(1.f, 1.f, -1.f), FVector(1.f, -1.f, 1.f), FVector(1.f, -1.f, -1.f), FVector(-1.f, 1.f, 1.f), FVector(-1.f, 1.f, -1.f), FVector(-1.f, -1.f, 1.f), FVector(-1.f, -1.f, -1.f) };
1076 Цикл — for (TActorIterator<AActor> Itr(GetWorld(), ClassFilter); Itr; ++Itr)
1078   Объявляет — AActor* EachActor = *Itr;
1081   Объявляет — const FBox EachActorBounds = EachActor->GetComponentsBoundingBox(bIncludeNonCollidingComponents);
1084   Объявляет — const FVector BoxCenter = EachActorBounds.GetCenter();
1087   Объявляет — const FVector BoxExtents = EachActorBounds.GetExtent();
1090   Объявляет — FBox2D ActorBox2D(ForceInit);
1091   Цикл — for (uint8 BoundsPointItr = 0; BoundsPointItr < 8; BoundsPointItr++)
1094     Объявляет — const FVector ProjectedWorldLocation = Project(BoxCenter + (BoundsPointMapping[BoundsPointItr] * BoxExtents), true);
1096     Если (ProjectedWorldLocation.Z > 0.f)
1098       Обновляет ActorBox2D операцией += с FVector2D(ProjectedWorldLocation.X, ProjectedWorldLocation.Y)
1102   Если (ActorBox2D.bIsValid)
1105     Если (bActorMustBeFullyEnclosed)
1107       Если (SelectionRectangle.IsInside(ActorBox2D))
1109         Вызывает OutActors.Add(EachActor)
1113     Иначе
1113       Если (SelectionRectangle.Intersect(ActorBox2D))
1115         Вызывает OutActors.Add(EachActor)
```

<a id="sym-1328870"></a>

## AHUD::DrawRect

Source/Runtime/Engine/Private/HUD.cpp, строка 1121 · function

```
void AHUD::DrawRect(FLinearColor Color,float ScreenX,float ScreenY,float Width,float Height)
```

AST · строки 1121–1129

```
1123 Если (IsCanvasValid_WarnIfNot())
1125   Объявляет — FCanvasTileItem TileItem(FVector2D(ScreenX, ScreenY), GWhiteTexture, FVector2D(Width, Height), Color);
1126   Записывает в TileItem.BlendMode значение SE_BLEND_Translucent
1127   Вызывает Canvas->DrawItem(TileItem)
```

<a id="sym-1328871"></a>

## AHUD::DrawLine

Source/Runtime/Engine/Private/HUD.cpp, строка 1131 · function

```
void AHUD::DrawLine(float StartScreenX,float StartScreenY,float EndScreenX,float EndScreenY,FLinearColor LineColor,float LineThickness)
```

AST · строки 1131–1140

```
1133 Если (IsCanvasValid_WarnIfNot())
1135   Объявляет — FCanvasLineItem LineItem(FVector2D(StartScreenX, StartScreenY), FVector2D(EndScreenX, EndScreenY));
1136   Вызывает LineItem.SetColor(LineColor)
1137   Записывает в LineItem.LineThickness значение LineThickness
1138   Вызывает Canvas->DrawItem(LineItem)
```

<a id="sym-1328872"></a>

## AHUD::GetOwningPlayerController

Source/Runtime/Engine/Private/HUD.cpp, строка 1143 · function

```
APlayerController * AHUD::GetOwningPlayerController() const
```

AST · строки 1143–1146

```
1145 Возвращает PlayerOwner
```

<a id="sym-1328873"></a>

## AHUD::GetOwningPawn

Source/Runtime/Engine/Private/HUD.cpp, строка 1148 · function

```
APawn * AHUD::GetOwningPawn() const
```

AST · строки 1148–1151

```
1150 Возвращает PlayerOwner ? PlayerOwner->GetPawn() : nullptr
```

<a id="sym-1328874"></a>

## AHUD::RenderHitBoxes

Source/Runtime/Engine/Private/HUD.cpp, строка 1153 · function

```
void AHUD::RenderHitBoxes(FCanvas * InCanvas)
```

AST · строки 1153–1164

```
1155 Перебор — for (const FHUDHitBox& HitBox : HitBoxMap)
1157   Объявляет — FLinearColor BoxColor = FLinearColor::White;
1158   Если (HitBoxHits.Contains(const_cast<FHUDHitBox*>(&HitBox)))
1160     Записывает в BoxColor значение FLinearColor::Red
1162   Вызывает HitBox.Draw(InCanvas, BoxColor)
```

<a id="sym-1328875"></a>

## AHUD::UpdateHitBoxCandidates

Source/Runtime/Engine/Private/HUD.cpp, строка 1166 · function

```
void AHUD::UpdateHitBoxCandidates(TArray<FVector2D> InContactPoints)
```

AST · строки 1166–1227

```
1168 Вызывает HitBoxHits.Reset()
1169 Перебор — for (FHUDHitBox& HitBox : HitBoxMap)
1171   Объявляет — bool bAdded = false;
1172   Цикл — for (int32 ContactPointIndex = InContactPoints.Num() - 1; ContactPointIndex >= 0; --ContactPointIndex)
1174     Если (HitBox.Contains(InContactPoints[ContactPointIndex]))
1176       Если (!bAdded)
1178         Вызывает HitBoxHits.Add(&HitBox)
1179         Записывает в bAdded значение true
1181       Если (HitBox.ConsumesInput())
1183         Вызывает InContactPoints.RemoveAtSwap(ContactPointIndex)
1185       Иначе
1187         Выходит из ближайшего цикла или switch — break;
1191   Если (InContactPoints.Num() == 0)
1193     Выходит из ближайшего цикла или switch — break;
1197 Объявляет — TSet<FName> NotOverHitBoxes = HitBoxesOver;
1198 Объявляет — TArray<FName> NewlyOverHitBoxes;
1201 Перебор — for (FHUDHitBox* HitBox : HitBoxHits)
1203   Объявляет — const FName HitBoxName = HitBox->GetName();
1204   Если (HitBoxesOver.Contains(HitBoxName))
1206     Вызывает NotOverHitBoxes.Remove(HitBoxName)
1208   Иначе
1210     Вызывает NewlyOverHitBoxes.AddUnique(HitBoxName)
1215 Перебор — for (const FName& HitBoxName : NotOverHitBoxes)
1217   Вызывает NotifyHitBoxEndCursorOver(HitBoxName)
1218   Вызывает HitBoxesOver.Remove(HitBoxName)
1222 Перебор — for (const FName& HitBoxName : NewlyOverHitBoxes)
1224   Вызывает NotifyHitBoxBeginCursorOver(HitBoxName)
1225   Вызывает HitBoxesOver.Add(HitBoxName)
```

<a id="sym-1328876"></a>

## AHUD::GetHitBoxAtCoordinates

Source/Runtime/Engine/Private/HUD.cpp, строка 1229 · function

```
const FHUDHitBox * AHUD::GetHitBoxAtCoordinates(FVector2D InHitLocation,const bool bIsConsumingInput) const
```

AST · строки 1229–1244

```
1231 Если (HitBoxMap.Num() > 0)
1233   Обновляет InHitLocation операцией -= с GetCoordinateOffset()
1235   Перебор — for (const FHUDHitBox& HitBox : HitBoxMap)
1237     Если ((!bIsConsumingInput || HitBox.ConsumesInput()) && HitBox.Contains(InHitLocation))
1239       Возвращает &HitBox
1243 Возвращает nullptr
```

<a id="sym-1328877"></a>

## AHUD::GetHitBoxesAtCoordinates

Source/Runtime/Engine/Private/HUD.cpp, строка 1246 · function

```
void AHUD::GetHitBoxesAtCoordinates(FVector2D InHitLocation,TArray<const FHUDHitBox * > & OutHitBoxes) const
```

AST · строки 1246–1262

```
1248 Вызывает OutHitBoxes.Reset()
1250 Если (HitBoxMap.Num() > 0)
1252   Обновляет InHitLocation операцией -= с GetCoordinateOffset()
1254   Перебор — for (const FHUDHitBox& HitBox : HitBoxMap)
1256     Если (HitBox.Contains(InHitLocation))
1258       Вызывает OutHitBoxes.Add(&HitBox)
```

<a id="sym-1328878"></a>

## AHUD::GetHitBoxWithName

Source/Runtime/Engine/Private/HUD.cpp, строка 1264 · function

```
const FHUDHitBox * AHUD::GetHitBoxWithName(const FName InName) const
```

AST · строки 1264–1274

```
1266 Перебор — for (const FHUDHitBox& HitBox : HitBoxMap)
1268   Если (HitBox.GetName() == InName)
1270     Возвращает &HitBox
1273 Возвращает nullptr
```

<a id="sym-1328879"></a>

## AHUD::AnyCurrentHitBoxHits

Source/Runtime/Engine/Private/HUD.cpp, строка 1276 · function

```
bool AHUD::AnyCurrentHitBoxHits() const
```

AST · строки 1276–1279

```
1278 Возвращает HitBoxHits.Num() != 0
```

<a id="sym-1328880"></a>

## AHUD::UpdateAndDispatchHitBoxClickEvents

Source/Runtime/Engine/Private/HUD.cpp, строка 1281 · function

```
bool AHUD::UpdateAndDispatchHitBoxClickEvents(FVector2D ClickLocation,const EInputEvent InEventType)
```

AST · строки 1281–1334

```
1283 Объявляет — const bool bIsClickEvent = (InEventType == IE_Pressed || InEventType == IE_DoubleClick);
1286 Если ((bIsClickEvent && HitBoxMap.Num() == 0) || (!bIsClickEvent && HitBoxHits.Num() == 0))
1288   Возвращает false
1291 Обновляет ClickLocation операцией += с GetCoordinateOffset()
1293 Объявляет — bool bHit = false;
1296 Если (bIsClickEvent)
1298   Перебор — for (FHUDHitBox& HitBox : HitBoxMap)
1300     Если (HitBox.Contains(ClickLocation))
1302       Записывает в bHit значение true
1304       Вызывает NotifyHitBoxClick(HitBox.GetName())
1306       Если (HitBox.ConsumesInput())
1308         Выходит из ближайшего цикла или switch — break;
1313 Иначе
1315   Перебор — for (FHUDHitBox* HitBoxHit : HitBoxHits)
1317     Если (HitBoxHit->Contains(ClickLocation))
1319       Записывает в bHit значение true
1321       Если (InEventType == IE_Released)
1323         Вызывает NotifyHitBoxRelease(HitBoxHit->GetName())
1326       Если (HitBoxHit->ConsumesInput() == true)
1328         Выходит из ближайшего цикла или switch — break;
1333 Возвращает bHit
```

<a id="sym-1328881"></a>

## AHUD::AddHitBox

Source/Runtime/Engine/Private/HUD.cpp, строка 1336 · function

```
void AHUD::AddHitBox(FVector2D Position,FVector2D Size,FName Name,bool bConsumesInput,int32 Priority)
```

AST · строки 1336–1359

```
1338 Если (GetHitBoxWithName(Name) == nullptr)
1340   Объявляет — bool bAdded = false;
1341   Цикл — for (int32 Index = 0; Index < HitBoxMap.Num(); ++Index)
1343     Если (HitBoxMap[Index].GetPriority() < Priority)
1345       Вызывает HitBoxMap.Insert(FHUDHitBox(Position, Size, Name, bConsumesInput, Priority), Index)
1346       Записывает в bAdded значение true
1347       Выходит из ближайшего цикла или switch — break;
1350   Если (!bAdded)
1352     Вызывает HitBoxMap.Add(FHUDHitBox(Position, Size, Name, bConsumesInput, Priority))
1355 Иначе
1357   Вызывает UE_LOGF(LogHUD, Warning, "Failed to add hitbox named %ls as a hitbox with this name already exists", *Name.ToString())
```

<a id="sym-1328882"></a>

## AHUD::IsCanvasValid_WarnIfNot

Source/Runtime/Engine/Private/HUD.cpp, строка 1361 · function

```
bool AHUD::IsCanvasValid_WarnIfNot() const
```

AST · строки 1361–1372

```
1363 Объявляет — const bool bIsValid = Canvas != nullptr;
1364 Если (!bIsValid)
1366   Вызывает FMessageLog("PIE").Warning() ->AddToken(FUObjectToken::Create(const_cast<AHUD*>(this))) ->AddToken(FTextToken::Create(LOCTEXT("PIE_Warning_Message_CanvasCallOutsideOfDrawCanvas", "Canvas Draw functions may only be called during the handling of the DrawHUD event")))
1371 Возвращает bIsValid
```

<a id="sym-1328883"></a>

## FHardwareInfo::RegisterHardwareInfo

Source/Runtime/Engine/Private/HardwareInfo.cpp, строка 19 · function

```
void FHardwareInfo::RegisterHardwareInfo(const FName SpecIdentifier,const FString & HardwareInfo)
```

AST · строки 19–27

```
22 Вызывает check( SpecIdentifier == NAME_RHI || SpecIdentifier == NAME_TextureFormat || SpecIdentifier == NAME_DeviceType )
26 Вызывает HardwareDetailsMap.Add( SpecIdentifier, HardwareInfo )
```

<a id="sym-1328884"></a>

## FHardwareInfo::GetHardwareInfo

Source/Runtime/Engine/Private/HardwareInfo.cpp, строка 29 · function

```
FString FHardwareInfo::GetHardwareInfo(const FName SpecIdentifier)
```

Возвращает результат HardwareDetailsMap.FindRef с аргументами SpecIdentifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает HardwareDetailsMap.FindRef(SpecIdentifier)
```

<a id="sym-1328885"></a>

## FHardwareInfo::GetHardwareDetailsString

Source/Runtime/Engine/Private/HardwareInfo.cpp, строка 34 · function

```
const FString FHardwareInfo::GetHardwareDetailsString()
```

AST · строки 34–54

```
36 Объявляет — FString DetailsString;
38 Объявляет — int32 DetailsAdded = 0;
40 Цикл — for( TMap< FName, FString >::TConstIterator SpecIt( HardwareDetailsMap ); SpecIt; ++SpecIt )
43   Если ( DetailsAdded++ > 0 )
45     Обновляет DetailsString операцией += с TEXT( ", " )
48   Объявляет — FString SpecID = SpecIt.Key().ToString();
49   Объявляет — FString SpecValue = SpecIt.Value();
51   Обновляет DetailsString операцией += с ( ( SpecID + TEXT( "=" ) ) + SpecValue )
53 Возвращает DetailsString
```

<a id="sym-1328886"></a>

## __anon8fd233250102

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 100 · function

```
__anon8fd233250102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — []
101 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1328887"></a>

## FoliageCVarSinkFunction

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 174 · function

```
void FoliageCVarSinkFunction()
```

AST с фрагментами · строки 174–198

```
176 Объявляет — static float CachedFoliageDensityScale = 1.0f;
177 Объявляет — float FoliageDensityScale = CVarFoliageDensityScale.GetValueOnGameThread();
179 Если (FoliageDensityScale != CachedFoliageDensityScale)
181   Записывает в CachedFoliageDensityScale значение FoliageDensityScale
182   Записывает в FoliageDensityScale значение FMath::Clamp(FoliageDensityScale, 0.0f, 1.0f)
184   Перебор — for (auto* Component : TObjectRange<UHierarchicalInstancedStaticMeshComponent>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage))
186     Ветка препроцессора — #if WITH_EDITOR
187       Если (Component->bCanEnableDensityScaling)
187         Операция — 
190     Если (Component->bEnableDensityScaling && Component->CurrentDensityScaling != FoliageDensityScale)
192       Записывает в Component->CurrentDensityScaling значение FoliageDensityScale
193       Вызывает Component->BuildTreeIfOutdated(/*Async*/true, /*ForceUpdate*/true)
```

<a id="sym-1328888"></a>

## CVarFoliageSink

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 200 · prototype

```
FAutoConsoleVariableSink CVarFoliageSink(FConsoleCommandDelegate::CreateStatic (& FoliageCVarSinkFunction))
```

Реализация для этой записи пока не установлена.

<a id="sym-1328889"></a>

## UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::FClusterBuilder

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 205 · function

```
UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::FClusterBuilder(TArray<FMatrix> InTransforms,TArray<float> InCustomDataFloats,int32 InNumCustomDataFloats,const FBox & InInstBox,int32 InMaxInstancesPerLeaf,float InDensityScaling,int32 InInstancingRandomSeed,bool InGenerateInstanceScalingRange)
```

Границы Ctags · строки 205–216

```
215 Пустое тело функции.
```

<a id="sym-1328890"></a>

## UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::Split

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 218 · function

```
void UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::Split(int32 InNum)
```

Границы Ctags · строки 218–232

```
220 Вызывает checkSlow(InNum)
221 Вызывает Clusters.Reset()
222 Вызывает Split(0, InNum - 1)
223 Вызывает Clusters.Sort()
224 Вызывает checkSlow(Clusters.Num() > 0)
225 Объявляет — int32 At = 0;
226 Перебор — for (auto& Cluster : Clusters)
228   Вызывает checkSlow(At == Cluster.Start)
229   Обновляет At операцией += с Cluster.Num
231 Вызывает checkSlow(At == InNum)
```

<a id="sym-1328891"></a>

## UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::Split

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 234 · function

```
void UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::Split(int32 Start,int32 End)
```

Границы Ctags · строки 234–296

```
236 Объявляет — int32 NumRange = 1 + End - Start;
237 Объявляет — FBox ClusterBounds(ForceInit);
238 Цикл — for (int32 Index = Start; Index <= End; Index++)
240   Обновляет ClusterBounds операцией += с SortPoints[SortIndex[Index]]
242 Если (NumRange <= BranchingFactor)
244   Вызывает Clusters.Add(FRunPair(Start, NumRange))
245   Завершает вызов без значения
247 Вызывает checkSlow(NumRange >= 2)
248 Вызывает SortPairs.Reset()
249 Объявляет — int32 BestAxis = -1;
250 Объявляет — float BestAxisValue = -1.0f;
251 Цикл — for (int32 Axis = 0; Axis < 3; Axis++)
253   Объявляет — float ThisAxisValue = ClusterBounds.Max[Axis] - ClusterBounds.Min[Axis];
254   Если (!Axis || ThisAxisValue > BestAxisValue)
256     Записывает в BestAxis значение Axis
257     Записывает в BestAxisValue значение ThisAxisValue
260 Цикл — for (int32 Index = Start; Index <= End; Index++)
262   Объявляет — FSortPair Pair;
264   Записывает в Pair.Index значение SortIndex[Index]
265   Записывает в Pair.d значение SortPoints[Pair.Index][BestAxis]
266   Вызывает SortPairs.Add(Pair)
268 Вызывает SortPairs.Sort()
269 Цикл — for (int32 Index = Start; Index <= End; Index++)
271   Записывает в SortIndex[Index] значение SortPairs[Index - Start].Index
274 Объявляет — int32 Half = NumRange / 2;
276 Объявляет — int32 EndLeft = Start + Half - 1;
277 Объявляет — int32 StartRight = 1 + End - Half;
279 Если (NumRange & 1)
281   Если (SortPairs[Half].d - SortPairs[Half - 1].d < SortPairs[Half + 1].d - SortPairs[Half].d)
283     Операция — EndLeft++
285   Иначе
287     Операция — StartRight--
290 Вызывает checkSlow(EndLeft + 1 == StartRight)
291 Вызывает checkSlow(EndLeft >= Start)
292 Вызывает checkSlow(End >= StartRight)
294 Вызывает Split(Start, EndLeft)
295 Вызывает Split(StartRight, End)
```

<a id="sym-1328892"></a>

## UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::BuildInstanceBuffer

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 298 · function

```
void UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::BuildInstanceBuffer()
```

Границы Ctags · строки 298–331

```
301 Объявляет — FRandomStream RandomStream = FRandomStream(InstancingRandomSeed);
302 Записывает в BuiltInstanceData значение MakeUnique<FStaticMeshInstanceData>(/*bInUseHalfFloat = */true)
304 Объявляет — int32 NumInstances = Result->InstanceReorderTable.Num();
305 Объявляет — int32 NumRenderInstances = Result->SortedInstances.Num();
307 Если (NumRenderInstances > 0)
309   Вызывает BuiltInstanceData->AllocateInstances(NumRenderInstances, NumCustomDataFloats, GIsEditor ? EResizeBufferFlags::AllowSlackOnGrow|EResizeBufferFlags::AllowSlackOnReduce : EResizeBufferFlags::None, false)
311   Объявляет — FVector2D LightmapUVBias = FVector2D(-1.0f, -1.0f);
312   Объявляет — FVector2D ShadowmapUVBias = FVector2D(-1.0f, -1.0f);
315   Цикл — for (int32 i = 0; i < NumInstances; ++i)
317     Объявляет — int32 RenderIndex = Result->InstanceReorderTable[i];
318     Объявляет — float RandomID = RandomStream.GetFraction();
319     Если (RenderIndex >= 0)
322       Вызывает BuiltInstanceData->SetInstance(RenderIndex, FMatrix44f(Transforms[i]), RandomID, LightmapUVBias, ShadowmapUVBias)
323       Цикл — for (int32 DataIndex = 0; DataIndex < NumCustomDataFloats; ++DataIndex)
325         Вызывает BuiltInstanceData->SetInstanceCustomData(RenderIndex, DataIndex, CustomDataFloats[NumCustomDataFloats * i + DataIndex])
```

<a id="sym-1328893"></a>

## UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::Init

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 333 · function

```
void UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::Init()
```

Границы Ctags · строки 333–373

```
335 Вызывает SortIndex.Empty()
336 Вызывает SortPoints.SetNumUninitialized(OriginalNum)
338 Объявляет — FRandomStream DensityRand = FRandomStream(InstancingRandomSeed);
340 Вызывает SortIndex.Empty(OriginalNum*DensityScaling)
342 Цикл — for (int32 Index = 0; Index < OriginalNum; Index++)
344   Записывает в SortPoints[Index] значение Transforms[Index].GetOrigin()
346   Если (DensityScaling < 1.0f && DensityRand.GetFraction() > DensityScaling)
348     Переходит к следующей итерации — continue;
351   Вызывает SortIndex.Add(Index)
354 Записывает в Num значение SortIndex.Num()
356 Записывает в OcclusionLayerTarget значение CVarMaxOcclusionQueriesPerComponent.GetValueOnAnyThread()
357 Объявляет — int32 MinInstancesPerOcclusionQuery = CVarMinInstancesPerOcclusionQuery.GetValueOnAnyThread();
359 Если (Num / MinInstancesPerOcclusionQuery < OcclusionLayerTarget)
361   Записывает в OcclusionLayerTarget значение Num / MinInstancesPerOcclusionQuery
362   Если (OcclusionLayerTarget < CVarMinOcclusionQueriesPerComponent.GetValueOnAnyThread())
364     Записывает в OcclusionLayerTarget значение 0
367 Записывает в InternalNodeBranchingFactor значение CVarFoliageSplitFactor.GetValueOnAnyThread()
369 Если (Num / MaxInstancesPerLeaf < InternalNodeBranchingFactor)
371   Записывает в MaxInstancesPerLeaf значение FMath::Clamp<int32>(Num / InternalNodeBranchingFactor, 1, 1024)
```

<a id="sym-1328894"></a>

## UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::BuildTreeAndBufferAsync

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 376 · function

```
void UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::BuildTreeAndBufferAsync(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Границы Ctags · строки 376–386

```
378 Ветка препроцессора — #if WITH_EDITOR
379   Если (!FMath::IsNearlyZero(GDebugBuildTreeAsyncDelayInSeconds))
381     Вызывает UE_LOGF(LogStaticMesh, Warning, "BuildTree Debug Delay %5.1f (CVar foliage.DebugBuildTreeAsyncDelayInSeconds)", GDebugBuildTreeAsyncDelayInSeconds)
382     Вызывает FPlatformProcess::Sleep(GDebugBuildTreeAsyncDelayInSeconds)
385 Вызывает BuildTreeAndBuffer()
```

<a id="sym-1328895"></a>

## UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::BuildTreeAndBuffer

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 388 · function

```
void UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::BuildTreeAndBuffer()
```

Границы Ctags · строки 388–392

```
390 Вызывает BuildTree()
391 Вызывает BuildInstanceBuffer()
```

<a id="sym-1328896"></a>

## UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::BuildTree

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 394 · function

```
void UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::BuildTree()
```

Границы Ctags · строки 394–651

```
396 Вызывает Init()
398 Записывает в Result значение MakeUnique<FClusterTree>()
400 Если (Num == 0)
405   Вызывает Result->InstanceReorderTable.Init(INDEX_NONE, OriginalNum)
406   Завершает вызов без значения
409 Объявляет — bool bIsOcclusionLayer = false;
410 Записывает в BranchingFactor значение MaxInstancesPerLeaf
411 Если (BranchingFactor > 2 && OcclusionLayerTarget && Num / BranchingFactor <= OcclusionLayerTarget)
413   Записывает в BranchingFactor значение FMath::Max<int32>(2, (Num + OcclusionLayerTarget - 1) / OcclusionLayerTarget)
414   Записывает в OcclusionLayerTarget значение 0
415   Записывает в bIsOcclusionLayer значение true
417 Вызывает Split(Num)
418 Если (bIsOcclusionLayer)
420   Записывает в Result->OutOcclusionLayerNum значение Clusters.Num()
421   Записывает в bIsOcclusionLayer значение false
424 Вызывает Result->SortedInstances.Append(SortIndex)
426 Записывает в NumRoots значение Clusters.Num()
427 Вызывает Result->Nodes.Init(FClusterNode(), Clusters.Num())
429 Цикл — for (int32 Index = 0; Index < NumRoots; Index++)
431   Объявляет — FClusterNode& Node = Result->Nodes[Index];
432   Записывает в Node.FirstInstance значение Clusters[Index].Start
433   Записывает в Node.LastInstance значение Clusters[Index].Start + Clusters[Index].Num - 1
434   Объявляет — FBox NodeBox(ForceInit);
435   Цикл — for (int32 InstanceIndex = Node.FirstInstance; InstanceIndex <= Node.LastInstance; InstanceIndex++)
437     Объявляет — const FMatrix& ThisInstTrans = Transforms[Result->SortedInstances[InstanceIndex]];
438     Объявляет — FBox ThisInstBox = InstBox.TransformBy(ThisInstTrans);
439     Обновляет NodeBox операцией += с ThisInstBox
441     Если (GenerateInstanceScalingRange)
443       Объявляет — FVector3f CurrentScale(ThisInstTrans.GetScaleVector());
445       Записывает в Node.MinInstanceScale значение Node.MinInstanceScale.ComponentMin(CurrentScale)
446       Записывает в Node.MaxInstanceScale значение Node.MaxInstanceScale.ComponentMax(CurrentScale)
449   Записывает в Node.BoundMin значение (FVector3f)NodeBox.Min
450   Записывает в Node.BoundMax значение (FVector3f)NodeBox.Max
452 Объявляет — TArray<int32> NodesPerLevel;
453 Вызывает NodesPerLevel.Add(NumRoots)
454 Объявляет — int32 LOD = 0;
456 Объявляет — TArray<int32> InverseSortIndex;
457 Объявляет — TArray<int32> RemapSortIndex;
458 Объявляет — TArray<int32> InverseInstanceIndex;
459 Объявляет — TArray<int32> OldInstanceIndex;
460 Объявляет — TArray<int32> LevelStarts;
461 Объявляет — TArray<int32> InverseChildIndex;
462 Объявляет — TArray<FClusterNode> OldNodes;
464 Цикл с условием — while (NumRoots > 1)
466   Вызывает SortIndex.Reset()
467   Вызывает SortPoints.Reset()
468   Вызывает SortIndex.AddUninitialized(NumRoots)
469   Вызывает SortPoints.AddUninitialized(NumRoots)
470   Цикл — for (int32 Index = 0; Index < NumRoots; Index++)
472     Записывает в SortIndex[Index] значение Index
473     Объявляет — FClusterNode& Node = Result->Nodes[Index];
474     Записывает в SortPoints[Index] значение (FVector)(Node.BoundMin + Node.BoundMax) * 0.5f
476   Записывает в BranchingFactor значение InternalNodeBranchingFactor
477   Если (BranchingFactor > 2 && OcclusionLayerTarget && NumRoots / BranchingFactor <= OcclusionLayerTarget)
479     Записывает в BranchingFactor значение FMath::Max<int32>(2, (NumRoots + OcclusionLayerTarget - 1) / OcclusionLayerTarget)
480     Записывает в OcclusionLayerTarget значение 0
481     Записывает в bIsOcclusionLayer значение true
483   Вызывает Split(NumRoots)
484   Если (bIsOcclusionLayer)
486     Записывает в Result->OutOcclusionLayerNum значение Clusters.Num()
487     Записывает в bIsOcclusionLayer значение false
490   Вызывает InverseSortIndex.Reset()
491   Вызывает InverseSortIndex.AddUninitialized(NumRoots)
492   Цикл — for (int32 Index = 0; Index < NumRoots; Index++)
494     Записывает в InverseSortIndex[SortIndex[Index]] значение Index
499   Вызывает RemapSortIndex.Reset()
500   Вызывает RemapSortIndex.AddUninitialized(Num)
501   Объявляет — int32 OutIndex = 0;
502   Цикл — for (int32 Index = 0; Index < NumRoots; Index++)
504     Объявляет — FClusterNode& Node = Result->Nodes[SortIndex[Index]];
505     Цикл — for (int32 InstanceIndex = Node.FirstInstance; InstanceIndex <= Node.LastInstance; InstanceIndex++)
507       Записывает в RemapSortIndex[OutIndex++] значение InstanceIndex
510   Вызывает InverseInstanceIndex.Reset()
511   Вызывает InverseInstanceIndex.AddUninitialized(Num)
512   Цикл — for (int32 Index = 0; Index < Num; Index++)
514     Записывает в InverseInstanceIndex[RemapSortIndex[Index]] значение Index
516   Цикл — for (int32 Index = 0; Index < Result->Nodes.Num(); Index++)
518     Объявляет — FClusterNode& Node = Result->Nodes[Index];
519     Записывает в Node.FirstInstance значение InverseInstanceIndex[Node.FirstInstance]
520     Записывает в Node.LastInstance значение InverseInstanceIndex[Node.LastInstance]
522   Вызывает OldInstanceIndex.Reset()
523   Вызывает Swap(OldInstanceIndex, Result->SortedInstances)
524   Вызывает Result->SortedInstances.AddUninitialized(Num)
525   Цикл — for (int32 Index = 0; Index < Num; Index++)
527     Записывает в Result->SortedInstances[Index] значение OldInstanceIndex[RemapSortIndex[Index]]
532   Вызывает RemapSortIndex.Reset()
533   Объявляет — int32 NewNum = Result->Nodes.Num() + Clusters.Num();
535   Вызывает RemapSortIndex.AddUninitialized(NewNum)
536   Вызывает LevelStarts.Reset()
537   Вызывает LevelStarts.Add(Clusters.Num())
538   Цикл — for (int32 Index = 0; Index < NodesPerLevel.Num() - 1; Index++)
540     Вызывает LevelStarts.Add(LevelStarts[Index] + NodesPerLevel[Index])
543   Цикл — for (int32 Index = 0; Index < NumRoots; Index++)
545     Объявляет — FClusterNode& Node = Result->Nodes[SortIndex[Index]];
546     Записывает в RemapSortIndex[LevelStarts[0]++] значение SortIndex[Index]
548     Объявляет — int32 LeftIndex = Node.FirstChild;
549     Объявляет — int32 RightIndex = Node.LastChild;
550     Объявляет — int32 LevelIndex = 1;
551     Цикл с условием — while (RightIndex >= 0)
553       Объявляет — int32 NextLeftIndex = MAX_int32;
554       Объявляет — int32 NextRightIndex = -1;
555       Цикл — for (int32 ChildIndex = LeftIndex; ChildIndex <= RightIndex; ChildIndex++)
557         Записывает в RemapSortIndex[LevelStarts[LevelIndex]++] значение ChildIndex
558         Объявляет — int32 LeftChild = Result->Nodes[ChildIndex].FirstChild;
559         Объявляет — int32 RightChild = Result->Nodes[ChildIndex].LastChild;
560         Если (LeftChild >= 0 && LeftChild < NextLeftIndex)
562           Записывает в NextLeftIndex значение LeftChild
564         Если (RightChild >= 0 && RightChild > NextRightIndex)
566           Записывает в NextRightIndex значение RightChild
569       Записывает в LeftIndex значение NextLeftIndex
570       Записывает в RightIndex значение NextRightIndex
571       Операция — LevelIndex++
574   Вызывает checkSlow(LevelStarts[LevelStarts.Num() - 1] == NewNum)
575   Вызывает InverseChildIndex.Reset()
577   Вызывает InverseChildIndex.AddUninitialized(NewNum)
578   Цикл — for (int32 Index = Clusters.Num(); Index < NewNum; Index++)
580     Записывает в InverseChildIndex[RemapSortIndex[Index]] значение Index
582   Цикл — for (int32 Index = 0; Index < Result->Nodes.Num(); Index++)
584     Объявляет — FClusterNode& Node = Result->Nodes[Index];
585     Если (Node.FirstChild >= 0)
587       Записывает в Node.FirstChild значение InverseChildIndex[Node.FirstChild]
588       Записывает в Node.LastChild значение InverseChildIndex[Node.LastChild]
592   Вызывает Swap(OldNodes, Result->Nodes)
593   Вызывает Result->Nodes.Empty(NewNum)
594   Цикл — for (int32 Index = 0; Index < Clusters.Num(); Index++)
596     Вызывает Result->Nodes.Add(FClusterNode())
598   Вызывает Result->Nodes.AddUninitialized(OldNodes.Num())
599   Цикл — for (int32 Index = 0; Index < OldNodes.Num(); Index++)
601     Записывает в Result->Nodes[InverseChildIndex[Index]] значение OldNodes[Index]
604   Объявляет — int32 OldIndex = Clusters.Num();
605   Объявляет — int32 InstanceTracker = 0;
606   Цикл — for (int32 Index = 0; Index < Clusters.Num(); Index++)
608     Объявляет — FClusterNode& Node = Result->Nodes[Index];
609     Записывает в Node.FirstChild значение OldIndex
610     Обновляет OldIndex операцией += с Clusters[Index].Num
611     Записывает в Node.LastChild значение OldIndex - 1
612     Записывает в Node.FirstInstance значение Result->Nodes[Node.FirstChild].FirstInstance
613     Вызывает checkSlow(Node.FirstInstance == InstanceTracker)
614     Записывает в Node.LastInstance значение Result->Nodes[Node.LastChild].LastInstance
615     Записывает в InstanceTracker значение Node.LastInstance + 1
616     Вызывает checkSlow(InstanceTracker <= Num)
617     Объявляет — FBox NodeBox(ForceInit);
618     Цикл — for (int32 ChildIndex = Node.FirstChild; ChildIndex <= Node.LastChild; ChildIndex++)
620       Объявляет — FClusterNode& ChildNode = Result->Nodes[ChildIndex];
621       Обновляет NodeBox операцией += с (FVector)ChildNode.BoundMin
622       Обновляет NodeBox операцией += с (FVector)ChildNode.BoundMax
624       Если (GenerateInstanceScalingRange)
626         Записывает в Node.MinInstanceScale значение Node.MinInstanceScale.ComponentMin(ChildNode.MinInstanceScale)
627         Записывает в Node.MaxInstanceScale значение Node.MaxInstanceScale.ComponentMax(ChildNode.MaxInstanceScale)
630     Записывает в Node.BoundMin значение (FVector3f)NodeBox.Min
631     Записывает в Node.BoundMax значение (FVector3f)NodeBox.Max
633   Записывает в NumRoots значение Clusters.Num()
634   Вызывает NodesPerLevel.Insert(NumRoots, 0)
639 Вызывает Result->InstanceReorderTable.Init(INDEX_NONE, OriginalNum)
640 Цикл — for (int32 Index = 0; Index < Num; Index++)
642   Записывает в Result->InstanceReorderTable[Result->SortedInstances[Index]] значение Index
646 Если (!GenerateInstanceScalingRange)
648   Записывает в Result->Nodes[0].MinInstanceScale значение FVector3f::OneVector
649   Записывает в Result->Nodes[0].MaxInstanceScale значение FVector3f::OneVector
```

<a id="sym-1328897"></a>

## UHierarchicalInstancedStaticMeshComponent::FClusterTree::PrintLevel

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 653 · function

```
bool UHierarchicalInstancedStaticMeshComponent::FClusterTree::PrintLevel(int32 NodeIndex,int32 Level,int32 CurrentLevel,int32 Parent)
```

Границы Ctags · строки 653–684

```
655 Объявляет — const FClusterNode& Node = Nodes[NodeIndex];
656 Если (Level == CurrentLevel)
658   Вызывает UE_LOGF(LogConsoleResponse, Display, "Level %2d  Parent %3d", Level, Parent )
662   Объявляет — FVector Extent(Node.BoundMax - Node.BoundMin);
663   Вызывает UE_LOGF(LogConsoleResponse, Display, "    Bound (%5.1f, %5.1f, %5.1f) [(%5.1f, %5.1f, %5.1f) - (%5.1f, %5.1f, %5.1f)]", Extent.X, Extent.Y, Extent.Z, Node.BoundMin.X, Node.BoundMin.Y, Node.BoundMin.Z, Node.BoundMax.X, Node.BoundMax.Y, Node.BoundMax.Z )
668   Вызывает UE_LOGF(LogConsoleResponse, Display, "    children %3d [%3d,%3d]   instances %3d [%3d,%3d]", (Node.FirstChild < 0) ? 0 : 1 + Node.LastChild - Node.FirstChild, Node.FirstChild, Node.LastChild, 1 + Node.LastInstance - Node.FirstInstance, Node.FirstInstance, Node.LastInstance )
672   Возвращает true
674 Иначе
674   Если (Node.FirstChild < 0)
676     Возвращает false
678 Объявляет — bool Ret = false;
679 Цикл — for (int32 Child = Node.FirstChild; Child <= Node.LastChild; Child++)
681   Записывает в Ret значение PrintLevel(Child, Level, CurrentLevel + 1, NodeIndex) || Ret
683 Возвращает Ret
```

<a id="sym-1328898"></a>

## TestFoliage

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 686 · function

```
void TestFoliage(const TArray<FString> & Args)
```

AST · строки 686–723

```
688 Вызывает UE_LOGF(LogConsoleResponse, Display, "Running Foliage test.")
689 Объявляет — TArray<FInstancedStaticMeshInstanceData> Instances;
691 Объявляет — FMatrix Temp;
692 Вызывает Temp.SetIdentity()
693 Объявляет — FRandomStream RandomStream(0x238946);
694 Цикл — for (int32 i = 0; i < 1000; i++)
696   Вызывает Instances.Add(FInstancedStaticMeshInstanceData())
697   Вызывает Temp.SetOrigin(FVector(RandomStream.FRandRange(0.0f, 1.0f), RandomStream.FRandRange(0.0f, 1.0f), 0.0f) * 10000.0f)
698   Записывает в Instances[i].Transform значение Temp
701 Объявляет — FBox TempBox(ForceInit);
702 Обновляет TempBox операцией += с FVector(-100.0f, -100.0f, -100.0f)
703 Обновляет TempBox операцией += с FVector(100.0f, 100.0f, 100.0f)
705 Объявляет — TArray<FMatrix> InstanceTransforms;
706 Объявляет — TArray<float> InstanceCustomDataDummy;
707 Вызывает InstanceTransforms.AddUninitialized(Instances.Num())
708 Цикл — for (int32 Index = 0; Index < Instances.Num(); Index++)
710   Записывает в InstanceTransforms[Index] значение Instances[Index].Transform
713 Объявляет — UHierarchicalInstancedStaticMeshComponent::FClusterBuilder Builder(InstanceTransforms, InstanceCustomDataDummy, 0, TempBox, 16, 1.0f, 1, 0);
714 Вызывает Builder.BuildTree()
716 Объявляет — int32 Level = 0;
718 Вызывает UE_LOGF(LogConsoleResponse, Display, "-----")
720 Цикл с условием — while(Builder.Result->PrintLevel(0, Level++, 0, -1))
```

<a id="sym-1328899"></a>

## FreezeFoliageCulling

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 736 · function

```
void FreezeFoliageCulling(const TArray<FString> & Args)
```

AST · строки 736–743

```
738 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
739   Вызывает UE_LOGF(LogConsoleResponse, Display, "Freezing Foliage Culling.")
740   Операция — GDebugTag++
741   Записывает в GCaptureDebugRuns значение GDebugTag
```

<a id="sym-1328900"></a>

## UnFreezeFoliageCulling

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 751 · function

```
void UnFreezeFoliageCulling(const TArray<FString> & Args)
```

AST · строки 751–758

```
753 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
754   Вызывает UE_LOGF(LogConsoleResponse, Display, "Unfreezing Foliage Culling.")
755   Операция — GDebugTag++
756   Записывает в GCaptureDebugRuns значение 0
```

<a id="sym-1328901"></a>

## ToggleFreezeFoliageCulling

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 766 · function

```
void ToggleFreezeFoliageCulling()
```

AST · строки 766–780

```
768 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
769   Объявляет — TArray<FString> Args;
771   Если (GCaptureDebugRuns == 0)
773     Вызывает FreezeFoliageCulling(Args)
775   Иначе
777     Вызывает UnFreezeFoliageCulling(Args)
```

<a id="sym-1328902"></a>

## FHierarchicalStaticMeshSceneProxy::GetTypeHash

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 784 · function

```
SIZE_T FHierarchicalStaticMeshSceneProxy::GetTypeHash() const
```

AST · строки 784–788

```
786 Объявляет — static size_t UniquePointer;
787 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1328903"></a>

## FHierarchicalStaticMeshSceneProxy::FHierarchicalStaticMeshSceneProxy

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 790 · function

```
FHierarchicalStaticMeshSceneProxy::FHierarchicalStaticMeshSceneProxy(UHierarchicalInstancedStaticMeshComponent * InComponent,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 790–820

```
791 Инициализирует — : FInstancedStaticMeshSceneProxy((UInstancedStaticMeshComponent*)InComponent, InFeatureLevel) , ClusterTreePtr(InComponent->ClusterTreePtr.ToSharedRef()) , ClusterTree(*InComponent->ClusterTreePtr) , UnbuiltBounds(InComponent->UnbuiltInstanceBoundsList) , FirstUnbuiltIndex(InComponent->NumBuiltInstances > 0 ? InComponent->NumBuiltInstances : InComponent->NumBuiltRenderInstances) , InstanceCountToRender(InComponent->InstanceCountToRender) , ViewRelevance(InComponent->GetViewRelevanceType()) , bDitheredLODTransitions(InComponent->SupportsDitheredLODTransitions(GetScene().GetShaderPlatform())) , SceneProxyCreatedFrameNumberRenderThread(UINT32_MAX) #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) , CaptureTag(0)
804 Вызывает SetupOcclusion(InComponent)
807 Записывает в bVisibleInLumenScene значение false
809 Записывает в bIsHierarchicalInstancedStaticMesh значение true
810 Записывает в bIsLandscapeGrass значение (ViewRelevance == EHISMViewRelevanceType::Grass)
812 Ветка препроцессора — #if RHI_RAYTRACING
813   Записывает в bDynamicRayTracingInstances значение true
817 Объявляет — float LODDistanceScale = InComponent->InstanceLODDistanceScale * CVarFoliageLODDistanceScale.GetValueOnGameThread();
818 Записывает в UserData_AllInstances.LODDistanceScale значение LODDistanceScale
819 Записывает в UserData_AllInstances.AverageInstancesScale значение InComponent->GetAverageScale()
```

<a id="sym-1328904"></a>

## FHierarchicalStaticMeshSceneProxy::SetupOcclusion

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 822 · function

```
void FHierarchicalStaticMeshSceneProxy::SetupOcclusion(UHierarchicalInstancedStaticMeshComponent * InComponent)
```

AST · строки 822–871

```
824 Записывает в FirstOcclusionNode значение 0
825 Записывает в LastOcclusionNode значение 0
826 Если (ClusterTree.Num() && InComponent->OcclusionLayerNumNodes)
828   Цикл с условием — while (true)
830     Объявляет — int32 NextFirstOcclusionNode = ClusterTree[FirstOcclusionNode].FirstChild;
831     Объявляет — int32 NextLastOcclusionNode = ClusterTree[LastOcclusionNode].LastChild;
833     Если (NextFirstOcclusionNode < 0 || NextLastOcclusionNode < 0)
835       Выходит из ближайшего цикла или switch — break;
837     Объявляет — int32 NumNodes = 1 + NextLastOcclusionNode - NextFirstOcclusionNode;
838     Если (NumNodes > InComponent->OcclusionLayerNumNodes)
840       Выходит из ближайшего цикла или switch — break;
842     Записывает в FirstOcclusionNode значение NextFirstOcclusionNode
843     Записывает в LastOcclusionNode значение NextLastOcclusionNode
846 Объявляет — int32 NumNodes = 1 + LastOcclusionNode - FirstOcclusionNode;
847 Если (NumNodes < 2)
849   Записывает в FirstOcclusionNode значение -1
850   Записывает в LastOcclusionNode значение -1
851   Записывает в NumNodes значение 0
852   Если (ClusterTree.Num())
857 Иначе
861   Вызывает OcclusionBounds.Reserve(NumNodes)
862   Объявляет — FMatrix XForm = InComponent->GetRenderMatrix();
864   Объявляет — const float MaxWorldPositionOffset = GetMaxWorldPositionOffsetExtent();
866   Цикл — for (int32 Index = FirstOcclusionNode; Index <= LastOcclusionNode; Index++)
868     Вызывает OcclusionBounds.Add(FBoxSphereBounds(FBox(ClusterTree[Index].BoundMin, ClusterTree[Index].BoundMax).ExpandBy(MaxWorldPositionOffset).TransformBy(XForm)))
```

<a id="sym-1328905"></a>

## FHierarchicalStaticMeshSceneProxy::CreateRenderThreadResources

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 873 · function

```
void FHierarchicalStaticMeshSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

AST · строки 873–877

```
875 Вызывает FInstancedStaticMeshSceneProxy::CreateRenderThreadResources(RHICmdList)
876 Записывает в SceneProxyCreatedFrameNumberRenderThread значение GFrameNumberRenderThread
```

<a id="sym-1328906"></a>

## FHierarchicalStaticMeshSceneProxy::GetViewRelevance

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 879 · function

```
FPrimitiveViewRelevance FHierarchicalStaticMeshSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 879–910

```
881 Объявляет — FPrimitiveViewRelevance Result;
882 Объявляет — bool bShowInstancedMesh = true;
883 Выбор ветви — switch (ViewRelevance)
885   Ветка EHISMViewRelevanceType::Grass
886     Записывает в bShowInstancedMesh значение View->Family->EngineShowFlags.InstancedGrass
887     Выходит из ближайшего цикла или switch — break;
888   Ветка EHISMViewRelevanceType::Foliage
889     Записывает в bShowInstancedMesh значение View->Family->EngineShowFlags.InstancedFoliage
890     Выходит из ближайшего цикла или switch — break;
891   Ветка EHISMViewRelevanceType::HISM
892     Записывает в bShowInstancedMesh значение View->Family->EngineShowFlags.InstancedStaticMeshes
893     Выходит из ближайшего цикла или switch — break;
894   Ветка default
895     Выходит из ближайшего цикла или switch — break;
897 Если (bShowInstancedMesh)
899   Записывает в Result значение FStaticMeshSceneProxy::GetViewRelevance(View)
900   Записывает в Result.bDynamicRelevance значение true
901   Записывает в Result.bStaticRelevance значение false
904   Если (RuntimeVirtualTextures.Num() > 0 && !ShouldRenderInMainPass())
906     Записывает в Result.bDynamicRelevance значение false
909 Возвращает Result
```

<a id="sym-1328907"></a>

## FHierarchicalStaticMeshSceneProxy::DrawStaticElements

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 912 · function

```
void FHierarchicalStaticMeshSceneProxy::DrawStaticElements(FStaticPrimitiveDrawInterface * PDI)
```

AST · строки 912–920

```
914 Если (RuntimeVirtualTextures.Num() > 0)
918   Вызывает FInstancedStaticMeshSceneProxy::DrawStaticElements(PDI)
```

<a id="sym-1328908"></a>

## FHierarchicalStaticMeshSceneProxy::ApplyWorldOffset

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 922 · function

```
void FHierarchicalStaticMeshSceneProxy::ApplyWorldOffset(FRHICommandListBase & RHICmdList,FVector InOffset)
```

AST · строки 922–930

```
924 Вызывает FInstancedStaticMeshSceneProxy::ApplyWorldOffset(RHICmdList, InOffset)
926 Перебор — for (FBoxSphereBounds& Item : OcclusionBounds)
928   Обновляет Item.Origin операцией += с InOffset
```

<a id="sym-1328909"></a>

## FFoliageRenderInstanceParams::FFoliageRenderInstanceParams

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 942 · function

```
FFoliageRenderInstanceParams::FFoliageRenderInstanceParams(bool InbNeedsSingleLODRuns,bool InbNeedsMultipleLODRuns,bool InbOverestimate)
```

AST · строки 942–952

```
943 Инициализирует — : bNeedsSingleLODRuns(InbNeedsSingleLODRuns) , bNeedsMultipleLODRuns(InbNeedsMultipleLODRuns) , bOverestimate(InbOverestimate)
947 Цикл — for (int32 Index = 0; Index < MAX_STATIC_MESH_LODS; Index++)
949   Записывает в TotalSingleLODInstances[Index] значение 0
950   Записывает в TotalMultipleLODInstances[Index] значение 0
```

<a id="sym-1328910"></a>

## FFoliageRenderInstanceParams::AddRun

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 953 · function

```
void FFoliageRenderInstanceParams::AddRun(TArray<uint32,SceneRenderingAllocator> & Array,int32 FirstInstance,int32 LastInstance)
```

AST · строки 953–964

```
955 Если (Array.Num() && Array.Last() + 1 == FirstInstance)
957   Записывает в Array.Last() значение (uint32)LastInstance
959 Иначе
961   Вызывает Array.Add((uint32)FirstInstance)
962   Вызывает Array.Add((uint32)LastInstance)
```

<a id="sym-1328911"></a>

## FFoliageRenderInstanceParams::AddRun

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 965 · function

```
void FFoliageRenderInstanceParams::AddRun(int32 MinLod,int32 MaxLod,int32 FirstInstance,int32 LastInstance) const
```

AST · строки 965–988

```
967 Если (bNeedsSingleLODRuns)
969   Объявляет — int32 CurrentLOD = bOverestimate ? MaxLod : MinLod;
971   Если (CurrentLOD < MAX_STATIC_MESH_LODS)
973     Вызывает AddRun(SingleLODRuns[CurrentLOD], FirstInstance, LastInstance)
974     Обновляет TotalSingleLODInstances[CurrentLOD] операцией += с 1 + LastInstance - FirstInstance
977 Если (bNeedsMultipleLODRuns)
979   Цикл — for (int32 Lod = MinLod; Lod <= MaxLod; Lod++)
981     Если (Lod < MAX_STATIC_MESH_LODS)
983       Обновляет TotalMultipleLODInstances[Lod] операцией += с 1 + LastInstance - FirstInstance
984       Вызывает AddRun(MultipleLODRuns[Lod], FirstInstance, LastInstance)
```

<a id="sym-1328912"></a>

## FFoliageRenderInstanceParams::AddRun

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 990 · function

```
void FFoliageRenderInstanceParams::AddRun(int32 MinLod,int32 MaxLod,const FClusterNode & Node) const
```

Передаёт управление AddRun с аргументами MinLod, MaxLod, Node.FirstInstance, Node.LastInstance. Сам вызов записан как отдельная инструкция.

AST · строки 990–993

```
992 Вызывает AddRun(MinLod, MaxLod, Node.FirstInstance, Node.LastInstance)
```

<a id="sym-1328913"></a>

## FFoliageCullInstanceParams::FFoliageCullInstanceParams

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 1014 · function

```
FFoliageCullInstanceParams::FFoliageCullInstanceParams(bool InbNeedsSingleLODRuns,bool InbNeedsMultipleLODRuns,bool InbOverestimate,const TArray<FClusterNode> & InTree)
```

AST · строки 1014–1023

```
1015 Инициализирует — : FFoliageRenderInstanceParams(InbNeedsSingleLODRuns, InbNeedsMultipleLODRuns, InbOverestimate) , Tree(InTree) , FirstOcclusionNode(-1) , LastOcclusionNode(-1) , OcclusionResults(nullptr) , OcclusionResultsStart(0) , MaxWPODisplacement(0)
1022 Пустое тело функции.
```

<a id="sym-1328914"></a>

## ToggleUseVectorCull

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 1028 · function

```
void ToggleUseVectorCull(const TArray<FString> & Args)
```

AST · строки 1028–1031

```
1030 Записывает в GUseVectorCull значение !GUseVectorCull
```

<a id="sym-1328915"></a>

## LogFoliageFrame

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 1041 · function

```
void LogFoliageFrame(const TArray<FString> & Args)
```

AST · строки 1041–1044

```
1043 Записывает в GFrameNumberRenderThread_CaptureFoliageRuns значение GFrameNumberRenderThread + 2
```

<a id="sym-1328916"></a>

## CullNode

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 1055 · function

```
bool CullNode(const FFoliageCullInstanceParams & Params,const FVector & BoundMin,const FVector & BoundMax,bool & bOutFullyContained)
```

AST с фрагментами · строки 1055–1109

```
1057 Если (TUseVector)
1059   Вызывает checkSlow(Params.ViewFrustumLocal.PermutedPlanes.Num() == 4)
1062   Объявляет — VectorRegister BoxMin = VectorLoadFloat3(&BoundMin);
1063   Объявляет — VectorRegister BoxMax = VectorLoadFloat3(&BoundMax);
1065   Объявляет — VectorRegister BoxDiff = VectorSubtract(BoxMax,BoxMin);
1066   Объявляет — VectorRegister BoxSum = VectorAdd(BoxMax,BoxMin);
1069   Объявляет — VectorRegister Orig = VectorMultiply(VECTOR_HALF_HALF_HALF_ZERO, BoxSum);
1070   Объявляет — VectorRegister Ext = VectorMultiply(VECTOR_HALF_HALF_HALF_ZERO, BoxDiff);
1072   Объявляет — VectorRegister OrigX = VectorReplicate(Orig, 0);
1073   Объявляет — VectorRegister OrigY = VectorReplicate(Orig, 1);
1074   Объявляет — VectorRegister OrigZ = VectorReplicate(Orig, 2);
1076   Объявляет — VectorRegister AbsExtentX = VectorReplicate(Ext, 0);
1077   Объявляет — VectorRegister AbsExtentY = VectorReplicate(Ext, 1);
1078   Объявляет — VectorRegister AbsExtentZ = VectorReplicate(Ext, 2);
1080   Объявляет — const FPlane* RESTRICT PermutedPlanePtr = (FPlane*)Params.ViewFrustumLocal.PermutedPlanes.GetData();
1083   Объявляет — VectorRegister PlanesX = VectorLoadAligned(&PermutedPlanePtr[0]);
1084   Объявляет — VectorRegister PlanesY = VectorLoadAligned(&PermutedPlanePtr[1]);
1085   Объявляет — VectorRegister PlanesZ = VectorLoadAligned(&PermutedPlanePtr[2]);
1086   Объявляет — VectorRegister PlanesW = VectorLoadAligned(&PermutedPlanePtr[3]);
1088   Объявляет — VectorRegister DistX = VectorMultiply(OrigX,PlanesX);
1089   Объявляет — VectorRegister DistY = VectorMultiplyAdd(OrigY,PlanesY,DistX);
1090   Объявляет — VectorRegister DistZ = VectorMultiplyAdd(OrigZ,PlanesZ,DistY);
1091   Объявляет — VectorRegister Distance = VectorSubtract(DistZ,PlanesW);
1093   Объявляет — VectorRegister PushX = VectorMultiply(AbsExtentX,VectorAbs(PlanesX));
1094   Объявляет — VectorRegister PushY = VectorMultiplyAdd(AbsExtentY,VectorAbs(PlanesY),PushX);
1095   Объявляет — VectorRegister PushOut = VectorMultiplyAdd(AbsExtentZ,VectorAbs(PlanesZ),PushY);
1096   Объявляет — VectorRegister PushOutNegative = VectorNegate(PushOut);
1098   Записывает в bOutFullyContained значение !VectorAnyGreaterThan(Distance,PushOutNegative)
1100   Возвращает !!VectorAnyGreaterThan(Distance,PushOut)
1102 Объявляет — FVector Center = (BoundMin + BoundMax) * 0.5f;
1103 Объявляет — FVector Extent = (BoundMax - BoundMin) * 0.5f;
1104 Если (!Params.ViewFrustumLocal.IntersectBox(Center, Extent, bOutFullyContained))
1106   Возвращает true
1108 Возвращает false
```

<a id="sym-1328917"></a>

## CalcLOD

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 1111 · function

```
void CalcLOD(int32 & InOutMinLOD,int32 & InOutMaxLOD,const FVector & BoundMin,const FVector & BoundMax,const FVector & ViewOriginInLocalZero,const FVector & ViewOriginInLocalOne,const float (& LODPlanesMin)[MAX_STATIC_MESH_LODS],const float (& LODPlanesMax)[MAX_STATIC_MESH_LODS])
```

AST · строки 1111–1131

```
1113 Если (InOutMinLOD != InOutMaxLOD)
1115   Объявляет — const FVector Center = (BoundMax + BoundMin) * 0.5f;
1116   Объявляет — const float DistCenterZero = FVector::Dist(Center, ViewOriginInLocalZero);
1117   Объявляет — const float DistCenterOne = FVector::Dist(Center, ViewOriginInLocalOne);
1118   Объявляет — const float HalfWidth = FVector::Dist(BoundMax, BoundMin) * 0.5f;
1119   Объявляет — const float NearDot = FMath::Min(DistCenterZero, DistCenterOne) - HalfWidth;
1120   Объявляет — const float FarDot = FMath::Max(DistCenterZero, DistCenterOne) + HalfWidth;
1122   Цикл с условием — while (InOutMaxLOD > InOutMinLOD && NearDot > LODPlanesMax[InOutMinLOD])
1124     Операция — InOutMinLOD++
1126   Цикл с условием — while (InOutMaxLOD > InOutMinLOD && FarDot < LODPlanesMin[InOutMaxLOD - 1])
1128     Операция — InOutMaxLOD--
```

<a id="sym-1328918"></a>

## CanGroup

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 1133 · function

```
bool CanGroup(const FVector & BoundMin,const FVector & BoundMax,const FVector & ViewOriginInLocalZero,const FVector & ViewOriginInLocalOne,float MaxDrawDist)
```

AST · строки 1133–1143

```
1135 Объявляет — const FVector Center = (BoundMax + BoundMin) * 0.5f;
1136 Объявляет — const float DistCenterZero = FVector::Dist(Center, ViewOriginInLocalZero);
1137 Объявляет — const float DistCenterOne = FVector::Dist(Center, ViewOriginInLocalOne);
1138 Объявляет — const float HalfWidth = FVector::Dist(BoundMax, BoundMin) * 0.5f;
1139 Объявляет — const float FarDot = FMath::Max(DistCenterZero, DistCenterOne) + HalfWidth;
1142 Возвращает FarDot < MaxDrawDist
```

<a id="sym-1328919"></a>

## FHierarchicalStaticMeshSceneProxy::Traverse

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 1148 · function

```
void FHierarchicalStaticMeshSceneProxy::Traverse(const FFoliageCullInstanceParams & Params,int32 Index,int32 MinLOD,int32 MaxLOD,bool bFullyContained) const
```

AST · строки 1148–1206

```
1150 Объявляет — const FClusterNode& Node = Params.Tree[Index];
1152 Объявляет — FVector BoundMin = (FVector)Node.BoundMin;
1153 Объявляет — FVector BoundMax = (FVector)Node.BoundMax;
1155 Если (THasWPODisplacement)
1157   Обновляет BoundMin операцией -= с FVector(Params.MaxWPODisplacement)
1158   Обновляет BoundMax операцией += с FVector(Params.MaxWPODisplacement)
1161 Если (!bFullyContained)
1163   Если (CullNode<TUseVector>(Params, BoundMin, BoundMax, bFullyContained))
1165     Завершает вызов без значения
1169 Если (MinLOD != MaxLOD)
1171   Вызывает CalcLOD(MinLOD, MaxLOD, BoundMin, BoundMax, Params.ViewOriginInLocalZero, Params.ViewOriginInLocalOne, Params.LODPlanesMin, Params.LODPlanesMax)
1173   Если (MinLOD >= Params.LODs)
1175     Завершает вызов без значения
1179 Если (Index >= Params.FirstOcclusionNode && Index <= Params.LastOcclusionNode)
1181   Вызывает check(Params.OcclusionResults != NULL)
1182   Объявляет — const TArray<bool>& OcclusionResultsArray = *Params.OcclusionResults;
1183   Если (OcclusionResultsArray[Params.OcclusionResultsStart + Index - Params.FirstOcclusionNode])
1185     Вызывает INC_DWORD_STAT_BY(STAT_OcclusionCulledFoliageInstances, 1 + Node.LastInstance - Node.FirstInstance)
1186     Завершает вызов без значения
1190 Объявляет — bool bShouldGroup = Node.FirstChild < 0 || ((Node.LastInstance - Node.FirstInstance + 1) < Params.MinInstancesToSplit[MinLOD] && CanGroup(BoundMin, BoundMax, Params.ViewOriginInLocalZero, Params.ViewOriginInLocalOne, Params.LODPlanesMax[Params.LODs - 1]));
1193 Объявляет — bool bSplit = (!bFullyContained || MinLOD < MaxLOD || Index < Params.FirstOcclusionNode) && !bShouldGroup;
1196 Если (!bSplit)
1198   Записывает в MaxLOD значение FMath::Min(MaxLOD, Params.LODs - 1)
1199   Вызывает Params.AddRun(MinLOD, MaxLOD, Node)
1200   Завершает вызов без значения
1202 Цикл — for (int32 ChildIndex = Node.FirstChild; ChildIndex <= Node.LastChild; ChildIndex++)
1204   Вызывает Traverse<TUseVector, THasWPODisplacement>(Params, ChildIndex, MinLOD, MaxLOD, bFullyContained)
```

<a id="sym-1328920"></a>

## FHierarchicalStaticMeshSceneProxy::FillDynamicMeshElements

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 1224 · function

```
void FHierarchicalStaticMeshSceneProxy::FillDynamicMeshElements(const FSceneView * View,FMeshElementCollector & Collector,const FFoliageElementParams & ElementParams,const FFoliageRenderInstanceParams & Params) const
```

AST · строки 1224–1507

```
1226 Вызывает SCOPE_CYCLE_COUNTER(STAT_FoliageBatchTime)
1227 Объявляет — int64 TotalTriangles = 0;
1229 Объявляет — const int32 NumVertexFactories = GetNumRenderDataVertexFactories();
1231 Объявляет — int32 OnlyLOD = FMath::Min<int32>(CVarOnlyLOD.GetValueOnRenderThread(), NumVertexFactories - 1);
1232 Объявляет — int32 FirstLOD = FMath::Max((OnlyLOD < 0) ? 0 : OnlyLOD, static_cast<int32>(this->GetCurrentFirstLODIdx_Internal()));
1233 Объявляет — int32 LastLODPlusOne = (OnlyLOD < 0) ? NumVertexFactories : (OnlyLOD+1);
1235 Объявляет — const bool bUseGPUScene = UseGPUScene(GetScene().GetShaderPlatform());
1237 Цикл — for (int32 LODIndex = FirstLOD; LODIndex < LastLODPlusOne; LODIndex++)
1239   Объявляет — const bool bDitherLODEnabled = ElementParams.bBlendLODs;
1240   Объявляет — const uint32 InstancedLODRange = bDitherLODEnabled ? 1 : 0;
1242   Объявляет — TArray<uint32, SceneRenderingAllocator>& RunArray = bDitherLODEnabled ? Params.MultipleLODRuns[LODIndex] : Params.SingleLODRuns[LODIndex];
1245   Если (!RunArray.Num())
1247     Переходит к следующей итерации — continue;
1250   Объявляет — const FStaticMeshLODResources& LODModel = RenderData->LODResources[LODIndex];
1251   Объявляет — const int32 TotalNumSections = LODModel.Sections.Num();
1254   Объявляет — FInstancedStaticMeshVFLooseUniformShaderParametersRef LooseUniformBuffer;
1255   Если (InstancedRenderData)
1257     Записывает в LooseUniformBuffer значение CreateLooseUniformBuffer(View, InstancedLODRange, LODIndex, EUniformBufferUsage::UniformBuffer_SingleFrame)
1260   Цикл — for (int32 SectionIndex = 0; SectionIndex < TotalNumSections; SectionIndex++)
1262     Объявляет — const FStaticMeshSection& Section = LODModel.Sections[SectionIndex];
1265     Если (Section.NumTriangles == 0)
1267       Переходит к следующей итерации — continue;
1270     Если (bUseGPUScene)
1272       Объявляет — FMeshBatch& MeshBatch = Collector.AllocateMesh();
1273       Вызывает INC_DWORD_STAT(STAT_FoliageMeshBatches)
1275       Если (!FStaticMeshSceneProxy::GetMeshElement(LODIndex, 0, SectionIndex, GetDepthPriorityGroup(ElementParams.View), ElementParams.bBatchRenderSelection, true, MeshBatch))
1277         Переходит к следующей итерации — continue;
1280       Вызывает checkSlow(MeshBatch.GetNumPrimitives() > 0)
1281       Записывает в MeshBatch.bCanApplyViewModeOverrides значение true
1282       Записывает в MeshBatch.bUseSelectionOutline значение ElementParams.bBatchRenderSelection
1283       Записывает в MeshBatch.bUseWireframeSelectionColoring значение ElementParams.bBatchRenderSelection
1284       Записывает в MeshBatch.bUseAsOccluder значение ShouldUseAsOccluder()
1285       Объявляет — FMeshBatchElement& MeshBatchElement = MeshBatch.Elements[0];
1286       Если (InstancedRenderData)
1288         Записывает в MeshBatch.VertexFactory значение &InstancedRenderData->VertexFactories[LODIndex]
1291       Иначе
1291         Если (bDitherLODEnabled)
1293           Объявляет — const FLocalVertexFactory* VF = static_cast<const FLocalVertexFactory*>(MeshBatch.VertexFactory);
1294           Объявляет — FLocalVertexFactoryInstanceDitherParameters InstanceDitherParameters = GetInstanceDitherParameters(View, InstancedLODRange, LODIndex);
1295           Записывает в MeshBatchElement.VertexFactoryUserData значение CreateLocalVFUniformBuffer(VF, VF->GetLightMapCoordinateIndex(), nullptr, 0, 0, &InstanceDitherParameters, EUniformBufferUsage::UniformBuffer_SingleFrame)
1298       Записывает в MeshBatchElement.UserData значение ElementParams.PassUserData
1299       Записывает в MeshBatchElement.bUserDataIsColorVertexBuffer значение false
1300       Записывает в MeshBatchElement.MaxScreenSize значение 1.0
1301       Записывает в MeshBatchElement.MinScreenSize значение 0.0
1302       Записывает в MeshBatchElement.InstancedLODIndex значение LODIndex
1303       Записывает в MeshBatchElement.InstancedLODRange значение InstancedLODRange
1304       Записывает в MeshBatchElement.PrimitiveUniformBuffer значение GetUniformBuffer()
1305       Записывает в MeshBatchElement.LooseParametersUniformBuffer значение LooseUniformBuffer
1306       Записывает в MeshBatchElement.bForceInstanceCulling значение true
1308       Объявляет — int32 TotalInstances = bDitherLODEnabled ? Params.TotalMultipleLODInstances[LODIndex] : Params.TotalSingleLODInstances[LODIndex];
1310       Объявляет — const int64 Tris = int64(TotalInstances) * int64(MeshBatchElement.NumPrimitives);
1311       Обновляет TotalTriangles операцией += с Tris
1312       Ветка препроцессора — #if STATS
1313         Если (GFrameNumberRenderThread_CaptureFoliageRuns == GFrameNumberRenderThread)
1315           Если (ElementParams.FinalCullDistance > 9.9E8)
1317             Вызывает UE_LOGF(LogStaticMesh, Display, "lod:%1d/%1d   section:%1d/%1d   runs:%4d   inst:%8d   tris:%9lld   cast shadow:%1d   cull:-NONE!!-   shadow:%1d     %ls %ls", LODIndex, NumVertexFactories, SectionIndex, TotalNumSections, RunArray.Num() / 2, TotalInstances, Tris, (int)MeshBatch.CastShadow, ElementParams.ShadowFrustum, *StaticMesh->GetPathName(), *MeshBatch.MaterialRenderProxy->GetIncompleteMaterialWithFallback(ElementParams.FeatureLevel).GetFriendlyName())
1323           Иначе
1325             Вызывает UE_LOGF(LogStaticMesh, Display, "lod:%1d/%1d   section:%1d/%1d   runs:%4d   inst:%8d   tris:%9lld   cast shadow:%1d   cull:%8.0f   shadow:%1d     %ls %ls", LODIndex, NumVertexFactories, SectionIndex, TotalNumSections, RunArray.Num() / 2, TotalInstances, Tris, (int)MeshBatch.CastShadow, ElementParams.FinalCullDistance, ElementParams.ShadowFrustum, *StaticMesh->GetPathName(), *MeshBatch.MaterialRenderProxy->GetIncompleteMaterialWithFallback(ElementParams.FeatureLevel).GetFriendlyName())
1337       Записывает в MeshBatchElement.UserIndex значение 0
1343       Записывает в MeshBatchElement.NumInstances значение RunArray.Num() / 2
1344       Записывает в MeshBatchElement.InstanceRuns значение &RunArray[0]
1345       Записывает в MeshBatchElement.bIsInstanceRuns значение true
1347       Если (TotalTriangles < (int64)CVarMaxTrianglesToRender.GetValueOnRenderThread())
1349         Вызывает Collector.AddMesh(ElementParams.ViewIndex, MeshBatch)
1351         Если (OverlayMaterial != nullptr)
1353           Объявляет — FMeshBatch& OverlayMeshBatch = Collector.AllocateMesh();
1354           Записывает в OverlayMeshBatch значение MeshBatch
1355           Записывает в OverlayMeshBatch.bOverlayMaterial значение true
1356           Записывает в OverlayMeshBatch.CastShadow значение false
1357           Записывает в OverlayMeshBatch.bSelectable значение false
1358           Записывает в OverlayMeshBatch.MaterialRenderProxy значение OverlayMaterial->GetRenderProxy()
1360           Обновляет OverlayMeshBatch.MeshIdInPrimitive операцией += с TotalNumSections
1361           Вызывает Collector.AddMesh(ElementParams.ViewIndex, OverlayMeshBatch)
1365     Иначе
1365       Если (ensure(InstancedRenderData))
1367         Вызывает ensure(DoesPlatformUseInstancedStaticMeshVertexFactory(GetScene().GetShaderPlatform()))
1368         Объявляет — int32 NumBatches = 1;
1369         Объявляет — int32 CurrentRun = 0;
1370         Объявляет — int32 CurrentInstance = 0;
1371         Объявляет — int32 RemainingInstances = bDitherLODEnabled ? Params.TotalMultipleLODInstances[LODIndex] : Params.TotalSingleLODInstances[LODIndex];
1372         Объявляет — int32 RemainingRuns = RunArray.Num() / 2;
1374         Если (!ElementParams.bUseInstanceRuns)
1376           Записывает в NumBatches значение FMath::DivideAndRoundUp(RemainingRuns, (int32)FInstancedStaticMeshVertexFactory::NumBitsForVisibilityMask())
1379         Ветка препроцессора — #if STATS
1380           Вызывает INC_DWORD_STAT_BY(STAT_FoliageInstances, RemainingInstances)
1382         Объявляет — bool bDidStats = false;
1383         Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; BatchIndex++)
1385           Объявляет — FMeshBatch& MeshElement = Collector.AllocateMesh();
1386           Вызывает INC_DWORD_STAT(STAT_FoliageMeshBatches)
1388           Если (!FStaticMeshSceneProxy::GetMeshElement(LODIndex, 0, SectionIndex, GetDepthPriorityGroup(ElementParams.View), ElementParams.bBatchRenderSelection, true, MeshElement))
1390             Переходит к следующей итерации — continue;
1392           Вызывает checkSlow(MeshElement.GetNumPrimitives() > 0)
1394           Записывает в MeshElement.VertexFactory значение &InstancedRenderData->VertexFactories[LODIndex]
1395           Объявляет — FMeshBatchElement& BatchElement0 = MeshElement.Elements[0];
1397           Записывает в BatchElement0.UserData значение ElementParams.PassUserData
1398           Записывает в BatchElement0.bUserDataIsColorVertexBuffer значение false
1399           Записывает в BatchElement0.MaxScreenSize значение 1.0
1400           Записывает в BatchElement0.MinScreenSize значение 0.0
1401           Записывает в BatchElement0.InstancedLODIndex значение LODIndex
1402           Записывает в BatchElement0.InstancedLODRange значение InstancedLODRange
1403           Записывает в BatchElement0.PrimitiveUniformBuffer значение GetUniformBuffer()
1404           Записывает в BatchElement0.LooseParametersUniformBuffer значение LooseUniformBuffer
1405           Записывает в MeshElement.bCanApplyViewModeOverrides значение true
1406           Записывает в MeshElement.bUseSelectionOutline значение ElementParams.bBatchRenderSelection
1407           Записывает в MeshElement.bUseWireframeSelectionColoring значение ElementParams.bBatchRenderSelection
1408           Записывает в MeshElement.bUseAsOccluder значение ShouldUseAsOccluder()
1410           Если (!bDidStats)
1412             Записывает в bDidStats значение true
1413             Объявляет — int64 Tris = int64(RemainingInstances) * int64(BatchElement0.NumPrimitives);
1414             Обновляет TotalTriangles операцией += с Tris
1415             Ветка препроцессора — #if STATS
1416               Если (GFrameNumberRenderThread_CaptureFoliageRuns == GFrameNumberRenderThread)
1418                 Если (ElementParams.FinalCullDistance > 9.9E8)
1420                   Вызывает UE_LOGF(LogStaticMesh, Display, "lod:%1d/%1d   section:%1d/%1d   runs:%4d   inst:%8d   tris:%9lld   cast shadow:%1d   cull:-NONE!!-   shadow:%1d     %ls %ls", LODIndex, InstancedRenderData->VertexFactories.Num(), SectionIndex, TotalNumSections, RunArray.Num() / 2, RemainingInstances, Tris, (int)MeshElement.CastShadow, ElementParams.ShadowFrustum, *StaticMesh->GetPathName(), *MeshElement.MaterialRenderProxy->GetIncompleteMaterialWithFallback(ElementParams.FeatureLevel).GetFriendlyName())
1426                 Иначе
1428                   Вызывает UE_LOGF(LogStaticMesh, Display, "lod:%1d/%1d   section:%1d/%1d   runs:%4d   inst:%8d   tris:%9lld   cast shadow:%1d   cull:%8.0f   shadow:%1d     %ls %ls", LODIndex, InstancedRenderData->VertexFactories.Num(), SectionIndex, TotalNumSections, RunArray.Num() / 2, RemainingInstances, Tris, (int)MeshElement.CastShadow, ElementParams.FinalCullDistance, ElementParams.ShadowFrustum, *StaticMesh->GetPathName(), *MeshElement.MaterialRenderProxy->GetIncompleteMaterialWithFallback(ElementParams.FeatureLevel).GetFriendlyName())
1437           Если (ElementParams.bUseInstanceRuns)
1439             Записывает в BatchElement0.NumInstances значение RunArray.Num() / 2
1440             Записывает в BatchElement0.InstanceRuns значение &RunArray[0]
1441             Записывает в BatchElement0.bIsInstanceRuns значение true
1442             Ветка препроцессора — #if STATS
1443               Вызывает INC_DWORD_STAT_BY(STAT_FoliageRuns, BatchElement0.NumInstances)
1446           Иначе
1448             Объявляет — const uint32 NumElementsThisBatch = FMath::Min(RemainingRuns, (int32)FInstancedStaticMeshVertexFactory::NumBitsForVisibilityMask());
1450             Вызывает MeshElement.Elements.Reserve(NumElementsThisBatch)
1451             Вызывает check(NumElementsThisBatch)
1453             Цикл — for (uint32 InstanceRun = 0; InstanceRun < NumElementsThisBatch; ++InstanceRun)
1455               Объявляет — FMeshBatchElement* NewBatchElement;
1457               Если (InstanceRun == 0)
1459                 Записывает в NewBatchElement значение &MeshElement.Elements[0]
1461               Иначе
1463                 Записывает в NewBatchElement значение &MeshElement.Elements.AddDefaulted_GetRef()
1464                 Записывает в *NewBatchElement значение MeshElement.Elements[0]
1467               Объявляет — const int32 InstanceOffset = RunArray[CurrentRun];
1468               Записывает в NewBatchElement->UserIndex значение InstanceOffset
1469               Записывает в NewBatchElement->NumInstances значение 1 + RunArray[CurrentRun + 1] - InstanceOffset
1471               Если (--RemainingRuns)
1473                 Обновляет CurrentRun операцией += с 2
1474                 Вызывает check(CurrentRun + 1 < RunArray.Num())
1479           Если (TotalTriangles < (int64)CVarMaxTrianglesToRender.GetValueOnRenderThread())
1481             Вызывает Collector.AddMesh(ElementParams.ViewIndex, MeshElement)
1483             Если (OverlayMaterial != nullptr)
1485               Объявляет — FMeshBatch& OverlayMeshBatch = Collector.AllocateMesh();
1486               Записывает в OverlayMeshBatch значение MeshElement
1487               Записывает в OverlayMeshBatch.bOverlayMaterial значение true
1488               Записывает в OverlayMeshBatch.CastShadow значение false
1489               Записывает в OverlayMeshBatch.bSelectable значение false
1490               Записывает в OverlayMeshBatch.MaterialRenderProxy значение OverlayMaterial->GetRenderProxy()
1492               Обновляет OverlayMeshBatch.MeshIdInPrimitive операцией += с TotalNumSections
1493               Вызывает Collector.AddMesh(ElementParams.ViewIndex, OverlayMeshBatch)
1501 Ветка препроцессора — #if STATS
1502   Обновляет TotalTriangles операцией *= с (OverlayMaterial != nullptr ? 2 : 1)
1503   Записывает в TotalTriangles значение FMath::Min<int64>(TotalTriangles, MAX_int32)
1504   Вызывает INC_DWORD_STAT_BY(STAT_FoliageTriangles, (uint32)TotalTriangles)
1505   Вызывает INC_DWORD_STAT_BY(STAT_StaticMeshTriangles, (uint32)TotalTriangles)
```

<a id="sym-1328921"></a>

## FHierarchicalStaticMeshSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 1509 · function

```
void FHierarchicalStaticMeshSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST с фрагментами · строки 1509–1981

```
1511 Если (Views[0]->bRenderFirstInstanceOnly)
1513   Вызывает FInstancedStaticMeshSceneProxy::GetDynamicMeshElements(Views, ViewFamily, VisibilityMap, Collector)
1514   Завершает вызов без значения
1517 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_HierarchicalInstancedStaticMeshSceneProxy_GetMeshElements)
1518 Вызывает SCOPE_CYCLE_COUNTER(STAT_HISMCGetDynamicMeshElement)
1520 Объявляет — bool bMultipleSections = bDitheredLODTransitions && CVarDitheredLOD.GetValueOnRenderThread() > 0;
1522 Записывает в bMultipleSections значение bMultipleSections && ForcedLodModel <= 0 && CVarForceLOD.GetValueOnRenderThread() < 0
1524 Объявляет — bool bSingleSections = !bMultipleSections;
1525 Объявляет — bool bOverestimate = CVarOverestimateLOD.GetValueOnRenderThread() > 0;
1527 Объявляет — int32 MinVertsToSplitNode = CVarMinVertsToSplitNode.GetValueOnRenderThread();
1529 Объявляет — const FMatrix WorldToLocal = GetLocalToWorld().Inverse();
1531 Объявляет — const bool bApplyViewOcclusionCullToShadow = CVarApplyViewOcclusionCullToShadow.GetValueOnAnyThread();
1533 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
1535   Если (VisibilityMap & (1 << ViewIndex))
1537     Объявляет — const FSceneView* View = Views[ViewIndex];
1539     Объявляет — FFoliageElementParams ElementParams;
1540     Записывает в ElementParams.bSelectionRenderEnabled значение GIsEditor && ViewFamily.EngineShowFlags.Selection
1541     Записывает в ElementParams.PassUserData значение &UserData_AllInstances
1542     Записывает в ElementParams.bBatchRenderSelection значение ElementParams.bSelectionRenderEnabled && IsSelected()
1543     Записывает в ElementParams.bIsWireframe значение ViewFamily.EngineShowFlags.Wireframe
1544     Записывает в ElementParams.bUseHoveredMaterial значение IsHovered()
1545     Записывает в ElementParams.bUseInstanceRuns значение (CVarFoliageUseInstanceRuns.GetValueOnRenderThread() > 0)
1546     Записывает в ElementParams.FeatureLevel значение GetScene().GetFeatureLevel()
1547     Записывает в ElementParams.ViewIndex значение ViewIndex
1548     Записывает в ElementParams.View значение View
1551     Если (ClusterTree.Num())
1553       Объявляет — FFoliageCullInstanceParams& InstanceParams = Collector.AllocateOneFrameResource<FFoliageCullInstanceParams>(bSingleSections, bMultipleSections, bOverestimate, ClusterTree);
1554       Записывает в InstanceParams.LODs значение RenderData->LODResources.Num()
1556       Записывает в InstanceParams.View значение View
1558       Объявляет — bool bUseVectorCull = GUseVectorCull;
1559       Объявляет — bool bIsOrtho = false;
1561       Объявляет — bool bDisableCull = !!CVarDisableCull.GetValueOnRenderThread();
1562       Записывает в ElementParams.ShadowFrustum значение !!View->GetDynamicMeshElementsShadowCullFrustum()
1563       Если (View->GetDynamicMeshElementsShadowCullFrustum())
1565         Цикл — for (int32 Index = 0; Index < View->GetDynamicMeshElementsShadowCullFrustum()->Planes.Num(); Index++)
1567           Объявляет — FPlane Src = View->GetDynamicMeshElementsShadowCullFrustum()->Planes[Index];
1568           Объявляет — FPlane Norm = Src / Src.Size();
1570           Обновляет Norm.W операцией -= с (FVector(Norm) | View->GetPreShadowTranslation())
1571           Объявляет — FPlane Local = Norm.TransformBy(WorldToLocal);
1572           Объявляет — FPlane LocalNorm = Local / Local.Size();
1573           Вызывает InstanceParams.ViewFrustumLocal.Planes.Add(LocalNorm)
1575         Записывает в bUseVectorCull значение InstanceParams.ViewFrustumLocal.Planes.Num() == 4
1577       Иначе
1580         Объявляет — static constexpr bool bViewFrustumUsesNearPlane = false;
1581         Объявляет — static constexpr bool bViewFrustumUsesFarPlane = false;
1582         Объявляет — const bool bIsPerspectiveProjection = View->ViewMatrices.IsPerspectiveProjection();
1586         Если (View->bIsSinglePassStereo && IStereoRendering::IsStereoEyeView(*View) && GEngine->StereoRenderingDevice.IsValid())
1589           Записывает в InstanceParams.ViewFrustumLocal значение View->GetCullingFrustum()
1590           Перебор — for (FPlane& Plane : InstanceParams.ViewFrustumLocal.Planes)
1592             Записывает в Plane значение Plane.TransformBy(WorldToLocal)
1594           Вызывает InstanceParams.ViewFrustumLocal.Init()
1597           Если (bIsPerspectiveProjection && (InstanceParams.ViewFrustumLocal.Planes.Num() != 4))
1600             Вызывает ensureMsgf(false, TEXT("Invalid frustum, skipping render of HISM"))
1601             Переходит к следующей итерации — continue;
1604         Иначе
1606           Объявляет — FMatrix LocalViewProjForCulling = GetLocalToWorld() * View->ViewMatrices.GetWorldToClip();
1608           Вызывает GetViewFrustumBounds(InstanceParams.ViewFrustumLocal, LocalViewProjForCulling, bViewFrustumUsesNearPlane, bViewFrustumUsesFarPlane)
1611           Если (bIsPerspectiveProjection && (InstanceParams.ViewFrustumLocal.Planes.Num() != 4))
1614             Вызывает ensureMsgf(false, TEXT("Invalid frustum, skipping render of HISM : culling view projection matrix:%s"), *LocalViewProjForCulling.ToString())
1615             Переходит к следующей итерации — continue;
1619         Если (bIsPerspectiveProjection)
1621           Вызывает check(InstanceParams.ViewFrustumLocal.Planes.Num() == 4)
1623           Объявляет — FMatrix ThreePlanes;
1624           Вызывает ThreePlanes.SetIdentity()
1625           Вызывает ThreePlanes.SetAxes(&InstanceParams.ViewFrustumLocal.Planes[0], &InstanceParams.ViewFrustumLocal.Planes[1], &InstanceParams.ViewFrustumLocal.Planes[2])
1626           Объявляет — FVector ProjectionOrigin = ThreePlanes.Inverse().GetTransposed().TransformVector(FVector(InstanceParams.ViewFrustumLocal.Planes[0].W, InstanceParams.ViewFrustumLocal.Planes[1].W, InstanceParams.ViewFrustumLocal.Planes[2].W));
1628           Цикл — for (int32 Index = 0; Index < InstanceParams.ViewFrustumLocal.Planes.Num(); Index++)
1630             Объявляет — FPlane Src = InstanceParams.ViewFrustumLocal.Planes[Index];
1631             Объявляет — FVector Normal = Src.GetSafeNormal();
1632             Записывает в InstanceParams.ViewFrustumLocal.Planes[Index] значение FPlane(Normal, Normal | ProjectionOrigin)
1635         Иначе
1637           Записывает в bIsOrtho значение true
1638           Записывает в bUseVectorCull значение false
1641       Если (!InstanceParams.ViewFrustumLocal.Planes.Num())
1643         Записывает в bDisableCull значение true
1645       Иначе
1647         Вызывает InstanceParams.ViewFrustumLocal.Init()
1650       Записывает в ElementParams.bBlendLODs значение bMultipleSections
1652       Записывает в InstanceParams.ViewOriginInLocalZero значение WorldToLocal.TransformPosition(View->GetTemporalLODOrigin(0, bMultipleSections))
1653       Записывает в InstanceParams.ViewOriginInLocalOne значение WorldToLocal.TransformPosition(View->GetTemporalLODOrigin(1, bMultipleSections))
1654       Записывает в InstanceParams.MaxWPODisplacement значение GetMaxWorldPositionOffsetExtent()
1656       Объявляет — float MinSize = bIsOrtho ? 0.0f : CVarFoliageMinimumScreenSize.GetValueOnRenderThread();
1657       Объявляет — float LODScale = UserData_AllInstances.LODDistanceScale;
1658       Объявляет — int MaxEndCullDistance = CVarFoliageMaxEndCullDistance.GetValueOnRenderThread();
1659       Объявляет — float LODRandom = CVarRandomLODRange.GetValueOnRenderThread();
1660       Объявляет — float MaxDrawDistanceScale = GetCachedScalabilityCVars().ViewDistanceScale;
1662       Объявляет — FVector AverageScale(InstanceParams.Tree[0].MinInstanceScale + (InstanceParams.Tree[0].MaxInstanceScale - InstanceParams.Tree[0].MinInstanceScale) / 2.0f);
1663       Объявляет — FBoxSphereBounds ScaledBounds = RenderData->Bounds.TransformBy(FTransform(FQuat::Identity, FVector::ZeroVector, AverageScale));
1664       Объявляет — float SphereRadius = ScaledBounds.SphereRadius + InstanceParams.MaxWPODisplacement;
1666       Объявляет — float FinalCull = MAX_flt;
1667       Если (MinSize > 0.0)
1669         Записывает в FinalCull значение ComputeBoundsDrawDistance(MinSize, SphereRadius, View->ViewMatrices.GetViewToClip()) * LODScale
1671       Если (View->SceneViewInitOptions.OverrideFarClippingPlaneDistance > 0.0f)
1673         Записывает в FinalCull значение FMath::Min(FinalCull, View->SceneViewInitOptions.OverrideFarClippingPlaneDistance * MaxDrawDistanceScale)
1675       Объявляет — int32 EndCullDistance = UserData_AllInstances.EndCullDistance * MaxDrawDistanceScale;
1676       Если (MaxEndCullDistance > 0)
1678         Если (EndCullDistance > 0)
1680           Записывает в EndCullDistance значение FMath::Min(MaxEndCullDistance, EndCullDistance)
1682         Иначе
1684           Записывает в EndCullDistance значение MaxEndCullDistance
1687       Если (EndCullDistance > 0.0f)
1689         Записывает в FinalCull значение FMath::Min(FinalCull, EndCullDistance)
1691       Записывает в ElementParams.FinalCullDistance значение FinalCull
1693       Цикл — for (int32 LODIndex = 1; LODIndex < InstanceParams.LODs; LODIndex++)
1695         Объявляет — float Distance = ComputeBoundsDrawDistance(RenderData->ScreenSize[LODIndex].GetValue(), SphereRadius, View->ViewMatrices.GetViewToClip()) * LODScale;
1696         Записывает в InstanceParams.LODPlanesMin[LODIndex - 1] значение FMath::Min(FinalCull - LODRandom, Distance - LODRandom)
1697         Записывает в InstanceParams.LODPlanesMax[LODIndex - 1] значение FMath::Min(FinalCull, Distance)
1699       Записывает в InstanceParams.LODPlanesMin[InstanceParams.LODs - 1] значение FinalCull - LODRandom
1700       Записывает в InstanceParams.LODPlanesMax[InstanceParams.LODs - 1] значение FinalCull
1703       Вызывает check(InstanceParams.LODs <= 8)
1704       Вызывает check(RenderData != nullptr)
1706       Цикл — for (int32 LODIndex = 0; LODIndex < InstanceParams.LODs; LODIndex++)
1708         Записывает в InstanceParams.MinInstancesToSplit[LODIndex] значение 2
1711         Вызывает check(RenderData->LODResources.IsValidIndex(LODIndex))
1713         Объявляет — int32 NumVerts = RenderData->LODResources[LODIndex].VertexBuffers.StaticMeshVertexBuffer.GetNumVertices();
1714         Если (NumVerts)
1716           Записывает в InstanceParams.MinInstancesToSplit[LODIndex] значение MinVertsToSplitNode / NumVerts
1722       Объявляет — bool bApplyOcclusionCull = !ElementParams.ShadowFrustum || bApplyViewOcclusionCullToShadow;
1723       Если (FirstOcclusionNode >= 0 && LastOcclusionNode >= 0 && FirstOcclusionNode <= LastOcclusionNode && bApplyOcclusionCull)
1725         Объявляет — uint32 ViewId = View->GetViewKey();
1726         Объявляет — const FFoliageOcclusionResults* OldResults = OcclusionResults.Find(ViewId);
1727         Если (OldResults && OldResults->FrameNumberRenderThread == GFrameNumberRenderThread && 1 + LastOcclusionNode - FirstOcclusionNode == OldResults->NumResults && // OcclusionResultsArray[Params.OcclusionResultsStart + Index - Params.FirstOcclusionNode] OldResults->Results.IsValidIndex(OldResults->ResultsStart) && OldResults->Results.IsValidIndex(OldResults->ResultsStart + LastOcclusionNode - FirstOcclusionNode) )
1736           Записывает в InstanceParams.FirstOcclusionNode значение FirstOcclusionNode
1737           Записывает в InstanceParams.LastOcclusionNode значение LastOcclusionNode
1738           Записывает в InstanceParams.OcclusionResults значение &OldResults->Results
1739           Записывает в InstanceParams.OcclusionResultsStart значение OldResults->ResultsStart
1743       Вызывает INC_DWORD_STAT(STAT_FoliageTraversals)
1744       Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1745         Если (GCaptureDebugRuns == GDebugTag && CaptureTag == GDebugTag)
1747           Цикл — for (int32 LODIndex = 0; LODIndex < InstanceParams.LODs; LODIndex++)
1749             Цикл — for (int32 Run = 0; Run < SingleDebugRuns[LODIndex].Num(); Run++)
1751               Вызывает InstanceParams.SingleLODRuns[LODIndex].Add(SingleDebugRuns[LODIndex][Run])
1753             Записывает в InstanceParams.TotalSingleLODInstances[LODIndex] значение SingleDebugTotalInstances[LODIndex]
1754             Цикл — for (int32 Run = 0; Run < MultipleDebugRuns[LODIndex].Num(); Run++)
1756               Вызывает InstanceParams.MultipleLODRuns[LODIndex].Add(MultipleDebugRuns[LODIndex][Run])
1758             Записывает в InstanceParams.TotalMultipleLODInstances[LODIndex] значение MultipleDebugTotalInstances[LODIndex]
1761         Фрагмент с неоднозначным синтаксисом — else
1764       Вызывает SCOPE_CYCLE_COUNTER(STAT_FoliageTraversalTime)
1766       Объявляет — int32 UseMinLOD = ClampedMinLOD;
1768       Объявляет — int32 DebugMin = FMath::Min(CVarMinLOD.GetValueOnRenderThread(), InstanceParams.LODs - 1);
1769       Если (DebugMin >= 0)
1771         Записывает в UseMinLOD значение FMath::Max(UseMinLOD, DebugMin)
1773       Объявляет — int32 UseMaxLOD = InstanceParams.LODs;
1775       Объявляет — int32 Force = CVarForceLOD.GetValueOnRenderThread() >= 0 ? CVarForceLOD.GetValueOnRenderThread() : (ForcedLodModel > 0 ? ForcedLodModel : -1);
1776       Если (Force >= 0)
1778         Записывает в UseMinLOD значение FMath::Clamp(Force, 0, InstanceParams.LODs - 1)
1779         Записывает в UseMaxLOD значение FMath::Clamp(Force, 0, InstanceParams.LODs - 1)
1783       Объявляет — const int8 CurFirstLODIdx = GetCurrentFirstLODIdx_RenderThread();
1784       Записывает в UseMinLOD значение FMath::Max(UseMinLOD, CurFirstLODIdx)
1786       Если (CVarCullAll.GetValueOnRenderThread() < 1)
1788         Объявляет — const bool bHasWPODisplacement = InstanceParams.MaxWPODisplacement != 0.0f;
1790         Если (bUseVectorCull)
1792           Если (bHasWPODisplacement)
1794             Вызывает Traverse<true, true>(InstanceParams, 0, UseMinLOD, UseMaxLOD, bDisableCull)
1796           Иначе
1798             Вызывает Traverse<true, false>(InstanceParams, 0, UseMinLOD, UseMaxLOD, bDisableCull)
1801         Иначе
1803           Если (bHasWPODisplacement)
1805             Вызывает Traverse<false, true>(InstanceParams, 0, UseMinLOD, UseMaxLOD, bDisableCull)
1807           Иначе
1809             Вызывает Traverse<false, false>(InstanceParams, 0, UseMinLOD, UseMaxLOD, bDisableCull)
1813       Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1814         Если (GCaptureDebugRuns == GDebugTag && CaptureTag != GDebugTag)
1816           Записывает в CaptureTag значение GDebugTag
1817           Цикл — for (int32 LODIndex = 0; LODIndex < InstanceParams.LODs; LODIndex++)
1819             Вызывает SingleDebugRuns[LODIndex].Empty()
1820             Записывает в SingleDebugTotalInstances[LODIndex] значение InstanceParams.TotalSingleLODInstances[LODIndex]
1821             Цикл — for (int32 Run = 0; Run < InstanceParams.SingleLODRuns[LODIndex].Num(); Run++)
1823               Вызывает SingleDebugRuns[LODIndex].Add(InstanceParams.SingleLODRuns[LODIndex][Run])
1825             Вызывает MultipleDebugRuns[LODIndex].Empty()
1826             Записывает в MultipleDebugTotalInstances[LODIndex] значение InstanceParams.TotalMultipleLODInstances[LODIndex]
1827             Цикл — for (int32 Run = 0; Run < InstanceParams.MultipleLODRuns[LODIndex].Num(); Run++)
1829               Вызывает MultipleDebugRuns[LODIndex].Add(InstanceParams.MultipleLODRuns[LODIndex][Run])
1836       Вызывает FillDynamicMeshElements(View, Collector, ElementParams, InstanceParams)
1839     Объявляет — int32 UnbuiltInstanceCount = InstanceCountToRender - FirstUnbuiltIndex;
1842     Если (UnbuiltInstanceCount > 0)
1844       Объявляет — FFoliageRenderInstanceParams& InstanceParams = Collector.AllocateOneFrameResource<FFoliageRenderInstanceParams>(true, false, false);
1847       Записывает в ElementParams.bBlendLODs значение false
1849       Если (UnbuiltInstanceCount < 1000 && UnbuiltBounds.Num() >= UnbuiltInstanceCount)
1851         Объявляет — const int32 NumLODs = RenderData->LODResources.Num();
1853         Объявляет — int32 Force = CVarForceLOD.GetValueOnRenderThread() >= 0 ? CVarForceLOD.GetValueOnRenderThread() : (ForcedLodModel > 0 ? ForcedLodModel : -1);
1854         Если (Force >= 0)
1856           Записывает в Force значение FMath::Clamp(Force, 0, NumLODs - 1)
1857           Объявляет — int32 LastInstanceIndex = FirstUnbuiltIndex + UnbuiltInstanceCount - 1;
1858           Вызывает InstanceParams.AddRun(Force, Force, FirstUnbuiltIndex, LastInstanceIndex)
1860         Иначе
1862           Объявляет — FVector ViewOriginInLocalZero = WorldToLocal.TransformPosition(View->GetTemporalLODOrigin(0, bMultipleSections));
1863           Объявляет — FVector ViewOriginInLocalOne = WorldToLocal.TransformPosition(View->GetTemporalLODOrigin(1, bMultipleSections));
1864           Объявляет — float LODPlanesMax[MAX_STATIC_MESH_LODS];
1865           Объявляет — float LODPlanesMin[MAX_STATIC_MESH_LODS];
1867           Объявляет — const bool bIsOrtho = !View->ViewMatrices.IsPerspectiveProjection();
1868           Объявляет — const float MinSize = bIsOrtho ? 0.0f : CVarFoliageMinimumScreenSize.GetValueOnRenderThread();
1869           Объявляет — const float LODScale = UserData_AllInstances.LODDistanceScale;
1870           Объявляет — int MaxEndCullDistance = CVarFoliageMaxEndCullDistance.GetValueOnRenderThread();
1871           Объявляет — const float LODRandom = CVarRandomLODRange.GetValueOnRenderThread();
1872           Объявляет — const float MaxDrawDistanceScale = GetCachedScalabilityCVars().ViewDistanceScale;
1873           Объявляет — const float SphereRadius = RenderData->Bounds.SphereRadius + GetMaxWorldPositionOffsetExtent();
1875           Вызывает checkSlow(NumLODs > 0)
1877           Объявляет — float FinalCull = MAX_flt;
1878           Если (MinSize > 0.0)
1880             Записывает в FinalCull значение ComputeBoundsDrawDistance(MinSize, SphereRadius, View->ViewMatrices.GetViewToClip()) * LODScale
1882           Если (View->SceneViewInitOptions.OverrideFarClippingPlaneDistance > 0.0f)
1884             Записывает в FinalCull значение FMath::Min(FinalCull, View->SceneViewInitOptions.OverrideFarClippingPlaneDistance * MaxDrawDistanceScale)
1886           Объявляет — int32 EndCullDistance = UserData_AllInstances.EndCullDistance * MaxDrawDistanceScale;
1887           Если (MaxEndCullDistance > 0)
1889             Если (EndCullDistance > 0)
1891               Записывает в EndCullDistance значение FMath::Min(MaxEndCullDistance, EndCullDistance)
1893             Иначе
1895               Записывает в EndCullDistance значение MaxEndCullDistance
1898           Если (EndCullDistance > 0.0f)
1900             Записывает в FinalCull значение FMath::Min(FinalCull, EndCullDistance)
1902           Записывает в ElementParams.FinalCullDistance значение FinalCull
1904           Цикл — for (int32 LODIndex = 1; LODIndex < NumLODs; LODIndex++)
1906             Объявляет — float Distance = ComputeBoundsDrawDistance(RenderData->ScreenSize[LODIndex].GetValue(), SphereRadius, View->ViewMatrices.GetViewToClip()) * LODScale;
1907             Записывает в LODPlanesMin[LODIndex - 1] значение FMath::Min(FinalCull - LODRandom, Distance - LODRandom)
1908             Записывает в LODPlanesMax[LODIndex - 1] значение FMath::Min(FinalCull, Distance)
1910           Записывает в LODPlanesMin[NumLODs - 1] значение FinalCull - LODRandom
1911           Записывает в LODPlanesMax[NumLODs - 1] значение FinalCull
1916           Объявляет — int32 MinLOD = ClampedMinLOD;
1917           Объявляет — int32 MaxLOD = NumLODs;
1920           Объявляет — const int8 CurFirstLODIdx = GetCurrentFirstLODIdx_RenderThread();
1921           Записывает в MinLOD значение FMath::Max(MinLOD, CurFirstLODIdx)
1923           Вызывает CalcLOD(MinLOD, MaxLOD, UnbuiltBounds[0].Min, UnbuiltBounds[0].Max, ViewOriginInLocalZero, ViewOriginInLocalOne, LODPlanesMin, LODPlanesMax)
1924           Объявляет — int32 FirstIndexInRun = 0;
1925           Цикл — for (int32 Index = 1; Index < UnbuiltInstanceCount; ++Index)
1927             Объявляет — int32 TempMinLOD = ClampedMinLOD;
1928             Объявляет — int32 TempMaxLOD = NumLODs;
1929             Вызывает CalcLOD(TempMinLOD, TempMaxLOD, UnbuiltBounds[Index].Min, UnbuiltBounds[Index].Max, ViewOriginInLocalZero, ViewOriginInLocalOne, LODPlanesMin, LODPlanesMax)
1930             Если (TempMinLOD != MinLOD)
1932               Если (MinLOD < NumLODs)
1934                 Вызывает InstanceParams.AddRun(MinLOD, MinLOD, FirstIndexInRun + FirstUnbuiltIndex, (Index - 1) + FirstUnbuiltIndex - 1)
1936               Записывает в MinLOD значение TempMinLOD
1937               Записывает в FirstIndexInRun значение Index
1940           Вызывает InstanceParams.AddRun(MinLOD, MinLOD, FirstIndexInRun + FirstUnbuiltIndex, FirstUnbuiltIndex + UnbuiltInstanceCount - 1)
1943       Иначе
1946         Объявляет — const int8 LowestLOD = (RenderData->LODResources.Num() - 1);
1947         Вызывает InstanceParams.AddRun(LowestLOD, LowestLOD, FirstUnbuiltIndex, FirstUnbuiltIndex + UnbuiltInstanceCount - 1)
1949       Вызывает FillDynamicMeshElements(View, Collector, ElementParams, InstanceParams)
1952     Если (View->Family->EngineShowFlags.HISMCOcclusionBounds)
1954       Перебор — for (auto& OcclusionBound : OcclusionBounds)
1956         Вызывает DrawWireBox(Collector.GetPDI(ViewIndex), OcclusionBound.GetBox(), FColor(255, 0, 0), View->Family->EngineShowFlags.Game ? SDPG_World : SDPG_Foreground)
1960     Если (View->Family->EngineShowFlags.HISMCClusterTree)
1962       Объявляет — FColor StartingColor(100, 0, 0);
1963       Объявляет — const float MaxWorldPositionOffset = GetMaxWorldPositionOffsetExtent();
1965       Перебор — for (const FClusterNode& CulsterNode : ClusterTree)
1967         Вызывает DrawWireBox(Collector.GetPDI(ViewIndex), GetLocalToWorld(), FBox(CulsterNode.BoundMin, CulsterNode.BoundMax).ExpandBy(MaxWorldPositionOffset), StartingColor, View->Family->EngineShowFlags.Game ? SDPG_World : SDPG_Foreground)
1968         Обновляет StartingColor.R операцией += с 5
1969         Обновляет StartingColor.G операцией += с 5
1970         Обновляет StartingColor.B операцией += с 5
1974     Если (View->Family->EngineShowFlags.InstancedStaticMeshes)
1976       Вызывает RenderBounds(Collector.GetPDI(ViewIndex), ViewFamily.EngineShowFlags, GetBounds(), IsSelected())
```

<a id="sym-1328922"></a>

## FHierarchicalStaticMeshSceneProxy::AcceptOcclusionResults

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 1983 · function

```
void FHierarchicalStaticMeshSceneProxy::AcceptOcclusionResults(const FSceneView * View,TArray<bool> * Results,int32 ResultsStart,int32 NumResults)
```

AST · строки 1983–2015

```
1986 Если (OcclusionBounds.Num() == NumResults && SceneProxyCreatedFrameNumberRenderThread < GFrameNumberRenderThread)
1989   Вызывает OcclusionResultsMutex.Lock()
1991   Объявляет — uint32 ViewId = View->GetViewKey();
1992   Объявляет — FFoliageOcclusionResults* OldResults = OcclusionResults.Find(ViewId);
1993   Если (OldResults)
1995     Записывает в OldResults->FrameNumberRenderThread значение GFrameNumberRenderThread
1996     Записывает в OldResults->Results значение *Results
1997     Записывает в OldResults->ResultsStart значение ResultsStart
1998     Записывает в OldResults->NumResults значение NumResults
2000   Иначе
2003     Цикл — for (auto Iter = OcclusionResults.CreateIterator(); Iter; ++Iter)
2005       Если (Iter.Value().FrameNumberRenderThread != GFrameNumberRenderThread)
2007         Вызывает Iter.RemoveCurrent()
2010     Вызывает OcclusionResults.Add(ViewId, FFoliageOcclusionResults(Results, ResultsStart, NumResults))
2013   Вызывает OcclusionResultsMutex.Unlock()
```

<a id="sym-1328923"></a>

## FHierarchicalStaticMeshSceneProxy::GetOcclusionQueries

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2017 · function

```
const TArray<FBoxSphereBounds> * FHierarchicalStaticMeshSceneProxy::GetOcclusionQueries(const FSceneView * View) const
```

Применяет унарный оператор & к OcclusionBounds и возвращает результат.

AST · строки 2017–2020

```
2019 Возвращает &OcclusionBounds
```

<a id="sym-1328924"></a>

## FHierarchicalStaticMeshSceneProxy::GetInstanceDrawDistanceMinMax

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2022 · function

```
bool FHierarchicalStaticMeshSceneProxy::GetInstanceDrawDistanceMinMax(FVector2f & OutDistanceMinMax) const
```

AST · строки 2022–2032

```
2030 Записывает в OutDistanceMinMax значение FVector2f(0, 0)
2031 Возвращает false
```

<a id="sym-1328925"></a>

## UHierarchicalInstancedStaticMeshComponent::CalcBounds

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2034 · function

```
FBoxSphereBounds UHierarchicalInstancedStaticMeshComponent::CalcBounds(const FTransform & BoundTransform) const
```

AST · строки 2034–2050

```
2036 Вызывает ensure(BuiltInstanceBounds.IsValid || ClusterTreePtr->Num() == 0)
2038 Если (BuiltInstanceBounds.IsValid || UnbuiltInstanceBounds.IsValid)
2040   Объявляет — FBoxSphereBounds Result = (BuiltInstanceBounds + UnbuiltInstanceBounds).TransformBy(BoundTransform);
2041   Обновляет Result.BoxExtent операцией *= с BoundsScale
2042   Обновляет Result.SphereRadius операцией *= с BoundsScale
2043   Возвращает Result
2045 Иначе
2047   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UHierarchicalInstancedStaticMeshComponent_CalcBounds_SlowPath)
2048   Возвращает Super::CalcBounds(BoundTransform)
```

<a id="sym-1328926"></a>

## UHierarchicalInstancedStaticMeshComponent::GetClusterTreeBounds

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2052 · function

```
FBox UHierarchicalInstancedStaticMeshComponent::GetClusterTreeBounds(TArray<FClusterNode> const & InClusterTree,const FVector & InOffset)
```

AST · строки 2052–2056

```
2055 Возвращает (InClusterTree.Num() > 0 ? FBox(InOffset + FVector(InClusterTree[0].BoundMin), InOffset + FVector(InClusterTree[0].BoundMax)) : FBox(ForceInit))
```

<a id="sym-1328927"></a>

## UHierarchicalInstancedStaticMeshComponent::UHierarchicalInstancedStaticMeshComponent

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2058 · function

```
UHierarchicalInstancedStaticMeshComponent::UHierarchicalInstancedStaticMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2058–2081

```
2059 Инициализирует — : Super(ObjectInitializer) , ClusterTreePtr(MakeShareable(new TArray<FClusterNode>)) , bUseTranslatedInstanceSpace(false) , TranslatedInstanceSpaceOrigin(ForceInitToZero) , NumBuiltInstances(0) , NumBuiltRenderInstances(0) , UnbuiltInstanceBounds(ForceInit) , bEnableDensityScaling(false) , CurrentDensityScaling(1.0f) , OcclusionLayerNumNodes(0) , InstanceCountToRender(0) , bIsAsyncBuilding(false) , bIsOutOfDate(false) , bConcurrentChanges(false) , bAutoRebuildTreeOnInstanceChanges(true) #if WITH_EDITOR , bCanEnableDensityScaling(true)
2078 Вызывает PrimitiveInstanceDataManager.SetMode(FPrimitiveInstanceDataManager::EMode::Legacy)
2079 Записывает в bCanEverAffectNavigation значение true
2080 Записывает в bUseAsOccluder значение false
```

<a id="sym-1328928"></a>

## UHierarchicalInstancedStaticMeshComponent::~UHierarchicalInstancedStaticMeshComponent

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2083 · function

```
UHierarchicalInstancedStaticMeshComponent::~UHierarchicalInstancedStaticMeshComponent()
```

AST · строки 2083–2090

```
2085 Если (ProxySize)
2087   Вызывает DEC_DWORD_STAT_BY(STAT_FoliageInstanceBuffers, ProxySize)
2089 Записывает в ProxySize значение 0
```

<a id="sym-1328929"></a>

## UHierarchicalInstancedStaticMeshComponent::PostStaticMeshCompilation

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2094 · function

```
void UHierarchicalInstancedStaticMeshComponent::PostStaticMeshCompilation()
```

AST · строки 2094–2099

```
2096 Вызывает BuildTreeIfOutdated(false, true)
2098 Вызывает Super::PostStaticMeshCompilation()
```

<a id="sym-1328930"></a>

## UHierarchicalInstancedStaticMeshComponent::PostEditUndo

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2101 · function

```
void UHierarchicalInstancedStaticMeshComponent::PostEditUndo()
```

AST · строки 2101–2108

```
2103 Вызывает Super::PostEditUndo()
2107 Вызывает BuildTreeIfOutdated(/*Async*/false, /*ForceUpdate*/true)
```

<a id="sym-1328931"></a>

## UHierarchicalInstancedStaticMeshComponent::PostEditChangeChainProperty

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2110 · function

```
void UHierarchicalInstancedStaticMeshComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 2110–2130

```
2112 Если ((PropertyChangedEvent.Property != NULL && PropertyChangedEvent.Property->GetFName() == "InstancingRandomSeed"))
2114   Вызывает InitializeInstancingRandomSeed()
2117 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
2119 Если ((PropertyChangedEvent.Property != NULL && PropertyChangedEvent.Property->GetFName() == "PerInstanceSMData") || (PropertyChangedEvent.Property != NULL && PropertyChangedEvent.Property->GetFName() == "PerInstanceSMCustomData") || (PropertyChangedEvent.Property != NULL && PropertyChangedEvent.Property->GetFName() == "Transform") || (PropertyChangedEvent.Property != NULL && PropertyChangedEvent.Property->GetFName() == "StaticMesh"))
2124   Если (FApp::CanEverRender())
2127     Вызывает BuildTreeIfOutdated(/*Async*/false, /*ForceUpdate*/true)
```

<a id="sym-1328932"></a>

## UHierarchicalInstancedStaticMeshComponent::Serialize

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2133 · function

```
void UHierarchicalInstancedStaticMeshComponent::Serialize(FArchive & Ar)
```

AST · строки 2133–2168

```
2135 Вызывает LLM_SCOPE(ELLMTag::InstancedMesh)
2137 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
2140 Если (Ar.IsSaving() && Ar.IsPersistent())
2142   Вызывает BuildTreeIfOutdated(/*Async*/false, /*ForceUpdate*/false)
2145 Вызывает Super::Serialize(Ar)
2147 Если (Ar.IsLoading())
2149   Записывает в ClusterTreePtr значение MakeShareable(new TArray<FClusterNode>)
2152 Если (Ar.IsLoading() && Ar.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::HISMCClusterTreeMigration)
2155   Объявляет — TArray<FClusterNode_DEPRECATED> ClusterTree_DEPRECATED;
2156   Вызывает ClusterTree_DEPRECATED.BulkSerialize(Ar)
2158 Иначе
2160   Вызывает ClusterTreePtr->BulkSerialize(Ar)
2163 Если (Ar.IsLoading() && !BuiltInstanceBounds.IsValid)
2165   Объявляет — TArray<FClusterNode>& ClusterTree = *ClusterTreePtr.Get();
2166   Записывает в BuiltInstanceBounds значение GetClusterTreeBounds(ClusterTree, TranslatedInstanceSpaceOrigin)
```

<a id="sym-1328933"></a>

## UHierarchicalInstancedStaticMeshComponent::GetResourceSizeEx

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2170 · function

```
void UHierarchicalInstancedStaticMeshComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 2170–2180

```
2172 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
2174 Если (ClusterTreePtr.IsValid())
2176   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(ClusterTreePtr->GetAllocatedSize())
2178 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(SortedInstances.GetAllocatedSize())
2179 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(UnbuiltInstanceBoundsList.GetAllocatedSize())
```

<a id="sym-1328934"></a>

## UHierarchicalInstancedStaticMeshComponent::PostEditImport

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2182 · function

```
void UHierarchicalInstancedStaticMeshComponent::PostEditImport()
```

AST · строки 2182–2188

```
2184 Вызывает Super::PostEditImport()
2187 Вызывает BuildTreeIfOutdated(/*Async*/false,/*ForceUpdate*/true)
```

<a id="sym-1328935"></a>

## UHierarchicalInstancedStaticMeshComponent::PostLoad

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2190 · function

```
void UHierarchicalInstancedStaticMeshComponent::PostLoad()
```

AST · строки 2190–2204

```
2193 Объявляет — AActor* Owner = GetOwner();
2194 Если (Owner != nullptr)
2196   Объявляет — ULevel* OwnerLevel = Owner->GetLevel();
2197   Если (OwnerLevel != nullptr && OwnerLevel->MapBuildData != nullptr)
2199     Вызывает OwnerLevel->MapBuildData->ConditionalPostLoad()
2203 Вызывает Super::PostLoad()
```

<a id="sym-1328936"></a>

## UHierarchicalInstancedStaticMeshComponent::RemoveInstancesInternal

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2206 · function

```
void UHierarchicalInstancedStaticMeshComponent::RemoveInstancesInternal(TConstArrayView<int32> InstanceIndices)
```

AST · строки 2206–2230

```
2208 Если ( !InstanceIndices.IsEmpty())
2210   Записывает в bIsOutOfDate значение true
2211   Обновляет bConcurrentChanges операцией |= с IsAsyncBuilding()
2214 Цикл — for (int32 Index = 0; Index < InstanceIndices.Num(); ++Index)
2216   Объявляет — int32 InstanceIndex = InstanceIndices[Index];
2218   Вызывает Super::RemoveInstanceInternal(InstanceIndex, false, true)
2220   Если (InstanceReorderTable.IsValidIndex(InstanceIndex))
2223     Объявляет — int32 RenderIndex = InstanceReorderTable[InstanceIndex];
2224     Вызывает InstanceReorderTable.RemoveAtSwap(InstanceIndex, EAllowShrinking::No)
2228 Вызывает PerInstanceSMData.Shrink()
```

<a id="sym-1328937"></a>

## UHierarchicalInstancedStaticMeshComponent::RemoveInstances

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2232 · function

```
bool UHierarchicalInstancedStaticMeshComponent::RemoveInstances(const TArray<int32> & InstancesToRemove)
```

Возвращает результат RemoveInstances с аргументами InstancesToRemove, false /*bInstanceArrayAlreadySortedInReverseOrder*/. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2232–2235

```
2234 Возвращает RemoveInstances(InstancesToRemove, false /*bInstanceArrayAlreadySortedInReverseOrder*/)
```

<a id="sym-1328938"></a>

## UHierarchicalInstancedStaticMeshComponent::RemoveInstances

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2237 · function

```
bool UHierarchicalInstancedStaticMeshComponent::RemoveInstances(const TArray<int32> & InstancesToRemove,bool bInstanceArrayAlreadySortedInReverseOrder)
```

AST · строки 2237–2282

```
2239 Вызывает LLM_SCOPE(ELLMTag::StaticMesh)
2241 Если (InstancesToRemove.Num() == 0)
2243   Возвращает true
2246 Вызывает SCOPE_CYCLE_COUNTER(STAT_HISMCRemoveInstance)
2248 Объявляет — auto RemoveInstanceFromSortedArray = [this](const TArray<int32>& SortedInstancesToRemove) -> bool { if (!PerInstanceSMData.IsValidIndex(SortedInstancesToRemove[0]) || !PerInstanceSMData.IsValidIndex(SortedInstancesToRemove.Last())) { return false; } RemoveInstancesInternal(SortedInstancesToRemove); if (bAutoRebuildTreeOnInstanceChanges) { BuildTreeIfOutdated(/*Async*/true, /*ForceUpdate*/false); } MarkRenderStateDirty(); return true; };
2267 Объявляет — bool bSuccess = false;
2268 Если (bInstanceArrayAlreadySortedInReverseOrder)
2270   Записывает в bSuccess значение RemoveInstanceFromSortedArray(InstancesToRemove)
2272 Иначе
2274   Объявляет — TArray<int32> SortedInstancesToRemove = InstancesToRemove;
2277   Вызывает SortedInstancesToRemove.Sort(TGreater<int32>())
2278   Записывает в bSuccess значение RemoveInstanceFromSortedArray(SortedInstancesToRemove)
2281 Возвращает bSuccess
```

<a id="sym-1328939"></a>

## UHierarchicalInstancedStaticMeshComponent::RemoveInstances::__anon8fd233250202

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2249 · function

```
bool UHierarchicalInstancedStaticMeshComponent::RemoveInstances::__anon8fd233250202(const TArray<int32>& SortedInstancesToRemove)
```

Лямбда AST · строки 2249–2265

```
2248 Захват лямбды — [this]
2250 Если (!PerInstanceSMData.IsValidIndex(SortedInstancesToRemove[0]) || !PerInstanceSMData.IsValidIndex(SortedInstancesToRemove.Last()))
2252   Возвращает false
2255 Вызывает RemoveInstancesInternal(SortedInstancesToRemove)
2257 Если (bAutoRebuildTreeOnInstanceChanges)
2259   Вызывает BuildTreeIfOutdated(/*Async*/true, /*ForceUpdate*/false)
2262 Вызывает MarkRenderStateDirty()
2264 Возвращает true
```

<a id="sym-1328940"></a>

## UHierarchicalInstancedStaticMeshComponent::RemoveInstance

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2284 · function

```
bool UHierarchicalInstancedStaticMeshComponent::RemoveInstance(int32 InstanceIndex)
```

AST · строки 2284–2303

```
2286 Если (!PerInstanceSMData.IsValidIndex(InstanceIndex))
2288   Возвращает false
2291 Вызывает SCOPE_CYCLE_COUNTER(STAT_HISMCRemoveInstance)
2293 Вызывает RemoveInstancesInternal(MakeArrayView<const int32>(&InstanceIndex, 1))
2295 Если (bAutoRebuildTreeOnInstanceChanges)
2297   Вызывает BuildTreeIfOutdated(/*Async*/true, /*ForceUpdate*/false)
2300 Вызывает MarkRenderStateDirty()
2302 Возвращает true
```

<a id="sym-1328941"></a>

## UHierarchicalInstancedStaticMeshComponent::UpdateInstanceTransform

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2305 · function

```
bool UHierarchicalInstancedStaticMeshComponent::UpdateInstanceTransform(int32 InstanceIndex,const FTransform & NewInstanceTransform,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

AST · строки 2305–2367

```
2307 Если (!PerInstanceSMData.IsValidIndex(InstanceIndex))
2309   Возвращает false
2312 Записывает в bIsOutOfDate значение true
2314 Обновляет bConcurrentChanges операцией |= с IsAsyncBuilding()
2316 Объявляет — const int32 RenderIndex = GetRenderIndex(InstanceIndex);
2317 Объявляет — const FMatrix OldTransform = PerInstanceSMData[InstanceIndex].Transform;
2318 Объявляет — const FTransform NewLocalTransform = bWorldSpace ? NewInstanceTransform.GetRelativeTransform(GetComponentTransform()) : NewInstanceTransform;
2319 Объявляет — const FVector NewLocalLocation = NewLocalTransform.GetTranslation();
2321 Объявляет — const bool bIsOmittedInstance = (RenderIndex == INDEX_NONE);
2322 Объявляет — const bool bIsBuiltInstance = !bIsOmittedInstance && RenderIndex < NumBuiltRenderInstances;
2324 Объявляет — bool bAllowInPlaceUpdateForRotationOrScaleChange = true;
2330 Ветка препроцессора — #if WITH_EDITOR
2331   Если (const UWorld* World = GetWorld())
2333     Объявляет — const bool bIsGameWorld = World->IsGameWorld();
2334     Записывает в bAllowInPlaceUpdateForRotationOrScaleChange значение bIsGameWorld
2339 Объявляет — const bool bDoInPlaceUpdate = bAllowInPlaceUpdateForRotationOrScaleChange && bIsBuiltInstance && NewLocalLocation.Equals(OldTransform.GetOrigin());
2341 Объявляет — bool Result = Super::UpdateInstanceTransform(InstanceIndex, NewInstanceTransform, bWorldSpace, bMarkRenderStateDirty, bTeleport);
2344 Если (Result && GetStaticMesh() && !GetStaticMesh()->IsCompiling() && GetStaticMesh()->HasValidRenderData())
2346   Объявляет — const FBox NewInstanceBounds = GetStaticMesh()->GetBounds().GetBox().TransformBy(NewLocalTransform);
2348   Если (bDoInPlaceUpdate)
2351     Объявляет — const FBox OldInstanceBounds = GetStaticMesh()->GetBounds().GetBox().TransformBy(OldTransform);
2352     Если (!OldInstanceBounds.IsInside(NewInstanceBounds))
2354       Обновляет BuiltInstanceBounds операцией += с NewInstanceBounds
2357   Иначе
2359     Обновляет UnbuiltInstanceBounds операцией += с NewInstanceBounds
2360     Вызывает UnbuiltInstanceBoundsList.Add(NewInstanceBounds)
2362     Вызывает BuildTreeIfOutdated(/*Async*/true, /*ForceUpdate*/false)
2366 Возвращает Result
```

<a id="sym-1328942"></a>

## UHierarchicalInstancedStaticMeshComponent::SetCustomDataValue

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2369 · function

```
bool UHierarchicalInstancedStaticMeshComponent::SetCustomDataValue(int32 InstanceIndex,int32 CustomDataIndex,float CustomDataValue,bool bMarkRenderStateDirty)
```

AST · строки 2369–2384

```
2371 Если (!PerInstanceSMData.IsValidIndex(InstanceIndex) || CustomDataIndex < 0 || CustomDataIndex >= NumCustomDataFloats)
2373   Возвращает false
2376 Если (IsAsyncBuilding())
2379   Записывает в bConcurrentChanges значение true
2382 Объявляет — bool Result = Super::SetCustomDataValue(InstanceIndex, CustomDataIndex, CustomDataValue, bMarkRenderStateDirty);
2383 Возвращает Result
```

<a id="sym-1328943"></a>

## UHierarchicalInstancedStaticMeshComponent::SetCustomData

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2386 · function

```
bool UHierarchicalInstancedStaticMeshComponent::SetCustomData(int32 InstanceIndex,TArrayView<const float> InCustomData,bool bMarkRenderStateDirty)
```

AST · строки 2386–2401

```
2388 Если (!PerInstanceSMData.IsValidIndex(InstanceIndex) || InCustomData.Num() == 0)
2390   Возвращает false
2393 Если (IsAsyncBuilding())
2396   Записывает в bConcurrentChanges значение true
2399 Объявляет — bool Result = Super::SetCustomData(InstanceIndex, InCustomData, bMarkRenderStateDirty);
2400 Возвращает Result
```

<a id="sym-1328944"></a>

## UHierarchicalInstancedStaticMeshComponent::BatchUpdateInstancesTransforms

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2403 · function

```
bool UHierarchicalInstancedStaticMeshComponent::BatchUpdateInstancesTransforms(int32 StartInstanceIndex,const TArray<FTransform> & NewInstancesTransforms,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

AST · строки 2403–2406

```
2405 Возвращает BatchUpdateInstancesTransformsInternal(StartInstanceIndex, MakeArrayView(NewInstancesTransforms), bWorldSpace, bMarkRenderStateDirty, bTeleport)
```

<a id="sym-1328945"></a>

## UHierarchicalInstancedStaticMeshComponent::BatchUpdateInstancesTransforms

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2408 · function

```
bool UHierarchicalInstancedStaticMeshComponent::BatchUpdateInstancesTransforms(int32 StartInstanceIndex,TArrayView<const FTransform> NewInstancesTransforms,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

Возвращает результат BatchUpdateInstancesTransformsInternal с аргументами StartInstanceIndex, NewInstancesTransforms, bWorldSpace, bMarkRenderStateDirty, bTeleport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2408–2411

```
2410 Возвращает BatchUpdateInstancesTransformsInternal(StartInstanceIndex, NewInstancesTransforms, bWorldSpace, bMarkRenderStateDirty, bTeleport)
```

<a id="sym-1328946"></a>

## UHierarchicalInstancedStaticMeshComponent::BatchUpdateInstancesTransformsInternal

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2413 · function

```
bool UHierarchicalInstancedStaticMeshComponent::BatchUpdateInstancesTransformsInternal(int32 StartInstanceIndex,TArrayView<const FTransform> NewInstancesTransforms,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

AST · строки 2413–2427

```
2415 Объявляет — bool BatchResult = true;
2417 Объявляет — int32 InstanceIndex = StartInstanceIndex;
2418 Перебор — for(const FTransform& NewInstanceTransform : NewInstancesTransforms)
2420   Объявляет — bool Result = UpdateInstanceTransform(InstanceIndex, NewInstanceTransform, bWorldSpace, bMarkRenderStateDirty, bTeleport);
2421   Записывает в BatchResult значение BatchResult && Result
2423   Операция — InstanceIndex++
2426 Возвращает BatchResult
```

<a id="sym-1328947"></a>

## UHierarchicalInstancedStaticMeshComponent::BatchUpdateInstancesTransform

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2429 · function

```
bool UHierarchicalInstancedStaticMeshComponent::BatchUpdateInstancesTransform(int32 StartInstanceIndex,int32 NumInstances,const FTransform & NewInstancesTransform,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

AST · строки 2429–2441

```
2431 Объявляет — bool BatchResult = true;
2433 Объявляет — int32 EndInstanceIndex = StartInstanceIndex + NumInstances;
2434 Цикл — for(int32 InstanceIndex = StartInstanceIndex; InstanceIndex < EndInstanceIndex; ++InstanceIndex)
2436   Объявляет — bool Result = UpdateInstanceTransform(InstanceIndex, NewInstancesTransform, bWorldSpace, bMarkRenderStateDirty, bTeleport);
2437   Записывает в BatchResult значение BatchResult && Result
2440 Возвращает BatchResult
```

<a id="sym-1328948"></a>

## UHierarchicalInstancedStaticMeshComponent::BatchUpdateInstancesData

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2443 · function

```
bool UHierarchicalInstancedStaticMeshComponent::BatchUpdateInstancesData(int32 StartInstanceIndex,int32 NumInstances,FInstancedStaticMeshInstanceData * StartInstanceData,bool bMarkRenderStateDirty,bool bTeleport)
```

AST · строки 2443–2451

```
2445 Объявляет — bool BatchResult = true;
2447 Вызывает Super::BatchUpdateInstancesData(StartInstanceIndex, NumInstances, StartInstanceData, bMarkRenderStateDirty, bTeleport)
2448 Вызывает BuildTreeIfOutdated(/*Async*/true, /*ForceUpdate*/false)
2450 Возвращает BatchResult
```

<a id="sym-1328949"></a>

## UHierarchicalInstancedStaticMeshComponent::ApplyComponentInstanceData

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2453 · function

```
void UHierarchicalInstancedStaticMeshComponent::ApplyComponentInstanceData(FInstancedStaticMeshComponentInstanceData * InstancedMeshData)
```

AST · строки 2453–2458

```
2455 Вызывает UInstancedStaticMeshComponent::ApplyComponentInstanceData(InstancedMeshData)
2457 Вызывает BuildTreeIfOutdated(/*Async*/false, /*ForceUpdate*/true)
```

<a id="sym-1328950"></a>

## UHierarchicalInstancedStaticMeshComponent::PreAllocateInstancesMemory

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2460 · function

```
void UHierarchicalInstancedStaticMeshComponent::PreAllocateInstancesMemory(int32 AddedInstanceCount)
```

AST · строки 2460–2466

```
2462 Вызывает Super::PreAllocateInstancesMemory(AddedInstanceCount)
2464 Вызывает InstanceReorderTable.Reserve(InstanceReorderTable.Num() + AddedInstanceCount)
2465 Вызывает UnbuiltInstanceBoundsList.Reserve(UnbuiltInstanceBoundsList.Num() + AddedInstanceCount)
```

<a id="sym-1328951"></a>

## UHierarchicalInstancedStaticMeshComponent::AddInstance

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2468 · function

```
int32 UHierarchicalInstancedStaticMeshComponent::AddInstance(const FTransform & InstanceTransform,bool bWorldSpace)
```

AST · строки 2468–2500

```
2470 Вызывает SCOPE_CYCLE_COUNTER(STAT_HISMCAddInstance)
2473 Вызывает InitializeInstancingRandomSeed()
2475 Объявляет — int32 InstanceIndex = UInstancedStaticMeshComponent::AddInstance(InstanceTransform, bWorldSpace);
2478 Если (InstanceIndex != INDEX_NONE && GetStaticMesh() && !GetStaticMesh()->IsCompiling() && GetStaticMesh()->HasValidRenderData(false))
2480   Вызывает check(InstanceIndex == InstanceReorderTable.Num())
2482   Записывает в bIsOutOfDate значение true
2483   Обновляет bConcurrentChanges операцией |= с IsAsyncBuilding()
2485   Объявляет — int32 InitialBufferOffset = InstanceCountToRender - InstanceReorderTable.Num();
2486   Вызывает InstanceReorderTable.Add(InitialBufferOffset + InstanceIndex)
2487   Операция — ++InstanceCountToRender
2489   Объявляет — const FBox NewInstanceBounds = GetStaticMesh()->GetBounds().GetBox().TransformBy(PerInstanceSMData[InstanceIndex].Transform);
2490   Обновляет UnbuiltInstanceBounds операцией += с NewInstanceBounds
2491   Вызывает UnbuiltInstanceBoundsList.Add(NewInstanceBounds)
2493   Если (bAutoRebuildTreeOnInstanceChanges)
2495     Вызывает BuildTreeIfOutdated(/*Async*/true, /*ForceUpdate*/false)
2499 Возвращает InstanceIndex
```

<a id="sym-1328952"></a>

## UHierarchicalInstancedStaticMeshComponent::AddInstances

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2502 · function

```
TArray<int32> UHierarchicalInstancedStaticMeshComponent::AddInstances(const TArray<FTransform> & InstanceTransforms,bool bShouldReturnIndices,bool bWorldSpace,bool bUpdateNavigation)
```

AST · строки 2502–2541

```
2504 Вызывает SCOPE_CYCLE_COUNTER(STAT_HISMCAddInstances)
2507 Вызывает InitializeInstancingRandomSeed()
2509 Объявляет — TArray<int32> InstanceIndices = UInstancedStaticMeshComponent::AddInstances(InstanceTransforms, true, bWorldSpace, bUpdateNavigation);
2512 Если (InstanceIndices.Num() > 0 && GetStaticMesh() && !GetStaticMesh()->IsCompiling() && GetStaticMesh()->HasValidRenderData(false))
2514   Записывает в bIsOutOfDate значение true
2515   Обновляет bConcurrentChanges операцией |= с IsAsyncBuilding()
2517   Объявляет — const int32 Count = InstanceIndices.Num();
2519   Вызывает InstanceReorderTable.Reserve(InstanceReorderTable.Num() + Count)
2520   Вызывает UnbuiltInstanceBoundsList.Reserve(UnbuiltInstanceBoundsList.Num() + Count)
2522   Объявляет — const int32 InitialBufferOffset = InstanceCountToRender - InstanceReorderTable.Num();
2524   Перебор — for (const int32 InstanceIndex : InstanceIndices)
2526     Вызывает InstanceReorderTable.Add(InitialBufferOffset + InstanceIndex)
2527     Операция — ++InstanceCountToRender
2529     Объявляет — const FBox NewInstanceBounds = GetStaticMesh()->GetBounds().GetBox().TransformBy(PerInstanceSMData[InstanceIndex].Transform);
2530     Обновляет UnbuiltInstanceBounds операцией += с NewInstanceBounds
2531     Вызывает UnbuiltInstanceBoundsList.Add(NewInstanceBounds)
2534   Если (bAutoRebuildTreeOnInstanceChanges)
2536     Вызывает BuildTreeIfOutdated(/*Async*/true, /*ForceUpdate*/false)
2540 Возвращает bShouldReturnIndices ? InstanceIndices : TArray<int32>()
```

<a id="sym-1328953"></a>

## UHierarchicalInstancedStaticMeshComponent::ClearInstances

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2543 · function

```
void UHierarchicalInstancedStaticMeshComponent::ClearInstances()
```

AST · строки 2543–2562

```
2545 Записывает в bIsOutOfDate значение true
2546 Обновляет bConcurrentChanges операцией |= с IsAsyncBuilding()
2548 Записывает в ClusterTreePtr значение MakeShareable(new TArray<FClusterNode>)
2549 Записывает в NumBuiltInstances значение 0
2550 Записывает в NumBuiltRenderInstances значение 0
2551 Записывает в InstanceCountToRender значение 0
2552 Вызывает SortedInstances.Empty()
2553 Вызывает UnbuiltInstanceBounds.Init()
2554 Вызывает UnbuiltInstanceBoundsList.Empty()
2556 Если (ProxySize)
2558   Вызывает DEC_DWORD_STAT_BY(STAT_FoliageInstanceBuffers, ProxySize)
2561 Вызывает UInstancedStaticMeshComponent::ClearInstances()
```

<a id="sym-1328954"></a>

## UHierarchicalInstancedStaticMeshComponent::GetVertsForLOD

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2564 · function

```
int32 UHierarchicalInstancedStaticMeshComponent::GetVertsForLOD(int32 LODIndex)
```

AST · строки 2564–2571

```
2566 Если (GetStaticMesh() && GetStaticMesh()->HasValidRenderData(true, LODIndex))
2568   Возвращает GetStaticMesh()->GetNumVertices(LODIndex)
2570 Возвращает 0
```

<a id="sym-1328955"></a>

## UHierarchicalInstancedStaticMeshComponent::DesiredInstancesPerLeaf

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2573 · function

```
int32 UHierarchicalInstancedStaticMeshComponent::DesiredInstancesPerLeaf()
```

AST · строки 2573–2582

```
2575 Объявляет — int32 LOD0Verts = GetVertsForLOD(0);
2576 Объявляет — int32 VertsToSplit = CVarMinVertsToSplitNode.GetValueOnAnyThread();
2577 Если (LOD0Verts)
2579   Возвращает FMath::Clamp(VertsToSplit / LOD0Verts, 1, 1024)
2581 Возвращает 16
```

<a id="sym-1328956"></a>

## UHierarchicalInstancedStaticMeshComponent::ActualInstancesPerLeaf

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2584 · function

```
float UHierarchicalInstancedStaticMeshComponent::ActualInstancesPerLeaf()
```

AST · строки 2584–2606

```
2586 Объявляет — const TArray<FClusterNode>& ClusterTree = *ClusterTreePtr;
2587 Если (ClusterTree.Num())
2589   Объявляет — int32 NumLeaves = 0;
2590   Объявляет — int32 NumInstances = 0;
2591   Цикл — for (int32 Index = ClusterTree.Num() - 1; Index >= 0; Index--)
2593     Если (ClusterTree[Index].FirstChild >= 0)
2595       Выходит из ближайшего цикла или switch — break;
2597     Операция — NumLeaves++
2598     Обновляет NumInstances операцией += с 1 + ClusterTree[Index].LastInstance - ClusterTree[Index].FirstInstance
2600   Если (NumLeaves)
2602     Возвращает float(NumInstances) / float(NumLeaves)
2605 Возвращает 0.0f
```

<a id="sym-1328957"></a>

## UHierarchicalInstancedStaticMeshComponent::PostBuildStats

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2608 · function

```
void UHierarchicalInstancedStaticMeshComponent::PostBuildStats()
```

AST с фрагментами · строки 2608–2621

```
2610 Ветка препроцессора — #if 0
2611   Объявляет — const TArray<FClusterNode>& ClusterTree = *ClusterTreePtr;
2612   Объявляет — FString MeshName = GetStaticMesh() ? GetStaticMesh()->GetPathName() : FString("null");
2613   Вызывает check(PerInstanceRenderData.IsValid())
2616   Объявляет — int32 NumInst = PerInstanceSMData.Num() == 0 ? PerInstanceRenderData->InstanceBuffer.GetNumInstances() : PerInstanceSMData.Num();
2617   Объявляет — bool bIsGrass = GetViewRelevanceType() == EHISMViewRelevanceType::Grass;
2619   Операция — UE_LOGF(LogStaticMesh, Display, "Built a foliage hierarchy with %d instances, %d nodes, %f instances / leaf (desired %d) and %d verts in LOD0. Grass? %d    %ls", NumInst, ClusterTree.Num(), ActualInstancesPerLeaf(), DesiredInstancesPerLeaf(), GetVertsForLOD(0), bIsGrass), *MeshName
```

<a id="sym-1328958"></a>

## UHierarchicalInstancedStaticMeshComponent::BuildComponentInstanceData

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2624 · function

```
void UHierarchicalInstancedStaticMeshComponent::BuildComponentInstanceData(ERHIFeatureLevel::Type FeatureLevel,FInstanceUpdateComponentDesc & OutData)
```

AST · строки 2624–2627

```
2626 Возвращает BuildComponentInstanceData(GetFeatureLevelShaderPlatform_Checked(FeatureLevel), OutData)
```

<a id="sym-1328959"></a>

## UHierarchicalInstancedStaticMeshComponent::BuildComponentInstanceData

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2629 · function

```
void UHierarchicalInstancedStaticMeshComponent::BuildComponentInstanceData(EShaderPlatform InShaderPlatform,FInstanceUpdateComponentDesc & OutData)
```

AST · строки 2629–2650

```
2631 Вызывает LLM_SCOPE(ELLMTag::InstancedMesh)
2632 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UInstancedStaticMeshComponent_BuildRenderData)
2634 Записывает в OutData.PrimitiveLocalToWorld значение GetRenderMatrix()
2635 Записывает в OutData.PrimitiveMaterialDesc значение GetUsedMaterialPropertyDesc(InShaderPlatform)
2636 Записывает в OutData.Flags значение MakeInstanceDataFlags(OutData.PrimitiveMaterialDesc.bAnyMaterialHasPerInstanceRandom, OutData.PrimitiveMaterialDesc.bAnyMaterialHasPerInstanceCustomData)
2637 Записывает в OutData.Flags.bHasPerInstanceDynamicData значение false
2638 Записывает в OutData.StaticMeshBounds значение GetStaticMesh()->GetBounds()
2639 Записывает в OutData.NumProxyInstances значение InstanceCountToRender
2640 Записывает в OutData.NumSourceInstances значение PerInstanceSMData.Num()
2641 Записывает в OutData.NumCustomDataFloats значение NumCustomDataFloats
2643 Записывает в OutData.BuildChangeSet значение [this](FISMInstanceUpdateChangeSet &ChangeSet) { BuildInstanceDataDeltaChangeSetCommon(ChangeSet); ChangeSet.SetInstanceTransforms(MakeStridedView(PerInstanceSMData, &FInstancedStaticMeshInstanceData::Transform), -TranslatedInstanceSpaceOrigin); ChangeSet.SetInstancePrevTransforms(MakeArrayView(PerInstancePrevTransform), -TranslatedInstanceSpaceOrigin); ChangeSet.LegacyInstanceReorderTable = InstanceReorderTable; }
```

<a id="sym-1328960"></a>

## UHierarchicalInstancedStaticMeshComponent::BuildComponentInstanceData::__anon8fd233250302

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2644 · function

```
UHierarchicalInstancedStaticMeshComponent::BuildComponentInstanceData::__anon8fd233250302(FISMInstanceUpdateChangeSet &ChangeSet)
```

Лямбда AST · строки 2644–2649

```
2643 Захват лямбды — [this]
2645 Вызывает BuildInstanceDataDeltaChangeSetCommon(ChangeSet)
2646 Вызывает ChangeSet.SetInstanceTransforms(MakeStridedView(PerInstanceSMData, &FInstancedStaticMeshInstanceData::Transform), -TranslatedInstanceSpaceOrigin)
2647 Вызывает ChangeSet.SetInstancePrevTransforms(MakeArrayView(PerInstancePrevTransform), -TranslatedInstanceSpaceOrigin)
2648 Записывает в ChangeSet.LegacyInstanceReorderTable значение InstanceReorderTable
```

<a id="sym-1328961"></a>

## UHierarchicalInstancedStaticMeshComponent::BuildTree

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2652 · function

```
void UHierarchicalInstancedStaticMeshComponent::BuildTree()
```

AST с фрагментами · строки 2652–2684

```
2654 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UHierarchicalInstancedStaticMeshComponent::BuildTree)
2656 Вызывает check(!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
2657 Вызывает check(PrimitiveInstanceDataManager.GetMode() != FPrimitiveInstanceDataManager::EMode::ExternalLegacyData)
2658 Вызывает checkSlow(IsInGameThread())
2661 Вызывает checkSlow(!GetStaticMesh() || !GetStaticMesh()->HasAnyFlags(RF_NeedPostLoad))
2663 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UHierarchicalInstancedStaticMeshComponent_BuildTree)
2666 Если (PerInstanceSMData.Num() > 0 && GetStaticMesh() && !GetStaticMesh()->IsCompiling() && GetStaticMesh()->HasValidRenderData(false))
2669   Записывает в TranslatedInstanceSpaceOrigin значение CalcTranslatedInstanceSpaceOrigin()
2671   Вызывает InitializeInstancingRandomSeed()
2672   Объявляет — TArray<FMatrix> InstanceTransforms;
2673   Вызывает GetInstanceTransforms(InstanceTransforms, -TranslatedInstanceSpaceOrigin)
2675   Объявляет — FClusterBuilder Builder(InstanceTransforms, PerInstanceSMCustomData, NumCustomDataFloats, GetStaticMesh()->GetBounds().GetBox(), DesiredInstancesPerLeaf(), CurrentDensityScaling, InstancingRandomSeed, PerInstanceSMData.Num() > 0);
2676   Вызывает Builder.BuildTreeAndBuffer()
2678   Вызывает ApplyBuildTree(Builder, /*bWasAsyncBuild*/false)
2680 Иначе
2682   Вызывает ApplyEmpty()
```

<a id="sym-1328962"></a>

## UHierarchicalInstancedStaticMeshComponent::ApplyBuildTreeAsync

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2686 · function

```
void UHierarchicalInstancedStaticMeshComponent::ApplyBuildTreeAsync(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent,TSharedRef<FClusterBuilder,ESPMode::ThreadSafe> Builder,double StartTime)
```

AST · строки 2686–2714

```
2688 Вызывает check(IsInGameThread())
2690 Записывает в bIsAsyncBuilding значение false
2691 Вызывает BuildTreeAsyncTasks.Empty()
2694 Если (!bIsOutOfDate)
2696   Записывает в bConcurrentChanges значение false
2697   Завершает вызов без значения
2701 Если (bConcurrentChanges)
2703   Записывает в bConcurrentChanges значение false
2705   Вызывает UE_LOGF(LogStaticMesh, Verbose, "Discarded foliage hierarchy of %d elements build due to concurrent removal (%.1fs)", Builder->Result->InstanceReorderTable.Num(), (float)(FPlatformTime::Seconds() - StartTime))
2708   Вызывает BuildTreeAsync()
2709   Завершает вызов без значения
2713 Вызывает ApplyBuildTree(Builder.Get(), /*bWasAsyncBuild*/true)
```

<a id="sym-1328963"></a>

## UHierarchicalInstancedStaticMeshComponent::ApplyEmpty

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2716 · function

```
void UHierarchicalInstancedStaticMeshComponent::ApplyEmpty()
```

AST · строки 2716–2730

```
2718 Записывает в bIsOutOfDate значение false
2719 Записывает в ClusterTreePtr значение MakeShareable(new TArray<FClusterNode>)
2720 Записывает в NumBuiltInstances значение 0
2721 Записывает в NumBuiltRenderInstances значение 0
2722 Записывает в InstanceCountToRender значение 0
2723 Вызывает InstanceReorderTable.Empty()
2724 Вызывает SortedInstances.Empty()
2725 Вызывает UnbuiltInstanceBoundsList.Empty()
2726 Вызывает BuiltInstanceBounds.Init()
2727 Записывает в CacheMeshExtendedBounds значение (GetStaticMesh() && (GetStaticMesh()->IsCompiling() || GetStaticMesh()->HasValidRenderData(false))) ? GetStaticMesh()->GetBounds() : FBoxSphereBounds(ForceInitToZero)
2728 Вызывает PrimitiveInstanceDataManager.Invalidate(PerInstanceSMData.Num())
2729 Вызывает FHierarchicalInstancedStaticMeshDelegates::OnTreeBuilt.Broadcast(this, /*bWasAsyncBuild*/false)
```

<a id="sym-1328964"></a>

## UHierarchicalInstancedStaticMeshComponent::ApplyBuildTree

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2732 · function

```
void UHierarchicalInstancedStaticMeshComponent::ApplyBuildTree(FClusterBuilder & Builder,const bool bWasAsyncBuild)
```

AST · строки 2732–2778

```
2734 Записывает в bIsOutOfDate значение false
2736 Вызывает check(Builder.Result->InstanceReorderTable.Num() == PerInstanceSMData.Num())
2738 Записывает в NumBuiltInstances значение Builder.Result->InstanceReorderTable.Num()
2739 Записывает в NumBuiltRenderInstances значение Builder.Result->SortedInstances.Num()
2741 Записывает в ClusterTreePtr значение MakeShareable(new TArray<FClusterNode>(MoveTemp(Builder.Result->Nodes)))
2743 Записывает в InstanceReorderTable значение MoveTemp(Builder.Result->InstanceReorderTable)
2744 Записывает в SortedInstances значение MoveTemp(Builder.Result->SortedInstances)
2745 Записывает в CacheMeshExtendedBounds значение GetStaticMesh()->GetBounds()
2746 Объявляет — TUniquePtr<FStaticMeshInstanceData> BuiltInstanceData = MoveTemp(Builder.BuiltInstanceData);
2748 Записывает в OcclusionLayerNumNodes значение Builder.Result->OutOcclusionLayerNum
2751 Объявляет — const TArray<FClusterNode>& ClusterTree = *ClusterTreePtr;
2752 Записывает в BuiltInstanceBounds значение GetClusterTreeBounds(ClusterTree, TranslatedInstanceSpaceOrigin)
2754 Вызывает UnbuiltInstanceBounds.Init()
2755 Вызывает UnbuiltInstanceBoundsList.Empty()
2757 Вызывает check(BuiltInstanceData.IsValid())
2758 Вызывает check(BuiltInstanceData->GetNumInstances() == NumBuiltRenderInstances)
2760 Записывает в InstanceCountToRender значение NumBuiltInstances
2762 Вызывает check(InstanceReorderTable.Num() == PerInstanceSMData.Num())
2765 Объявляет — TArray<TRefCountPtr<HHitProxy>> HitProxies;
2766 Вызывает CreateHitProxyData(HitProxies)
2767 Вызывает SetPerInstanceLightMapAndEditorData(*BuiltInstanceData, HitProxies)
2772 Вызывает PrimitiveInstanceDataManager.MarkForRebuildFromLegacy(MoveTemp(BuiltInstanceData), InstanceReorderTable, HitProxies)
2774 Вызывает PostBuildStats()
2775 Вызывает MarkRenderStateDirty()
2777 Вызывает FHierarchicalInstancedStaticMeshDelegates::OnTreeBuilt.Broadcast(this, bWasAsyncBuild)
```

<a id="sym-1328965"></a>

## UHierarchicalInstancedStaticMeshComponent::BuildTreeIfOutdated

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2780 · function

```
bool UHierarchicalInstancedStaticMeshComponent::BuildTreeIfOutdated(bool Async,bool ForceUpdate)
```

AST · строки 2780–2836

```
2783 Если (HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject) || (GetStaticMesh() && GetStaticMesh()->IsCompiling()))
2785   Возвращает false
2788 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UHierarchicalInstancedStaticMeshComponent::BuildTreeIfOutdated)
2790 Если (ForceUpdate || bIsOutOfDate || PrimitiveInstanceDataManager.HasAnyInstanceChanges() || InstanceReorderTable.Num() != PerInstanceSMData.Num() || NumBuiltInstances != PerInstanceSMData.Num() || (GetStaticMesh() != nullptr && CacheMeshExtendedBounds != GetStaticMesh()->GetBounds()) || UnbuiltInstanceBoundsList.Num() > 0 || GetLinkerUEVersion() < VER_UE4_REBUILD_HIERARCHICAL_INSTANCE_TREES || GetLinkerCustomVersion(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::HISMCClusterTreeMigration)
2800   Если (!GetStaticMesh())
2802     Вызывает ApplyEmpty()
2804   Иначе
2804     Если (!GetStaticMesh()->HasAnyFlags(RF_NeedLoad))
2807       Записывает в bIsOutOfDate значение true
2809       Вызывает GetStaticMesh()->ConditionalPostLoad()
2812       Объявляет — const bool bForceSync = (NumBuiltInstances == 0 && GetWorld() && !GetWorld()->HasBegunPlay());
2814       Если (Async && !bForceSync)
2816         Если (IsAsyncBuilding())
2819           Записывает в bConcurrentChanges значение true
2821         Иначе
2823           Вызывает BuildTreeAsync()
2826       Иначе
2828         Вызывает BuildTree()
2831       Возвращает true
2835 Возвращает false
```

<a id="sym-1328966"></a>

## UHierarchicalInstancedStaticMeshComponent::CalcTranslatedInstanceSpaceOrigin

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2838 · function

```
FVector UHierarchicalInstancedStaticMeshComponent::CalcTranslatedInstanceSpaceOrigin() const
```

AST · строки 2838–2848

```
2847 Возвращает bUseTranslatedInstanceSpace && PerInstanceSMData.Num() ? PerInstanceSMData[0].Transform.GetOrigin() : FVector::Zero()
```

<a id="sym-1328967"></a>

## UHierarchicalInstancedStaticMeshComponent::GetInstanceTransforms

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2850 · function

```
void UHierarchicalInstancedStaticMeshComponent::GetInstanceTransforms(TArray<FMatrix> & InstanceTransforms,FVector const & Offset) const
```

AST · строки 2850–2862

```
2852 Объявляет — double StartTime = FPlatformTime::Seconds();
2853 Объявляет — int32 Num = PerInstanceSMData.Num();
2855 Вызывает InstanceTransforms.SetNumUninitialized(Num)
2856 Цикл — for (int32 Index = 0; Index < Num; Index++)
2858   Записывает в InstanceTransforms[Index] значение PerInstanceSMData[Index].Transform.ConcatTranslation(Offset)
2861 Вызывает UE_LOGF(LogStaticMesh, Verbose, "Copied %d transforms in %.3fs.", Num, float(FPlatformTime::Seconds() - StartTime))
```

<a id="sym-1328968"></a>

## UHierarchicalInstancedStaticMeshComponent::BuildTreeAsync

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2864 · function

```
void UHierarchicalInstancedStaticMeshComponent::BuildTreeAsync()
```

AST с фрагментами · строки 2864–2928

```
2866 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UHierarchicalInstancedStaticMeshComponent::BuildTreeAsync)
2868 Вызывает check(!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
2869 Вызывает check(PrimitiveInstanceDataManager.GetMode() != FPrimitiveInstanceDataManager::EMode::ExternalLegacyData)
2870 Вызывает check(IsInGameThread())
2873 Вызывает checkSlow(!GetStaticMesh() || !GetStaticMesh()->HasAnyFlags(RF_NeedPostLoad))
2875 Вызывает check(!bIsAsyncBuilding)
2876 Вызывает check(BuildTreeAsyncTasks.Num() == 0)
2880 Если (PerInstanceSMData.Num() > 0 && GetStaticMesh() && !GetStaticMesh()->IsCompiling() && GetStaticMesh()->HasValidRenderData(false))
2882   Объявляет — double StartTime = FPlatformTime::Seconds();
2885   Записывает в TranslatedInstanceSpaceOrigin значение CalcTranslatedInstanceSpaceOrigin()
2887   Вызывает InitializeInstancingRandomSeed()
2888   Объявляет — TArray<FMatrix> InstanceTransforms;
2889   Вызывает GetInstanceTransforms(InstanceTransforms, -TranslatedInstanceSpaceOrigin)
2891   Объявляет — TSharedRef<FClusterBuilder, ESPMode::ThreadSafe> Builder(new FClusterBuilder(InstanceTransforms, PerInstanceSMCustomData, NumCustomDataFloats, GetStaticMesh()->GetBounds().GetBox(), DesiredInstancesPerLeaf(), CurrentDensityScaling, InstancingRandomSeed, PerInstanceSMData.Num() > 0));
2893   Записывает в bIsAsyncBuilding значение true
2895   Объявляет — FGraphEventRef BuildTreeAsyncResult( FDelegateGraphTask::CreateAndDispatchWhenReady(FDelegateGraphTask::FDelegate::CreateRaw(&Builder.Get(), &FClusterBuilder::BuildTreeAndBufferAsync), GET_STATID(STAT_FoliageBuildTime), NULL, ENamedThreads::GameThread, ENamedThreads::AnyBackgroundThreadNormalTask));
2898   Вызывает BuildTreeAsyncTasks.Add(BuildTreeAsyncResult)
2901   Объявляет — FGraphEventRef PostBuildTreeAsyncResult( FFunctionGraphTask::CreateAndDispatchWhenReady( [WeakPtr = TWeakObjectPtr(this), Builder, StartTime]() { ExecuteOnGameThread( TEXT("ApplyBuildTreeAsync_GameThread"), [WeakPtr, Builder, StartTime]() { if (UHierarchicalInstancedStaticMeshComponent* Ptr = WeakPtr.Get()) { FGraphEventRef Dummy; Ptr->ApplyBuildTreeAsync(ENamedThreads::GameThread, Dummy, Builder, StartTime); } } ); }, GET_STATID(STAT_FoliageBuildTime), BuildTreeAsyncResult ) );
2922   Вызывает BuildTreeAsyncTasks.Add(PostBuildTreeAsyncResult)
2924 Иначе
2926   Вызывает ApplyEmpty()
```

<a id="sym-1328969"></a>

## UHierarchicalInstancedStaticMeshComponent::BuildTreeAsync::__anon8fd233250402

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2904 · function

```
UHierarchicalInstancedStaticMeshComponent::BuildTreeAsync::__anon8fd233250402()
```

Лямбда AST · строки 2904–2916

```
2903 Захват лямбды — [WeakPtr = TWeakObjectPtr(this), Builder, StartTime]
2905 Вызывает ExecuteOnGameThread( TEXT("ApplyBuildTreeAsync_GameThread"), [WeakPtr, Builder, StartTime]() { if (UHierarchicalInstancedStaticMeshComponent* Ptr = WeakPtr.Get()) { FGraphEventRef Dummy; Ptr->ApplyBuildTreeAsync(ENamedThreads::GameThread, Dummy, Builder, StartTime); } } )
```

<a id="sym-1328970"></a>

## UHierarchicalInstancedStaticMeshComponent::BuildTreeAsync::__anon8fd233250402::__anon8fd233250502

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2908 · function

```
UHierarchicalInstancedStaticMeshComponent::BuildTreeAsync::__anon8fd233250402::__anon8fd233250502()
```

Лямбда AST · строки 2908–2914

```
2907 Захват лямбды — [WeakPtr, Builder, StartTime]
2909 Если (UHierarchicalInstancedStaticMeshComponent* Ptr = WeakPtr.Get())
2911   Объявляет — FGraphEventRef Dummy;
2912   Вызывает Ptr->ApplyBuildTreeAsync(ENamedThreads::GameThread, Dummy, Builder, StartTime)
```

<a id="sym-1328971"></a>

## UHierarchicalInstancedStaticMeshComponent::PropagateLightingScenarioChange

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2930 · function

```
void UHierarchicalInstancedStaticMeshComponent::PropagateLightingScenarioChange()
```

AST · строки 2930–2940

```
2932 Вызывает UInstancedStaticMeshComponent::PropagateLightingScenarioChange()
2934 Если (!GIsEditor)
2937   Вызывает MarkRenderStateDirty()
2938   Вызывает BuildTreeIfOutdated(/*Async*/true, /*ForceUpdate*/true)
```

<a id="sym-1328972"></a>

## UHierarchicalInstancedStaticMeshComponent::SetPerInstanceLightMapAndEditorData

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2942 · function

```
void UHierarchicalInstancedStaticMeshComponent::SetPerInstanceLightMapAndEditorData(FStaticMeshInstanceData & PerInstanceData,const TArray<TRefCountPtr<HHitProxy>> & HitProxies)
```

AST · строки 2942–2991

```
2944 Объявляет — int32 NumInstances = PerInstanceData.GetNumInstances();
2946 Объявляет — const FMeshMapBuildData* MeshMapBuildData = nullptr;
2948 Ветка препроцессора — #if WITH_EDITOR
2949   Записывает в MeshMapBuildData значение FStaticLightingSystemInterface::GetPrimitiveMeshMapBuildData(this, 0)
2952 Если (MeshMapBuildData == nullptr && LODData.Num() > 0)
2954   Записывает в MeshMapBuildData значение GetMeshMapBuildData(LODData[0], false)
2957 Если (MeshMapBuildData != nullptr || GIsEditor)
2959   Цикл — for (int32 RenderIndex = 0; RenderIndex < NumInstances; ++RenderIndex)
2961     Объявляет — int32 Index = SortedInstances[RenderIndex];
2963     Объявляет — FVector2D LightmapUVBias = FVector2D(-1.0f, -1.0f);
2964     Объявляет — FVector2D ShadowmapUVBias = FVector2D(-1.0f, -1.0f);
2966     Если (MeshMapBuildData != nullptr && MeshMapBuildData->PerInstanceLightmapData.IsValidIndex(Index))
2968       Записывает в LightmapUVBias значение FVector2D(MeshMapBuildData->PerInstanceLightmapData[Index].LightmapUVBias)
2969       Записывает в ShadowmapUVBias значение FVector2D(MeshMapBuildData->PerInstanceLightmapData[Index].ShadowmapUVBias)
2971       Вызывает PerInstanceData.SetInstanceLightMapData(RenderIndex, LightmapUVBias, ShadowmapUVBias)
2974     Ветка препроцессора — #if WITH_EDITOR
2975       Если (GIsEditor)
2978         Объявляет — FColor HitProxyColor(ForceInit);
2979         Объявляет — bool bSelected = !SelectedInstances.IsValidIndex(Index) || SelectedInstances[Index];
2981         Если (HitProxies.IsValidIndex(Index))
2983           Записывает в HitProxyColor значение HitProxies[Index]->Id.GetColor()
2986         Вызывает PerInstanceData.SetInstanceEditorData(RenderIndex, HitProxyColor, bSelected)
```

<a id="sym-1328973"></a>

## UHierarchicalInstancedStaticMeshComponent::CreateStaticMeshSceneProxy

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 2993 · function

```
FPrimitiveSceneProxy * UHierarchicalInstancedStaticMeshComponent::CreateStaticMeshSceneProxy(Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

AST · строки 2993–3005

```
2995 Вызывает LLM_SCOPE(ELLMTag::InstancedMesh)
2997 Вызывает GetOrCreateInstanceDataSceneProxy()
2999 Если (bCreateNanite)
3001   Возвращает ::new Nanite::FSceneProxy(NaniteMaterials, this)
3004 Возвращает ::new FHierarchicalStaticMeshSceneProxy(this, GetWorld()->GetFeatureLevel())
```

<a id="sym-1328974"></a>

## UHierarchicalInstancedStaticMeshComponent::CreateSceneProxy

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 3007 · function

```
FPrimitiveSceneProxy * UHierarchicalInstancedStaticMeshComponent::CreateSceneProxy()
```

AST с фрагментами · строки 3007–3064

```
3009 Объявляет — static const auto NaniteProxyRenderModeVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Nanite.ProxyRenderMode"));
3010 Объявляет — const int32 NaniteProxyRenderMode = (NaniteProxyRenderModeVar != nullptr) ? (NaniteProxyRenderModeVar->GetInt() != 0) : 0;
3012 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_HierarchicalInstancedStaticMeshComponent_CreateSceneProxy)
3013 Вызывает SCOPE_CYCLE_COUNTER(STAT_FoliageCreateProxy)
3015 Вызывает PrimitiveInstanceDataManager.ResetComponentDirtyTracking()
3017 Если (ProxySize)
3019   Вызывает DEC_DWORD_STAT_BY(STAT_FoliageInstanceBuffers, ProxySize)
3021 Записывает в ProxySize значение 0
3023 Если (CheckPSOPrecachingAndBoostPriority() && GetPSOPrecacheProxyCreationStrategy() == EPSOPrecacheProxyCreationStrategy::DelayUntilPSOPrecached)
3025   Вызывает UE_LOGF(LogStaticMesh, Verbose, "Skipping CreateSceneProxy for UHierarchicalInstancedStaticMeshComponent %ls (UHierarchicalInstancedStaticMeshComponent PSOs are still compiling)", *GetFullName())
3026   Возвращает nullptr
3030 Фрагмент с неоднозначным синтаксисом — const bool bAreMeshAndInstancesValid =
3031 Ветка препроцессора — #if WITH_EDITOR
3032   Операция — bIsInstanceDataApplyCompleted && #endif // Make sure we have instances, or an update with instances on the way, or already built instances (for the external data (landscape grass) mode). (GetNumInstances() > 0 || PrimitiveInstanceDataManager.GetMaxInstanceIndex() > 0 || NumBuiltRenderInstances > 0) && // Make sure we have an actual static mesh. GetStaticMesh() && !GetStaticMesh()->IsCompiling() && GetStaticMesh()->HasValidRenderData(false)
3041   Если (!bAreMeshAndInstancesValid)
3043     Возвращает nullptr
3046   Вызывает check(InstancingRandomSeed != 0)
3050   Объявляет — FPrimitiveSceneProxy* PrimitiveSceneProxy = UStaticMeshComponent::CreateSceneProxy();
3052   Если (PrimitiveSceneProxy != nullptr)
3054     Объявляет — FInstanceUpdateComponentDesc ComponentData;
3055     Вызывает BuildComponentInstanceData(PrimitiveSceneProxy->GetScene().GetShaderPlatform(), ComponentData)
3056     Вызывает PrimitiveInstanceDataManager.FlushChanges(MoveTemp(ComponentData), true)
3060   Записывает в ProxySize значение GetNumRenderInstances() * sizeof(FVector4f) * (5 + FMath::DivideAndRoundUp(NumCustomDataFloats, 4))
3061   Вызывает INC_DWORD_STAT_BY(STAT_FoliageInstanceBuffers, ProxySize)
3063   Возвращает PrimitiveSceneProxy
```

<a id="sym-1328975"></a>

## UHierarchicalInstancedStaticMeshComponent::UpdateDensityScaling

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 3066 · function

```
void UHierarchicalInstancedStaticMeshComponent::UpdateDensityScaling()
```

AST · строки 3066–3078

```
3068 Объявляет — float OldDensityScaling = CurrentDensityScaling;
3070 Ветка препроцессора — #if WITH_EDITOR
3071   Записывает в CurrentDensityScaling значение bCanEnableDensityScaling && bEnableDensityScaling ? CVarFoliageDensityScale.GetValueOnGameThread() : 1.0f
3072   Ветка препроцессора — #else
3073     Записывает в CurrentDensityScaling значение bEnableDensityScaling ? CVarFoliageDensityScale.GetValueOnGameThread() : 1.0f
3076 Записывает в CurrentDensityScaling значение FMath::Clamp(CurrentDensityScaling, 0.0f, 1.0f)
3077 Вызывает BuildTreeIfOutdated(/*Async*/true, /*ForceUpdate*/OldDensityScaling != CurrentDensityScaling)
```

<a id="sym-1328976"></a>

## UHierarchicalInstancedStaticMeshComponent::OnPostLoadPerInstanceData

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 3080 · function

```
void UHierarchicalInstancedStaticMeshComponent::OnPostLoadPerInstanceData()
```

AST · строки 3080–3147

```
3082 Вызывает SCOPE_CYCLE_COUNTER(STAT_FoliagePostLoad)
3083 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UHierarchicalInstancedStaticMeshComponent::OnPostLoadPerInstanceData)
3086 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject) && !IsCompiling())
3088   Объявляет — bool bForceTreeBuild = false;
3090   Если (bEnableDensityScaling && GetWorld() && GetWorld()->IsGameWorld())
3092     Записывает в CurrentDensityScaling значение FMath::Clamp(CVarFoliageDensityScale.GetValueOnGameThread(), 0.0f, 1.0f)
3093     Записывает в bForceTreeBuild значение CurrentDensityScaling < 1.0f
3096   Если (CurrentDensityScaling == 0.f)
3099     Вызывает ClearInstances()
3101   Иначе
3103     Объявляет — bool bAsyncTreeBuild = true;
3105     Ветка препроцессора — #if WITH_EDITOR
3107       Объявляет — bool bHasInvalidIndices = Algo::AnyOf(InstanceReorderTable, [this](int32 ReorderIndex) { return !PerInstanceSMData.IsValidIndex(ReorderIndex); });
3108       Если (bHasInvalidIndices)
3110         Записывает в bAsyncTreeBuild значение false
3111         Записывает в bForceTreeBuild значение true
3116     Если (!bForceTreeBuild && PerInstanceSMData.Num() > 0 && PerInstanceSMData.Num() != InstanceReorderTable.Num())
3118       Записывает в bForceTreeBuild значение true
3122     Если (!bForceTreeBuild)
3124       Если (AActor* Owner = GetOwner())
3126         Если (ULevel* OwnerLevel = Owner->GetLevel())
3128           Объявляет — UWorld* OwnerWorld = OwnerLevel ? OwnerLevel->OwningWorld.Get() : nullptr;
3129           Если (OwnerWorld && OwnerWorld->GetActiveLightingScenario() != nullptr && OwnerWorld->GetActiveLightingScenario() != OwnerLevel)
3131             Записывает в bForceTreeBuild значение true
3137     Если (!bForceTreeBuild)
3139       Записывает в NumBuiltRenderInstances значение NumBuiltInstances
3140       Записывает в InstanceCountToRender значение NumBuiltInstances
3144     Вызывает BuildTreeIfOutdated(bAsyncTreeBuild, bForceTreeBuild)
```

<a id="sym-1328977"></a>

## UHierarchicalInstancedStaticMeshComponent::OnPostLoadPerInstanceData::__anon8fd233250602

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 3107 · function

```
UHierarchicalInstancedStaticMeshComponent::OnPostLoadPerInstanceData::__anon8fd233250602(int32 ReorderIndex)
```

Лямбда AST · строки 3107–3107

```
3107 Захват лямбды — [this]
3107 Возвращает !PerInstanceSMData.IsValidIndex(ReorderIndex)
```

<a id="sym-1328978"></a>

## GatherInstanceTransformsInArea

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 3149 · function

```
void GatherInstanceTransformsInArea(const UHierarchicalInstancedStaticMeshComponent & Component,const FBox & AreaBox,int32 Child,TArray<FTransform> & InstanceData)
```

AST · строки 3149–3200

```
3151 Объявляет — const TArray<FClusterNode>& ClusterTree = *Component.ClusterTreePtr;
3152 Если (ClusterTree.Num())
3154   Объявляет — const FClusterNode& ChildNode = ClusterTree[Child];
3156   Объявляет — const FTransform ToWorldTransform = FTransform(Component.TranslatedInstanceSpaceOrigin) * Component.GetComponentTransform();
3157   Объявляет — const FBox WorldNodeBox = FBox(ChildNode.BoundMin, ChildNode.BoundMax).TransformBy(ToWorldTransform);
3159   Ветка препроцессора — #if 0
3161     Вызывает UE_VLOG_BOX(&Component, LogStaticMesh, VeryVerbose, FBox(ChildNode.BoundMin, ChildNode.BoundMax), FColor::Red, TEXT("LocalNodeBox"))
3162     Вызывает UE_VLOG_BOX(&Component, LogStaticMesh, VeryVerbose, WorldNodeBox, FColor::Green, TEXT("WorldNodeBox"))
3163     Вызывает UE_VLOG_BOX(&Component, LogStaticMesh, VeryVerbose, AreaBox, FColor::Blue, TEXT("AreaBox"))
3166   Если (AreaBox.Intersect(WorldNodeBox))
3168     Если (ChildNode.FirstChild < 0 || AreaBox.IsInside(WorldNodeBox))
3171       Объявляет — const bool bUseRemaping = Component.SortedInstances.Num() > 0;
3175       Цикл — for (int32 i = ChildNode.FirstInstance; i <= ChildNode.LastInstance; ++i)
3177         Объявляет — int32 SortedIdx = bUseRemaping ? Component.SortedInstances[i] : i;
3179         Объявляет — FTransform InstanceToComponent;
3180         Если (Component.PerInstanceSMData.IsValidIndex(SortedIdx))
3182           Записывает в InstanceToComponent значение FTransform(Component.PerInstanceSMData[SortedIdx].Transform)
3185         Если (!InstanceToComponent.GetScale3D().IsZero())
3187           Вызывает InstanceData.Add(InstanceToComponent*Component.GetComponentTransform())
3191     Иначе
3193       Цикл — for (int32 i = ChildNode.FirstChild; i <= ChildNode.LastChild; ++i)
3195         Вызывает GatherInstanceTransformsInArea(Component, AreaBox, i, InstanceData)
```

<a id="sym-1328979"></a>

## UHierarchicalInstancedStaticMeshComponent::GetOverlappingSphereCount

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 3202 · function

```
int32 UHierarchicalInstancedStaticMeshComponent::GetOverlappingSphereCount(const FSphere & Sphere) const
```

AST · строки 3202–3222

```
3204 Объявляет — int32 Count = 0;
3205 Объявляет — TArray<FTransform> Transforms;
3206 Объявляет — const FBox AABB(Sphere.Center - FVector(Sphere.W), Sphere.Center + FVector(Sphere.W));
3207 Вызывает GatherInstanceTransformsInArea(*this, AABB, 0, Transforms)
3208 Объявляет — const FBoxSphereBounds MeshBounds = GetStaticMesh()->GetBounds();
3210 Перебор — for (const FTransform& TM : Transforms)
3212   Объявляет — const FVector Center = TM.GetLocation();
3213   Объявляет — const FSphere InstanceSphere(Center, MeshBounds.SphereRadius * TM.GetScale3D().GetMax());
3215   Если (Sphere.Intersects(InstanceSphere))
3217     Операция — ++Count
3221 Возвращает Count
```

<a id="sym-1328980"></a>

## UHierarchicalInstancedStaticMeshComponent::GetOverlappingBoxCount

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 3224 · function

```
int32 UHierarchicalInstancedStaticMeshComponent::GetOverlappingBoxCount(const FBox & Box) const
```

AST · строки 3224–3241

```
3226 Объявляет — TArray<FTransform> Transforms;
3227 Вызывает GatherInstanceTransformsInArea(*this, Box, 0, Transforms)
3229 Объявляет — int32 Count = 0;
3230 Объявляет — const FBoxSphereBounds MeshBounds = GetStaticMesh()->GetBounds();
3231 Перебор — for(FTransform& T : Transforms)
3233   Объявляет — const FBox OtherBox(MeshBounds.TransformBy(T).GetBox());
3234   Если (Box.Intersect(OtherBox))
3236     Операция — Count++
3240 Возвращает Count
```

<a id="sym-1328981"></a>

## UHierarchicalInstancedStaticMeshComponent::GetOverlappingBoxTransforms

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 3243 · function

```
void UHierarchicalInstancedStaticMeshComponent::GetOverlappingBoxTransforms(const FBox & Box,TArray<FTransform> & OutTransforms) const
```

AST · строки 3243–3255

```
3245 Вызывает OutTransforms.Reset()
3247 Вызывает GatherInstanceTransformsInArea(*this, Box, 0, OutTransforms)
3249 Объявляет — const FBoxSphereBounds MeshBounds = GetStaticMesh()->GetBounds();
3250 Вызывает OutTransforms.RemoveAllSwap([&MeshBounds, &Box](const FTransform& Transform) -> bool { const FBox OtherBox(MeshBounds.TransformBy(Transform).GetBox()); return !Box.Intersect(OtherBox); })
```

<a id="sym-1328982"></a>

## UHierarchicalInstancedStaticMeshComponent::GetOverlappingBoxTransforms::__anon8fd233250702

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 3251 · function

```
bool UHierarchicalInstancedStaticMeshComponent::GetOverlappingBoxTransforms::__anon8fd233250702(const FTransform& Transform)
```

Лямбда AST · строки 3251–3254

```
3250 Захват лямбды — [&MeshBounds, &Box]
3252 Объявляет — const FBox OtherBox(MeshBounds.TransformBy(Transform).GetBox());
3253 Возвращает !Box.Intersect(OtherBox)
```

<a id="sym-1328983"></a>

## UHierarchicalInstancedStaticMeshComponent::GetTree

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 3257 · function

```
void UHierarchicalInstancedStaticMeshComponent::GetTree(TArray<FClusterNode> & OutClusterTree) const
```

AST · строки 3257–3260

```
3259 Записывает в OutClusterTree значение *ClusterTreePtr
```

<a id="sym-1328984"></a>

## UHierarchicalInstancedStaticMeshComponent::GetAverageScale

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 3262 · function

```
FVector UHierarchicalInstancedStaticMeshComponent::GetAverageScale() const
```

AST · строки 3262–3273

```
3264 Объявляет — const TArray<FClusterNode>& ClusterTree = *ClusterTreePtr;
3265 Если (ClusterTree.Num())
3267   Возвращает FVector(ClusterTree[0].MinInstanceScale + (ClusterTree[0].MaxInstanceScale - ClusterTree[0].MinInstanceScale) / 2.0f)
3269 Иначе
3271   Возвращает FVector::Zero()
```

<a id="sym-1328985"></a>

## GatherInstancesOverlappingArea

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 3277 · function

```
void GatherInstancesOverlappingArea(const UHierarchicalInstancedStaticMeshComponent & Component,const FBox & AreaBox,int32 Child,TFunctionRef<bool (const FMatrix &)> Filter,TArray<int32> & OutInstanceIndices)
```

AST · строки 3277–3315

```
3279 Объявляет — const TArray<FClusterNode>& ClusterTree = *Component.ClusterTreePtr;
3280 Объявляет — const FClusterNode& ChildNode = ClusterTree[Child];
3282 Объявляет — const FTransform ToWorldTransform = FTransform(Component.TranslatedInstanceSpaceOrigin) * Component.GetComponentTransform();
3283 Объявляет — const FBox WorldNodeBox = FBox(ChildNode.BoundMin, ChildNode.BoundMax).TransformBy(ToWorldTransform);
3285 Если (AreaBox.Intersect(WorldNodeBox))
3287   Если (ChildNode.FirstChild < 0 || AreaBox.IsInside(WorldNodeBox))
3290     Объявляет — const bool bUseRemaping = Component.SortedInstances.Num() > 0;
3294     Цикл — for (int32 i = ChildNode.FirstInstance; i <= ChildNode.LastInstance; ++i)
3296       Объявляет — int32 SortedIdx = bUseRemaping ? Component.SortedInstances[i] : i;
3297       Если (Component.PerInstanceSMData.IsValidIndex(SortedIdx))
3299         Объявляет — const FMatrix& Matrix = Component.PerInstanceSMData[SortedIdx].Transform;
3300         Если (Filter(Matrix))
3302           Вызывает OutInstanceIndices.Add(SortedIdx)
3307   Иначе
3309     Цикл — for (int32 i = ChildNode.FirstChild; i <= ChildNode.LastChild; ++i)
3311       Вызывает GatherInstancesOverlappingArea(Component, AreaBox, i, Filter, OutInstanceIndices)
```

<a id="sym-1328986"></a>

## UHierarchicalInstancedStaticMeshComponent::GetInstancesOverlappingSphere

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 3317 · function

```
TArray<int32> UHierarchicalInstancedStaticMeshComponent::GetInstancesOverlappingSphere(const FVector & Center,float Radius,bool bSphereInWorldSpace) const
```

AST · строки 3317–3351

```
3319 Если (ClusterTreePtr.IsValid() && ClusterTreePtr->Num())
3321   Объявляет — TArray<int32> Result;
3322   Объявляет — FSphere Sphere(Center, Radius);
3324   Объявляет — FBox WorldSpaceAABB(Sphere.Center - FVector(Sphere.W), Sphere.Center + FVector(Sphere.W));
3325   Если (bSphereInWorldSpace)
3327     Записывает в Sphere значение Sphere.TransformBy(GetComponentTransform().Inverse())
3329   Иначе
3331     Записывает в WorldSpaceAABB значение WorldSpaceAABB.TransformBy(GetComponentTransform())
3334   Если (GetStaticMesh() != nullptr)
3336     Объявляет — const float StaticMeshBoundsRadius = GetStaticMesh()->GetBounds().SphereRadius;
3337     Вызывает GatherInstancesOverlappingArea(*this, WorldSpaceAABB, 0, [Sphere, StaticMeshBoundsRadius](const FMatrix& InstanceTransform)->bool { FSphere InstanceSphere(InstanceTransform.GetOrigin(), StaticMeshBoundsRadius * InstanceTransform.GetScaleVector().GetMax()); return Sphere.Intersects(InstanceSphere); }, Result)
3345   Возвращает Result
3347 Иначе
3349   Возвращает Super::GetInstancesOverlappingSphere(Center, Radius, bSphereInWorldSpace)
```

<a id="sym-1328987"></a>

## UHierarchicalInstancedStaticMeshComponent::GetInstancesOverlappingSphere::__anon8fd233250802

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 3339 · function

```
bool UHierarchicalInstancedStaticMeshComponent::GetInstancesOverlappingSphere::__anon8fd233250802(const FMatrix& InstanceTransform)
```

Лямбда AST · строки 3339–3342

```
3338 Захват лямбды — [Sphere, StaticMeshBoundsRadius]
3340 Объявляет — FSphere InstanceSphere(InstanceTransform.GetOrigin(), StaticMeshBoundsRadius * InstanceTransform.GetScaleVector().GetMax());
3341 Возвращает Sphere.Intersects(InstanceSphere)
```

<a id="sym-1328988"></a>

## UHierarchicalInstancedStaticMeshComponent::GetInstancesOverlappingBox

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 3353 · function

```
TArray<int32> UHierarchicalInstancedStaticMeshComponent::GetInstancesOverlappingBox(const FBox & InBox,bool bBoxInWorldSpace) const
```

AST · строки 3353–3389

```
3355 Если (ClusterTreePtr.IsValid() && ClusterTreePtr->Num())
3357   Объявляет — TArray<int32> Result;
3359   Объявляет — FBox WorldSpaceBox(InBox);
3360   Объявляет — FBox LocalSpaceSpaceBox(InBox);
3361   Если (bBoxInWorldSpace)
3363     Записывает в LocalSpaceSpaceBox значение LocalSpaceSpaceBox.TransformBy(GetComponentTransform().Inverse())
3365   Иначе
3367     Записывает в WorldSpaceBox значение WorldSpaceBox.TransformBy(GetComponentTransform())
3371   Если (GetStaticMesh() != nullptr)
3373     Объявляет — const FBox StaticMeshBox = GetStaticMesh()->GetBounds().GetBox();
3374     Вызывает GatherInstancesOverlappingArea(*this, WorldSpaceBox, 0, [LocalSpaceSpaceBox, StaticMeshBox](const FMatrix& InstanceTransform)->bool { FBox InstanceBox = StaticMeshBox.TransformBy(InstanceTransform); return LocalSpaceSpaceBox.Intersect(InstanceBox); }, Result)
3383   Возвращает Result
3385 Иначе
3387   Возвращает Super::GetInstancesOverlappingBox(InBox, bBoxInWorldSpace)
```

<a id="sym-1328989"></a>

## UHierarchicalInstancedStaticMeshComponent::GetInstancesOverlappingBox::__anon8fd233250902

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 3376 · function

```
bool UHierarchicalInstancedStaticMeshComponent::GetInstancesOverlappingBox::__anon8fd233250902(const FMatrix& InstanceTransform)
```

Лямбда AST · строки 3376–3379

```
3375 Захват лямбды — [LocalSpaceSpaceBox, StaticMeshBox]
3377 Объявляет — FBox InstanceBox = StaticMeshBox.TransformBy(InstanceTransform);
3378 Возвращает LocalSpaceSpaceBox.Intersect(InstanceBox)
```

<a id="sym-1328990"></a>

## RebuildFoliageTrees

Source/Runtime/Engine/Private/HierarchicalInstancedStaticMesh.cpp, строка 3391 · function

```
void RebuildFoliageTrees(const TArray<FString> & Args)
```

AST · строки 3391–3405

```
3393 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
3394   Вызывает UE_LOGF(LogConsoleResponse, Display, "Rebuild Foliage Trees")
3396 Цикл — for (TObjectIterator<UHierarchicalInstancedStaticMeshComponent> It; It; ++It)
3398   Объявляет — UHierarchicalInstancedStaticMeshComponent* Comp = *It;
3399   Если (IsValid(Comp) && !Comp->IsTemplate())
3401     Вызывает Comp->BuildTreeIfOutdated(/*Async*/false, /*ForceUpdate*/true)
3402     Вызывает Comp->MarkRenderStateDirty()
```

<a id="sym-1328991"></a>

## RunHighResScreenshotAdditionalCommands

Source/Runtime/Engine/Private/HighResScreenshot.cpp, строка 24 · function

```
void RunHighResScreenshotAdditionalCommands()
```

AST · строки 24–32

```
26 Объявляет — FString Cmds = CVarHighResScreenshotCmd.GetValueOnGameThread();
28 Если (!Cmds.IsEmpty())
30   Вызывает GEngine->Exec(GWorld, *Cmds)
```

<a id="sym-1328992"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/HighResScreenshot.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY(LogHighResScreenshot)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1328993"></a>

## GetHighResScreenshotConfig

Source/Runtime/Engine/Private/HighResScreenshot.cpp, строка 36 · function

```
FHighResScreenshotConfig & GetHighResScreenshotConfig()
```

Границы Ctags · строки 36–40

```
38 Объявляет — static FHighResScreenshotConfig Instance;
39 Возвращает Instance
```

<a id="sym-1328994"></a>

## FHighResScreenshotConfig::FHighResScreenshotConfig

Source/Runtime/Engine/Private/HighResScreenshot.cpp, строка 45 · function

```
FHighResScreenshotConfig::FHighResScreenshotConfig()
```

AST · строки 45–55

```
46 Инициализирует — : ResolutionMultiplier(FHighResScreenshotConfig::MinResolutionMultipler) , ResolutionMultiplierScale(0.0f) , bMaskEnabled(false) , bDateTimeBasedNaming(false) , bDumpBufferVisualizationTargets(false)
52 Вызывает ChangeViewport(TWeakPtr<FSceneViewport>())
53 Вызывает SetHDRCapture(false)
54 Вызывает SetForce128BitRendering(false)
```

<a id="sym-1328995"></a>

## FHighResScreenshotConfig::Init

Source/Runtime/Engine/Private/HighResScreenshot.cpp, строка 57 · function

```
void FHighResScreenshotConfig::Init()
```

AST · строки 57–79

```
59 Записывает в ImageWriteQueue значение &FModuleManager::LoadModuleChecked<IImageWriteQueueModule>("ImageWriteQueue").GetWriteQueue()
61 Ветка препроцессора — #if WITH_EDITOR
62   Записывает в HighResScreenshotMaterial значение LoadObject<UMaterial>(NULL, TEXT("/Engine/EngineMaterials/HighResScreenshot.HighResScreenshot"))
63   Записывает в HighResScreenshotMaskMaterial значение LoadObject<UMaterial>(NULL, TEXT("/Engine/EngineMaterials/HighResScreenshotMask.HighResScreenshotMask"))
64   Записывает в HighResScreenshotCaptureRegionMaterial значение LoadObject<UMaterial>(NULL, TEXT("/Engine/EngineMaterials/HighResScreenshotCaptureRegion.HighResScreenshotCaptureRegion"))
66   Если (HighResScreenshotMaterial)
68     Вызывает HighResScreenshotMaterial->AddToRoot()
70   Если (HighResScreenshotMaskMaterial)
72     Вызывает HighResScreenshotMaskMaterial->AddToRoot()
74   Если (HighResScreenshotCaptureRegionMaterial)
76     Вызывает HighResScreenshotCaptureRegionMaterial->AddToRoot()
```

<a id="sym-1328996"></a>

## FHighResScreenshotConfig::PopulateImageTaskParams

Source/Runtime/Engine/Private/HighResScreenshot.cpp, строка 81 · function

```
void FHighResScreenshotConfig::PopulateImageTaskParams(FImageWriteTask & InOutTask)
```

AST · строки 81–96

```
83 Объявляет — static const TConsoleVariableData<int32>* CVarDumpFramesAsHDR = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.BufferVisualizationDumpFramesAsHDR"));
85 Объявляет — const bool bCaptureHDREnabledInUI = bCaptureHDR && bDumpBufferVisualizationTargets;
87 Объявляет — const bool bLocalCaptureHDR = bCaptureHDREnabledInUI || CVarDumpFramesAsHDR->GetValueOnAnyThread();
89 Записывает в InOutTask.Format значение bLocalCaptureHDR ? EImageFormat::EXR : EImageFormat::PNG
91 Записывает в InOutTask.CompressionQuality значение (int32)EImageCompressionQuality::Default
92 Если (bLocalCaptureHDR && CVarSaveEXRCompressionQuality.GetValueOnAnyThread() == 0)
94   Записывает в InOutTask.CompressionQuality значение (int32)EImageCompressionQuality::Uncompressed
```

<a id="sym-1328997"></a>

## FHighResScreenshotConfig::ChangeViewport

Source/Runtime/Engine/Private/HighResScreenshot.cpp, строка 98 · function

```
void FHighResScreenshotConfig::ChangeViewport(TWeakPtr<FSceneViewport> InViewport)
```

AST · строки 98–114

```
100 Если (FSceneViewport* Viewport = TargetViewport.Pin().Get())
103   Вызывает Viewport->Invalidate()
106 Записывает в UnscaledCaptureRegion значение FIntRect(0, 0, 0, 0)
107 Записывает в CaptureRegion значение UnscaledCaptureRegion
108 Записывает в bMaskEnabled значение false
109 Записывает в bDateTimeBasedNaming значение false
110 Записывает в bDumpBufferVisualizationTargets значение false
111 Записывает в ResolutionMultiplier значение FHighResScreenshotConfig::MinResolutionMultipler
112 Записывает в ResolutionMultiplierScale значение 0.0f
113 Записывает в TargetViewport значение InViewport
```

<a id="sym-1328998"></a>

## FHighResScreenshotConfig::ParseConsoleCommand

Source/Runtime/Engine/Private/HighResScreenshot.cpp, строка 116 · function

```
bool FHighResScreenshotConfig::ParseConsoleCommand(const FString & InCmd,FOutputDevice & Ar)
```

AST · строки 116–143

```
118 Записывает в GScreenshotResolutionX значение 0
119 Записывает в GScreenshotResolutionY значение 0
120 Записывает в ResolutionMultiplier значение FHighResScreenshotConfig::MinResolutionMultipler
121 Записывает в ResolutionMultiplierScale значение 0.0f
123 Если ( GetHighResScreenShotInput(*InCmd, Ar, GScreenshotResolutionX, GScreenshotResolutionY, ResolutionMultiplier, CaptureRegion, bMaskEnabled, bDumpBufferVisualizationTargets, bCaptureHDR, FilenameOverride, bDateTimeBasedNaming) )
125   Обновляет GScreenshotResolutionX операцией *= с ResolutionMultiplier
126   Обновляет GScreenshotResolutionY операцией *= с ResolutionMultiplier
128   Объявляет — uint32 MaxTextureDimension = GetMax2DTextureDimension();
131   Если ( GScreenshotResolutionX > MaxTextureDimension || GScreenshotResolutionY > MaxTextureDimension )
133     Вызывает Ar.Logf(TEXT("Error: Screenshot size exceeds the maximum allowed texture size (%d x %d)"), GetMax2DTextureDimension(), GetMax2DTextureDimension())
134     Возвращает false
137   Записывает в GIsHighResScreenshot значение true
138   Вызывает RunHighResScreenshotAdditionalCommands()
139   Возвращает true
142 Возвращает false
```

<a id="sym-1328999"></a>

## MergeMaskIntoAlphaInternal

Source/Runtime/Engine/Private/HighResScreenshot.cpp, строка 146 · function

```
bool MergeMaskIntoAlphaInternal(TArray<FColorType> & InBitmap,const FIntRect & ViewRect,bool bMaskEnabled,TChannelType AlphaMultipler)
```

AST · строки 146–195

```
148 Объявляет — bool bWritten = false;
150 Объявляет — TArray<FColor>* MaskArray = FScreenshotRequest::GetHighresScreenshotMaskColorArray();
151 Объявляет — const FIntPoint& MaskExtents = FScreenshotRequest::GetHighresScreenshotMaskExtents();
153 Объявляет — bool bMaskMatches = !bMaskEnabled || (InBitmap.Num() == MaskArray->Num()) || (InBitmap.Num() == ViewRect.Area() && ViewRect.Max.X <= MaskExtents.X && ViewRect.Max.Y <= MaskExtents.Y);
154 Вызывает ensureMsgf(bMaskMatches, TEXT("Highres screenshot MaskArray doesn't match screenshot size.  Skipping Masking. MaskSize: %i, ScreenshotSize: %i"), MaskArray->Num(), InBitmap.Num())
155 Если (bMaskEnabled && bMaskMatches)
159   Если (InBitmap.Num() == MaskArray->Num())
162     Цикл — for (int32 i = 0; i < InBitmap.Num(); ++i)
164       Записывает в InBitmap[i].A значение TChannelType((*MaskArray)[i].R) * AlphaMultipler
167   Иначе
170     Объявляет — int32 RectOffsetX = ViewRect.Min.X;
171     Объявляет — int32 RectOffsetY = ViewRect.Min.Y;
172     Объявляет — int32 OutputOffset = 0;
173     Объявляет — int32 MaskStride = MaskExtents.X;
175     Цикл — for (int32 j = ViewRect.Min.Y; j < ViewRect.Max.Y; j++)
177       Цикл — for (int32 i = ViewRect.Min.X; i < ViewRect.Max.X; i++, OutputOffset++)
179         Записывает в InBitmap[OutputOffset].A значение TChannelType((*MaskArray)[j * MaskStride + i].R) * AlphaMultipler
183   Записывает в bWritten значение true
185 Иначе
188   Перебор — for (auto& Color : InBitmap)
190     Записывает в Color.A значение TChannelType(255) * AlphaMultipler
194 Возвращает bWritten
```

<a id="sym-1329000"></a>

## FHighResScreenshotConfig::MergeMaskIntoAlpha

Source/Runtime/Engine/Private/HighResScreenshot.cpp, строка 197 · function

```
bool FHighResScreenshotConfig::MergeMaskIntoAlpha(TArray<FColor> & InBitmap,const FIntRect & ViewRect)
```

AST · строки 197–200

```
199 Возвращает MergeMaskIntoAlphaInternal<FColor, uint8>(InBitmap, ViewRect, bMaskEnabled, 1)
```

