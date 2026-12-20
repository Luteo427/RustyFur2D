# Записи 559001–560000

[По модулям](README.md) · [Предыдущий том](symbols-0559.md) · [Следующий том](symbols-0561.md)

<a id="sym-559001"></a>

## GetWorldForOnline

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 225 · function

```
UWorld * GetWorldForOnline(FName InstanceName)
```

AST с фрагментами · строки 225–246

```
227 Объявляет — UWorld* World = NULL;
228 Ветка препроцессора — #if WITH_EDITOR
229   Если (InstanceName != FOnlineSubsystemImpl::DefaultInstanceName && InstanceName != NAME_None)
231     Объявляет — FWorldContext* WorldContext = GEngine->GetWorldContextFromHandle(InstanceName);
232     Если (WorldContext)
234       Вызывает check(WorldContext->WorldType == EWorldType::Game || WorldContext->WorldType == EWorldType::PIE)
235       Записывает в World значение WorldContext->World()
238   Фрагмент с неоднозначным синтаксисом — else
241 Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
242 Записывает в World значение GameEngine ? GameEngine->GetGameWorld() : NULL
245 Возвращает World
```

<a id="sym-559002"></a>

## GetPortFromNetDriver

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 248 · function

```
int32 GetPortFromNetDriver(FName InstanceName)
```

AST · строки 248–285

```
250 Объявляет — int32 Port = 0;
251 Ветка препроцессора — #if WITH_ENGINE
252   Если (GEngine)
254     Объявляет — UWorld* World = GetWorldForOnline(InstanceName);
255     Объявляет — UNetDriver* NetDriver = World ? GEngine->FindNamedNetDriver(World, NAME_GameNetDriver) : NULL;
256     Если (NetDriver && NetDriver->GetNetMode() < NM_Client)
258       Объявляет — FString AddressStr = NetDriver->LowLevelGetNetworkNumber();
259       Объявляет — int32 Colon = AddressStr.Find(":", ESearchCase::IgnoreCase, ESearchDir::FromEnd);
260       Если (Colon != INDEX_NONE)
262         Объявляет — FString PortStr = AddressStr.Mid(Colon + 1);
264         Если (PortStr.IsNumeric())
266           Объявляет — const int32 ParsedPort = FCString::Atoi(*PortStr);
267           Если (ParsedPort >= 0 && ParsedPort <= MAX_uint16)
269             Записывает в Port значение ParsedPort
271           Иначе
273             Вызывает UE_LOGF(LogOnline, Verbose, "GetPortFromNetDriver: parsed port %d from address '%ls' is out of range [0, %u]; returning 0.", ParsedPort, *AddressStr, MAX_uint16)
276         Иначе
278           Вызывает UE_LOGF(LogOnline, Verbose, "GetPortFromNetDriver: trailing token '%ls' from address '%ls' is not numeric; returning 0.", *PortStr, *AddressStr)
284 Возвращает Port
```

<a id="sym-559003"></a>

## GetClientPeerIp

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 287 · function

```
int32 GetClientPeerIp(FName InstanceName,const FUniqueNetId & UserId)
```

AST · строки 287–317

```
289 Объявляет — int32 PeerIp = 0;
290 Ветка препроцессора — #if WITH_ENGINE
291   Если (GEngine)
293     Объявляет — UWorld* World = GetWorldForOnline(InstanceName);
294     Объявляет — UNetDriver* NetDriver = World ? GEngine->FindNamedNetDriver(World, NAME_GameNetDriver) : NULL;
295     Если (NetDriver && NetDriver->GetNetMode() < NM_Client)
297       Перебор — for (UNetConnection* ClientConnection : NetDriver->ClientConnections)
299         Если (ClientConnection && ClientConnection->PlayerId.ToString() == UserId.ToString())
302           Объявляет — TSharedPtr<const FInternetAddr> ClientAddr = ClientConnection->GetRemoteAddr();
303           Если (ClientAddr.IsValid())
305             Объявляет — uint32 TempAddr = 0;
306             Вызывает ClientAddr->GetIp(TempAddr)
307             Записывает в PeerIp значение static_cast<int32>(TempAddr)
310           Выходит из ближайшего цикла или switch — break;
316 Возвращает PeerIp
```

<a id="sym-559004"></a>

## GetBaseVoiceChatTeamId

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 320 · function

```
uint64 GetBaseVoiceChatTeamId(const UWorld * World)
```

AST · строки 320–354

```
322 Объявляет — uint64 VoiceChatIdBase = 0;
324 Объявляет — UNetDriver* NetDriver = World ? GEngine->FindNamedNetDriver(World, NAME_GameNetDriver) : nullptr;
325 Если (NetDriver)
327   Объявляет — FString AddressStr = NetDriver->LowLevelGetNetworkNumber();
328   Если (!AddressStr.IsEmpty())
330     Объявляет — TSharedRef<FInternetAddr> LocalAddr = ISocketSubsystem::Get()->CreateInternetAddr();
332     Объявляет — bool bIsValid = false;
333     Вызывает LocalAddr->SetIp(*AddressStr, bIsValid)
335     Объявляет — uint32 OutAddr = 0;
336     Если (bIsValid)
338       Вызывает LocalAddr->GetIp(OutAddr)
340     Иначе
343       Записывает в OutAddr значение GetTypeHash(AddressStr)
346     Объявляет — const uint32 ProcId = FPlatformProcess::GetCurrentProcessId();
348     Записывает в VoiceChatIdBase значение ((static_cast<uint64>(OutAddr) << 32) & 0xFFFFFFFF00000000)
349     Обновляет VoiceChatIdBase операцией |= с (ProcId & 0x0000000000FFFFFF)
353 Возвращает VoiceChatIdBase
```

<a id="sym-559005"></a>

## GetVoiceChatTeamId

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 356 · function

```
uint64 GetVoiceChatTeamId(uint64 VoiceChatIdBase,uint8 TeamIndex)
```

AST · строки 356–360

```
359 Возвращает VoiceChatIdBase | static_cast<uint64>(((TeamIndex << 24) & 0xFF000000))
```

<a id="sym-559006"></a>

## HandleVoiceCommands

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 363 · function

```
bool HandleVoiceCommands(IOnlineSubsystem * InOnlineSub,const UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 363–449

```
365 Объявляет — bool bWasHandled = true;
367 Если (FParse::Command(&Cmd, TEXT("DUMP")))
369   Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogVoice, ELogVerbosity::Display)
370   Объявляет — bool bVoiceModule = FVoiceModule::IsAvailable();
371   Объявляет — bool bVoiceModuleEnabled = false;
372   Если (bVoiceModule)
374     Записывает в bVoiceModuleEnabled значение FVoiceModule::Get().IsVoiceEnabled()
377   Объявляет — bool bRequiresPushToTalk = false;
378   Если (!GConfig->GetBool(TEXT("/Script/Engine.GameSession"), TEXT("bRequiresPushToTalk"), bRequiresPushToTalk, GGameIni))
380     Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("Missing bRequiresPushToTalk key in [/Script/Engine.GameSession] of DefaultGame.ini"))
383   Объявляет — int32 MaxLocalTalkers = 0;
384   Если (!GConfig->GetInt(TEXT("OnlineSubsystem"), TEXT("MaxLocalTalkers"), MaxLocalTalkers, GEngineIni))
386     Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("Missing MaxLocalTalkers key in OnlineSubsystem of DefaultEngine.ini"))
389   Объявляет — int32 MaxRemoteTalkers = 0;
390   Если (!GConfig->GetInt(TEXT("OnlineSubsystem"), TEXT("MaxRemoteTalkers"), MaxRemoteTalkers, GEngineIni))
392     Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("Missing MaxRemoteTalkers key in OnlineSubsystem of DefaultEngine.ini"))
395   Объявляет — float VoiceNotificationDelta = 0.0f;
396   Если (!GConfig->GetFloat(TEXT("OnlineSubsystem"), TEXT("VoiceNotificationDelta"), VoiceNotificationDelta, GEngineIni))
398     Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("Missing VoiceNotificationDelta key in OnlineSubsystem of DefaultEngine.ini"))
401   Объявляет — bool bHasVoiceInterfaceEnabled = false;
402   Если (!GConfig->GetBool(TEXT("OnlineSubsystem"), TEXT("bHasVoiceEnabled"), bHasVoiceInterfaceEnabled, GEngineIni))
404     Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Voice interface disabled by config [OnlineSubsystem].bHasVoiceEnabled"))
407   Объявляет — bool bDuckingOptOut = false;
408   Если (!GConfig->GetBool(TEXT("OnlineSubsystem"), TEXT("bDuckingOptOut"), bDuckingOptOut, GEngineIni))
410     Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Voice ducking not set by config [OnlineSubsystem].bDuckingOptOut"))
413   Объявляет — FString VoiceDump;
415   Объявляет — bool bVoiceInterface = false;
416   Объявляет — IOnlineVoicePtr VoiceInt = InOnlineSub->GetVoiceInterface();
417   Если (VoiceInt.IsValid())
419     Записывает в bVoiceInterface значение true
420     Записывает в VoiceDump значение VoiceInt->GetVoiceDebugState()
423   Вызывает UE_LOG_ONLINE_VOICE(Display, TEXT("Voice Module Available: %s"), bVoiceModule ? TEXT("true") : TEXT("false"))
424   Вызывает UE_LOG_ONLINE_VOICE(Display, TEXT("Voice Module Enabled: %s"), bVoiceModuleEnabled ? TEXT("true") : TEXT("false"))
425   Вызывает UE_LOG_ONLINE_VOICE(Display, TEXT("Voice Interface Available: %s"), bVoiceInterface ? TEXT("true") : TEXT("false"))
426   Вызывает UE_LOG_ONLINE_VOICE(Display, TEXT("Voice Interface Enabled: %s"), bHasVoiceInterfaceEnabled ? TEXT("true") : TEXT("false"))
427   Вызывает UE_LOG_ONLINE_VOICE(Display, TEXT("Ducking Opt Out Enabled: %s"), bDuckingOptOut ? TEXT("true") : TEXT("false"))
428   Вызывает UE_LOG_ONLINE_VOICE(Display, TEXT("Max Local Talkers: %d"), MaxLocalTalkers)
429   Вызывает UE_LOG_ONLINE_VOICE(Display, TEXT("Max Remote Talkers: %d"), MaxRemoteTalkers)
430   Вызывает UE_LOG_ONLINE_VOICE(Display, TEXT("Notification Delta: %0.2f"), VoiceNotificationDelta)
431   Вызывает UE_LOG_ONLINE_VOICE(Display, TEXT("Voice Requires Push To Talk: %s"), bRequiresPushToTalk ? TEXT("true") : TEXT("false"))
433   Объявляет — TArray<FString> OutArray;
434   Вызывает VoiceDump.ParseIntoArray(OutArray, TEXT("\n"), false)
435   Перебор — for (const FString& Str : OutArray)
437     Вызывает UE_LOG_ONLINE_VOICE(Display, TEXT("%s"), *Str)
440 Иначе
442   Объявляет — IOnlineVoicePtr VoiceInt = InOnlineSub->GetVoiceInterface();
443   Если (VoiceInt.IsValid())
448 Возвращает bWasHandled
```

<a id="sym-559007"></a>

## ENUM_CLASS_FLAGS

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 458 · prototype

```
ENUM_CLASS_FLAGS(FOnlineBeaconClientFilterFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-559008"></a>

## FOnlineBeaconClientFilter::Parse

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 463 · prototype

```
bool FOnlineBeaconClientFilter::Parse(const TCHAR * Cmd,FOnlineBeaconClientFilter & OutFilter,FOnlineBeaconClientFilterFlags Flags)
```

[Разбор связанной реализации](symbols-0560.md#sym-559014)

<a id="sym-559009"></a>

## FOnlineBeaconClientFilter::FOnlineBeaconClientFilter

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 465 · prototype

```
FOnlineBeaconClientFilter::FOnlineBeaconClientFilter()
```

Явное объявление · строки 465–465

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-559010"></a>

## FOnlineBeaconClientFilter::ToString

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 466 · prototype

```
FString FOnlineBeaconClientFilter::ToString() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559016)

<a id="sym-559011"></a>

## FOnlineBeaconClientFilter::operator ()

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 469 · prototype

```
bool FOnlineBeaconClientFilter::operator ()(const UObject * Obj) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559017)

Комментарий исходника

```
Returns true if the beacon matches the filter.
```

<a id="sym-559012"></a>

## FOnlineBeaconClientFilter::operator ()

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 470 · prototype

```
bool FOnlineBeaconClientFilter::operator ()(const AOnlineBeaconClient * Beacon) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559018)

<a id="sym-559013"></a>

## FOnlineBeaconClientFilter::FOnlineBeaconClientFilter

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 473 · prototype

```
FOnlineBeaconClientFilter::FOnlineBeaconClientFilter(const FString & Name,const FString & Type,const FUniqueNetIdRepl & UniqueId,FOnlineBeaconClientFilterFlags Flags)
```

[Разбор связанной реализации](symbols-0560.md#sym-559015)

<a id="sym-559014"></a>

## FOnlineBeaconClientFilter::Parse

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 482 · function

```
bool FOnlineBeaconClientFilter::Parse(const TCHAR * Cmd,FOnlineBeaconClientFilter & OutFilter,FOnlineBeaconClientFilterFlags Flags)
```

AST · строки 482–518

```
484 Объявляет — bool bArgumentsValid = true;
486 Объявляет — FString BeaconName;
487 Вызывает FParse::Value(Cmd, TEXT("Name="), BeaconName)
489 Объявляет — FString BeaconType;
490 Вызывает FParse::Value(Cmd, TEXT("Type="), BeaconType)
492 Объявляет — FUniqueNetIdRepl UniqueId;
493 Объявляет — FString UniqueIdStr;
494 Если (FParse::Value(Cmd, TEXT("UniqueId="), UniqueIdStr))
496   Вызывает UniqueId.FromJson(UniqueIdStr)
497   Если (!UniqueId.IsValid())
499     Вызывает UE_LOGF(LogBeacon, Warning, "Beacon filter parse failure - unable to parse UniqueId: %ls", *UniqueIdStr)
500     Записывает в bArgumentsValid значение false
504 Объявляет — const bool bHasAnyArguments = !BeaconName.IsEmpty() || !BeaconType.IsEmpty() || UniqueId.IsValid();
505 Если (!EnumHasAnyFlags(Flags, FOnlineBeaconClientFilterFlags::WildcardAllowed) && !bHasAnyArguments)
507   Вызывает UE_LOGF(LogBeacon, Warning, "Beacon filter parse failure - no arguments found. Wildcard filter is not allowed.")
508   Записывает в bArgumentsValid значение false
511 Если (!bArgumentsValid)
513   Возвращает false
516 Записывает в OutFilter значение FOnlineBeaconClientFilter(BeaconName, BeaconType, UniqueId, Flags)
517 Возвращает true
```

<a id="sym-559015"></a>

## FOnlineBeaconClientFilter::FOnlineBeaconClientFilter

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 520 · function

```
FOnlineBeaconClientFilter::FOnlineBeaconClientFilter(const FString & Name,const FString & Type,const FUniqueNetIdRepl & UniqueId,FOnlineBeaconClientFilterFlags Flags)
```

AST · строки 520–530

```
521 Инициализирует — : Name(Name) , Type(Type) , UniqueId(UniqueId) , Flags(Flags)
526 Если (EnumHasAnyFlags(Flags, FOnlineBeaconClientFilterFlags::WildcardAllowed))
528   Записывает в bIsWildcard значение Name.IsEmpty() && Type.IsEmpty() && !UniqueId.IsValid()
```

<a id="sym-559016"></a>

## FOnlineBeaconClientFilter::ToString

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 532 · function

```
FString FOnlineBeaconClientFilter::ToString() const
```

AST · строки 532–545

```
534 Если (bIsWildcard)
536   Возвращает FString(TEXT("Wildcard"))
538 Иначе
540   Возвращает FString::Printf(TEXT("Name: %s, Type: %s, UniqueId: %s"), !Name.IsEmpty() ? *Name : TEXT("<empty>"), !Type.IsEmpty() ? *Type : TEXT("<empty>"), *UniqueId.ToDebugString())
```

<a id="sym-559017"></a>

## FOnlineBeaconClientFilter::operator ()

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 547 · function

```
bool FOnlineBeaconClientFilter::operator ()(const UObject * Obj) const
```

AST · строки 547–550

```
549 Возвращает (*this)(Cast<AOnlineBeaconClient>(Obj))
```

<a id="sym-559018"></a>

## FOnlineBeaconClientFilter::operator ()

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 552 · function

```
bool FOnlineBeaconClientFilter::operator ()(const AOnlineBeaconClient * Beacon) const
```

AST · строки 552–563

```
554 Если (!IsValid(Beacon))
556   Возвращает false
559 Объявляет — const bool bNameMatches = Name.IsEmpty() || Name == Beacon->GetName();
560 Объявляет — const bool bTypeMatches = Type.IsEmpty() || Type == Beacon->GetBeaconType();
561 Объявляет — const bool bUniqueIdMatches = !UniqueId.IsValid() || UniqueId == Beacon->GetUniqueId();
562 Возвращает bIsWildcard || (bNameMatches && bTypeMatches && bUniqueIdMatches)
```

<a id="sym-559019"></a>

## GetFilteredOnlineBeaconClientInstances

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 565 · function

```
TArray<AOnlineBeaconClient * > GetFilteredOnlineBeaconClientInstances(const FOnlineBeaconClientFilter & Filter)
```

AST · строки 565–575

```
567 Объявляет — TArray<UObject*> Objects;
568 Вызывает GetObjectsOfClass(AOnlineBeaconClient::StaticClass(), Objects)
570 Объявляет — TArray<AOnlineBeaconClient*> ClientBeacons;
571 Вызывает Algo::TransformIf(Objects, ClientBeacons, Filter, [](UObject* Obj)->AOnlineBeaconClient* { return Cast<AOnlineBeaconClient>(Obj); })
574 Возвращает ClientBeacons
```

<a id="sym-559020"></a>

## GetFilteredOnlineBeaconClientInstances::__anon9c587d320302

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 572 · function

```
AOnlineBeaconClient * GetFilteredOnlineBeaconClientInstances::__anon9c587d320302(UObject* Obj)
```

Лямбда AST · строки 572–572

```
572 Захват лямбды — []
572 Возвращает Cast<AOnlineBeaconClient>(Obj)
```

<a id="sym-559021"></a>

## GetBeaconLogString

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 577 · function

```
FString GetBeaconLogString(const AOnlineBeaconClient & ClientBeacon)
```

AST · строки 577–580

```
579 Возвращает FString::Printf(TEXT("Name: %s, Type: %s, UniqueId: %s, State: %s"), *ClientBeacon.GetName(), *ClientBeacon.GetBeaconType(), *ClientBeacon.GetUniqueId().ToDebugString(), *UEnum::GetValueAsString(ClientBeacon.GetConnectionState()))
```

<a id="sym-559022"></a>

## HandleBeaconCommands

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 582 · function

```
bool HandleBeaconCommands(IOnlineSubsystem * InOnlineSub,const UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 582–639

```
584 Объявляет — bool bWasHandled = true;
586 Если (FParse::Command(&Cmd, TEXT("DUMP")))
588   Объявляет — FOnlineBeaconClientFilter BeaconFilter;
589   Если (FOnlineBeaconClientFilter::Parse(Cmd, BeaconFilter, FOnlineBeaconClientFilterFlags::WildcardAllowed))
591     Вызывает UE_LOGF(LogBeacon, Log, "Dumping beacon info based on filter: %ls.", *BeaconFilter.ToString())
592     Объявляет — TArray<AOnlineBeaconClient*> FilteredBeacons = GetFilteredOnlineBeaconClientInstances(BeaconFilter);
593     Перебор — for (AOnlineBeaconClient* ClientBeacon : FilteredBeacons)
595       Вызывает UE_LOGF(LogBeacon, Log, "    AOnlineBeaconClient: %ls", *GetBeaconLogString(*ClientBeacon))
597     Вызывает UE_LOGF(LogBeacon, Log, "Dump complete. Found %d beacons.", FilteredBeacons.Num())
599   Иначе
601     Вызывает UE_LOGF(LogBeacon, Warning, "DUMP command failure - unable to parse arguments.")
604 Иначе
604   Если (FParse::Command(&Cmd, TEXT("DISCONNECT")))
606     Объявляет — FOnlineBeaconClientFilter BeaconFilter;
607     Если (FOnlineBeaconClientFilter::Parse(Cmd, BeaconFilter, FOnlineBeaconClientFilterFlags::None))
609       Вызывает UE_LOGF(LogBeacon, Log, "Disconnecting beacons based on filter: %ls.", *BeaconFilter.ToString())
611       Объявляет — int32 NumDisconnected = 0;
612       Перебор — for (AOnlineBeaconClient* ClientBeacon : GetFilteredOnlineBeaconClientInstances(BeaconFilter))
614         Объявляет — UNetConnection* Connection = ClientBeacon->GetNetConnection();
617         Если (Connection && Connection->GetConnectionState() != USOCK_Closed)
619           Вызывает UE_LOGF(LogBeacon, Log, "    Disconnecting beacon: %ls", *GetBeaconLogString(*ClientBeacon))
620           Вызывает Connection->FlushNet(true)
621           Вызывает Connection->Close()
622           Операция — ++NumDisconnected
624         Иначе
626           Вызывает UE_LOGF(LogBeacon, Log, "    Beacon not in a valid state to disconnect: %ls", *GetBeaconLogString(*ClientBeacon))
630       Вызывает UE_LOGF(LogBeacon, Log, "Disconnect complete. %d beacons affected.", NumDisconnected)
632     Иначе
634       Вызывает UE_LOGF(LogBeacon, Warning, "DISCONNECT command failure - unable to parse arguments.")
638 Возвращает bWasHandled
```

<a id="sym-559023"></a>

## OnlineExec

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 650 · function

```
bool OnlineExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 650–975

```
652 Объявляет — bool bWasHandled = false;
655 Если (FParse::Command(&Cmd, TEXT("ONLINE")))
657   Объявляет — FString SubName;
658   Вызывает FParse::Value(Cmd, TEXT("Sub="), SubName)
660   Если (SubName.Len() > 0)
662     Обновляет Cmd операцией += с FCString::Strlen(TEXT("Sub=")) + SubName.Len()
664   Иначе
666     Вызывает FParse::Value(Cmd, TEXT("Subsystem="), SubName)
667     Если (SubName.Len() > 0)
669       Обновляет Cmd операцией += с FCString::Strlen(TEXT("Subsystem=")) + SubName.Len()
673   Объявляет — IOnlineSubsystem* OnlineSub = NULL;
675   Если (SubName.Len())
677     Записывает в OnlineSub значение Online::GetSubsystem(InWorld, *SubName)
680   Иначе
682     Записывает в OnlineSub значение Online::GetSubsystem(InWorld)
685   Если (OnlineSub != NULL)
687     Записывает в bWasHandled значение OnlineSub->Exec(InWorld, Cmd, Ar)
689     Если (!bWasHandled)
691       Если (FParse::Command(&Cmd, TEXT("TEST")))
693         Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
694           Если (FParse::Command(&Cmd, TEXT("FRIENDS")))
696             Объявляет — TArray<FString> Invites;
697             Цикл — for (FString FriendId=FParse::Token(Cmd, false); !FriendId.IsEmpty(); FriendId=FParse::Token(Cmd, false))
699               Вызывает Invites.Add(FriendId)
702             Вызывает (new FTestFriendsInterface(SubName))->Test(InWorld, Invites)
703             Записывает в bWasHandled значение true
706           Иначе
706             Если (FParse::Command(&Cmd, TEXT("SESSIONHOST")))
708               Объявляет — bool bTestLAN = FParse::Command(&Cmd, TEXT("LAN")) ? true : false;
710               Объявляет — FOnlineSessionSettings SettingsOverride;
712               Объявляет — FString ParamOverride;
713               Цикл с условием — while (FParse::Token(Cmd, ParamOverride, false))
715                 Объявляет — FString Value;
716                 Вызывает FParse::Token(Cmd, Value, false)
718                 Если (Value.IsNumeric())
720                   Вызывает SettingsOverride.Set(FName(*ParamOverride), FCString::Atoi(*Value))
722                 Иначе
724                   Вызывает SettingsOverride.Set(FName(*ParamOverride), Value)
729               Вызывает (new FTestSessionInterface(SubName, true))->Test(InWorld, bTestLAN, false, SettingsOverride)
730               Записывает в bWasHandled значение true
733             Иначе
733               Если (FParse::Command(&Cmd, TEXT("SESSIONCLIENT")))
735                 Объявляет — bool bTestLAN = FParse::Command(&Cmd, TEXT("LAN")) ? true : false;
737                 Объявляет — FOnlineSessionSettings SettingsOverride;
740                 Вызывает (new FTestSessionInterface(SubName, false))->Test(InWorld, bTestLAN, false, SettingsOverride)
741                 Записывает в bWasHandled значение true
743               Иначе
743                 Если (FParse::Command(&Cmd, TEXT("STARTMATCHMAKING")))
745                   Объявляет — FOnlineSessionSettings SettingsOverride;
747                   Объявляет — FString ParamOverride;
748                   Цикл с условием — while (FParse::Token(Cmd, ParamOverride, false))
750                     Объявляет — FString Value;
751                     Вызывает FParse::Token(Cmd, Value, false)
753                     Если (Value.IsNumeric())
755                       Вызывает SettingsOverride.Set(FName(*ParamOverride), FCString::Atoi(*Value))
757                     Иначе
759                       Вызывает SettingsOverride.Set(FName(*ParamOverride), Value)
764                   Вызывает (new FTestSessionInterface(SubName, false))->Test(InWorld, false, true, SettingsOverride)
765                   Записывает в bWasHandled значение true
767                 Иначе
767                   Если (FParse::Command(&Cmd, TEXT("CLOUD")))
770                     Вызывает (new FTestCloudInterface(SubName))->Test(InWorld)
771                     Записывает в bWasHandled значение true
773                   Иначе
773                     Если (FParse::Command(&Cmd, TEXT("LEADERBOARDS")))
776                       Объявляет — FString LeaderboardName, SortedColumn, UserId;
778                       Если (!FParse::Token(Cmd, LeaderboardName, false) || !FParse::Token(Cmd, SortedColumn, false))
781                         Вызывает (new FTestLeaderboardInterface(SubName))->TestFromConfig(InWorld)
783                       Иначе
785                         Объявляет — TMap<FString, EOnlineKeyValuePairDataType::Type> Columns;
786                         Объявляет — FString ColumnName;
787                         Цикл с условием — while (FParse::Token(Cmd, ColumnName, false))
789                           Объявляет — FString ColumnFormat;
790                           Если (FParse::Token(Cmd, ColumnFormat, false))
792                             Вызывает Columns.Add(ColumnName, EOnlineKeyValuePairDataType::FromString(ColumnFormat))
794                           Иначе
796                             Вызывает UE_LOG_ONLINE_LEADERBOARD(Log, TEXT("Setting %s as UserId for LEADERBOARDS TEST"), *ColumnName)
797                             Записывает в UserId значение ColumnName
801                         Вызывает (new FTestLeaderboardInterface(SubName))->Test(InWorld, LeaderboardName, SortedColumn, MoveTemp(Columns), UserId)
803                       Записывает в bWasHandled значение true
805                     Иначе
805                       Если (FParse::Command(&Cmd, TEXT("STATS")))
807                         Вызывает (new FTestStatsInterface(SubName))->Test(InWorld, Cmd)
808                         Записывает в bWasHandled значение true
810                       Иначе
810                         Если (FParse::Command(&Cmd, TEXT("PRESENCE")))
814                           Вызывает (new FTestPresenceInterface(SubName))->Test(InWorld, FParse::Token(Cmd, false))
815                           Записывает в bWasHandled значение true
817                         Иначе
817                           Если (FParse::Command(&Cmd, TEXT("VOICE")))
820                             Вызывает (new FTestVoice())->Test()
821                             Записывает в bWasHandled значение true
823                           Иначе
823                             Если (FParse::Command(&Cmd, TEXT("TIME")))
826                               Вызывает (new FTestTimeInterface(SubName))->Test(InWorld)
827                               Записывает в bWasHandled значение true
829                             Иначе
829                               Если (FParse::Command(&Cmd, TEXT("IDENTITY")))
831                                 Объявляет — FString Id = FParse::Token(Cmd, false);
832                                 Объявляет — FString Auth = FParse::Token(Cmd, false);
833                                 Объявляет — FString Type = FParse::Token(Cmd, false);
835                                 Объявляет — bool bLogout = Id.Equals(TEXT("logout"), ESearchCase::IgnoreCase);
838                                 Вызывает (new FTestIdentityInterface(SubName))->Test(InWorld, FOnlineAccountCredentials(Type, Id, Auth), bLogout)
839                                 Записывает в bWasHandled значение true
841                               Иначе
841                                 Если (FParse::Command(&Cmd, TEXT("UNIQUEIDREPL")))
843                                   Объявляет — extern void TestUniqueIdRepl(class UWorld* InWorld);
844                                   Вызывает TestUniqueIdRepl(InWorld)
845                                   Записывает в bWasHandled значение true
847                                 Иначе
847                                   Если (FParse::Command(&Cmd, TEXT("KEYVALUEPAIR")))
849                                     Объявляет — extern void TestKeyValuePairs();
850                                     Вызывает TestKeyValuePairs()
851                                     Записывает в bWasHandled значение true
853                                   Иначе
853                                     Если (FParse::Command(&Cmd, TEXT("TITLEFILE")))
856                                       Вызывает (new FTestTitleFileInterface(SubName))->Test(InWorld)
857                                       Записывает в bWasHandled значение true
859                                     Иначе
859                                       Если (FParse::Command(&Cmd, TEXT("ENTITLEMENTS")))
862                                         Вызывает (new FTestEntitlementsInterface(SubName))->Test(InWorld)
863                                         Записывает в bWasHandled значение true
865                                       Иначе
865                                         Если (FParse::Command(&Cmd, TEXT("ACHIEVEMENTS")))
868                                           Вызывает (new FTestAchievementsInterface(SubName))->Test(InWorld)
869                                           Записывает в bWasHandled значение true
871                                         Иначе
871                                           Если (FParse::Command(&Cmd, TEXT("SHARING")))
873                                             Объявляет — bool bTestWithImage = FParse::Command(&Cmd, TEXT("IMG"));
876                                             Вызывает (new FTestSharingInterface(SubName))->Test(InWorld, bTestWithImage)
877                                             Записывает в bWasHandled значение true
879                                           Иначе
879                                             Если (FParse::Command(&Cmd, TEXT("USER")))
881                                               Объявляет — TArray<FString> UserIds;
882                                               Цикл — for (FString Id=FParse::Token(Cmd, false); !Id.IsEmpty(); Id=FParse::Token(Cmd, false))
884                                                 Вызывает UserIds.Add(Id)
887                                               Вызывает (new FTestUserInterface(SubName))->Test(InWorld, UserIds)
888                                               Записывает в bWasHandled значение true
890                                             Иначе
890                                               Если (FParse::Command(&Cmd, TEXT("MESSAGE")))
892                                                 Объявляет — TArray<FString> RecipientIds;
893                                                 Цикл — for (FString UserId=FParse::Token(Cmd, false); !UserId.IsEmpty(); UserId=FParse::Token(Cmd, false))
895                                                   Вызывает RecipientIds.Add(UserId)
898                                                 Вызывает (new FTestMessageInterface(SubName))->Test(InWorld, RecipientIds)
899                                                 Записывает в bWasHandled значение true
901                                               Иначе
901                                                 Если (FParse::Command(&Cmd, TEXT("EXTERNALUI")))
908                                                   Объявляет — bool bTestAchievementsUI = FParse::Command(&Cmd, TEXT("ACHIEVEMENTS")) ? true : false;
909                                                   Объявляет — bool bTestFriendsUI = FParse::Command(&Cmd, TEXT("FRIENDS")) ? true : false;
910                                                   Объявляет — bool bTestInviteUI = FParse::Command(&Cmd, TEXT("INVITE")) ? true : false;
911                                                   Объявляет — bool bTestLoginUI = FParse::Command(&Cmd, TEXT("LOGIN")) ? true : false;
912                                                   Объявляет — bool bTestProfileUI = FParse::Command(&Cmd, TEXT("PROFILE")) ? true : false;
913                                                   Объявляет — bool bTestWebURL = FParse::Command(&Cmd, TEXT("WEBURL")) ? true : false;
916                                                   Объявляет — FTestExternalUIInterface* TestHarness = (new FTestExternalUIInterface(SubName, bTestLoginUI, bTestFriendsUI, bTestInviteUI, bTestAchievementsUI, bTestWebURL, bTestProfileUI));
919                                                   Если (FParse::Command(&Cmd, TEXT("STORE")))
921                                                     Объявляет — FString AppID = FParse::Token(Cmd, false);
922                                                     Объявляет — bool bAddCart = FCString::ToBool(*FParse::Token(Cmd, false));
923                                                     Вызывает TestHarness->TestStorePage(AppID, bAddCart)
925                                                   Иначе
925                                                     Если (FParse::Command(&Cmd, TEXT("MESSAGE")))
927                                                       Объявляет — FString UserID = FParse::Token(Cmd, false);
928                                                       Объявляет — FString Message = FParse::Token(Cmd, false);
929                                                       Вызывает TestHarness->TestSendMessage(UserID, Message)
931                                                     Иначе
933                                                       Вызывает TestHarness->Test()
936                                                   Записывает в bWasHandled значение true
938                                                 Иначе
938                                                   Если (FParse::Command(&Cmd, TEXT("STORE")))
940                                                     Объявляет — TArray<FString> OfferIds;
941                                                     Цикл — for (FString OfferId = FParse::Token(Cmd, false); !OfferId.IsEmpty(); OfferId = FParse::Token(Cmd, false))
943                                                       Вызывает OfferIds.Add(OfferId)
946                                                     Вызывает (new FTestStoreInterface(SubName))->Test(InWorld, OfferIds)
947                                                     Записывает в bWasHandled значение true
949                                                   Иначе
949                                                     Если (FParse::Command(&Cmd, TEXT("PURCHASE")))
951                                                       Объявляет — FString Namespace = FParse::Token(Cmd, false);
952                                                       Объявляет — TArray<FString> OfferIds;
953                                                       Цикл — for (FString OfferId = FParse::Token(Cmd, false); !OfferId.IsEmpty(); OfferId = FParse::Token(Cmd, false))
955                                                         Вызывает OfferIds.Add(OfferId)
958                                                       Вызывает (new FTestPurchaseInterface(SubName))->Test(InWorld, Namespace, OfferIds)
959                                                       Записывает в bWasHandled значение true
963       Иначе
963         Если (FParse::Command(&Cmd, TEXT("VOICE")))
965           Записывает в bWasHandled значение HandleVoiceCommands(OnlineSub, InWorld, Cmd, Ar)
967         Иначе
967           Если (FParse::Command(&Cmd, TEXT("BEACON")))
969             Записывает в bWasHandled значение HandleBeaconCommands(OnlineSub, InWorld, Cmd, Ar)
974 Возвращает bWasHandled
```

<a id="sym-559024"></a>

## OnlineExecRegistration

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 978 · prototype

```
FStaticSelfRegisteringExec OnlineExecRegistration(OnlineExec)
```

Комментарий исходника

```
Our entry point for all online exec routing
```

<a id="sym-559025"></a>

## FOnlineSubsystemBPCallHelper::FOnlineSubsystemBPCallHelper

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 983 · function

```
FOnlineSubsystemBPCallHelper::FOnlineSubsystemBPCallHelper(const TCHAR * CallFunctionContext,UObject * WorldContextObject,FName SystemName)
```

AST · строки 983–991

```
984 Инициализирует — : OnlineSub(Online::GetSubsystem(GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::ReturnNull), SystemName)) , FunctionContext(CallFunctionContext)
987 Если (OnlineSub == nullptr)
989   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("%s - Invalid or uninitialized OnlineSubsystem"), FunctionContext), ELogVerbosity::Warning)
```

<a id="sym-559026"></a>

## FOnlineSubsystemBPCallHelper::QueryIDFromPlayerController

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 993 · function

```
void FOnlineSubsystemBPCallHelper::QueryIDFromPlayerController(APlayerController * PlayerController)
```

AST · строки 993–1015

```
995 Вызывает UserID.Reset()
997 Объявляет — APlayerState* PlayerState = nullptr;
998 Если (PlayerController != nullptr)
1000   Записывает в PlayerState значение ToRawPtr(PlayerController->PlayerState)
1003 Если (PlayerState != nullptr)
1005   Записывает в UserID значение PlayerState->GetUniqueId().GetUniqueNetId()
1006   Если (!UserID.IsValid())
1008     Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("%s - Cannot map local player to unique net ID"), FunctionContext), ELogVerbosity::Warning)
1011 Иначе
1013   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("%s - Invalid player state"), FunctionContext), ELogVerbosity::Warning)
```

<a id="sym-559027"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 16 · prototype

```
IMPLEMENT_MODULE(FOnlineSubsystemUtilsModule,OnlineSubsystemUtils)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-559028"></a>

## HasAuthCommandLineStatic

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 19 · function

```
bool HasAuthCommandLineStatic()
```

AST · строки 19–25

```
21 Объявляет — FString Id, Token, Type;
22 Возвращает FParse::Value(FCommandLine::Get(), TEXT("AUTH_LOGIN="), Id) && FParse::Value(FCommandLine::Get(), TEXT("AUTH_PASSWORD="), Token) && FParse::Value(FCommandLine::Get(), TEXT("AUTH_TYPE="), Type)
```

<a id="sym-559029"></a>

## FOnlineSubsystemUtils::FOnlineSubsystemUtils

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 35 · function

```
FOnlineSubsystemUtils::FOnlineSubsystemUtils()
```

AST · строки 35–38

```
36 Инициализирует — : bShouldTryOnlinePIE(true)
37 Пустое тело функции.
```

<a id="sym-559030"></a>

## FOnlineSubsystemUtils::~FOnlineSubsystemUtils

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 40 · function

```
FOnlineSubsystemUtils::~FOnlineSubsystemUtils()
```

Передаёт управление FOnlineSubsystemDelegates::OnOnlineSubsystemCreated.Remove с аргументами OnOnlineSubsystemCreatedDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает FOnlineSubsystemDelegates::OnOnlineSubsystemCreated.Remove(OnOnlineSubsystemCreatedDelegateHandle)
```

<a id="sym-559031"></a>

## FOnlineSubsystemUtils::GetOnlineIdentifier

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 45 · function

```
FName FOnlineSubsystemUtils::GetOnlineIdentifier(const FWorldContext & WorldContext,const FName Subsystem=NAME_None) const
```

AST · строки 45–55

```
47 Ветка препроцессора — #if WITH_EDITOR
48   Если (WorldContext.WorldType == EWorldType::PIE)
50     Возвращает FName(*FString::Printf(TEXT("%s:%s"), !Subsystem.IsNone() ? *Subsystem.ToString() : TEXT(""), *WorldContext.ContextHandle.ToString()))
54 Возвращает Subsystem
```

<a id="sym-559032"></a>

## FOnlineSubsystemUtils::GetOnlineIdentifier

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 57 · function

```
FName FOnlineSubsystemUtils::GetOnlineIdentifier(const UWorld * World,const FName Subsystem=NAME_None) const
```

AST · строки 57–66

```
59 Ветка препроцессора — #if WITH_EDITOR
60   Если (const FWorldContext* WorldContext = GEngine->GetWorldContextFromWorld(World))
62     Возвращает GetOnlineIdentifier(*WorldContext, Subsystem)
65 Возвращает Subsystem
```

<a id="sym-559033"></a>

## FOnlineSubsystemUtils::CreateForeignUniqueNetId

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 68 · function

```
FUniqueNetIdPtr FOnlineSubsystemUtils::CreateForeignUniqueNetId(const FString & Str,FName Type) const
```

Возвращает результат FUniqueNetIdString::Create с аргументами Str, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает FUniqueNetIdString::Create(Str, Type)
```

<a id="sym-559034"></a>

## FOnlineSubsystemUtils::GetReplicationHashForSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 73 · function

```
uint8 FOnlineSubsystemUtils::GetReplicationHashForSubsystem(FName SubsystemName) const
```

AST · строки 73–77

```
75 Объявляет — const uint8* NameHash = SubsystemNameToHash.Find(SubsystemName);
76 Возвращает NameHash ? *NameHash : 0
```

<a id="sym-559035"></a>

## FOnlineSubsystemUtils::GetSubsystemFromReplicationHash

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 79 · function

```
FName FOnlineSubsystemUtils::GetSubsystemFromReplicationHash(uint8 InHash) const
```

AST · строки 79–83

```
81 Объявляет — const FName* Name = HashToSubsystemName.Find(InHash);
82 Возвращает Name ? *Name : NAME_None
```

<a id="sym-559036"></a>

## FOnlineSubsystemUtils::OnOnlineSubsystemCreated

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 85 · function

```
void FOnlineSubsystemUtils::OnOnlineSubsystemCreated(IOnlineSubsystem * NewSubsystem)
```

AST · строки 85–95

```
87 Если (OnExternalUIChangeDelegate.IsBound())
89   Объявляет — IOnlineExternalUIPtr ExternalUI = NewSubsystem->GetExternalUIInterface();
90   Если (ExternalUI.IsValid())
92     Вызывает ExternalUI->AddOnExternalUIChangeDelegate_Handle(OnExternalUIChangeDelegate)
```

<a id="sym-559037"></a>

## FOnlineSubsystemUtils::SetEngineExternalUIBinding

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 97 · function

```
void FOnlineSubsystemUtils::SetEngineExternalUIBinding(const FOnExternalUIChangeDelegate & InOnExternalUIChangeDelegate)
```

AST · строки 97–119

```
99 Записывает в OnExternalUIChangeDelegate значение InOnExternalUIChangeDelegate
101 Объявляет — FOnlineSubsystemModule::FEnumerateOnlineSubsystemCb ExtDelegateCb = [this](IOnlineSubsystem* Subsystem) { IOnlineExternalUIPtr ExternalUI = Subsystem->GetExternalUIInterface(); if (ExternalUI.IsValid()) { FDelegateHandle* ExistingDelegateHandle = ExternalUIDelegateHandles.Find(Subsystem->GetSubsystemName()); if (ExistingDelegateHandle && ExistingDelegateHandle->IsValid()) { ExternalUI->ClearOnExternalUIChangeDelegate_Handle(*ExistingDelegateHandle); } FDelegateHandle DelegateHandle = ExternalUI->AddOnExternalUIChangeDelegate_Handle(OnExternalUIChangeDelegate); ExternalUIDelegateHandles.Add(Subsystem->GetSubsystemName(), DelegateHandle); } };
117 Объявляет — FOnlineSubsystemModule& OSS = FModuleManager::GetModuleChecked<FOnlineSubsystemModule>("OnlineSubsystem");
118 Вызывает OSS.EnumerateOnlineSubsystems(ExtDelegateCb)
```

<a id="sym-559038"></a>

## FOnlineSubsystemUtils::SetEngineExternalUIBinding::__anon1af7eb380102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 102 · function

```
FOnlineSubsystemUtils::SetEngineExternalUIBinding::__anon1af7eb380102(IOnlineSubsystem* Subsystem)
```

Лямбда AST · строки 102–115

```
101 Захват лямбды — [this]
103 Объявляет — IOnlineExternalUIPtr ExternalUI = Subsystem->GetExternalUIInterface();
104 Если (ExternalUI.IsValid())
106   Объявляет — FDelegateHandle* ExistingDelegateHandle = ExternalUIDelegateHandles.Find(Subsystem->GetSubsystemName());
107   Если (ExistingDelegateHandle && ExistingDelegateHandle->IsValid())
109     Вызывает ExternalUI->ClearOnExternalUIChangeDelegate_Handle(*ExistingDelegateHandle)
112   Объявляет — FDelegateHandle DelegateHandle = ExternalUI->AddOnExternalUIChangeDelegate_Handle(OnExternalUIChangeDelegate);
113   Вызывает ExternalUIDelegateHandles.Add(Subsystem->GetSubsystemName(), DelegateHandle)
```

<a id="sym-559039"></a>

## FOnlineSubsystemUtils::HasAuthCommandLine

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 124 · function

```
bool FOnlineSubsystemUtils::HasAuthCommandLine(FOnlineAccountCredentials & LoginParameters) const
```

AST · строки 124–129

```
126 Возвращает FParse::Value(FCommandLine::Get(), TEXT("AUTH_LOGIN="), LoginParameters.Id ) && FParse::Value(FCommandLine::Get(), TEXT("AUTH_PASSWORD="), LoginParameters.Token) && FParse::Value(FCommandLine::Get(), TEXT("AUTH_TYPE="), LoginParameters.Type)
```

<a id="sym-559040"></a>

## FOnlineSubsystemUtils::SupportsOnlinePIE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 131 · function

```
bool FOnlineSubsystemUtils::SupportsOnlinePIE() const
```

AST · строки 131–143

```
133 Вызывает check(UObjectInitialized())
134 Объявляет — const UOnlinePIESettings* OnlinePIESettings = GetDefault<UOnlinePIESettings>();
135 Если ((OnlinePIESettings->bOnlinePIEEnabled && GetNumPIELogins() > 0) || HasAuthCommandLineStatic())
138   Объявляет — IOnlineIdentityPtr IdentityInt = Online::GetIdentityInterface();
139   Возвращает IdentityInt.IsValid()
142 Возвращает false
```

<a id="sym-559041"></a>

## FOnlineSubsystemUtils::SetShouldTryOnlinePIE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 145 · function

```
void FOnlineSubsystemUtils::SetShouldTryOnlinePIE(bool bShouldTry)
```

AST · строки 145–154

```
147 Если (bShouldTryOnlinePIE != bShouldTry)
149   Записывает в bShouldTryOnlinePIE значение bShouldTry
152   Вызывает IOnlineSubsystem::ReloadDefaultSubsystem()
```

<a id="sym-559042"></a>

## FOnlineSubsystemUtils::IsOnlinePIEEnabled

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 156 · function

```
bool FOnlineSubsystemUtils::IsOnlinePIEEnabled() const
```

AST · строки 156–165

```
158 Вызывает check(UObjectInitialized())
159 Если (!bShouldTryOnlinePIE)
161   Возвращает false
163 Объявляет — const UOnlinePIESettings* OnlinePIESettings = GetDefault<UOnlinePIESettings>();
164 Возвращает OnlinePIESettings->bOnlinePIEEnabled || HasAuthCommandLineStatic()
```

<a id="sym-559043"></a>

## FOnlineSubsystemUtils::GetNumPIELogins

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 167 · function

```
int32 FOnlineSubsystemUtils::GetNumPIELogins() const
```

AST · строки 167–186

```
169 Вызывает check(UObjectInitialized())
171 Объявляет — int32 NumValidLogins = 0;
172 Объявляет — const UOnlinePIESettings* OnlinePIESettings = GetDefault<UOnlinePIESettings>();
173 Перебор — for (const FOnlineAccountStoredCredentials& Login : OnlinePIESettings->Logins)
175   Если (Login.IsValid())
177     Операция — NumValidLogins++
180 Если (NumValidLogins == 0 && HasAuthCommandLineStatic())
182   Операция — NumValidLogins++
185 Возвращает NumValidLogins
```

<a id="sym-559044"></a>

## FOnlineSubsystemUtils::GetPIELogins

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 188 · function

```
void FOnlineSubsystemUtils::GetPIELogins(TArray<FOnlineAccountCredentials> & Logins)
```

AST · строки 188–211

```
190 Вызывает check(UObjectInitialized())
191 Объявляет — const UOnlinePIESettings* OnlinePIESettings = GetDefault<UOnlinePIESettings>();
192 Если (OnlinePIESettings->Logins.Num() > 0)
194   Вызывает Logins.Empty(OnlinePIESettings->Logins.Num())
195   Перебор — for (const FOnlineAccountStoredCredentials& Login : OnlinePIESettings->Logins)
197     Если (Login.IsValid())
199       Вызывает Logins.Emplace(Login.Type, Login.Id, Login.Token)
203 Если (Logins.IsEmpty())
205   Объявляет — FOnlineAccountCredentials LoginParameters;
206   Если (HasAuthCommandLine(LoginParameters))
208     Вызывает Logins.Emplace(MoveTemp(LoginParameters))
```

<a id="sym-559045"></a>

## FOnlineSubsystemUtils::Init

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 217 · function

```
void FOnlineSubsystemUtils::Init()
```

AST · строки 217–221

```
219 Вызывает FOnlineSubsystemDelegates::OnOnlineSubsystemCreated.AddRaw(this, &FOnlineSubsystemUtils::OnOnlineSubsystemCreated)
220 Вызывает CreateNameHashes()
```

<a id="sym-559046"></a>

## FOnlineSubsystemUtils::CreateNameHashes

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 223 · function

```
void FOnlineSubsystemUtils::CreateNameHashes()
```

AST · строки 223–260

```
225 Объявляет — int32 HashId = 1;
226 Операция — #define CREATE_HASH(MacroName) \ { \ uint8 Hash = static_cast<uint8>(HashId); \ SubsystemNameToHash.Add(MacroName, Hash); \ HashToSubsystemName.Add(Hash, MacroName); \ HashId++; \ }
233 Вызывает CREATE_HASH(NULL_SUBSYSTEM)
234 Вызывает CREATE_HASH(MCP_SUBSYSTEM)
235 Вызывает CREATE_HASH(STEAM_SUBSYSTEM)
236 Вызывает CREATE_HASH(PS4_SUBSYSTEM)
237 Вызывает CREATE_HASH(GOOGLE_SUBSYSTEM)
238 Вызывает CREATE_HASH(GOOGLEPLAY_SUBSYSTEM)
239 Вызывает CREATE_HASH(FACEBOOK_SUBSYSTEM)
240 Вызывает CREATE_HASH(IOS_SUBSYSTEM)
241 Вызывает CREATE_HASH(APPLE_SUBSYSTEM)
242 Вызывает CREATE_HASH(TENCENT_SUBSYSTEM)
243 Вызывает CREATE_HASH(NINTENDO_SUBSYSTEM)
244 Вызывает CREATE_HASH(AMAZON_SUBSYSTEM)
245 Вызывает CREATE_HASH(GAMECIRCLE_SUBSYSTEM)
246 Вызывает CREATE_HASH(THUNDERHEAD_SUBSYSTEM)
247 Вызывает CREATE_HASH(ONESTORE_SUBSYSTEM)
249 Вызывает CREATE_HASH(PS4SERVER_SUBSYSTEM)
251 Операция — #undef CREATE_HASH
253 Вызывает ensure(SubsystemNameToHash.Num() == (HashId - 1))
254 Вызывает ensure(HashToSubsystemName.Num() == (HashId - 1))
259 Вызывает check(HashId < 30)
```

<a id="sym-559047"></a>

## FOnlineSubsystemUtilsModule::FOnlineSubsystemUtilsModule

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 278 · function

```
FOnlineSubsystemUtilsModule::FOnlineSubsystemUtilsModule()
```

AST · строки 278–280

```
279 Пустое тело функции.
```

<a id="sym-559048"></a>

## FOnlineSubsystemUtilsModule::~FOnlineSubsystemUtilsModule

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 282 · function

```
FOnlineSubsystemUtilsModule::~FOnlineSubsystemUtilsModule()
```

AST · строки 282–284

```
283 Пустое тело функции.
```

<a id="sym-559049"></a>

## FOnlineSubsystemUtilsModule::StartupModule

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 286 · function

```
void FOnlineSubsystemUtilsModule::StartupModule()
```

AST · строки 286–295

```
288 Объявляет — TUniquePtr<FOnlineSubsystemUtils> TempUtils = MakeUnique<FOnlineSubsystemUtils>();
289 Вызывает TempUtils->Init()
290 Записывает в SubsystemUtils значение MoveTemp(TempUtils)
292 Объявляет — TUniquePtr<UE::Online::FOnlineServicesEngineUtils> TempServicesUtils = MakeUnique<UE::Online::FOnlineServicesEngineUtils>();
293 Вызывает TempServicesUtils->Init()
294 Записывает в OnlineServicesUtils значение MoveTemp(TempServicesUtils)
```

<a id="sym-559050"></a>

## FOnlineSubsystemUtilsModule::ShutdownModule

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 297 · function

```
void FOnlineSubsystemUtilsModule::ShutdownModule()
```

AST · строки 297–301

```
299 Вызывает SubsystemUtils.Reset()
300 Вызывает OnlineServicesUtils.Reset()
```

<a id="sym-559051"></a>

## IOnlineSubsystemUtils::IsOnlinePIEEnabledStatic

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtilsModule.cpp, строка 304 · function

```
bool IOnlineSubsystemUtils::IsOnlinePIEEnabledStatic()
```

AST · строки 304–329

```
306 Если (UObjectInitialized())
308   Если (IOnlineSubsystemUtils* OnlineUtils = Online::GetUtils())
310     Возвращает OnlineUtils->IsOnlinePIEEnabled()
315 Объявляет — bool bOnlinePIEEnabled = false;
316 Вызывает GConfig->GetBool(TEXT("/Script/OnlineSubsystemUtils.OnlinePIESettings"), TEXT("bOnlinePIEEnabled"), bOnlinePIEEnabled, GEditorPerProjectIni)
318 Если (bOnlinePIEEnabled)
320   Объявляет — TArray<FString> PIELogins;
321   Вызывает GConfig->GetArray(TEXT("/Script/OnlineSubsystemUtils.OnlinePIESettings"), TEXT("Logins"), PIELogins, GEditorPerProjectIni)
322   Если (PIELogins.Num() == 0)
324     Записывает в bOnlinePIEEnabled значение false
328 Возвращает bOnlinePIEEnabled || HasAuthCommandLineStatic()
```

<a id="sym-559052"></a>

## __anond624ebc40111::IsRPCInitiatorValid

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 58 · function

```
bool __anond624ebc40111::IsRPCInitiatorValid(const FUniqueNetIdRepl & BeaconOwner,const FUniqueNetIdRepl & RequestPartyLeader)
```

AST · строки 58–63

```
60 Объявляет — const bool bInitiatorValidationEnabled = BeaconConsoleVariables::CVarRequireInitiatorIsPartyLeader.GetValueOnGameThread();
61 Объявляет — const bool bInitiatorIsValid = bInitiatorValidationEnabled ? (RequestPartyLeader.IsValid() && RequestPartyLeader == BeaconOwner) : true;
62 Возвращает bInitiatorIsValid
```

<a id="sym-559053"></a>

## APartyBeaconClient::APartyBeaconClient

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 69 · function

```
APartyBeaconClient::APartyBeaconClient(const FObjectInitializer & ObjectInitializer)
```

AST · строки 69–75

```
69 Инициализирует — : Super(ObjectInitializer), RequestType(EClientRequestType::NonePending), bPendingReservationSent(false), bCancelReservation(false)
74 Пустое тело функции.
```

<a id="sym-559054"></a>

## APartyBeaconClient::BeginDestroy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 77 · function

```
void APartyBeaconClient::BeginDestroy()
```

AST · строки 77–81

```
79 Вызывает ClearTimers(true)
80 Вызывает Super::BeginDestroy()
```

<a id="sym-559055"></a>

## APartyBeaconClient::ClearTimers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 83 · function

```
void APartyBeaconClient::ClearTimers(bool bCallFailSafeIfNeeded)
```

AST · строки 83–140

```
85 Если (bCallFailSafeIfNeeded && CancelRPCFailsafe.IsValid())
88   Вызывает UE_LOGF(LogBeacon, Verbose, "Clearing timers with cancel reservation in flight.  Calling Failsafe.")
90   Объявляет — UWorld* World = GetWorld();
91   Если (World)
93     Объявляет — FTimerManager& TM = World->GetTimerManager();
94     Вызывает TM.ClearTimer(CancelRPCFailsafe)
96   Вызывает OnCancelledFailsafe()
99 Объявляет — UWorld* World = GetWorld();
100 Если (World)
102   Если (PendingResponseTimerHandle.IsValid())
104     Вызывает UE_LOGF(LogPartyBeacon, Verbose, "ClearTimers: Pending reservation response cleared.")
107   Если (PendingCancelResponseTimerHandle.IsValid())
109     Вызывает UE_LOGF(LogPartyBeacon, Verbose, "ClearTimers: Pending cancel response cleared.")
112   Если (PendingReservationUpdateTimerHandle.IsValid())
114     Вызывает UE_LOGF(LogPartyBeacon, Verbose, "ClearTimers: Pending reservation update cleared.")
117   Если (PendingReservationFullTimerHandle.IsValid())
119     Вызывает UE_LOGF(LogPartyBeacon, Verbose, "ClearTimers: Pending reservation full cleared.")
122   Если (CancelRPCFailsafe.IsValid())
124     Вызывает UE_LOGF(LogPartyBeacon, Verbose, "ClearTimers: Cancel failsafe cleared.")
127   Объявляет — FTimerManager& TM = World->GetTimerManager();
128   Вызывает TM.ClearTimer(PendingResponseTimerHandle)
129   Вызывает TM.ClearTimer(PendingCancelResponseTimerHandle)
130   Вызывает TM.ClearTimer(PendingReservationUpdateTimerHandle)
131   Вызывает TM.ClearTimer(PendingReservationFullTimerHandle)
132   Вызывает TM.ClearTimer(CancelRPCFailsafe)
134   Вызывает PendingResponseTimerHandle.Invalidate()
135   Вызывает PendingCancelResponseTimerHandle.Invalidate()
136   Вызывает PendingReservationUpdateTimerHandle.Invalidate()
137   Вызывает PendingReservationFullTimerHandle.Invalidate()
138   Вызывает CancelRPCFailsafe.Invalidate()
```

<a id="sym-559056"></a>

## APartyBeaconClient::RequestReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 142 · function

```
bool APartyBeaconClient::RequestReservation(const FString & ConnectInfoStr,const FString & InSessionId,const FUniqueNetIdRepl & RequestingPartyLeader,const TArray<FPlayerReservation> & PartyMembers)
```

AST · строки 142–170

```
144 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PartyBeaconClient_RequestReservation_FourParams)
146 Объявляет — bool bSuccess = false;
148 Объявляет — FURL ConnectURL(NULL, *ConnectInfoStr, TRAVEL_Absolute);
149 Если (InitClient(ConnectURL))
151   Записывает в DestSessionId значение InSessionId
152   Записывает в PendingReservation.PartyLeader значение RequestingPartyLeader
153   Записывает в PendingReservation.PartyMembers значение PartyMembers
154   Записывает в bPendingReservationSent значение false
155   Записывает в RequestType значение EClientRequestType::ExistingSessionReservation
156   Записывает в bSuccess значение true
158 Иначе
160   Вызывает UE_LOGF(LogPartyBeacon, Warning, "RequestReservation: Failure to init client beacon with %ls.", *ConnectURL.ToString())
161   Записывает в RequestType значение EClientRequestType::NonePending
164 Если (!bSuccess)
166   Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::InitFailure, TEXTVIEW("beacon_party_init_failure"))
169 Возвращает bSuccess
```

<a id="sym-559057"></a>

## APartyBeaconClient::RequestReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 172 · function

```
bool APartyBeaconClient::RequestReservation(const FOnlineSessionSearchResult & DesiredHost,const FUniqueNetIdRepl & RequestingPartyLeader,const TArray<FPlayerReservation> & PartyMembers)
```

AST · строки 172–200

```
174 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PartyBeaconClient_RequestReservation_ThreeParams)
176 Если (DesiredHost.IsValid())
178   Объявляет — UWorld* World = GetWorld();
180   Объявляет — IOnlineSubsystem* OnlineSub = Online::GetSubsystem(World);
181   Если (OnlineSub)
183     Объявляет — IOnlineSessionPtr SessionInt = OnlineSub->GetSessionInterface();
184     Если (SessionInt.IsValid())
186       Объявляет — FString ConnectInfo;
187       Если (SessionInt->GetResolvedConnectString(DesiredHost, NAME_BeaconPort, ConnectInfo))
189         Объявляет — FString SessionId = DesiredHost.Session.SessionInfo->GetSessionId().ToString();
190         Возвращает RequestReservation(ConnectInfo, SessionId, RequestingPartyLeader, PartyMembers)
197 Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::ApplicationError, TEXTVIEW("beacon_party_request_reservation_failure"))
199 Возвращает false
```

<a id="sym-559058"></a>

## APartyBeaconClient::RequestReservationUpdate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 202 · function

```
bool APartyBeaconClient::RequestReservationUpdate(const FUniqueNetIdRepl & RequestingPartyLeader,const TArray<FPlayerReservation> & PlayersToModify,bool bRemovePlayers)
```

AST · строки 202–220

```
204 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PartyBeaconClient_RequestReservationUpdate_ThreeParams)
206 Объявляет — bool bWasStarted = false;
208 Объявляет — EBeaconConnectionState MyConnectionState = GetConnectionState();
209 Если (ensure(MyConnectionState == EBeaconConnectionState::Open))
211   Записывает в RequestType значение bRemovePlayers ? EClientRequestType::ReservationRemoveMembers : EClientRequestType::ReservationUpdate
212   Записывает в PendingReservation.PartyLeader значение RequestingPartyLeader
213   Записывает в PendingReservation.PartyMembers значение PlayersToModify
214   Вызывает ServerUpdateReservationRequest(DestSessionId, PendingReservation)
215   Записывает в bPendingReservationSent значение true
216   Записывает в bWasStarted значение true
219 Возвращает bWasStarted
```

<a id="sym-559059"></a>

## APartyBeaconClient::RequestReservationUpdate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 222 · function

```
bool APartyBeaconClient::RequestReservationUpdate(const FString & ConnectInfoStr,const FString & InSessionId,const FUniqueNetIdRepl & RequestingPartyLeader,const TArray<FPlayerReservation> & PlayersToModify,bool bRemovePlayers)
```

AST · строки 222–252

```
224 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PartyBeaconClient_RequestReservationUpdate_FiveParams)
226 Объявляет — bool bWasStarted = false;
228 Если (!ConnectInfoStr.IsEmpty() && !InSessionId.IsEmpty())
230   Объявляет — EBeaconConnectionState MyConnectionState = GetConnectionState();
231   Если (MyConnectionState != EBeaconConnectionState::Open)
234     Записывает в bWasStarted значение RequestReservation(ConnectInfoStr, InSessionId, RequestingPartyLeader, PlayersToModify)
235     Если (bWasStarted)
238       Записывает в RequestType значение bRemovePlayers ? EClientRequestType::ReservationRemoveMembers : EClientRequestType::ReservationUpdate
241   Иначе
243     Записывает в bWasStarted значение RequestReservationUpdate(RequestingPartyLeader, PlayersToModify, bRemovePlayers)
246 Иначе
248   Вызывает UE_LOGF(LogPartyBeacon, Warning, "APartyBeaconClient::RequestReservationUpdate: Missing ConnectInfoStr ('%ls') or SessionId ('%ls').", *ConnectInfoStr, *InSessionId)
251 Возвращает bWasStarted
```

<a id="sym-559060"></a>

## APartyBeaconClient::RequestReservationUpdate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 254 · function

```
bool APartyBeaconClient::RequestReservationUpdate(const FOnlineSessionSearchResult & DesiredHost,const FUniqueNetIdRepl & RequestingPartyLeader,const TArray<FPlayerReservation> & PlayersToModify,bool bRemovePlayers)
```

AST · строки 254–277

```
256 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PartyBeaconClient_RequestReservationUpdate_FourParams)
258 Объявляет — bool bWasStarted = false;
260 Объявляет — EBeaconConnectionState MyConnectionState = GetConnectionState();
261 Если (MyConnectionState != EBeaconConnectionState::Open)
264   Записывает в bWasStarted значение RequestReservation(DesiredHost, RequestingPartyLeader, PlayersToModify)
265   Если (bWasStarted)
268     Записывает в RequestType значение bRemovePlayers ? EClientRequestType::ReservationRemoveMembers : EClientRequestType::ReservationUpdate
271 Иначе
273   Вызывает RequestReservationUpdate(RequestingPartyLeader, PlayersToModify, bRemovePlayers)
276 Возвращает bWasStarted
```

<a id="sym-559061"></a>

## APartyBeaconClient::RequestAddOrUpdateReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 279 · function

```
bool APartyBeaconClient::RequestAddOrUpdateReservation(const FString & ConnectInfoStr,const FString & InSessionId,const FUniqueNetIdRepl & RequestingPartyLeader,const TArray<FPlayerReservation> & PartyMembers)
```

AST · строки 279–305

```
281 Объявляет — bool bSuccess = false;
283 Объявляет — FURL ConnectURL(NULL, *ConnectInfoStr, TRAVEL_Absolute);
284 Если (InitClient(ConnectURL))
286   Записывает в DestSessionId значение InSessionId
287   Записывает в PendingReservation.PartyLeader значение RequestingPartyLeader
288   Записывает в PendingReservation.PartyMembers значение PartyMembers
289   Записывает в bPendingReservationSent значение false
290   Записывает в RequestType значение EClientRequestType::AddOrUpdateReservation
291   Записывает в bSuccess значение true
293 Иначе
295   Вызывает UE_LOGF(LogPartyBeacon, Warning, "%ls - Failure to init client beacon with %ls.", ANSI_TO_TCHAR(__FUNCTION__ ), *ConnectURL.ToString())
296   Записывает в RequestType значение EClientRequestType::NonePending
299 Если (!bSuccess)
301   Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::ApplicationError, TEXTVIEW("beacon_party_update_reservation_failure"))
304 Возвращает bSuccess
```

<a id="sym-559062"></a>

## APartyBeaconClient::CancelReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 307 · function

```
void APartyBeaconClient::CancelReservation()
```

AST · строки 307–340

```
309 Если (ensure(PendingReservation.PartyLeader.IsValid()))
311   Записывает в bCancelReservation значение true
314   Вызывает ClearTimers(false)
316   Если (bPendingReservationSent)
318     Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Sending cancel reservation request.")
319     Вызывает ServerCancelReservationRequest(PendingReservation.PartyLeader)
322     Объявляет — FTimerDelegate TimerDelegate;
323     Вызывает TimerDelegate.BindUObject(this, &ThisClass::OnCancelledFailsafe)
325     Объявляет — UWorld* World = GetWorld();
326     Вызывает check(World)
327     Вызывает World->GetTimerManager().SetTimer(CancelRPCFailsafe, TimerDelegate, CANCEL_FAILSAFE, false)
329   Иначе
331     Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Reservation request never sent, no need to send cancelation request.")
332     Вызывает OnCancelledComplete()
335 Иначе
337   Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Unable to cancel reservation request with invalid party leader.")
338   Вызывает OnCancelledComplete()
```

<a id="sym-559063"></a>

## APartyBeaconClient::OnConnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 342 · function

```
void APartyBeaconClient::OnConnected()
```

AST · строки 342–381

```
344 Если (!bCancelReservation)
346   Если (RequestType == EClientRequestType::AddOrUpdateReservation)
348     Вызывает UE_LOGF(LogPartyBeacon, Verbose, "%ls - Party beacon connection established, sending add or update reservation request.", ANSI_TO_TCHAR(__FUNCTION__))
349     Вызывает ServerAddOrUpdateReservationRequest(DestSessionId, PendingReservation)
350     Записывает в bPendingReservationSent значение true
352   Иначе
352     Если (RequestType == EClientRequestType::ExistingSessionReservation)
354       Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Party beacon connection established, sending join reservation request.")
355       Вызывает ServerReservationRequest(DestSessionId, PendingReservation)
356       Записывает в bPendingReservationSent значение true
358     Иначе
358       Если (RequestType == EClientRequestType::ReservationUpdate)
360         Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Party beacon connection established, sending reservation update request.")
361         Вызывает ServerUpdateReservationRequest(DestSessionId, PendingReservation)
362         Записывает в bPendingReservationSent значение true
364       Иначе
364         Если (RequestType == EClientRequestType::ReservationRemoveMembers)
366           Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Party beacon connection established, sending reservation update request to remove player.")
367           Вызывает ServerRemoveMemberFromReservationRequest(DestSessionId, PendingReservation)
368           Записывает в bPendingReservationSent значение true
370         Иначе
372           Вызывает UE_LOGF(LogPartyBeacon, Warning, "Failed to handle reservation request type %ls", ToString(RequestType))
373           Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::TransportError, TEXTVIEW("beacon_party_reservation_failure"))
376 Иначе
378   Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Reservation request previously canceled, nothing sent.")
379   Вызывает OnCancelledComplete()
```

<a id="sym-559064"></a>

## APartyBeaconClient::OnCancelledFailsafe

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 383 · function

```
void APartyBeaconClient::OnCancelledFailsafe()
```

Передаёт управление ClientCancelReservationResponse_Implementation с аргументами EPartyReservationResult::ReservationRequestCanceled. Сам вызов записан как отдельная инструкция.

AST · строки 383–386

```
385 Вызывает ClientCancelReservationResponse_Implementation(EPartyReservationResult::ReservationRequestCanceled)
```

<a id="sym-559065"></a>

## APartyBeaconClient::OnCancelledComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 388 · function

```
void APartyBeaconClient::OnCancelledComplete()
```

AST · строки 388–393

```
390 Вызывает ReservationRequestComplete.ExecuteIfBound(EPartyReservationResult::ReservationRequestCanceled)
391 Записывает в RequestType значение EClientRequestType::NonePending
392 Записывает в bCancelReservation значение false
```

<a id="sym-559066"></a>

## APartyBeaconClient::OnFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 395 · function

```
void APartyBeaconClient::OnFailure()
```

AST · строки 395–400

```
397 Вызывает ClearTimers(true)
398 Записывает в RequestType значение EClientRequestType::NonePending
399 Вызывает Super::OnFailure()
```

<a id="sym-559067"></a>

## APartyBeaconClient::ServerReservationRequest_Validate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 404 · function

```
bool APartyBeaconClient::ServerReservationRequest_Validate(const FString & SessionId,const FPartyReservation & Reservation)
```

AST · строки 404–409

```
406 Объявляет — const bool bInitiatorIsValid = IsRPCInitiatorValid(GetUniqueId(), Reservation.PartyLeader);
407 Объявляет — const bool bRequestValid = bInitiatorIsValid && !SessionId.IsEmpty() && Reservation.PartyLeader.IsValid() && Reservation.PartyMembers.Num() > 0;
408 Возвращает bRequestValid
```

<a id="sym-559068"></a>

## APartyBeaconClient::ServerReservationRequest_Implementation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 411 · function

```
void APartyBeaconClient::ServerReservationRequest_Implementation(const FString & SessionId,const FPartyReservation & Reservation)
```

AST · строки 411–420

```
413 Объявляет — APartyBeaconHost* BeaconHost = Cast<APartyBeaconHost>(GetBeaconOwner());
414 Если (BeaconHost)
416   Записывает в PendingReservation значение Reservation
417   Записывает в RequestType значение EClientRequestType::ExistingSessionReservation
418   Вызывает BeaconHost->ProcessReservationRequest(this, SessionId, Reservation)
```

<a id="sym-559069"></a>

## APartyBeaconClient::ServerUpdateReservationRequest_Validate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 422 · function

```
bool APartyBeaconClient::ServerUpdateReservationRequest_Validate(const FString & SessionId,const FPartyReservation & ReservationUpdate)
```

AST · строки 422–427

```
424 Объявляет — const bool bInitiatorIsValid = IsRPCInitiatorValid(GetUniqueId(), ReservationUpdate.PartyLeader);
425 Объявляет — const bool bRequestValid = bInitiatorIsValid && !SessionId.IsEmpty() && ReservationUpdate.PartyLeader.IsValid() && ReservationUpdate.PartyMembers.Num() > 0;
426 Возвращает bRequestValid
```

<a id="sym-559070"></a>

## APartyBeaconClient::ServerUpdateReservationRequest_Implementation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 429 · function

```
void APartyBeaconClient::ServerUpdateReservationRequest_Implementation(const FString & SessionId,const FPartyReservation & ReservationUpdate)
```

AST · строки 429–438

```
431 Объявляет — APartyBeaconHost* BeaconHost = Cast<APartyBeaconHost>(GetBeaconOwner());
432 Если (BeaconHost)
434   Записывает в PendingReservation значение ReservationUpdate
435   Записывает в RequestType значение EClientRequestType::ReservationUpdate
436   Вызывает BeaconHost->ProcessReservationUpdateRequest(this, SessionId, ReservationUpdate, false)
```

<a id="sym-559071"></a>

## APartyBeaconClient::ServerAddOrUpdateReservationRequest_Validate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 440 · function

```
bool APartyBeaconClient::ServerAddOrUpdateReservationRequest_Validate(const FString & SessionId,const FPartyReservation & Reservation)
```

AST · строки 440–445

```
442 Объявляет — const bool bInitiatorIsValid = IsRPCInitiatorValid(GetUniqueId(), Reservation.PartyLeader);
443 Объявляет — const bool bRequestValid = bInitiatorIsValid && !SessionId.IsEmpty() && Reservation.PartyLeader.IsValid() && Reservation.PartyMembers.Num() > 0;
444 Возвращает bRequestValid
```

<a id="sym-559072"></a>

## APartyBeaconClient::ServerAddOrUpdateReservationRequest_Implementation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 447 · function

```
void APartyBeaconClient::ServerAddOrUpdateReservationRequest_Implementation(const FString & SessionId,const FPartyReservation & Reservation)
```

AST · строки 447–455

```
449 Если (APartyBeaconHost* BeaconHost = Cast<APartyBeaconHost>(GetBeaconOwner()))
451   Записывает в PendingReservation значение Reservation
452   Записывает в RequestType значение EClientRequestType::ExistingSessionReservation
453   Вызывает BeaconHost->ProcessReservationAddOrUpdateRequest(this, SessionId, Reservation)
```

<a id="sym-559073"></a>

## APartyBeaconClient::ServerRemoveMemberFromReservationRequest_Validate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 457 · function

```
bool APartyBeaconClient::ServerRemoveMemberFromReservationRequest_Validate(const FString & SessionId,const FPartyReservation & ReservationUpdate)
```

AST · строки 457–462

```
459 Объявляет — const bool bInitiatorIsValid = IsRPCInitiatorValid(GetUniqueId(), ReservationUpdate.PartyLeader);
460 Объявляет — const bool bRequestValid = bInitiatorIsValid && !SessionId.IsEmpty() && ReservationUpdate.PartyLeader.IsValid() && ReservationUpdate.PartyMembers.Num() > 0;
461 Возвращает bRequestValid
```

<a id="sym-559074"></a>

## APartyBeaconClient::ServerRemoveMemberFromReservationRequest_Implementation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 464 · function

```
void APartyBeaconClient::ServerRemoveMemberFromReservationRequest_Implementation(const FString & SessionId,const FPartyReservation & ReservationUpdate)
```

AST · строки 464–473

```
466 Объявляет — APartyBeaconHost* BeaconHost = Cast<APartyBeaconHost>(GetBeaconOwner());
467 Если (BeaconHost)
469   Записывает в PendingReservation значение ReservationUpdate
470   Записывает в RequestType значение EClientRequestType::ReservationRemoveMembers
471   Вызывает BeaconHost->ProcessReservationUpdateRequest(this, SessionId, ReservationUpdate, true)
```

<a id="sym-559075"></a>

## APartyBeaconClient::ServerCancelReservationRequest_Validate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 475 · function

```
bool APartyBeaconClient::ServerCancelReservationRequest_Validate(const FUniqueNetIdRepl & PartyLeader)
```

AST · строки 475–480

```
477 Объявляет — const bool bInitiatorIsValid = IsRPCInitiatorValid(GetUniqueId(), PartyLeader);
478 Объявляет — const bool bRequestValid = bInitiatorIsValid && PartyLeader.IsValid();
479 Возвращает bRequestValid
```

<a id="sym-559076"></a>

## APartyBeaconClient::ServerCancelReservationRequest_Implementation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 482 · function

```
void APartyBeaconClient::ServerCancelReservationRequest_Implementation(const FUniqueNetIdRepl & PartyLeader)
```

AST · строки 482–490

```
484 Объявляет — APartyBeaconHost* BeaconHost = Cast<APartyBeaconHost>(GetBeaconOwner());
485 Если (BeaconHost)
487   Записывает в bCancelReservation значение true
488   Вызывает BeaconHost->ProcessCancelReservationRequest(this, PartyLeader)
```

<a id="sym-559077"></a>

## APartyBeaconClient::ClientReservationResponse_Implementation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 492 · function

```
void APartyBeaconClient::ClientReservationResponse_Implementation(EPartyReservationResult::Type ReservationResponse)
```

AST · строки 492–523

```
494 Если (!bCancelReservation)
496   Ветка препроцессора — #if !UE_BUILD_SHIPPING
497     Объявляет — const float Rate = BeaconConsoleVariables::CVarDelayReservationResponse.GetValueOnGameThread();
498     Ветка препроцессора — #else
499       Объявляет — const float Rate = 0.0f;
501   Если (Rate > 0.0f)
503     Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Party beacon response received %ls, waiting %fs to notify", EPartyReservationResult::ToString(ReservationResponse), Rate)
505     Объявляет — FTimerDelegate TimerDelegate;
506     Вызывает TimerDelegate.BindLambda([this, ReservationResponse]() { ProcessReservationResponse(ReservationResponse); })
511     Записывает в PendingResponseTimerHandle значение DelayResponse(TimerDelegate, Rate)
513   Иначе
515     Вызывает ProcessReservationResponse(ReservationResponse)
518 Иначе
520   Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Party beacon response received %ls, ignored due to cancel in progress", EPartyReservationResult::ToString(ReservationResponse))
```

<a id="sym-559078"></a>

## APartyBeaconClient::ClientReservationResponse_Implementation::__anond624ebc40202

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 507 · function

```
APartyBeaconClient::ClientReservationResponse_Implementation::__anond624ebc40202()
```

Лямбда AST · строки 507–509

```
506 Захват лямбды — [this, ReservationResponse]
508 Вызывает ProcessReservationResponse(ReservationResponse)
```

<a id="sym-559079"></a>

## APartyBeaconClient::ProcessReservationResponse

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 527 · function

```
void APartyBeaconClient::ProcessReservationResponse(EPartyReservationResult::Type ReservationResponse)
```

AST · строки 527–540

```
529 Если (!bCancelReservation)
531   Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Party beacon response received %ls", EPartyReservationResult::ToString(ReservationResponse))
532   Вызывает ReservationRequestComplete.ExecuteIfBound(ReservationResponse)
533   Записывает в RequestType значение EClientRequestType::NonePending
535 Иначе
537   Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Party beacon response received %ls, ignored due to cancel in progress", EPartyReservationResult::ToString(ReservationResponse))
```

<a id="sym-559080"></a>

## APartyBeaconClient::ClientCancelReservationResponse_Implementation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 544 · function

```
void APartyBeaconClient::ClientCancelReservationResponse_Implementation(EPartyReservationResult::Type ReservationResponse)
```

AST · строки 544–571

```
546 Вызывает ensure(bCancelReservation)
549 Вызывает ClearTimers(false)
550 Ветка препроцессора — #if !UE_BUILD_SHIPPING
551   Объявляет — const float Rate = BeaconConsoleVariables::CVarDelayCancellationResponse.GetValueOnGameThread();
552   Ветка препроцессора — #else
553     Объявляет — const float Rate = 0.0f;
555 Если (Rate > 0.0f)
557   Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Party beacon cancellation response received %ls, waiting %fs to notify", EPartyReservationResult::ToString(ReservationResponse), Rate)
559   Объявляет — FTimerDelegate TimerDelegate;
560   Вызывает TimerDelegate.BindLambda([this, ReservationResponse]() { ProcessCancelReservationResponse(ReservationResponse); })
565   Записывает в PendingCancelResponseTimerHandle значение DelayResponse(TimerDelegate, Rate)
567 Иначе
569   Вызывает ProcessCancelReservationResponse(ReservationResponse)
```

<a id="sym-559081"></a>

## APartyBeaconClient::ClientCancelReservationResponse_Implementation::__anond624ebc40302

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 561 · function

```
APartyBeaconClient::ClientCancelReservationResponse_Implementation::__anond624ebc40302()
```

Лямбда AST · строки 561–563

```
560 Захват лямбды — [this, ReservationResponse]
562 Вызывает ProcessCancelReservationResponse(ReservationResponse)
```

<a id="sym-559082"></a>

## APartyBeaconClient::ProcessCancelReservationResponse

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 575 · function

```
void APartyBeaconClient::ProcessCancelReservationResponse(EPartyReservationResult::Type ReservationResponse)
```

AST · строки 575–581

```
577 Вызывает ensure(ReservationResponse == EPartyReservationResult::ReservationRequestCanceled || ReservationResponse == EPartyReservationResult::ReservationNotFound)
578 Вызывает ensure(bCancelReservation)
580 Вызывает OnCancelledComplete()
```

<a id="sym-559083"></a>

## APartyBeaconClient::ClientSendReservationUpdates_Implementation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 585 · function

```
void APartyBeaconClient::ClientSendReservationUpdates_Implementation(int32 NumRemainingReservations)
```

AST · строки 585–611

```
587 Если (!bCancelReservation)
589   Ветка препроцессора — #if !UE_BUILD_SHIPPING
590     Объявляет — const float Rate = BeaconConsoleVariables::CVarDelayUpdateResponse.GetValueOnGameThread();
591     Ветка препроцессора — #else
592       Объявляет — const float Rate = 0.0f;
594   Если (Rate > 0.0f)
596     Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Party beacon reservations remaining %d, waiting %fs to notify", NumRemainingReservations, Rate)
598     Объявляет — FTimerDelegate TimerDelegate;
599     Вызывает TimerDelegate.BindLambda([this, NumRemainingReservations]() { ProcessReservationUpdate(NumRemainingReservations); })
604     Записывает в PendingReservationUpdateTimerHandle значение DelayResponse(TimerDelegate, Rate)
606   Иначе
608     Вызывает ProcessReservationUpdate(NumRemainingReservations)
```

<a id="sym-559084"></a>

## APartyBeaconClient::ClientSendReservationUpdates_Implementation::__anond624ebc40402

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 600 · function

```
APartyBeaconClient::ClientSendReservationUpdates_Implementation::__anond624ebc40402()
```

Лямбда AST · строки 600–602

```
599 Захват лямбды — [this, NumRemainingReservations]
601 Вызывает ProcessReservationUpdate(NumRemainingReservations)
```

<a id="sym-559085"></a>

## APartyBeaconClient::ProcessReservationUpdate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 615 · function

```
void APartyBeaconClient::ProcessReservationUpdate(int32 NumRemainingReservations)
```

AST · строки 615–619

```
617 Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Party beacon reservations remaining %d", NumRemainingReservations)
618 Вызывает ReservationCountUpdate.ExecuteIfBound(NumRemainingReservations)
```

<a id="sym-559086"></a>

## APartyBeaconClient::ClientSendReservationFull_Implementation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 623 · function

```
void APartyBeaconClient::ClientSendReservationFull_Implementation()
```

AST · строки 623–649

```
625 Если (!bCancelReservation)
627   Ветка препроцессора — #if !UE_BUILD_SHIPPING
628     Объявляет — const float Rate = BeaconConsoleVariables::CVarDelayFullResponse.GetValueOnGameThread();
629     Ветка препроцессора — #else
630       Объявляет — const float Rate = 0.0f;
632   Если (Rate > 0.0f)
634     Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Party beacon reservations full, waiting %fs to notify", Rate)
636     Объявляет — FTimerDelegate TimerDelegate;
637     Вызывает TimerDelegate.BindLambda([this]() { ProcessReservationFull(); })
642     Записывает в PendingReservationFullTimerHandle значение DelayResponse(TimerDelegate, Rate)
644   Иначе
646     Вызывает ProcessReservationFull()
```

<a id="sym-559087"></a>

## APartyBeaconClient::ClientSendReservationFull_Implementation::__anond624ebc40502

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 638 · function

```
APartyBeaconClient::ClientSendReservationFull_Implementation::__anond624ebc40502()
```

Лямбда AST · строки 638–640

```
637 Захват лямбды — [this]
639 Вызывает ProcessReservationFull()
```

<a id="sym-559088"></a>

## APartyBeaconClient::ProcessReservationFull

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 653 · function

```
void APartyBeaconClient::ProcessReservationFull()
```

AST · строки 653–657

```
655 Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Party beacon reservations full")
656 Вызывает ReservationFull.ExecuteIfBound()
```

<a id="sym-559089"></a>

## APartyBeaconClient::DelayResponse

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconClient.cpp, строка 659 · function

```
FTimerHandle APartyBeaconClient::DelayResponse(FTimerDelegate & Delegate,float Delay)
```

AST · строки 659–670

```
661 Объявляет — FTimerHandle TimerHandle;
663 Объявляет — UWorld* World = GetWorld();
664 Если (ensure(World != nullptr))
666   Вызывает World->GetTimerManager().SetTimer(TimerHandle, Delegate, Delay, false)
669 Возвращает TimerHandle
```

<a id="sym-559090"></a>

## APartyBeaconHost::APartyBeaconHost

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 24 · function

```
APartyBeaconHost::APartyBeaconHost(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–36

```
24 Инициализирует — : Super(ObjectInitializer), State(NULL), bLogoutOnSessionTimeout(true), bIsValidationStrRequired(true)
30 Записывает в ClientBeaconActorClass значение APartyBeaconClient::StaticClass()
31 Записывает в BeaconTypeName значение ClientBeaconActorClass->GetName()
33 Записывает в PrimaryActorTick.bCanEverTick значение true
34 Записывает в PrimaryActorTick.bAllowTickOnDedicatedServer значение true
35 Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
```

<a id="sym-559091"></a>

## APartyBeaconHost::PostInitProperties

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 38 · function

```
void APartyBeaconHost::PostInitProperties()
```

AST · строки 38–45

```
40 Вызывает Super::PostInitProperties()
41 Ветка препроцессора — #if !UE_BUILD_SHIPPING
43   Записывает в bLogoutOnSessionTimeout значение FParse::Param(FCommandLine::Get(), TEXT("NoTimeouts")) ? false : true
```

<a id="sym-559092"></a>

## APartyBeaconHost::InitHostBeacon

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 47 · function

```
bool APartyBeaconHost::InitHostBeacon(int32 InTeamCount,int32 InTeamSize,int32 InMaxReservations,FName InSessionName,int32 InForceTeamNum,bool bInEnableRemovalRequests)
```

AST · строки 47–60

```
49 Вызывает UE_LOGF(LogPartyBeacon, Verbose, "InitHostBeacon TeamCount:%d TeamSize:%d MaxSize:%d", InTeamCount, InTeamSize, InMaxReservations)
50 Если (InMaxReservations > 0)
52   Записывает в State значение NewObject<UPartyBeaconState>(GetTransientPackage(), GetPartyBeaconHostClass())
53   Если (State->InitState(InTeamCount, InTeamSize, InMaxReservations, InSessionName, InForceTeamNum, bInEnableRemovalRequests))
55     Возвращает true
59 Возвращает false
```

<a id="sym-559093"></a>

## APartyBeaconHost::InitFromBeaconState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 62 · function

```
bool APartyBeaconHost::InitFromBeaconState(UPartyBeaconState * PrevState)
```

AST · строки 62–72

```
64 Если (!State && PrevState)
66   Вызывает UE_LOGF(LogPartyBeacon, Verbose, "InitFromBeaconState TeamCount:%d TeamSize:%d MaxSize:%d", PrevState->NumTeams, PrevState->NumPlayersPerTeam, PrevState->MaxReservations)
67   Записывает в State значение PrevState
68   Возвращает true
71 Возвращает false
```

<a id="sym-559094"></a>

## APartyBeaconHost::ReconfigureTeamAndPlayerCount

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 74 · function

```
bool APartyBeaconHost::ReconfigureTeamAndPlayerCount(int32 InNumTeams,int32 InNumPlayersPerTeam,int32 InNumReservations)
```

AST · строки 74–92

```
76 Объявляет — bool bSuccess = false;
77 Если (GetOwner() != NULL && State != NULL)
79   Записывает в bSuccess значение State->ReconfigureTeamAndPlayerCount(InNumTeams, InNumPlayersPerTeam, InNumReservations)
80   Вызывает UE_LOGF(LogPartyBeacon, Log, "Beacon (%ls) reconfiguring team and player count.", *GetBeaconType())
84 Иначе
86   Вызывает UE_LOGF(LogPartyBeacon, Warning, "Beacon (%ls) hasn't been initialized yet, can't change team and player count.", *GetBeaconType())
91 Возвращает bSuccess
```

<a id="sym-559095"></a>

## APartyBeaconHost::SetCompetitiveIntegrity

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 94 · function

```
void APartyBeaconHost::SetCompetitiveIntegrity(bool bNewCompetitiveIntegrity)
```

Передаёт управление State->SetCompetitiveIntegrity с аргументами bNewCompetitiveIntegrity. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает State->SetCompetitiveIntegrity(bNewCompetitiveIntegrity)
```

<a id="sym-559096"></a>

## APartyBeaconHost::SetTeamAssignmentMethod

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 99 · function

```
void APartyBeaconHost::SetTeamAssignmentMethod(FName NewAssignmentMethod)
```

AST · строки 99–109

```
101 Если (State)
103   Вызывает State->SetTeamAssignmentMethod(NewAssignmentMethod)
105 Иначе
107   Вызывает UE_LOGF(LogPartyBeacon, Warning, "SetTeamAssignmentMethod failed for beacon with no state!")
```

<a id="sym-559097"></a>

## APartyBeaconHost::IsPlayerActive

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 111 · function

```
bool APartyBeaconHost::IsPlayerActive(const FUniqueNetIdRepl & PlayerId) const
```

AST · строки 111–120

```
113 Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(GetWorld());
114 Если (SessionInt.IsValid())
116   Возвращает SessionInt->IsPlayerInSession(State->GetSessionName(), *PlayerId)
119 Возвращает false
```

<a id="sym-559098"></a>

## APartyBeaconHost::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 122 · function

```
void APartyBeaconHost::Tick(float DeltaTime)
```

AST · строки 122–269

```
124 Если (State)
126   Объявляет — UWorld* World = GetWorld();
127   Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(World);
129   Если (SessionInt.IsValid())
131     Объявляет — FName SessionName = State->GetSessionName();
132     Объявляет — TArray<FPartyReservation>& Reservations = State->GetReservations();
134     Объявляет — FNamedOnlineSession* Session = SessionInt->GetNamedSession(SessionName);
135     Если (Session)
137       Объявляет — TArray< FUniqueNetIdPtr > PlayersToLogout;
138       Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num(); ResIdx++)
140         Объявляет — FPartyReservation& PartyRes = Reservations[ResIdx];
143         Объявляет — bool bIsConnectedReservation = false;
144         Цикл — for (int32 ClientIdx = 0; ClientIdx < ClientActors.Num(); ClientIdx++)
146           Объявляет — APartyBeaconClient* Client = Cast<APartyBeaconClient>(ClientActors[ClientIdx]);
147           Если (Client)
149             Объявляет — const FPartyReservation& ClientRes = Client->GetPendingReservation();
150             Если (ClientRes.PartyLeader == PartyRes.PartyLeader)
152               Записывает в bIsConnectedReservation значение true
153               Выходит из ближайшего цикла или switch — break;
156           Иначе
158             Вызывает UE_LOGF(LogPartyBeacon, Error, "Missing PartyBeaconClient found in ClientActors array")
159             Вызывает ClientActors.RemoveAtSwap(ClientIdx)
160             Операция — ClientIdx--
165         Если (bIsConnectedReservation)
167           Цикл — for (int32 PlayerIdx = 0; PlayerIdx < PartyRes.PartyMembers.Num(); PlayerIdx++)
169             Объявляет — FPlayerReservation& PlayerEntry = PartyRes.PartyMembers[PlayerIdx];
170             Записывает в PlayerEntry.ElapsedTime значение 0.0f
174         Иначе
176           Цикл — for (int32 PlayerIdx = 0; PlayerIdx < PartyRes.PartyMembers.Num(); PlayerIdx++)
178             Объявляет — FPlayerReservation& PlayerEntry = PartyRes.PartyMembers[PlayerIdx];
181             Объявляет — const bool bIsSessionOwner = Session->OwningUserId.IsValid() && (*Session->OwningUserId == *PlayerEntry.UniqueId);
184             Если (IsPlayerActive(PlayerEntry.UniqueId) || // Never timeout the session owner bIsSessionOwner)
188               Объявляет — FUniqueNetIdMatcher PlayerMatch(*PlayerEntry.UniqueId);
189               Объявляет — int32 FoundIdx = State->PlayersPendingJoin.IndexOfByPredicate(PlayerMatch);
190               Если (FoundIdx != INDEX_NONE)
192                 Вызывает UE_LOGF(LogPartyBeacon, Display, "Beacon (%ls): pending player %ls found in session (%ls), removing.", *GetName(), *(PlayerEntry.UniqueId.ToDebugString()), *SessionName.ToString())
198                 Записывает в PlayerEntry.ElapsedTime значение 0.0f
200                 Вызывает State->PlayersPendingJoin.RemoveAtSwap(FoundIdx)
203             Иначе
206               Обновляет PlayerEntry.ElapsedTime операцией += с DeltaTime
208               Если (bLogoutOnSessionTimeout)
211                 Объявляет — FUniqueNetIdMatcher PlayerMatch(*PlayerEntry.UniqueId);
212                 Объявляет — const int32 FoundIdx = State->PlayersPendingJoin.IndexOfByPredicate(PlayerMatch);
213                 Объявляет — const bool bIsPlayerPendingJoin = FoundIdx != INDEX_NONE;
216                 Если ((bIsPlayerPendingJoin && PlayerEntry.ElapsedTime > TravelSessionTimeoutSecs) || (!bIsPlayerPendingJoin && PlayerEntry.ElapsedTime > GetSessionTimeoutSecs(PlayerEntry.UniqueId)))
219                   Вызывает PlayersToLogout.AddUnique(PlayerEntry.UniqueId.GetUniqueNetId())
227       Если (bLogoutOnSessionTimeout)
230         Цикл — for (int32 LogoutIdx = 0; LogoutIdx < PlayersToLogout.Num(); LogoutIdx++)
232           Объявляет — bool bFound = false;
233           Объявляет — const FUniqueNetIdPtr& UniqueId = PlayersToLogout[LogoutIdx];
234           Объявляет — float ElapsedSessionTime = 0.f;
235           Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num(); ResIdx++)
237             Объявляет — const FPartyReservation& PartyRes = Reservations[ResIdx];
238             Цикл — for (int32 PlayerIdx = 0; PlayerIdx < PartyRes.PartyMembers.Num(); PlayerIdx++)
240               Объявляет — const FPlayerReservation& PlayerEntry = PartyRes.PartyMembers[PlayerIdx];
241               Если (*PlayerEntry.UniqueId == *UniqueId)
243                 Записывает в ElapsedSessionTime значение PlayerEntry.ElapsedTime
244                 Записывает в bFound значение true
245                 Выходит из ближайшего цикла или switch — break;
249             Если (bFound)
251               Выходит из ближайшего цикла или switch — break;
255           Вызывает UE_LOGF(LogPartyBeacon, Display, "Beacon (%ls): pending player logout due to timeout for %ls, elapsed time = %0.3f, removing", *GetName(), *UniqueId->ToDebugString(), ElapsedSessionTime)
260           Вызывает State->PlayersPendingJoin.RemoveSingleSwap(UniqueId)
262           Объявляет — FUniqueNetIdRepl RemovedId(UniqueId);
263           Вызывает HandlePlayerLogout(RemovedId)
```

<a id="sym-559099"></a>

## APartyBeaconHost::GetNumPlayersOnTeam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 271 · function

```
int32 APartyBeaconHost::GetNumPlayersOnTeam(int32 TeamIdx) const
```

AST · строки 271–286

```
273 Объявляет — int32 Result = 0;
274 Если (GetOwner() != NULL && State != NULL)
276   Записывает в Result значение State->GetNumPlayersOnTeam(TeamIdx)
278 Иначе
280   Вызывает UE_LOGF(LogPartyBeacon, Warning, "Beacon (%ls) hasn't been initialized yet, can't get team player count.", *GetBeaconType())
285 Возвращает Result
```

<a id="sym-559100"></a>

## APartyBeaconHost::GetTeamForCurrentPlayer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 288 · function

```
int32 APartyBeaconHost::GetTeamForCurrentPlayer(const FUniqueNetId & PlayerId) const
```

AST · строки 288–304

```
290 Объявляет — int32 TeamNum = INDEX_NONE;
291 Если (PlayerId.IsValid())
293   Если (State)
295     Записывает в TeamNum значение State->GetTeamForCurrentPlayer(PlayerId)
298 Иначе
300   Вызывает UE_LOGF(LogPartyBeacon, Display, "Invalid player when attempting to find team assignment")
303 Возвращает TeamNum
```

<a id="sym-559101"></a>

## APartyBeaconHost::GetPlayersOnTeam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 306 · function

```
int32 APartyBeaconHost::GetPlayersOnTeam(int32 TeamIndex,TArray<FUniqueNetIdRepl> & TeamMembers) const
```

AST · строки 306–325

```
308 Если (State)
310   Если (TeamIndex < State->GetNumTeams())
312     Возвращает State->GetPlayersOnTeam(TeamIndex, TeamMembers)
314   Иначе
316     Вызывает UE_LOGF(LogPartyBeacon, Warning, "GetPlayersOnTeam: Invalid team index %d", TeamIndex)
319 Иначе
321   Вызывает UE_LOGF(LogPartyBeacon, Warning, "GetPlayersOnTeam failed for beacon with no state!")
324 Возвращает 0
```

<a id="sym-559102"></a>

## APartyBeaconHost::SendReservationUpdates

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 327 · function

```
void APartyBeaconHost::SendReservationUpdates()
```

AST · строки 327–361

```
329 Если (State && ClientActors.Num() > 0)
331   Объявляет — int32 NumRemaining = State->GetRemainingReservations();
332   Объявляет — int32 MaxReservations = State->GetMaxReservations();
333   Если (NumRemaining < MaxReservations)
335     Если (NumRemaining > 0)
337       Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Sending reservation update %d", NumRemaining)
338       Перебор — for (AOnlineBeaconClient* ClientActor : ClientActors)
340         Объявляет — APartyBeaconClient* PartyBeaconClient = Cast<APartyBeaconClient>(ClientActor);
341         Если (PartyBeaconClient)
343           Вызывает PartyBeaconClient->ClientSendReservationUpdates(NumRemaining)
347     Иначе
349       Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Sending reservation full")
350       Перебор — for (AOnlineBeaconClient* ClientActor : ClientActors)
352         Объявляет — APartyBeaconClient* PartyBeaconClient = Cast<APartyBeaconClient>(ClientActor);
353         Если (PartyBeaconClient)
355           Вызывает PartyBeaconClient->ClientSendReservationFull()
```

<a id="sym-559103"></a>

## APartyBeaconHost::PlayerRemoved

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 363 · function

```
void APartyBeaconHost::PlayerRemoved(const FPlayerReservation & RemovedPlayer)
```

AST · строки 363–386

```
365 Если (RemovedPlayer.UniqueId.IsValid())
367   Если (State)
369     Объявляет — FUniqueNetIdMatcher PlayerMatch(*RemovedPlayer.UniqueId);
370     Объявляет — int32 FoundIdx = State->PlayersPendingJoin.IndexOfByPredicate(PlayerMatch);
371     Если (FoundIdx != INDEX_NONE)
373       Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Beacon removing pending player %ls", *RemovedPlayer.UniqueId.ToDebugString())
374       Вызывает State->PlayersPendingJoin.Remove(RemovedPlayer.UniqueId.GetUniqueNetId())
377   Иначе
379     Вызывает UE_LOGF(LogPartyBeacon, Warning, "Beacon skipping PlayersPendingJoin for beacon with no state!")
382 Иначе
384   Вызывает UE_LOGF(LogPartyBeacon, Warning, "Beacon skipping PlayersPendingJoin for invalid player!")
```

<a id="sym-559104"></a>

## APartyBeaconHost::NewPlayerAdded

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 388 · function

```
void APartyBeaconHost::NewPlayerAdded(const FPlayerReservation & NewPlayer)
```

AST · строки 388–412

```
390 Если (NewPlayer.UniqueId.IsValid())
392   Если (State)
394     Объявляет — FUniqueNetIdMatcher PlayerMatch(*NewPlayer.UniqueId);
395     Объявляет — int32 FoundIdx = State->PlayersPendingJoin.IndexOfByPredicate(PlayerMatch);
396     Если (FoundIdx == INDEX_NONE)
398       Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Beacon adding pending player %ls", *NewPlayer.UniqueId.ToDebugString())
399       Вызывает State->PlayersPendingJoin.Add(NewPlayer.UniqueId.GetUniqueNetId())
400       Вызывает OnNewPlayerAdded().ExecuteIfBound(NewPlayer)
403   Иначе
405     Вызывает UE_LOGF(LogPartyBeacon, Warning, "Beacon skipping PlayersPendingJoin for beacon with no state!")
408 Иначе
410   Вызывает UE_LOGF(LogPartyBeacon, Warning, "Beacon skipping PlayersPendingJoin for invalid player!")
```

<a id="sym-559105"></a>

## APartyBeaconHost::NotifyReservationEventNextFrame

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 414 · function

```
void APartyBeaconHost::NotifyReservationEventNextFrame(FOnReservationUpdate & ReservationEvent)
```

AST · строки 414–421

```
416 Объявляет — UWorld* World = GetWorld();
417 Вызывает check(World)
420 Вызывает World->GetTimerManager().SetTimerForNextTick(FTimerDelegate::CreateLambda([ReservationEvent](){ ReservationEvent.ExecuteIfBound(); }))
```

<a id="sym-559106"></a>

## APartyBeaconHost::NotifyReservationEventNextFrame::__anon4137e0630102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 420 · function

```
APartyBeaconHost::NotifyReservationEventNextFrame::__anon4137e0630102()
```

Лямбда AST · строки 420–420

```
420 Захват лямбды — [ReservationEvent]
420 Вызывает ReservationEvent.ExecuteIfBound()
```

<a id="sym-559107"></a>

## APartyBeaconHost::HandlePlayerLogout

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 423 · function

```
void APartyBeaconHost::HandlePlayerLogout(const FUniqueNetIdRepl & PlayerId)
```

AST · строки 423–438

```
425 Если (PlayerId.IsValid())
427   Вызывает UE_LOGF(LogPartyBeacon, Verbose, "HandlePlayerLogout %ls", *PlayerId->ToDebugString())
429   Если (State)
431     Если (State->RemovePlayer(PlayerId))
433       Вызывает SendReservationUpdates()
434       Вызывает NotifyReservationEventNextFrame(ReservationChanged)
```

<a id="sym-559108"></a>

## APartyBeaconHost::SwapTeams

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 440 · function

```
bool APartyBeaconHost::SwapTeams(const FUniqueNetIdRepl & PartyLeader,const FUniqueNetIdRepl & OtherPartyLeader)
```

AST · строки 440–453

```
442 Объявляет — bool bSuccess = false;
443 Если (State)
445   Если (State->SwapTeams(PartyLeader, OtherPartyLeader))
447     Вызывает NotifyReservationEventNextFrame(ReservationChanged)
448     Записывает в bSuccess значение true
452 Возвращает bSuccess
```

<a id="sym-559109"></a>

## APartyBeaconHost::ChangeTeam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 456 · function

```
bool APartyBeaconHost::ChangeTeam(const FUniqueNetIdRepl & PartyLeader,int32 NewTeamNum)
```

AST · строки 456–469

```
458 Объявляет — bool bSuccess = false;
459 Если (State)
461   Если (State->ChangeTeam(PartyLeader, NewTeamNum))
463     Вызывает NotifyReservationEventNextFrame(ReservationChanged)
464     Записывает в bSuccess значение true
468 Возвращает bSuccess
```

<a id="sym-559110"></a>

## APartyBeaconHost::PlayerHasReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 471 · function

```
bool APartyBeaconHost::PlayerHasReservation(const FUniqueNetId & PlayerId) const
```

AST · строки 471–486

```
473 Объявляет — bool bHasReservation = false;
474 Если (State)
476   Записывает в bHasReservation значение State->PlayerHasReservation(PlayerId)
478 Иначе
480   Вызывает UE_LOGF(LogPartyBeacon, Warning, "Beacon (%ls) hasn't been initialized yet, no reservations.", *GetBeaconType())
485 Возвращает bHasReservation
```

<a id="sym-559111"></a>

## APartyBeaconHost::GetPlayerValidation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 488 · function

```
bool APartyBeaconHost::GetPlayerValidation(const FUniqueNetId & PlayerId,FString & OutValidation) const
```

AST · строки 488–505

```
490 Вызывает OutValidation.Empty()
492 Объявляет — bool bHasValidation = false;
493 Если (State)
495   Записывает в bHasValidation значение State->GetPlayerValidation(PlayerId, OutValidation)
497 Иначе
499   Вызывает UE_LOGF(LogPartyBeacon, Warning, "Beacon (%ls) hasn't been initialized yet, no validation.", *GetBeaconType())
504 Возвращает bHasValidation
```

<a id="sym-559112"></a>

## APartyBeaconHost::GetSessionTimeoutSecs

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 507 · function

```
float APartyBeaconHost::GetSessionTimeoutSecs(const FUniqueNetIdRepl & PlayerId) const
```

AST · строки 507–510

```
509 Возвращает SessionTimeoutSecs
```

<a id="sym-559113"></a>

## APartyBeaconHost::GetPartyLeader

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 512 · function

```
bool APartyBeaconHost::GetPartyLeader(const FUniqueNetIdRepl & InPartyMemberId,FUniqueNetIdRepl & OutPartyLeaderId) const
```

AST · строки 512–527

```
514 Объявляет — bool bHasLeader = false;
515 Если (State)
517   Записывает в bHasLeader значение State->GetPartyLeader(InPartyMemberId, OutPartyLeaderId)
519 Иначе
521   Вызывает UE_LOGF(LogPartyBeacon, Warning, "Beacon (%ls) hasn't been initialized yet, no leader can be found.", *GetBeaconType())
526 Возвращает bHasLeader
```

<a id="sym-559114"></a>

## APartyBeaconHost::AddPartyReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 529 · function

```
EPartyReservationResult::Type APartyBeaconHost::AddPartyReservation(const FPartyReservation & ReservationRequest)
```

AST · строки 529–769

```
531 Объявляет — EPartyReservationResult::Type Result = EPartyReservationResult::GeneralError;
533 Если (!State || GetBeaconState() == EBeaconState::DenyRequests)
535   Возвращает EPartyReservationResult::ReservationDenied
538 Если (ReservationRequest.IsValid(bIsValidationStrRequired))
540   Объявляет — TArray<FPartyReservation>& Reservations = State->GetReservations();
541   Объявляет — const int32 ExistingReservationIdx = State->GetExistingReservation(ReservationRequest.PartyLeader);
542   Если (ExistingReservationIdx != INDEX_NONE)
544     Объявляет — FPartyReservation& ExistingReservation = Reservations[ExistingReservationIdx];
545     Если (ReservationRequest.PartyMembers.Num() <= ExistingReservation.PartyMembers.Num())
548       Объявляет — int32 NumMatchingReservations = 0;
549       Перебор — for (const FPlayerReservation& NewPlayerRes : ReservationRequest.PartyMembers)
551         Объявляет — const FPlayerReservation* const PlayerRes = ExistingReservation.PartyMembers.FindByPredicate( [NewPlayerRes](const FPlayerReservation& ExistingPlayerRes) { return NewPlayerRes.UniqueId == ExistingPlayerRes.UniqueId; });
557         Если (PlayerRes)
559           Операция — NumMatchingReservations++
563       Если (NumMatchingReservations == ReservationRequest.PartyMembers.Num())
565         Перебор — for (const FPlayerReservation& NewPlayerRes : ReservationRequest.PartyMembers)
567           Если (!NewPlayerRes.ValidationStr.IsEmpty())
569             Объявляет — FPlayerReservation* const PlayerRes = ExistingReservation.PartyMembers.FindByPredicate( [NewPlayerRes](const FPlayerReservation& ExistingPlayerRes) { return NewPlayerRes.UniqueId == ExistingPlayerRes.UniqueId; });
575             Если (PlayerRes)
578               Записывает в PlayerRes->ValidationStr значение NewPlayerRes.ValidationStr
583         Если (State->CrossPlayAllowed(ReservationRequest))
585           Вызывает SendReservationUpdates()
588           Вызывает DuplicateReservation.ExecuteIfBound(ReservationRequest)
591           Цикл — for (int32 Count = 0; Count < ReservationRequest.PartyMembers.Num(); Count++)
593             Вызывает NewPlayerAdded(ReservationRequest.PartyMembers[Count])
596           Записывает в Result значение EPartyReservationResult::ReservationDuplicate
598         Иначе
601           Записывает в Result значение EPartyReservationResult::ReservationDenied_CrossPlayRestriction
604       Иначе
607         Записывает в Result значение EPartyReservationResult::IncorrectPlayerCount
610     Иначе
613       Записывает в Result значение EPartyReservationResult::IncorrectPlayerCount
616   Иначе
620     Объявляет — bool bContainsIncompatibleExistingMembers = false;
621     Объявляет — int32 ExistingMemberReservationTeamNum = INDEX_NONE;
622     Объявляет — int32 TeamIdx = -1;
623     Объявляет — int32 NumTeamPlayersWithExistingReservation = 0;
624     Объявляет — TArray<FPlayerReservation> ExistingPartyMemberReservations;
625     Перебор — for (const FPlayerReservation& PartyMember : ReservationRequest.PartyMembers)
627       Объявляет — int32 MemberExistingPartyReservationIdx = State->GetExistingReservationContainingMember(PartyMember.UniqueId);
629       Если (MemberExistingPartyReservationIdx != INDEX_NONE)
631         Вызывает ExistingPartyMemberReservations.Add(PartyMember)
632         Объявляет — const FPartyReservation& MemberExistingPartyReservation = Reservations[MemberExistingPartyReservationIdx];
634         Если (TeamIdx == -1 || TeamIdx == MemberExistingPartyReservation.TeamNum)
636           Записывает в TeamIdx значение MemberExistingPartyReservation.TeamNum
637           Операция — NumTeamPlayersWithExistingReservation++
639         Иначе
641           Вызывает UE_LOGF(LogPartyBeacon, Display, "APartyBeaconHost::AddPartyReservation: Found existing reservation with missmatched team for party member %ls", *PartyMember.UniqueId.ToDebugString())
642           Вызывает ReservationRequest.Dump()
643           Вызывает MemberExistingPartyReservation.Dump()
644           Записывает в bContainsIncompatibleExistingMembers значение true
649       Иначе
652         Объявляет — FUniqueNetIdMatcher PlayerMatch(*PartyMember.UniqueId);
653         Объявляет — int32 FoundIdx = State->PlayersPendingJoin.IndexOfByPredicate(PlayerMatch);
654         Если (FoundIdx != INDEX_NONE)
656           Вызывает UE_LOGF(LogPartyBeacon, Display, "APartyBeaconHost::AddPartyReservation: Found party member %ls in the pending player list", *PartyMember.UniqueId.ToDebugString())
657           Вызывает ReservationRequest.Dump()
658           Записывает в bContainsIncompatibleExistingMembers значение true
662     Если (TeamIdx != -1)
664       Если (ShouldRespectCompetitiveIntegrity())
667         Объявляет — const int32 NumTeamMembers = GetNumPlayersOnTeam(TeamIdx);
668         Объявляет — const int32 NumAvailableSlotsOnTeam = FMath::Max<int32>(0, (GetMaxPlayersPerTeam() - NumTeamMembers) + NumTeamPlayersWithExistingReservation);
669         Если ((NumAvailableSlotsOnTeam < ReservationRequest.PartyMembers.Num()) || (State->GetRemainingReservations() < (ReservationRequest.PartyMembers.Num() - NumTeamPlayersWithExistingReservation)))
671           Записывает в bContainsIncompatibleExistingMembers значение true
676     Если (!bContainsIncompatibleExistingMembers)
678       Перебор — for (const FPlayerReservation& MemberReservation : ExistingPartyMemberReservations)
680         Вызывает State->RemovePlayer(MemberReservation.UniqueId)
684     Если (!bContainsIncompatibleExistingMembers)
686       Если (State->DoesReservationFit(ReservationRequest))
688         Объявляет — bool bContinue = true;
689         Если (ValidatePlayers.IsBound())
691           Записывает в bContinue значение ValidatePlayers.Execute(ReservationRequest.PartyMembers)
694         Если (bContinue)
696           Если (!ShouldRespectCompetitiveIntegrity() || State->AreTeamsAvailable(ReservationRequest))
698             Если (State->CrossPlayAllowed(ReservationRequest))
700               Если (State->ValidateNewPartyReservation(ReservationRequest))
702                 Если (State->AddReservation(ReservationRequest))
705                   Перебор — for (const FPlayerReservation& PartyMember : ReservationRequest.PartyMembers)
707                     Вызывает NewPlayerAdded(PartyMember)
710                   Вызывает SendReservationUpdates()
712                   Вызывает NotifyReservationEventNextFrame(ReservationChanged)
713                   Если (State->IsBeaconFull())
715                     Вызывает NotifyReservationEventNextFrame(ReservationsFull)
717                   Записывает в Result значение EPartyReservationResult::ReservationAccepted
719                 Иначе
722                   Записывает в Result значение EPartyReservationResult::IncorrectPlayerCount
725               Иначе
727                 Записывает в Result значение EPartyReservationResult::ReservationDenied_ValidationFailed
730             Иначе
733               Записывает в Result значение EPartyReservationResult::ReservationDenied_CrossPlayRestriction
736           Иначе
739             Записывает в Result значение EPartyReservationResult::PartyLimitReached
742         Иначе
745           Записывает в Result значение EPartyReservationResult::ReservationDenied_Banned
748       Иначе
751         Записывает в Result значение EPartyReservationResult::PartyLimitReached
754     Иначе
758       Записывает в Result значение EPartyReservationResult::ReservationDenied_ContainsExistingPlayers
762 Иначе
765   Записывает в Result значение EPartyReservationResult::ReservationInvalid
768 Возвращает Result
```

<a id="sym-559115"></a>

## APartyBeaconHost::AddPartyReservation::__anon4137e0630202

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 553 · function

```
APartyBeaconHost::AddPartyReservation::__anon4137e0630202(const FPlayerReservation& ExistingPlayerRes)
```

Лямбда AST · строки 553–555

```
552 Захват лямбды — [NewPlayerRes]
554 Возвращает NewPlayerRes.UniqueId == ExistingPlayerRes.UniqueId
```

<a id="sym-559116"></a>

## APartyBeaconHost::AddPartyReservation::__anon4137e0630302

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 571 · function

```
APartyBeaconHost::AddPartyReservation::__anon4137e0630302(const FPlayerReservation& ExistingPlayerRes)
```

Лямбда AST · строки 571–573

```
570 Захват лямбды — [NewPlayerRes]
572 Возвращает NewPlayerRes.UniqueId == ExistingPlayerRes.UniqueId
```

<a id="sym-559117"></a>

## APartyBeaconHost::UpdatePartyReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 771 · function

```
EPartyReservationResult::Type APartyBeaconHost::UpdatePartyReservation(const FPartyReservation & ReservationUpdateRequest,bool bIsRemovingMembers)
```

AST · строки 771–1072

```
773 Если (UE_LOG_ACTIVE(LogPartyBeacon, Verbose))
775   Вызывает UE_LOGF(LogPartyBeacon, Verbose, "APartyBeaconHost::UpdatePartyReservation")
776   Вызывает ReservationUpdateRequest.Dump()
778 Объявляет — EPartyReservationResult::Type Result = EPartyReservationResult::GeneralError;
780 Если (!State || GetBeaconState() == EBeaconState::DenyRequests)
782   Возвращает EPartyReservationResult::ReservationDenied
785 Если (bIsRemovingMembers && !State->bEnableRemovalRequests)
788   Возвращает EPartyReservationResult::ReservationDenied
791 Если (ReservationUpdateRequest.IsValid(bIsValidationStrRequired) || bIsRemovingMembers)
793   Если (bIsRemovingMembers)
795     Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Removing Member")
796     Объявляет — int32 ExistingReservationIdx = State->GetExistingReservation(ReservationUpdateRequest.PartyLeader);
797     Если (ExistingReservationIdx != INDEX_NONE)
799       Объявляет — TArray<FPartyReservation>& Reservations = State->GetReservations();
800       Объявляет — FPartyReservation* ExistingReservation = &Reservations[ExistingReservationIdx];
803       Объявляет — TArray<FPlayerReservation> PlayersToDelete;
804       Цикл — for (int32 PlayerIdx = 0; PlayerIdx < ReservationUpdateRequest.PartyMembers.Num(); PlayerIdx++)
806         Объявляет — const FPlayerReservation& MarkedPlayerRes = ReservationUpdateRequest.PartyMembers[PlayerIdx];
808         Объявляет — const int32 FormerReservationIdx = State->GetExistingReservationContainingMember(MarkedPlayerRes.UniqueId);
809         Если (FormerReservationIdx != INDEX_NONE && FormerReservationIdx == ExistingReservationIdx)
811           Вызывает PlayersToDelete.Add(MarkedPlayerRes)
813         Иначе
816           Вызывает UE_LOGF(LogPartyBeacon, Log, "Skipping player %ls because they are not in this party", *MarkedPlayerRes.UniqueId.ToString())
822       Цикл — for (int32 PlayerIdx = 0; PlayerIdx < PlayersToDelete.Num(); PlayerIdx++)
825         Объявляет — FUniqueNetIdMatcher PlayerMatch(*PlayersToDelete[PlayerIdx].UniqueId);
826         Объявляет — int32 FoundIdx = State->PlayersPendingJoin.IndexOfByPredicate(PlayerMatch);
827         Если (FoundIdx != INDEX_NONE)
829           Объявляет — const FPlayerReservation& PlayerRes = PlayersToDelete[PlayerIdx];
830           Вызывает ExistingReservation->RemoveAllPartyMembers(PlayerRes)
832           Вызывает PlayerRemoved(PlayerRes)
833           Вызывает State->SanityCheckReservations(true)
834           Обновляет State->NumConsumedReservations операцией -= с 1
837         Иначе
839           Вызывает UpdatePartyLeader(PlayersToDelete[PlayerIdx].UniqueId, PlayersToDelete[PlayerIdx].UniqueId)
842           Объявляет — const int32 NewReservationIdx = State->GetExistingReservation(ReservationUpdateRequest.PartyLeader);
843           Если (NewReservationIdx != INDEX_NONE)
845             Записывает в ExistingReservation значение &Reservations[NewReservationIdx]
847             Если (NewReservationIdx != ExistingReservationIdx)
849               Вызывает UE_LOGF(LogPartyBeacon, Verbose, "%ls - Call to UpdatePartyLeader resulted in reservation index of party leader %ls changing from %d to %d.", ANSI_TO_TCHAR(__FUNCTION__), *ReservationUpdateRequest.PartyLeader->ToString(), ExistingReservationIdx, NewReservationIdx)
850               Записывает в ExistingReservationIdx значение NewReservationIdx
854           Иначе
856             Вызывает UE_LOGF(LogPartyBeacon, Warning, "%ls - Call to UpdatePartyLeader resulted in removal of reservation with %ls as the party leader.", ANSI_TO_TCHAR(__FUNCTION__), *ReservationUpdateRequest.PartyLeader->ToString())
857             Выходит из ближайшего цикла или switch — break;
862       Вызывает UE_LOGF(LogPartyBeacon, Verbose, "APartyBeaconHost::UpdatePartyReservation: Removed %d players, setting NumConsumedReservations to %d", PlayersToDelete.Num(), State->NumConsumedReservations)
865       Вызывает SendReservationUpdates()
868       Вызывает NotifyReservationEventNextFrame(ReservationChanged)
870       Вызывает State->Reservations.RemoveAll([](const FPartyReservation& Reservation) { bool bEmptyReservation = Reservation.PartyMembers.Num() == 0; if (bEmptyReservation) { UE_LOGF(LogPartyBeacon, Log, "Removing reservation with party leader %ls because there are no more members in it", *Reservation.PartyLeader.ToString()); } return bEmptyReservation; })
880       Вызывает State->SanityCheckReservations(false)
882       Записывает в Result значение EPartyReservationResult::ReservationAccepted
885     Иначе
888       Записывает в Result значение EPartyReservationResult::ReservationNotFound
891   Иначе
893     Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Adding Member")
894     Объявляет — const int32 ExistingReservationIdx = State->GetExistingReservation(ReservationUpdateRequest.PartyLeader);
895     Если (ExistingReservationIdx != INDEX_NONE)
898       Объявляет — TArray<FPartyReservation>& Reservations = State->GetReservations();
899       Объявляет — FPartyReservation& ExistingReservation = Reservations[ExistingReservationIdx];
900       Объявляет — const int32 NumTeamMembers = GetNumPlayersOnTeam(ExistingReservation.TeamNum);
901       Объявляет — const int32 NumAvailableSlotsOnTeam = FMath::Max<int32>(0, GetMaxPlayersPerTeam() - NumTeamMembers);
902       Объявляет — int32 NumPlayersWithExistingReservation = 0;
905       Объявляет — TArray<FPlayerReservation> NewPlayers;
906       Цикл — for (int32 PlayerIdx = 0; PlayerIdx < ReservationUpdateRequest.PartyMembers.Num(); PlayerIdx++)
908         Объявляет — const FPlayerReservation& NewPlayerRes = ReservationUpdateRequest.PartyMembers[PlayerIdx];
910         Объявляет — const int32 FormerReservationIdx = State->GetExistingReservationContainingMember(NewPlayerRes.UniqueId);
911         Если (FormerReservationIdx != ExistingReservationIdx)
914           Вызывает NewPlayers.Add(NewPlayerRes)
916           Если (FormerReservationIdx != INDEX_NONE)
918             Операция — ++NumPlayersWithExistingReservation
921         Иначе
924           Вызывает UE_LOGF(LogPartyBeacon, Log, "Skipping player %ls because they already have a reservation with this party", *NewPlayerRes.UniqueId.ToString())
930       Если (State->DoesModifiedReservationFit(ExistingReservation, NewPlayers))
933         Если (!ShouldRespectCompetitiveIntegrity() || (NewPlayers.Num() - NumPlayersWithExistingReservation) <= NumAvailableSlotsOnTeam)
935           Объявляет — bool bPlayerRemovedFromReservation = false;
936           Если (NewPlayers.Num() > 0)
938             Если (State->CrossPlayAllowed(ReservationUpdateRequest))
941               Цикл — for (int32 PlayerIdx = 0; PlayerIdx < NewPlayers.Num(); PlayerIdx++)
943                 Объявляет — const FPlayerReservation& PlayerRes = NewPlayers[PlayerIdx];
946                 Если (NumPlayersWithExistingReservation > 0)
948                   Объявляет — const int32 FormerReservationIdx = State->GetExistingReservationContainingMember(PlayerRes.UniqueId);
949                   Если (FormerReservationIdx != INDEX_NONE)
951                     Объявляет — FPartyReservation& FormerReservation = Reservations[FormerReservationIdx];
952                     Вызывает UE_LOGF(LogPartyBeacon, Log, "APartyBeaconHost::UpdatePartyReservation: Removing player %ls from former reservation with leader %ls before adding to reservation with leader %ls", *PlayerRes.UniqueId.ToString(), *FormerReservation.PartyLeader.ToString(), *ReservationUpdateRequest.PartyLeader.ToString())
954                     Если (UE_LOG_ACTIVE(LogPartyBeacon, Verbose))
956                       Вызывает FormerReservation.Dump()
958                     Объявляет — int32 NumReservationsRemoved = FormerReservation.RemoveAllPartyMembers(PlayerRes);
960                     Обновляет State->NumConsumedReservations операцией -= с NumReservationsRemoved
961                     Вызывает UE_LOGF(LogPartyBeacon, Verbose, "APartyBeaconHost::UpdatePartyReservation: Removed %d players, setting NumConsumedReservations to %d", NumReservationsRemoved, State->NumConsumedReservations)
963                     Если (NumReservationsRemoved != 0)
965                       Записывает в bPlayerRemovedFromReservation значение true
966                       Если (FormerReservation.PartyLeader == PlayerRes.UniqueId)
968                         Вызывает UE_LOGF(LogPartyBeacon, Display, "APartyBeaconHost::UpdatePartyReservation: Leader removed, finding member to promote")
970                         Объявляет — bool bAnyMemberPromoted = false;
971                         Цикл — for (int32 FormerReservationPlayerIdx = 0; FormerReservationPlayerIdx < FormerReservation.PartyMembers.Num(); FormerReservationPlayerIdx++)
973                           Объявляет — FPlayerReservation& FormerReservationPlayerEntry = FormerReservation.PartyMembers[FormerReservationPlayerIdx];
974                           Если (FormerReservationPlayerEntry.UniqueId != FormerReservation.PartyLeader && FormerReservationPlayerEntry.UniqueId.IsValid() && State->GetExistingReservation(FormerReservationPlayerEntry.UniqueId) == INDEX_NONE)
979                             Вызывает UE_LOGF(LogPartyBeacon, Display, "APartyBeaconHost::UpdatePartyReservation: Promoting member %ls to leader", *FormerReservationPlayerEntry.UniqueId.ToDebugString())
980                             Записывает в FormerReservation.PartyLeader значение FormerReservationPlayerEntry.UniqueId
981                             Записывает в bAnyMemberPromoted значение true
982                             Выходит из ближайшего цикла или switch — break;
985                         Если (!bAnyMemberPromoted)
987                           Вызывает UE_LOGF(LogPartyBeacon, Display, "APartyBeaconHost::UpdatePartyReservation: Failed to find a player to promote to leader")
989                         Вызывает State->SanityCheckReservations(true)
995                 Вызывает ExistingReservation.PartyMembers.Add(PlayerRes)
997                 Вызывает NewPlayerAdded(PlayerRes)
998                 Вызывает State->SanityCheckReservations(true)
1002               Обновляет State->NumConsumedReservations операцией += с NewPlayers.Num()
1003               Вызывает UE_LOGF(LogPartyBeacon, Verbose, "APartyBeaconHost::UpdatePartyReservation: Added %d players, setting NumConsumedReservations to %d", NewPlayers.Num(), State->NumConsumedReservations)
1006               Вызывает SendReservationUpdates()
1009               Вызывает NotifyReservationEventNextFrame(ReservationChanged)
1010               Если (State->IsBeaconFull())
1014                 Вызывает NotifyReservationEventNextFrame(ReservationsFull)
1017               Если (bPlayerRemovedFromReservation)
1019                 Вызывает State->Reservations.RemoveAll([](const FPartyReservation& Reservation) { bool bEmptyReservation = Reservation.PartyMembers.Num() == 0; if (bEmptyReservation) { UE_LOGF(LogPartyBeacon, Log, "Removing reservation with party leader %ls because there are no more members in it", *Reservation.PartyLeader.ToString()); } return bEmptyReservation; })
1029                 Вызывает State->SanityCheckReservations(false)
1032               Записывает в Result значение EPartyReservationResult::ReservationAccepted
1034             Иначе
1036               Записывает в Result значение EPartyReservationResult::ReservationDenied_CrossPlayRestriction
1039           Иначе
1042             Записывает в Result значение EPartyReservationResult::ReservationDuplicate
1045         Иначе
1048           Записывает в Result значение EPartyReservationResult::IncorrectPlayerCount
1051       Иначе
1054         Записывает в Result значение EPartyReservationResult::PartyLimitReached
1057     Иначе
1060       Записывает в Result значение EPartyReservationResult::ReservationNotFound
1065 Иначе
1068   Записывает в Result значение EPartyReservationResult::ReservationInvalid
1071 Возвращает Result
```

<a id="sym-559118"></a>

## APartyBeaconHost::UpdatePartyReservation::__anon4137e0630402

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 871 · function

```
APartyBeaconHost::UpdatePartyReservation::__anon4137e0630402(const FPartyReservation& Reservation)
```

Лямбда AST · строки 871–879

```
870 Захват лямбды — []
872 Объявляет — bool bEmptyReservation = Reservation.PartyMembers.Num() == 0;
873 Если (bEmptyReservation)
875   Вызывает UE_LOGF(LogPartyBeacon, Log, "Removing reservation with party leader %ls because there are no more members in it", *Reservation.PartyLeader.ToString())
878 Возвращает bEmptyReservation
```

<a id="sym-559119"></a>

## APartyBeaconHost::UpdatePartyReservation::__anon4137e0630502

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 1020 · function

```
APartyBeaconHost::UpdatePartyReservation::__anon4137e0630502(const FPartyReservation& Reservation)
```

Лямбда AST · строки 1020–1028

```
1019 Захват лямбды — []
1021 Объявляет — bool bEmptyReservation = Reservation.PartyMembers.Num() == 0;
1022 Если (bEmptyReservation)
1024   Вызывает UE_LOGF(LogPartyBeacon, Log, "Removing reservation with party leader %ls because there are no more members in it", *Reservation.PartyLeader.ToString())
1027 Возвращает bEmptyReservation
```

<a id="sym-559120"></a>

## APartyBeaconHost::RemovePartyReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 1074 · function

```
EPartyReservationResult::Type APartyBeaconHost::RemovePartyReservation(const FUniqueNetIdRepl & PartyLeader)
```

AST · строки 1074–1089

```
1076 Если (State && State->RemoveReservation(PartyLeader))
1078   Вызывает CancelationReceived.ExecuteIfBound(*PartyLeader)
1080   Вызывает SendReservationUpdates()
1081   Вызывает NotifyReservationEventNextFrame(ReservationChanged)
1082   Возвращает EPartyReservationResult::ReservationRequestCanceled
1084 Иначе
1086   Вызывает UE_LOGF(LogPartyBeacon, Warning, "Failed to find reservation to cancel for leader %ls:", PartyLeader.IsValid() ? *PartyLeader->ToString() : TEXT("INVALID") )
1087   Возвращает EPartyReservationResult::ReservationNotFound
```

<a id="sym-559121"></a>

## APartyBeaconHost::RegisterAuthTicket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 1091 · function

```
void APartyBeaconHost::RegisterAuthTicket(const FUniqueNetIdRepl & InPartyMemberId,const FString & InAuthTicket)
```

AST · строки 1091–1103

```
1093 Если (State)
1095   Вызывает State->RegisterAuthTicket(InPartyMemberId, InAuthTicket)
1097 Иначе
1099   Вызывает UE_LOGF(LogPartyBeacon, Warning, "Beacon (%ls) hasn't been initialized yet, not able to register auth ticket.", *GetBeaconType())
```

<a id="sym-559122"></a>

## APartyBeaconHost::UpdatePartyLeader

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 1105 · function

```
void APartyBeaconHost::UpdatePartyLeader(const FUniqueNetIdRepl & InPartyMemberId,const FUniqueNetIdRepl & NewPartyLeaderId)
```

AST · строки 1105–1117

```
1107 Если (State)
1109   Вызывает State->UpdatePartyLeader(InPartyMemberId, NewPartyLeaderId)
1111 Иначе
1113   Вызывает UE_LOGF(LogPartyBeacon, Warning, "Beacon (%ls) hasn't been initialized yet, not able to update party leader.", *GetBeaconType())
```

<a id="sym-559123"></a>

## APartyBeaconHost::DoesSessionMatch

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 1119 · function

```
bool APartyBeaconHost::DoesSessionMatch(const FString & SessionId) const
```

AST · строки 1119–1135

```
1121 Если (State)
1123   Объявляет — UWorld* World = GetWorld();
1124   Объявляет — FName SessionName = State->GetSessionName();
1126   Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(World);
1127   Объявляет — FNamedOnlineSession* Session = SessionInt.IsValid() ? SessionInt->GetNamedSession(SessionName) : NULL;
1128   Если (Session && Session->SessionInfo.IsValid() && !SessionId.IsEmpty() && Session->SessionInfo->GetSessionId().ToString() == SessionId)
1130     Возвращает true
1134 Возвращает false
```

<a id="sym-559124"></a>

## APartyBeaconHost::ProcessReservationRequest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 1137 · function

```
void APartyBeaconHost::ProcessReservationRequest(APartyBeaconClient * Client,const FString & SessionId,const FPartyReservation & ReservationRequest)
```

AST · строки 1137–1171

```
1139 Вызывает UE_LOGF(LogPartyBeacon, Verbose, "ProcessReservationRequest %ls SessionId %ls PartyLeader: %ls PartySize: %d from (%ls)", Client ? *Client->GetName() : TEXT("NULL"), *SessionId, ReservationRequest.PartyLeader.IsValid() ? *ReservationRequest.PartyLeader->ToString() : TEXT("INVALID"), ReservationRequest.PartyMembers.Num(), Client ? *Client->GetNetConnection()->LowLevelDescribe() : TEXT("NULL"))
1145 Если (UE_LOG_ACTIVE(LogPartyBeacon, Verbose))
1147   Вызывает ReservationRequest.Dump()
1150 Если (Client && Client->GetUniqueId().IsValid() && Client->GetUniqueId() == ReservationRequest.PartyLeader)
1152   Объявляет — EPartyReservationResult::Type Result = EPartyReservationResult::BadSessionId;
1153   Если (DoesSessionMatch(SessionId))
1155     Записывает в Result значение AddPartyReservation(ReservationRequest)
1158   Вызывает UE_LOGF(LogPartyBeacon, Verbose, "ProcessReservationRequest result: %ls", EPartyReservationResult::ToString(Result))
1159   Если (UE_LOG_ACTIVE(LogPartyBeacon, Verbose) && (Result != EPartyReservationResult::ReservationAccepted))
1162     Вызывает DumpReservations()
1165   Вызывает Client->ClientReservationResponse(Result)
1167 Иначе
1167   Если (Client)
1169     Вызывает Client->ClientCancelReservationResponse(EPartyReservationResult::ReservationInvalid)
```

<a id="sym-559125"></a>

## APartyBeaconHost::ProcessReservationUpdateRequest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 1173 · function

```
void APartyBeaconHost::ProcessReservationUpdateRequest(APartyBeaconClient * Client,const FString & SessionId,const FPartyReservation & ReservationUpdateRequest,bool bIsRemovingMember)
```

AST · строки 1173–1230

```
1175 Вызывает UE_LOGF(LogPartyBeacon, Verbose, "%ls - %ls SessionId %ls PartyLeader: %ls PartySize: %d from (%ls)", ANSI_TO_TCHAR(__FUNCTION__), Client ? *Client->GetName() : TEXT("NULL"), *SessionId, ReservationUpdateRequest.PartyLeader.IsValid() ? *ReservationUpdateRequest.PartyLeader->ToString() : TEXT("INVALID"), ReservationUpdateRequest.PartyMembers.Num(), Client ? *Client->GetNetConnection()->LowLevelDescribe() : TEXT("NULL"))
1183 Если (Client && Client->GetUniqueId().IsValid() && Client->GetUniqueId() == ReservationUpdateRequest.PartyLeader)
1185   Объявляет — const FPartyReservation* EffectiveReservationUpdateRequest = &ReservationUpdateRequest;
1186   Объявляет — FPartyReservation RemappedReservationUpdateRequest;
1187   Если (BeaconConsoleVariables::CVarRemapReservationUpdateToExistingReservation.GetValueOnGameThread())
1189     Объявляет — const int32 ExistingReservationIdx = State ? State->GetExistingReservationContainingMember(ReservationUpdateRequest.PartyLeader) : INDEX_NONE;
1190     Объявляет — const FPartyReservation* ExistingReservation = ExistingReservationIdx != INDEX_NONE ? &State->GetReservations()[ExistingReservationIdx] : nullptr;
1191     Если (ExistingReservation)
1193       Если (ExistingReservation->PartyLeader != RemappedReservationUpdateRequest.PartyLeader)
1195         Вызывает UE_LOGF(LogPartyBeacon, Log, "Remapping reservation update request leader [%ls] to leader found in existing reservation [%ls]", *ExistingReservation->PartyLeader.ToDebugString(), *RemappedReservationUpdateRequest.PartyLeader.ToDebugString())
1198         Записывает в RemappedReservationUpdateRequest значение ReservationUpdateRequest
1199         Записывает в RemappedReservationUpdateRequest.PartyLeader значение ExistingReservation->PartyLeader
1200         Записывает в EffectiveReservationUpdateRequest значение &RemappedReservationUpdateRequest
1203     Иначе
1210   Объявляет — EPartyReservationResult::Type Result = EPartyReservationResult::BadSessionId;
1211   Если (DoesSessionMatch(SessionId))
1213     Записывает в Result значение UpdatePartyReservation(*EffectiveReservationUpdateRequest, bIsRemovingMember)
1216   Вызывает UE_LOGF(LogPartyBeacon, Verbose, "ProcessReservationUpdateRequest result: %ls", EPartyReservationResult::ToString(Result))
1217   Если (UE_LOG_ACTIVE(LogPartyBeacon, Verbose) && (Result != EPartyReservationResult::ReservationAccepted))
1220     Вызывает DumpReservations()
1221     Вызывает EffectiveReservationUpdateRequest->Dump()
1224   Вызывает Client->ClientReservationResponse(Result)
1226 Иначе
1226   Если (Client)
1228     Вызывает Client->ClientCancelReservationResponse(EPartyReservationResult::ReservationInvalid)
```

<a id="sym-559126"></a>

## APartyBeaconHost::ProcessReservationAddOrUpdateRequest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 1232 · function

```
void APartyBeaconHost::ProcessReservationAddOrUpdateRequest(APartyBeaconClient * Client,const FString & SessionId,const FPartyReservation & ReservationRequest)
```

AST · строки 1232–1271

```
1234 Вызывает UE_LOGF(LogPartyBeacon, Verbose, "ProcessReservationAddOrUpdateRequest %ls SessionId %ls PartyLeader: %ls PartySize: %d from (%ls)", Client ? *Client->GetName() : TEXT("NULL"), *SessionId, ReservationRequest.PartyLeader.IsValid() ? *ReservationRequest.PartyLeader->ToString() : TEXT("INVALID"), ReservationRequest.PartyMembers.Num(), Client ? *Client->GetNetConnection()->LowLevelDescribe() : TEXT("NULL"))
1241 Если (Client && Client->GetUniqueId().IsValid() && Client->GetUniqueId() == ReservationRequest.PartyLeader)
1243   Объявляет — EPartyReservationResult::Type Result = EPartyReservationResult::BadSessionId;
1244   Если (DoesSessionMatch(SessionId))
1246     Объявляет — int32 ExistingReservationIdx = State->GetExistingReservation(ReservationRequest.PartyLeader);
1247     Если (ExistingReservationIdx != INDEX_NONE)
1249       Записывает в Result значение UpdatePartyReservation(ReservationRequest, false)
1251     Иначе
1253       Записывает в Result значение AddPartyReservation(ReservationRequest)
1257   Вызывает UE_LOGF(LogPartyBeacon, Verbose, "ProcessReservationUpdateRequest result: %ls", EPartyReservationResult::ToString(Result))
1258   Если (UE_LOG_ACTIVE(LogPartyBeacon, Verbose) && (Result != EPartyReservationResult::ReservationAccepted))
1261     Вызывает DumpReservations()
1262     Вызывает ReservationRequest.Dump()
1265   Вызывает Client->ClientReservationResponse(Result)
1267 Иначе
1267   Если (Client)
1269     Вызывает Client->ClientCancelReservationResponse(EPartyReservationResult::ReservationInvalid)
```

<a id="sym-559127"></a>

## APartyBeaconHost::HasCrossplayOptOutReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 1273 · function

```
bool APartyBeaconHost::HasCrossplayOptOutReservation() const
```

AST · строки 1273–1281

```
1275 Если (State)
1277   Возвращает State->HasCrossplayOptOutReservation()
1280 Возвращает false
```

<a id="sym-559128"></a>

## APartyBeaconHost::GetReservationPlatformCount

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 1283 · function

```
int32 APartyBeaconHost::GetReservationPlatformCount(const FString & InPlatform,bool bIncludeMappedPlatforms) const
```

AST · строки 1283–1291

```
1285 Если (State)
1287   Возвращает State->GetReservationPlatformCount(InPlatform, bIncludeMappedPlatforms)
1290 Возвращает 0
```

<a id="sym-559129"></a>

## APartyBeaconHost::ProcessCancelReservationRequest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 1293 · function

```
void APartyBeaconHost::ProcessCancelReservationRequest(APartyBeaconClient * Client,const FUniqueNetIdRepl & PartyLeader)
```

AST · строки 1293–1316

```
1295 Вызывает UE_LOGF(LogPartyBeacon, Verbose, "ProcessCancelReservationRequest %ls PartyLeader: %ls from (%ls)", Client ? *Client->GetName() : TEXT("NULL"), PartyLeader.IsValid() ? *PartyLeader->ToString() : TEXT("INVALID"), Client ? *Client->GetNetConnection()->LowLevelDescribe() : TEXT("NULL"))
1300 Если (Client && Client->GetUniqueId().IsValid() && Client->GetUniqueId() == PartyLeader)
1302   Объявляет — EPartyReservationResult::Type Result = RemovePartyReservation(PartyLeader);
1303   Вызывает UE_LOGF(LogPartyBeacon, Verbose, "ProcessCancelReservationRequest result: %ls", EPartyReservationResult::ToString(Result))
1304   Если (UE_LOG_ACTIVE(LogPartyBeacon, Verbose) && (Result != EPartyReservationResult::ReservationRequestCanceled))
1307     Вызывает DumpReservations()
1310   Вызывает Client->ClientCancelReservationResponse(Result)
1312 Иначе
1312   Если (Client)
1314     Вызывает Client->ClientCancelReservationResponse(EPartyReservationResult::ReservationInvalid)
```

<a id="sym-559130"></a>

## APartyBeaconHost::DumpReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconHost.cpp, строка 1318 · function

```
void APartyBeaconHost::DumpReservations() const
```

AST · строки 1318–1326

```
1320 Вызывает UE_LOGF(LogPartyBeacon, Display, "Debug info for Beacon: %ls", *GetBeaconType())
1321 Если (State)
1323   Вызывает State->DumpReservations()
1325 Вызывает UE_LOGF(LogPartyBeacon, Display, "")
```

<a id="sym-559131"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogPartyBeacon)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-559132"></a>

## FPartyReservation::IsValid

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 18 · function

```
bool FPartyReservation::IsValid(bool bIsValidationStrRequired) const
```

AST · строки 18–49

```
20 Объявляет — bool bIsValid = false;
21 Если (PartyLeader.IsValid() && PartyMembers.Num() >= 1)
23   Записывает в bIsValid значение true
24   Перебор — for (const FPlayerReservation& PlayerRes : PartyMembers)
26     Если (!PlayerRes.UniqueId.IsValid())
28       Записывает в bIsValid значение false
29       Выходит из ближайшего цикла или switch — break;
32     Если (PlayerRes.Platform.IsEmpty())
34       Записывает в bIsValid значение false
35       Выходит из ближайшего цикла или switch — break;
38     Если (bIsValidationStrRequired && PartyLeader == PlayerRes.UniqueId && PlayerRes.ValidationStr.IsEmpty())
42       Записывает в bIsValid значение false
43       Выходит из ближайшего цикла или switch — break;
48 Возвращает bIsValid
```

<a id="sym-559133"></a>

## FPartyReservation::Dump

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 51 · function

```
void FPartyReservation::Dump() const
```

AST · строки 51–72

```
53 Вызывает UE_LOGF(LogPartyBeacon, Display, "Party Reservation:")
54 Вызывает UE_LOGF(LogPartyBeacon, Display, "  TeamNum: %d", TeamNum)
55 Вызывает UE_LOGF(LogPartyBeacon, Display, "  PartyLeader: %ls", *PartyLeader.ToDebugString())
56 Вызывает UE_LOGF(LogPartyBeacon, Display, "  PartyMembers(%d):", PartyMembers.Num())
58 Объявляет — int32 PartyMemberIdx = 0;
59 Перебор — for (const FPlayerReservation& PartyMember : PartyMembers)
61   Вызывает UE_LOGF(LogPartyBeacon, Display, "    Member %d", PartyMemberIdx)
62   Операция — ++PartyMemberIdx
63   Вызывает UE_LOGF(LogPartyBeacon, Display, "      UniqueId: %ls", *PartyMember.UniqueId.ToDebugString())
64   Вызывает UE_LOGF(LogPartyBeacon, Display, "		Crossplay: %ls", *LexToString(PartyMember.bAllowCrossplay))
65   Ветка препроцессора — #if UE_BUILD_SHIPPING
66     Вызывает UE_LOGF(LogPartyBeacon, Display, "      ValidationStr: %d bytes", PartyMember.ValidationStr.Len())
67     Ветка препроцессора — #else
68       Вызывает UE_LOGF(LogPartyBeacon, Display, "      ValidationStr: %ls", *PartyMember.ValidationStr)
70   Вызывает UE_LOGF(LogPartyBeacon, Display, "      ElapsedTime: %0.2f", PartyMember.ElapsedTime)
```

<a id="sym-559134"></a>

## FPartyReservation::DumpUniqueIdsOnly

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 74 · function

```
void FPartyReservation::DumpUniqueIdsOnly() const
```

AST · строки 74–83

```
76 Вызывает UE_LOGF(LogPartyBeacon, Display, "Party Reservation UniqueIds:")
78 Объявляет — int32 PartyMemberIdx = 0;
79 Перебор — for (const FPlayerReservation& PartyMember : PartyMembers)
81   Вызывает UE_LOGF(LogPartyBeacon, Display, "  UniqueId: %ls", *PartyMember.UniqueId.ToDebugString())
```

<a id="sym-559135"></a>

## FPartyReservation::CanPlayerMigrateFromReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 85 · function

```
bool FPartyReservation::CanPlayerMigrateFromReservation(const FPartyReservation & Other) const
```

Результат определяет оператор == для левого операнда TeamNum и правого операнда Other.TeamNum.

AST · строки 85–88

```
87 Возвращает TeamNum == Other.TeamNum
```

<a id="sym-559136"></a>

## FPartyReservation::RemoveAllPartyMembers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 90 · function

```
int32 FPartyReservation::RemoveAllPartyMembers(const FPlayerReservation & OtherRes)
```

AST · строки 90–103

```
92 Объявляет — int32 NumRemoved = 0;
93 Цикл — for(int32 Idx = PartyMembers.Num() - 1; Idx >= 0; Idx--)
95   Если (PartyMembers[Idx].UniqueId == OtherRes.UniqueId)
97     Операция — NumRemoved++
98     Вызывает RemovePartyMemberAtIndex(Idx)
102 Возвращает NumRemoved
```

<a id="sym-559137"></a>

## FPartyReservation::RemovePartyMemberAtIndex

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 105 · function

```
void FPartyReservation::RemovePartyMemberAtIndex(int32 Idx)
```

AST · строки 105–112

```
107 Если (-1 < Idx && Idx < PartyMembers.Num())
109   Вызывает RemovedPartyMembers.Add(PartyMembers[Idx])
110   Вызывает PartyMembers.RemoveAtSwap(Idx)
```

<a id="sym-559138"></a>

## UPartyBeaconState::UPartyBeaconState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 114 · function

```
UPartyBeaconState::UPartyBeaconState(const FObjectInitializer & ObjectInitializer)
```

AST · строки 114–127

```
114 Инициализирует — : Super(ObjectInitializer), SessionName(NAME_None), NumConsumedReservations(0), MaxReservations(0), NumTeams(0), NumPlayersPerTeam(0), TeamAssignmentMethod(ETeamAssignmentMethod::Smallest), ReservedHostTeamNum(0), ForceTeamNum(0), bRestrictCrossConsole(false), bRespectCompetitiveIntegrity(true)
126 Пустое тело функции.
```

<a id="sym-559139"></a>

## UPartyBeaconState::InitState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 129 · function

```
bool UPartyBeaconState::InitState(int32 InTeamCount,int32 InTeamSize,int32 InMaxReservations,FName InSessionName,int32 InForceTeamNum,bool bInEnableRemovalRequests)
```

AST · строки 129–145

```
131 Если (InMaxReservations > 0)
133   Записывает в SessionName значение InSessionName
134   Записывает в NumTeams значение InTeamCount
135   Записывает в NumPlayersPerTeam значение InTeamSize
136   Записывает в MaxReservations значение InMaxReservations
137   Записывает в ForceTeamNum значение InForceTeamNum
138   Вызывает Reservations.Empty(MaxReservations)
139   Записывает в bEnableRemovalRequests значение bInEnableRemovalRequests
140   Вызывает InitTeamArray()
141   Возвращает true
144 Возвращает false
```

<a id="sym-559140"></a>

## UPartyBeaconState::InitTeamArray

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 147 · function

```
void UPartyBeaconState::InitTeamArray()
```

AST · строки 147–165

```
149 Если (NumTeams > 1)
152   Записывает в ReservedHostTeamNum значение FMath::Rand() % NumTeams
154 Иначе
157   Записывает в ReservedHostTeamNum значение ForceTeamNum
160 Вызывает UE_LOGF(LogPartyBeacon, Display, "Beacon State: team count (%d), team size (%d), host team (%d)", NumTeams, NumPlayersPerTeam, ReservedHostTeamNum)
```

<a id="sym-559141"></a>

## UPartyBeaconState::ReconfigureTeamAndPlayerCount

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 167 · function

```
bool UPartyBeaconState::ReconfigureTeamAndPlayerCount(int32 InNumTeams,int32 InNumPlayersPerTeam,int32 InNumReservations)
```

AST · строки 167–224

```
169 Объявляет — bool bSuccess = false;
172 Если (NumConsumedReservations <= InNumReservations)
174   Объявляет — bool bTeamError = false;
176   Если (NumTeams > InNumTeams)
179     Цикл — for (int32 TeamIdx = InNumTeams; TeamIdx < NumTeams; TeamIdx++)
181       Если (GetNumPlayersOnTeam(TeamIdx) > 0)
183         Записывает в bTeamError значение true
184         Вызывает UE_LOGF(LogPartyBeacon, Warning, "Beacon has players on a team about to be removed.")
189   Объявляет — bool bTeamSizeError = false;
191   Если (NumPlayersPerTeam > InNumPlayersPerTeam)
193     Цикл — for (int32 TeamIdx = 0; TeamIdx<NumTeams; TeamIdx++)
195       Если (GetNumPlayersOnTeam(TeamIdx) > InNumPlayersPerTeam)
197         Записывает в bTeamSizeError значение true
198         Вызывает UE_LOGF(LogPartyBeacon, Warning, "Beacon has too many players on a team about to be resized.")
203   Если (!bTeamError && !bTeamSizeError)
205     Записывает в NumTeams значение InNumTeams
206     Записывает в NumPlayersPerTeam значение InNumPlayersPerTeam
207     Записывает в MaxReservations значение InNumReservations
209     Вызывает InitTeamArray()
210     Записывает в bSuccess значение true
212     Вызывает UE_LOGF(LogPartyBeacon, Display, "Reconfiguring to team count (%d), team size (%d)", NumTeams, NumPlayersPerTeam)
218 Иначе
220   Вызывает UE_LOGF(LogPartyBeacon, Warning, "Beacon has too many consumed reservations for this reconfiguration, ignoring request.")
223 Возвращает bSuccess
```

<a id="sym-559142"></a>

## UPartyBeaconState::SetCompetitiveIntegrity

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 226 · function

```
void UPartyBeaconState::SetCompetitiveIntegrity(bool bNewCompetitiveIntegrity)
```

Выполняет присваивание bRespectCompetitiveIntegrity из bNewCompetitiveIntegrity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 226–229

```
228 Записывает в bRespectCompetitiveIntegrity значение bNewCompetitiveIntegrity
```

<a id="sym-559143"></a>

## UPartyBeaconState::GetMaxAvailableTeamSize

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 231 · function

```
int32 UPartyBeaconState::GetMaxAvailableTeamSize() const
```

AST · строки 231–240

```
233 Объявляет — int32 MaxFreeSlots = 0;
235 Цикл — for (int32 TeamIdx = 0; TeamIdx < NumTeams; TeamIdx++)
237   Записывает в MaxFreeSlots значение FMath::Max<int32>(MaxFreeSlots, NumPlayersPerTeam - GetNumPlayersOnTeam(TeamIdx))
239 Возвращает MaxFreeSlots
```

<a id="sym-559144"></a>

## UPartyBeaconState::GetNumPlayersOnTeam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 242 · function

```
int32 UPartyBeaconState::GetNumPlayersOnTeam(int32 TeamIdx) const
```

AST · строки 242–263

```
244 Объявляет — int32 Result = 0;
245 Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num(); ResIdx++)
247   Объявляет — const FPartyReservation& Reservation = Reservations[ResIdx];
248   Если (Reservation.TeamNum == TeamIdx)
250     Цикл — for (int32 PlayerIdx = 0; PlayerIdx < Reservation.PartyMembers.Num(); PlayerIdx++)
252       Объявляет — const FPlayerReservation& PlayerEntry = Reservation.PartyMembers[PlayerIdx];
254       Если (PlayerEntry.UniqueId.IsValid())
257         Операция — Result++
262 Возвращает Result
```

<a id="sym-559145"></a>

## UPartyBeaconState::GetTeamForCurrentPlayer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 265 · function

```
int32 UPartyBeaconState::GetTeamForCurrentPlayer(const FUniqueNetId & PlayerId) const
```

AST · строки 265–294

```
267 Объявляет — int32 TeamNum = INDEX_NONE;
268 Если (PlayerId.IsValid())
270   Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num(); ResIdx++)
272     Объявляет — const FPartyReservation& Reservation = Reservations[ResIdx];
273     Цикл — for (int32 PlayerIdx = 0; PlayerIdx < Reservation.PartyMembers.Num(); PlayerIdx++)
276       Если (*Reservation.PartyMembers[PlayerIdx].UniqueId == PlayerId)
278         Записывает в TeamNum значение Reservation.TeamNum
279         Выходит из ближайшего цикла или switch — break;
284   Вызывает UE_LOGF(LogPartyBeacon, VeryVerbose, "Assigning player %ls to team %d", *PlayerId.ToString(), TeamNum)
288 Иначе
290   Вызывает UE_LOGF(LogPartyBeacon, Display, "Invalid player when attempting to find team assignment")
293 Возвращает TeamNum
```

<a id="sym-559146"></a>

## UPartyBeaconState::GetReservationTeamCount

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 296 · function

```
int32 UPartyBeaconState::GetReservationTeamCount() const
```

AST · строки 296–309

```
298 Объявляет — TSet<int32> Teams;
299 Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num(); ResIdx++)
301   Объявляет — const FPartyReservation& Reservation = Reservations[ResIdx];
302   Если (Reservation.TeamNum != INDEX_NONE)
304     Вызывает Teams.Add(Reservation.TeamNum)
308 Возвращает Teams.Num()
```

<a id="sym-559147"></a>

## UPartyBeaconState::GetPlayersOnTeam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 311 · function

```
int32 UPartyBeaconState::GetPlayersOnTeam(int32 TeamIndex,TArray<FUniqueNetIdRepl> & TeamMembers) const
```

AST · строки 311–336

```
313 Вызывает TeamMembers.Empty(NumPlayersPerTeam)
314 Если (TeamIndex < GetNumTeams())
316   Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num(); ResIdx++)
318     Объявляет — const FPartyReservation& Reservation = Reservations[ResIdx];
319     Если (Reservation.TeamNum == TeamIndex)
321       Цикл — for (int32 PlayerIdx = 0; PlayerIdx < Reservation.PartyMembers.Num(); PlayerIdx++)
323         Вызывает TeamMembers.Add(Reservation.PartyMembers[PlayerIdx].UniqueId)
328   Возвращает TeamMembers.Num()
330 Иначе
332   Вызывает UE_LOGF(LogPartyBeacon, Warning, "GetPlayersOnTeam: Invalid team index %d", TeamIndex)
335 Возвращает 0
```

<a id="sym-559148"></a>

## UPartyBeaconState::SetTeamAssignmentMethod

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 338 · function

```
void UPartyBeaconState::SetTeamAssignmentMethod(FName NewAssignmentMethod)
```

Выполняет присваивание TeamAssignmentMethod из NewAssignmentMethod. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 338–341

```
340 Записывает в TeamAssignmentMethod значение NewAssignmentMethod
```

<a id="sym-559149"></a>

## FTeamBalanceInfo::FTeamBalanceInfo

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 353 · function

```
FTeamBalanceInfo::FTeamBalanceInfo(int32 InTeamIdx,int32 InTeamSize)
```

AST · строки 353–356

```
354 Инициализирует — : TeamIdx(InTeamIdx), TeamSize(InTeamSize)
356 Пустое тело функции.
```

<a id="sym-559150"></a>

## FSortTeamSizeSmallestToLargest::operator ()

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 364 · function

```
bool FSortTeamSizeSmallestToLargest::operator ()(const FTeamBalanceInfo & A,const FTeamBalanceInfo & B) const
```

AST · строки 364–374

```
366 Если (A.TeamSize == B.TeamSize)
368   Возвращает (FMath::Rand() % 2) ? true : false
370 Иначе
372   Возвращает A.TeamSize < B.TeamSize
```

<a id="sym-559151"></a>

## UPartyBeaconState::GetTeamAssignment

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 377 · function

```
int32 UPartyBeaconState::GetTeamAssignment(const FPartyReservation & Party)
```

AST · строки 377–435

```
379 Если (NumTeams > 1)
381   Если (TeamAssignmentMethod == ETeamAssignmentMethod::Manual)
383     Объявляет — const int32 CurrentPlayersOnTeam = GetNumPlayersOnTeam(Party.TeamNum);
384     Если ((CurrentPlayersOnTeam + Party.PartyMembers.Num()) <= NumPlayersPerTeam)
387       Возвращает Party.TeamNum
389     Иначе
391       Вызывает UE_LOGF(LogPartyBeacon, Warning, "UPartyBeaconHost::GetTeamAssignment: manually assigned team %d has no room.", Party.TeamNum)
392       Возвращает INDEX_NONE
395   Иначе
397     Объявляет — TArray<FTeamBalanceInfo> PotentialTeamChoices;
398     Цикл — for (int32 TeamIdx = 0; TeamIdx < NumTeams; TeamIdx++)
400       Объявляет — const int32 CurrentPlayersOnTeam = GetNumPlayersOnTeam(TeamIdx);
401       Если ((CurrentPlayersOnTeam + Party.PartyMembers.Num()) <= NumPlayersPerTeam)
403         Операция — new (PotentialTeamChoices)FTeamBalanceInfo(TeamIdx, CurrentPlayersOnTeam)
408     Если (PotentialTeamChoices.Num() > 0)
410       Если (TeamAssignmentMethod == ETeamAssignmentMethod::Smallest)
412         Вызывает PotentialTeamChoices.Sort(FSortTeamSizeSmallestToLargest())
413         Возвращает PotentialTeamChoices[0].TeamIdx
415       Иначе
415         Если (TeamAssignmentMethod == ETeamAssignmentMethod::BestFit)
417           Вызывает PotentialTeamChoices.Sort(FSortTeamSizeSmallestToLargest())
418           Возвращает PotentialTeamChoices[PotentialTeamChoices.Num() - 1].TeamIdx
420         Иначе
420           Если (TeamAssignmentMethod == ETeamAssignmentMethod::Random)
422             Объявляет — int32 TeamIndex = FMath::Rand() % PotentialTeamChoices.Num();
423             Возвращает PotentialTeamChoices[TeamIndex].TeamIdx
426     Иначе
428       Вызывает UE_LOGF(LogPartyBeacon, Warning, "UPartyBeaconHost::GetTeamAssignment: couldn't find an open team for party members.")
429       Возвращает INDEX_NONE
434 Возвращает ForceTeamNum
```

<a id="sym-559152"></a>

## UPartyBeaconState::BestFitTeamAssignmentJiggle

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 437 · function

```
void UPartyBeaconState::BestFitTeamAssignmentJiggle()
```

AST · строки 437–474

```
439 Если (TeamAssignmentMethod == ETeamAssignmentMethod::BestFit && NumTeams > 1)
442   Вызывает UE_LOGF(LogPartyBeacon, Verbose, "UPartyBeaconState::BestFitTeamAssignmentJiggle NumTeams=%d", NumTeams)
443   Объявляет — TArray<FPartyReservation*> ReservationsToJiggle;
444   Вызывает ReservationsToJiggle.Reserve(Reservations.Num())
445   Перебор — for (FPartyReservation& Reservation : Reservations)
448     Если (Reservation.TeamNum != -1)
451       Записывает в Reservation.TeamNum значение -1
453       Вызывает ReservationsToJiggle.Add(&Reservation)
457   Вызывает ReservationsToJiggle.Sort([](const FPartyReservation& A, const FPartyReservation& B) { return B.PartyMembers.Num() < A.PartyMembers.Num(); } )
464   Перебор — for (FPartyReservation* Reservation : ReservationsToJiggle)
466     Записывает в Reservation->TeamNum значение GetTeamAssignment(*Reservation)
467     Если (Reservation->TeamNum == -1)
469       Вызывает UE_LOGF(LogPartyBeacon, Warning, "UPartyBeaconHost::BestFitTeamAssignmentJiggle: could not reassign to a team!")
472   Вызывает SanityCheckReservations(true)
```

<a id="sym-559153"></a>

## UPartyBeaconState::BestFitTeamAssignmentJiggle::__anona103a7660102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 458 · function

```
UPartyBeaconState::BestFitTeamAssignmentJiggle::__anona103a7660102(const FPartyReservation& A, const FPartyReservation& B)
```

Лямбда AST · строки 458–460

```
457 Захват лямбды — []
459 Возвращает B.PartyMembers.Num() < A.PartyMembers.Num()
```

<a id="sym-559154"></a>

## UPartyBeaconState::AreTeamsAvailable

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 476 · function

```
bool UPartyBeaconState::AreTeamsAvailable(const FPartyReservation & ReservationRequest) const
```

AST · строки 476–488

```
478 Объявляет — int32 IncomingPartySize = ReservationRequest.PartyMembers.Num();
479 Цикл — for (int32 TeamIdx = 0; TeamIdx < NumTeams; TeamIdx++)
481   Объявляет — const int32 CurrentPlayersOnTeam = GetNumPlayersOnTeam(TeamIdx);
482   Если ((CurrentPlayersOnTeam + IncomingPartySize) <= NumPlayersPerTeam)
484     Возвращает true
487 Возвращает false
```

<a id="sym-559155"></a>

## UPartyBeaconState::HasCrossplayOptOutReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 490 · function

```
bool UPartyBeaconState::HasCrossplayOptOutReservation() const
```

AST · строки 490–504

```
492 Перебор — for (const FPartyReservation& ExistingReservation : Reservations)
494   Перебор — for (const FPlayerReservation& ExistingPlayer : ExistingReservation.PartyMembers)
496     Если (!ExistingPlayer.bAllowCrossplay)
498       Возвращает true
503 Возвращает false
```

<a id="sym-559156"></a>

## UPartyBeaconState::GetReservationPlatformCount

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 506 · function

```
int32 UPartyBeaconState::GetReservationPlatformCount(const FString & InPlatform,bool bIncludeMappedPlatforms) const
```

AST · строки 506–529

```
508 Объявляет — int32 PlayerCount = 0;
509 Перебор — for (const FPartyReservation& ExistingReservation : Reservations)
511   Перебор — for (const FPlayerReservation& ExistingPlayer : ExistingReservation.PartyMembers)
513     Если (ExistingPlayer.Platform == InPlatform)
515       Операция — PlayerCount++
517     Иначе
517       Если (bIncludeMappedPlatforms)
519         Объявляет — const FPartyBeaconCrossplayPlatformMapping* const PlatformType = PlatformTypeMapping.FindByKey(ExistingPlayer.Platform);
520         Если (PlatformType && PlatformType->PlatformType == InPlatform)
522           Операция — PlayerCount++
528 Возвращает PlayerCount
```

<a id="sym-559157"></a>

## UPartyBeaconState::CrossPlayAllowed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 531 · function

```
bool UPartyBeaconState::CrossPlayAllowed(const FPartyReservation & ReservationRequest) const
```

AST · строки 531–642

```
533 Объявляет — bool bCrossplayAllowed = true;
535 Объявляет — bool bEveryoneAllowsCrossplay = true;
536 Объявляет — TSet<FString> ExistingPlatforms;
537 Перебор — for (const FPartyReservation& ExistingReservation : Reservations)
539   Перебор — for (const FPlayerReservation& ExistingPlayer : ExistingReservation.PartyMembers)
541     Обновляет bEveryoneAllowsCrossplay операцией &= с ExistingPlayer.bAllowCrossplay
542     Объявляет — const FPartyBeaconCrossplayPlatformMapping* const PlatformType = PlatformTypeMapping.FindByKey(ExistingPlayer.Platform);
543     Вызывает ExistingPlatforms.Add(PlatformType ? PlatformType->PlatformType : OSS_PLATFORM_NAME_OTHER)
547 Если (ExistingPlatforms.Num() > 0)
549   Объявляет — bool bPartyAllowsCrossplay = true;
550   Объявляет — TSet<FString> PartyPlatforms;
551   Перебор — for (const FPlayerReservation& Player : ReservationRequest.PartyMembers)
553     Обновляет bPartyAllowsCrossplay операцией &= с Player.bAllowCrossplay
554     Объявляет — const FPartyBeaconCrossplayPlatformMapping* const PlatformType = PlatformTypeMapping.FindByKey(Player.Platform);
555     Вызывает PartyPlatforms.Add(PlatformType ? PlatformType->PlatformType : OSS_PLATFORM_NAME_OTHER)
558   Объявляет — bool bHasIncompatibleCrossplay = false;
559   Объявляет — TMap<FString, FString> PlatformCrossplayRestrictionsMap;
560   Вызывает PlatformCrossplayRestrictionsMap.Reserve(PlatformCrossplayRestrictions.Num())
561   Перебор — for (const FString& PlatformCrossplayRestriction : PlatformCrossplayRestrictions)
563     Объявляет — FString PlatformWithRestriction;
564     Объявляет — FString RestrictedPlatformsAgainst;
565     Если (PlatformCrossplayRestriction.Split(TEXT("="), &PlatformWithRestriction, &RestrictedPlatformsAgainst))
567       Вызывает PlatformCrossplayRestrictionsMap.Emplace(MoveTemp(PlatformWithRestriction), MoveTemp(RestrictedPlatformsAgainst))
570   Перебор — for (const TPair<FString, FString>& PlatformCrossplayRestriction : PlatformCrossplayRestrictionsMap)
572     Если (ExistingPlatforms.Contains(PlatformCrossplayRestriction.Key))
574       Перебор — for (const FString& PartyPlatform : PartyPlatforms)
576         Если (PlatformCrossplayRestriction.Value.Contains(PartyPlatform))
578           Записывает в bHasIncompatibleCrossplay значение true
579           Выходит из ближайшего цикла или switch — break;
583     Иначе
583       Если (PartyPlatforms.Contains(PlatformCrossplayRestriction.Key))
585         Перебор — for (const FString& ExistingPlatform : ExistingPlatforms)
587           Если (PlatformCrossplayRestriction.Value.Contains(ExistingPlatform))
589             Записывает в bHasIncompatibleCrossplay значение true
590             Выходит из ближайшего цикла или switch — break;
594     Если (bHasIncompatibleCrossplay)
596       Выходит из ближайшего цикла или switch — break;
600   Объявляет — TSet<FString> Delta = PartyPlatforms.Intersect(ExistingPlatforms);
603   Объявляет — const bool bPartyAddsNewPlatform = (Delta.Num() != PartyPlatforms.Num());
607   Объявляет — const bool bNewPartyIsStrictSuperset = (Delta.Num() == ExistingPlatforms.Num());
610   Объявляет — const bool bCrossConsoleAllowed = (!bHasIncompatibleCrossplay) || (bHasIncompatibleCrossplay && !bRestrictCrossConsole);
612   Объявляет — const bool bExistingPlayersOk = (!bPartyAddsNewPlatform || (bPartyAddsNewPlatform && bEveryoneAllowsCrossplay));
614   Объявляет — const bool bIncomingPlayersOk = (bPartyAllowsCrossplay || bNewPartyIsStrictSuperset);
616   Записывает в bCrossplayAllowed значение bCrossConsoleAllowed && bExistingPlayersOk && bIncomingPlayersOk
618   Объявляет — FString ExistingStr;
619   Перебор — for (const FString& Existing : ExistingPlatforms)
621     Обновляет ExistingStr операцией += с Existing + TEXT("|")
623   Вызывает UE_LOGF(LogPartyBeacon, Verbose, "Existing: %ls", *ExistingStr)
625   Объявляет — FString PartyPlatformStr;
626   Перебор — for (const FString& PartyPlatform : PartyPlatforms)
628     Обновляет PartyPlatformStr операцией += с PartyPlatform + TEXT("|")
630   Вызывает UE_LOGF(LogPartyBeacon, Verbose, "NewParty: %ls", *PartyPlatformStr)
632   Вызывает UE_LOGF(LogPartyBeacon, Log, "UPartyBeaconState::CrossPlayAllowed bEveryoneAllowsCrossplay:%ls bPartyAllowsCrossplay:%ls bCrossConsoleAllowed:%ls bExistingPlayersOk:%ls bIncomingPlayersOk:%ls bCrossPlayAllowed:%ls", *LexToString(bEveryoneAllowsCrossplay), *LexToString(bPartyAllowsCrossplay), *LexToString(bCrossConsoleAllowed), *LexToString(bExistingPlayersOk), *LexToString(bIncomingPlayersOk), *LexToString(bCrossplayAllowed))
641 Возвращает bCrossplayAllowed
```

<a id="sym-559158"></a>

## UPartyBeaconState::DoesReservationFit

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 644 · function

```
bool UPartyBeaconState::DoesReservationFit(const FPartyReservation & ReservationRequest) const
```

AST · строки 644–657

```
646 Объявляет — const int32 IncomingPartySize = ReservationRequest.PartyMembers.Num();
647 Объявляет — bool bPartySizeOk = true;
648 Если (bRespectCompetitiveIntegrity)
650   Записывает в bPartySizeOk значение (IncomingPartySize > 0) && (IncomingPartySize <= NumPlayersPerTeam)
652 Объявляет — const bool bRoomForReservation = (NumConsumedReservations + IncomingPartySize ) <= MaxReservations;
654 Вызывает UE_LOGF(LogPartyBeacon, Verbose, "UPartyBeaconState::DoesReservationFit: Incoming Party Size: %d Num Players Per Team: %d NumConsumedReservations: %d MaxReservations: %d", IncomingPartySize, NumPlayersPerTeam, NumConsumedReservations, MaxReservations)
656 Возвращает bPartySizeOk && bRoomForReservation
```

<a id="sym-559159"></a>

## UPartyBeaconState::DoesModifiedReservationFit

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 659 · function

```
bool UPartyBeaconState::DoesModifiedReservationFit(const FPartyReservation & ExistingReservation,const TArray<FPlayerReservation> & NewPlayers) const
```

AST · строки 659–662

```
661 Возвращает GetRemainingReservations() - NewPlayers.Num() >= 0
```

<a id="sym-559160"></a>

## UPartyBeaconState::AddReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 664 · function

```
bool UPartyBeaconState::AddReservation(const FPartyReservation & ReservationRequest)
```

AST · строки 664–687

```
666 Если (UE_LOG_ACTIVE(LogPartyBeacon, Verbose))
668   Вызывает UE_LOGF(LogPartyBeacon, Verbose, "UPartyBeaconState::AddReservation")
669   Вызывает ReservationRequest.DumpUniqueIdsOnly()
671 Объявляет — int32 TeamAssignment = GetTeamAssignment(ReservationRequest);
672 Если (TeamAssignment != INDEX_NONE)
674   Объявляет — int32 IncomingPartySize = ReservationRequest.PartyMembers.Num();
676   Обновляет NumConsumedReservations операцией += с IncomingPartySize
677   Вызывает UE_LOGF(LogPartyBeacon, Verbose, "UPartyBeaconState::AddReservation: Setting NumConsumedReservations to %d", NumConsumedReservations)
678   Объявляет — int32 ResIdx = Reservations.Add(ReservationRequest);
679   Записывает в Reservations[ResIdx].TeamNum значение TeamAssignment
680   Вызывает SanityCheckReservations(false)
683   Вызывает BestFitTeamAssignmentJiggle()
686 Возвращает TeamAssignment != INDEX_NONE
```

<a id="sym-559161"></a>

## UPartyBeaconState::RemoveReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 689 · function

```
bool UPartyBeaconState::RemoveReservation(const FUniqueNetIdRepl & PartyLeader)
```

AST · строки 689–717

```
691 Объявляет — const int32 ExistingReservationIdx = GetExistingReservation(PartyLeader);
692 Если (ExistingReservationIdx != INDEX_NONE)
694   Обновляет NumConsumedReservations операцией -= с Reservations[ExistingReservationIdx].PartyMembers.Num()
695   Вызывает UE_LOGF(LogPartyBeacon, Verbose, "UPartyBeaconState::RemoveReservation: %ls, setting NumConsumedReservations to %d", *PartyLeader.ToString(), NumConsumedReservations)
697   Перебор — for (const FPlayerReservation& PlayerRes : Reservations[ExistingReservationIdx].PartyMembers)
699     Объявляет — FUniqueNetIdMatcher PlayerMatch(*PlayerRes.UniqueId);
700     Объявляет — int32 FoundIdx = PlayersPendingJoin.IndexOfByPredicate(PlayerMatch);
701     Если (FoundIdx != INDEX_NONE)
703       Вызывает PlayersPendingJoin.RemoveAtSwap(FoundIdx)
707   Вызывает Reservations.RemoveAtSwap(ExistingReservationIdx)
709   Вызывает SanityCheckReservations(false)
712   Вызывает BestFitTeamAssignmentJiggle()
713   Возвращает true
716 Возвращает false
```

<a id="sym-559162"></a>

## UPartyBeaconState::RegisterAuthTicket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 719 · function

```
void UPartyBeaconState::RegisterAuthTicket(const FUniqueNetIdRepl & InPartyMemberId,const FString & InAuthTicket)
```

AST · строки 719–757

```
721 Если (InPartyMemberId.IsValid() && !InAuthTicket.IsEmpty())
723   Объявляет — bool bFoundReservation = false;
725   Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num() && !bFoundReservation; ResIdx++)
727     Объявляет — FPartyReservation& ReservationEntry = Reservations[ResIdx];
729     Объявляет — FPlayerReservation* PlayerRes = ReservationEntry.PartyMembers.FindByPredicate( [InPartyMemberId](const FPlayerReservation& ExistingPlayerRes) { return InPartyMemberId == ExistingPlayerRes.UniqueId; });
735     Если (PlayerRes)
737       Если (PlayerRes->ValidationStr.IsEmpty())
739         Вызывает UE_LOGF(LogPartyBeacon, VeryVerbose, "Setting auth ticket for member %ls.", *InPartyMemberId.ToDebugString())
741       Иначе
741         Если (PlayerRes->ValidationStr != InAuthTicket)
743           Вызывает UE_LOGF(LogPartyBeacon, Warning, "Auth ticket changing for member %ls.", *InPartyMemberId.ToDebugString())
746       Записывает в PlayerRes->ValidationStr значение InAuthTicket
747       Записывает в bFoundReservation значение true
748       Выходит из ближайшего цикла или switch — break;
752   Если (!bFoundReservation)
754     Вызывает UE_LOGF(LogPartyBeacon, Warning, "Found no reservation for player %ls, while registering auth ticket.", *InPartyMemberId.ToDebugString())
```

<a id="sym-559163"></a>

## UPartyBeaconState::RegisterAuthTicket::__anona103a7660202

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 731 · function

```
UPartyBeaconState::RegisterAuthTicket::__anona103a7660202(const FPlayerReservation& ExistingPlayerRes)
```

Лямбда AST · строки 731–733

```
730 Захват лямбды — [InPartyMemberId]
732 Возвращает InPartyMemberId == ExistingPlayerRes.UniqueId
```

<a id="sym-559164"></a>

## UPartyBeaconState::UpdatePartyLeader

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 759 · function

```
void UPartyBeaconState::UpdatePartyLeader(const FUniqueNetIdRepl & InPartyMemberId,const FUniqueNetIdRepl & NewPartyLeaderId)
```

AST · строки 759–865

```
761 Если (InPartyMemberId.IsValid() && NewPartyLeaderId.IsValid())
763   Объявляет — int32 PartyMemberReservationIdx = GetExistingReservationContainingMember(InPartyMemberId);
765   Если (PartyMemberReservationIdx != INDEX_NONE)
767     Объявляет — int32 PartLeaderAsMemberReservationIdx = GetExistingReservationContainingMember(NewPartyLeaderId);
768     Объявляет — int32 NewPartyLeaderReservationIdx = GetExistingReservation(NewPartyLeaderId);
769     Объявляет — bool Promotion = false;
771     Если (PartyMemberReservationIdx == PartLeaderAsMemberReservationIdx && (InPartyMemberId != NewPartyLeaderId))
773       Объявляет — FPartyReservation* SharedReservation = &Reservations[PartLeaderAsMemberReservationIdx];
774       Если (SharedReservation->PartyLeader == InPartyMemberId)
776         Записывает в SharedReservation->PartyLeader значение NewPartyLeaderId
777         Записывает в Promotion значение true
780     Если (Promotion == false)
784       Если (NewPartyLeaderReservationIdx != PartyMemberReservationIdx)
786         Объявляет — FPartyReservation* PriorReservation = &Reservations[PartyMemberReservationIdx];
787         Объявляет — FPartyReservation* DestinationReservation = (NewPartyLeaderReservationIdx != INDEX_NONE) ? &Reservations[NewPartyLeaderReservationIdx] : nullptr;
790         Если (!DestinationReservation || DestinationReservation->CanPlayerMigrateFromReservation(*PriorReservation))
793           Объявляет — int32 PriorPlayerReservationIdx = PriorReservation->PartyMembers.IndexOfByPredicate([&InPartyMemberId](const FPlayerReservation& ExistingPlayerRes) { return InPartyMemberId == ExistingPlayerRes.UniqueId; });
797           Если (ensure(PriorPlayerReservationIdx != INDEX_NONE))
800             Объявляет — FPlayerReservation PlayerReservation = PriorReservation->PartyMembers[PriorPlayerReservationIdx];
803             Вызывает PriorReservation->RemovePartyMemberAtIndex(PriorPlayerReservationIdx)
807             Если (DestinationReservation)
809               Вызывает UE_LOGF(LogPartyBeacon, Verbose, "UpdatePartyLeader:  Moving player %ls from reservation under party leader %ls, to reservation under party leader %ls", *InPartyMemberId.ToString(), *PriorReservation->PartyLeader.ToString(), *NewPartyLeaderId.ToString())
811               Вызывает DestinationReservation->PartyMembers.Add(MoveTemp(PlayerReservation))
813             Иначе
815               Вызывает UE_LOGF(LogPartyBeacon, Verbose, "UpdatePartyLeader:  Moving player %ls from reservation under party leader %ls, to new reservation with leader %ls", *InPartyMemberId.ToString(), *PriorReservation->PartyLeader.ToString(), *NewPartyLeaderId.ToString())
819               Объявляет — FPartyReservation NewReservation;
820               Записывает в NewReservation.TeamNum значение PriorReservation->TeamNum
821               Записывает в NewReservation.PartyLeader значение NewPartyLeaderId
822               Вызывает NewReservation.PartyMembers.Add(MoveTemp(PlayerReservation))
824               Вызывает Reservations.Add(MoveTemp(NewReservation))
827               Записывает в PriorReservation значение &Reservations[PartyMemberReservationIdx]
831             Если (PriorReservation->PartyMembers.Num() == 0)
833               Вызывает UE_LOGF(LogPartyBeacon, Verbose, "UpdatePartyLeader:  Removing now empty reservation that had party leader %ls", *PriorReservation->PartyLeader.ToString())
834               Вызывает Reservations.RemoveAtSwap(PartyMemberReservationIdx)
835               Записывает в PriorReservation значение nullptr
840             Вызывает SanityCheckReservations(false)
842           Иначе
844             Вызывает UE_LOGF(LogPartyBeacon, Warning, "UpdatePartyLeader:  Member %ls not found in their own reservation!", *InPartyMemberId.ToDebugString())
847         Иначе
849           Вызывает UE_LOGF(LogPartyBeacon, Warning, "UpdatePartyLeader:  Unable to migrate player %ls from reservation under leader %ls to existing reservation with leader %ls", *InPartyMemberId.ToString(), *PriorReservation->PartyLeader.ToString(), *NewPartyLeaderId.ToString())
853       Иначе
855         Вызывает UE_LOGF(LogPartyBeacon, VeryVerbose, "UpdatePartyLeader:  Player %ls already under party leader %ls, no action taken", *InPartyMemberId.ToString(), *NewPartyLeaderId.ToString())
860   Иначе
862     Вызывает UE_LOGF(LogPartyBeacon, Warning, "UpdatePartyLeader:  No reservation found for player %ls!", *InPartyMemberId.ToDebugString())
```

<a id="sym-559165"></a>

## UPartyBeaconState::UpdatePartyLeader::__anona103a7660302

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 794 · function

```
UPartyBeaconState::UpdatePartyLeader::__anona103a7660302(const FPlayerReservation& ExistingPlayerRes)
```

Лямбда AST · строки 794–796

```
793 Захват лямбды — [&InPartyMemberId]
795 Возвращает InPartyMemberId == ExistingPlayerRes.UniqueId
```

<a id="sym-559166"></a>

## UPartyBeaconState::SwapTeams

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 867 · function

```
bool UPartyBeaconState::SwapTeams(const FUniqueNetIdRepl & PartyLeader,const FUniqueNetIdRepl & OtherPartyLeader)
```

AST · строки 867–903

```
869 Объявляет — bool bSuccess = false;
871 Объявляет — const int32 ResIdx = GetExistingReservation(PartyLeader);
872 Объявляет — const int32 OtherResIdx = GetExistingReservation(OtherPartyLeader);
874 Если (ResIdx != INDEX_NONE && OtherResIdx != INDEX_NONE)
876   Объявляет — FPartyReservation& PartyRes = Reservations[ResIdx];
877   Объявляет — FPartyReservation& OtherPartyRes = Reservations[OtherResIdx];
878   Если (PartyRes.TeamNum != OtherPartyRes.TeamNum)
880     Объявляет — int32 TeamSize = GetNumPlayersOnTeam(PartyRes.TeamNum);
881     Объявляет — int32 OtherTeamSize = GetNumPlayersOnTeam(OtherPartyRes.TeamNum);
884     Объявляет — bool bValidTeamSizeA = (PartyRes.PartyMembers.Num() + (OtherTeamSize - OtherPartyRes.PartyMembers.Num())) <= NumPlayersPerTeam;
885     Объявляет — bool bValidTeamSizeB = (OtherPartyRes.PartyMembers.Num() + (TeamSize - PartyRes.PartyMembers.Num())) <= NumPlayersPerTeam;
887     Если (bValidTeamSizeA && bValidTeamSizeB)
889       Если (UE_LOG_ACTIVE(LogPartyBeacon, Verbose))
891         Вызывает UE_LOGF(LogPartyBeacon, Verbose, "UPartyBeaconState::SwapTeams: %ls %ls", *PartyLeader.ToString(), *OtherPartyLeader.ToString())
892         Вызывает PartyRes.Dump()
893         Вызывает OtherPartyRes.Dump()
895       Вызывает Swap(PartyRes.TeamNum, OtherPartyRes.TeamNum)
896       Вызывает SanityCheckReservations(false)
897       Записывает в bSuccess значение true
902 Возвращает bSuccess
```

<a id="sym-559167"></a>

## UPartyBeaconState::ChangeTeam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 905 · function

```
bool UPartyBeaconState::ChangeTeam(const FUniqueNetIdRepl & PartyLeader,int32 NewTeamNum)
```

AST · строки 905–930

```
907 Объявляет — bool bSuccess = false;
909 Если (NewTeamNum >= 0 && NewTeamNum < NumTeams)
911   Объявляет — int32 ResIdx = GetExistingReservation(PartyLeader);
912   Если (ResIdx != INDEX_NONE)
914     Объявляет — FPartyReservation& PartyRes = Reservations[ResIdx];
915     Если (PartyRes.TeamNum != NewTeamNum)
917       Объявляет — int32 OtherTeamSize = GetNumPlayersOnTeam(NewTeamNum);
918       Объявляет — bool bValidTeamSize = (PartyRes.PartyMembers.Num() + OtherTeamSize) <= NumPlayersPerTeam;
920       Если (bValidTeamSize)
922         Записывает в PartyRes.TeamNum значение NewTeamNum
923         Записывает в bSuccess значение true
929 Возвращает bSuccess
```

<a id="sym-559168"></a>

## UPartyBeaconState::RemovePlayer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 932 · function

```
bool UPartyBeaconState::RemovePlayer(const FUniqueNetIdRepl & PlayerId)
```

AST · строки 932–1011

```
934 Вызывает UE_LOGF(LogPartyBeacon, VeryVerbose, "UPartyBeaconState::RemovePlayer: %ls", *PlayerId.ToDebugString())
935 Объявляет — bool bWasRemoved = false;
937 Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num() && !bWasRemoved; ResIdx++)
939   Объявляет — FPartyReservation& Reservation = Reservations[ResIdx];
942   Если ((Reservation.PartyLeader == PlayerId) && (Reservation.PartyMembers.Num() > 1))
944     Вызывает UE_LOGF(LogPartyBeacon, Display, "UPartyBeaconState::RemovePlayer: Party leader %ls has left the party, %d members in reservation", *PlayerId.ToString(), Reservation.PartyMembers.Num())
945     Если (UE_LOG_ACTIVE(LogPartyBeacon, Verbose))
947       Вызывает Reservation.Dump()
950     Объявляет — bool bAnyMemberPromoted = false;
951     Цикл — for (int32 PlayerIdx = 0; PlayerIdx < Reservation.PartyMembers.Num(); PlayerIdx++)
953       Объявляет — FPlayerReservation& PlayerEntry = Reservation.PartyMembers[PlayerIdx];
954       Если (PlayerEntry.UniqueId != Reservation.PartyLeader && PlayerEntry.UniqueId.IsValid() && GetExistingReservation(PlayerEntry.UniqueId) == INDEX_NONE)
959         Вызывает UE_LOGF(LogPartyBeacon, Display, "UPartyBeaconState::RemovePlayer: Promoting member %ls to leader", *PlayerEntry.UniqueId.ToDebugString())
960         Записывает в Reservation.PartyLeader значение PlayerEntry.UniqueId
961         Записывает в bAnyMemberPromoted значение true
962         Выходит из ближайшего цикла или switch — break;
965     Если (!bAnyMemberPromoted)
967       Вызывает UE_LOGF(LogPartyBeacon, Display, "UPartyBeaconState::RemovePlayer: Failed to find a player to promote to leader")
970     Вызывает SanityCheckReservations(true)
974   Цикл — for (int32 PlayerIdx = 0; PlayerIdx < Reservation.PartyMembers.Num(); PlayerIdx++)
976     Объявляет — FPlayerReservation& PlayerEntry = Reservation.PartyMembers[PlayerIdx];
977     Если (PlayerEntry.UniqueId == PlayerId)
980       Вызывает Reservation.RemovePartyMemberAtIndex(PlayerIdx--)
981       Записывает в bWasRemoved значение true
984       Операция — NumConsumedReservations--
985       Если (UE_LOG_ACTIVE(LogPartyBeacon, Verbose))
987         Вызывает UE_LOGF(LogPartyBeacon, Verbose, "UPartyBeaconState::RemovePlayer: Player found in reservation with leader %ls, setting NumConsumedReservations to %d", *Reservation.PartyLeader.ToString(), NumConsumedReservations)
988         Вызывает Reservation.Dump()
990       Вызывает SanityCheckReservations(true)
995   Если (Reservation.PartyMembers.Num() == 0)
997     Вызывает UE_LOGF(LogPartyBeacon, Verbose, "UPartyBeaconState::RemovePlayer: Empty reservation found with leader %ls, removing", *Reservation.PartyLeader.ToString())
998     Вызывает Reservations.RemoveAtSwap(ResIdx--)
1002 Если (bWasRemoved)
1005   Вызывает UE_LOGF(LogPartyBeacon, Verbose, "UPartyBeaconState::RemovePlayer: Player removed, calling BestFitTeamAssignmentJiggle")
1006   Вызывает BestFitTeamAssignmentJiggle()
1009 Вызывает SanityCheckReservations(false)
1010 Возвращает bWasRemoved
```

<a id="sym-559169"></a>

## UPartyBeaconState::GetExistingReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 1013 · function

```
int32 UPartyBeaconState::GetExistingReservation(const FUniqueNetIdRepl & PartyLeader) const
```

AST · строки 1013–1027

```
1015 Объявляет — int32 Result = INDEX_NONE;
1016 Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num(); ResIdx++)
1018   Объявляет — const FPartyReservation& ReservationEntry = Reservations[ResIdx];
1019   Если (ReservationEntry.PartyLeader == PartyLeader)
1021     Записывает в Result значение ResIdx
1022     Выходит из ближайшего цикла или switch — break;
1026 Возвращает Result
```

<a id="sym-559170"></a>

## UPartyBeaconState::GetExistingReservationContainingMember

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 1029 · function

```
int32 UPartyBeaconState::GetExistingReservationContainingMember(const FUniqueNetIdRepl & PartyMember) const
```

AST · строки 1029–1046

```
1031 Объявляет — int32 Result = INDEX_NONE;
1032 Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num(); ResIdx++)
1034   Объявляет — const FPartyReservation& ReservationEntry = Reservations[ResIdx];
1035   Перебор — for (const FPlayerReservation& PlayerReservation : ReservationEntry.PartyMembers)
1037     Если (PlayerReservation.UniqueId == PartyMember)
1039       Записывает в Result значение ResIdx
1040       Выходит из ближайшего цикла или switch — break;
1045 Возвращает Result
```

<a id="sym-559171"></a>

## UPartyBeaconState::UpdateMemberPlatform

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 1048 · function

```
bool UPartyBeaconState::UpdateMemberPlatform(const FUniqueNetIdRepl & PartyMember,const FString & PlatformName)
```

AST · строки 1048–1069

```
1050 Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num(); ResIdx++)
1052   Объявляет — FPartyReservation& ReservationEntry = Reservations[ResIdx];
1053   Перебор — for (FPlayerReservation& PlayerReservation : ReservationEntry.PartyMembers)
1055     Если (PlayerReservation.UniqueId == PartyMember)
1057       Если (!PlatformName.IsEmpty())
1059         Записывает в PlayerReservation.Platform значение PlatformName
1062       Возвращает true
1068 Возвращает false
```

<a id="sym-559172"></a>

## UPartyBeaconState::PlayerHasReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 1071 · function

```
bool UPartyBeaconState::PlayerHasReservation(const FUniqueNetId & PlayerId) const
```

AST · строки 1071–1089

```
1073 Объявляет — bool bFound = false;
1075 Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num(); ResIdx++)
1077   Объявляет — const FPartyReservation& ReservationEntry = Reservations[ResIdx];
1078   Цикл — for (int32 PlayerIdx = 0; PlayerIdx < ReservationEntry.PartyMembers.Num(); PlayerIdx++)
1080     Если (*ReservationEntry.PartyMembers[PlayerIdx].UniqueId == PlayerId)
1082       Записывает в bFound значение true
1083       Выходит из ближайшего цикла или switch — break;
1088 Возвращает bFound
```

<a id="sym-559173"></a>

## UPartyBeaconState::GetPlayerValidation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 1091 · function

```
bool UPartyBeaconState::GetPlayerValidation(const FUniqueNetId & PlayerId,FString & OutValidation) const
```

AST · строки 1091–1111

```
1093 Объявляет — bool bFound = false;
1094 Записывает в OutValidation значение FString()
1096 Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num() && !bFound; ResIdx++)
1098   Объявляет — const FPartyReservation& ReservationEntry = Reservations[ResIdx];
1099   Цикл — for (int32 PlayerIdx = 0; PlayerIdx < ReservationEntry.PartyMembers.Num(); PlayerIdx++)
1101     Если (*ReservationEntry.PartyMembers[PlayerIdx].UniqueId == PlayerId)
1103       Записывает в OutValidation значение ReservationEntry.PartyMembers[PlayerIdx].ValidationStr
1104       Записывает в bFound значение true
1105       Выходит из ближайшего цикла или switch — break;
1110 Возвращает bFound
```

<a id="sym-559174"></a>

## UPartyBeaconState::GetPartyLeader

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 1113 · function

```
bool UPartyBeaconState::GetPartyLeader(const FUniqueNetIdRepl & InPartyMemberId,FUniqueNetIdRepl & OutPartyLeaderId) const
```

AST · строки 1113–1145

```
1115 Объявляет — bool bFoundReservation = false;
1117 Если (InPartyMemberId.IsValid())
1119   Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num() && !bFoundReservation; ResIdx++)
1121     Объявляет — const FPartyReservation& ReservationEntry = Reservations[ResIdx];
1123     Объявляет — const FPlayerReservation* PlayerRes = ReservationEntry.PartyMembers.FindByPredicate( [InPartyMemberId](const FPlayerReservation& ExistingPlayerRes) { return InPartyMemberId == ExistingPlayerRes.UniqueId; });
1129     Если (PlayerRes)
1131       Вызывает UE_LOGF(LogPartyBeacon, Display, "Found party leader for member %ls.", *InPartyMemberId.ToDebugString())
1132       Записывает в OutPartyLeaderId значение ReservationEntry.PartyLeader
1133       Записывает в bFoundReservation значение true
1134       Выходит из ближайшего цикла или switch — break;
1138   Если (!bFoundReservation)
1140     Вызывает UE_LOGF(LogPartyBeacon, Warning, "Found no reservation for player %ls, while looking for party leader.", *InPartyMemberId.ToDebugString())
1144 Возвращает bFoundReservation
```

<a id="sym-559175"></a>

## UPartyBeaconState::GetPartyLeader::__anona103a7660402

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 1125 · function

```
UPartyBeaconState::GetPartyLeader::__anona103a7660402(const FPlayerReservation& ExistingPlayerRes)
```

Лямбда AST · строки 1125–1127

```
1124 Захват лямбды — [InPartyMemberId]
1126 Возвращает InPartyMemberId == ExistingPlayerRes.UniqueId
```

<a id="sym-559176"></a>

## UPartyBeaconState::DumpReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 1147 · function

```
void UPartyBeaconState::DumpReservations() const
```

AST · строки 1147–1174

```
1149 Объявляет — FUniqueNetIdRepl NetId;
1150 Объявляет — FPlayerReservation PlayerRes;
1152 Вызывает UE_LOGF(LogPartyBeacon, Display, "Session that reservations are for: %ls", *SessionName.ToString())
1153 Вызывает UE_LOGF(LogPartyBeacon, Display, "Number of teams: %d", NumTeams)
1154 Вызывает UE_LOGF(LogPartyBeacon, Display, "Number players per team: %d", NumPlayersPerTeam)
1155 Вызывает UE_LOGF(LogPartyBeacon, Display, "Number total reservations: %d", MaxReservations)
1156 Вызывает UE_LOGF(LogPartyBeacon, Display, "Number consumed reservations: %d", NumConsumedReservations)
1157 Вызывает UE_LOGF(LogPartyBeacon, Display, "Number of party reservations: %d", Reservations.Num())
1160 Цикл — for (int32 PartyIndex = 0; PartyIndex < Reservations.Num(); PartyIndex++)
1162   Записывает в NetId значение Reservations[PartyIndex].PartyLeader
1163   Вызывает UE_LOGF(LogPartyBeacon, Display, "\t Party leader: %ls", *NetId->ToDebugString())
1164   Вызывает UE_LOGF(LogPartyBeacon, Display, "\t Party team: %d", Reservations[PartyIndex].TeamNum)
1165   Вызывает UE_LOGF(LogPartyBeacon, Display, "\t Party size: %d", Reservations[PartyIndex].PartyMembers.Num())
1167   Цикл — for (int32 MemberIndex = 0; MemberIndex < Reservations[PartyIndex].PartyMembers.Num(); MemberIndex++)
1169     Записывает в PlayerRes значение Reservations[PartyIndex].PartyMembers[MemberIndex]
1170     Вызывает UE_LOGF(LogPartyBeacon, Display, "\t  Party member: %ls [%ls] Cross: %ls", *PlayerRes.UniqueId->ToString(), *PlayerRes.Platform, *LexToString(PlayerRes.bAllowCrossplay))
1173 Вызывает UE_LOGF(LogPartyBeacon, Display, "")
```

<a id="sym-559177"></a>

## UPartyBeaconState::SanityCheckReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/PartyBeaconState.cpp, строка 1176 · function

```
void UPartyBeaconState::SanityCheckReservations(const bool bIgnoreEmptyReservations) const
```

AST · строки 1176–1218

```
1178 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1180   Объявляет — TMap<FUniqueNetIdRepl, FUniqueNetIdRepl> PlayersInReservation;
1181   Перебор — for (const FPartyReservation& Reservation : Reservations)
1183     Если (!Reservation.PartyLeader.IsValid())
1185       Вызывает DumpReservations()
1186       Вызывает checkf(false, TEXT("Reservation does not have valid party leader!"))
1188     Если (Reservation.PartyMembers.Num() == 0 && !bIgnoreEmptyReservations)
1190       Вызывает DumpReservations()
1191       Вызывает checkf(false, TEXT("Reservation under leader %s has no members!"), *Reservation.PartyLeader.ToString())
1193     Перебор — for (const FPlayerReservation& PlayerReservation : Reservation.PartyMembers)
1195       Если (PlayerReservation.UniqueId.IsValid())
1197         Объявляет — const FUniqueNetIdRepl* const ExistingReservationLeader = PlayersInReservation.Find(PlayerReservation.UniqueId);
1198         Если (ExistingReservationLeader != nullptr)
1200           Если (*ExistingReservationLeader == Reservation.PartyLeader)
1202             Вызывает DumpReservations()
1203             Вызывает checkf(false, TEXT("Player %s is in reservation with leader %s multiple times!"), *PlayerReservation.UniqueId.ToString(), *Reservation.PartyLeader.ToString())
1206           Иначе
1208             Вызывает DumpReservations()
1209             Вызывает checkf(false, TEXT("Player %s is in multiple reservations (with leader %s and %s)!"), *PlayerReservation.UniqueId.ToString(), *(*ExistingReservationLeader).ToString(), *Reservation.PartyLeader.ToString())
1213         Вызывает PlayersInReservation.Add(PlayerReservation.UniqueId, Reservation.PartyLeader)
```

<a id="sym-559178"></a>

## UQuitMatchCallbackProxy::UQuitMatchCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/QuitMatchCallbackProxy.cpp, строка 11 · function

```
UQuitMatchCallbackProxy::UQuitMatchCallbackProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-559179"></a>

## UQuitMatchCallbackProxy::~UQuitMatchCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/QuitMatchCallbackProxy.cpp, строка 16 · function

```
UQuitMatchCallbackProxy::~UQuitMatchCallbackProxy()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-559180"></a>

## UQuitMatchCallbackProxy::QuitMatch

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/QuitMatchCallbackProxy.cpp, строка 20 · function

```
UQuitMatchCallbackProxy * UQuitMatchCallbackProxy::QuitMatch(UObject * WorldContextObject,APlayerController * PlayerController,FString MatchID,EMPMatchOutcome::Outcome Outcome,int32 TurnTimeoutInSeconds)
```

AST · строки 20–29

```
22 Объявляет — UQuitMatchCallbackProxy* Proxy = NewObject<UQuitMatchCallbackProxy>();
23 Записывает в Proxy->PlayerControllerWeakPtr значение PlayerController
24 Записывает в Proxy->WorldContextObject значение WorldContextObject
25 Записывает в Proxy->MatchID значение MatchID
26 Записывает в Proxy->Outcome значение Outcome
27 Записывает в Proxy->TurnTimeoutInSeconds значение TurnTimeoutInSeconds
28 Возвращает Proxy
```

<a id="sym-559181"></a>

## UQuitMatchCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/QuitMatchCallbackProxy.cpp, строка 31 · function

```
void UQuitMatchCallbackProxy::Activate()
```

AST · строки 31–63

```
33 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("QuitMatch"), WorldContextObject);
34 Вызывает Helper.QueryIDFromPlayerController(PlayerControllerWeakPtr.Get())
36 Если (Helper.IsValid())
38   Объявляет — IOnlineTurnBasedPtr OnlineTurnBasedPtr = Helper.OnlineSub->GetTurnBasedInterface();
39   Если (OnlineTurnBasedPtr.IsValid())
41     Объявляет — FTurnBasedMatchPtr Match = OnlineTurnBasedPtr->GetMatchWithID(MatchID);
42     Если (Match.IsValid())
44       Объявляет — FQuitMatchSignature QuitMatchSignature;
45       Вызывает QuitMatchSignature.BindUObject(this, &UQuitMatchCallbackProxy::QuitMatchDelegate)
46       Вызывает Match->QuitMatch(Outcome, TurnTimeoutInSeconds, QuitMatchSignature)
47       Завершает вызов без значения
49     Иначе
51       Объявляет — FString Message = FString::Printf(TEXT("Match ID %s not found"), *MatchID);
52       Вызывает FFrame::KismetExecutionMessage(*Message, ELogVerbosity::Warning)
55   Иначе
57     Вызывает FFrame::KismetExecutionMessage(TEXT("Turn Based Matches not supported by Online Subsystem"), ELogVerbosity::Warning)
62 Вызывает OnFailure.Broadcast()
```

<a id="sym-559182"></a>

## UQuitMatchCallbackProxy::QuitMatchDelegate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/QuitMatchCallbackProxy.cpp, строка 65 · function

```
void UQuitMatchCallbackProxy::QuitMatchDelegate(FString InMatchID,bool Succeeded)
```

AST · строки 65–75

```
67 Если (Succeeded)
69   Вызывает OnSuccess.Broadcast()
71 Иначе
73   Вызывает OnFailure.Broadcast()
```

<a id="sym-559183"></a>

## UShowLoginUICallbackProxy::UShowLoginUICallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/ShowLoginUICallbackProxy.cpp, строка 13 · function

```
UShowLoginUICallbackProxy::UShowLoginUICallbackProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–17

```
14 Инициализирует — : Super(ObjectInitializer) , WorldContextObject(nullptr)
16 Пустое тело функции.
```

<a id="sym-559184"></a>

## UShowLoginUICallbackProxy::ShowExternalLoginUI

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/ShowLoginUICallbackProxy.cpp, строка 19 · function

```
UShowLoginUICallbackProxy * UShowLoginUICallbackProxy::ShowExternalLoginUI(UObject * WorldContextObject,APlayerController * InPlayerController)
```

AST · строки 19–25

```
21 Объявляет — UShowLoginUICallbackProxy* Proxy = NewObject<UShowLoginUICallbackProxy>();
22 Записывает в Proxy->PlayerControllerWeakPtr значение InPlayerController
23 Записывает в Proxy->WorldContextObject значение WorldContextObject
24 Возвращает Proxy
```

<a id="sym-559185"></a>

## UShowLoginUICallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/ShowLoginUICallbackProxy.cpp, строка 27 · function

```
void UShowLoginUICallbackProxy::Activate()
```

AST · строки 27–69

```
29 Объявляет — APlayerController* MyPlayerController = PlayerControllerWeakPtr.Get();
30 Если (!MyPlayerController)
32   Вызывает FFrame::KismetExecutionMessage(TEXT("A player controller must be provided in order to show the external login UI."), ELogVerbosity::Warning)
33   Вызывает OnFailure.Broadcast(MyPlayerController)
34   Завершает вызов без значения
37 Объявляет — const FOnlineSubsystemBPCallHelper Helper(TEXT("ShowLoginUI"), WorldContextObject);
39 Если (Helper.OnlineSub == nullptr)
41   Вызывает OnFailure.Broadcast(MyPlayerController)
42   Завершает вызов без значения
45 Объявляет — IOnlineExternalUIPtr OnlineExternalUI = Helper.OnlineSub->GetExternalUIInterface();
46 Если (!OnlineExternalUI.IsValid())
48   Вызывает FFrame::KismetExecutionMessage(TEXT("External UI not supported by the current online subsystem"), ELogVerbosity::Warning)
49   Вызывает OnFailure.Broadcast(MyPlayerController)
50   Завершает вызов без значения
53 Объявляет — const ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(MyPlayerController->Player);
54 Если (LocalPlayer == nullptr)
56   Вызывает FFrame::KismetExecutionMessage(TEXT("Can only show login UI for local players"), ELogVerbosity::Warning)
57   Вызывает OnFailure.Broadcast(MyPlayerController)
58   Завершает вызов без значения
61 Объявляет — const bool bWaitForDelegate = OnlineExternalUI->ShowLoginUI(LocalPlayer->GetControllerId(), false, false, FOnLoginUIClosedDelegate::CreateUObject(this, &UShowLoginUICallbackProxy::OnShowLoginUICompleted));
64 Если (!bWaitForDelegate)
66   Вызывает FFrame::KismetExecutionMessage(TEXT("The online subsystem couldn't show its login UI"), ELogVerbosity::Log)
67   Вызывает OnFailure.Broadcast(MyPlayerController)
```

<a id="sym-559186"></a>

## UShowLoginUICallbackProxy::OnShowLoginUICompleted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/ShowLoginUICallbackProxy.cpp, строка 71 · function

```
void UShowLoginUICallbackProxy::OnShowLoginUICompleted(FUniqueNetIdPtr UniqueId,int LocalPlayerNum,const FOnlineError & Error)
```

AST · строки 71–98

```
74 Объявляет — APlayerController* MyPlayerController = PlayerControllerWeakPtr.Get();
76 Если (MyPlayerController != nullptr)
78   Объявляет — ULocalPlayer* LocalPlayer = MyPlayerController->GetLocalPlayer();
79   Если (LocalPlayer != nullptr)
81     Вызывает LocalPlayer->SetCachedUniqueNetId(FUniqueNetIdRepl(UniqueId))
84   Если (MyPlayerController->PlayerState != nullptr)
86     Вызывает MyPlayerController->PlayerState->SetUniqueId(FUniqueNetIdRepl(UniqueId))
90 Если (UniqueId.IsValid() && UniqueId->IsValid())
92   Вызывает OnSuccess.Broadcast(MyPlayerController)
94 Иначе
96   Вызывает OnFailure.Broadcast(MyPlayerController)
```

<a id="sym-559187"></a>

## ASpectatorBeaconClient::ASpectatorBeaconClient

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 51 · function

```
ASpectatorBeaconClient::ASpectatorBeaconClient(const FObjectInitializer & ObjectInitializer)
```

AST · строки 51–57

```
51 Инициализирует — : Super(ObjectInitializer), RequestType(ESpectatorClientRequestType::NonePending), bPendingReservationSent(false), bCancelReservation(false)
56 Пустое тело функции.
```

<a id="sym-559188"></a>

## ASpectatorBeaconClient::BeginDestroy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 59 · function

```
void ASpectatorBeaconClient::BeginDestroy()
```

AST · строки 59–63

```
61 Вызывает ClearTimers(true)
62 Вызывает Super::BeginDestroy()
```

<a id="sym-559189"></a>

## ASpectatorBeaconClient::ClearTimers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 65 · function

```
void ASpectatorBeaconClient::ClearTimers(bool bCallFailSafeIfNeeded)
```

AST · строки 65–122

```
67 Если (bCallFailSafeIfNeeded && CancelRPCFailsafe.IsValid())
70   Вызывает UE_LOGF(LogBeacon, Verbose, "Clearing timers with cancel reservation in flight.  Calling Failsafe.")
72   Объявляет — UWorld* World = GetWorld();
73   Если (World)
75     Объявляет — FTimerManager& TM = World->GetTimerManager();
76     Вызывает TM.ClearTimer(CancelRPCFailsafe)
78   Вызывает OnCancelledFailsafe()
81 Объявляет — UWorld* World = GetWorld();
82 Если (World)
84   Если (PendingResponseTimerHandle.IsValid())
86     Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "ClearTimers: Pending reservation response cleared.")
89   Если (PendingCancelResponseTimerHandle.IsValid())
91     Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "ClearTimers: Pending cancel response cleared.")
94   Если (PendingReservationUpdateTimerHandle.IsValid())
96     Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "ClearTimers: Pending reservation update cleared.")
99   Если (PendingReservationFullTimerHandle.IsValid())
101     Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "ClearTimers: Pending reservation full cleared.")
104   Если (CancelRPCFailsafe.IsValid())
106     Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "ClearTimers: Cancel failsafe cleared.")
109   Объявляет — FTimerManager& TM = World->GetTimerManager();
110   Вызывает TM.ClearTimer(PendingResponseTimerHandle)
111   Вызывает TM.ClearTimer(PendingCancelResponseTimerHandle)
112   Вызывает TM.ClearTimer(PendingReservationUpdateTimerHandle)
113   Вызывает TM.ClearTimer(PendingReservationFullTimerHandle)
114   Вызывает TM.ClearTimer(CancelRPCFailsafe)
116   Вызывает PendingResponseTimerHandle.Invalidate()
117   Вызывает PendingCancelResponseTimerHandle.Invalidate()
118   Вызывает PendingReservationUpdateTimerHandle.Invalidate()
119   Вызывает PendingReservationFullTimerHandle.Invalidate()
120   Вызывает CancelRPCFailsafe.Invalidate()
```

<a id="sym-559190"></a>

## ASpectatorBeaconClient::RequestReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 124 · function

```
bool ASpectatorBeaconClient::RequestReservation(const FString & ConnectInfoStr,const FString & InSessionId,const FUniqueNetIdRepl & RequestingSpectator,const FPlayerReservation & Spectator)
```

AST · строки 124–151

```
126 Объявляет — bool bSuccess = false;
128 Объявляет — FURL ConnectURL(NULL, *ConnectInfoStr, TRAVEL_Absolute);
129 Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "SpectatorBeaconClient RequestReservation() connectURL: %ls", *ConnectURL.ToString())
130 Если (InitClient(ConnectURL))
132   Записывает в DestSessionId значение InSessionId
133   Записывает в PendingReservation.SpectatorId значение RequestingSpectator
134   Записывает в PendingReservation.Spectator значение Spectator
135   Записывает в bPendingReservationSent значение false
136   Записывает в RequestType значение ESpectatorClientRequestType::ExistingSessionReservation
137   Записывает в bSuccess значение true
139 Иначе
141   Вызывает UE_LOGF(LogSpectatorBeacon, Warning, "RequestReservation: Failure to init client beacon with %ls.", *ConnectURL.ToString())
142   Записывает в RequestType значение ESpectatorClientRequestType::NonePending
145 Если (!bSuccess)
147   Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::InitFailure, TEXTVIEW("beacon_spectator_init_failure"))
150 Возвращает bSuccess
```

<a id="sym-559191"></a>

## ASpectatorBeaconClient::RequestReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 153 · function

```
bool ASpectatorBeaconClient::RequestReservation(const FOnlineSessionSearchResult & DesiredHost,const FUniqueNetIdRepl & RequestingSpectator,const FPlayerReservation & Spectator)
```

AST · строки 153–179

```
156 Если (DesiredHost.IsValid())
158   Объявляет — UWorld* World = GetWorld();
160   Объявляет — IOnlineSubsystem* OnlineSub = Online::GetSubsystem(World);
161   Если (OnlineSub)
163     Объявляет — IOnlineSessionPtr SessionInt = OnlineSub->GetSessionInterface();
164     Если (SessionInt.IsValid())
166       Объявляет — FString ConnectInfo;
167       Если (SessionInt->GetResolvedConnectString(DesiredHost, NAME_BeaconPort, ConnectInfo))
169         Объявляет — FString SessionId = DesiredHost.Session.SessionInfo->GetSessionId().ToString();
170         Возвращает RequestReservation(ConnectInfo, SessionId, RequestingSpectator, Spectator)
176 Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::ApplicationError, TEXTVIEW("beacon_spectator_request_reservation_failure"))
178 Возвращает false
```

<a id="sym-559192"></a>

## ASpectatorBeaconClient::CancelReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 181 · function

```
void ASpectatorBeaconClient::CancelReservation()
```

AST · строки 181–214

```
183 Если (ensure(PendingReservation.SpectatorId.IsValid()))
185   Записывает в bCancelReservation значение true
188   Вызывает ClearTimers(false)
190   Если (bPendingReservationSent)
192     Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "Sending cancel reservation request.")
193     Вызывает ServerCancelReservationRequest(PendingReservation.SpectatorId)
196     Объявляет — FTimerDelegate TimerDelegate;
197     Вызывает TimerDelegate.BindUObject(this, &ThisClass::OnCancelledFailsafe)
199     Объявляет — UWorld* World = GetWorld();
200     Вызывает check(World)
201     Вызывает World->GetTimerManager().SetTimer(CancelRPCFailsafe, TimerDelegate, CANCEL_FAILSAFE, false)
203   Иначе
205     Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "Reservation request never sent, no need to send cancelation request.")
206     Вызывает OnCancelledComplete()
209 Иначе
211   Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "Unable to cancel reservation request with invalid spectator.")
212   Вызывает OnCancelledComplete()
```

<a id="sym-559193"></a>

## ASpectatorBeaconClient::OnConnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 216 · function

```
void ASpectatorBeaconClient::OnConnected()
```

AST · строки 216–237

```
218 Если (!bCancelReservation)
220   Если (RequestType == ESpectatorClientRequestType::ExistingSessionReservation)
222     Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "Spectator beacon connection established, sending join reservation request.")
223     Вызывает ServerReservationRequest(DestSessionId, PendingReservation)
224     Записывает в bPendingReservationSent значение true
226   Иначе
228     Вызывает UE_LOGF(LogSpectatorBeacon, Warning, "Failed to handle reservation request type %ls", ToString(RequestType))
229     Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::TransportError, TEXTVIEW("beacon_spectator_reservation_failure"))
232 Иначе
234   Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "Reservation request previously canceled, nothing sent.")
235   Вызывает OnCancelledComplete()
```

<a id="sym-559194"></a>

## ASpectatorBeaconClient::OnCancelledFailsafe

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 239 · function

```
void ASpectatorBeaconClient::OnCancelledFailsafe()
```

Передаёт управление ClientCancelReservationResponse_Implementation с аргументами ESpectatorReservationResult::ReservationRequestCanceled. Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает ClientCancelReservationResponse_Implementation(ESpectatorReservationResult::ReservationRequestCanceled)
```

<a id="sym-559195"></a>

## ASpectatorBeaconClient::OnCancelledComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 244 · function

```
void ASpectatorBeaconClient::OnCancelledComplete()
```

AST · строки 244–249

```
246 Вызывает ReservationRequestComplete.ExecuteIfBound(ESpectatorReservationResult::ReservationRequestCanceled)
247 Записывает в RequestType значение ESpectatorClientRequestType::NonePending
248 Записывает в bCancelReservation значение false
```

<a id="sym-559196"></a>

## ASpectatorBeaconClient::OnFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 251 · function

```
void ASpectatorBeaconClient::OnFailure()
```

AST · строки 251–256

```
253 Вызывает ClearTimers(true)
254 Записывает в RequestType значение ESpectatorClientRequestType::NonePending
255 Вызывает Super::OnFailure()
```

<a id="sym-559197"></a>

## ASpectatorBeaconClient::ServerReservationRequest_Validate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 260 · function

```
bool ASpectatorBeaconClient::ServerReservationRequest_Validate(const FString & SessionId,const FSpectatorReservation & Reservation)
```

AST · строки 260–263

```
262 Возвращает !SessionId.IsEmpty() && Reservation.SpectatorId.IsValid()
```

<a id="sym-559198"></a>

## ASpectatorBeaconClient::ServerReservationRequest_Implementation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 265 · function

```
void ASpectatorBeaconClient::ServerReservationRequest_Implementation(const FString & SessionId,const FSpectatorReservation & Reservation)
```

AST · строки 265–274

```
267 Объявляет — ASpectatorBeaconHost* BeaconHost = Cast<ASpectatorBeaconHost>(GetBeaconOwner());
268 Если (BeaconHost)
270   Записывает в PendingReservation значение Reservation
271   Записывает в RequestType значение ESpectatorClientRequestType::ExistingSessionReservation
272   Вызывает BeaconHost->ProcessReservationRequest(this, SessionId, Reservation)
```

<a id="sym-559199"></a>

## ASpectatorBeaconClient::ServerCancelReservationRequest_Validate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 276 · function

```
bool ASpectatorBeaconClient::ServerCancelReservationRequest_Validate(const FUniqueNetIdRepl & SpectatorId)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 276–279

```
278 Возвращает true
```

<a id="sym-559200"></a>

## ASpectatorBeaconClient::ServerCancelReservationRequest_Implementation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 281 · function

```
void ASpectatorBeaconClient::ServerCancelReservationRequest_Implementation(const FUniqueNetIdRepl & SpectatorId)
```

AST · строки 281–289

```
283 Объявляет — ASpectatorBeaconHost* BeaconHost = Cast<ASpectatorBeaconHost>(GetBeaconOwner());
284 Если (BeaconHost)
286   Записывает в bCancelReservation значение true
287   Вызывает BeaconHost->ProcessCancelReservationRequest(this, SpectatorId)
```

<a id="sym-559201"></a>

## ASpectatorBeaconClient::ClientReservationResponse_Implementation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 291 · function

```
void ASpectatorBeaconClient::ClientReservationResponse_Implementation(ESpectatorReservationResult::Type ReservationResponse)
```

AST · строки 291–322

```
293 Если (!bCancelReservation)
295   Ветка препроцессора — #if !UE_BUILD_SHIPPING
296     Объявляет — const float Rate = SpectatorBeaconConsoleVariables::CVarDelayReservationResponse.GetValueOnGameThread();
297     Ветка препроцессора — #else
298       Объявляет — const float Rate = 0.0f;
300   Если (Rate > 0.0f)
302     Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "Spectator beacon response received %ls, waiting %fs to notify", ESpectatorReservationResult::ToString(ReservationResponse), Rate)
304     Объявляет — FTimerDelegate TimerDelegate;
305     Вызывает TimerDelegate.BindLambda([this, ReservationResponse]() { ProcessReservationResponse(ReservationResponse); })
310     Записывает в PendingResponseTimerHandle значение DelayResponse(TimerDelegate, Rate)
312   Иначе
314     Вызывает ProcessReservationResponse(ReservationResponse)
317 Иначе
319   Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "Spectator beacon response received %ls, ignored due to cancel in progress", ESpectatorReservationResult::ToString(ReservationResponse))
```

<a id="sym-559202"></a>

## ASpectatorBeaconClient::ClientReservationResponse_Implementation::__anon400901e90102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 306 · function

```
ASpectatorBeaconClient::ClientReservationResponse_Implementation::__anon400901e90102()
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — [this, ReservationResponse]
307 Вызывает ProcessReservationResponse(ReservationResponse)
```

<a id="sym-559203"></a>

## ASpectatorBeaconClient::ProcessReservationResponse

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 326 · function

```
void ASpectatorBeaconClient::ProcessReservationResponse(ESpectatorReservationResult::Type ReservationResponse)
```

AST · строки 326–339

```
328 Если (!bCancelReservation)
330   Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "Spectator beacon response received %ls", ESpectatorReservationResult::ToString(ReservationResponse))
331   Вызывает ReservationRequestComplete.ExecuteIfBound(ReservationResponse)
332   Записывает в RequestType значение ESpectatorClientRequestType::NonePending
334 Иначе
336   Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "Spectator beacon response received %ls, ignored due to cancel in progress", ESpectatorReservationResult::ToString(ReservationResponse))
```

<a id="sym-559204"></a>

## ASpectatorBeaconClient::ClientCancelReservationResponse_Implementation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 343 · function

```
void ASpectatorBeaconClient::ClientCancelReservationResponse_Implementation(ESpectatorReservationResult::Type ReservationResponse)
```

AST · строки 343–370

```
345 Вызывает ensure(bCancelReservation)
348 Вызывает ClearTimers(false)
349 Ветка препроцессора — #if !UE_BUILD_SHIPPING
350   Объявляет — const float Rate = SpectatorBeaconConsoleVariables::CVarDelayCancellationResponse.GetValueOnGameThread();
351   Ветка препроцессора — #else
352     Объявляет — const float Rate = 0.0f;
354 Если (Rate > 0.0f)
356   Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "Spectator beacon cancellation response received %ls, waiting %fs to notify", ESpectatorReservationResult::ToString(ReservationResponse), Rate)
358   Объявляет — FTimerDelegate TimerDelegate;
359   Вызывает TimerDelegate.BindLambda([this, ReservationResponse]() { ProcessCancelReservationResponse(ReservationResponse); })
364   Записывает в PendingCancelResponseTimerHandle значение DelayResponse(TimerDelegate, Rate)
366 Иначе
368   Вызывает ProcessCancelReservationResponse(ReservationResponse)
```

<a id="sym-559205"></a>

## ASpectatorBeaconClient::ClientCancelReservationResponse_Implementation::__anon400901e90202

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 360 · function

```
ASpectatorBeaconClient::ClientCancelReservationResponse_Implementation::__anon400901e90202()
```

Лямбда AST · строки 360–362

```
359 Захват лямбды — [this, ReservationResponse]
361 Вызывает ProcessCancelReservationResponse(ReservationResponse)
```

<a id="sym-559206"></a>

## ASpectatorBeaconClient::ProcessCancelReservationResponse

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 374 · function

```
void ASpectatorBeaconClient::ProcessCancelReservationResponse(ESpectatorReservationResult::Type ReservationResponse)
```

AST · строки 374–380

```
376 Вызывает ensure(ReservationResponse == ESpectatorReservationResult::ReservationRequestCanceled || ReservationResponse == ESpectatorReservationResult::ReservationNotFound)
377 Вызывает ensure(bCancelReservation)
379 Вызывает OnCancelledComplete()
```

<a id="sym-559207"></a>

## ASpectatorBeaconClient::ClientSendReservationUpdates_Implementation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 384 · function

```
void ASpectatorBeaconClient::ClientSendReservationUpdates_Implementation(int32 NumRemainingReservations)
```

AST · строки 384–410

```
386 Если (!bCancelReservation)
388   Ветка препроцессора — #if !UE_BUILD_SHIPPING
389     Объявляет — const float Rate = SpectatorBeaconConsoleVariables::CVarDelayUpdateResponse.GetValueOnGameThread();
390     Ветка препроцессора — #else
391       Объявляет — const float Rate = 0.0f;
393   Если (Rate > 0.0f)
395     Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "Spectator beacon reservations remaining %d, waiting %fs to notify", NumRemainingReservations, Rate)
397     Объявляет — FTimerDelegate TimerDelegate;
398     Вызывает TimerDelegate.BindLambda([this, NumRemainingReservations]() { ProcessReservationUpdate(NumRemainingReservations); })
403     Записывает в PendingReservationUpdateTimerHandle значение DelayResponse(TimerDelegate, Rate)
405   Иначе
407     Вызывает ProcessReservationUpdate(NumRemainingReservations)
```

<a id="sym-559208"></a>

## ASpectatorBeaconClient::ClientSendReservationUpdates_Implementation::__anon400901e90302

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 399 · function

```
ASpectatorBeaconClient::ClientSendReservationUpdates_Implementation::__anon400901e90302()
```

Лямбда AST · строки 399–401

```
398 Захват лямбды — [this, NumRemainingReservations]
400 Вызывает ProcessReservationUpdate(NumRemainingReservations)
```

<a id="sym-559209"></a>

## ASpectatorBeaconClient::ProcessReservationUpdate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 414 · function

```
void ASpectatorBeaconClient::ProcessReservationUpdate(int32 NumRemainingReservations)
```

AST · строки 414–418

```
416 Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "Spectator beacon reservations remaining %d", NumRemainingReservations)
417 Вызывает ReservationCountUpdate.ExecuteIfBound(NumRemainingReservations)
```

<a id="sym-559210"></a>

## ASpectatorBeaconClient::ClientSendReservationFull_Implementation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 422 · function

```
void ASpectatorBeaconClient::ClientSendReservationFull_Implementation()
```

AST · строки 422–448

```
424 Если (!bCancelReservation)
426   Ветка препроцессора — #if !UE_BUILD_SHIPPING
427     Объявляет — const float Rate = SpectatorBeaconConsoleVariables::CVarDelayFullResponse.GetValueOnGameThread();
428     Ветка препроцессора — #else
429       Объявляет — const float Rate = 0.0f;
431   Если (Rate > 0.0f)
433     Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "Spectator beacon reservations full, waiting %fs to notify", Rate)
435     Объявляет — FTimerDelegate TimerDelegate;
436     Вызывает TimerDelegate.BindLambda([this]() { ProcessReservationFull(); })
441     Записывает в PendingReservationFullTimerHandle значение DelayResponse(TimerDelegate, Rate)
443   Иначе
445     Вызывает ProcessReservationFull()
```

<a id="sym-559211"></a>

## ASpectatorBeaconClient::ClientSendReservationFull_Implementation::__anon400901e90402

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 437 · function

```
ASpectatorBeaconClient::ClientSendReservationFull_Implementation::__anon400901e90402()
```

Лямбда AST · строки 437–439

```
436 Захват лямбды — [this]
438 Вызывает ProcessReservationFull()
```

<a id="sym-559212"></a>

## ASpectatorBeaconClient::ProcessReservationFull

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 452 · function

```
void ASpectatorBeaconClient::ProcessReservationFull()
```

AST · строки 452–456

```
454 Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "Spectator beacon reservations full")
455 Вызывает ReservationFull.ExecuteIfBound()
```

<a id="sym-559213"></a>

## ASpectatorBeaconClient::DelayResponse

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconClient.cpp, строка 458 · function

```
FTimerHandle ASpectatorBeaconClient::DelayResponse(FTimerDelegate & Delegate,float Delay)
```

AST · строки 458–469

```
460 Объявляет — FTimerHandle TimerHandle;
462 Объявляет — UWorld* World = GetWorld();
463 Если (ensure(World != nullptr))
465   Вызывает World->GetTimerManager().SetTimer(TimerHandle, Delegate, Delay, false)
468 Возвращает TimerHandle
```

<a id="sym-559214"></a>

## ASpectatorBeaconHost::ASpectatorBeaconHost

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconHost.cpp, строка 14 · function

```
ASpectatorBeaconHost::ASpectatorBeaconHost(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–26

```
14 Инициализирует — : Super(ObjectInitializer), State(NULL), bLogoutOnSessionTimeout(true), bIsValidationStrRequired(true)
20 Записывает в ClientBeaconActorClass значение ASpectatorBeaconClient::StaticClass()
21 Записывает в BeaconTypeName значение ClientBeaconActorClass->GetName()
23 Записывает в PrimaryActorTick.bCanEverTick значение true
24 Записывает в PrimaryActorTick.bAllowTickOnDedicatedServer значение true
25 Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
```

<a id="sym-559215"></a>

## ASpectatorBeaconHost::PostInitProperties

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconHost.cpp, строка 28 · function

```
void ASpectatorBeaconHost::PostInitProperties()
```

AST · строки 28–35

```
30 Вызывает Super::PostInitProperties()
31 Ветка препроцессора — #if !UE_BUILD_SHIPPING
33   Записывает в bLogoutOnSessionTimeout значение FParse::Param(FCommandLine::Get(), TEXT("NoTimeouts")) ? false : true
```

<a id="sym-559216"></a>

## ASpectatorBeaconHost::InitHostBeacon

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconHost.cpp, строка 37 · function

```
bool ASpectatorBeaconHost::InitHostBeacon(int32 InMaxReservations,FName InSessionName)
```

AST · строки 37–50

```
39 Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "InitHostBeacon MaxSize:%d", InMaxReservations)
40 Если (InMaxReservations > 0)
42   Записывает в State значение NewObject<USpectatorBeaconState>(GetTransientPackage(), GetSpectatorBeaconHostClass())
43   Если (State->InitState(InMaxReservations, InSessionName))
45     Возвращает true
49 Возвращает false
```

<a id="sym-559217"></a>

## ASpectatorBeaconHost::InitFromBeaconState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconHost.cpp, строка 52 · function

```
bool ASpectatorBeaconHost::InitFromBeaconState(USpectatorBeaconState * PrevState)
```

AST · строки 52–62

```
54 Если (!State && PrevState)
56   Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "InitFromBeaconState MaxSize:%d", PrevState->MaxReservations)
57   Записывает в State значение PrevState
58   Возвращает true
61 Возвращает false
```

<a id="sym-559218"></a>

## ASpectatorBeaconHost::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconHost.cpp, строка 64 · function

```
void ASpectatorBeaconHost::Tick(float DeltaTime)
```

AST · строки 64–201

```
66 Если (State)
68   Объявляет — UWorld* World = GetWorld();
69   Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(World);
71   Если (SessionInt.IsValid())
73     Объявляет — FName SessionName = State->GetSessionName();
74     Объявляет — TArray<FSpectatorReservation>& Reservations = State->GetReservations();
76     Объявляет — FNamedOnlineSession* Session = SessionInt->GetNamedSession(SessionName);
77     Если (Session)
79       Объявляет — TArray< FUniqueNetIdPtr > PlayersToLogout;
80       Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num(); ResIdx++)
82         Объявляет — FSpectatorReservation& SpectatorRes = Reservations[ResIdx];
85         Объявляет — bool bIsConnectedReservation = false;
86         Цикл — for (int32 ClientIdx = 0; ClientIdx < ClientActors.Num(); ClientIdx++)
88           Объявляет — ASpectatorBeaconClient* Client = Cast<ASpectatorBeaconClient>(ClientActors[ClientIdx]);
89           Если (Client)
91             Объявляет — const FSpectatorReservation& ClientRes = Client->GetPendingReservation();
92             Если (ClientRes.SpectatorId == SpectatorRes.SpectatorId)
94               Записывает в bIsConnectedReservation значение true
95               Выходит из ближайшего цикла или switch — break;
98           Иначе
100             Вызывает UE_LOGF(LogSpectatorBeacon, Error, "Missing SpectatorBeaconClient found in ClientActors array")
101             Вызывает ClientActors.RemoveAtSwap(ClientIdx)
102             Операция — ClientIdx--
106         Если (bIsConnectedReservation)
108           Объявляет — FPlayerReservation& PlayerEntry = SpectatorRes.Spectator;
109           Записывает в PlayerEntry.ElapsedTime значение 0.0f
112         Иначе
114           Объявляет — FPlayerReservation& PlayerEntry = SpectatorRes.Spectator;
117           Объявляет — const bool bIsSessionOwner = Session->OwningUserId.IsValid() && (*Session->OwningUserId == *PlayerEntry.UniqueId);
120           Если (SessionInt->IsPlayerInSession(SessionName, *PlayerEntry.UniqueId) || // Never timeout the session owner bIsSessionOwner)
124             Объявляет — FUniqueNetIdMatcher PlayerMatch(*PlayerEntry.UniqueId);
125             Объявляет — int32 FoundIdx = State->PlayersPendingJoin.IndexOfByPredicate(PlayerMatch);
126             Если (FoundIdx != INDEX_NONE)
128               Вызывает UE_LOGF(LogSpectatorBeacon, Display, "Beacon (%ls): pending player %ls found in session (%ls), removing.", *GetName(), *(PlayerEntry.UniqueId.ToDebugString()), *SessionName.ToString())
134               Записывает в PlayerEntry.ElapsedTime значение 0.0f
136               Вызывает State->PlayersPendingJoin.RemoveAtSwap(FoundIdx)
139           Иначе
142             Обновляет PlayerEntry.ElapsedTime операцией += с DeltaTime
144             Если (bLogoutOnSessionTimeout)
147               Объявляет — FUniqueNetIdMatcher PlayerMatch(*PlayerEntry.UniqueId);
148               Объявляет — const int32 FoundIdx = State->PlayersPendingJoin.IndexOfByPredicate(PlayerMatch);
149               Объявляет — const bool bIsPlayerPendingJoin = FoundIdx != INDEX_NONE;
152               Если ((bIsPlayerPendingJoin && PlayerEntry.ElapsedTime > TravelSessionTimeoutSecs) || (!bIsPlayerPendingJoin && PlayerEntry.ElapsedTime > SessionTimeoutSecs))
155                 Вызывает PlayersToLogout.AddUnique(PlayerEntry.UniqueId.GetUniqueNetId())
162       Если (bLogoutOnSessionTimeout)
165         Цикл — for (int32 LogoutIdx = 0; LogoutIdx < PlayersToLogout.Num(); LogoutIdx++)
167           Объявляет — bool bFound = false;
168           Объявляет — const FUniqueNetIdPtr& UniqueId = PlayersToLogout[LogoutIdx];
169           Объявляет — float ElapsedSessionTime = 0.f;
170           Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num(); ResIdx++)
172             Объявляет — const FSpectatorReservation& SpectatorRes = Reservations[ResIdx];
173             Объявляет — const FPlayerReservation& PlayerEntry = SpectatorRes.Spectator;
174             Если (*PlayerEntry.UniqueId == *UniqueId)
176               Записывает в ElapsedSessionTime значение PlayerEntry.ElapsedTime
177               Записывает в bFound значение true
178               Выходит из ближайшего цикла или switch — break;
181             Если (bFound)
183               Выходит из ближайшего цикла или switch — break;
187           Вызывает UE_LOGF(LogSpectatorBeacon, Display, "Beacon (%ls): pending player logout due to timeout for %ls, elapsed time = %0.3f, removing", *GetName(), *UniqueId->ToDebugString(), ElapsedSessionTime)
192           Вызывает State->PlayersPendingJoin.RemoveSingleSwap(UniqueId)
194           Объявляет — FUniqueNetIdRepl RemovedId(UniqueId);
195           Вызывает HandlePlayerLogout(RemovedId)
```

<a id="sym-559219"></a>

## ASpectatorBeaconHost::SendReservationUpdates

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconHost.cpp, строка 203 · function

```
void ASpectatorBeaconHost::SendReservationUpdates()
```

AST · строки 203–237

```
205 Если (State && ClientActors.Num() > 0)
207   Объявляет — int32 NumRemaining = State->GetRemainingReservations();
208   Объявляет — int32 MaxReservations = State->GetMaxReservations();
209   Если (NumRemaining < MaxReservations)
211     Если (NumRemaining > 0)
213       Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "Sending reservation update %d", NumRemaining)
214       Перебор — for (AOnlineBeaconClient* ClientActor : ClientActors)
216         Объявляет — ASpectatorBeaconClient* SpectatorBeaconClient = Cast<ASpectatorBeaconClient>(ClientActor);
217         Если (SpectatorBeaconClient)
219           Вызывает SpectatorBeaconClient->ClientSendReservationUpdates(NumRemaining)
223     Иначе
225       Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "Sending reservation full")
226       Перебор — for (AOnlineBeaconClient* ClientActor : ClientActors)
228         Объявляет — ASpectatorBeaconClient* SpectatorBeaconClient = Cast<ASpectatorBeaconClient>(ClientActor);
229         Если (SpectatorBeaconClient)
231           Вызывает SpectatorBeaconClient->ClientSendReservationFull()
```

<a id="sym-559220"></a>

## ASpectatorBeaconHost::NewPlayerAdded

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconHost.cpp, строка 239 · function

```
void ASpectatorBeaconHost::NewPlayerAdded(const FPlayerReservation & NewPlayer)
```

AST · строки 239–263

```
241 Если (NewPlayer.UniqueId.IsValid())
243   Если (State)
245     Объявляет — FUniqueNetIdMatcher PlayerMatch(*NewPlayer.UniqueId);
246     Объявляет — int32 FoundIdx = State->PlayersPendingJoin.IndexOfByPredicate(PlayerMatch);
247     Если (FoundIdx == INDEX_NONE)
249       Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "Beacon adding pending player %ls", *NewPlayer.UniqueId.ToDebugString())
250       Вызывает State->PlayersPendingJoin.Add(NewPlayer.UniqueId.GetUniqueNetId())
251       Вызывает OnNewPlayerAdded().ExecuteIfBound(NewPlayer)
254   Иначе
256     Вызывает UE_LOGF(LogSpectatorBeacon, Warning, "Beacon skipping PlayersPendingJoin for beacon with no state!")
259 Иначе
261   Вызывает UE_LOGF(LogSpectatorBeacon, Warning, "Beacon skipping PlayersPendingJoin for invalid player!")
```

<a id="sym-559221"></a>

## ASpectatorBeaconHost::NotifyReservationEventNextFrame

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconHost.cpp, строка 265 · function

```
void ASpectatorBeaconHost::NotifyReservationEventNextFrame(FOnReservationUpdate & ReservationEvent)
```

AST · строки 265–272

```
267 Объявляет — UWorld* World = GetWorld();
268 Вызывает check(World)
271 Вызывает World->GetTimerManager().SetTimerForNextTick(FTimerDelegate::CreateLambda([ReservationEvent]() { ReservationEvent.ExecuteIfBound(); }))
```

<a id="sym-559222"></a>

## ASpectatorBeaconHost::NotifyReservationEventNextFrame::__anona66629480102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconHost.cpp, строка 271 · function

```
ASpectatorBeaconHost::NotifyReservationEventNextFrame::__anona66629480102()
```

Лямбда AST · строки 271–271

```
271 Захват лямбды — [ReservationEvent]
271 Вызывает ReservationEvent.ExecuteIfBound()
```

<a id="sym-559223"></a>

## ASpectatorBeaconHost::HandlePlayerLogout

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconHost.cpp, строка 274 · function

```
void ASpectatorBeaconHost::HandlePlayerLogout(const FUniqueNetIdRepl & PlayerId)
```

AST · строки 274–289

```
276 Если (PlayerId.IsValid())
278   Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "HandlePlayerLogout %ls", *PlayerId->ToDebugString())
280   Если (State)
282     Если (State->RemovePlayer(PlayerId))
284       Вызывает SendReservationUpdates()
285       Вызывает NotifyReservationEventNextFrame(ReservationChanged)
```

<a id="sym-559224"></a>

## ASpectatorBeaconHost::PlayerHasReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconHost.cpp, строка 291 · function

```
bool ASpectatorBeaconHost::PlayerHasReservation(const FUniqueNetId & PlayerId) const
```

AST · строки 291–306

```
293 Объявляет — bool bHasReservation = false;
294 Если (State)
296   Записывает в bHasReservation значение State->PlayerHasReservation(PlayerId)
298 Иначе
300   Вызывает UE_LOGF(LogSpectatorBeacon, Warning, "Beacon (%ls) hasn't been initialized yet, no reservations.", *GetBeaconType())
305 Возвращает bHasReservation
```

<a id="sym-559225"></a>

## ASpectatorBeaconHost::GetPlayerValidation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconHost.cpp, строка 308 · function

```
bool ASpectatorBeaconHost::GetPlayerValidation(const FUniqueNetId & PlayerId,FString & OutValidation) const
```

AST · строки 308–325

```
310 Вызывает OutValidation.Empty()
312 Объявляет — bool bHasValidation = false;
313 Если (State)
315   Записывает в bHasValidation значение State->GetPlayerValidation(PlayerId, OutValidation)
317 Иначе
319   Вызывает UE_LOGF(LogSpectatorBeacon, Warning, "Beacon (%ls) hasn't been initialized yet, no validation.", *GetBeaconType())
324 Возвращает bHasValidation
```

<a id="sym-559226"></a>

## ASpectatorBeaconHost::AddSpectatorReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconHost.cpp, строка 327 · function

```
ESpectatorReservationResult::Type ASpectatorBeaconHost::AddSpectatorReservation(const FSpectatorReservation & ReservationRequest)
```

AST · строки 327–465

```
329 Объявляет — ESpectatorReservationResult::Type Result = ESpectatorReservationResult::GeneralError;
331 Если (!State || GetBeaconState() == EBeaconState::DenyRequests)
333   Возвращает ESpectatorReservationResult::ReservationDenied
336 Если (ReservationRequest.IsValid(bIsValidationStrRequired))
338   Объявляет — TArray<FSpectatorReservation>& Reservations = State->GetReservations();
339   Объявляет — const int32 ExistingReservationIdx = State->GetExistingReservation(ReservationRequest.SpectatorId);
340   Если (ExistingReservationIdx != INDEX_NONE)
342     Объявляет — FSpectatorReservation& ExistingReservation = Reservations[ExistingReservationIdx];
343     Объявляет — const FPlayerReservation& NewPlayerRes = ReservationRequest.Spectator;
344     Если (!NewPlayerRes.ValidationStr.IsEmpty())
346       Объявляет — FPlayerReservation& PlayerRes = ExistingReservation.Spectator;
348       Записывает в PlayerRes.ValidationStr значение NewPlayerRes.ValidationStr
352     Если (State->CrossPlayAllowed(ReservationRequest))
354       Вызывает SendReservationUpdates()
357       Вызывает DuplicateReservation.ExecuteIfBound(ReservationRequest)
359       Вызывает NewPlayerAdded(ReservationRequest.Spectator)
360       Записывает в Result значение ESpectatorReservationResult::ReservationDuplicate
362     Иначе
365       Записывает в Result значение ESpectatorReservationResult::ReservationDenied_CrossPlayRestriction
368   Иначе
372     Объявляет — bool bContainsExistingMembers = false;
373     Объявляет — const FPlayerReservation& Spectator = ReservationRequest.Spectator;
375     Объявляет — int32 MemberExistingSpectatorReservationIdx = State->GetExistingReservation(Spectator.UniqueId);
376     Если (MemberExistingSpectatorReservationIdx != INDEX_NONE)
378       Объявляет — const FSpectatorReservation& MemberExistingSpectatorReservation = Reservations[MemberExistingSpectatorReservationIdx];
379       Вызывает UE_LOGF(LogSpectatorBeacon, Display, "ASpectatorBeaconHost::AddSpectatorReservation: Found existing reservation for spectator %ls", *Spectator.UniqueId.ToDebugString())
380       Вызывает ReservationRequest.Dump()
381       Вызывает MemberExistingSpectatorReservation.Dump()
382       Записывает в bContainsExistingMembers значение true
384     Иначе
387       Объявляет — FUniqueNetIdMatcher PlayerMatch(*Spectator.UniqueId);
388       Объявляет — int32 FoundIdx = State->PlayersPendingJoin.IndexOfByPredicate(PlayerMatch);
389       Если (FoundIdx != INDEX_NONE)
391         Вызывает UE_LOGF(LogSpectatorBeacon, Display, "ASpectatorBeaconHost::AddSpectatorReservation: Found spectator %ls in the pending player list", *Spectator.UniqueId.ToDebugString())
392         Вызывает ReservationRequest.Dump()
393         Записывает в bContainsExistingMembers значение true
398     Если (!bContainsExistingMembers)
400       Если (State->DoesReservationFit(ReservationRequest))
402         Объявляет — bool bContinue = true;
403         Если (ValidatePlayers.IsBound())
405           Записывает в bContinue значение ValidatePlayers.Execute(ReservationRequest.Spectator)
408         Если (bContinue)
410           Если (State->CrossPlayAllowed(ReservationRequest))
412             Если (State->AddReservation(ReservationRequest))
415               Вызывает NewPlayerAdded(Spectator)
417               Вызывает SendReservationUpdates()
419               Вызывает NotifyReservationEventNextFrame(ReservationChanged)
420               Если (State->IsBeaconFull())
422                 Вызывает NotifyReservationEventNextFrame(ReservationsFull)
424               Записывает в Result значение ESpectatorReservationResult::ReservationAccepted
426             Иначе
429               Записывает в Result значение ESpectatorReservationResult::IncorrectPlayerCount
432           Иначе
435             Записывает в Result значение ESpectatorReservationResult::ReservationDenied_CrossPlayRestriction
439         Иначе
442           Записывает в Result значение ESpectatorReservationResult::ReservationDenied_Banned
445       Иначе
448         Записывает в Result значение ESpectatorReservationResult::SpectatorLimitReached
451     Иначе
454       Записывает в Result значение ESpectatorReservationResult::ReservationDenied_ContainsExistingPlayers
458 Иначе
461   Записывает в Result значение ESpectatorReservationResult::ReservationInvalid
464 Возвращает Result
```

<a id="sym-559227"></a>

## ASpectatorBeaconHost::RemoveSpectatorReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconHost.cpp, строка 467 · function

```
ESpectatorReservationResult::Type ASpectatorBeaconHost::RemoveSpectatorReservation(const FUniqueNetIdRepl & Spectator)
```

AST · строки 467–482

```
469 Если (State && State->RemoveReservation(Spectator))
471   Вызывает CancelationReceived.ExecuteIfBound(*Spectator)
473   Вызывает SendReservationUpdates()
474   Вызывает NotifyReservationEventNextFrame(ReservationChanged)
475   Возвращает ESpectatorReservationResult::ReservationRequestCanceled
477 Иначе
479   Вызывает UE_LOGF(LogSpectatorBeacon, Warning, "Failed to find reservation to cancel for spectator %ls:", Spectator.IsValid() ? *Spectator->ToString() : TEXT("INVALID"))
480   Возвращает ESpectatorReservationResult::ReservationNotFound
```

<a id="sym-559228"></a>

## ASpectatorBeaconHost::RegisterAuthTicket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconHost.cpp, строка 484 · function

```
void ASpectatorBeaconHost::RegisterAuthTicket(const FUniqueNetIdRepl & InSpectatorId,const FString & InAuthTicket)
```

AST · строки 484–496

```
486 Если (State)
488   Вызывает State->RegisterAuthTicket(InSpectatorId, InAuthTicket)
490 Иначе
492   Вызывает UE_LOGF(LogSpectatorBeacon, Warning, "Beacon (%ls) hasn't been initialized yet, not able to register auth ticket.", *GetBeaconType())
```

<a id="sym-559229"></a>

## ASpectatorBeaconHost::DoesSessionMatch

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconHost.cpp, строка 498 · function

```
bool ASpectatorBeaconHost::DoesSessionMatch(const FString & SessionId) const
```

AST · строки 498–514

```
500 Если (State)
502   Объявляет — UWorld* World = GetWorld();
503   Объявляет — FName SessionName = State->GetSessionName();
505   Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(World);
506   Объявляет — FNamedOnlineSession* Session = SessionInt.IsValid() ? SessionInt->GetNamedSession(SessionName) : NULL;
507   Если (Session && Session->SessionInfo.IsValid() && !SessionId.IsEmpty() && Session->SessionInfo->GetSessionId().ToString() == SessionId)
509     Возвращает true
513 Возвращает false
```

<a id="sym-559230"></a>

## ASpectatorBeaconHost::ProcessReservationRequest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconHost.cpp, строка 516 · function

```
void ASpectatorBeaconHost::ProcessReservationRequest(ASpectatorBeaconClient * Client,const FString & SessionId,const FSpectatorReservation & ReservationRequest)
```

AST · строки 516–545

```
518 Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "ProcessReservationRequest %ls SessionId %ls Spectator: %ls from (%ls)", Client ? *Client->GetName() : TEXT("NULL"), *SessionId, ReservationRequest.SpectatorId.IsValid() ? *ReservationRequest.SpectatorId->ToString() : TEXT("INVALID"), Client ? *Client->GetNetConnection()->LowLevelDescribe() : TEXT("NULL"))
523 Если (UE_LOG_ACTIVE(LogSpectatorBeacon, Verbose))
525   Вызывает ReservationRequest.Dump()
528 Если (Client)
530   Объявляет — ESpectatorReservationResult::Type Result = ESpectatorReservationResult::BadSessionId;
531   Если (DoesSessionMatch(SessionId))
533     Записывает в Result значение AddSpectatorReservation(ReservationRequest)
536   Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "ProcessReservationRequest result: %ls", ESpectatorReservationResult::ToString(Result))
537   Если (UE_LOG_ACTIVE(LogSpectatorBeacon, Verbose) && (Result != ESpectatorReservationResult::ReservationAccepted))
540     Вызывает DumpReservations()
543   Вызывает Client->ClientReservationResponse(Result)
```

<a id="sym-559231"></a>

## ASpectatorBeaconHost::ProcessCancelReservationRequest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconHost.cpp, строка 547 · function

```
void ASpectatorBeaconHost::ProcessCancelReservationRequest(ASpectatorBeaconClient * Client,const FUniqueNetIdRepl & Spectator)
```

AST · строки 547–566

```
549 Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "ProcessCancelReservationRequest %ls Spectator: %ls from (%ls)", Client ? *Client->GetName() : TEXT("NULL"), Spectator.IsValid() ? *Spectator->ToString() : TEXT("INVALID"), Client ? *Client->GetNetConnection()->LowLevelDescribe() : TEXT("NULL"))
554 Если (Client)
556   Объявляет — ESpectatorReservationResult::Type Result = RemoveSpectatorReservation(Spectator);
557   Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "ProcessCancelReservationRequest result: %ls", ESpectatorReservationResult::ToString(Result))
558   Если (UE_LOG_ACTIVE(LogSpectatorBeacon, Verbose) && (Result != ESpectatorReservationResult::ReservationRequestCanceled))
561     Вызывает DumpReservations()
564   Вызывает Client->ClientCancelReservationResponse(Result)
```

<a id="sym-559232"></a>

## ASpectatorBeaconHost::DumpReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconHost.cpp, строка 568 · function

```
void ASpectatorBeaconHost::DumpReservations() const
```

AST · строки 568–576

```
570 Вызывает UE_LOGF(LogSpectatorBeacon, Display, "Debug info for Beacon: %ls", *GetBeaconType())
571 Если (State)
573   Вызывает State->DumpReservations()
575 Вызывает UE_LOGF(LogSpectatorBeacon, Display, "")
```

<a id="sym-559233"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconState.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogSpectatorBeacon)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-559234"></a>

## FSpectatorReservation::IsValid

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconState.cpp, строка 10 · function

```
bool FSpectatorReservation::IsValid(bool bIsValidationStrRequired) const
```

AST · строки 10–33

```
12 Объявляет — bool bIsValid = false;
13 Если (SpectatorId.IsValid())
15   Записывает в bIsValid значение true
16   Если (!Spectator.UniqueId.IsValid())
18     Записывает в bIsValid значение false
20   Иначе
20     Если (Spectator.Platform.IsEmpty())
22       Записывает в bIsValid значение false
24     Иначе
24       Если (bIsValidationStrRequired && SpectatorId == Spectator.UniqueId && Spectator.ValidationStr.IsEmpty())
28         Записывает в bIsValid значение false
32 Возвращает bIsValid
```

<a id="sym-559235"></a>

## FSpectatorReservation::Dump

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconState.cpp, строка 35 · function

```
void FSpectatorReservation::Dump() const
```

AST · строки 35–47

```
37 Вызывает UE_LOGF(LogSpectatorBeacon, Display, "Spectator Reservation:")
38 Вызывает UE_LOGF(LogSpectatorBeacon, Display, "  Spectator: %ls", *SpectatorId.ToDebugString())
39 Вызывает UE_LOGF(LogSpectatorBeacon, Display, "  UniqueId: %ls", *Spectator.UniqueId.ToDebugString())
40 Вызывает UE_LOGF(LogSpectatorBeacon, Display, "	Crossplay: %ls", *LexToString(Spectator.bAllowCrossplay))
41 Ветка препроцессора — #if UE_BUILD_SHIPPING
42   Вызывает UE_LOGF(LogSpectatorBeacon, Display, "  ValidationStr: %d bytes", Spectator.ValidationStr.Len())
43   Ветка препроцессора — #else
44     Вызывает UE_LOGF(LogSpectatorBeacon, Display, "  ValidationStr: %ls", *Spectator.ValidationStr)
46 Вызывает UE_LOGF(LogSpectatorBeacon, Display, "  ElapsedTime: %0.2f", Spectator.ElapsedTime)
```

<a id="sym-559236"></a>

## USpectatorBeaconState::USpectatorBeaconState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconState.cpp, строка 49 · function

```
USpectatorBeaconState::USpectatorBeaconState(const FObjectInitializer & ObjectInitializer)
```

AST · строки 49–56

```
49 Инициализирует — : Super(ObjectInitializer), SessionName(NAME_None), NumConsumedReservations(0), MaxReservations(0), bRestrictCrossConsole(false)
55 Пустое тело функции.
```

<a id="sym-559237"></a>

## USpectatorBeaconState::InitState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconState.cpp, строка 58 · function

```
bool USpectatorBeaconState::InitState(int32 InMaxReservations,FName InSessionName)
```

AST · строки 58–69

```
60 Если (InMaxReservations > 0)
62   Записывает в SessionName значение InSessionName
63   Записывает в MaxReservations значение InMaxReservations
64   Вызывает Reservations.Empty(MaxReservations)
65   Возвращает true
68 Возвращает false
```

<a id="sym-559238"></a>

## USpectatorBeaconState::HasCrossplayOptOutReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconState.cpp, строка 71 · function

```
bool USpectatorBeaconState::HasCrossplayOptOutReservation() const
```

AST · строки 71–83

```
73 Перебор — for (const FSpectatorReservation& ExistingReservation : Reservations)
75   Объявляет — const FPlayerReservation& ExistingPlayer = ExistingReservation.Spectator;
76   Если (!ExistingPlayer.bAllowCrossplay)
78     Возвращает true
82 Возвращает false
```

<a id="sym-559239"></a>

## USpectatorBeaconState::GetReservationPlatformCount

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconState.cpp, строка 85 · function

```
int32 USpectatorBeaconState::GetReservationPlatformCount(const FString & InPlatform) const
```

AST · строки 85–98

```
87 Объявляет — int32 PlayerCount = 0;
88 Перебор — for (const FSpectatorReservation& ExistingReservation : Reservations)
90   Объявляет — const FPlayerReservation& ExistingPlayer = ExistingReservation.Spectator;
91   Если (ExistingPlayer.Platform == InPlatform)
93     Операция — PlayerCount++
97 Возвращает PlayerCount
```

<a id="sym-559240"></a>

## USpectatorBeaconState::CrossPlayAllowed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconState.cpp, строка 100 · function

```
bool USpectatorBeaconState::CrossPlayAllowed(const FSpectatorReservation & ReservationRequest) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–104

```
103 Возвращает true
```

<a id="sym-559241"></a>

## USpectatorBeaconState::DoesReservationFit

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconState.cpp, строка 106 · function

```
bool USpectatorBeaconState::DoesReservationFit(const FSpectatorReservation & ReservationRequest) const
```

AST · строки 106–113

```
108 Объявляет — const bool bRoomForReservation = (NumConsumedReservations + 1) <= MaxReservations;
110 Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "USpectatorBeaconState::DoesReservationFit: NumConsumedReservations: %d MaxReservations: %d", NumConsumedReservations, MaxReservations)
112 Возвращает bRoomForReservation
```

<a id="sym-559242"></a>

## USpectatorBeaconState::AddReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconState.cpp, строка 115 · function

```
bool USpectatorBeaconState::AddReservation(const FSpectatorReservation & ReservationRequest)
```

AST · строки 115–129

```
117 Если (UE_LOG_ACTIVE(LogSpectatorBeacon, Verbose))
119   Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "USpectatorBeaconState::AddReservation")
120   Вызывает ReservationRequest.Dump()
123 Обновляет NumConsumedReservations операцией += с 1
124 Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "UsPECTATORBeaconState::AddReservation: Setting NumConsumedReservations to %d", NumConsumedReservations)
125 Объявляет — int32 ResIdx = Reservations.Add(ReservationRequest);
126 Вызывает SanityCheckReservations(false)
128 Возвращает true
```

<a id="sym-559243"></a>

## USpectatorBeaconState::RemoveReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconState.cpp, строка 131 · function

```
bool USpectatorBeaconState::RemoveReservation(const FUniqueNetIdRepl & Spectator)
```

AST · строки 131–154

```
133 Объявляет — const int32 ExistingReservationIdx = GetExistingReservation(Spectator);
134 Если (ExistingReservationIdx != INDEX_NONE)
136   Обновляет NumConsumedReservations операцией -= с 1
137   Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "USpectatorBeaconState::RemoveReservation: %ls, setting NumConsumedReservations to %d", *Spectator.ToString(), NumConsumedReservations)
139   Объявляет — const FPlayerReservation& PlayerRes = Reservations[ExistingReservationIdx].Spectator;
140   Объявляет — FUniqueNetIdMatcher PlayerMatch(*PlayerRes.UniqueId);
141   Объявляет — int32 FoundIdx = PlayersPendingJoin.IndexOfByPredicate(PlayerMatch);
142   Если (FoundIdx != INDEX_NONE)
144     Вызывает PlayersPendingJoin.RemoveAtSwap(FoundIdx)
147   Вызывает Reservations.RemoveAtSwap(ExistingReservationIdx)
149   Вызывает SanityCheckReservations(false)
150   Возвращает true
153 Возвращает false
```

<a id="sym-559244"></a>

## USpectatorBeaconState::RegisterAuthTicket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconState.cpp, строка 156 · function

```
void USpectatorBeaconState::RegisterAuthTicket(const FUniqueNetIdRepl & InSpectatorId,const FString & InAuthTicket)
```

AST · строки 156–190

```
158 Если (InSpectatorId.IsValid() && !InAuthTicket.IsEmpty())
160   Объявляет — bool bFoundReservation = false;
162   Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num() && !bFoundReservation; ResIdx++)
164     Объявляет — FSpectatorReservation& ReservationEntry = Reservations[ResIdx];
166     Объявляет — FPlayerReservation& PlayerRes = ReservationEntry.Spectator;
168     Если (InSpectatorId == PlayerRes.UniqueId)
170       Если (PlayerRes.ValidationStr.IsEmpty())
172         Вызывает UE_LOGF(LogSpectatorBeacon, VeryVerbose, "Setting auth ticket for spectator %ls.", *InSpectatorId.ToDebugString())
174       Иначе
174         Если (PlayerRes.ValidationStr != InAuthTicket)
176           Вызывает UE_LOGF(LogSpectatorBeacon, Warning, "Auth ticket changing for spectator %ls.", *InSpectatorId.ToDebugString())
179       Записывает в PlayerRes.ValidationStr значение InAuthTicket
180       Записывает в bFoundReservation значение true
181       Выходит из ближайшего цикла или switch — break;
185   Если (!bFoundReservation)
187     Вызывает UE_LOGF(LogSpectatorBeacon, Warning, "Found no reservation for player %ls, while registering auth ticket.", *InSpectatorId.ToDebugString())
```

<a id="sym-559245"></a>

## USpectatorBeaconState::RemovePlayer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconState.cpp, строка 193 · function

```
bool USpectatorBeaconState::RemovePlayer(const FUniqueNetIdRepl & PlayerId)
```

AST · строки 193–221

```
195 Вызывает UE_LOGF(LogSpectatorBeacon, VeryVerbose, "USpectatrBeaconState::RemovePlayer: %ls", *PlayerId.ToDebugString())
196 Объявляет — bool bWasRemoved = false;
198 Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num() && !bWasRemoved; ResIdx++)
200   Объявляет — FSpectatorReservation& Reservation = Reservations[ResIdx];
201   Объявляет — FPlayerReservation& PlayerEntry = Reservation.Spectator;
202   Если (PlayerEntry.UniqueId == PlayerId)
204     Записывает в bWasRemoved значение true
207     Операция — NumConsumedReservations--
208     Если (UE_LOG_ACTIVE(LogSpectatorBeacon, Verbose))
210       Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "USpectatorBeaconState::RemovePlayer: Player found in reservation with id %ls, setting NumConsumedReservations to %d", *Reservation.SpectatorId.ToString(), NumConsumedReservations)
211       Вызывает Reservation.Dump()
213     Вызывает SanityCheckReservations(true)
214     Вызывает UE_LOGF(LogSpectatorBeacon, Verbose, "USpectatorBeaconState::RemovePlayer: Empty reservation found with spectator %ls, removing", *Reservation.SpectatorId.ToString())
215     Вызывает Reservations.RemoveAtSwap(ResIdx--)
219 Вызывает SanityCheckReservations(false)
220 Возвращает bWasRemoved
```

<a id="sym-559246"></a>

## USpectatorBeaconState::GetExistingReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconState.cpp, строка 223 · function

```
int32 USpectatorBeaconState::GetExistingReservation(const FUniqueNetIdRepl & Spectator) const
```

AST · строки 223–237

```
225 Объявляет — int32 Result = INDEX_NONE;
226 Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num(); ResIdx++)
228   Объявляет — const FSpectatorReservation& ReservationEntry = Reservations[ResIdx];
229   Если (ReservationEntry.SpectatorId == Spectator)
231     Записывает в Result значение ResIdx
232     Выходит из ближайшего цикла или switch — break;
236 Возвращает Result
```

<a id="sym-559247"></a>

## USpectatorBeaconState::UpdateMemberPlatform

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconState.cpp, строка 239 · function

```
bool USpectatorBeaconState::UpdateMemberPlatform(const FUniqueNetIdRepl & Spectator,const FString & PlatformName)
```

AST · строки 239–258

```
241 Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num(); ResIdx++)
243   Объявляет — FSpectatorReservation& ReservationEntry = Reservations[ResIdx];
244   Объявляет — FPlayerReservation& PlayerReservation = ReservationEntry.Spectator;
245   Если (PlayerReservation.UniqueId == Spectator)
247     Если (!PlatformName.IsEmpty())
249       Записывает в PlayerReservation.Platform значение PlatformName
252     Возвращает true
257 Возвращает false
```

<a id="sym-559248"></a>

## USpectatorBeaconState::PlayerHasReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconState.cpp, строка 260 · function

```
bool USpectatorBeaconState::PlayerHasReservation(const FUniqueNetId & PlayerId) const
```

AST · строки 260–275

```
262 Объявляет — bool bFound = false;
264 Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num(); ResIdx++)
266   Объявляет — const FSpectatorReservation& ReservationEntry = Reservations[ResIdx];
267   Если (*ReservationEntry.Spectator.UniqueId == PlayerId)
269     Записывает в bFound значение true
270     Выходит из ближайшего цикла или switch — break;
274 Возвращает bFound
```

<a id="sym-559249"></a>

## USpectatorBeaconState::GetPlayerValidation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconState.cpp, строка 277 · function

```
bool USpectatorBeaconState::GetPlayerValidation(const FUniqueNetId & PlayerId,FString & OutValidation) const
```

AST · строки 277–294

```
279 Объявляет — bool bFound = false;
280 Записывает в OutValidation значение FString()
282 Цикл — for (int32 ResIdx = 0; ResIdx < Reservations.Num() && !bFound; ResIdx++)
284   Объявляет — const FSpectatorReservation& ReservationEntry = Reservations[ResIdx];
285   Если (*ReservationEntry.Spectator.UniqueId == PlayerId)
287     Записывает в OutValidation значение ReservationEntry.Spectator.ValidationStr
288     Записывает в bFound значение true
289     Выходит из ближайшего цикла или switch — break;
293 Возвращает bFound
```

<a id="sym-559250"></a>

## USpectatorBeaconState::DumpReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconState.cpp, строка 296 · function

```
void USpectatorBeaconState::DumpReservations() const
```

AST · строки 296–315

```
298 Объявляет — FUniqueNetIdRepl NetId;
299 Объявляет — FPlayerReservation PlayerRes;
301 Вызывает UE_LOGF(LogSpectatorBeacon, Display, "Session that reservations are for: %ls", *SessionName.ToString())
302 Вызывает UE_LOGF(LogSpectatorBeacon, Display, "Number total reservations: %d", MaxReservations)
303 Вызывает UE_LOGF(LogSpectatorBeacon, Display, "Number consumed reservations: %d", NumConsumedReservations)
304 Вызывает UE_LOGF(LogSpectatorBeacon, Display, "Number of spectator reservations: %d", Reservations.Num())
307 Цикл — for (int32 ResIndex = 0; ResIndex < Reservations.Num(); ResIndex++)
309   Записывает в NetId значение Reservations[ResIndex].SpectatorId
310   Вызывает UE_LOGF(LogSpectatorBeacon, Display, "\t Spectator: %ls", *NetId->ToDebugString())
311   Записывает в PlayerRes значение Reservations[ResIndex].Spectator
312   Вызывает UE_LOGF(LogSpectatorBeacon, Display, "\t  Member: %ls [%ls] Cross: %ls", *PlayerRes.UniqueId->ToString(), *PlayerRes.Platform, *LexToString(PlayerRes.bAllowCrossplay))
314 Вызывает UE_LOGF(LogSpectatorBeacon, Display, "")
```

<a id="sym-559251"></a>

## USpectatorBeaconState::SanityCheckReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/SpectatorBeaconState.cpp, строка 317 · function

```
void USpectatorBeaconState::SanityCheckReservations(const bool bIgnoreEmptyReservations) const
```

AST · строки 317–342

```
319 Ветка препроцессора — #if !UE_BUILD_SHIPPING
321   Объявляет — TMap<FUniqueNetIdRepl, FUniqueNetIdRepl> PlayersInReservation;
322   Перебор — for (const FSpectatorReservation& Reservation : Reservations)
324     Если (!Reservation.SpectatorId.IsValid())
326       Вызывает DumpReservations()
327       Вызывает checkf(false, TEXT("Reservation does not have valid spectator!"))
329     Объявляет — const FPlayerReservation& PlayerReservation = Reservation.Spectator;
330     Если (PlayerReservation.UniqueId.IsValid())
332       Объявляет — const FUniqueNetIdRepl* const ExistingReservationLeader = PlayersInReservation.Find(PlayerReservation.UniqueId);
333       Если (ExistingReservationLeader != nullptr)
335         Вызывает DumpReservations()
336         Вызывает checkf(false, TEXT("Player %s is in multiple reservations!"), *PlayerReservation.UniqueId.ToString())
338       Вызывает PlayersInReservation.Add(PlayerReservation.UniqueId, Reservation.SpectatorId)
```

<a id="sym-559252"></a>

## ATestBeaconClient::ATestBeaconClient

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/TestBeaconClient.cpp, строка 7 · function

```
ATestBeaconClient::ATestBeaconClient(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
7 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-559253"></a>

## ATestBeaconClient::OnFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/TestBeaconClient.cpp, строка 12 · function

```
void ATestBeaconClient::OnFailure()
```

AST · строки 12–18

```
14 Ветка препроцессора — #if !UE_BUILD_SHIPPING
15   Вызывает UE_LOGF(LogBeacon, Verbose, "Test beacon connection failure, handling connection timeout.")
17 Вызывает Super::OnFailure()
```

<a id="sym-559254"></a>

## ATestBeaconClient::ClientPing_Implementation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/TestBeaconClient.cpp, строка 22 · function

```
void ATestBeaconClient::ClientPing_Implementation()
```

AST · строки 22–28

```
24 Ветка препроцессора — #if !UE_BUILD_SHIPPING
25   Вызывает UE_LOGF(LogBeacon, Log, "Ping")
26   Вызывает ServerPong()
```

<a id="sym-559255"></a>

## ATestBeaconClient::ServerPong_Validate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/TestBeaconClient.cpp, строка 30 · function

```
bool ATestBeaconClient::ServerPong_Validate()
```

AST · строки 30–37

```
32 Ветка препроцессора — #if !UE_BUILD_SHIPPING
33   Возвращает true
34   Ветка препроцессора — #else
35     Возвращает false
```

<a id="sym-559256"></a>

## ATestBeaconClient::ServerPong_Implementation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/TestBeaconClient.cpp, строка 39 · function

```
void ATestBeaconClient::ServerPong_Implementation()
```

AST · строки 39–45

```
41 Ветка препроцессора — #if !UE_BUILD_SHIPPING
42   Вызывает UE_LOGF(LogBeacon, Log, "Pong")
43   Вызывает ClientPing()
```

<a id="sym-559257"></a>

## ATestBeaconHost::ATestBeaconHost

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/TestBeaconHost.cpp, строка 8 · function

```
ATestBeaconHost::ATestBeaconHost(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–13

```
8 Инициализирует — : Super(ObjectInitializer)
11 Записывает в ClientBeaconActorClass значение ATestBeaconClient::StaticClass()
12 Записывает в BeaconTypeName значение ClientBeaconActorClass->GetName()
```

<a id="sym-559258"></a>

## ATestBeaconHost::Init

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/TestBeaconHost.cpp, строка 15 · function

```
bool ATestBeaconHost::Init()
```

AST · строки 15–21

```
17 Ветка препроцессора — #if !UE_BUILD_SHIPPING
18   Вызывает UE_LOGF(LogBeacon, Verbose, "Init")
20 Возвращает true
```

<a id="sym-559259"></a>

## ATestBeaconHost::OnClientConnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/TestBeaconHost.cpp, строка 23 · function

```
void ATestBeaconHost::OnClientConnected(AOnlineBeaconClient * NewClientActor,UNetConnection * ClientConnection)
```

AST · строки 23–34

```
25 Ветка препроцессора — #if !UE_BUILD_SHIPPING
26   Вызывает Super::OnClientConnected(NewClientActor, ClientConnection)
28   Объявляет — ATestBeaconClient* BeaconClient = Cast<ATestBeaconClient>(NewClientActor);
29   Если (BeaconClient != NULL)
31     Вызывает BeaconClient->ClientPing()
```

<a id="sym-559260"></a>

## ATestBeaconHost::SpawnBeaconActor

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/TestBeaconHost.cpp, строка 36 · function

```
AOnlineBeaconClient * ATestBeaconHost::SpawnBeaconActor(UNetConnection * ClientConnection)
```

AST · строки 36–43

```
38 Ветка препроцессора — #if !UE_BUILD_SHIPPING
39   Возвращает Super::SpawnBeaconActor(ClientConnection)
40   Ветка препроцессора — #else
41     Возвращает NULL
```

<a id="sym-559261"></a>

## FOnlineBeaconTestBasicHandshakeSuccess::RunTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTest.cpp, строка 21 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOnlineBeaconTestBasicHandshakeSuccess,"System.Engine.Online.OnlineSubsystemUtils.OnlineBeacon.BasicHandshakeSuccess",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FOnlineBeaconTestBasicHandshakeSuccess::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 21–260

```
23 Объявляет — TSharedPtr<BeaconUnitTest::FTestPrerequisites> Prerequisites = BeaconUnitTest::FTestPrerequisites::TryCreate();
24 Вызывает UTEST_TRUE_EXPR(Prerequisites.IsValid())
26 Записывает в Prerequisites->GetConfig().NetDriver.ServerListenPort значение 9999
29 Объявляет — const BeaconUnitTest::FTestConfig BaseConfig = Prerequisites->GetConfig();
31 Объявляет — FUniqueNetIdStringRef UserId = FUniqueNetIdString::Create(TEXT("User"), TEXT("UnitTest"));
34 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHostObject> BeaconHostObject = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHostObject>(AOnlineBeaconUnitTestHostObject::StaticClass());
35 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHost> BeaconHost = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHost>(AOnlineBeaconUnitTestHost::StaticClass());
36 Операция — ON_SCOPE_EXIT{ if (BeaconHostObject) { BeaconHostObject->Destroy(); } }
37 Операция — ON_SCOPE_EXIT{ if (BeaconHost) { BeaconHost->DestroyBeacon(); } }
38 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconHost))
39 Записывает в BeaconHost->ListenPort значение Prerequisites->GetConfig().NetDriver.ServerListenPort
40 Вызывает BeaconHost->RegisterHost(BeaconHostObject)
41 Вызывает UTEST_TRUE_EXPR(BeaconHost->InitHost())
42 Вызывает BeaconHost->PauseBeaconRequests(false)
44 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconHostNetStats;
45 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconHost, &BeaconHostNetStats))
46 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats.IsValid())
51 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
52 Записывает в Prerequisites->GetConfig() значение BaseConfig
53 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
55 Объявляет — TObjectPtr<AOnlineBeaconClient> HostUserBeaconClient;
59 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
60 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
61 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
63 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
64 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
65 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
66 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetNetConnection() != nullptr)
68 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
69 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
70 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
74 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilConnectionInitialized(*Prerequisites, BeaconClient))
75 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
76 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
77 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
78 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 0)
79 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 0)
80 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
81 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 0)
82 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 1)
84 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
85 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
86 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
87 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
88 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 0)
89 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 0)
90 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
91 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 0)
92 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 2)
93 Записывает в HostUserBeaconClient значение BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId)
94 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient == nullptr)
95 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
97 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
98 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
99 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconWelcome }))
100 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
101 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 0)
102 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 0)
103 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
104 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 0)
105 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
107 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
108 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
109 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
110 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Netspeed, NMT_BeaconJoin }))
111 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 0)
112 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 0)
113 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
114 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 0)
115 Записывает в HostUserBeaconClient значение BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId)
116 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient == nullptr)
117 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
119 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
120 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
121 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconAssignGUID }))
122 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 0)
123 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 0)
124 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
125 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 0)
126 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
127 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
129 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
130 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
131 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
132 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconNetGUIDAck }))
133 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 0)
134 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 0)
135 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
136 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 1)
137 Записывает в HostUserBeaconClient значение BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId)
138 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient != nullptr)
139 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient->GetUniqueId() == *UserId)
140 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
143 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
144 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Open)
145 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 1)
146 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 0)
147 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
148 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 1)
149 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 0)
150 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
151 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
156 Вызывает BeaconClient->DestroyBeacon()
157 Записывает в BeaconClient значение nullptr
160 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntil(*Prerequisites, [&Prerequisites](){ return Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1; }))
161 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 1)
162 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 0)
163 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
164 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 1)
165 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1)
166 Записывает в HostUserBeaconClient значение BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId)
167 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient == nullptr)
170 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionToken.InvokeCount == 0)
171 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionToken.CallbackCount == 0)
172 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionAck.InvokeCount == 0)
173 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionAck.CallbackCount == 0)
175 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 2)
181 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
182 Записывает в Prerequisites->GetConfig() значение BaseConfig
183 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
185 Объявляет — TObjectPtr<AOnlineBeaconClient> HostUserBeaconClient;
189 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
190 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
191 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
193 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
194 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
195 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
196 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetNetConnection() != nullptr)
198 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
199 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
200 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
204 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilConnected(*Prerequisites, BeaconClient))
205 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Open)
206 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 1)
207 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 0)
208 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
209 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 1)
210 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 0)
211 Записывает в HostUserBeaconClient значение BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId)
212 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient != nullptr)
213 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
214 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
220 Вызывает BeaconHostObject->DisconnectClient(HostUserBeaconClient)
221 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Open)
222 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 1)
223 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 0)
224 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
225 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 1)
226 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 0)
227 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId) != nullptr)
231 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
232 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Open)
233 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 1)
234 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 0)
235 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
236 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 1)
237 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1)
238 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId) == nullptr)
241 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
242 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
243 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 1)
244 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 1)
245 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
246 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 1)
247 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1)
248 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId) == nullptr)
251 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionToken.InvokeCount == 0)
252 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionToken.CallbackCount == 0)
253 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionAck.InvokeCount == 0)
254 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionAck.CallbackCount == 0)
256 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 2)
259 Возвращает true
```

<a id="sym-559262"></a>

## FOnlineBeaconTestBasicHandshakeSuccess::RunTest::__anon38b7f6dc0102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTest.cpp, строка 160 · function

```
FOnlineBeaconTestBasicHandshakeSuccess::RunTest::__anon38b7f6dc0102()
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — [&Prerequisites]
160 Возвращает Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1
```

<a id="sym-559263"></a>

## FOnlineBeaconTestBasicHandshakeClientTimeout::RunTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTest.cpp, строка 265 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOnlineBeaconTestBasicHandshakeClientTimeout,"System.Engine.Online.OnlineSubsystemUtils.OnlineBeacon.BasicHandshakeClientTimeout",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FOnlineBeaconTestBasicHandshakeClientTimeout::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 265–444

```
267 Объявляет — TSharedPtr<BeaconUnitTest::FTestPrerequisites> Prerequisites = BeaconUnitTest::FTestPrerequisites::TryCreate();
268 Вызывает UTEST_TRUE_EXPR(Prerequisites.IsValid())
270 Записывает в Prerequisites->GetConfig().NetDriver.ServerListenPort значение 9999
273 Объявляет — const BeaconUnitTest::FTestConfig BaseConfig = Prerequisites->GetConfig();
275 Объявляет — FUniqueNetIdStringRef UserId = FUniqueNetIdString::Create(TEXT("User"), TEXT("UnitTest"));
278 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHostObject> BeaconHostObject = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHostObject>(AOnlineBeaconUnitTestHostObject::StaticClass());
279 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHost> BeaconHost = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHost>(AOnlineBeaconUnitTestHost::StaticClass());
280 Операция — ON_SCOPE_EXIT{ if (BeaconHostObject) { BeaconHostObject->Destroy(); } }
281 Операция — ON_SCOPE_EXIT{ if (BeaconHost) { BeaconHost->DestroyBeacon(); } }
282 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconHost))
283 Записывает в BeaconHost->ListenPort значение Prerequisites->GetConfig().NetDriver.ServerListenPort
284 Вызывает BeaconHost->RegisterHost(BeaconHostObject)
285 Вызывает UTEST_TRUE_EXPR(BeaconHost->InitHost())
286 Вызывает BeaconHost->PauseBeaconRequests(false)
288 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconHostNetStats;
289 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconHost, &BeaconHostNetStats))
290 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats.IsValid())
294 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
295 Записывает в Prerequisites->GetConfig() значение BaseConfig
296 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
300 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
301 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
302 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
304 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
305 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
306 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
307 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetNetConnection() != nullptr)
309 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
310 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
311 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
315 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
316 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
317 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
318 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
319 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
322 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::SetSocketFlags(BeaconClient, BeaconUnitTest::ESocketFlags::RecvEnabled))
324 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::SetTimeoutsEnabled(BeaconClient, true))
325 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilDisconnected(*Prerequisites, BeaconClient, BeaconUnitTest::ETickFlags::SleepTickTime))
326 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
327 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconWelcome }))
328 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
333 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
334 Записывает в Prerequisites->GetConfig() значение BaseConfig
335 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
339 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
340 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
341 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
343 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
344 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
345 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
346 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetNetConnection() != nullptr)
348 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
349 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
350 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
354 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
355 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
356 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
357 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
358 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
360 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
361 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
362 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconWelcome }))
363 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
364 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
366 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
367 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
368 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Netspeed, NMT_BeaconJoin }))
369 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
372 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::SetSocketFlags(BeaconClient, BeaconUnitTest::ESocketFlags::RecvEnabled))
374 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::SetTimeoutsEnabled(BeaconClient, true))
375 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilDisconnected(*Prerequisites, BeaconClient, BeaconUnitTest::ETickFlags::SleepTickTime))
376 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
377 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconAssignGUID }))
378 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
383 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
384 Записывает в Prerequisites->GetConfig() значение BaseConfig
385 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
389 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
390 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
391 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
393 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
394 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
395 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
396 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetNetConnection() != nullptr)
398 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
399 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
400 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
404 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
405 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
406 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
407 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
409 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
410 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
411 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconWelcome }))
412 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
413 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
415 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
416 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
417 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
418 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Netspeed, NMT_BeaconJoin }))
419 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
421 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
422 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
423 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconAssignGUID }))
424 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
425 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
427 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
428 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
429 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
430 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconNetGUIDAck }))
431 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
434 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::SetSocketFlags(BeaconClient, BeaconUnitTest::ESocketFlags::RecvEnabled))
436 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::SetTimeoutsEnabled(BeaconClient, true))
437 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilDisconnected(*Prerequisites, BeaconClient, BeaconUnitTest::ETickFlags::SleepTickTime))
438 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
439 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
440 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
443 Возвращает true
```

<a id="sym-559264"></a>

## FOnlineBeaconTestBasicHandshakeHostTimeout::RunTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTest.cpp, строка 449 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOnlineBeaconTestBasicHandshakeHostTimeout,"System.Engine.Online.OnlineSubsystemUtils.OnlineBeacon.BasicHandshakeHostTimeout",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FOnlineBeaconTestBasicHandshakeHostTimeout::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 449–587

```
451 Объявляет — TSharedPtr<BeaconUnitTest::FTestPrerequisites> Prerequisites = BeaconUnitTest::FTestPrerequisites::TryCreate();
452 Вызывает UTEST_TRUE_EXPR(Prerequisites.IsValid())
454 Записывает в Prerequisites->GetConfig().NetDriver.ServerListenPort значение 9999
457 Объявляет — const BeaconUnitTest::FTestConfig BaseConfig = Prerequisites->GetConfig();
459 Объявляет — FUniqueNetIdStringRef UserId = FUniqueNetIdString::Create(TEXT("User"), TEXT("UnitTest"));
462 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHostObject> BeaconHostObject = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHostObject>(AOnlineBeaconUnitTestHostObject::StaticClass());
463 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHost> BeaconHost = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHost>(AOnlineBeaconUnitTestHost::StaticClass());
464 Операция — ON_SCOPE_EXIT{ if (BeaconHostObject) { BeaconHostObject->Destroy(); } }
465 Операция — ON_SCOPE_EXIT{ if (BeaconHost) { BeaconHost->DestroyBeacon(); } }
466 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconHost))
467 Записывает в BeaconHost->ListenPort значение Prerequisites->GetConfig().NetDriver.ServerListenPort
468 Вызывает BeaconHost->RegisterHost(BeaconHostObject)
469 Вызывает UTEST_TRUE_EXPR(BeaconHost->InitHost())
470 Вызывает BeaconHost->PauseBeaconRequests(false)
472 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconHostNetStats;
473 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconHost, &BeaconHostNetStats))
474 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats.IsValid())
478 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
479 Записывает в Prerequisites->GetConfig() значение BaseConfig
480 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
484 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
485 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
486 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
488 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
489 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
490 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
491 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetNetConnection() != nullptr)
493 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
494 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
495 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
499 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
500 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
501 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
502 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
503 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
506 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::SetSocketFlags(BeaconClient, BeaconUnitTest::ESocketFlags::Disabled))
508 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::SetTimeoutsEnabled(BeaconHost, true))
509 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilTimeoutElapsed(*Prerequisites, BeaconUnitTest::ETickFlags::SleepTickTime))
510 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::SetTimeoutsEnabled(BeaconHost, false))
513 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::SetSocketFlags(BeaconClient, BeaconUnitTest::ESocketFlags::Default))
519 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
520 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
521 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconWelcome }))
522 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
527 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
528 Записывает в Prerequisites->GetConfig() значение BaseConfig
529 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
533 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
534 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
535 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
537 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
538 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
539 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
540 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetNetConnection() != nullptr)
542 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
543 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
544 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
548 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
549 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
550 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
551 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
552 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
554 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
555 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
556 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconWelcome }))
557 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
558 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
560 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
561 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
562 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
563 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Netspeed, NMT_BeaconJoin }))
564 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
567 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::SetSocketFlags(BeaconClient, BeaconUnitTest::ESocketFlags::Disabled))
569 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::SetTimeoutsEnabled(BeaconHost, true))
570 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilTimeoutElapsed(*Prerequisites, BeaconUnitTest::ETickFlags::SleepTickTime))
571 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::SetTimeoutsEnabled(BeaconHost, false))
574 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::SetSocketFlags(BeaconClient, BeaconUnitTest::ESocketFlags::Default))
580 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
581 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
582 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconAssignGUID }))
583 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
586 Возвращает true
```

<a id="sym-559265"></a>

## FOnlineBeaconTestEncryptedHandshakeSuccess::RunTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTest.cpp, строка 592 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOnlineBeaconTestEncryptedHandshakeSuccess,"System.Engine.Online.OnlineSubsystemUtils.OnlineBeacon.EncryptedHandshakeSuccess",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FOnlineBeaconTestEncryptedHandshakeSuccess::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 592–1065

```
594 Объявляет — TSharedPtr<BeaconUnitTest::FTestPrerequisites> Prerequisites = BeaconUnitTest::FTestPrerequisites::TryCreate();
595 Вызывает UTEST_TRUE_EXPR(Prerequisites.IsValid())
598 Вызывает UTEST_TRUE_EXPR(CVarNetAllowEncryption.GetValueOnGameThread() != 0)
600 Записывает в Prerequisites->GetConfig().NetDriver.ServerListenPort значение 9999
603 Записывает в Prerequisites->GetConfig().Encryption.bEnabled значение true
604 Записывает в Prerequisites->GetConfig().Encryption.NetDriverEncryptionComponentName значение TEXT("AESGCMHandlerComponent")
607 Объявляет — const BeaconUnitTest::FTestConfig BaseConfig = Prerequisites->GetConfig();
610 Объявляет — const FString EncryptionIdentitfier = TEXT("test");
611 Объявляет — const FString Base64EncryptionKey = TEXT("IYaVIE38d6J9VfbPULuSMfn3/axig797U8DVJyRm1/c=");
612 Объявляет — TArray<uint8> DecodedEncryptionKey;
613 Вызывает UTEST_TRUE_EXPR(FBase64::Decode(Base64EncryptionKey, DecodedEncryptionKey))
615 Объявляет — FUniqueNetIdStringRef UserId = FUniqueNetIdString::Create(TEXT("User"), TEXT("UnitTest"));
618 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHostObject> BeaconHostObject = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHostObject>(AOnlineBeaconUnitTestHostObject::StaticClass());
619 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHost> BeaconHost = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHost>(AOnlineBeaconUnitTestHost::StaticClass());
620 Операция — ON_SCOPE_EXIT{ if (BeaconHostObject) { BeaconHostObject->Destroy(); } }
621 Операция — ON_SCOPE_EXIT{ if (BeaconHost) { BeaconHost->DestroyBeacon(); } }
622 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconHost))
623 Записывает в BeaconHost->ListenPort значение Prerequisites->GetConfig().NetDriver.ServerListenPort
624 Вызывает BeaconHost->RegisterHost(BeaconHostObject)
625 Вызывает UTEST_TRUE_EXPR(BeaconHost->InitHost())
626 Вызывает BeaconHost->PauseBeaconRequests(false)
628 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconHostNetStats;
629 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconHost, &BeaconHostNetStats))
630 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats.IsValid())
635 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
636 Записывает в Prerequisites->GetConfig() значение BaseConfig
637 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
661 Записывает в Prerequisites->GetConfig().Encryption.FailureAction значение EEncryptionFailureAction::RejectConnection
664 Записывает в Prerequisites->GetConfig().Encryption.Host.bDelayDelegate значение false
665 Записывает в Prerequisites->GetConfig().Encryption.Host.Response значение EEncryptionResponse::Success
666 Вызывает Prerequisites->GetConfig().Encryption.Host.ErrorMsg.Empty()
667 Записывает в Prerequisites->GetConfig().Encryption.Host.EncryptionData.Key значение DecodedEncryptionKey
668 Записывает в Prerequisites->GetConfig().Encryption.Host.EncryptionData.Identifier значение EncryptionIdentitfier
671 Записывает в Prerequisites->GetConfig().Encryption.Client.bDelayDelegate значение false
672 Записывает в Prerequisites->GetConfig().Encryption.Client.Response значение EEncryptionResponse::Success
673 Вызывает Prerequisites->GetConfig().Encryption.Client.ErrorMsg.Empty()
674 Записывает в Prerequisites->GetConfig().Encryption.Client.EncryptionData.Key значение DecodedEncryptionKey
675 Записывает в Prerequisites->GetConfig().Encryption.Client.EncryptionData.Identifier значение EncryptionIdentitfier
677 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
679 Объявляет — TObjectPtr<AOnlineBeaconClient> HostUserBeaconClient;
683 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
684 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
685 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
687 Вызывает BeaconClient->SetEncryptionData(Prerequisites->GetConfig().Encryption.Client.EncryptionData)
688 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
689 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
690 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 0)
692 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
693 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
694 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
698 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
699 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
700 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
701 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
702 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionToken.InvokeCount == 1)
703 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 0)
704 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
706 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
707 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
708 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_EncryptionAck, NMT_BeaconWelcome }))
709 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
710 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionAck.InvokeCount == 0)
711 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 0)
712 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
714 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
715 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
716 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
717 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Netspeed, NMT_BeaconJoin }))
718 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
720 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
721 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
722 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconAssignGUID }))
723 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
724 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
726 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
727 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
728 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
729 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconNetGUIDAck }))
730 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
733 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
734 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Open)
735 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
736 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
741 Вызывает BeaconClient->DestroyBeacon()
742 Записывает в BeaconClient значение nullptr
745 Записывает в HostUserBeaconClient значение BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId)
746 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient != nullptr)
747 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntil(*Prerequisites, [&Prerequisites](){ return Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1; }))
753 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
754 Записывает в Prerequisites->GetConfig() значение BaseConfig
755 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
759 Записывает в Prerequisites->GetConfig().Encryption.FailureAction значение EEncryptionFailureAction::RejectConnection
762 Записывает в Prerequisites->GetConfig().Encryption.Host.bDelayDelegate значение false
763 Записывает в Prerequisites->GetConfig().Encryption.Host.Response значение EEncryptionResponse::Success
764 Вызывает Prerequisites->GetConfig().Encryption.Host.ErrorMsg.Empty()
765 Записывает в Prerequisites->GetConfig().Encryption.Host.EncryptionData.Key значение DecodedEncryptionKey
766 Записывает в Prerequisites->GetConfig().Encryption.Host.EncryptionData.Identifier значение EncryptionIdentitfier
769 Записывает в Prerequisites->GetConfig().Encryption.Client.bDelayDelegate значение false
770 Записывает в Prerequisites->GetConfig().Encryption.Client.Response значение EEncryptionResponse::Success
771 Вызывает Prerequisites->GetConfig().Encryption.Client.ErrorMsg.Empty()
772 Записывает в Prerequisites->GetConfig().Encryption.Client.EncryptionData.Key значение DecodedEncryptionKey
773 Записывает в Prerequisites->GetConfig().Encryption.Client.EncryptionData.Identifier значение EncryptionIdentitfier
775 Объявляет — TObjectPtr<AOnlineBeaconClient> HostUserBeaconClient;
779 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
780 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
781 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
783 Вызывает BeaconClient->SetEncryptionData(Prerequisites->GetConfig().Encryption.Client.EncryptionData)
784 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
785 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 0)
787 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
788 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
789 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
792 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilConnectionInitialized(*Prerequisites, BeaconClient))
793 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 0)
794 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
797 Вызывает BeaconClient->SetEncryptionData(FEncryptionData())
801 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
802 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
803 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
804 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
805 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionToken.InvokeCount == 1)
806 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionToken.CallbackCount == 1)
807 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 0)
808 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
810 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
811 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
812 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_EncryptionAck, NMT_BeaconWelcome }))
813 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
814 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionAck.InvokeCount == 1)
815 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionAck.CallbackCount == 1)
816 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 0)
817 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
819 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
820 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
821 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
822 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Netspeed, NMT_BeaconJoin }))
823 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
825 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
826 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
827 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconAssignGUID }))
828 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
829 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
831 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
832 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
833 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
834 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconNetGUIDAck }))
835 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
838 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
839 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Open)
840 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
841 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
846 Вызывает BeaconClient->DestroyBeacon()
847 Записывает в BeaconClient значение nullptr
850 Записывает в HostUserBeaconClient значение BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId)
851 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient != nullptr)
852 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntil(*Prerequisites, [&Prerequisites](){ return Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1; }))
859 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
860 Записывает в Prerequisites->GetConfig() значение BaseConfig
861 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
865 Записывает в Prerequisites->GetConfig().Encryption.FailureAction значение EEncryptionFailureAction::RejectConnection
868 Записывает в Prerequisites->GetConfig().Encryption.Host.bDelayDelegate значение true
869 Записывает в Prerequisites->GetConfig().Encryption.Host.Response значение EEncryptionResponse::Success
870 Вызывает Prerequisites->GetConfig().Encryption.Host.ErrorMsg.Empty()
871 Записывает в Prerequisites->GetConfig().Encryption.Host.EncryptionData.Key значение DecodedEncryptionKey
872 Записывает в Prerequisites->GetConfig().Encryption.Host.EncryptionData.Identifier значение EncryptionIdentitfier
875 Записывает в Prerequisites->GetConfig().Encryption.Client.bDelayDelegate значение true
876 Записывает в Prerequisites->GetConfig().Encryption.Client.Response значение EEncryptionResponse::Success
877 Вызывает Prerequisites->GetConfig().Encryption.Client.ErrorMsg.Empty()
878 Записывает в Prerequisites->GetConfig().Encryption.Client.EncryptionData.Key значение DecodedEncryptionKey
879 Записывает в Prerequisites->GetConfig().Encryption.Client.EncryptionData.Identifier значение EncryptionIdentitfier
881 Объявляет — TObjectPtr<AOnlineBeaconClient> HostUserBeaconClient;
885 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
886 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
887 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
889 Вызывает BeaconClient->SetEncryptionData(Prerequisites->GetConfig().Encryption.Client.EncryptionData)
890 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
891 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
892 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
894 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
895 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
896 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
899 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilConnectionInitialized(*Prerequisites, BeaconClient))
900 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
901 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
902 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
903 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 0)
906 Вызывает BeaconClient->SetEncryptionData(FEncryptionData())
910 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
911 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
912 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
913 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
914 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionToken.InvokeCount == 1)
915 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionToken.CallbackCount == 0)
916 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 0)
917 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
920 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
921 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
922 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
923 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
924 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionToken.CallbackCount == 1)
926 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
927 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
928 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_EncryptionAck, NMT_BeaconWelcome }))
929 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
930 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionAck.InvokeCount == 1)
931 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionAck.CallbackCount == 0)
932 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 0)
933 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
936 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
937 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
938 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
939 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Netspeed, NMT_BeaconJoin }))
940 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionAck.CallbackCount == 1)
941 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
943 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
944 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
945 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconAssignGUID }))
946 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
947 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
949 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
950 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
951 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
952 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconNetGUIDAck }))
953 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
956 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
957 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Open)
958 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
959 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
964 Вызывает BeaconClient->DestroyBeacon()
965 Записывает в BeaconClient значение nullptr
968 Записывает в HostUserBeaconClient значение BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId)
969 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient != nullptr)
970 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntil(*Prerequisites, [&Prerequisites](){ return Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1; }))
981 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
982 Записывает в Prerequisites->GetConfig() значение BaseConfig
983 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
986 Записывает в Prerequisites->GetConfig().Encryption.FailureAction значение EEncryptionFailureAction::AllowConnection
988 Объявляет — TObjectPtr<AOnlineBeaconClient> HostUserBeaconClient;
992 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
993 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
994 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
996 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
997 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
998 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1000 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
1001 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
1002 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
1005 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilConnectionInitialized(*Prerequisites, BeaconClient))
1006 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1007 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1008 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1009 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 1)
1013 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
1014 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1015 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1016 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
1017 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionToken.InvokeCount == 0)
1018 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 2)
1019 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1021 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1022 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1023 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconWelcome }))
1024 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1025 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionAck.InvokeCount == 0)
1026 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
1028 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1029 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1030 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1031 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Netspeed, NMT_BeaconJoin }))
1032 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1034 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1035 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1036 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconAssignGUID }))
1037 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1038 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
1040 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1041 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1042 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1043 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconNetGUIDAck }))
1044 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1047 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1048 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Open)
1049 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1050 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1055 Вызывает BeaconClient->DestroyBeacon()
1056 Записывает в BeaconClient значение nullptr
1059 Записывает в HostUserBeaconClient значение BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId)
1060 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient != nullptr)
1061 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntil(*Prerequisites, [&Prerequisites](){ return Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1; }))
1064 Возвращает true
```

<a id="sym-559266"></a>

## FOnlineBeaconTestEncryptedHandshakeSuccess::RunTest::__anon38b7f6dc0202

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTest.cpp, строка 747 · function

```
FOnlineBeaconTestEncryptedHandshakeSuccess::RunTest::__anon38b7f6dc0202()
```

Лямбда AST · строки 747–747

```
747 Захват лямбды — [&Prerequisites]
747 Возвращает Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1
```

<a id="sym-559267"></a>

## FOnlineBeaconTestEncryptedHandshakeSuccess::RunTest::__anon38b7f6dc0302

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTest.cpp, строка 852 · function

```
FOnlineBeaconTestEncryptedHandshakeSuccess::RunTest::__anon38b7f6dc0302()
```

Лямбда AST · строки 852–852

```
852 Захват лямбды — [&Prerequisites]
852 Возвращает Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1
```

<a id="sym-559268"></a>

## FOnlineBeaconTestEncryptedHandshakeSuccess::RunTest::__anon38b7f6dc0402

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTest.cpp, строка 970 · function

```
FOnlineBeaconTestEncryptedHandshakeSuccess::RunTest::__anon38b7f6dc0402()
```

Лямбда AST · строки 970–970

```
970 Захват лямбды — [&Prerequisites]
970 Возвращает Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1
```

<a id="sym-559269"></a>

## FOnlineBeaconTestEncryptedHandshakeSuccess::RunTest::__anon38b7f6dc0502

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTest.cpp, строка 1061 · function

```
FOnlineBeaconTestEncryptedHandshakeSuccess::RunTest::__anon38b7f6dc0502()
```

Лямбда AST · строки 1061–1061

```
1061 Захват лямбды — [&Prerequisites]
1061 Возвращает Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1
```

<a id="sym-559270"></a>

## FOnlineBeaconTestEncryptedHandshakeFailed::RunTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTest.cpp, строка 1070 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOnlineBeaconTestEncryptedHandshakeFailed,"System.Engine.Online.OnlineSubsystemUtils.OnlineBeacon.EncryptedHandshakeFailed",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FOnlineBeaconTestEncryptedHandshakeFailed::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 1070–1529

```
1072 Объявляет — TSharedPtr<BeaconUnitTest::FTestPrerequisites> Prerequisites = BeaconUnitTest::FTestPrerequisites::TryCreate();
1073 Вызывает UTEST_TRUE_EXPR(Prerequisites.IsValid())
1076 Вызывает UTEST_TRUE_EXPR(CVarNetAllowEncryption.GetValueOnGameThread() != 0)
1078 Записывает в Prerequisites->GetConfig().NetDriver.ServerListenPort значение 9999
1081 Записывает в Prerequisites->GetConfig().Encryption.bEnabled значение true
1082 Записывает в Prerequisites->GetConfig().Encryption.NetDriverEncryptionComponentName значение TEXT("AESGCMHandlerComponent")
1085 Объявляет — const BeaconUnitTest::FTestConfig BaseConfig = Prerequisites->GetConfig();
1088 Объявляет — const FString EncryptionIdentitfier = TEXT("test");
1089 Объявляет — const FString Base64EncryptionKey = TEXT("IYaVIE38d6J9VfbPULuSMfn3/axig797U8DVJyRm1/c=");
1090 Объявляет — TArray<uint8> DecodedEncryptionKey;
1091 Вызывает UTEST_TRUE_EXPR(FBase64::Decode(Base64EncryptionKey, DecodedEncryptionKey))
1093 Объявляет — FUniqueNetIdStringRef UserId = FUniqueNetIdString::Create(TEXT("User"), TEXT("UnitTest"));
1096 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHostObject> BeaconHostObject = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHostObject>(AOnlineBeaconUnitTestHostObject::StaticClass());
1097 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHost> BeaconHost = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHost>(AOnlineBeaconUnitTestHost::StaticClass());
1098 Операция — ON_SCOPE_EXIT{ if (BeaconHostObject) { BeaconHostObject->Destroy(); } }
1099 Операция — ON_SCOPE_EXIT{ if (BeaconHost) { BeaconHost->DestroyBeacon(); } }
1100 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconHost))
1101 Записывает в BeaconHost->ListenPort значение Prerequisites->GetConfig().NetDriver.ServerListenPort
1102 Вызывает BeaconHost->RegisterHost(BeaconHostObject)
1103 Вызывает UTEST_TRUE_EXPR(BeaconHost->InitHost())
1104 Вызывает BeaconHost->PauseBeaconRequests(false)
1106 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconHostNetStats;
1107 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconHost, &BeaconHostNetStats))
1108 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats.IsValid())
1117 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1118 Записывает в Prerequisites->GetConfig() значение BaseConfig
1119 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
1121 Записывает в Prerequisites->GetConfig().Encryption.FailureAction значение EEncryptionFailureAction::RejectConnection
1124 Записывает в Prerequisites->GetConfig().Encryption.Host.bDelayDelegate значение false
1125 Записывает в Prerequisites->GetConfig().Encryption.Host.Response значение EEncryptionResponse::Failure
1126 Вызывает Prerequisites->GetConfig().Encryption.Host.ErrorMsg.Empty()
1127 Записывает в Prerequisites->GetConfig().Encryption.Host.EncryptionData.Key значение DecodedEncryptionKey
1128 Записывает в Prerequisites->GetConfig().Encryption.Host.EncryptionData.Identifier значение EncryptionIdentitfier
1131 Записывает в Prerequisites->GetConfig().Encryption.Client.bDelayDelegate значение false
1132 Записывает в Prerequisites->GetConfig().Encryption.Client.Response значение EEncryptionResponse::Success
1133 Вызывает Prerequisites->GetConfig().Encryption.Client.ErrorMsg.Empty()
1134 Записывает в Prerequisites->GetConfig().Encryption.Client.EncryptionData.Key значение DecodedEncryptionKey
1135 Записывает в Prerequisites->GetConfig().Encryption.Client.EncryptionData.Identifier значение EncryptionIdentitfier
1139 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
1140 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
1141 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
1143 Вызывает BeaconClient->SetEncryptionData(Prerequisites->GetConfig().Encryption.Client.EncryptionData)
1144 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
1145 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1146 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 0)
1148 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
1149 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
1150 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
1153 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilConnectionInitialized(*Prerequisites, BeaconClient))
1154 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1155 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1156 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1160 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
1161 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1162 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1163 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
1164 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1166 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilDisconnected(*Prerequisites, BeaconClient))
1167 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
1168 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Failure }))
1169 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 1)
1170 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionToken.InvokeCount == 1)
1171 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionAck.InvokeCount == 0)
1172 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 0)
1183 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1184 Записывает в Prerequisites->GetConfig() значение BaseConfig
1185 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
1187 Записывает в Prerequisites->GetConfig().Encryption.FailureAction значение EEncryptionFailureAction::RejectConnection
1190 Записывает в Prerequisites->GetConfig().Encryption.Host.bDelayDelegate значение false
1191 Записывает в Prerequisites->GetConfig().Encryption.Host.Response значение EEncryptionResponse::Success
1192 Вызывает Prerequisites->GetConfig().Encryption.Host.ErrorMsg.Empty()
1193 Записывает в Prerequisites->GetConfig().Encryption.Host.EncryptionData.Key значение DecodedEncryptionKey
1194 Записывает в Prerequisites->GetConfig().Encryption.Host.EncryptionData.Identifier значение EncryptionIdentitfier
1197 Записывает в Prerequisites->GetConfig().Encryption.Client.bDelayDelegate значение false
1198 Записывает в Prerequisites->GetConfig().Encryption.Client.Response значение EEncryptionResponse::Failure
1199 Вызывает Prerequisites->GetConfig().Encryption.Client.ErrorMsg.Empty()
1200 Записывает в Prerequisites->GetConfig().Encryption.Client.EncryptionData.Key значение DecodedEncryptionKey
1201 Записывает в Prerequisites->GetConfig().Encryption.Client.EncryptionData.Identifier значение EncryptionIdentitfier
1205 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
1206 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
1207 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
1209 Вызывает BeaconClient->SetEncryptionData(Prerequisites->GetConfig().Encryption.Client.EncryptionData)
1210 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
1211 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 0)
1213 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
1214 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
1215 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
1218 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilConnectionInitialized(*Prerequisites, BeaconClient))
1219 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1220 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1221 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1222 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 0)
1225 Вызывает BeaconClient->SetEncryptionData(FEncryptionData())
1229 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
1230 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1231 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1232 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
1233 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionToken.InvokeCount == 1)
1234 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionToken.CallbackCount == 1)
1235 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 0)
1236 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1237 Записывает в Prerequisites->GetStats().Encryption значение BeaconUnitTest::FTestStats::FEncryption()
1239 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1240 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
1241 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_EncryptionAck }))
1242 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1243 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionAck.InvokeCount == 1)
1244 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionAck.CallbackCount == 1)
1245 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 0)
1256 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1257 Записывает в Prerequisites->GetConfig() значение BaseConfig
1258 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
1262 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
1263 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
1264 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
1266 Записывает в Prerequisites->GetConfig().Encryption.FailureAction значение EEncryptionFailureAction::AllowConnection
1268 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
1269 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1271 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
1272 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
1273 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
1276 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilConnectionInitialized(*Prerequisites, BeaconClient))
1277 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1278 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1279 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1280 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 1)
1284 Записывает в Prerequisites->GetConfig().Encryption.FailureAction значение EEncryptionFailureAction::Default
1286 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
1287 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1288 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1289 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
1290 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionToken.InvokeCount == 0)
1291 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 2)
1292 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1294 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilDisconnected(*Prerequisites, BeaconClient))
1295 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
1296 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Failure }))
1297 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1298 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 1)
1309 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1310 Записывает в Prerequisites->GetConfig() значение BaseConfig
1311 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
1315 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
1316 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
1317 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
1319 Записывает в Prerequisites->GetConfig().Encryption.FailureAction значение EEncryptionFailureAction::AllowConnection
1321 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
1322 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1324 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
1325 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
1326 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
1329 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilConnectionInitialized(*Prerequisites, BeaconClient))
1330 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1331 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1332 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1333 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 1)
1337 Записывает в Prerequisites->GetConfig().Encryption.FailureAction значение EEncryptionFailureAction::RejectConnection
1339 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
1340 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1341 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
1342 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionToken.InvokeCount == 0)
1343 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 2)
1344 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1346 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilDisconnected(*Prerequisites, BeaconClient))
1347 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
1348 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Failure }))
1349 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1350 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 1)
1359 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1360 Записывает в Prerequisites->GetConfig() значение BaseConfig
1361 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
1364 Записывает в Prerequisites->GetConfig().Encryption.FailureAction значение EEncryptionFailureAction::Default
1368 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
1369 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
1370 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
1372 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
1373 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1374 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1376 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
1377 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
1378 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
1381 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilConnectionInitialized(*Prerequisites, BeaconClient))
1382 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
1383 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1384 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1385 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 1)
1396 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1397 Записывает в Prerequisites->GetConfig() значение BaseConfig
1398 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
1401 Записывает в Prerequisites->GetConfig().Encryption.FailureAction значение EEncryptionFailureAction::AllowConnection
1405 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
1406 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
1407 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
1409 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
1410 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1411 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1413 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
1414 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
1415 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
1418 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilConnectionInitialized(*Prerequisites, BeaconClient))
1419 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1420 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1421 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1422 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 1)
1424 Вызывает Prerequisites->UnbindNetEncryptionDelegates()
1425 Операция — ON_SCOPE_EXIT{ Prerequisites->BindNetEncryptionDelegates(); }
1429 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
1430 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1431 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1432 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
1433 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionToken.InvokeCount == 0)
1434 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 1)
1435 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1437 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilDisconnected(*Prerequisites, BeaconClient))
1438 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
1439 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Failure }))
1440 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1441 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 1)
1450 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1451 Записывает в Prerequisites->GetConfig() значение BaseConfig
1452 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
1455 Записывает в Prerequisites->GetConfig().Encryption.FailureAction значение EEncryptionFailureAction::RejectConnection
1459 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
1460 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
1461 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
1463 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
1464 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1465 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1467 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
1468 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
1469 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
1472 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilConnectionInitialized(*Prerequisites, BeaconClient))
1473 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
1474 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 1)
1475 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1485 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1486 Записывает в Prerequisites->GetConfig() значение BaseConfig
1487 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
1490 Записывает в Prerequisites->GetConfig().Encryption.FailureAction значение EEncryptionFailureAction::AllowConnection
1494 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
1495 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
1496 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
1498 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
1500 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
1501 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
1502 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
1505 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilConnectionInitialized(*Prerequisites, BeaconClient))
1506 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 1)
1508 Вызывает Prerequisites->UnbindNetEncryptionDelegates()
1509 Операция — ON_SCOPE_EXIT{ Prerequisites->BindNetEncryptionDelegates(); }
1513 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
1514 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1515 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1516 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
1517 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionToken.InvokeCount == 0)
1518 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Encryption.NetworkEncryptionFailure.InvokeCount == 1)
1519 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1521 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilDisconnected(*Prerequisites, BeaconClient))
1522 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
1523 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Failure }))
1524 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1525 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 1)
1528 Возвращает true
```

<a id="sym-559271"></a>

## FOnlineBeaconTestAuthenticatedHandshakeSuccess::RunTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTest.cpp, строка 1534 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOnlineBeaconTestAuthenticatedHandshakeSuccess,"System.Engine.Online.OnlineSubsystemUtils.OnlineBeacon.AuthenticatedHandshakeSuccess",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FOnlineBeaconTestAuthenticatedHandshakeSuccess::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 1534–1855

```
1536 Объявляет — TSharedPtr<BeaconUnitTest::FTestPrerequisites> Prerequisites = BeaconUnitTest::FTestPrerequisites::TryCreate();
1537 Вызывает UTEST_TRUE_EXPR(Prerequisites.IsValid())
1539 Записывает в Prerequisites->GetConfig().Auth.bEnabled значение true
1540 Записывает в Prerequisites->GetConfig().NetDriver.ServerListenPort значение 9999
1543 Объявляет — const BeaconUnitTest::FTestConfig BaseConfig = Prerequisites->GetConfig();
1545 Объявляет — FUniqueNetIdStringRef UserId = FUniqueNetIdString::Create(TEXT("User"), TEXT("UnitTest"));
1548 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHostObject> BeaconHostObject = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHostObject>(AOnlineBeaconUnitTestHostObject::StaticClass());
1549 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHost> BeaconHost = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHost>(AOnlineBeaconUnitTestHost::StaticClass());
1550 Операция — ON_SCOPE_EXIT{ if (BeaconHostObject) { BeaconHostObject->Destroy(); } }
1551 Операция — ON_SCOPE_EXIT{ if (BeaconHost) { BeaconHost->DestroyBeacon(); } }
1552 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconHost))
1553 Записывает в BeaconHost->ListenPort значение Prerequisites->GetConfig().NetDriver.ServerListenPort
1554 Вызывает BeaconHost->RegisterHost(BeaconHostObject)
1555 Вызывает UTEST_TRUE_EXPR(BeaconHost->InitHost())
1556 Вызывает BeaconHost->PauseBeaconRequests(false)
1558 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconHostNetStats;
1559 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconHost, &BeaconHostNetStats))
1560 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats.IsValid())
1565 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1566 Записывает в Prerequisites->GetConfig() значение BaseConfig
1567 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
1569 Записывает в Prerequisites->GetConfig().Auth.Result значение FOnlineError::Success()
1571 Объявляет — TObjectPtr<AOnlineBeaconClient> HostUserBeaconClient;
1575 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
1576 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
1577 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
1579 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
1580 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
1581 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1582 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetNetConnection() != nullptr)
1584 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
1585 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
1586 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
1590 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
1591 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1592 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1593 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
1594 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId) == nullptr)
1595 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1597 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1598 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1599 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Challenge }))
1600 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1601 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
1603 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1604 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1605 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1606 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Login }))
1607 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId) == nullptr)
1608 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1610 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1611 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1612 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconWelcome }))
1613 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1614 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
1616 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1617 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1618 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1619 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Netspeed, NMT_BeaconJoin }))
1620 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId) == nullptr)
1621 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1623 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1624 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1625 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconAssignGUID }))
1626 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1627 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
1629 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1630 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1631 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1632 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconNetGUIDAck }))
1633 Записывает в HostUserBeaconClient значение BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId)
1634 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient != nullptr)
1635 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient->GetUniqueId() == *UserId)
1636 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1639 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1640 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Open)
1641 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1642 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1647 Вызывает BeaconClient->DestroyBeacon()
1648 Записывает в BeaconClient значение nullptr
1651 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntil(*Prerequisites, [&Prerequisites](){ return Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1; }))
1652 Записывает в HostUserBeaconClient значение BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId)
1653 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient == nullptr)
1659 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1660 Записывает в Prerequisites->GetConfig() значение BaseConfig
1661 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
1663 Записывает в Prerequisites->GetConfig().Auth.bEnabled значение true
1664 Записывает в Prerequisites->GetConfig().Auth.bDelayDelegate значение true
1665 Записывает в Prerequisites->GetConfig().Auth.Result значение FOnlineError::Success()
1667 Объявляет — TObjectPtr<AOnlineBeaconClient> HostUserBeaconClient;
1671 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
1672 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
1673 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
1675 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
1676 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
1677 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1678 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetNetConnection() != nullptr)
1680 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
1681 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
1682 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
1686 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
1687 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1688 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1689 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
1690 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId) == nullptr)
1691 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1693 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1694 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1695 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Challenge }))
1696 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1697 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
1699 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1700 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1701 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1702 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Login }))
1703 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId) == nullptr)
1704 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1706 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1707 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1708 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1709 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1711 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1712 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1713 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconWelcome }))
1714 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1715 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
1717 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1718 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1719 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1720 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Netspeed, NMT_BeaconJoin }))
1721 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId) == nullptr)
1722 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1724 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1725 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1726 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconAssignGUID }))
1727 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1728 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
1730 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1731 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1732 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1733 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconNetGUIDAck }))
1734 Записывает в HostUserBeaconClient значение BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId)
1735 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient != nullptr)
1736 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient->GetUniqueId() == *UserId)
1737 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1740 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1741 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Open)
1742 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1743 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1748 Вызывает BeaconClient->DestroyBeacon()
1749 Записывает в BeaconClient значение nullptr
1752 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntil(*Prerequisites, [&Prerequisites](){ return Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1; }))
1753 Записывает в HostUserBeaconClient значение BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId)
1754 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient == nullptr)
1759 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1760 Записывает в Prerequisites->GetConfig() значение BaseConfig
1761 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
1763 Записывает в Prerequisites->GetConfig().Auth.bEnabled значение true
1764 Записывает в Prerequisites->GetConfig().Auth.Result значение FOnlineError::Success()
1766 Записывает в Prerequisites->GetConfig().Auth.Verify.bEnabled значение true
1767 Записывает в Prerequisites->GetConfig().Auth.Verify.bResult значение true
1769 Объявляет — TObjectPtr<AOnlineBeaconClient> HostUserBeaconClient;
1773 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
1774 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
1775 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
1777 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
1778 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
1779 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1780 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetNetConnection() != nullptr)
1782 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
1783 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
1784 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
1788 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
1789 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1790 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1791 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
1792 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId) == nullptr)
1793 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1795 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1796 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1797 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Challenge }))
1798 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1799 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
1801 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1802 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1803 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1804 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Login }))
1805 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId) == nullptr)
1806 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1808 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1809 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1810 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconWelcome }))
1811 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1812 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
1814 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1815 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1816 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1817 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Netspeed, NMT_BeaconJoin }))
1818 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId) == nullptr)
1819 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1821 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1822 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1823 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconAssignGUID }))
1824 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1825 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
1827 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1828 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1829 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1830 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconNetGUIDAck }))
1831 Записывает в HostUserBeaconClient значение BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId)
1832 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient != nullptr)
1833 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient->GetUniqueId() == *UserId)
1834 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1837 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1838 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Open)
1839 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1840 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1845 Вызывает BeaconClient->DestroyBeacon()
1846 Записывает в BeaconClient значение nullptr
1849 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntil(*Prerequisites, [&Prerequisites](){ return Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1; }))
1850 Записывает в HostUserBeaconClient значение BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId)
1851 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient == nullptr)
1854 Возвращает true
```

<a id="sym-559272"></a>

## FOnlineBeaconTestAuthenticatedHandshakeSuccess::RunTest::__anon38b7f6dc0602

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTest.cpp, строка 1651 · function

```
FOnlineBeaconTestAuthenticatedHandshakeSuccess::RunTest::__anon38b7f6dc0602()
```

Лямбда AST · строки 1651–1651

```
1651 Захват лямбды — [&Prerequisites]
1651 Возвращает Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1
```

<a id="sym-559273"></a>

## FOnlineBeaconTestAuthenticatedHandshakeSuccess::RunTest::__anon38b7f6dc0702

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTest.cpp, строка 1752 · function

```
FOnlineBeaconTestAuthenticatedHandshakeSuccess::RunTest::__anon38b7f6dc0702()
```

Лямбда AST · строки 1752–1752

```
1752 Захват лямбды — [&Prerequisites]
1752 Возвращает Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1
```

<a id="sym-559274"></a>

## FOnlineBeaconTestAuthenticatedHandshakeSuccess::RunTest::__anon38b7f6dc0802

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTest.cpp, строка 1849 · function

```
FOnlineBeaconTestAuthenticatedHandshakeSuccess::RunTest::__anon38b7f6dc0802()
```

Лямбда AST · строки 1849–1849

```
1849 Захват лямбды — [&Prerequisites]
1849 Возвращает Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1
```

<a id="sym-559275"></a>

## FOnlineBeaconTestAuthenticatedHandshakeFailure::RunTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTest.cpp, строка 1860 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOnlineBeaconTestAuthenticatedHandshakeFailure,"System.Engine.Online.OnlineSubsystemUtils.OnlineBeacon.AuthenticatedHandshakeFailure",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FOnlineBeaconTestAuthenticatedHandshakeFailure::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 1860–2075

```
1862 Объявляет — TSharedPtr<BeaconUnitTest::FTestPrerequisites> Prerequisites = BeaconUnitTest::FTestPrerequisites::TryCreate();
1863 Вызывает UTEST_TRUE_EXPR(Prerequisites.IsValid())
1865 Записывает в Prerequisites->GetConfig().Auth.bEnabled значение true
1866 Записывает в Prerequisites->GetConfig().NetDriver.ServerListenPort значение 9999
1869 Объявляет — const BeaconUnitTest::FTestConfig BaseConfig = Prerequisites->GetConfig();
1871 Объявляет — FUniqueNetIdStringRef UserId = FUniqueNetIdString::Create(TEXT("User"), TEXT("UnitTest"));
1874 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHostObject> BeaconHostObject = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHostObject>(AOnlineBeaconUnitTestHostObject::StaticClass());
1875 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHost> BeaconHost = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHost>(AOnlineBeaconUnitTestHost::StaticClass());
1876 Операция — ON_SCOPE_EXIT{ if (BeaconHostObject) { BeaconHostObject->Destroy(); } }
1877 Операция — ON_SCOPE_EXIT{ if (BeaconHost) { BeaconHost->DestroyBeacon(); } }
1878 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconHost))
1879 Записывает в BeaconHost->ListenPort значение Prerequisites->GetConfig().NetDriver.ServerListenPort
1880 Вызывает BeaconHost->RegisterHost(BeaconHostObject)
1881 Вызывает UTEST_TRUE_EXPR(BeaconHost->InitHost())
1882 Вызывает BeaconHost->PauseBeaconRequests(false)
1884 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconHostNetStats;
1885 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconHost, &BeaconHostNetStats))
1886 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats.IsValid())
1891 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1892 Записывает в Prerequisites->GetConfig() значение BaseConfig
1893 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
1895 Записывает в Prerequisites->GetConfig().Auth.bEnabled значение true
1896 Записывает в Prerequisites->GetConfig().Auth.Result значение OnlineIdentity::Errors::InvalidCreds()
1900 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
1901 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
1902 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
1904 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
1905 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
1906 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1907 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetNetConnection() != nullptr)
1909 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
1910 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
1911 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
1915 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
1916 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1917 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1918 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
1919 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId) == nullptr)
1920 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1922 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1923 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1924 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Challenge }))
1925 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1926 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
1928 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1929 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1930 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1931 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Login }))
1932 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId) == nullptr)
1933 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1935 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1936 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
1937 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Failure }))
1938 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1939 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 1)
1940 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
1946 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1947 Записывает в Prerequisites->GetConfig() значение BaseConfig
1948 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
1950 Записывает в Prerequisites->GetConfig().Auth.bEnabled значение true
1951 Записывает в Prerequisites->GetConfig().Auth.bDelayDelegate значение true
1952 Записывает в Prerequisites->GetConfig().Auth.Result значение OnlineIdentity::Errors::InvalidCreds()
1956 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
1957 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
1958 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
1960 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
1961 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
1962 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1963 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetNetConnection() != nullptr)
1965 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
1966 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
1967 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
1971 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
1972 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1973 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1974 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
1975 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId) == nullptr)
1976 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1978 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1979 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1980 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Challenge }))
1981 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1982 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
1984 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1985 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1986 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1987 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Login }))
1988 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId) == nullptr)
1989 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
1991 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1992 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
1993 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
1994 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
1996 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
1997 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
1998 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Failure }))
1999 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
2000 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 1)
2001 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
2006 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
2007 Записывает в Prerequisites->GetConfig() значение BaseConfig
2008 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
2010 Записывает в Prerequisites->GetConfig().Auth.bEnabled значение true
2011 Записывает в Prerequisites->GetConfig().Auth.Result значение FOnlineError::Success()
2013 Записывает в Prerequisites->GetConfig().Auth.Verify.bEnabled значение true
2014 Записывает в Prerequisites->GetConfig().Auth.Verify.bResult значение false
2018 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
2019 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
2020 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
2022 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
2023 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
2024 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
2025 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetNetConnection() != nullptr)
2027 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
2028 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
2029 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
2033 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
2034 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
2035 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
2036 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
2037 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId) == nullptr)
2038 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
2040 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
2041 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
2042 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Challenge }))
2043 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
2044 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
2046 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
2047 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
2048 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
2049 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Login }))
2050 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId) == nullptr)
2051 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
2053 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
2054 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
2055 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconWelcome }))
2056 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
2057 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
2059 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
2060 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
2061 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
2062 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Netspeed, NMT_BeaconJoin }))
2063 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId) == nullptr)
2064 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
2066 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
2067 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
2068 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Failure }))
2069 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
2070 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 1)
2071 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
2074 Возвращает true
```

<a id="sym-559276"></a>

## FOnlineBeaconTestAuthenticatedHandshakeClientTimeout::RunTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTest.cpp, строка 2080 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOnlineBeaconTestAuthenticatedHandshakeClientTimeout,"System.Engine.Online.OnlineSubsystemUtils.OnlineBeacon.AuthenticatedHandshakeClientTimeout",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FOnlineBeaconTestAuthenticatedHandshakeClientTimeout::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 2080–2147

```
2082 Объявляет — TSharedPtr<BeaconUnitTest::FTestPrerequisites> Prerequisites = BeaconUnitTest::FTestPrerequisites::TryCreate();
2083 Вызывает UTEST_TRUE_EXPR(Prerequisites.IsValid())
2085 Записывает в Prerequisites->GetConfig().Auth.bEnabled значение true
2086 Записывает в Prerequisites->GetConfig().NetDriver.ServerListenPort значение 9999
2089 Объявляет — const BeaconUnitTest::FTestConfig BaseConfig = Prerequisites->GetConfig();
2091 Объявляет — FUniqueNetIdStringRef UserId = FUniqueNetIdString::Create(TEXT("User"), TEXT("UnitTest"));
2094 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHostObject> BeaconHostObject = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHostObject>(AOnlineBeaconUnitTestHostObject::StaticClass());
2095 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHost> BeaconHost = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHost>(AOnlineBeaconUnitTestHost::StaticClass());
2096 Операция — ON_SCOPE_EXIT{ if (BeaconHostObject) { BeaconHostObject->Destroy(); } }
2097 Операция — ON_SCOPE_EXIT{ if (BeaconHost) { BeaconHost->DestroyBeacon(); } }
2098 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconHost))
2099 Записывает в BeaconHost->ListenPort значение Prerequisites->GetConfig().NetDriver.ServerListenPort
2100 Вызывает BeaconHost->RegisterHost(BeaconHostObject)
2101 Вызывает UTEST_TRUE_EXPR(BeaconHost->InitHost())
2102 Вызывает BeaconHost->PauseBeaconRequests(false)
2104 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconHostNetStats;
2105 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconHost, &BeaconHostNetStats))
2106 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats.IsValid())
2110 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
2111 Записывает в Prerequisites->GetConfig() значение BaseConfig
2112 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
2116 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
2117 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
2118 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
2120 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
2121 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
2122 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetNetConnection() != nullptr)
2124 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
2125 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
2126 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
2130 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
2131 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
2132 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
2133 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
2134 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
2137 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::SetSocketFlags(BeaconClient, BeaconUnitTest::ESocketFlags::RecvEnabled))
2139 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::SetTimeoutsEnabled(BeaconClient, true))
2140 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilDisconnected(*Prerequisites, BeaconClient, BeaconUnitTest::ETickFlags::SleepTickTime))
2141 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
2142 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Challenge }))
2143 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
2146 Возвращает true
```

<a id="sym-559277"></a>

## FOnlineBeaconTestAuthenticatedHandshakeHostTimeout::RunTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTest.cpp, строка 2152 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOnlineBeaconTestAuthenticatedHandshakeHostTimeout,"System.Engine.Online.OnlineSubsystemUtils.OnlineBeacon.AuthenticatedHandshakeHostTimeout",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FOnlineBeaconTestAuthenticatedHandshakeHostTimeout::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 2152–2229

```
2154 Объявляет — TSharedPtr<BeaconUnitTest::FTestPrerequisites> Prerequisites = BeaconUnitTest::FTestPrerequisites::TryCreate();
2155 Вызывает UTEST_TRUE_EXPR(Prerequisites.IsValid())
2157 Записывает в Prerequisites->GetConfig().Auth.bEnabled значение true
2158 Записывает в Prerequisites->GetConfig().NetDriver.ServerListenPort значение 9999
2161 Объявляет — const BeaconUnitTest::FTestConfig BaseConfig = Prerequisites->GetConfig();
2163 Объявляет — FUniqueNetIdStringRef UserId = FUniqueNetIdString::Create(TEXT("User"), TEXT("UnitTest"));
2166 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHostObject> BeaconHostObject = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHostObject>(AOnlineBeaconUnitTestHostObject::StaticClass());
2167 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHost> BeaconHost = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHost>(AOnlineBeaconUnitTestHost::StaticClass());
2168 Операция — ON_SCOPE_EXIT{ if (BeaconHostObject) { BeaconHostObject->Destroy(); } }
2169 Операция — ON_SCOPE_EXIT{ if (BeaconHost) { BeaconHost->DestroyBeacon(); } }
2170 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconHost))
2171 Записывает в BeaconHost->ListenPort значение Prerequisites->GetConfig().NetDriver.ServerListenPort
2172 Вызывает BeaconHost->RegisterHost(BeaconHostObject)
2173 Вызывает UTEST_TRUE_EXPR(BeaconHost->InitHost())
2174 Вызывает BeaconHost->PauseBeaconRequests(false)
2176 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconHostNetStats;
2177 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconHost, &BeaconHostNetStats))
2178 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats.IsValid())
2182 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
2183 Записывает в Prerequisites->GetConfig() значение BaseConfig
2184 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
2188 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
2189 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
2190 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
2192 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
2193 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
2194 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetNetConnection() != nullptr)
2196 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
2197 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
2198 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
2202 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconHostNetStats))
2203 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
2204 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages.IsEmpty())
2205 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Hello }))
2206 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
2209 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::SetSocketFlags(BeaconClient, BeaconUnitTest::ESocketFlags::Disabled))
2211 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::SetTimeoutsEnabled(BeaconHost, true))
2212 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilTimeoutElapsed(*Prerequisites, BeaconUnitTest::ETickFlags::SleepTickTime))
2213 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::SetTimeoutsEnabled(BeaconHost, false))
2216 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::SetSocketFlags(BeaconClient, BeaconUnitTest::ESocketFlags::Default))
2222 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
2223 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
2224 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_Challenge }))
2225 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats->ReceivedControlMessages.IsEmpty())
2228 Возвращает true
```

<a id="sym-559278"></a>

## FOnlineBeaconTestGarbageCollection::RunTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTest.cpp, строка 2234 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOnlineBeaconTestGarbageCollection,"System.Engine.Online.OnlineSubsystemUtils.OnlineBeacon.GarbageCollection",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FOnlineBeaconTestGarbageCollection::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 2234–2549

```
2236 Объявляет — TSharedPtr<BeaconUnitTest::FTestPrerequisites> Prerequisites = BeaconUnitTest::FTestPrerequisites::TryCreate();
2237 Вызывает UTEST_TRUE_EXPR(Prerequisites.IsValid())
2239 Записывает в Prerequisites->GetConfig().NetDriver.ServerListenPort значение 9999
2242 Объявляет — const BeaconUnitTest::FTestConfig BaseConfig = Prerequisites->GetConfig();
2244 Объявляет — FUniqueNetIdStringRef UserId = FUniqueNetIdString::Create(TEXT("User"), TEXT("UnitTest"));
2249 Записывает в Prerequisites->GetConfig() значение BaseConfig
2250 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
2253 Объявляет — TObjectPtr<AOnlineBeaconClient> HostUserBeaconClient;
2254 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHostObject> BeaconHostObject = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHostObject>(AOnlineBeaconUnitTestHostObject::StaticClass());
2255 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHost> BeaconHost = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHost>(AOnlineBeaconUnitTestHost::StaticClass());
2256 Операция — ON_SCOPE_EXIT{ if (BeaconHostObject) { BeaconHostObject->Destroy(); } }
2257 Операция — ON_SCOPE_EXIT{ if (BeaconHost) BeaconHost->DestroyBeacon(); }
2258 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconHost))
2259 Записывает в BeaconHost->ListenPort значение Prerequisites->GetConfig().NetDriver.ServerListenPort
2260 Вызывает BeaconHost->RegisterHost(BeaconHostObject)
2261 Вызывает UTEST_TRUE_EXPR(BeaconHost->InitHost())
2262 Вызывает BeaconHost->PauseBeaconRequests(false)
2264 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconHostNetStats;
2265 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconHost, &BeaconHostNetStats))
2266 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats.IsValid())
2270 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
2271 Операция — ON_SCOPE_EXIT{ if (BeaconClient) { BeaconClient->DestroyBeacon(); } }
2272 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
2274 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
2275 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
2276 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
2277 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetNetConnection() != nullptr)
2279 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
2280 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
2281 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
2285 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilConnected(*Prerequisites, BeaconClient))
2286 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Open)
2287 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 1)
2288 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 0)
2289 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
2290 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 1)
2291 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 0)
2292 Записывает в HostUserBeaconClient значение BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId)
2293 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient != nullptr)
2294 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
2295 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
2300 Вызывает BeaconHost->DestroyBeacon()
2301 Записывает в BeaconHost значение nullptr
2302 Записывает в BeaconHostObject значение nullptr
2303 Вызывает GEngine->ForceGarbageCollection(true)
2304 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Open)
2305 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 1)
2306 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 0)
2307 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
2308 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 1)
2309 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1)
2313 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
2314 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Open)
2315 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 1)
2316 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 0)
2317 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
2318 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 1)
2319 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1)
2322 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
2323 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
2324 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 1)
2325 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 1)
2326 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
2327 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 1)
2328 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1)
2334 Записывает в Prerequisites->GetConfig() значение BaseConfig
2335 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
2338 Объявляет — TObjectPtr<AOnlineBeaconClient> HostUserBeaconClient;
2339 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHostObject> BeaconHostObject = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHostObject>(AOnlineBeaconUnitTestHostObject::StaticClass());
2340 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHost> BeaconHost = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHost>(AOnlineBeaconUnitTestHost::StaticClass());
2341 Операция — ON_SCOPE_EXIT{ if (BeaconHostObject) { BeaconHostObject->Destroy(); } }
2342 Операция — ON_SCOPE_EXIT{ if (BeaconHost) { BeaconHost->DestroyBeacon(); } }
2343 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconHost))
2344 Записывает в BeaconHost->ListenPort значение Prerequisites->GetConfig().NetDriver.ServerListenPort
2345 Вызывает BeaconHost->RegisterHost(BeaconHostObject)
2346 Вызывает UTEST_TRUE_EXPR(BeaconHost->InitHost())
2347 Вызывает BeaconHost->PauseBeaconRequests(false)
2349 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconHostNetStats;
2350 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconHost, &BeaconHostNetStats))
2351 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats.IsValid())
2355 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
2356 Операция — ON_SCOPE_EXIT{ if (BeaconClient) BeaconClient->DestroyBeacon(); }
2357 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
2359 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
2360 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
2361 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
2362 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetNetConnection() != nullptr)
2364 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
2365 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
2366 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
2370 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilConnected(*Prerequisites, BeaconClient))
2371 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Open)
2372 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 1)
2373 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 0)
2374 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
2375 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 1)
2376 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 0)
2377 Записывает в HostUserBeaconClient значение BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId)
2378 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient != nullptr)
2379 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
2380 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
2385 Вызывает BeaconClient->DestroyBeacon()
2386 Записывает в BeaconClient значение nullptr
2387 Вызывает UTEST_TRUE_EXPR(GEngine != nullptr)
2388 Вызывает GEngine->ForceGarbageCollection(true)
2391 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
2393 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
2395 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
2396 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 1)
2397 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 0)
2398 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
2399 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 1)
2400 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1)
2401 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId) == nullptr)
2406 Записывает в Prerequisites->GetConfig() значение BaseConfig
2407 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
2410 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHostObject> BeaconHostObject = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHostObject>(AOnlineBeaconUnitTestHostObject::StaticClass());
2411 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHost> BeaconHost = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHost>(AOnlineBeaconUnitTestHost::StaticClass());
2412 Операция — ON_SCOPE_EXIT{ if (BeaconHostObject) { BeaconHostObject->Destroy(); } }
2413 Операция — ON_SCOPE_EXIT{ if (BeaconHost) { BeaconHost->DestroyBeacon(); } }
2414 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconHost))
2415 Записывает в BeaconHost->ListenPort значение Prerequisites->GetConfig().NetDriver.ServerListenPort
2416 Вызывает BeaconHost->RegisterHost(BeaconHostObject)
2417 Вызывает UTEST_TRUE_EXPR(BeaconHost->InitHost())
2418 Вызывает BeaconHost->PauseBeaconRequests(false)
2420 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconHostNetStats;
2421 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconHost, &BeaconHostNetStats))
2422 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats.IsValid())
2426 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
2427 Операция — ON_SCOPE_EXIT{ if (BeaconClient) BeaconClient->DestroyBeacon(); }
2428 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
2430 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
2431 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
2432 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
2433 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetNetConnection() != nullptr)
2435 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
2436 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
2437 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
2442 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntilControlMessageReceived(*Prerequisites, *BeaconClientNetStats))
2443 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
2444 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats->ReceivedControlMessages == TArray<uint8>({ NMT_BeaconWelcome }))
2445 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 0)
2446 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 0)
2447 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
2448 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 0)
2449 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 0)
2450 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
2451 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
2454 Вызывает BeaconHost->DestroyBeacon()
2455 Записывает в BeaconHost значение nullptr
2456 Вызывает UTEST_TRUE_EXPR(GEngine != nullptr)
2457 Вызывает GEngine->ForceGarbageCollection(true)
2460 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
2462 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
2463 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
2464 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 0)
2465 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 1)
2466 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
2467 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 0)
2468 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 0)
2474 Записывает в Prerequisites->GetConfig() значение BaseConfig
2475 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
2478 Объявляет — TObjectPtr<AOnlineBeaconClient> HostUserBeaconClient;
2479 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHostObject> BeaconHostObject = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHostObject>(AOnlineBeaconUnitTestHostObject::StaticClass());
2480 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHost> BeaconHost = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHost>(AOnlineBeaconUnitTestHost::StaticClass());
2481 Операция — ON_SCOPE_EXIT{ if (BeaconHostObject) { BeaconHostObject->Destroy(); } }
2482 Операция — ON_SCOPE_EXIT{ if (BeaconHost) { BeaconHost->DestroyBeacon(); } }
2483 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconHost))
2484 Записывает в BeaconHost->ListenPort значение Prerequisites->GetConfig().NetDriver.ServerListenPort
2485 Вызывает BeaconHost->RegisterHost(BeaconHostObject)
2486 Вызывает UTEST_TRUE_EXPR(BeaconHost->InitHost())
2487 Вызывает BeaconHost->PauseBeaconRequests(false)
2489 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconHostNetStats;
2490 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconHost, &BeaconHostNetStats))
2491 Вызывает UTEST_TRUE_EXPR(BeaconHostNetStats.IsValid())
2495 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
2496 Операция — ON_SCOPE_EXIT{ if (BeaconClient) BeaconClient->DestroyBeacon(); }
2497 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
2499 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid)
2500 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
2501 Вызывает UTEST_TRUE_EXPR(BeaconClient->GetConnectionState() == EBeaconConnectionState::Pending)
2503 Объявляет — TSharedPtr<BeaconUnitTest::FNetworkStats> BeaconClientNetStats;
2504 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeaconNetDriver(*Prerequisites, BeaconClient, &BeaconClientNetStats))
2505 Вызывает UTEST_TRUE_EXPR(BeaconClientNetStats.IsValid())
2508 Записывает в Prerequisites->GetConfig().Client.OnConnected.Callback значение [&BeaconClient]() { // Garbage collect the client. BeaconClient->DestroyBeacon(); BeaconClient = nullptr; }
2514 Операция — ON_SCOPE_EXIT{ Prerequisites->GetConfig().Client.OnConnected.Callback.Reset(); }
2518 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickUntil(*Prerequisites, [&Prerequisites](){ return Prerequisites->GetStats().Client.OnConnected.InvokeCount == 1; }))
2519 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 1)
2520 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 0)
2521 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
2522 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 1)
2523 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 0)
2524 Записывает в HostUserBeaconClient значение BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId)
2525 Вызывает UTEST_TRUE_EXPR(HostUserBeaconClient != nullptr)
2526 Вызывает BeaconClientNetStats->ReceivedControlMessages.Empty()
2527 Вызывает BeaconHostNetStats->ReceivedControlMessages.Empty()
2532 Вызывает UTEST_TRUE_EXPR(GEngine != nullptr)
2533 Вызывает GEngine->ForceGarbageCollection(true)
2536 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
2539 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::TickOnce(*Prerequisites))
2540 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 1)
2541 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 0)
2542 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
2543 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 1)
2544 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 1)
2545 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::GetBeaconClientForUser(BeaconHostObject, UserId) == nullptr)
2548 Возвращает true
```

<a id="sym-559279"></a>

## FOnlineBeaconTestGarbageCollection::RunTest::__anon38b7f6dc0902

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTest.cpp, строка 2509 · function

```
FOnlineBeaconTestGarbageCollection::RunTest::__anon38b7f6dc0902()
```

Лямбда AST · строки 2509–2513

```
2508 Захват лямбды — [&BeaconClient]
2511 Вызывает BeaconClient->DestroyBeacon()
2512 Записывает в BeaconClient значение nullptr
```

<a id="sym-559280"></a>

## FOnlineBeaconTestGarbageCollection::RunTest::__anon38b7f6dc0a02

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTest.cpp, строка 2518 · function

```
FOnlineBeaconTestGarbageCollection::RunTest::__anon38b7f6dc0a02()
```

Лямбда AST · строки 2518–2518

```
2518 Захват лямбды — [&Prerequisites]
2518 Возвращает Prerequisites->GetStats().Client.OnConnected.InvokeCount == 1
```

<a id="sym-559281"></a>

## FOnlineBeaconTestInvalidSocket::RunTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTest.cpp, строка 2554 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOnlineBeaconTestInvalidSocket,"System.Engine.Online.OnlineSubsystemUtils.OnlineBeacon.InvalidSocket",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FOnlineBeaconTestInvalidSocket::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 2554–2608

```
2556 Объявляет — TSharedPtr<BeaconUnitTest::FTestPrerequisites> Prerequisites = BeaconUnitTest::FTestPrerequisites::TryCreate();
2557 Вызывает UTEST_TRUE_EXPR(Prerequisites.IsValid())
2559 Записывает в Prerequisites->GetConfig().NetDriver.ServerListenPort значение 9999
2562 Записывает в Prerequisites->GetConfig().NetDriver.bFailInit значение true
2565 Объявляет — const BeaconUnitTest::FTestConfig BaseConfig = Prerequisites->GetConfig();
2567 Объявляет — FUniqueNetIdStringRef UserId = FUniqueNetIdString::Create(TEXT("User"), TEXT("UnitTest"));
2571 Записывает в Prerequisites->GetConfig() значение BaseConfig
2572 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
2575 Объявляет — TObjectPtr<AOnlineBeaconClient> HostUserBeaconClient;
2576 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHostObject> BeaconHostObject = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHostObject>(AOnlineBeaconUnitTestHostObject::StaticClass());
2577 Объявляет — TObjectPtr<AOnlineBeaconUnitTestHost> BeaconHost = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestHost>(AOnlineBeaconUnitTestHost::StaticClass());
2578 Операция — ON_SCOPE_EXIT{ if (BeaconHostObject) { BeaconHostObject->Destroy(); } }
2579 Операция — ON_SCOPE_EXIT{ if (BeaconHost) BeaconHost->DestroyBeacon(); }
2580 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconHost))
2581 Записывает в BeaconHost->ListenPort значение Prerequisites->GetConfig().NetDriver.ServerListenPort
2582 Вызывает BeaconHost->RegisterHost(BeaconHostObject)
2583 Вызывает UTEST_FALSE_EXPR(BeaconHost->InitHost())
2584 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 0)
2585 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 0)
2586 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 1)
2587 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 0)
2588 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 0)
2593 Записывает в Prerequisites->GetConfig() значение BaseConfig
2594 Записывает в Prerequisites->GetStats() значение BeaconUnitTest::FTestStats()
2596 Объявляет — TObjectPtr<AOnlineBeaconUnitTestClient> BeaconClient = Prerequisites->GetWorld()->SpawnActor<AOnlineBeaconUnitTestClient>(AOnlineBeaconUnitTestClient::StaticClass());
2597 Операция — ON_SCOPE_EXIT{ if (BeaconClient) BeaconClient->DestroyBeacon(); }
2598 Вызывает UTEST_TRUE_EXPR(BeaconUnitTest::ConfigureBeacon(*Prerequisites, BeaconClient))
2599 Вызывает UTEST_FALSE_EXPR(BeaconUnitTest::InitClientForUser(*Prerequisites, BeaconClient, UserId))
2600 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnConnected.InvokeCount == 0)
2601 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Client.OnFailure.InvokeCount == 1)
2602 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().Host.OnFailure.InvokeCount == 0)
2603 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.OnClientConnected.InvokeCount == 0)
2604 Вызывает UTEST_TRUE_EXPR(Prerequisites->GetStats().HostObject.NotifyClientDisconnected.InvokeCount == 0)
2607 Возвращает true
```

<a id="sym-559282"></a>

## AOnlineBeaconUnitTestClient::AOnlineBeaconUnitTestClient

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestClient.cpp, строка 8 · function

```
AOnlineBeaconUnitTestClient::AOnlineBeaconUnitTestClient(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
8 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-559283"></a>

## AOnlineBeaconUnitTestClient::OnConnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestClient.cpp, строка 15 · function

```
void AOnlineBeaconUnitTestClient::OnConnected()
```

AST · строки 15–32

```
17 Если (BeaconUnitTest::FTestStats* TestStats = BeaconUnitTest::FTestPrerequisites::GetActiveTestStats())
19   Операция — ++TestStats->Client.OnConnected.InvokeCount
22 Вызывает Super::OnConnected()
25 Если (const BeaconUnitTest::FTestConfig* TestConfig = BeaconUnitTest::FTestPrerequisites::GetActiveTestConfig())
27   Если (TestConfig->Client.OnConnected.Callback)
29     Вызывает TestConfig->Client.OnConnected.Callback()
```

<a id="sym-559284"></a>

## AOnlineBeaconUnitTestClient::OnFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestClient.cpp, строка 34 · function

```
void AOnlineBeaconUnitTestClient::OnFailure()
```

AST · строки 34–42

```
36 Если (BeaconUnitTest::FTestStats* TestStats = BeaconUnitTest::FTestPrerequisites::GetActiveTestStats())
38   Операция — ++TestStats->Client.OnFailure.InvokeCount
41 Вызывает Super::OnFailure()
```

<a id="sym-559285"></a>

## AOnlineBeaconUnitTestClient::IsEditorOnly

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestClient.h, строка 14 · function

```
bool AOnlineBeaconUnitTestClient::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–17

```
16 Возвращает true
```

<a id="sym-559286"></a>

## AOnlineBeaconUnitTestClient::OnConnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestClient.h, строка 22 · prototype

```
void AOnlineBeaconUnitTestClient::OnConnected()
```

[Разбор связанной реализации](symbols-0560.md#sym-559283)

Комментарий исходника

```
~ Begin AOnlineBeaconClient Interface
```

<a id="sym-559287"></a>

## AOnlineBeaconUnitTestClient::OnFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestClient.h, строка 26 · prototype

```
void AOnlineBeaconUnitTestClient::OnFailure()
```

[Разбор связанной реализации](symbols-0560.md#sym-559284)

Комментарий исходника

```
~ Begin OnlineBeacon Interface
```

<a id="sym-559288"></a>

## AOnlineBeaconUnitTestHost::AOnlineBeaconUnitTestHost

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestHost.cpp, строка 10 · function

```
AOnlineBeaconUnitTestHost::AOnlineBeaconUnitTestHost(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
10 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-559289"></a>

## AOnlineBeaconUnitTestHost::StartVerifyAuthentication

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestHost.cpp, строка 17 · function

```
bool AOnlineBeaconUnitTestHost::StartVerifyAuthentication(const FUniqueNetId & PlayerId,const FString & LoginOptions,const FString & AuthenticationToken,const FOnAuthenticationVerificationCompleteDelegate & OnComplete)
```

AST · строки 17–43

```
19 Объявляет — const BeaconUnitTest::FTestConfig* TestConfig = BeaconUnitTest::FTestPrerequisites::GetActiveTestConfig();
20 Если (TestConfig == nullptr)
22   Возвращает false
25 Если (!TestConfig->Auth.bEnabled)
27   Возвращает Super::StartVerifyAuthentication(PlayerId, LoginOptions, AuthenticationToken, OnComplete)
30 Если (TestConfig->Auth.bDelayDelegate)
32   Возвращает BeaconUnitTest::SetTimerForNextFrame(GetWorld(), GFrameCounter, [this, OnComplete]() { const BeaconUnitTest::FTestConfig* TestConfig = BeaconUnitTest::FTestPrerequisites::GetActiveTestConfig(); OnComplete.ExecuteIfBound(TestConfig ? TestConfig->Auth.Result : FOnlineError()); })
38 Иначе
40   Вызывает OnComplete.ExecuteIfBound(TestConfig->Auth.Result)
41   Возвращает true
```

<a id="sym-559290"></a>

## AOnlineBeaconUnitTestHost::StartVerifyAuthentication::__anond11d461a0102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestHost.cpp, строка 33 · function

```
AOnlineBeaconUnitTestHost::StartVerifyAuthentication::__anond11d461a0102()
```

Лямбда AST · строки 33–36

```
32 Захват лямбды — [this, OnComplete]
34 Объявляет — const BeaconUnitTest::FTestConfig* TestConfig = BeaconUnitTest::FTestPrerequisites::GetActiveTestConfig();
35 Вызывает OnComplete.ExecuteIfBound(TestConfig ? TestConfig->Auth.Result : FOnlineError())
```

<a id="sym-559291"></a>

## AOnlineBeaconUnitTestHost::VerifyJoinForBeaconType

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestHost.cpp, строка 45 · function

```
bool AOnlineBeaconUnitTestHost::VerifyJoinForBeaconType(const FUniqueNetId & PlayerId,const FString & BeaconType)
```

AST · строки 45–59

```
47 Объявляет — const BeaconUnitTest::FTestConfig* TestConfig = BeaconUnitTest::FTestPrerequisites::GetActiveTestConfig();
48 Если (TestConfig == nullptr)
50   Возвращает false
53 Если (!TestConfig->Auth.Verify.bEnabled)
55   Возвращает Super::VerifyJoinForBeaconType(PlayerId, BeaconType)
58 Возвращает TestConfig->Auth.Verify.bResult
```

<a id="sym-559292"></a>

## AOnlineBeaconUnitTestHost::OnFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestHost.cpp, строка 61 · function

```
void AOnlineBeaconUnitTestHost::OnFailure()
```

AST с фрагментами · строки 61–71

```
63 Если (BeaconUnitTest::FTestStats* TestStats = BeaconUnitTest::FTestPrerequisites::GetActiveTestStats())
65   Операция — ++TestStats->Host.OnFailure.InvokeCount
68 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Super::OnFailure();
70 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-559293"></a>

## AOnlineBeaconUnitTestHost::IsEditorOnly

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestHost.h, строка 14 · function

```
bool AOnlineBeaconUnitTestHost::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–17

```
16 Возвращает true
```

<a id="sym-559294"></a>

## AOnlineBeaconUnitTestHost::StartVerifyAuthentication

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestHost.h, строка 24 · prototype

```
bool AOnlineBeaconUnitTestHost::StartVerifyAuthentication(const FUniqueNetId & PlayerId,const FString & LoginOptions,const FString & AuthenticationToken,const FOnAuthenticationVerificationCompleteDelegate & OnComplete)
```

[Разбор связанной реализации](symbols-0560.md#sym-559289)

Комментарий исходника

```
~ Begin AOnlineBeaconHost Interface
```

<a id="sym-559295"></a>

## AOnlineBeaconUnitTestHost::VerifyJoinForBeaconType

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestHost.h, строка 25 · prototype

```
bool AOnlineBeaconUnitTestHost::VerifyJoinForBeaconType(const FUniqueNetId & PlayerId,const FString & BeaconType)
```

[Разбор связанной реализации](symbols-0560.md#sym-559291)

<a id="sym-559296"></a>

## AOnlineBeaconUnitTestHost::OnFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestHost.h, строка 29 · prototype

```
void AOnlineBeaconUnitTestHost::OnFailure()
```

[Разбор связанной реализации](symbols-0560.md#sym-559292)

Комментарий исходника

```
~ Begin OnlineBeacon Interface
```

<a id="sym-559297"></a>

## AOnlineBeaconUnitTestHostObject::AOnlineBeaconUnitTestHostObject

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestHostObject.cpp, строка 11 · function

```
AOnlineBeaconUnitTestHostObject::AOnlineBeaconUnitTestHostObject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–16

```
11 Инициализирует — : Super(ObjectInitializer)
14 Записывает в ClientBeaconActorClass значение AOnlineBeaconUnitTestClient::StaticClass()
15 Записывает в BeaconTypeName значение ClientBeaconActorClass->GetName()
```

<a id="sym-559298"></a>

## AOnlineBeaconUnitTestHostObject::OnClientConnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestHostObject.cpp, строка 20 · function

```
void AOnlineBeaconUnitTestHostObject::OnClientConnected(AOnlineBeaconClient * NewClientActor,UNetConnection * ClientConnection)
```

AST · строки 20–28

```
22 Если (BeaconUnitTest::FTestStats* TestStats = BeaconUnitTest::FTestPrerequisites::GetActiveTestStats())
24   Операция — ++TestStats->HostObject.OnClientConnected.InvokeCount
27 Вызывает Super::OnClientConnected(NewClientActor, ClientConnection)
```

<a id="sym-559299"></a>

## AOnlineBeaconUnitTestHostObject::NotifyClientDisconnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestHostObject.cpp, строка 30 · function

```
void AOnlineBeaconUnitTestHostObject::NotifyClientDisconnected(AOnlineBeaconClient * LeavingClientActor)
```

AST · строки 30–38

```
32 Если (BeaconUnitTest::FTestStats* TestStats = BeaconUnitTest::FTestPrerequisites::GetActiveTestStats())
34   Операция — ++TestStats->HostObject.NotifyClientDisconnected.InvokeCount
37 Вызывает Super::NotifyClientDisconnected(LeavingClientActor)
```

<a id="sym-559300"></a>

## AOnlineBeaconUnitTestHostObject::IsEditorOnly

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestHostObject.h, строка 14 · function

```
bool AOnlineBeaconUnitTestHostObject::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–17

```
16 Возвращает true
```

<a id="sym-559301"></a>

## AOnlineBeaconUnitTestHostObject::OnClientConnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestHostObject.h, строка 23 · prototype

```
void AOnlineBeaconUnitTestHostObject::OnClientConnected(AOnlineBeaconClient * NewClientActor,UNetConnection * ClientConnection)
```

[Разбор связанной реализации](symbols-0560.md#sym-559298)

Комментарий исходника

```
~ Begin AOnlineBeaconHostObject Interface
```

<a id="sym-559302"></a>

## AOnlineBeaconUnitTestHostObject::NotifyClientDisconnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestHostObject.h, строка 24 · prototype

```
void AOnlineBeaconUnitTestHostObject::NotifyClientDisconnected(AOnlineBeaconClient * LeavingClientActor)
```

[Разбор связанной реализации](symbols-0560.md#sym-559299)

<a id="sym-559303"></a>

## UOnlineBeaconUnitTestNetConnection::UOnlineBeaconUnitTestNetConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestNetConnection.cpp, строка 9 · function

```
UOnlineBeaconUnitTestNetConnection::UOnlineBeaconUnitTestNetConnection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-559304"></a>

## UOnlineBeaconUnitTestNetConnection::InitBase

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestNetConnection.cpp, строка 16 · function

```
void UOnlineBeaconUnitTestNetConnection::InitBase(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,EConnectionState InState,int32 InMaxPacket,int32 InPacketOverhead)
```

AST · строки 16–21

```
18 Вызывает DisableAddressResolution()
20 Вызывает Super::InitBase(InDriver, InSocket, InURL, InState, InMaxPacket, InPacketOverhead)
```

<a id="sym-559305"></a>

## UOnlineBeaconUnitTestNetConnection::GetTimeoutValue

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestNetConnection.cpp, строка 23 · function

```
float UOnlineBeaconUnitTestNetConnection::GetTimeoutValue()
```

AST · строки 23–33

```
25 Вызывает check(Driver)
26 Если (Driver->bNoTimeouts)
28   Возвращает UE_MAX_FLT
31 Объявляет — const bool bUseShortTimeout = (GetConnectionState() != USOCK_Pending) && (bPendingDestroy || (OwningActor && OwningActor->UseShortConnectTimeout()));
32 Возвращает bUseShortTimeout ? Driver->ConnectionTimeout : Driver->InitialConnectTimeout
```

<a id="sym-559306"></a>

## UOnlineBeaconUnitTestNetConnection::IsEditorOnly

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestNetConnection.h, строка 14 · function

```
bool UOnlineBeaconUnitTestNetConnection::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–17

```
16 Возвращает true
```

<a id="sym-559307"></a>

## UOnlineBeaconUnitTestNetConnection::InitBase

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestNetConnection.h, строка 23 · prototype

```
void UOnlineBeaconUnitTestNetConnection::InitBase(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,EConnectionState InState,int32 InMaxPacket,int32 InPacketOverhead)
```

[Разбор связанной реализации](symbols-0560.md#sym-559304)

Комментарий исходника

```
~ Begin NetConnection Interface
```

<a id="sym-559308"></a>

## UOnlineBeaconUnitTestNetConnection::GetTimeoutValue

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestNetConnection.h, строка 24 · prototype

```
float UOnlineBeaconUnitTestNetConnection::GetTimeoutValue()
```

[Разбор связанной реализации](symbols-0560.md#sym-559305)

<a id="sym-559309"></a>

## UOnlineBeaconUnitTestNetDriver::UOnlineBeaconUnitTestNetDriver

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestNetDriver.cpp, строка 11 · function

```
UOnlineBeaconUnitTestNetDriver::UOnlineBeaconUnitTestNetDriver(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-559310"></a>

## UOnlineBeaconUnitTestNetDriver::PostInitProperties

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestNetDriver.cpp, строка 18 · function

```
void UOnlineBeaconUnitTestNetDriver::PostInitProperties()
```

AST · строки 18–22

```
20 Вызывает Super::PostInitProperties()
21 Записывает в NetConnectionClassName значение UOnlineBeaconUnitTestNetConnection::StaticClass()->GetPathName()
```

<a id="sym-559311"></a>

## UOnlineBeaconUnitTestNetDriver::InitBase

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestNetDriver.cpp, строка 24 · function

```
bool UOnlineBeaconUnitTestNetDriver::InitBase(bool bInitAsClient,FNetworkNotify * InNotify,const FURL & URL,bool bReuseAddressAndPort,FString & Error)
```

AST · строки 24–36

```
26 Если (Super::InitBase(bInitAsClient, InNotify, URL, bReuseAddressAndPort, Error))
28   Объявляет — const BeaconUnitTest::FTestConfig* TestConfig = BeaconUnitTest::FTestPrerequisites::GetActiveTestConfig();
29   Если (TestConfig == nullptr || TestConfig->NetDriver.bFailInit)
31     Возвращает false
35 Возвращает true
```

<a id="sym-559312"></a>

## UOnlineBeaconUnitTestNetDriver::TickDispatch

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestNetDriver.cpp, строка 38 · function

```
void UOnlineBeaconUnitTestNetDriver::TickDispatch(float DeltaTime)
```

Передаёт управление Super::TickDispatch с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает Super::TickDispatch(DeltaTime)
```

<a id="sym-559313"></a>

## UOnlineBeaconUnitTestNetDriver::GetSocketSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestNetDriver.cpp, строка 43 · function

```
ISocketSubsystem * UOnlineBeaconUnitTestNetDriver::GetSocketSubsystem()
```

Возвращает результат ISocketSubsystem::Get с аргументами BeaconUnitTest::SocketSubsystemName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает ISocketSubsystem::Get(BeaconUnitTest::SocketSubsystemName)
```

<a id="sym-559314"></a>

## UOnlineBeaconUnitTestNetDriver::IsEncryptionRequired

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestNetDriver.cpp, строка 48 · function

```
bool UOnlineBeaconUnitTestNetDriver::IsEncryptionRequired() const
```

AST · строки 48–52

```
50 Объявляет — const BeaconUnitTest::FTestConfig* TestConfig = BeaconUnitTest::FTestPrerequisites::GetActiveTestConfig();
51 Возвращает TestConfig ? TestConfig->Encryption.bEnabled : false
```

<a id="sym-559315"></a>

## UOnlineBeaconUnitTestNetDriver::IsEditorOnly

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestNetDriver.h, строка 14 · function

```
bool UOnlineBeaconUnitTestNetDriver::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–17

```
16 Возвращает true
```

<a id="sym-559316"></a>

## UOnlineBeaconUnitTestNetDriver::PostInitProperties

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestNetDriver.h, строка 23 · prototype

```
void UOnlineBeaconUnitTestNetDriver::PostInitProperties()
```

[Разбор связанной реализации](symbols-0560.md#sym-559310)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-559317"></a>

## UOnlineBeaconUnitTestNetDriver::InitBase

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestNetDriver.h, строка 27 · prototype

```
bool UOnlineBeaconUnitTestNetDriver::InitBase(bool bInitAsClient,FNetworkNotify * InNotify,const FURL & URL,bool bReuseAddressAndPort,FString & Error)
```

[Разбор связанной реализации](symbols-0560.md#sym-559311)

Комментарий исходника

```
~ Begin UNetDriver Interface.
```

<a id="sym-559318"></a>

## UOnlineBeaconUnitTestNetDriver::TickDispatch

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestNetDriver.h, строка 28 · prototype

```
void UOnlineBeaconUnitTestNetDriver::TickDispatch(float DeltaTime)
```

[Разбор связанной реализации](symbols-0560.md#sym-559312)

<a id="sym-559319"></a>

## UOnlineBeaconUnitTestNetDriver::GetSocketSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestNetDriver.h, строка 29 · prototype

```
ISocketSubsystem * UOnlineBeaconUnitTestNetDriver::GetSocketSubsystem()
```

[Разбор связанной реализации](symbols-0560.md#sym-559313)

<a id="sym-559320"></a>

## UOnlineBeaconUnitTestNetDriver::IsEncryptionRequired

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestNetDriver.h, строка 30 · prototype

```
bool UOnlineBeaconUnitTestNetDriver::IsEncryptionRequired() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559314)

<a id="sym-559321"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogUnitTestSocketSubsystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-559322"></a>

## FInternetAddrBeaconUnitTest::SetIp

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 16 · function

```
void FInternetAddrBeaconUnitTest::SetIp(uint32 InAddr)
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-559323"></a>

## FInternetAddrBeaconUnitTest::SetIp

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 21 · function

```
void FInternetAddrBeaconUnitTest::SetIp(const TCHAR * InAddr,bool & bIsValid)
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-559324"></a>

## FInternetAddrBeaconUnitTest::GetIp

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 25 · function

```
void FInternetAddrBeaconUnitTest::GetIp(uint32 & OutAddr) const
```

Выполняет присваивание OutAddr из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в OutAddr значение 0
```

<a id="sym-559325"></a>

## FInternetAddrBeaconUnitTest::SetPort

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 30 · function

```
void FInternetAddrBeaconUnitTest::SetPort(int32 InPort)
```

Выполняет присваивание Port из InPort. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в Port значение InPort
```

<a id="sym-559326"></a>

## FInternetAddrBeaconUnitTest::GetPort

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 36 · function

```
int32 FInternetAddrBeaconUnitTest::GetPort() const
```

AST · строки 36–39

```
38 Возвращает Port
```

<a id="sym-559327"></a>

## FInternetAddrBeaconUnitTest::SetRawIp

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 41 · function

```
void FInternetAddrBeaconUnitTest::SetRawIp(const TArray<uint8> & RawAddr)
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-559328"></a>

## FInternetAddrBeaconUnitTest::GetRawIp

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 45 · function

```
TArray<uint8> FInternetAddrBeaconUnitTest::GetRawIp() const
```

AST · строки 45–48

```
47 Возвращает TArray<uint8>()
```

<a id="sym-559329"></a>

## FInternetAddrBeaconUnitTest::SetAnyAddress

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 50 · function

```
void FInternetAddrBeaconUnitTest::SetAnyAddress()
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-559330"></a>

## FInternetAddrBeaconUnitTest::SetBroadcastAddress

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 54 · function

```
void FInternetAddrBeaconUnitTest::SetBroadcastAddress()
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-559331"></a>

## FInternetAddrBeaconUnitTest::SetLoopbackAddress

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 58 · function

```
void FInternetAddrBeaconUnitTest::SetLoopbackAddress()
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-559332"></a>

## FInternetAddrBeaconUnitTest::ToString

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 62 · function

```
FString FInternetAddrBeaconUnitTest::ToString(bool bAppendPort) const
```

AST · строки 62–65

```
64 Возвращает FString::Printf(TEXT("OnlineBeaconUnitTestINetAddr:%d"), GetPort())
```

<a id="sym-559333"></a>

## FInternetAddrBeaconUnitTest::operator ==

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 67 · function

```
bool FInternetAddrBeaconUnitTest::operator ==(const FInternetAddr & Other) const
```

AST · строки 67–70

```
69 Возвращает Other.GetPort() == GetPort()
```

<a id="sym-559334"></a>

## FInternetAddrBeaconUnitTest::GetTypeHash

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 72 · function

```
uint32 FInternetAddrBeaconUnitTest::GetTypeHash() const
```

AST · строки 72–75

```
74 Возвращает ::GetTypeHash(Port)
```

<a id="sym-559335"></a>

## FInternetAddrBeaconUnitTest::IsValid

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 77 · function

```
bool FInternetAddrBeaconUnitTest::IsValid() const
```

Результат определяет оператор != для левого операнда Port и правого операнда InvalidPort.

AST · строки 77–80

```
79 Возвращает Port != InvalidPort
```

<a id="sym-559336"></a>

## FInternetAddrBeaconUnitTest::Clone

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 82 · function

```
TSharedRef<FInternetAddr> FInternetAddrBeaconUnitTest::Clone() const
```

AST · строки 82–87

```
84 Объявляет — TSharedRef<FInternetAddr> OutClone = MakeShared<FInternetAddrBeaconUnitTest>();
85 Вызывает OutClone->SetPort(GetPort())
86 Возвращает OutClone
```

<a id="sym-559337"></a>

## FSocketBeaconUnitTest::FSocketBeaconUnitTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 89 · function

```
FSocketBeaconUnitTest::FSocketBeaconUnitTest(ESocketType InSocketType,const FString & InSocketDescription,const FName & InSocketProtocol,const TSharedRef<FOnlineBeaconUnitTestSocketSubsystem> & InSubsystem)
```

AST · строки 89–93

```
90 Инициализирует — : FSocket(InSocketType, InSocketDescription, InSocketProtocol) , WeakSocketSubsystem(InSubsystem)
92 Пустое тело функции.
```

<a id="sym-559338"></a>

## FSocketBeaconUnitTest::~FSocketBeaconUnitTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 95 · function

```
FSocketBeaconUnitTest::~FSocketBeaconUnitTest()
```

AST · строки 95–97

```
96 Пустое тело функции.
```

<a id="sym-559339"></a>

## FSocketBeaconUnitTest::Shutdown

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 99 · function

```
bool FSocketBeaconUnitTest::Shutdown(ESocketShutdownMode Mode)
```

AST · строки 99–106

```
101 Если (TSharedPtr<FOnlineBeaconUnitTestSocketSubsystem> SocketSubsystem = WeakSocketSubsystem.Pin())
103   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
105 Возвращает false
```

<a id="sym-559340"></a>

## FSocketBeaconUnitTest::Close

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 108 · function

```
bool FSocketBeaconUnitTest::Close()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 108–111

```
110 Возвращает true
```

<a id="sym-559341"></a>

## FSocketBeaconUnitTest::Bind

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 113 · function

```
bool FSocketBeaconUnitTest::Bind(const FInternetAddr & Addr)
```

AST · строки 113–124

```
115 Объявляет — TSharedPtr<FOnlineBeaconUnitTestSocketSubsystem> SocketSubsystem = WeakSocketSubsystem.Pin();
116 Если (!SocketSubsystem.IsValid())
118   Возвращает false
121 Объявляет — const FInternetAddrBeaconUnitTest& UnitTestAddr = static_cast<const FInternetAddrBeaconUnitTest&>(Addr);
122 Записывает в LocalAddress значение SocketSubsystem->BindSocket(this, UnitTestAddr)
123 Возвращает LocalAddress.IsValid()
```

<a id="sym-559342"></a>

## FSocketBeaconUnitTest::Connect

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 126 · function

```
bool FSocketBeaconUnitTest::Connect(const FInternetAddr & Addr)
```

AST · строки 126–133

```
128 Если (TSharedPtr<FOnlineBeaconUnitTestSocketSubsystem> SocketSubsystem = WeakSocketSubsystem.Pin())
130   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
132 Возвращает false
```

<a id="sym-559343"></a>

## FSocketBeaconUnitTest::Listen

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 135 · function

```
bool FSocketBeaconUnitTest::Listen(int32 MaxBacklog)
```

AST · строки 135–142

```
137 Если (TSharedPtr<FOnlineBeaconUnitTestSocketSubsystem> SocketSubsystem = WeakSocketSubsystem.Pin())
139   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
141 Возвращает false
```

<a id="sym-559344"></a>

## FSocketBeaconUnitTest::WaitForPendingConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 144 · function

```
bool FSocketBeaconUnitTest::WaitForPendingConnection(bool & bHasPendingConnection,const FTimespan & WaitTime)
```

AST · строки 144–151

```
146 Если (TSharedPtr<FOnlineBeaconUnitTestSocketSubsystem> SocketSubsystem = WeakSocketSubsystem.Pin())
148   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
150 Возвращает false
```

<a id="sym-559345"></a>

## FSocketBeaconUnitTest::HasPendingData

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 153 · function

```
bool FSocketBeaconUnitTest::HasPendingData(uint32 & PendingDataSize)
```

AST · строки 153–162

```
155 Если (FUnitTestNetworkPacket* Packet = ReceiveBuffer.Peek())
157   Записывает в PendingDataSize значение Packet->Data.Num()
158   Возвращает true
161 Возвращает false
```

<a id="sym-559346"></a>

## FSocketBeaconUnitTest::Accept

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 164 · function

```
class:FSocket * FSocketBeaconUnitTest::Accept(const FString & InSocketDescription)
```

AST · строки 164–171

```
166 Если (TSharedPtr<FOnlineBeaconUnitTestSocketSubsystem> SocketSubsystem = WeakSocketSubsystem.Pin())
168   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
170 Возвращает nullptr
```

<a id="sym-559347"></a>

## FSocketBeaconUnitTest::Accept

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 173 · function

```
class:FSocket * FSocketBeaconUnitTest::Accept(FInternetAddr & OutAddr,const FString & InSocketDescription)
```

AST · строки 173–180

```
175 Если (TSharedPtr<FOnlineBeaconUnitTestSocketSubsystem> SocketSubsystem = WeakSocketSubsystem.Pin())
177   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
179 Возвращает nullptr
```

<a id="sym-559348"></a>

## FSocketBeaconUnitTest::SendTo

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 182 · function

```
bool FSocketBeaconUnitTest::SendTo(const uint8 * Data,int32 Count,int32 & OutBytesSent,const FInternetAddr & Destination)
```

AST · строки 182–225

```
184 Записывает в OutBytesSent значение 0
186 Объявляет — TSharedPtr<FOnlineBeaconUnitTestSocketSubsystem> SocketSubsystem = WeakSocketSubsystem.Pin();
187 Если (!SocketSubsystem.IsValid())
189   Возвращает false
192 Если (Count > FUnitTestNetworkPacket::MaxPacketSize)
194   Вызывает UE_LOGF(LogUnitTestSocketSubsystem, Warning, "[%s] Unable to send data, data over maximum size. Amount=[%d/%d] DestinationAddress = (%ls)", __FUNCTION__, Count, FUnitTestNetworkPacket::MaxPacketSize, *Destination.ToString(true))
195   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EMSGSIZE)
196   Возвращает false
199 Если (Count < 0)
201   Вызывает UE_LOGF(LogUnitTestSocketSubsystem, Warning, "[%s] Unable to send data, data invalid. Amount=[%d/%d] DestinationAddress = (%ls)", __FUNCTION__, Count, FUnitTestNetworkPacket::MaxPacketSize, *Destination.ToString(true))
202   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EINVAL)
203   Возвращает false
206 Если (!Destination.IsValid())
208   Вызывает UE_LOGF(LogUnitTestSocketSubsystem, Warning, "[%s] Unable to send data, invalid destination address. DestinationAddress = (%ls)", __FUNCTION__, *Destination.ToString(true))
209   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EADDRNOTAVAIL)
210   Возвращает false
213 Объявляет — const FInternetAddrBeaconUnitTest& DestAddress = static_cast<const FInternetAddrBeaconUnitTest&>(Destination);
214 Объявляет — FUnitTestNetworkPacket SendPacket;
215 Записывает в SendPacket.FromAddr значение LocalAddress
216 Записывает в SendPacket.ToAddr значение DestAddress
217 Вызывает SendPacket.Data.SetNum(Count)
218 Вызывает FMemory::Memcpy(SendPacket.Data.GetData(), Data, Count)
219 Записывает в OutBytesSent значение Count
221 Вызывает UE_LOGF(LogUnitTestSocketSubsystem, VeryVerbose, "[%s] Outbound message queued. Socket: %p, FromPort: %d, ToPort: %d", __FUNCTION__, this, LocalAddress.GetPort(), Destination.GetPort())
223 Вызывает SendBuffer.Enqueue(MoveTemp(SendPacket))
224 Возвращает true
```

<a id="sym-559349"></a>

## FSocketBeaconUnitTest::Send

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 227 · function

```
bool FSocketBeaconUnitTest::Send(const uint8 * Data,int32 Count,int32 & BytesSent)
```

AST · строки 227–235

```
229 Записывает в BytesSent значение 0
230 Если (TSharedPtr<FOnlineBeaconUnitTestSocketSubsystem> SocketSubsystem = WeakSocketSubsystem.Pin())
232   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
234 Возвращает false
```

<a id="sym-559350"></a>

## FSocketBeaconUnitTest::RecvFrom

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 237 · function

```
bool FSocketBeaconUnitTest::RecvFrom(uint8 * Data,int32 BufferSize,int32 & BytesRead,FInternetAddr & Source,ESocketReceiveFlags::Type Flags)
```

AST · строки 237–286

```
239 Записывает в BytesRead значение 0
241 Объявляет — TSharedPtr<FOnlineBeaconUnitTestSocketSubsystem> SocketSubsystem = WeakSocketSubsystem.Pin();
242 Если (!SocketSubsystem.IsValid())
244   Возвращает false
247 Если (BufferSize < 0)
249   Вызывает UE_LOGF(LogUnitTestSocketSubsystem, Error, "[%s] Unable to receive data, receiving buffer was invalid. BufferSize = (%d)", __FUNCTION__, BufferSize)
251   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EINVAL)
252   Возвращает false
255 Если (Flags != ESocketReceiveFlags::None)
258   Вызывает UE_LOGF(LogUnitTestSocketSubsystem, Error, "[%s] Socket receive flags (%d) are not supported", __FUNCTION__, int32(Flags))
260   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
261   Возвращает false
264 Объявляет — const FUnitTestNetworkPacket* ReceivePacket = ReceiveBuffer.Peek();
265 Если (ReceivePacket == nullptr)
267   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EWOULDBLOCK)
268   Возвращает false
271 Если (!EnumHasAnyFlags(UnitTestFlags, BeaconUnitTest::ESocketFlags::RecvEnabled))
273   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EWOULDBLOCK)
274   Возвращает false
277 Вызывает UE_LOGF(LogUnitTestSocketSubsystem, VeryVerbose, "[%s] Inbound message received. Socket: %p, FromPort: %d, ToPort: %d", __FUNCTION__, this, ReceivePacket->FromAddr.GetPort(), LocalAddress.GetPort())
279 Объявляет — FInternetAddrBeaconUnitTest& SourceAddress = static_cast<FInternetAddrBeaconUnitTest&>(Source);
280 Записывает в SourceAddress значение ReceivePacket->FromAddr
281 Записывает в BytesRead значение FMath::Min(BufferSize, ReceivePacket->Data.Num())
282 Вызывает FMemory::Memcpy(Data, ReceivePacket->Data.GetData(), BytesRead)
283 Вызывает ReceiveBuffer.Pop()
285 Возвращает true
```

<a id="sym-559351"></a>

## FSocketBeaconUnitTest::Recv

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 288 · function

```
bool FSocketBeaconUnitTest::Recv(uint8 * Data,int32 BufferSize,int32 & BytesRead,ESocketReceiveFlags::Type Flags)
```

AST · строки 288–296

```
290 Записывает в BytesRead значение 0
291 Если (TSharedPtr<FOnlineBeaconUnitTestSocketSubsystem> SocketSubsystem = WeakSocketSubsystem.Pin())
293   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
295 Возвращает false
```

<a id="sym-559352"></a>

## FSocketBeaconUnitTest::Wait

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 298 · function

```
bool FSocketBeaconUnitTest::Wait(ESocketWaitConditions::Type Condition,FTimespan WaitTime)
```

AST · строки 298–305

```
300 Если (TSharedPtr<FOnlineBeaconUnitTestSocketSubsystem> SocketSubsystem = WeakSocketSubsystem.Pin())
302   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
304 Возвращает false
```

<a id="sym-559353"></a>

## FSocketBeaconUnitTest::GetConnectionState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 307 · function

```
ESocketConnectionState FSocketBeaconUnitTest::GetConnectionState()
```

AST · строки 307–310

```
309 Возвращает ESocketConnectionState::SCS_NotConnected
```

<a id="sym-559354"></a>

## FSocketBeaconUnitTest::GetAddress

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 312 · function

```
void FSocketBeaconUnitTest::GetAddress(FInternetAddr & OutAddr)
```

Выполняет присваивание OutAddr из LocalAddress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 312–315

```
314 Записывает в OutAddr значение LocalAddress
```

<a id="sym-559355"></a>

## FSocketBeaconUnitTest::GetPeerAddress

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 317 · function

```
bool FSocketBeaconUnitTest::GetPeerAddress(FInternetAddr & OutAddr)
```

AST · строки 317–324

```
319 Если (TSharedPtr<FOnlineBeaconUnitTestSocketSubsystem> SocketSubsystem = WeakSocketSubsystem.Pin())
321   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
323 Возвращает false
```

<a id="sym-559356"></a>

## FSocketBeaconUnitTest::SetNonBlocking

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 326 · function

```
bool FSocketBeaconUnitTest::SetNonBlocking(bool bIsNonBlocking)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 326–329

```
328 Возвращает true
```

<a id="sym-559357"></a>

## FSocketBeaconUnitTest::SetBroadcast

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 331 · function

```
bool FSocketBeaconUnitTest::SetBroadcast(bool bAllowBroadcast)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 331–334

```
333 Возвращает true
```

<a id="sym-559358"></a>

## FSocketBeaconUnitTest::SetNoDelay

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 336 · function

```
bool FSocketBeaconUnitTest::SetNoDelay(bool bIsNoDelay)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 336–339

```
338 Возвращает true
```

<a id="sym-559359"></a>

## FSocketBeaconUnitTest::JoinMulticastGroup

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 341 · function

```
bool FSocketBeaconUnitTest::JoinMulticastGroup(const FInternetAddr & GroupAddress)
```

AST · строки 341–348

```
343 Если (TSharedPtr<FOnlineBeaconUnitTestSocketSubsystem> SocketSubsystem = WeakSocketSubsystem.Pin())
345   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
347 Возвращает false
```

<a id="sym-559360"></a>

## FSocketBeaconUnitTest::JoinMulticastGroup

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 350 · function

```
bool FSocketBeaconUnitTest::JoinMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

AST · строки 350–357

```
352 Если (TSharedPtr<FOnlineBeaconUnitTestSocketSubsystem> SocketSubsystem = WeakSocketSubsystem.Pin())
354   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
356 Возвращает false
```

<a id="sym-559361"></a>

## FSocketBeaconUnitTest::LeaveMulticastGroup

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 359 · function

```
bool FSocketBeaconUnitTest::LeaveMulticastGroup(const FInternetAddr & GroupAddress)
```

AST · строки 359–366

```
361 Если (TSharedPtr<FOnlineBeaconUnitTestSocketSubsystem> SocketSubsystem = WeakSocketSubsystem.Pin())
363   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
365 Возвращает false
```

<a id="sym-559362"></a>

## FSocketBeaconUnitTest::LeaveMulticastGroup

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 368 · function

```
bool FSocketBeaconUnitTest::LeaveMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

AST · строки 368–375

```
370 Если (TSharedPtr<FOnlineBeaconUnitTestSocketSubsystem> SocketSubsystem = WeakSocketSubsystem.Pin())
372   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
374 Возвращает false
```

<a id="sym-559363"></a>

## FSocketBeaconUnitTest::SetMulticastLoopback

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 377 · function

```
bool FSocketBeaconUnitTest::SetMulticastLoopback(bool bLoopback)
```

AST · строки 377–384

```
379 Если (TSharedPtr<FOnlineBeaconUnitTestSocketSubsystem> SocketSubsystem = WeakSocketSubsystem.Pin())
381   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
383 Возвращает false
```

<a id="sym-559364"></a>

## FSocketBeaconUnitTest::SetMulticastTtl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 386 · function

```
bool FSocketBeaconUnitTest::SetMulticastTtl(uint8 TimeToLive)
```

AST · строки 386–393

```
388 Если (TSharedPtr<FOnlineBeaconUnitTestSocketSubsystem> SocketSubsystem = WeakSocketSubsystem.Pin())
390   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
392 Возвращает false
```

<a id="sym-559365"></a>

## FSocketBeaconUnitTest::SetMulticastInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 395 · function

```
bool FSocketBeaconUnitTest::SetMulticastInterface(const FInternetAddr & InterfaceAddress)
```

AST · строки 395–402

```
397 Если (TSharedPtr<FOnlineBeaconUnitTestSocketSubsystem> SocketSubsystem = WeakSocketSubsystem.Pin())
399   Вызывает SocketSubsystem->SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
401 Возвращает false
```

<a id="sym-559366"></a>

## FSocketBeaconUnitTest::SetReuseAddr

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 404 · function

```
bool FSocketBeaconUnitTest::SetReuseAddr(bool bAllowReuse)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 404–407

```
406 Возвращает true
```

<a id="sym-559367"></a>

## FSocketBeaconUnitTest::SetLinger

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 409 · function

```
bool FSocketBeaconUnitTest::SetLinger(bool bShouldLinger,int32 Timeout)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 409–412

```
411 Возвращает true
```

<a id="sym-559368"></a>

## FSocketBeaconUnitTest::SetRecvErr

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 414 · function

```
bool FSocketBeaconUnitTest::SetRecvErr(bool bUseErrorQueue)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 414–417

```
416 Возвращает true
```

<a id="sym-559369"></a>

## FSocketBeaconUnitTest::SetSendBufferSize

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 419 · function

```
bool FSocketBeaconUnitTest::SetSendBufferSize(int32 Size,int32 & NewSize)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 419–422

```
421 Возвращает true
```

<a id="sym-559370"></a>

## FSocketBeaconUnitTest::SetReceiveBufferSize

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 424 · function

```
bool FSocketBeaconUnitTest::SetReceiveBufferSize(int32 Size,int32 & NewSize)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 424–427

```
426 Возвращает true
```

<a id="sym-559371"></a>

## FSocketBeaconUnitTest::GetPortNo

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 429 · function

```
int32 FSocketBeaconUnitTest::GetPortNo()
```

Возвращает результат LocalAddress.GetPort без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает LocalAddress.GetPort()
```

<a id="sym-559372"></a>

## FSocketBeaconUnitTest::SetUnitTestFlags

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 434 · function

```
void FSocketBeaconUnitTest::SetUnitTestFlags(BeaconUnitTest::ESocketFlags InUnitTestFlags)
```

Выполняет присваивание UnitTestFlags из InUnitTestFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 434–437

```
436 Записывает в UnitTestFlags значение InUnitTestFlags
```

<a id="sym-559373"></a>

## FSocketBeaconUnitTest::FlushSendBuffer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 439 · function

```
void FSocketBeaconUnitTest::FlushSendBuffer()
```

AST · строки 439–457

```
441 Объявляет — TSharedPtr<FOnlineBeaconUnitTestSocketSubsystem> SocketSubsystem = WeakSocketSubsystem.Pin();
442 Если (!SocketSubsystem.IsValid())
444   Завершает вызов без значения
447 Если (EnumHasAnyFlags(UnitTestFlags, BeaconUnitTest::ESocketFlags::SendEnabled) && !SendBuffer.IsEmpty())
449   Вызывает UE_LOGF(LogUnitTestSocketSubsystem, VeryVerbose, "[%s] Flushing send buffer. Socket: %p, FromPort: %d", __FUNCTION__, this, LocalAddress.GetPort())
451   Цикл с условием — while (FUnitTestNetworkPacket* SendPacket = SendBuffer.Peek())
453     Вызывает SocketSubsystem->DispatchTestPacket(MoveTemp(*SendPacket))
454     Вызывает SendBuffer.Pop()
```

<a id="sym-559374"></a>

## FOnlineBeaconUnitTestSocketSubsystem::FOnlineBeaconUnitTestSocketSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 461 · function

```
FOnlineBeaconUnitTestSocketSubsystem::FOnlineBeaconUnitTestSocketSubsystem()
```

AST · строки 461–464

```
462 Инициализирует — : LastSocketError(SE_NO_ERROR)
463 Пустое тело функции.
```

<a id="sym-559375"></a>

## FOnlineBeaconUnitTestSocketSubsystem::~FOnlineBeaconUnitTestSocketSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 466 · function

```
FOnlineBeaconUnitTestSocketSubsystem::~FOnlineBeaconUnitTestSocketSubsystem()
```

AST · строки 466–468

```
467 Пустое тело функции.
```

<a id="sym-559376"></a>

## FOnlineBeaconUnitTestSocketSubsystem::Get

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 470 · function

```
FOnlineBeaconUnitTestSocketSubsystem * FOnlineBeaconUnitTestSocketSubsystem::Get()
```

AST · строки 470–473

```
472 Возвращает Singleton
```

<a id="sym-559377"></a>

## FOnlineBeaconUnitTestSocketSubsystem::Init

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 475 · function

```
bool FOnlineBeaconUnitTestSocketSubsystem::Init(FString & Error)
```

AST · строки 475–484

```
477 Объявляет — FSocketSubsystemModule& SocketSubsystem = FModuleManager::LoadModuleChecked<FSocketSubsystemModule>("Sockets");
478 Вызывает SocketSubsystem.RegisterSocketSubsystem(BeaconUnitTest::SocketSubsystemName, this, false)
480 Вызывает ensure(Singleton == nullptr)
481 Записывает в Singleton значение this
483 Возвращает true
```

<a id="sym-559378"></a>

## FOnlineBeaconUnitTestSocketSubsystem::Shutdown

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 486 · function

```
void FOnlineBeaconUnitTestSocketSubsystem::Shutdown()
```

AST · строки 486–494

```
488 Записывает в Singleton значение nullptr
490 Если (FSocketSubsystemModule* SocketSubsystem = FModuleManager::GetModulePtr<FSocketSubsystemModule>("Sockets"))
492   Вызывает SocketSubsystem->UnregisterSocketSubsystem(BeaconUnitTest::SocketSubsystemName)
```

<a id="sym-559379"></a>

## FOnlineBeaconUnitTestSocketSubsystem::CreateSocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 496 · function

```
FSocket * FOnlineBeaconUnitTestSocketSubsystem::CreateSocket(const FName & SocketType,const FString & SocketDescription,const FName & ProtocolType)
```

AST · строки 496–505

```
498 Если (!ensure(SocketType == NAME_DGram))
500   Возвращает nullptr
503 Объявляет — FSocketInfo& SocketInfo = Sockets.Emplace_GetRef(FSocketInfo{MakeShared<FSocketBeaconUnitTest>(SOCKTYPE_Datagram, SocketDescription, ProtocolType, AsShared()), FInternetAddrBeaconUnitTest(), false});
504 Возвращает SocketInfo.Socket.Get()
```

<a id="sym-559380"></a>

## FOnlineBeaconUnitTestSocketSubsystem::DestroySocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 507 · function

```
void FOnlineBeaconUnitTestSocketSubsystem::DestroySocket(class FSocket * Socket)
```

Передаёт управление DestroySocket с аргументами Socket, true. Сам вызов записан как отдельная инструкция.

AST · строки 507–510

```
509 Вызывает DestroySocket(Socket, true)
```

<a id="sym-559381"></a>

## FOnlineBeaconUnitTestSocketSubsystem::GetAddressInfo

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 512 · function

```
FAddressInfoResult FOnlineBeaconUnitTestSocketSubsystem::GetAddressInfo(const TCHAR * HostName,const TCHAR * ServiceName,EAddressInfoFlags QueryFlags,const FName ProtocolTypeName,ESocketType SocketType)
```

AST · строки 512–527

```
517 Объявляет — FAddressInfoResult AddrData = FAddressInfoResult(HostName, ServiceName);
518 Записывает в AddrData.QueryHostName значение HostName
519 Записывает в AddrData.ReturnCode значение SE_NO_ERROR
521 Объявляет — const int32 PortValue = (AddrData.QueryServiceName.IsNumeric()) ? FCString::Atoi(ServiceName) : -1;
522 Объявляет — TSharedRef<FInternetAddrBeaconUnitTest> NewAddress = MakeShared<FInternetAddrBeaconUnitTest>();
523 Вызывает NewAddress->SetPort(PortValue)
524 Вызывает AddrData.Results.Add(FAddressInfoResultData(NewAddress, 0, NAME_None, SocketType))
526 Возвращает AddrData
```

<a id="sym-559382"></a>

## FOnlineBeaconUnitTestSocketSubsystem::GetAddressFromString

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 529 · function

```
TSharedPtr<FInternetAddr> FOnlineBeaconUnitTestSocketSubsystem::GetAddressFromString(const FString & IPAddress)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 529–532

```
531 Возвращает nullptr
```

<a id="sym-559383"></a>

## FOnlineBeaconUnitTestSocketSubsystem::GetHostByName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 534 · function

```
class:FResolveInfo * FOnlineBeaconUnitTestSocketSubsystem::GetHostByName(const ANSICHAR * HostName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 534–537

```
536 Возвращает nullptr
```

<a id="sym-559384"></a>

## FOnlineBeaconUnitTestSocketSubsystem::RequiresChatDataBeSeparate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 539 · function

```
bool FOnlineBeaconUnitTestSocketSubsystem::RequiresChatDataBeSeparate()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 539–542

```
541 Возвращает false
```

<a id="sym-559385"></a>

## FOnlineBeaconUnitTestSocketSubsystem::RequiresEncryptedPackets

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 544 · function

```
bool FOnlineBeaconUnitTestSocketSubsystem::RequiresEncryptedPackets()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 544–547

```
546 Возвращает false
```

<a id="sym-559386"></a>

## FOnlineBeaconUnitTestSocketSubsystem::GetHostName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 549 · function

```
bool FOnlineBeaconUnitTestSocketSubsystem::GetHostName(FString & HostName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 549–552

```
551 Возвращает false
```

<a id="sym-559387"></a>

## FOnlineBeaconUnitTestSocketSubsystem::CreateInternetAddr

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 554 · function

```
TSharedRef<FInternetAddr> FOnlineBeaconUnitTestSocketSubsystem::CreateInternetAddr()
```

AST · строки 554–557

```
556 Возвращает MakeShared<FInternetAddrBeaconUnitTest>()
```

<a id="sym-559388"></a>

## FOnlineBeaconUnitTestSocketSubsystem::HasNetworkDevice

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 559 · function

```
bool FOnlineBeaconUnitTestSocketSubsystem::HasNetworkDevice()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 559–562

```
561 Возвращает true
```

<a id="sym-559389"></a>

## FOnlineBeaconUnitTestSocketSubsystem::GetSocketAPIName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 564 · function

```
const TCHAR * FOnlineBeaconUnitTestSocketSubsystem::GetSocketAPIName() const
```

Возвращает результат TEXT с аргументами "OnlineBeaconUnitTest". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 564–567

```
566 Возвращает TEXT("OnlineBeaconUnitTest")
```

<a id="sym-559390"></a>

## FOnlineBeaconUnitTestSocketSubsystem::GetLastErrorCode

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 569 · function

```
ESocketErrors FOnlineBeaconUnitTestSocketSubsystem::GetLastErrorCode()
```

Возвращает результат TranslateErrorCode с аргументами LastSocketError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–572

```
571 Возвращает TranslateErrorCode(LastSocketError)
```

<a id="sym-559391"></a>

## FOnlineBeaconUnitTestSocketSubsystem::TranslateErrorCode

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 574 · function

```
ESocketErrors FOnlineBeaconUnitTestSocketSubsystem::TranslateErrorCode(int32 Code)
```

AST · строки 574–577

```
576 Возвращает static_cast<ESocketErrors>(Code)
```

<a id="sym-559392"></a>

## FOnlineBeaconUnitTestSocketSubsystem::GetLocalAdapterAddresses

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 579 · function

```
bool FOnlineBeaconUnitTestSocketSubsystem::GetLocalAdapterAddresses(TArray<TSharedPtr<FInternetAddr>> & OutAdresses)
```

AST · строки 579–583

```
581 Вызывает OutAdresses.Emplace(MakeShared<FInternetAddrBeaconUnitTest>())
582 Возвращает true
```

<a id="sym-559393"></a>

## FOnlineBeaconUnitTestSocketSubsystem::GetLocalBindAddresses

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 585 · function

```
TArray<TSharedRef<FInternetAddr>> FOnlineBeaconUnitTestSocketSubsystem::GetLocalBindAddresses()
```

AST · строки 585–588

```
587 Возвращает TArray<TSharedRef<FInternetAddr>>({MakeShared<FInternetAddrBeaconUnitTest>()})
```

<a id="sym-559394"></a>

## FOnlineBeaconUnitTestSocketSubsystem::IsSocketWaitSupported

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 590 · function

```
bool FOnlineBeaconUnitTestSocketSubsystem::IsSocketWaitSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 590–593

```
592 Возвращает false
```

<a id="sym-559395"></a>

## FOnlineBeaconUnitTestSocketSubsystem::SetLastSocketError

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 595 · function

```
void FOnlineBeaconUnitTestSocketSubsystem::SetLastSocketError(const ESocketErrors NewSocketError)
```

Выполняет присваивание LastSocketError из NewSocketError. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 595–598

```
597 Записывает в LastSocketError значение NewSocketError
```

<a id="sym-559396"></a>

## FOnlineBeaconUnitTestSocketSubsystem::DispatchTestPacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 600 · function

```
void FOnlineBeaconUnitTestSocketSubsystem::DispatchTestPacket(FUnitTestNetworkPacket && Packet)
```

AST · строки 600–611

```
602 Если (FSocketInfo* SocketInfo = FindUnitTestSocketInfo(Packet.ToAddr))
604   Вызывает UE_LOGF(LogUnitTestSocketSubsystem, VeryVerbose, "[%s] Dispatching packet to socket. ToSocket: %p, FromPort: %d, ToPort: %d", __FUNCTION__, SocketInfo->Socket.Get(), Packet.FromAddr.GetPort(), Packet.ToAddr.GetPort())
605   Вызывает SocketInfo->Socket->ReceiveBuffer.Enqueue(MoveTemp(Packet))
607 Иначе
609   Вызывает UE_LOGF(LogUnitTestSocketSubsystem, VeryVerbose, "[%s] Failed to find socket for destination. FromPort: %d, ToPort: %d", __FUNCTION__, Packet.FromAddr.GetPort(), Packet.ToAddr.GetPort())
```

<a id="sym-559397"></a>

## FOnlineBeaconUnitTestSocketSubsystem::FlushSendBuffers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 613 · function

```
void FOnlineBeaconUnitTestSocketSubsystem::FlushSendBuffers()
```

AST · строки 613–634

```
615 Объявляет — TArray<FSocketInfo> SocketsReadyForDestroy;
617 Перебор — for (FSocketInfo& SocketInfo : Sockets)
619   Если (SocketInfo.BoundAddress.IsValid())
621     Вызывает SocketInfo.Socket->FlushSendBuffer()
624   Если (SocketInfo.bDestroyPendingFlush)
626     Вызывает SocketsReadyForDestroy.Add(SocketInfo)
630 Перебор — for (FSocketInfo& SocketInfo : SocketsReadyForDestroy)
632   Вызывает DestroySocket(SocketInfo.Socket.Get(), false)
```

<a id="sym-559398"></a>

## FOnlineBeaconUnitTestSocketSubsystem::BindSocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 636 · function

```
FInternetAddrBeaconUnitTest FOnlineBeaconUnitTestSocketSubsystem::BindSocket(FSocketBeaconUnitTest * Socket,const FInternetAddrBeaconUnitTest & RequestedAddress)
```

AST · строки 636–667

```
638 Объявляет — FInternetAddrBeaconUnitTest ResolvedAddress = RequestedAddress;
641 Объявляет — FSocketInfo* SocketInfo = FindUnitTestSocketInfo(Socket);
642 Если (SocketInfo == nullptr)
644   Возвращает FInternetAddrBeaconUnitTest()
648 Если (!ResolvedAddress.IsValid())
650   Вызывает ResolvedAddress.SetPort(AllocateEphemeralPort())
653 Вызывает UE_LOGF(LogUnitTestSocketSubsystem, Verbose, "[%s] Binding socket to requested address. Socket: %p, Port: %d", __FUNCTION__, Socket, RequestedAddress.GetPort())
656 Вызывает UnbindSocket(*SocketInfo)
659 Если (FSocketInfo* ExistingBind = FindUnitTestSocketInfo(ResolvedAddress))
661   Вызывает UE_LOGF(LogUnitTestSocketSubsystem, Verbose, "[%s] Unbinding existing socket from requested address. Socket: %p, Port: %d", __FUNCTION__, ExistingBind->Socket.Get(), RequestedAddress.GetPort())
662   Вызывает UnbindSocket(*ExistingBind)
665 Записывает в SocketInfo->BoundAddress значение ResolvedAddress
666 Возвращает ResolvedAddress
```

<a id="sym-559399"></a>

## FOnlineBeaconUnitTestSocketSubsystem::AllocateEphemeralPort

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 669 · function

```
int32 FOnlineBeaconUnitTestSocketSubsystem::AllocateEphemeralPort()
```

AST · строки 669–672

```
671 Возвращает NextEphemeralPort++
```

<a id="sym-559400"></a>

## FOnlineBeaconUnitTestSocketSubsystem::DestroySocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 674 · function

```
void FOnlineBeaconUnitTestSocketSubsystem::DestroySocket(class FSocket * Socket,bool bFlushTransmit)
```

AST · строки 674–701

```
676 Если (bFlushTransmit)
678   Если (FSocketInfo* SocketInfo = FindUnitTestSocketInfo(Socket))
680     Объявляет — const bool bHasMessagesPendingTransmit = !SocketInfo->Socket->SendBuffer.IsEmpty() && EnumHasAnyFlags(SocketInfo->Socket->UnitTestFlags, BeaconUnitTest::ESocketFlags::SendEnabled);
681     Если (bHasMessagesPendingTransmit)
683       Вызывает UE_LOGF(LogUnitTestSocketSubsystem, Verbose, "[%s] Setting socket for pending destroy due to buffered outbound messages. Socket: %p, Port: %d", __FUNCTION__, Socket, Socket->GetPortNo())
684       Записывает в SocketInfo->bDestroyPendingFlush значение true
686     Иначе
688       Вызывает DestroySocket(Socket, false)
692 Иначе
694   Вызывает UE_LOGF(LogUnitTestSocketSubsystem, Verbose, "[%s] Destroying socket. Socket: %p, Port: %d", __FUNCTION__, Socket, Socket->GetPortNo())
696   Вызывает Sockets.SetNum(Algo::RemoveIf(Sockets, [Socket](const FSocketInfo& SocketInfo) { return SocketInfo.Socket.Get() == Socket; }))
```

<a id="sym-559401"></a>

## FOnlineBeaconUnitTestSocketSubsystem::DestroySocket::__anon2528a3b40102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 697 · function

```
FOnlineBeaconUnitTestSocketSubsystem::DestroySocket::__anon2528a3b40102(const FSocketInfo& SocketInfo)
```

Лямбда AST · строки 697–699

```
696 Захват лямбды — [Socket]
698 Возвращает SocketInfo.Socket.Get() == Socket
```

<a id="sym-559402"></a>

## FOnlineBeaconUnitTestSocketSubsystem::UnbindSocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 703 · function

```
void FOnlineBeaconUnitTestSocketSubsystem::UnbindSocket(FSocketInfo & SocketInfo)
```

AST · строки 703–707

```
705 Вызывает SocketInfo.Socket->SendBuffer.Empty()
706 Записывает в SocketInfo.BoundAddress значение FInternetAddrBeaconUnitTest()
```

<a id="sym-559403"></a>

## FOnlineBeaconUnitTestSocketSubsystem::FindUnitTestSocketInfo

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 709 · function

```
FOnlineBeaconUnitTestSocketSubsystem::FSocketInfo * FOnlineBeaconUnitTestSocketSubsystem::FindUnitTestSocketInfo(const FSocket * Socket)
```

AST · строки 709–715

```
711 Возвращает Algo::FindByPredicate(Sockets, [Socket](const FSocketInfo& SocketInfo) { return SocketInfo.Socket.Get() == Socket; })
```

<a id="sym-559404"></a>

## FOnlineBeaconUnitTestSocketSubsystem::FindUnitTestSocketInfo::__anon2528a3b40202

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 712 · function

```
FOnlineBeaconUnitTestSocketSubsystem::FindUnitTestSocketInfo::__anon2528a3b40202(const FSocketInfo& SocketInfo)
```

Лямбда AST · строки 712–714

```
711 Захват лямбды — [Socket]
713 Возвращает SocketInfo.Socket.Get() == Socket
```

<a id="sym-559405"></a>

## FOnlineBeaconUnitTestSocketSubsystem::FindUnitTestSocketInfo

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 717 · function

```
const FOnlineBeaconUnitTestSocketSubsystem::FSocketInfo * FOnlineBeaconUnitTestSocketSubsystem::FindUnitTestSocketInfo(const FSocket * Socket) const
```

AST · строки 717–720

```
719 Возвращает const_cast<FOnlineBeaconUnitTestSocketSubsystem*>(this)->FindUnitTestSocketInfo(Socket)
```

<a id="sym-559406"></a>

## FOnlineBeaconUnitTestSocketSubsystem::FindUnitTestSocketInfo

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 722 · function

```
FOnlineBeaconUnitTestSocketSubsystem::FSocketInfo * FOnlineBeaconUnitTestSocketSubsystem::FindUnitTestSocketInfo(const FInternetAddrBeaconUnitTest & Address)
```

AST · строки 722–728

```
724 Возвращает Algo::FindByPredicate(Sockets, [&Address](const FSocketInfo& SocketInfo) { return SocketInfo.BoundAddress == Address; })
```

<a id="sym-559407"></a>

## FOnlineBeaconUnitTestSocketSubsystem::FindUnitTestSocketInfo::__anon2528a3b40302

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 725 · function

```
FOnlineBeaconUnitTestSocketSubsystem::FindUnitTestSocketInfo::__anon2528a3b40302(const FSocketInfo& SocketInfo)
```

Лямбда AST · строки 725–727

```
724 Захват лямбды — [&Address]
726 Возвращает SocketInfo.BoundAddress == Address
```

<a id="sym-559408"></a>

## FOnlineBeaconUnitTestSocketSubsystem::FindUnitTestSocketInfo

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.cpp, строка 730 · function

```
const FOnlineBeaconUnitTestSocketSubsystem::FSocketInfo * FOnlineBeaconUnitTestSocketSubsystem::FindUnitTestSocketInfo(const FInternetAddrBeaconUnitTest & Address) const
```

AST · строки 730–733

```
732 Возвращает const_cast<FOnlineBeaconUnitTestSocketSubsystem*>(this)->FindUnitTestSocketInfo(Address)
```

<a id="sym-559409"></a>

## FInternetAddrBeaconUnitTest::FInternetAddrBeaconUnitTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 18 · function

```
FInternetAddrBeaconUnitTest::FInternetAddrBeaconUnitTest()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-559410"></a>

## FInternetAddrBeaconUnitTest::SetIp

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 23 · prototype

```
void FInternetAddrBeaconUnitTest::SetIp(uint32 InAddr)
```

[Разбор связанной реализации](symbols-0560.md#sym-559322)

Комментарий исходника

```
~ Begin FInternetAddr Interface
```

<a id="sym-559411"></a>

## FInternetAddrBeaconUnitTest::SetIp

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 24 · prototype

```
void FInternetAddrBeaconUnitTest::SetIp(const TCHAR * InAddr,bool & bIsValid)
```

[Разбор связанной реализации](symbols-0560.md#sym-559323)

<a id="sym-559412"></a>

## FInternetAddrBeaconUnitTest::GetIp

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 25 · prototype

```
void FInternetAddrBeaconUnitTest::GetIp(uint32 & OutAddr) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559324)

<a id="sym-559413"></a>

## FInternetAddrBeaconUnitTest::SetPort

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 26 · prototype

```
void FInternetAddrBeaconUnitTest::SetPort(int32 InPort)
```

[Разбор связанной реализации](symbols-0560.md#sym-559325)

<a id="sym-559414"></a>

## FInternetAddrBeaconUnitTest::GetPort

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 27 · prototype

```
int32 FInternetAddrBeaconUnitTest::GetPort() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559326)

<a id="sym-559415"></a>

## FInternetAddrBeaconUnitTest::SetRawIp

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 28 · prototype

```
void FInternetAddrBeaconUnitTest::SetRawIp(const TArray<uint8> & RawAddr)
```

[Разбор связанной реализации](symbols-0560.md#sym-559327)

<a id="sym-559416"></a>

## FInternetAddrBeaconUnitTest::GetRawIp

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 29 · prototype

```
TArray<uint8> FInternetAddrBeaconUnitTest::GetRawIp() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559328)

<a id="sym-559417"></a>

## FInternetAddrBeaconUnitTest::SetAnyAddress

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 30 · prototype

```
void FInternetAddrBeaconUnitTest::SetAnyAddress()
```

[Разбор связанной реализации](symbols-0560.md#sym-559329)

<a id="sym-559418"></a>

## FInternetAddrBeaconUnitTest::SetBroadcastAddress

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 31 · prototype

```
void FInternetAddrBeaconUnitTest::SetBroadcastAddress()
```

[Разбор связанной реализации](symbols-0560.md#sym-559330)

<a id="sym-559419"></a>

## FInternetAddrBeaconUnitTest::SetLoopbackAddress

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 32 · prototype

```
void FInternetAddrBeaconUnitTest::SetLoopbackAddress()
```

[Разбор связанной реализации](symbols-0560.md#sym-559331)

<a id="sym-559420"></a>

## FInternetAddrBeaconUnitTest::ToString

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 33 · prototype

```
FString FInternetAddrBeaconUnitTest::ToString(bool bAppendPort) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559332)

<a id="sym-559421"></a>

## FInternetAddrBeaconUnitTest::operator ==

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 34 · prototype

```
bool FInternetAddrBeaconUnitTest::operator ==(const FInternetAddr & Other) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559333)

<a id="sym-559422"></a>

## FInternetAddrBeaconUnitTest::GetTypeHash

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 35 · prototype

```
uint32 FInternetAddrBeaconUnitTest::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559334)

<a id="sym-559423"></a>

## FInternetAddrBeaconUnitTest::IsValid

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 36 · prototype

```
bool FInternetAddrBeaconUnitTest::IsValid() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559335)

<a id="sym-559424"></a>

## FInternetAddrBeaconUnitTest::Clone

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 37 · prototype

```
TSharedRef<FInternetAddr> FInternetAddrBeaconUnitTest::Clone() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559336)

<a id="sym-559425"></a>

## FInternetAddrBeaconUnitTest::operator ==

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 40 · function

```
bool FInternetAddrBeaconUnitTest::operator ==(const FInternetAddrBeaconUnitTest & Other) const
```

Результат определяет оператор == для левого операнда Other.Port и правого операнда Port.

AST · строки 40–43

```
42 Возвращает Other.Port == Port
```

<a id="sym-559426"></a>

## FInternetAddrBeaconUnitTest::operator !=

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 44 · function

```
bool FInternetAddrBeaconUnitTest::operator !=(const FInternetAddrBeaconUnitTest & Other) const
```

AST · строки 44–47

```
46 Возвращает !(FInternetAddrBeaconUnitTest::operator==(Other))
```

<a id="sym-559427"></a>

## GetTypeHash

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 49 · function

```
uint32 GetTypeHash(const FInternetAddrBeaconUnitTest & A)
```

Возвращает результат A.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает A.GetTypeHash()
```

<a id="sym-559428"></a>

## FSocketBeaconUnitTest::FSocketBeaconUnitTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 71 · prototype

```
FSocketBeaconUnitTest::FSocketBeaconUnitTest(ESocketType InSocketType,const FString & InSocketDescription,const FName & InSocketProtocol,const TSharedRef<FOnlineBeaconUnitTestSocketSubsystem> & InSubsystem)
```

[Разбор связанной реализации](symbols-0560.md#sym-559337)

<a id="sym-559429"></a>

## FSocketBeaconUnitTest::~FSocketBeaconUnitTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 72 · prototype

```
FSocketBeaconUnitTest::~FSocketBeaconUnitTest()
```

[Разбор связанной реализации](symbols-0560.md#sym-559338)

<a id="sym-559430"></a>

## FSocketBeaconUnitTest::Shutdown

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 75 · prototype

```
bool FSocketBeaconUnitTest::Shutdown(ESocketShutdownMode Mode)
```

[Разбор связанной реализации](symbols-0560.md#sym-559339)

Комментарий исходника

```
~ Begin FSocket Interface
```

<a id="sym-559431"></a>

## FSocketBeaconUnitTest::Close

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 76 · prototype

```
bool FSocketBeaconUnitTest::Close()
```

[Разбор связанной реализации](symbols-0560.md#sym-559340)

<a id="sym-559432"></a>

## FSocketBeaconUnitTest::Bind

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 77 · prototype

```
bool FSocketBeaconUnitTest::Bind(const FInternetAddr & Addr)
```

[Разбор связанной реализации](symbols-0560.md#sym-559341)

<a id="sym-559433"></a>

## FSocketBeaconUnitTest::Connect

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 78 · prototype

```
bool FSocketBeaconUnitTest::Connect(const FInternetAddr & Addr)
```

[Разбор связанной реализации](symbols-0560.md#sym-559342)

<a id="sym-559434"></a>

## FSocketBeaconUnitTest::Listen

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 79 · prototype

```
bool FSocketBeaconUnitTest::Listen(int32 MaxBacklog)
```

[Разбор связанной реализации](symbols-0560.md#sym-559343)

<a id="sym-559435"></a>

## FSocketBeaconUnitTest::WaitForPendingConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 80 · prototype

```
bool FSocketBeaconUnitTest::WaitForPendingConnection(bool & bHasPendingConnection,const FTimespan & WaitTime)
```

[Разбор связанной реализации](symbols-0560.md#sym-559344)

<a id="sym-559436"></a>

## FSocketBeaconUnitTest::HasPendingData

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 81 · prototype

```
bool FSocketBeaconUnitTest::HasPendingData(uint32 & PendingDataSize)
```

[Разбор связанной реализации](symbols-0560.md#sym-559345)

<a id="sym-559437"></a>

## FSocketBeaconUnitTest::Accept

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 82 · prototype

```
class:FSocket * FSocketBeaconUnitTest::Accept(const FString & InSocketDescription)
```

[Разбор связанной реализации](symbols-0560.md#sym-559346)

<a id="sym-559438"></a>

## FSocketBeaconUnitTest::Accept

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 83 · prototype

```
class:FSocket * FSocketBeaconUnitTest::Accept(FInternetAddr & OutAddr,const FString & InSocketDescription)
```

[Разбор связанной реализации](symbols-0560.md#sym-559347)

<a id="sym-559439"></a>

## FSocketBeaconUnitTest::SendTo

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 84 · prototype

```
bool FSocketBeaconUnitTest::SendTo(const uint8 * Data,int32 Count,int32 & BytesSent,const FInternetAddr & Destination)
```

[Разбор связанной реализации](symbols-0560.md#sym-559348)

<a id="sym-559440"></a>

## FSocketBeaconUnitTest::Send

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 85 · prototype

```
bool FSocketBeaconUnitTest::Send(const uint8 * Data,int32 Count,int32 & BytesSent)
```

[Разбор связанной реализации](symbols-0560.md#sym-559349)

<a id="sym-559441"></a>

## FSocketBeaconUnitTest::RecvFrom

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 86 · prototype

```
bool FSocketBeaconUnitTest::RecvFrom(uint8 * Data,int32 BufferSize,int32 & BytesRead,FInternetAddr & Source,ESocketReceiveFlags::Type Flags=ESocketReceiveFlags::None)
```

[Разбор связанной реализации](symbols-0560.md#sym-559350)

<a id="sym-559442"></a>

## FSocketBeaconUnitTest::Recv

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 87 · prototype

```
bool FSocketBeaconUnitTest::Recv(uint8 * Data,int32 BufferSize,int32 & BytesRead,ESocketReceiveFlags::Type Flags=ESocketReceiveFlags::None)
```

[Разбор связанной реализации](symbols-0560.md#sym-559351)

<a id="sym-559443"></a>

## FSocketBeaconUnitTest::Wait

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 88 · prototype

```
bool FSocketBeaconUnitTest::Wait(ESocketWaitConditions::Type Condition,FTimespan WaitTime)
```

[Разбор связанной реализации](symbols-0560.md#sym-559352)

<a id="sym-559444"></a>

## FSocketBeaconUnitTest::GetConnectionState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 89 · prototype

```
ESocketConnectionState FSocketBeaconUnitTest::GetConnectionState()
```

[Разбор связанной реализации](symbols-0560.md#sym-559353)

<a id="sym-559445"></a>

## FSocketBeaconUnitTest::GetAddress

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 90 · prototype

```
void FSocketBeaconUnitTest::GetAddress(FInternetAddr & OutAddr)
```

[Разбор связанной реализации](symbols-0560.md#sym-559354)

<a id="sym-559446"></a>

## FSocketBeaconUnitTest::GetPeerAddress

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 91 · prototype

```
bool FSocketBeaconUnitTest::GetPeerAddress(FInternetAddr & OutAddr)
```

[Разбор связанной реализации](symbols-0560.md#sym-559355)

<a id="sym-559447"></a>

## FSocketBeaconUnitTest::SetNonBlocking

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 92 · prototype

```
bool FSocketBeaconUnitTest::SetNonBlocking(bool bIsNonBlocking=true)
```

[Разбор связанной реализации](symbols-0560.md#sym-559356)

<a id="sym-559448"></a>

## FSocketBeaconUnitTest::SetBroadcast

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 93 · prototype

```
bool FSocketBeaconUnitTest::SetBroadcast(bool bAllowBroadcast=true)
```

[Разбор связанной реализации](symbols-0560.md#sym-559357)

<a id="sym-559449"></a>

## FSocketBeaconUnitTest::SetNoDelay

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 94 · prototype

```
bool FSocketBeaconUnitTest::SetNoDelay(bool bIsNoDelay=true)
```

[Разбор связанной реализации](symbols-0560.md#sym-559358)

<a id="sym-559450"></a>

## FSocketBeaconUnitTest::JoinMulticastGroup

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 95 · prototype

```
bool FSocketBeaconUnitTest::JoinMulticastGroup(const FInternetAddr & GroupAddress)
```

[Разбор связанной реализации](symbols-0560.md#sym-559359)

<a id="sym-559451"></a>

## FSocketBeaconUnitTest::JoinMulticastGroup

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 96 · prototype

```
bool FSocketBeaconUnitTest::JoinMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

[Разбор связанной реализации](symbols-0560.md#sym-559360)

<a id="sym-559452"></a>

## FSocketBeaconUnitTest::LeaveMulticastGroup

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 97 · prototype

```
bool FSocketBeaconUnitTest::LeaveMulticastGroup(const FInternetAddr & GroupAddress)
```

[Разбор связанной реализации](symbols-0560.md#sym-559361)

<a id="sym-559453"></a>

## FSocketBeaconUnitTest::LeaveMulticastGroup

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 98 · prototype

```
bool FSocketBeaconUnitTest::LeaveMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

[Разбор связанной реализации](symbols-0560.md#sym-559362)

<a id="sym-559454"></a>

## FSocketBeaconUnitTest::SetMulticastLoopback

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 99 · prototype

```
bool FSocketBeaconUnitTest::SetMulticastLoopback(bool bLoopback)
```

[Разбор связанной реализации](symbols-0560.md#sym-559363)

<a id="sym-559455"></a>

## FSocketBeaconUnitTest::SetMulticastTtl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 100 · prototype

```
bool FSocketBeaconUnitTest::SetMulticastTtl(uint8 TimeToLive)
```

[Разбор связанной реализации](symbols-0560.md#sym-559364)

<a id="sym-559456"></a>

## FSocketBeaconUnitTest::SetMulticastInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 101 · prototype

```
bool FSocketBeaconUnitTest::SetMulticastInterface(const FInternetAddr & InterfaceAddress)
```

[Разбор связанной реализации](symbols-0560.md#sym-559365)

<a id="sym-559457"></a>

## FSocketBeaconUnitTest::SetReuseAddr

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 102 · prototype

```
bool FSocketBeaconUnitTest::SetReuseAddr(bool bAllowReuse=true)
```

[Разбор связанной реализации](symbols-0560.md#sym-559366)

<a id="sym-559458"></a>

## FSocketBeaconUnitTest::SetLinger

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 103 · prototype

```
bool FSocketBeaconUnitTest::SetLinger(bool bShouldLinger=true,int32 Timeout=0)
```

[Разбор связанной реализации](symbols-0560.md#sym-559367)

<a id="sym-559459"></a>

## FSocketBeaconUnitTest::SetRecvErr

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 104 · prototype

```
bool FSocketBeaconUnitTest::SetRecvErr(bool bUseErrorQueue=true)
```

[Разбор связанной реализации](symbols-0560.md#sym-559368)

<a id="sym-559460"></a>

## FSocketBeaconUnitTest::SetSendBufferSize

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 105 · prototype

```
bool FSocketBeaconUnitTest::SetSendBufferSize(int32 Size,int32 & NewSize)
```

[Разбор связанной реализации](symbols-0560.md#sym-559369)

<a id="sym-559461"></a>

## FSocketBeaconUnitTest::SetReceiveBufferSize

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 106 · prototype

```
bool FSocketBeaconUnitTest::SetReceiveBufferSize(int32 Size,int32 & NewSize)
```

[Разбор связанной реализации](symbols-0560.md#sym-559370)

<a id="sym-559462"></a>

## FSocketBeaconUnitTest::GetPortNo

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 107 · prototype

```
int32 FSocketBeaconUnitTest::GetPortNo()
```

[Разбор связанной реализации](symbols-0560.md#sym-559371)

<a id="sym-559463"></a>

## FSocketBeaconUnitTest::SetUnitTestFlags

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 110 · prototype

```
void FSocketBeaconUnitTest::SetUnitTestFlags(BeaconUnitTest::ESocketFlags UnitTestFlags)
```

[Разбор связанной реализации](symbols-0560.md#sym-559372)

<a id="sym-559464"></a>

## FSocketBeaconUnitTest::FlushSendBuffer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 111 · prototype

```
void FSocketBeaconUnitTest::FlushSendBuffer()
```

[Разбор связанной реализации](symbols-0560.md#sym-559373)

<a id="sym-559465"></a>

## FOnlineBeaconUnitTestSocketSubsystem::FOnlineBeaconUnitTestSocketSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 128 · prototype

```
FOnlineBeaconUnitTestSocketSubsystem::FOnlineBeaconUnitTestSocketSubsystem()
```

[Разбор связанной реализации](symbols-0560.md#sym-559374)

<a id="sym-559466"></a>

## FOnlineBeaconUnitTestSocketSubsystem::~FOnlineBeaconUnitTestSocketSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 129 · prototype

```
FOnlineBeaconUnitTestSocketSubsystem::~FOnlineBeaconUnitTestSocketSubsystem()
```

[Разбор связанной реализации](symbols-0560.md#sym-559375)

<a id="sym-559467"></a>

## FOnlineBeaconUnitTestSocketSubsystem::Get

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 131 · prototype

```
FOnlineBeaconUnitTestSocketSubsystem * FOnlineBeaconUnitTestSocketSubsystem::Get()
```

[Разбор связанной реализации](symbols-0560.md#sym-559376)

<a id="sym-559468"></a>

## FOnlineBeaconUnitTestSocketSubsystem::Init

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 134 · prototype

```
bool FOnlineBeaconUnitTestSocketSubsystem::Init(FString & Error)
```

[Разбор связанной реализации](symbols-0560.md#sym-559377)

Комментарий исходника

```
~ Begin ISocketSubsystem Interface
```

<a id="sym-559469"></a>

## FOnlineBeaconUnitTestSocketSubsystem::Shutdown

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 135 · prototype

```
void FOnlineBeaconUnitTestSocketSubsystem::Shutdown()
```

[Разбор связанной реализации](symbols-0560.md#sym-559378)

<a id="sym-559470"></a>

## FOnlineBeaconUnitTestSocketSubsystem::CreateSocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 136 · prototype

```
FSocket * FOnlineBeaconUnitTestSocketSubsystem::CreateSocket(const FName & SocketType,const FString & SocketDescription,const FName & ProtocolName)
```

[Разбор связанной реализации](symbols-0560.md#sym-559379)

<a id="sym-559471"></a>

## FOnlineBeaconUnitTestSocketSubsystem::DestroySocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 137 · prototype

```
void FOnlineBeaconUnitTestSocketSubsystem::DestroySocket(class FSocket * Socket)
```

[Разбор связанной реализации](symbols-0560.md#sym-559380)

<a id="sym-559472"></a>

## FOnlineBeaconUnitTestSocketSubsystem::GetAddressInfo

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 138 · prototype

```
FAddressInfoResult FOnlineBeaconUnitTestSocketSubsystem::GetAddressInfo(const TCHAR * HostName,const TCHAR * ServiceName=nullptr,EAddressInfoFlags QueryFlags=EAddressInfoFlags::Default,const FName ProtocolTypeName=NAME_None,ESocketType SocketType=ESocketType::SOCKTYPE_Unknown)
```

[Разбор связанной реализации](symbols-0560.md#sym-559381)

<a id="sym-559473"></a>

## FOnlineBeaconUnitTestSocketSubsystem::GetAddressFromString

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 142 · prototype

```
TSharedPtr<FInternetAddr> FOnlineBeaconUnitTestSocketSubsystem::GetAddressFromString(const FString & IPAddress)
```

[Разбор связанной реализации](symbols-0560.md#sym-559382)

<a id="sym-559474"></a>

## FOnlineBeaconUnitTestSocketSubsystem::GetHostByName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 143 · prototype

```
class:FResolveInfo * FOnlineBeaconUnitTestSocketSubsystem::GetHostByName(const ANSICHAR * HostName)
```

[Разбор связанной реализации](symbols-0560.md#sym-559383)

<a id="sym-559475"></a>

## FOnlineBeaconUnitTestSocketSubsystem::RequiresChatDataBeSeparate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 144 · prototype

```
bool FOnlineBeaconUnitTestSocketSubsystem::RequiresChatDataBeSeparate()
```

[Разбор связанной реализации](symbols-0560.md#sym-559384)

<a id="sym-559476"></a>

## FOnlineBeaconUnitTestSocketSubsystem::RequiresEncryptedPackets

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 145 · prototype

```
bool FOnlineBeaconUnitTestSocketSubsystem::RequiresEncryptedPackets()
```

[Разбор связанной реализации](symbols-0560.md#sym-559385)

<a id="sym-559477"></a>

## FOnlineBeaconUnitTestSocketSubsystem::GetHostName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 146 · prototype

```
bool FOnlineBeaconUnitTestSocketSubsystem::GetHostName(FString & HostName)
```

[Разбор связанной реализации](symbols-0560.md#sym-559386)

<a id="sym-559478"></a>

## FOnlineBeaconUnitTestSocketSubsystem::CreateInternetAddr

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 147 · prototype

```
TSharedRef<FInternetAddr> FOnlineBeaconUnitTestSocketSubsystem::CreateInternetAddr()
```

[Разбор связанной реализации](symbols-0560.md#sym-559387)

<a id="sym-559479"></a>

## FOnlineBeaconUnitTestSocketSubsystem::HasNetworkDevice

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 148 · prototype

```
bool FOnlineBeaconUnitTestSocketSubsystem::HasNetworkDevice()
```

[Разбор связанной реализации](symbols-0560.md#sym-559388)

<a id="sym-559480"></a>

## FOnlineBeaconUnitTestSocketSubsystem::GetSocketAPIName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 149 · prototype

```
const TCHAR * FOnlineBeaconUnitTestSocketSubsystem::GetSocketAPIName() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559389)

<a id="sym-559481"></a>

## FOnlineBeaconUnitTestSocketSubsystem::GetLastErrorCode

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 150 · prototype

```
ESocketErrors FOnlineBeaconUnitTestSocketSubsystem::GetLastErrorCode()
```

[Разбор связанной реализации](symbols-0560.md#sym-559390)

<a id="sym-559482"></a>

## FOnlineBeaconUnitTestSocketSubsystem::TranslateErrorCode

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 151 · prototype

```
ESocketErrors FOnlineBeaconUnitTestSocketSubsystem::TranslateErrorCode(int32 Code)
```

[Разбор связанной реализации](symbols-0560.md#sym-559391)

<a id="sym-559483"></a>

## FOnlineBeaconUnitTestSocketSubsystem::GetLocalAdapterAddresses

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 152 · prototype

```
bool FOnlineBeaconUnitTestSocketSubsystem::GetLocalAdapterAddresses(TArray<TSharedPtr<FInternetAddr>> & OutAdresses)
```

[Разбор связанной реализации](symbols-0560.md#sym-559392)

<a id="sym-559484"></a>

## FOnlineBeaconUnitTestSocketSubsystem::GetLocalBindAddresses

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 153 · prototype

```
TArray<TSharedRef<FInternetAddr>> FOnlineBeaconUnitTestSocketSubsystem::GetLocalBindAddresses()
```

[Разбор связанной реализации](symbols-0560.md#sym-559393)

<a id="sym-559485"></a>

## FOnlineBeaconUnitTestSocketSubsystem::IsSocketWaitSupported

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 154 · prototype

```
bool FOnlineBeaconUnitTestSocketSubsystem::IsSocketWaitSupported() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559394)

<a id="sym-559486"></a>

## FOnlineBeaconUnitTestSocketSubsystem::SetLastSocketError

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 157 · prototype

```
void FOnlineBeaconUnitTestSocketSubsystem::SetLastSocketError(const ESocketErrors NewSocketError)
```

[Разбор связанной реализации](symbols-0560.md#sym-559395)

<a id="sym-559487"></a>

## FOnlineBeaconUnitTestSocketSubsystem::DispatchTestPacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 159 · prototype

```
void FOnlineBeaconUnitTestSocketSubsystem::DispatchTestPacket(FUnitTestNetworkPacket && Packet)
```

[Разбор связанной реализации](symbols-0560.md#sym-559396)

<a id="sym-559488"></a>

## FOnlineBeaconUnitTestSocketSubsystem::FlushSendBuffers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 161 · prototype

```
void FOnlineBeaconUnitTestSocketSubsystem::FlushSendBuffers()
```

[Разбор связанной реализации](symbols-0560.md#sym-559397)

<a id="sym-559489"></a>

## FOnlineBeaconUnitTestSocketSubsystem::BindSocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 168 · prototype

```
FInternetAddrBeaconUnitTest FOnlineBeaconUnitTestSocketSubsystem::BindSocket(FSocketBeaconUnitTest * Socket,const FInternetAddrBeaconUnitTest & RequestedAddress)
```

[Разбор связанной реализации](symbols-0560.md#sym-559398)

Комментарий исходника

```
Bind the socket to the requested test address. If the port is unset an ephemeral port will be bound.
Once bound, the socket will be flushed for pending IO when Flush is called.
Returns the resolved address.
```

<a id="sym-559490"></a>

## FOnlineBeaconUnitTestSocketSubsystem::AllocateEphemeralPort

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 179 · prototype

```
int32 FOnlineBeaconUnitTestSocketSubsystem::AllocateEphemeralPort()
```

[Разбор связанной реализации](symbols-0560.md#sym-559399)

<a id="sym-559491"></a>

## FOnlineBeaconUnitTestSocketSubsystem::DestroySocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 180 · prototype

```
void FOnlineBeaconUnitTestSocketSubsystem::DestroySocket(class FSocket * Socket,bool bFlushTransmit)
```

[Разбор связанной реализации](symbols-0560.md#sym-559400)

<a id="sym-559492"></a>

## FOnlineBeaconUnitTestSocketSubsystem::UnbindSocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 181 · prototype

```
void FOnlineBeaconUnitTestSocketSubsystem::UnbindSocket(FSocketInfo & SocketInfo)
```

[Разбор связанной реализации](symbols-0560.md#sym-559402)

<a id="sym-559493"></a>

## FOnlineBeaconUnitTestSocketSubsystem::FindUnitTestSocketInfo

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 183 · prototype

```
FSocketInfo * FOnlineBeaconUnitTestSocketSubsystem::FindUnitTestSocketInfo(const FSocket * Socket)
```

[Разбор связанной реализации](symbols-0560.md#sym-559403)

<a id="sym-559494"></a>

## FOnlineBeaconUnitTestSocketSubsystem::FindUnitTestSocketInfo

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 184 · prototype

```
const FSocketInfo * FOnlineBeaconUnitTestSocketSubsystem::FindUnitTestSocketInfo(const FSocket * Socket) const
```

Реализация для этой записи пока не установлена.

<a id="sym-559495"></a>

## FOnlineBeaconUnitTestSocketSubsystem::FindUnitTestSocketInfo

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 185 · prototype

```
FSocketInfo * FOnlineBeaconUnitTestSocketSubsystem::FindUnitTestSocketInfo(const FInternetAddrBeaconUnitTest & Address)
```

[Разбор связанной реализации](symbols-0560.md#sym-559406)

<a id="sym-559496"></a>

## FOnlineBeaconUnitTestSocketSubsystem::FindUnitTestSocketInfo

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestSocketSubsystem.h, строка 186 · prototype

```
const FSocketInfo * FOnlineBeaconUnitTestSocketSubsystem::FindUnitTestSocketInfo(const FInternetAddrBeaconUnitTest & Address) const
```

Реализация для этой записи пока не установлена.

<a id="sym-559497"></a>

## BeaconUnitTest::Private::FNetworkStatsImpl::FNetworkStatsImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 34 · function

```
BeaconUnitTest::Private::FNetworkStatsImpl::FNetworkStatsImpl(const TObjectPtr<UNetDriver> & NetDriver)
```

AST · строки 34–43

```
35 Инициализирует — : WeakNetDriver(NetDriver) , PreviousNotifyHandler(nullptr)
38 Если (NetDriver)
40   Записывает в PreviousNotifyHandler значение NetDriver->Notify
41   Записывает в NetDriver->Notify значение this
```

<a id="sym-559498"></a>

## BeaconUnitTest::Private::FNetworkStatsImpl::~FNetworkStatsImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 45 · function

```
BeaconUnitTest::Private::FNetworkStatsImpl::~FNetworkStatsImpl()
```

AST · строки 45–58

```
47 Если (UNetDriver* NetDriver = WeakNetDriver.Get())
49   Если (NetDriver->Notify == this)
51     Записывает в NetDriver->Notify значение PreviousNotifyHandler
53   Иначе
55     Записывает в NetDriver->Notify значение nullptr
```

<a id="sym-559499"></a>

## BeaconUnitTest::Private::FNetworkStatsImpl::NotifyAcceptingConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 60 · function

```
EAcceptConnection::Type BeaconUnitTest::Private::FNetworkStatsImpl::NotifyAcceptingConnection()
```

AST · строки 60–63

```
62 Возвращает PreviousNotifyHandler ? PreviousNotifyHandler->NotifyAcceptingConnection() : EAcceptConnection::Ignore
```

<a id="sym-559500"></a>

## BeaconUnitTest::Private::FNetworkStatsImpl::NotifyAcceptedConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 65 · function

```
void BeaconUnitTest::Private::FNetworkStatsImpl::NotifyAcceptedConnection(class UNetConnection * Connection)
```

AST · строки 65–71

```
67 Если (PreviousNotifyHandler)
69   Вызывает PreviousNotifyHandler->NotifyAcceptedConnection(Connection)
```

<a id="sym-559501"></a>

## BeaconUnitTest::Private::FNetworkStatsImpl::NotifyAcceptingChannel

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 73 · function

```
bool BeaconUnitTest::Private::FNetworkStatsImpl::NotifyAcceptingChannel(class UChannel * Channel)
```

AST · строки 73–76

```
75 Возвращает PreviousNotifyHandler ? PreviousNotifyHandler->NotifyAcceptingChannel(Channel) : false
```

<a id="sym-559502"></a>

## BeaconUnitTest::Private::FNetworkStatsImpl::NotifyControlMessage

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 78 · function

```
void BeaconUnitTest::Private::FNetworkStatsImpl::NotifyControlMessage(UNetConnection * Connection,uint8 MessageType,class FInBunch & Bunch)
```

AST · строки 78–86

```
80 Вызывает ReceivedControlMessages.Add(MessageType)
82 Если (PreviousNotifyHandler)
84   Вызывает PreviousNotifyHandler->NotifyControlMessage(Connection, MessageType, Bunch)
```

<a id="sym-559503"></a>

## BeaconUnitTest::Private::FTestPrerequisitesImpl::TryCreate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 95 · function

```
TSharedPtr<FTestPrerequisitesImpl> BeaconUnitTest::Private::FTestPrerequisitesImpl::TryCreate()
```

AST · строки 95–124

```
98 Если (!ensure(!FNetDelegates::OnReceivedNetworkEncryptionToken.IsBound()))
100   Возвращает nullptr
102 Если (!ensure(!FNetDelegates::OnReceivedNetworkEncryptionAck.IsBound()))
104   Возвращает nullptr
106 Если (!ensure(!FNetDelegates::OnReceivedNetworkEncryptionFailure.IsBound()))
108   Возвращает nullptr
111 Если (!ensure(GConfig))
113   Возвращает nullptr
116 Если (!ensure(GEngine))
118   Возвращает nullptr
121 Объявляет — TSharedRef<FTestPrerequisitesImpl> Prerequisites = MakeShared<FTestPrerequisitesImpl>();
122 Записывает в ActiveTestPrerequisites значение Prerequisites
123 Возвращает Prerequisites
```

<a id="sym-559504"></a>

## BeaconUnitTest::Private::FTestPrerequisitesImpl::Get

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 126 · function

```
TSharedPtr<FTestPrerequisitesImpl> BeaconUnitTest::Private::FTestPrerequisitesImpl::Get()
```

Возвращает результат ActiveTestPrerequisites.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает ActiveTestPrerequisites.Pin()
```

<a id="sym-559505"></a>

## BeaconUnitTest::Private::FTestPrerequisitesImpl::GetActiveTestStats

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 131 · function

```
FTestStats * BeaconUnitTest::Private::FTestPrerequisitesImpl::GetActiveTestStats()
```

AST · строки 131–135

```
133 Объявляет — TSharedPtr<FTestPrerequisitesImpl> Prerequisites = ActiveTestPrerequisites.Pin();
134 Возвращает Prerequisites ? &Prerequisites->GetStats() : nullptr
```

<a id="sym-559506"></a>

## BeaconUnitTest::Private::FTestPrerequisitesImpl::GetActiveTestConfig

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 137 · function

```
const FTestConfig * BeaconUnitTest::Private::FTestPrerequisitesImpl::GetActiveTestConfig()
```

AST · строки 137–141

```
139 Объявляет — TSharedPtr<FTestPrerequisitesImpl> Prerequisites = ActiveTestPrerequisites.Pin();
140 Возвращает Prerequisites ? &Prerequisites->GetConfig() : nullptr
```

<a id="sym-559507"></a>

## BeaconUnitTest::Private::FTestPrerequisitesImpl::FTestPrerequisitesImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 143 · function

```
BeaconUnitTest::Private::FTestPrerequisitesImpl::FTestPrerequisitesImpl()
```

AST · строки 143–196

```
144 Инициализирует — : FTestPrerequisites()
147 Объявляет — FString InitError;
148 Записывает в SocketSubsystem значение MakeShared<FOnlineBeaconUnitTestSocketSubsystem>()
149 Вызывает ensure(SocketSubsystem->Init(InitError))
152 Записывает в World значение FAutomationEditorCommonUtils::CreateNewMap()
153 Вызывает World->InitializeActorsForPlay(FURL())
154 Если (World->GetWorldSettings())
156   Вызывает World->GetWorldSettings()->NotifyBeginPlay()
160 Вызывает BindNetEncryptionDelegates()
163 Записывает в NetworkFlushDelegateHandle значение FWorldDelegates::OnWorldTickEnd.AddRaw(this, &FTestPrerequisitesImpl::NetworkFlush)
165 Ветка препроцессора — #if !NO_LOGGING
167   Записывает в StoredLogBeaconVerbosity значение LogBeacon.GetVerbosity()
168   Вызывает LogBeacon.SetVerbosity(ELogVerbosity::NoLogging)
169   Записывает в StoredLogNetVerbosity значение LogNet.GetVerbosity()
170   Вызывает LogNet.SetVerbosity(ELogVerbosity::NoLogging)
174 Вызывает GConfig->GetString(TEXT("PacketHandlerComponents"), TEXT("EncryptionComponent"), StoredEncryptionComponentName, GEngineIni)
175 Вызывает GConfig->SetString(TEXT("PacketHandlerComponents"), TEXT("EncryptionComponent"), *Config.Encryption.NetDriverEncryptionComponentName, GEngineIni)
178 Объявляет — const bool bDefinitionExists = Algo::FindBy(GEngine->NetDriverDefinitions, BeaconUnitTest::NetDriverDefinitionName, [](const FNetDriverDefinition& Definition)->const FName& { return Definition.DefName; }) != nullptr;
179 Если (ensure(!bDefinitionExists))
181   Объявляет — FNetDriverDefinition TestBeaconNetdriverDefinition;
182   Записывает в TestBeaconNetdriverDefinition.DefName значение BeaconUnitTest::NetDriverDefinitionName
183   Записывает в TestBeaconNetdriverDefinition.DriverClassName значение FName(UOnlineBeaconUnitTestNetDriver::StaticClass()->GetPathName())
184   Вызывает GEngine->NetDriverDefinitions.Add(TestBeaconNetdriverDefinition)
188 Объявляет — const bool bIrisConfigExists = Algo::FindBy(GEngine->IrisNetDriverConfigs, BeaconUnitTest::NetDriverDefinitionName, [](const FIrisNetDriverConfig& IrisConfig)->const FName& { return IrisConfig.NetDriverDefinition; }) != nullptr;
189 Если (ensure(!bIrisConfigExists))
191   Объявляет — FIrisNetDriverConfig TestBeaconNetDriverIrisConfig;
192   Записывает в TestBeaconNetDriverIrisConfig.NetDriverDefinition значение BeaconUnitTest::NetDriverDefinitionName
193   Записывает в TestBeaconNetDriverIrisConfig.bCanUseIris значение true
194   Вызывает GEngine->IrisNetDriverConfigs.Add(TestBeaconNetDriverIrisConfig)
```

<a id="sym-559508"></a>

## BeaconUnitTest::Private::FTestPrerequisitesImpl::FTestPrerequisitesImpl::__anon6cb49e0d0102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 178 · function

```
const FName & BeaconUnitTest::Private::FTestPrerequisitesImpl::FTestPrerequisitesImpl::__anon6cb49e0d0102(const FNetDriverDefinition& Definition)
```

Лямбда AST · строки 178–178

```
178 Захват лямбды — []
178 Возвращает Definition.DefName
```

<a id="sym-559509"></a>

## BeaconUnitTest::Private::FTestPrerequisitesImpl::FTestPrerequisitesImpl::__anon6cb49e0d0202

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 188 · function

```
const FName & BeaconUnitTest::Private::FTestPrerequisitesImpl::FTestPrerequisitesImpl::__anon6cb49e0d0202(const FIrisNetDriverConfig& IrisConfig)
```

Лямбда AST · строки 188–188

```
188 Захват лямбды — []
188 Возвращает IrisConfig.NetDriverDefinition
```

<a id="sym-559510"></a>

## BeaconUnitTest::Private::FTestPrerequisitesImpl::~FTestPrerequisitesImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 198 · function

```
BeaconUnitTest::Private::FTestPrerequisitesImpl::~FTestPrerequisitesImpl()
```

AST · строки 198–223

```
200 Вызывает World->EndPlay(EEndPlayReason::EndPlayInEditor)
203 Вызывает GEngine->NetDriverDefinitions.SetNum(Algo::RemoveIf(GEngine->NetDriverDefinitions, [&](const FNetDriverDefinition& Definition) -> bool { return Definition.DefName == BeaconUnitTest::NetDriverDefinitionName; }))
206 Вызывает GEngine->IrisNetDriverConfigs.SetNum(Algo::RemoveIf(GEngine->IrisNetDriverConfigs, [&](const FIrisNetDriverConfig& IrisConfig) -> bool { return IrisConfig.NetDriverDefinition == BeaconUnitTest::NetDriverDefinitionName; }))
208 Вызывает FWorldDelegates::OnWorldTickEnd.Remove(NetworkFlushDelegateHandle)
209 Вызывает UnbindNetEncryptionDelegates()
210 Записывает в World значение nullptr
212 Ветка препроцессора — #if !NO_LOGGING
214   Вызывает LogBeacon.SetVerbosity(StoredLogBeaconVerbosity)
215   Вызывает LogNet.SetVerbosity(StoredLogNetVerbosity)
219 Вызывает GConfig->SetString(TEXT("PacketHandlerComponents"), TEXT("EncryptionComponent"), *StoredEncryptionComponentName, GEngineIni)
222 Вызывает SocketSubsystem->Shutdown()
```

<a id="sym-559511"></a>

## BeaconUnitTest::Private::FTestPrerequisitesImpl::~FTestPrerequisitesImpl::__anon6cb49e0d0302

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 203 · function

```
bool BeaconUnitTest::Private::FTestPrerequisitesImpl::~FTestPrerequisitesImpl::__anon6cb49e0d0302(const FNetDriverDefinition& Definition)
```

Лямбда AST · строки 203–203

```
203 Захват лямбды — [&]
203 Возвращает Definition.DefName == BeaconUnitTest::NetDriverDefinitionName
```

<a id="sym-559512"></a>

## BeaconUnitTest::Private::FTestPrerequisitesImpl::~FTestPrerequisitesImpl::__anon6cb49e0d0402

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 206 · function

```
bool BeaconUnitTest::Private::FTestPrerequisitesImpl::~FTestPrerequisitesImpl::__anon6cb49e0d0402(const FIrisNetDriverConfig& IrisConfig)
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — [&]
206 Возвращает IrisConfig.NetDriverDefinition == BeaconUnitTest::NetDriverDefinitionName
```

<a id="sym-559513"></a>

## BeaconUnitTest::Private::FTestPrerequisitesImpl::BindNetEncryptionDelegates

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 225 · function

```
void BeaconUnitTest::Private::FTestPrerequisitesImpl::BindNetEncryptionDelegates()
```

AST · строки 225–230

```
227 Вызывает FNetDelegates::OnReceivedNetworkEncryptionToken.BindRaw(this, &FTestPrerequisitesImpl::ReceivedNetworkEncryptionToken)
228 Вызывает FNetDelegates::OnReceivedNetworkEncryptionAck.BindRaw(this, &FTestPrerequisitesImpl::ReceivedNetworkEncryptionAck)
229 Вызывает FNetDelegates::OnReceivedNetworkEncryptionFailure.BindRaw(this, &FTestPrerequisitesImpl::ReceivedNetworkEncryptionFailure)
```

<a id="sym-559514"></a>

## BeaconUnitTest::Private::FTestPrerequisitesImpl::UnbindNetEncryptionDelegates

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 232 · function

```
void BeaconUnitTest::Private::FTestPrerequisitesImpl::UnbindNetEncryptionDelegates()
```

AST · строки 232–237

```
234 Вызывает FNetDelegates::OnReceivedNetworkEncryptionToken.Unbind()
235 Вызывает FNetDelegates::OnReceivedNetworkEncryptionAck.Unbind()
236 Вызывает FNetDelegates::OnReceivedNetworkEncryptionFailure.Unbind()
```

<a id="sym-559515"></a>

## BeaconUnitTest::Private::FTestPrerequisitesImpl::NetworkFlush

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 239 · function

```
void BeaconUnitTest::Private::FTestPrerequisitesImpl::NetworkFlush(UWorld *,ELevelTick,float)
```

Передаёт управление SocketSubsystem->FlushSendBuffers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает SocketSubsystem->FlushSendBuffers()
```

<a id="sym-559516"></a>

## BeaconUnitTest::Private::FTestPrerequisitesImpl::ReceivedNetworkEncryptionToken

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 244 · function

```
void BeaconUnitTest::Private::FTestPrerequisitesImpl::ReceivedNetworkEncryptionToken(const FString & EncryptionToken,const FOnEncryptionKeyResponse & Delegate)
```

AST · строки 244–266

```
246 Операция — ++Stats.Encryption.NetworkEncryptionToken.InvokeCount
248 Объявляет — FEncryptionKeyResponse Response;
249 Записывает в Response.Response значение Config.Encryption.Host.Response
250 Записывает в Response.ErrorMsg значение Config.Encryption.Host.ErrorMsg
251 Записывает в Response.EncryptionData значение Config.Encryption.Host.EncryptionData
253 Если (Config.Encryption.Host.bDelayDelegate)
255   Вызывает SetTimerForNextFrame(World, GFrameCounter, [this, Delegate, Response]() { ++Stats.Encryption.NetworkEncryptionToken.CallbackCount; Delegate.ExecuteIfBound(Response); })
261 Иначе
263   Операция — ++Stats.Encryption.NetworkEncryptionToken.CallbackCount
264   Вызывает Delegate.ExecuteIfBound(Response)
```

<a id="sym-559517"></a>

## BeaconUnitTest::Private::FTestPrerequisitesImpl::ReceivedNetworkEncryptionToken::__anon6cb49e0d0502

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 256 · function

```
BeaconUnitTest::Private::FTestPrerequisitesImpl::ReceivedNetworkEncryptionToken::__anon6cb49e0d0502()
```

Лямбда AST · строки 256–259

```
255 Захват лямбды — [this, Delegate, Response]
257 Операция — ++Stats.Encryption.NetworkEncryptionToken.CallbackCount
258 Вызывает Delegate.ExecuteIfBound(Response)
```

<a id="sym-559518"></a>

## BeaconUnitTest::Private::FTestPrerequisitesImpl::ReceivedNetworkEncryptionAck

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 268 · function

```
void BeaconUnitTest::Private::FTestPrerequisitesImpl::ReceivedNetworkEncryptionAck(const FOnEncryptionKeyResponse & Delegate)
```

AST · строки 268–290

```
270 Операция — ++Stats.Encryption.NetworkEncryptionAck.InvokeCount
272 Объявляет — FEncryptionKeyResponse Response;
273 Записывает в Response.Response значение Config.Encryption.Client.Response
274 Записывает в Response.ErrorMsg значение Config.Encryption.Client.ErrorMsg
275 Записывает в Response.EncryptionData значение Config.Encryption.Client.EncryptionData
277 Если (Config.Encryption.Client.bDelayDelegate)
279   Вызывает SetTimerForNextFrame(World, GFrameCounter, [this, Delegate, Response]() { ++Stats.Encryption.NetworkEncryptionAck.CallbackCount; Delegate.ExecuteIfBound(Response); })
285 Иначе
287   Операция — ++Stats.Encryption.NetworkEncryptionAck.CallbackCount
288   Вызывает Delegate.ExecuteIfBound(Response)
```

<a id="sym-559519"></a>

## BeaconUnitTest::Private::FTestPrerequisitesImpl::ReceivedNetworkEncryptionAck::__anon6cb49e0d0602

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 280 · function

```
BeaconUnitTest::Private::FTestPrerequisitesImpl::ReceivedNetworkEncryptionAck::__anon6cb49e0d0602()
```

Лямбда AST · строки 280–283

```
279 Захват лямбды — [this, Delegate, Response]
281 Операция — ++Stats.Encryption.NetworkEncryptionAck.CallbackCount
282 Вызывает Delegate.ExecuteIfBound(Response)
```

<a id="sym-559520"></a>

## BeaconUnitTest::Private::FTestPrerequisitesImpl::ReceivedNetworkEncryptionFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 292 · function

```
EEncryptionFailureAction BeaconUnitTest::Private::FTestPrerequisitesImpl::ReceivedNetworkEncryptionFailure(UNetConnection * Connection)
```

AST · строки 292–296

```
294 Операция — ++Stats.Encryption.NetworkEncryptionFailure.InvokeCount
295 Возвращает Config.Encryption.FailureAction
```

<a id="sym-559521"></a>

## BeaconUnitTest::Private::UnitTestGetBeaconHostMember

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 321 · function

```
ClassType::MemberType BeaconUnitTest::Private::UnitTestGetBeaconHostMember(ClassType)
```

AST · строки 321–324

```
323 Возвращает Member
```

<a id="sym-559522"></a>

## BeaconUnitTest::Private::UnitTestGetBeaconMember

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 347 · function

```
ClassType::MemberType BeaconUnitTest::Private::UnitTestGetBeaconMember(ClassType)
```

AST · строки 347–350

```
349 Возвращает Member
```

<a id="sym-559523"></a>

## BeaconUnitTest::FTestPrerequisites::GetActiveTestStats

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 372 · function

```
FTestStats * BeaconUnitTest::FTestPrerequisites::GetActiveTestStats()
```

Возвращает результат Private::FTestPrerequisitesImpl::GetActiveTestStats без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–375

```
374 Возвращает Private::FTestPrerequisitesImpl::GetActiveTestStats()
```

<a id="sym-559524"></a>

## BeaconUnitTest::FTestPrerequisites::GetActiveTestConfig

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 377 · function

```
const FTestConfig * BeaconUnitTest::FTestPrerequisites::GetActiveTestConfig()
```

Возвращает результат Private::FTestPrerequisitesImpl::GetActiveTestConfig без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает Private::FTestPrerequisitesImpl::GetActiveTestConfig()
```

<a id="sym-559525"></a>

## BeaconUnitTest::FTestPrerequisites::TryCreate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 382 · function

```
TSharedPtr<FTestPrerequisites> BeaconUnitTest::FTestPrerequisites::TryCreate()
```

Возвращает результат Private::FTestPrerequisitesImpl::TryCreate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает Private::FTestPrerequisitesImpl::TryCreate()
```

<a id="sym-559526"></a>

## BeaconUnitTest::SetSocketFlags

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 387 · function

```
bool BeaconUnitTest::SetSocketFlags(AOnlineBeacon * OnlineBeacon,ESocketFlags Flags)
```

AST с фрагментами · строки 387–405

```
389 Если (OnlineBeacon == nullptr)
391   Возвращает false
394 Объявляет — TObjectPtr<UNetDriver>& NetDriver = OnlineBeacon->*UnitTestGetBeaconMember(Private::FBeaconNetDriverTag());
395 Объявляет — UIpNetDriver* IpNetDriver = Cast<UIpNetDriver>(NetDriver.Get());
396 Объявляет — FSocketBeaconUnitTest* Socket = IpNetDriver ? reinterpret_cast<FSocketBeaconUnitTest*>(IpNetDriver->GetSocket()) : nullptr;
398 Если (Socket == nullptr)
400   Возвращает false
403 Вызывает Socket->SetUnitTestFlags(Flags)
404 Возвращает true
```

<a id="sym-559527"></a>

## BeaconUnitTest::SetTimeoutsEnabled

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 407 · function

```
bool BeaconUnitTest::SetTimeoutsEnabled(AOnlineBeacon * OnlineBeacon,bool bEnabled)
```

AST с фрагментами · строки 407–418

```
409 Если (OnlineBeacon == nullptr)
411   Возвращает false
414 Объявляет — TObjectPtr<UNetDriver>& NetDriver = OnlineBeacon->*UnitTestGetBeaconMember(Private::FBeaconNetDriverTag());
415 Записывает в NetDriver->bNoTimeouts значение bEnabled == false
417 Возвращает true
```

<a id="sym-559528"></a>

## BeaconUnitTest::ConfigureBeacon

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 420 · function

```
bool BeaconUnitTest::ConfigureBeacon(const FTestPrerequisites & Prerequisites,AOnlineBeacon * OnlineBeacon)
```

AST с фрагментами · строки 420–440

```
422 Если (OnlineBeacon == nullptr)
424   Возвращает false
427 Объявляет — const BeaconUnitTest::FTestConfig& TestConfig = Prerequisites.GetConfig();
430 Объявляет — FName& BeaconNetDriverDefinitionName = OnlineBeacon->*UnitTestGetBeaconMember(Private::FBeaconNetDriverDefinitionNameTag());
431 Записывает в BeaconNetDriverDefinitionName значение NetDriverDefinitionName
433 Если (AOnlineBeaconHost* BeaconHost = Cast<AOnlineBeaconHost>(OnlineBeacon))
435   Объявляет — bool& bAuthRequired = BeaconHost->*UnitTestGetBeaconHostMember(Private::FBeaconHostAuthRequiredTag());
436   Записывает в bAuthRequired значение TestConfig.Auth.bEnabled
439 Возвращает true
```

<a id="sym-559529"></a>

## BeaconUnitTest::ConfigureBeaconNetDriver

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 442 · function

```
bool BeaconUnitTest::ConfigureBeaconNetDriver(const FTestPrerequisites & Prerequisites,AOnlineBeacon * OnlineBeacon,TSharedPtr<FNetworkStats> * OutStats)
```

AST с фрагментами · строки 442–467

```
444 Если (OnlineBeacon == nullptr)
446   Возвращает false
449 Объявляет — TObjectPtr<UNetDriver>& NetDriver = OnlineBeacon->*UnitTestGetBeaconMember(Private::FBeaconNetDriverTag());
450 Если (NetDriver == nullptr)
452   Возвращает false
455 Объявляет — const BeaconUnitTest::FTestConfig TestConfig = Prerequisites.GetConfig();
456 Записывает в NetDriver->bNoTimeouts значение true
457 Записывает в NetDriver->InitialConnectTimeout значение TestConfig.NetDriver.InitialConnectTimeout
458 Записывает в NetDriver->ConnectionTimeout значение TestConfig.NetDriver.ConnectionTimeout
459 Записывает в NetDriver->KeepAliveTime значение TestConfig.NetDriver.ConnectionTimeout
461 Если (OutStats)
463   Записывает в *OutStats значение MakeShared<Private::FNetworkStatsImpl>(NetDriver)
466 Возвращает true
```

<a id="sym-559530"></a>

## BeaconUnitTest::InitClientForUser

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 469 · function

```
bool BeaconUnitTest::InitClientForUser(const FTestPrerequisites & Prerequisites,AOnlineBeaconClient * OnlineBeaconClient,const FUniqueNetIdRef & User)
```

AST · строки 469–491

```
471 Если (OnlineBeaconClient == nullptr)
473   Возвращает false
476 Объявляет — FURL URL;
477 Записывает в URL.Port значение Prerequisites.GetConfig().NetDriver.ServerListenPort
478 Если (!OnlineBeaconClient->InitClient(URL))
480   Возвращает false
483 Объявляет — UNetConnection* Connection = OnlineBeaconClient->GetNetConnection();
484 Если (Connection == nullptr)
486   Возвращает false
489 Записывает в Connection->PlayerId значение User
490 Возвращает true
```

<a id="sym-559531"></a>

## BeaconUnitTest::GetBeaconClientForUser

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 493 · function

```
AOnlineBeaconClient * BeaconUnitTest::GetBeaconClientForUser(AOnlineBeaconHostObject * OnlineBeaconHostObject,const FUniqueNetIdRef & User)
```

AST с фрагментами · строки 493–511

```
495 Если (OnlineBeaconHostObject == nullptr)
497   Возвращает nullptr
500 Если (!User->IsValid())
502   Возвращает nullptr
505 Объявляет — TArray<TObjectPtr<AOnlineBeaconClient>>& ClientActors = OnlineBeaconHostObject->*UnitTestGetBeaconHostMember(Private::FBeaconHostClientActorsTag());
506 Объявляет — TObjectPtr<AOnlineBeaconClient>* Result = Algo::FindByPredicate(ClientActors, [&User](const TObjectPtr<AOnlineBeaconClient>& BeaconClient){ return BeaconClient->GetUniqueId() == User; });
510 Возвращает Result ? Result->Get() : nullptr
```

<a id="sym-559532"></a>

## BeaconUnitTest::GetBeaconClientForUser::__anon6cb49e0d0702

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 506 · function

```
BeaconUnitTest::GetBeaconClientForUser::__anon6cb49e0d0702(const TObjectPtr<AOnlineBeaconClient>& BeaconClient)
```

Лямбда AST · строки 506–508

```
506 Захват лямбды — [&User]
507 Возвращает BeaconClient->GetUniqueId() == User
```

<a id="sym-559533"></a>

## BeaconUnitTest::TickOnce

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 513 · function

```
bool BeaconUnitTest::TickOnce(const FTestPrerequisites & Prerequisites,ETickFlags Flags)
```

AST · строки 513–529

```
515 Объявляет — UWorld* World = Prerequisites.GetWorld();
516 Если (World == nullptr)
518   Возвращает false
521 Если (EnumHasAllFlags(Flags, ETickFlags::SleepTickTime))
523   Вызывает FPlatformProcess::Sleep(Prerequisites.GetConfig().WorldTickRate)
525 Вызывает World->Tick(ELevelTick::LEVELTICK_All, Prerequisites.GetConfig().WorldTickRate)
526 Операция — ++GFrameCounter
528 Возвращает true
```

<a id="sym-559534"></a>

## BeaconUnitTest::TickUntilConnectionInitialized

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 531 · function

```
bool BeaconUnitTest::TickUntilConnectionInitialized(const FTestPrerequisites & Prerequisites,AOnlineBeaconClient * OnlineBeaconClient,ETickFlags Flags)
```

AST · строки 531–545

```
533 Если (OnlineBeaconClient == nullptr)
535   Возвращает false
538 Объявляет — TWeakObjectPtr<AOnlineBeaconClient> WeakOnlineBeaconClient = OnlineBeaconClient;
539 Возвращает TickUntil(Prerequisites, [WeakOnlineBeaconClient]() { AOnlineBeaconClient* OnlineBeaconClient = WeakOnlineBeaconClient.Get(); UNetConnection* BeaconConnection = OnlineBeaconClient ? OnlineBeaconClient->GetNetConnection() : nullptr; return BeaconConnection && BeaconConnection->Handler ? BeaconConnection->Handler->IsFullyInitialized() : false; }, Flags)
```

<a id="sym-559535"></a>

## BeaconUnitTest::TickUntilConnectionInitialized::__anon6cb49e0d0802

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 540 · function

```
BeaconUnitTest::TickUntilConnectionInitialized::__anon6cb49e0d0802()
```

Лямбда AST · строки 540–544

```
539 Захват лямбды — [WeakOnlineBeaconClient]
541 Объявляет — AOnlineBeaconClient* OnlineBeaconClient = WeakOnlineBeaconClient.Get();
542 Объявляет — UNetConnection* BeaconConnection = OnlineBeaconClient ? OnlineBeaconClient->GetNetConnection() : nullptr;
543 Возвращает BeaconConnection && BeaconConnection->Handler ? BeaconConnection->Handler->IsFullyInitialized() : false
```

<a id="sym-559536"></a>

## BeaconUnitTest::TickUntilControlMessageReceived

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 547 · function

```
bool BeaconUnitTest::TickUntilControlMessageReceived(const FTestPrerequisites & Prerequisites,const FNetworkStats & Stats,ETickFlags Flags)
```

AST · строки 547–553

```
549 Возвращает TickUntil(Prerequisites, [&Stats]() -> bool { return !Stats.ReceivedControlMessages.IsEmpty(); })
```

<a id="sym-559537"></a>

## BeaconUnitTest::TickUntilControlMessageReceived::__anon6cb49e0d0902

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 550 · function

```
bool BeaconUnitTest::TickUntilControlMessageReceived::__anon6cb49e0d0902()
```

Лямбда AST · строки 550–552

```
549 Захват лямбды — [&Stats]
551 Возвращает !Stats.ReceivedControlMessages.IsEmpty()
```

<a id="sym-559538"></a>

## BeaconUnitTest::TickUntilConnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 555 · function

```
bool BeaconUnitTest::TickUntilConnected(const FTestPrerequisites & Prerequisites,AOnlineBeaconClient * OnlineBeaconClient,ETickFlags Flags)
```

AST · строки 555–563

```
557 Объявляет — TWeakObjectPtr<AOnlineBeaconClient> WeakOnlineBeaconClient = OnlineBeaconClient;
558 Возвращает TickUntil(Prerequisites, [WeakOnlineBeaconClient]() { AOnlineBeaconClient* OnlineBeaconClient = WeakOnlineBeaconClient.Get(); return OnlineBeaconClient != nullptr && (OnlineBeaconClient->GetConnectionState() == EBeaconConnectionState::Open); }, Flags)
```

<a id="sym-559539"></a>

## BeaconUnitTest::TickUntilConnected::__anon6cb49e0d0a02

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 559 · function

```
BeaconUnitTest::TickUntilConnected::__anon6cb49e0d0a02()
```

Лямбда AST · строки 559–562

```
558 Захват лямбды — [WeakOnlineBeaconClient]
560 Объявляет — AOnlineBeaconClient* OnlineBeaconClient = WeakOnlineBeaconClient.Get();
561 Возвращает OnlineBeaconClient != nullptr && (OnlineBeaconClient->GetConnectionState() == EBeaconConnectionState::Open)
```

<a id="sym-559540"></a>

## BeaconUnitTest::TickUntilDisconnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 565 · function

```
bool BeaconUnitTest::TickUntilDisconnected(const FTestPrerequisites & Prerequisites,AOnlineBeaconClient * OnlineBeaconClient,ETickFlags Flags)
```

AST · строки 565–573

```
567 Объявляет — TWeakObjectPtr<AOnlineBeaconClient> WeakOnlineBeaconClient = OnlineBeaconClient;
568 Возвращает TickUntil(Prerequisites, [WeakOnlineBeaconClient]() { AOnlineBeaconClient* OnlineBeaconClient = WeakOnlineBeaconClient.Get(); return OnlineBeaconClient != nullptr && (OnlineBeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid || OnlineBeaconClient->GetConnectionState() == EBeaconConnectionState::Closed); }, Flags)
```

<a id="sym-559541"></a>

## BeaconUnitTest::TickUntilDisconnected::__anon6cb49e0d0b02

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 569 · function

```
BeaconUnitTest::TickUntilDisconnected::__anon6cb49e0d0b02()
```

Лямбда AST · строки 569–572

```
568 Захват лямбды — [WeakOnlineBeaconClient]
570 Объявляет — AOnlineBeaconClient* OnlineBeaconClient = WeakOnlineBeaconClient.Get();
571 Возвращает OnlineBeaconClient != nullptr && (OnlineBeaconClient->GetConnectionState() == EBeaconConnectionState::Invalid || OnlineBeaconClient->GetConnectionState() == EBeaconConnectionState::Closed)
```

<a id="sym-559542"></a>

## BeaconUnitTest::TickUntilTimeoutElapsed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 575 · function

```
bool BeaconUnitTest::TickUntilTimeoutElapsed(const FTestPrerequisites & Prerequisite,ETickFlags Flags)
```

AST · строки 575–585

```
577 Объявляет — const double StartTime = FPlatformTime::Seconds();
578 Объявляет — const double ExpireTime = StartTime + Prerequisite.GetConfig().NetDriver.InitialConnectTimeout;
581 Возвращает BeaconUnitTest::TickUntil(Prerequisite, [ExpireTime]() -> bool { return FPlatformTime::Seconds() > ExpireTime; }, BeaconUnitTest::ETickFlags::SleepTickTime)
```

<a id="sym-559543"></a>

## BeaconUnitTest::TickUntilTimeoutElapsed::__anon6cb49e0d0c02

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineBeaconUnitTestUtils.cpp, строка 582 · function

```
bool BeaconUnitTest::TickUntilTimeoutElapsed::__anon6cb49e0d0c02()
```

Лямбда AST · строки 582–584

```
581 Захват лямбды — [ExpireTime]
583 Возвращает FPlatformTime::Seconds() > ExpireTime
```

<a id="sym-559544"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineSubsystemUtilitiesTests.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(OSSUtilsTestLog,All,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-559545"></a>

## OSSUtilsTestHelper::GetUserInfo

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineSubsystemUtilitiesTests.cpp, строка 29 · function

```
bool OSSUtilsTestHelper::GetUserInfo(FString & OutUsername,FString & OutPassword)
```

AST · строки 29–44

```
31 Записывает в OutUsername значение TEXT( "" )
32 Записывает в OutPassword значение TEXT( "" )
34 Объявляет — const FString CommandLine( FCommandLine::Get() );
35 Вызывает FParse::Value( *CommandLine, TEXT( "OSSIDTESTUSER=" ), OutUsername )
36 Вызывает FParse::Value( *CommandLine, TEXT( "OSSIDTESTPSSWD=" ), OutPassword )
38 Если ( OutUsername.IsEmpty() || OutPassword.IsEmpty() )
40   Вызывает UE_LOGF( OSSUtilsTestLog, Error, "Missing test username and/or password." )
41   Возвращает false
43 Возвращает true
```

<a id="sym-559546"></a>

## OSSUtilsTestHelper::GetOSSNamesForTesting

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineSubsystemUtilitiesTests.cpp, строка 46 · function

```
void OSSUtilsTestHelper::GetOSSNamesForTesting(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands,const FString & PostTestName=TEXT (""))
```

AST · строки 46–71

```
48 Объявляет — TArray< FName > OSSList;
49 Вызывает OSSList.AddUnique(TEXT( "MCP" ) )
50 Вызывает OSSList.AddUnique(TEXT( "Null" ) )
51 Вызывает OSSList.AddUnique(TEXT( "Steam" ) )
52 Вызывает OSSList.AddUnique(TEXT( "Facebook" ) )
53 Вызывает OSSList.AddUnique(TEXT( "IOS" ) )
54 Вызывает OSSList.AddUnique(TEXT( "GooglePlay" ) )
55 Вызывает OSSList.AddUnique(TEXT( "Live" ) )
56 Вызывает OSSList.AddUnique(TEXT( "Thunderhead" ) )
57 Вызывает OSSList.AddUnique(TEXT( "Amazon" ) )
59 Перебор — for ( auto& OSSName : OSSList )
61   Если (IOnlineSubsystem::Get(OSSName))
63     Объявляет — FString PostName = FString::Printf( TEXT( ".%s" ), *PostTestName );
64     Объявляет — FString PrettyName = FString::Printf(TEXT( "%s%s" ), *OSSName.ToString(), PostTestName.IsEmpty() ? TEXT( "" ) : *PostName );
67     Вызывает OutBeautifiedNames.Add( PrettyName )
68     Вызывает OutTestCommands.Add( OSSName.ToString() )
```

<a id="sym-559547"></a>

## FTestIdentityInterfaceStruct::FTestIdentityInterfaceStruct

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineSubsystemUtilitiesTests.cpp, строка 91 · function

```
FTestIdentityInterfaceStruct::FTestIdentityInterfaceStruct(const FString & InUsername,const FString & InPassword,const FString & InAccountType,const FString & InSubsystem)
```

AST · строки 91–98

```
92 Инициализирует — : CurrentWorld( GEngine->GetWorld() ) , AccountCredentials( new FOnlineAccountCredentials( InAccountType, InUsername, InPassword ) ) , IdentityInterface( new FTestIdentityInterface( InSubsystem ) ) , bIsLogoutTest( false ) , TestStatus( OSSUtilsTestHelper::NotStarted )
97 Пустое тело функции.
```

<a id="sym-559548"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineSubsystemUtilitiesTests.cpp, строка 105 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FTestIdentityInterfaceLoginOut,FTestIdentityInterfaceStruct,TestStruct)
```

[Одноимённые определения макроса](macros.md#macro-418)

Комментарий исходника

```
Latent command used to run the login and logout tests.
@param TestStruct is the name of the struct that holds the test identity information.
```

<a id="sym-559549"></a>

## FTestIdentityInterfaceLoginOut::Update

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineSubsystemUtilitiesTests.cpp, строка 107 · function

```
bool FTestIdentityInterfaceLoginOut::Update()
```

AST · строки 107–132

```
109 Выбор ветви — switch ( TestStruct.TestStatus )
111   Ветка OSSUtilsTestHelper::NotStarted
112     Вызывает UE_LOGF( OSSUtilsTestLog, Log, "Starting the 'Login' or 'Logout' functional test." )
113     Записывает в TestStruct.TestStatus значение OSSUtilsTestHelper::BeginTest
114     Выходит из ближайшего цикла или switch — break;
115   Ветка OSSUtilsTestHelper::BeginTest
116     Вызывает UE_LOGF( OSSUtilsTestLog, Log, "Attempting to %ls.", TestStruct.bIsLogoutTest ? TEXT( "'Logout'" ) : TEXT( "'Login'" ) )
119     Вызывает TestStruct.IdentityInterface->Test( TestStruct.CurrentWorld, *TestStruct.AccountCredentials, TestStruct.bIsLogoutTest )
123     Записывает в TestStruct.TestStatus значение OSSUtilsTestHelper::PerformingTest
124     Выходит из ближайшего цикла или switch — break;
125   Ветка OSSUtilsTestHelper::PerformingTest
126     Если ( TestStruct.IdentityInterface->GetTestStatus() )
126       Возвращает true
127   Ветка default
128     Выходит из ближайшего цикла или switch — break;
131 Возвращает false
```

<a id="sym-559550"></a>

## FIdenitiyInterfacetFunctionalLoginLogoutTest::GetTests

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineSubsystemUtilitiesTests.cpp, строка 141 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FIdenitiyInterfacetFunctionalLoginLogoutTest,"System.OSS",EAutomationTestFlags::ClientContext|EAutomationTestFlags::StressFilter)void FIdenitiyInterfacetFunctionalLoginLogoutTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 141–147

```
143 Вызывает OSSUtilsTestHelper::GetOSSNamesForTesting( OutBeautifiedNames, OutTestCommands, TEXT("Functional Tests.Log in and then log out"))
```

<a id="sym-559551"></a>

## FIdenitiyInterfacetFunctionalLoginLogoutTest::RunTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineSubsystemUtilitiesTests.cpp, строка 149 · function

```
bool FIdenitiyInterfacetFunctionalLoginLogoutTest::RunTest(const FString & Parameters)
```

AST · строки 149–167

```
152 Объявляет — FString Username = TEXT( "" );
153 Объявляет — FString Password = TEXT( "" );
154 Если ( !OSSUtilsTestHelper::GetUserInfo( Username, Password ) )
154   Возвращает false
157 Объявляет — FTestIdentityInterfaceStruct LoginTestStruct( Username, Password, TEXT( "epic" ), Parameters );
158 Объявляет — FTestIdentityInterfaceStruct LogoutTestStruct( Username, Password, TEXT("epic"), Parameters );
159 Записывает в LogoutTestStruct.bIsLogoutTest значение true
162 Вызывает ADD_LATENT_AUTOMATION_COMMAND( FTestIdentityInterfaceLoginOut( LoginTestStruct ) )
164 Вызывает ADD_LATENT_AUTOMATION_COMMAND( FTestIdentityInterfaceLoginOut( LogoutTestStruct ) )
166 Возвращает true
```

<a id="sym-559552"></a>

## FTestIdentityInterfaceLogoutWhileNotLoggedIn::GetTests

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineSubsystemUtilitiesTests.cpp, строка 172 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FTestIdentityInterfaceLogoutWhileNotLoggedIn,"System.OSS",EAutomationTestFlags::ClientContext|EAutomationTestFlags::StressFilter)void FTestIdentityInterfaceLogoutWhileNotLoggedIn::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 172–178

```
174 Вызывает OSSUtilsTestHelper::GetOSSNamesForTesting( OutBeautifiedNames, OutTestCommands, TEXT( "Functional Tests.Logging out while not logged in" ) )
```

<a id="sym-559553"></a>

## FTestIdentityInterfaceLogoutWhileNotLoggedIn::RunTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/OnlineSubsystemUtilitiesTests.cpp, строка 180 · function

```
bool FTestIdentityInterfaceLogoutWhileNotLoggedIn::RunTest(const FString & Parameters)
```

AST · строки 180–201

```
183 Объявляет — FString Username = TEXT( "" );
184 Объявляет — FString Password = TEXT( "" );
185 Если ( !OSSUtilsTestHelper::GetUserInfo( Username, Password ) )
185   Возвращает false
187 Объявляет — FTestIdentityInterfaceStruct LogoutTestStruct( Username, Password, TEXT( "epic" ), Parameters );
188 Записывает в LogoutTestStruct.bIsLogoutTest значение true
191 Если ( LogoutTestStruct.IdentityInterface->IsTheUserLoggedIn() )
193   Вызывает AddError( TEXT( "Unable to test as the user is currently logged in." ) )
194   Возвращает false
198 Вызывает ADD_LATENT_AUTOMATION_COMMAND( FTestIdentityInterfaceLoginOut( LogoutTestStruct ) )
200 Возвращает true
```

<a id="sym-559554"></a>

## FTestAchievementsInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestAchievementsInterface.cpp, строка 18 · function

```
void FTestAchievementsInterface::Test(UWorld * InWorld)
```

AST · строки 18–41

```
20 Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("FTestAchievementsInterface::Test"))
22 Объявляет — IOnlineSubsystem* OnlineSub = Online::GetSubsystem(InWorld, FName(*SubsystemName));
23 Вызывает check(OnlineSub)
25 Если (OnlineSub->GetIdentityInterface().IsValid())
27   Записывает в UserId значение OnlineSub->GetIdentityInterface()->GetUniquePlayerId(0)
29   Записывает в OnlineAchievements значение OnlineSub->GetAchievementsInterface()
32 Если ( OnlineAchievements.IsValid() && UserId.IsValid() )
34   Вызывает ReadAchievements()
36 Иначе
38   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("TEST FAILED: OSS [%s] does not have a valid achievement interface or identity interface for this test to run."), *SubsystemName )
39   Операция — delete this
```

<a id="sym-559555"></a>

## FTestAchievementsInterface::ReadAchievements

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestAchievementsInterface.cpp, строка 44 · function

```
void FTestAchievementsInterface::ReadAchievements()
```

AST · строки 44–48

```
47 Вызывает OnlineAchievements->QueryAchievements( *UserId.Get(), FOnQueryAchievementsCompleteDelegate::CreateRaw( this, &FTestAchievementsInterface::OnQueryAchievementsComplete ) )
```

<a id="sym-559556"></a>

## FTestAchievementsInterface::OnQueryAchievementsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestAchievementsInterface.cpp, строка 51 · function

```
void FTestAchievementsInterface::OnQueryAchievementsComplete(const FUniqueNetId & PlayerId,const bool bWasSuccessful)
```

AST · строки 51–81

```
53 Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("FTestAchievementsInterface::OnQueryAchievementsComplete"))
55 Если (bWasSuccessful)
57   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("Loaded Achievements"))
59   Объявляет — TArray<FOnlineAchievement> PlayerAchievements;
60   Если (OnlineAchievements->GetCachedAchievements(*UserId.Get(), PlayerAchievements) != EOnlineCachedResult::Success || PlayerAchievements.Num() == 0)
62     Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("TEST FAILED: Either GetCachedAchievements() failed or number of achievements is 0"))
63     Операция — delete this
64     Завершает вызов без значения
67   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("Number of Achievements: %d"), PlayerAchievements.Num())
68   Цикл — for(int32 Idx = 0; Idx < PlayerAchievements.Num(); ++Idx)
70     Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT(" Achievement %d: %s"), Idx, *PlayerAchievements[ Idx ].ToDebugString())
73   Вызывает QueryAchievementDescriptions( PlayerId )
75 Иначе
78   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("TEST FAILED: Failed to Load Achievements"))
79   Операция — delete this
```

<a id="sym-559557"></a>

## FTestAchievementsInterface::QueryAchievementDescriptions

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestAchievementsInterface.cpp, строка 84 · function

```
void FTestAchievementsInterface::QueryAchievementDescriptions(const FUniqueNetId & PlayerId)
```

AST · строки 84–88

```
87 Вызывает OnlineAchievements->QueryAchievementDescriptions( PlayerId, FOnQueryAchievementsCompleteDelegate::CreateRaw( this, &FTestAchievementsInterface::OnQueryAchievementDescriptionsComplete ) )
```

<a id="sym-559558"></a>

## FTestAchievementsInterface::OnQueryAchievementDescriptionsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestAchievementsInterface.cpp, строка 91 · function

```
void FTestAchievementsInterface::OnQueryAchievementDescriptionsComplete(const FUniqueNetId & PlayerId,const bool bWasSuccessful)
```

AST · строки 91–129

```
93 Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("FTestAchievementsInterface::OnQueryAchievementDescriptionsComplete"))
95 Если (bWasSuccessful)
97   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("Loaded Achievement descriptions"))
99   Объявляет — TArray<FOnlineAchievement> PlayerAchievements;
100   Если (OnlineAchievements->GetCachedAchievements(*UserId.Get(), PlayerAchievements) != EOnlineCachedResult::Success || PlayerAchievements.Num() == 0)
102     Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("TEST FAILED: Either GetCachedAchievements() failed or number of achievements is 0"))
103     Операция — delete this
104     Завершает вызов без значения
107   Цикл — for(int32 Idx = 0; Idx < PlayerAchievements.Num(); ++Idx)
109     Объявляет — FOnlineAchievementDesc Desc;
110     Если (OnlineAchievements->GetCachedAchievementDescription(PlayerAchievements[ Idx ].Id, Desc) != EOnlineCachedResult::Success)
112       Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Failed to GetCachedAchievementDescription() for achievement '%s'"), *PlayerAchievements[ Idx ].Id )
115       Операция — delete this
116       Завершает вызов без значения
118     Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT(" Descriptor for achievement '%s': %s"), *PlayerAchievements[ Idx ].Id, *Desc.ToDebugString())
121   Вызывает WriteAchievements()
123 Иначе
126   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("TEST FAILED: Failed to Load Achievement descriptions"))
127   Операция — delete this
```

<a id="sym-559559"></a>

## FTestAchievementsInterface::WriteAchievements

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestAchievementsInterface.cpp, строка 132 · function

```
void FTestAchievementsInterface::WriteAchievements()
```

AST · строки 132–164

```
134 Записывает в WriteObject значение MakeShareable(new FOnlineAchievementsWrite())
135 Объявляет — FOnlineAchievementsWriteRef WriteObjectRef = WriteObject.ToSharedRef();
137 Объявляет — TArray<FOnlineAchievement> PlayerAchievements;
138 Если (OnlineAchievements->GetCachedAchievements(*UserId.Get(), PlayerAchievements) != EOnlineCachedResult::Success || PlayerAchievements.Num() == 0)
140   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("TEST FAILED: Either GetCachedAchievements() failed or number of achievements is 0"))
141   Операция — delete this
142   Завершает вызов без значения
145 Если (PlayerAchievements.Num() >= 3)
148   Вызывает WriteObject->SetFloatStat(PlayerAchievements[ 0 ].Id, 1.0f)
149   Вызывает WriteObject->SetFloatStat(PlayerAchievements[ PlayerAchievements.Num() - 1 ].Id, 50.0f)
150   Вызывает WriteObject->SetFloatStat(PlayerAchievements[ PlayerAchievements.Num() / 2 ].Id, 100.0f)
152 Иначе
155   Цикл — for (int32 IdxAch = 0; IdxAch < PlayerAchievements.Num(); ++IdxAch)
157     Вызывает WriteObject->SetFloatStat(PlayerAchievements[ IdxAch ].Id, 50.0f)
162 Записывает в OnAchievementUnlockedDelegateHandle значение OnlineAchievements->AddOnAchievementUnlockedDelegate_Handle( OnAchievementUnlockedDelegate )
163 Вызывает OnlineAchievements->WriteAchievements( *UserId.Get(), WriteObjectRef, OnAchievementsWrittenDelegate )
```

<a id="sym-559560"></a>

## FTestAchievementsInterface::OnAchievementsWritten

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestAchievementsInterface.cpp, строка 167 · function

```
void FTestAchievementsInterface::OnAchievementsWritten(const FUniqueNetId & PlayerId,bool bWasSuccessful)
```

AST · строки 167–199

```
169 Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("FTestAchievementsInterface::OnAchievementsWritten( bWasSuccessful = %s )"), bWasSuccessful ? TEXT("true") : TEXT("false"))
172 Вызывает OnlineAchievements->ClearOnAchievementUnlockedDelegate_Handle(OnAchievementUnlockedDelegateHandle)
174 Если (bWasSuccessful && WriteObject->WriteState == EOnlineAsyncTaskState::Done)
176   Ветка препроцессора — #if !UE_BUILD_SHIPPING
177     Вызывает OnlineAchievements->ResetAchievements(*UserId.Get())
180   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("TEST COMPLETED SUCCESSFULLY."))
182 Иначе
184   Если (WriteObject->WriteState != EOnlineAsyncTaskState::Done)
186     Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("TEST FAILED: WriteObject->WriteState is not in state %s, but instead %s"), EOnlineAsyncTaskState::ToString(EOnlineAsyncTaskState::Done), EOnlineAsyncTaskState::ToString(WriteObject->WriteState) )
192   Если (!bWasSuccessful)
194     Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("TEST FAILED: Write did not complete successfully") )
198 Операция — delete this
```

<a id="sym-559561"></a>

## FTestAchievementsInterface::OnAchievementsUnlocked

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestAchievementsInterface.cpp, строка 201 · function

```
void FTestAchievementsInterface::OnAchievementsUnlocked(const FUniqueNetId & PlayerId,const FString & AchievementId)
```

AST · строки 201–204

```
203 Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("Achievement Unlocked - %s"), *AchievementId)
```

<a id="sym-559562"></a>

## FTestAchievementsInterface::FTestAchievementsInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestAchievementsInterface.h, строка 39 · function

```
FTestAchievementsInterface::FTestAchievementsInterface()
```

AST · строки 39–42

```
40 Инициализирует — : SubsystemName()
41 Пустое тело функции.
```

<a id="sym-559563"></a>

## FTestAchievementsInterface::ReadAchievements

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestAchievementsInterface.h, строка 47 · prototype

```
void FTestAchievementsInterface::ReadAchievements()
```

[Разбор связанной реализации](symbols-0560.md#sym-559555)

Комментарий исходника

```
Test the OSS capacity to read achievements from a server
```

<a id="sym-559564"></a>

## FTestAchievementsInterface::OnQueryAchievementsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestAchievementsInterface.h, строка 55 · prototype

```
void FTestAchievementsInterface::OnQueryAchievementsComplete(const FUniqueNetId & PlayerId,const bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559556)

Комментарий исходника

```
Called when the read achievements request from the server is complete

@param PlayerId The player id who is responsible for this delegate being fired
@param bWasSuccessful true if the server responded successfully to the request
```

<a id="sym-559565"></a>

## FTestAchievementsInterface::QueryAchievementDescriptions

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestAchievementsInterface.h, строка 60 · prototype

```
void FTestAchievementsInterface::QueryAchievementDescriptions(const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0560.md#sym-559557)

Комментарий исходника

```
Test the OSS capacity to read achievement descriptions from a server
```

<a id="sym-559566"></a>

## FTestAchievementsInterface::OnQueryAchievementDescriptionsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestAchievementsInterface.h, строка 68 · prototype

```
void FTestAchievementsInterface::OnQueryAchievementDescriptionsComplete(const FUniqueNetId & PlayerId,const bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559558)

Комментарий исходника

```
Called when the read achievement descriptions request from the server is complete

@param PlayerId The player id who is responsible for this delegate being fired
@param bWasSuccessful true if the server responded successfully to the request
```

<a id="sym-559567"></a>

## FTestAchievementsInterface::WriteAchievements

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestAchievementsInterface.h, строка 73 · prototype

```
void FTestAchievementsInterface::WriteAchievements()
```

[Разбор связанной реализации](symbols-0560.md#sym-559559)

Комментарий исходника

```
Test the OSS capacity to write achievementsto the server. We will write one that completes an achievement
```

<a id="sym-559568"></a>

## FTestAchievementsInterface::OnAchievementsWritten

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestAchievementsInterface.h, строка 81 · prototype

```
void FTestAchievementsInterface::OnAchievementsWritten(const FUniqueNetId & PlayerId,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559560)

Комментарий исходника

```
Called when achievemnets have been written to the server.

@param PlayerId The player id who is responsible for this delegate being fired
@param bWasSuccessful true if the server responded successfully to the request
```

<a id="sym-559569"></a>

## FTestAchievementsInterface::OnAchievementsUnlocked

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestAchievementsInterface.h, строка 89 · prototype

```
void FTestAchievementsInterface::OnAchievementsUnlocked(const FUniqueNetId & PlayerId,const FString & AchievementId)
```

[Разбор связанной реализации](symbols-0560.md#sym-559561)

Комментарий исходника

```
Called when an achievement is unlocked on the server

@param PlayerId The player id who is responsible for this delegate being fired
@param AchievementId The achievement id of the achievement which has been unlocked
```

<a id="sym-559570"></a>

## FTestAchievementsInterface::FTestAchievementsInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestAchievementsInterface.h, строка 97 · function

```
FTestAchievementsInterface::FTestAchievementsInterface(const FString & InSubsystemName)
```

AST · строки 97–103

```
98 Инициализирует — : SubsystemName(InSubsystemName) , OnlineAchievements(NULL) , OnAchievementsWrittenDelegate( FOnAchievementsWrittenDelegate::CreateRaw(this, &FTestAchievementsInterface::OnAchievementsWritten)) , OnAchievementUnlockedDelegate(FOnAchievementUnlockedDelegate::CreateRaw(this, &FTestAchievementsInterface::OnAchievementsUnlocked))
102 Пустое тело функции.
```

<a id="sym-559571"></a>

## FTestAchievementsInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestAchievementsInterface.h, строка 108 · prototype

```
void FTestAchievementsInterface::Test(class UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0560.md#sym-559554)

Комментарий исходника

```
Kicks off all of the testing process
```

<a id="sym-559572"></a>

## FTestCloudInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.cpp, строка 9 · function

```
void FTestCloudInterface::Test(UWorld * InWorld)
```

AST · строки 9–52

```
11 Объявляет — IOnlineSubsystem* OnlineSub = Online::GetSubsystem(InWorld, FName(*Subsystem));
12 Вызывает check(OnlineSub)
14 Если (OnlineSub->GetIdentityInterface().IsValid())
16   Записывает в UserId значение OnlineSub->GetIdentityInterface()->GetUniquePlayerId(0)
18 Если (UserId.IsValid())
21   Записывает в UserCloud значение OnlineSub->GetUserCloudInterface()
22   Если (UserCloud.IsValid())
25     Записывает в EnumerationDelegate значение FOnEnumerateUserFilesCompleteDelegate::CreateRaw(this, &FTestCloudInterface::OnEnumerateUserFilesComplete)
26     Записывает в OnWriteUserCloudFileCompleteDelegate значение FOnWriteUserFileCompleteDelegate::CreateRaw(this, &FTestCloudInterface::OnWriteUserCloudFileComplete)
27     Записывает в OnWriteUserFileCanceledDelegate значение FOnWriteUserFileCanceledDelegate::CreateRaw(this, &FTestCloudInterface::OnCancelWriteUserCloudFileComplete)
28     Записывает в OnReadEnumeratedUserFilesCompleteDelegate значение FOnReadUserFileCompleteDelegate::CreateRaw(this, &FTestCloudInterface::OnReadEnumeratedUserFilesComplete)
29     Записывает в OnDeleteEnumeratedUserFilesCompleteDelegate значение FOnDeleteUserFileCompleteDelegate::CreateRaw(this, &FTestCloudInterface::OnDeleteEnumeratedUserFilesComplete)
31     Записывает в SharedCloud значение OnlineSub->GetSharedCloudInterface()
32     Если (SharedCloud.IsValid())
34       Записывает в OnWriteSharedCloudFileCompleteDelegate значение FOnWriteSharedFileCompleteDelegate::CreateRaw(this, &FTestCloudInterface::OnWriteSharedCloudFileComplete)
35       Записывает в OnReadEnumerateSharedFileCompleteDelegate значение FOnReadSharedFileCompleteDelegate::CreateRaw(this, &FTestCloudInterface::OnReadEnumeratedSharedFileCompleteDelegate)
38       Вызывает SharedCloud->GetDummySharedHandlesForTest(RandomSharedFileHandles)
41   Иначе
43     Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("Cloud test failed.  Cloud API not supported."))
44     Операция — delete this
47 Иначе
49   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("Cloud test failed.  No logged in user."))
50   Операция — delete this
```

<a id="sym-559573"></a>

## FTestCloudInterface::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.cpp, строка 54 · function

```
bool FTestCloudInterface::Tick(float DeltaTime)
```

AST · строки 54–129

```
56 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FTestCloudInterface_Tick)
58 Если (CurrentTestPhase != LastTestPhase)
60   Если (!bOverallSuccess)
62     Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Testing failed in phase %d"), EnumToUnderlyingType(LastTestPhase))
63     Записывает в CurrentTestPhase значение EUserCloudTestPhase::End
65   Если (!SharedCloud.IsValid() && CurrentTestPhase > EUserCloudTestPhase::CancelWritingFiles)
68     Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Skipping shared cloud tests"))
69     Записывает в CurrentTestPhase значение EUserCloudTestPhase::End
72   Выбор ветви — switch(CurrentTestPhase)
74     Ветка EUserCloudTestPhase::EnumerateFiles
76       Вызывает EnumerateUserFiles()
77       Выходит из ближайшего цикла или switch — break;
78     Ветка EUserCloudTestPhase::WriteFiles
81       Записывает в OnWriteUserCloudFileCompleteDelegateHandle значение WriteNUserCloudFiles(*UserId, FString(TEXT("UserCloud.bin")), 15, false, OnWriteUserCloudFileCompleteDelegate)
82       Выходит из ближайшего цикла или switch — break;
83     Ветка EUserCloudTestPhase::ReadFiles
85       Записывает в OnReadEnumeratedUserFilesCompleteDelegateHandle значение ReadEnumeratedUserFiles(OnReadEnumeratedUserFilesCompleteDelegate)
86       Выходит из ближайшего цикла или switch — break;
87     Ветка EUserCloudTestPhase::DeleteFilesLocally
90       Записывает в OnDeleteEnumeratedUserFilesCompleteDelegateHandle значение DeleteEnumeratedUserFiles(false, true, OnDeleteEnumeratedUserFilesCompleteDelegate)
91       Выходит из ближайшего цикла или switch — break;
92     Ветка EUserCloudTestPhase::DeleteFilesInCloud
94       Записывает в OnDeleteEnumeratedUserFilesCompleteDelegateHandle значение DeleteEnumeratedUserFiles(true, false, OnDeleteEnumeratedUserFilesCompleteDelegate)
95       Выходит из ближайшего цикла или switch — break;
96     Ветка EUserCloudTestPhase::CancelWritingFiles
97       Записывает в OnWriteUserCloudFileCompleteDelegateHandle значение WriteNUserCloudFiles(*UserId, FString(TEXT("UserCloud.bin")), 5, true, OnWriteUserCloudFileCompleteDelegate)
98       Записывает в OnWriteUserFileCanceledDelegateHandle значение CancelWriteNUserCloudFiles(*UserId, FString(TEXT("UserCloud.bin")), 5, OnWriteUserFileCanceledDelegate)
99       Выходит из ближайшего цикла или switch — break;
100     Ветка EUserCloudTestPhase::WriteSharedFiles
102       Записывает в OnWriteSharedCloudFileCompleteDelegateHandle значение WriteNSharedCloudFiles(*UserId, FString(TEXT("SharedCloud.bin")), 15, OnWriteSharedCloudFileCompleteDelegate)
103       Выходит из ближайшего цикла или switch — break;
104     Ветка EUserCloudTestPhase::ReadSharedFiles
106       Записывает в OnReadEnumerateSharedFileCompleteDelegateHandle значение ReadEnumeratedSharedFiles(false, OnReadEnumerateSharedFileCompleteDelegate)
107       Выходит из ближайшего цикла или switch — break;
108     Ветка EUserCloudTestPhase::DeleteSharedFilesInCloud
110       Записывает в OnDeleteEnumeratedUserFilesCompleteDelegateHandle значение DeleteEnumeratedUserFiles(true, false, OnDeleteEnumeratedUserFilesCompleteDelegate)
111       Выходит из ближайшего цикла или switch — break;
112     Ветка EUserCloudTestPhase::ReadRandomSharedFiles
114       Записывает в OnReadEnumerateSharedFileCompleteDelegateHandle значение ReadEnumeratedSharedFiles(true, OnReadEnumerateSharedFileCompleteDelegate)
115       Выходит из ближайшего цикла или switch — break;
116     Ветка EUserCloudTestPhase::DeleteSharedFilesTotally
118       Записывает в OnDeleteEnumeratedUserFilesCompleteDelegateHandle значение DeleteEnumeratedUserFiles(true, true, OnDeleteEnumeratedUserFilesCompleteDelegate)
119       Выходит из ближайшего цикла или switch — break;
120     Ветка EUserCloudTestPhase::End
121       Записывает в bOverallSuccess значение bOverallSuccess && Cleanup()
122       Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("TESTING COMPLETE Success:%s!"), bOverallSuccess ? TEXT("true") : TEXT("false"))
123       Операция — delete this
124       Возвращает false
126   Записывает в LastTestPhase значение CurrentTestPhase
128 Возвращает true
```

<a id="sym-559574"></a>

## FTestCloudInterface::Cleanup

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.cpp, строка 131 · function

```
bool FTestCloudInterface::Cleanup()
```

AST · строки 131–148

```
133 Объявляет — bool bSuccess = true;
134 Если (UserCloud.IsValid() && !UserCloud->ClearFiles(*UserId))
137   Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Failed to cleanup user files"))
138   Записывает в bSuccess значение false
140 Если (SharedCloud.IsValid() && !SharedCloud->ClearSharedFiles())
143   Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Failed to cleanup shared files"))
144   Записывает в bSuccess значение false
147 Возвращает bSuccess
```

<a id="sym-559575"></a>

## FTestCloudInterface::EnumerateUserFiles

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.cpp, строка 150 · function

```
void FTestCloudInterface::EnumerateUserFiles()
```

AST · строки 150–154

```
152 Записывает в EnumerationDelegateHandle значение UserCloud->AddOnEnumerateUserFilesCompleteDelegate_Handle(EnumerationDelegate)
153 Вызывает UserCloud->EnumerateUserFiles(*UserId)
```

<a id="sym-559576"></a>

## FTestCloudInterface::OnEnumerateUserFilesComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.cpp, строка 156 · function

```
void FTestCloudInterface::OnEnumerateUserFilesComplete(bool bWasSuccessful,const FUniqueNetId & InUserId)
```

AST · строки 156–174

```
158 Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("------------------------------------------------"))
159 Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("OnEnumerateUserFilesComplete Success:%d UserId:%s"), bWasSuccessful, *InUserId.ToDebugString())
160 Записывает в bOverallSuccess значение bOverallSuccess && bWasSuccessful
162 Объявляет — TArray<FCloudFileHeader> UserFiles;
163 Вызывает UserCloud->GetUserFileList(InUserId, UserFiles)
164 Вызывает UserCloud->ClearOnEnumerateUserFilesCompleteDelegate_Handle(EnumerationDelegateHandle)
166 Цикл — for (int32 Idx=0; Idx<UserFiles.Num(); Idx++)
168   Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("\t%d FileName:%s DLName:%s Hash:%s Size:%d"), Idx, *UserFiles[Idx].FileName, *UserFiles[Idx].DLName, *UserFiles[Idx].Hash, UserFiles[Idx].FileSize)
173 Операция — CurrentTestPhase++
```

<a id="sym-559577"></a>

## FTestCloudInterface::WriteRandomFile

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.cpp, строка 176 · function

```
void FTestCloudInterface::WriteRandomFile(TArray<uint8> & Buffer,int32 Size)
```

AST · строки 176–184

```
178 Вызывает Buffer.Empty(Size)
179 Вызывает Buffer.AddUninitialized(Size)
180 Цикл — for (int32 i=0; i<Size; i++)
182   Записывает в Buffer[i] значение i % 255
```

<a id="sym-559578"></a>

## FTestCloudInterface::WriteNUserCloudFiles

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.cpp, строка 186 · function

```
FDelegateHandle FTestCloudInterface::WriteNUserCloudFiles(const FUniqueNetId & InUserId,const FString & FileNameBase,int32 FileCount,bool bCancelWrite,FOnWriteUserFileCompleteDelegate & Delegate)
```

AST · строки 186–206

```
188 Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("------------------------------------------------"))
189 Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Writing %d files to the cloud for user %s. bCancelWrite=%s"), FileCount, *InUserId.ToDebugString(), *LexToString(bCancelWrite))
191 Записывает в WriteUserCloudFileCount значение FileCount
192 Объявляет — FDelegateHandle Result = UserCloud->AddOnWriteUserFileCompleteDelegate_Handle(Delegate);
194 Объявляет — TArray<uint8> DummyData;
195 Цикл — for (int32 FileIdx=0; FileIdx<FileCount; FileIdx++)
199   Вызывает WriteRandomFile(DummyData, FMath::TruncToInt(FMath::FRandRange(256.f, 1024.f)))
200   Вызывает UserCloud->WriteUserFile(InUserId, FString::Printf(TEXT("%s%d.%s"), *FPaths::GetBaseFilename(FileNameBase), FileIdx, *FPaths::GetExtension(FileNameBase)), DummyData)
203 Записывает в bIsFailureExpected значение bCancelWrite
205 Возвращает Result
```

<a id="sym-559579"></a>

## FTestCloudInterface::WriteNSharedCloudFiles

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.cpp, строка 208 · function

```
FDelegateHandle FTestCloudInterface::WriteNSharedCloudFiles(const FUniqueNetId & InUserId,const FString & FileNameBase,int32 FileCount,FOnWriteSharedFileCompleteDelegate & Delegate)
```

AST · строки 208–226

```
210 Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("------------------------------------------------"))
211 Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Writing %d files to the cloud and sharing for user %s"), FileCount, *InUserId.ToDebugString())
213 Объявляет — FString FileName(FileNameBase);
215 Записывает в WriteSharedCloudFileCount значение FileCount
216 Объявляет — FDelegateHandle Result = SharedCloud->AddOnWriteSharedFileCompleteDelegate_Handle(Delegate);
218 Объявляет — TArray<uint8> DummyData;
219 Цикл — for (int32 FileIdx=0; FileIdx<FileCount; FileIdx++)
221   Вызывает WriteRandomFile(DummyData, FMath::TruncToInt(FMath::FRandRange(1024.f, 100*1024.f)))
222   Вызывает SharedCloud->WriteSharedFile(InUserId, FString::Printf(TEXT("%s%d.%s"), *FPaths::GetBaseFilename(FileName), FileIdx, *FPaths::GetExtension(FileName)), DummyData)
225 Возвращает Result
```

<a id="sym-559580"></a>

## FTestCloudInterface::OnWriteUserCloudFileComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.cpp, строка 228 · function

```
void FTestCloudInterface::OnWriteUserCloudFileComplete(bool bWasSuccessful,const FUniqueNetId & InUserId,const FString & FileName)
```

AST · строки 228–245

```
230 Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Write user file complete Success:%d UserId:%s FileName:%s"), bWasSuccessful, *InUserId.ToDebugString(), *FileName)
232 Записывает в bOverallSuccess значение bOverallSuccess && (bWasSuccessful || bIsFailureExpected)
234 Объявляет — static int32 NumWrittenCount = 0;
235 Операция — NumWrittenCount++
236 Если (NumWrittenCount == WriteUserCloudFileCount)
238   Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Write %d User Files Complete!"), NumWrittenCount)
239   Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("------------------------------------------------"))
240   Вызывает UserCloud->ClearOnWriteUserFileCompleteDelegate_Handle(OnWriteUserCloudFileCompleteDelegateHandle)
241   Записывает в NumWrittenCount значение 0
242   Записывает в bIsFailureExpected значение false
243   Вызывает EnumerateUserFiles()
```

<a id="sym-559581"></a>

## FTestCloudInterface::CancelWriteNUserCloudFiles

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.cpp, строка 247 · function

```
FDelegateHandle FTestCloudInterface::CancelWriteNUserCloudFiles(const FUniqueNetId & InUserId,const FString & FileNameBase,int32 FileCount,FOnWriteUserFileCanceledDelegate & Delegate)
```

AST · строки 247–261

```
249 Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("------------------------------------------------"))
250 Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Cancelling %d write operations for user %s"), FileCount, *InUserId.ToDebugString())
252 Записывает в WriteUserFileCanceledCount значение FileCount
253 Объявляет — FDelegateHandle Result = UserCloud->AddOnWriteUserFileCanceledDelegate_Handle(Delegate);
255 Цикл — for (int32 FileIdx = 0; FileIdx < FileCount; FileIdx++)
257   Вызывает UserCloud->CancelWriteUserFile(InUserId, FString::Printf(TEXT("%s%d.%s"), *FPaths::GetBaseFilename(FileNameBase), FileIdx, *FPaths::GetExtension(FileNameBase)))
260 Возвращает Result
```

<a id="sym-559582"></a>

## FTestCloudInterface::OnCancelWriteUserCloudFileComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.cpp, строка 263 · function

```
void FTestCloudInterface::OnCancelWriteUserCloudFileComplete(bool bWasSuccessful,const FUniqueNetId & InUserId,const FString & FileName)
```

AST · строки 263–279

```
265 Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Cancellation of user file writing complete Success:%d UserId:%s FileName:%s"), bWasSuccessful, *InUserId.ToDebugString(), *FileName)
267 Записывает в bOverallSuccess значение bOverallSuccess && bWasSuccessful
269 Объявляет — static int32 NumCancelledWriteCount = 0;
270 Операция — NumCancelledWriteCount++
271 Если (NumCancelledWriteCount == WriteUserFileCanceledCount)
273   Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Cancel %d User File Writings Complete!"), NumCancelledWriteCount)
274   Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("------------------------------------------------"))
275   Вызывает UserCloud->ClearOnWriteUserFileCanceledDelegate_Handle(OnWriteUserFileCanceledDelegateHandle)
276   Записывает в NumCancelledWriteCount значение 0
```

<a id="sym-559583"></a>

## FTestCloudInterface::ReadEnumeratedUserFiles

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.cpp, строка 281 · function

```
FDelegateHandle FTestCloudInterface::ReadEnumeratedUserFiles(FOnReadUserFileCompleteDelegate & Delegate)
```

AST · строки 281–307

```
283 Объявляет — TArray<FCloudFileHeader> UserFiles;
284 Вызывает UserCloud->GetUserFileList(*UserId, UserFiles)
286 Записывает в ReadUserFileCount значение UserFiles.Num()
288 Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("------------------------------------------------"))
289 Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Reading %d enumerated files for user %s"), ReadUserFileCount, *UserId->ToDebugString())
291 Объявляет — FDelegateHandle Result;
292 Если (ReadUserFileCount > 0)
294   Записывает в Result значение UserCloud->AddOnReadUserFileCompleteDelegate_Handle(Delegate)
295   Цикл — for (int32 Idx=0; Idx < ReadUserFileCount; Idx++)
297     Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("\tFileName:%s Size:%d"), *UserFiles[Idx].FileName, UserFiles[Idx].FileSize)
298     Вызывает UserCloud->ReadUserFile(*UserId, UserFiles[Idx].FileName)
301 Иначе
303   Вызывает EnumerateUserFiles()
306 Возвращает Result
```

<a id="sym-559584"></a>

## FTestCloudInterface::OnReadEnumeratedUserFilesComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.cpp, строка 309 · function

```
void FTestCloudInterface::OnReadEnumeratedUserFilesComplete(bool bWasSuccessful,const FUniqueNetId & InUserId,const FString & FileName)
```

AST · строки 309–334

```
311 Объявляет — int32 FileSize = 0;
312 Объявляет — char *buffer = NULL;
313 Если (bWasSuccessful)
315   Объявляет — TArray<uint8> FileContents;
316   Записывает в bWasSuccessful значение UserCloud->GetFileContents(InUserId, FileName, FileContents)
317   Записывает в FileSize значение FileContents.Num()
318   Записывает в buffer значение (char *) FileContents.GetData()
321 Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Read user file complete Success:%d UserId:%s FileName:%s Size:%d"), bWasSuccessful, *InUserId.ToDebugString(), *FileName, FileSize)
322 Записывает в bOverallSuccess значение bOverallSuccess && bWasSuccessful
324 Объявляет — static int32 NumReadCount = 0;
325 Операция — NumReadCount++
326 Если (NumReadCount == ReadUserFileCount)
328   Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Read %d User Files Complete!"), NumReadCount)
329   Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("------------------------------------------------"))
330   Вызывает UserCloud->ClearOnReadUserFileCompleteDelegate_Handle(OnReadEnumeratedUserFilesCompleteDelegateHandle)
331   Записывает в NumReadCount значение 0
332   Вызывает EnumerateUserFiles()
```

<a id="sym-559585"></a>

## FTestCloudInterface::DeleteEnumeratedUserFiles

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.cpp, строка 336 · function

```
FDelegateHandle FTestCloudInterface::DeleteEnumeratedUserFiles(bool bCloudDelete,bool bLocalDelete,FOnDeleteUserFileCompleteDelegate & Delegate)
```

AST · строки 336–361

```
338 Объявляет — TArray<FCloudFileHeader> UserFiles;
339 Вызывает UserCloud->GetUserFileList(*UserId, UserFiles)
341 Записывает в DeleteUserFileCount значение UserFiles.Num()
343 Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("------------------------------------------------"))
344 Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Deleting %d files from the cloud for user %s CLOUD: %s LOCAL: %s"), DeleteUserFileCount, *UserId->ToDebugString(), bCloudDelete ? TEXT("true") : TEXT("false"), bLocalDelete ? TEXT("true") : TEXT("false"))
345 Объявляет — FDelegateHandle Result;
346 Если (DeleteUserFileCount > 0)
348   Записывает в Result значение UserCloud->AddOnDeleteUserFileCompleteDelegate_Handle(Delegate)
349   Цикл — for (int32 Idx=0; Idx < DeleteUserFileCount; Idx++)
351     Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("\tFileName:%s Size:%d"), *UserFiles[Idx].FileName, UserFiles[Idx].FileSize)
352     Вызывает UserCloud->DeleteUserFile(*UserId, UserFiles[Idx].FileName, bCloudDelete, bLocalDelete)
355 Иначе
357   Вызывает EnumerateUserFiles()
360 Возвращает Result
```

<a id="sym-559586"></a>

## FTestCloudInterface::OnDeleteEnumeratedUserFilesComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.cpp, строка 363 · function

```
void FTestCloudInterface::OnDeleteEnumeratedUserFilesComplete(bool bWasSuccessful,const FUniqueNetId & InUserId,const FString & FileName)
```

AST · строки 363–378

```
365 Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Delete user file complete Success:%d UserId:%s FileName:%s"), bWasSuccessful, *InUserId.ToDebugString(), *FileName)
366 Записывает в bOverallSuccess значение bOverallSuccess && bWasSuccessful
368 Объявляет — static int32 NumDeletedCount = 0;
369 Операция — NumDeletedCount++
370 Если (NumDeletedCount == DeleteUserFileCount)
372   Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Delete %d User Files Complete!"), NumDeletedCount)
373   Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("------------------------------------------------"))
374   Вызывает UserCloud->ClearOnDeleteUserFileCompleteDelegate_Handle(OnDeleteEnumeratedUserFilesCompleteDelegateHandle)
375   Записывает в NumDeletedCount значение 0
376   Вызывает EnumerateUserFiles()
```

<a id="sym-559587"></a>

## FTestCloudInterface::OnWriteSharedCloudFileComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.cpp, строка 380 · function

```
void FTestCloudInterface::OnWriteSharedCloudFileComplete(bool bWasSuccessful,const FUniqueNetId & InUserId,const FString & FileName,const TSharedRef<FSharedContentHandle> & SharedHandle)
```

AST · строки 380–398

```
382 Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Write shared file complete Success:%d UserId:%s FileName:%s SharedHandle:%s"), bWasSuccessful, *InUserId.ToDebugString(), *FileName, *SharedHandle->ToDebugString())
383 Записывает в bOverallSuccess значение bOverallSuccess && bWasSuccessful
385 Вызывает CloudFileHandles.Add(SharedHandle)
387 Объявляет — static int32 NumWrittenCount = 0;
388 Операция — NumWrittenCount++
389 Если (NumWrittenCount == WriteSharedCloudFileCount)
391   Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Write %d Shared Files Complete!"), NumWrittenCount)
392   Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("------------------------------------------------"))
393   Вызывает SharedCloud->ClearOnWriteSharedFileCompleteDelegate_Handle(OnWriteSharedCloudFileCompleteDelegateHandle)
394   Записывает в NumWrittenCount значение 0
396   Вызывает EnumerateUserFiles()
```

<a id="sym-559588"></a>

## FTestCloudInterface::ReadEnumeratedSharedFiles

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.cpp, строка 400 · function

```
FDelegateHandle FTestCloudInterface::ReadEnumeratedSharedFiles(bool bUseRandom,FOnReadSharedFileCompleteDelegate & Delegate)
```

AST · строки 400–438

```
402 Если (bUseRandom)
404   Записывает в ReadSharedFileCount значение RandomSharedFileHandles.Num()
406 Иначе
408   Записывает в ReadSharedFileCount значение CloudFileHandles.Num()
411 Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("------------------------------------------------"))
412 Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Reading %d enumerated shared files"), ReadSharedFileCount)
414 Объявляет — FDelegateHandle Result;
415 Если (ReadSharedFileCount > 0)
417   Записывает в Result значение SharedCloud->AddOnReadSharedFileCompleteDelegate_Handle(Delegate)
418   Цикл — for (int32 Idx=0; Idx < ReadSharedFileCount; Idx++)
420     Если (bUseRandom)
422       Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("\tHandle:%s"), *RandomSharedFileHandles[Idx]->ToDebugString())
423       Вызывает SharedCloud->ReadSharedFile(*RandomSharedFileHandles[Idx])
425     Иначе
427       Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("\tHandle:%s"), *CloudFileHandles[Idx]->ToDebugString())
428       Вызывает SharedCloud->ReadSharedFile(*CloudFileHandles[Idx])
432 Иначе
434   Вызывает EnumerateUserFiles()
437 Возвращает Result
```

<a id="sym-559589"></a>

## FTestCloudInterface::OnReadEnumeratedSharedFileCompleteDelegate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.cpp, строка 440 · function

```
void FTestCloudInterface::OnReadEnumeratedSharedFileCompleteDelegate(bool bWasSuccessful,const FSharedContentHandle & SharedHandle)
```

AST · строки 440–455

```
442 Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Read shared file complete Success:%d SharedHandle:%s"), bWasSuccessful, *SharedHandle.ToDebugString())
443 Записывает в bOverallSuccess значение bOverallSuccess && bWasSuccessful
445 Объявляет — static int32 NumReadCount = 0;
446 Операция — NumReadCount++
447 Если (NumReadCount == ReadSharedFileCount)
449   Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Read %d Shared Files Complete!"), NumReadCount)
450   Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("------------------------------------------------"))
451   Вызывает SharedCloud->ClearOnReadSharedFileCompleteDelegate_Handle(OnReadEnumerateSharedFileCompleteDelegateHandle)
452   Записывает в NumReadCount значение 0
453   Вызывает EnumerateUserFiles()
```

<a id="sym-559590"></a>

## operator ++

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 86 · function

```
EUserCloudTestPhase & operator ++(EUserCloudTestPhase & TestPhase)
```

Границы Ctags · строки 86–91

```
87 Объявляет — const int TestPhaseInt = int(TestPhase) + 1;
88 Объявляет — const int EndPhaseInt = int(EUserCloudTestPhase::End);
89 Записывает в TestPhase значение EUserCloudTestPhase((TestPhaseInt > EndPhaseInt) ? EndPhaseInt : TestPhaseInt)
90 Возвращает TestPhase
```

<a id="sym-559591"></a>

## operator ++

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 93 · function

```
EUserCloudTestPhase operator ++(EUserCloudTestPhase & TestPhase,int)
```

AST · строки 93–97

```
94 Объявляет — const EUserCloudTestPhase Result = TestPhase;
95 Операция — ++TestPhase
96 Возвращает Result
```

<a id="sym-559592"></a>

## FTestCloudInterface::WriteRandomFile

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 109 · prototype

```
void FTestCloudInterface::WriteRandomFile(TArray<uint8> & Buffer,int32 Size)
```

[Разбор связанной реализации](symbols-0560.md#sym-559577)

Комментарий исходника

```
Fill a buffer with random data of a given file size
@param Buffer buffer to fill
@param Size size to allocate to the buffer
```

<a id="sym-559593"></a>

## FTestCloudInterface::EnumerateUserFiles

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 114 · prototype

```
void FTestCloudInterface::EnumerateUserFiles()
```

[Разбор связанной реализации](symbols-0560.md#sym-559575)

Комментарий исходника

```
Enumerate all files in the cloud for the logged in user
```

<a id="sym-559594"></a>

## FTestCloudInterface::WriteNUserCloudFiles

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 123 · prototype

```
FDelegateHandle FTestCloudInterface::WriteNUserCloudFiles(const FUniqueNetId & UserId,const FString & FileNameBase,int32 FileCount,bool bCancelWrite,FOnWriteUserFileCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0560.md#sym-559578)

Комментарий исходника

```
Write out files marked for the cloud for the given user
@param UserId user to write cloud files for
@param FileNameBase filename to derive generated files from (appends 0-FileCount)
@param FileCount number of files to write out
@param Delegate delegate to trigger for each file written
```

<a id="sym-559595"></a>

## FTestCloudInterface::WriteNSharedCloudFiles

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 132 · prototype

```
FDelegateHandle FTestCloudInterface::WriteNSharedCloudFiles(const FUniqueNetId & UserId,const FString & FileNameBase,int32 FileCount,FOnWriteSharedFileCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0560.md#sym-559579)

Комментарий исходника

```
Write out files marked for the cloud (and shared) for the given user
@param UserId user to write cloud files for
@param FileNameBase filename to derive generated files from (appends 0-FileCount)
@param FileCount number of files to write out
@param Delegate delegate to trigger for each file written
```

<a id="sym-559596"></a>

## FTestCloudInterface::CancelWriteNUserCloudFiles

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 141 · prototype

```
FDelegateHandle FTestCloudInterface::CancelWriteNUserCloudFiles(const FUniqueNetId & InUserId,const FString & FileNameBase,int32 FileCount,FOnWriteUserFileCanceledDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0560.md#sym-559581)

Комментарий исходника

```
Cancel cloud file write operations for the given user
@param UserId user to cancel cloud file write operations for
@param FileNameBase filename to derive cancelled file names from (appends 0-FileCount)
@param FileCount number of files to cancel
@param Delegate delegate to trigger for each file write cancelled
```

<a id="sym-559597"></a>

## FTestCloudInterface::ReadEnumeratedUserFiles

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 148 · prototype

```
FDelegateHandle FTestCloudInterface::ReadEnumeratedUserFiles(FOnReadUserFileCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0560.md#sym-559583)

Комментарий исходника

```
Read cloud files currently enumerated for the logged in user
(assumes EnumerateFiles has been called)
@param Delegate delegate to trigger for each file read
```

<a id="sym-559598"></a>

## FTestCloudInterface::ReadEnumeratedSharedFiles

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 156 · prototype

```
FDelegateHandle FTestCloudInterface::ReadEnumeratedSharedFiles(bool bUseRandom,FOnReadSharedFileCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0560.md#sym-559588)

Комментарий исходника

```
Read shared cloud files currently enumerated

@param bUseRandom use the random array of existing shared files if true, current users shared files otherwise
@param Delegate delegate to trigger for each file read
```

<a id="sym-559599"></a>

## FTestCloudInterface::DeleteEnumeratedUserFiles

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 165 · prototype

```
FDelegateHandle FTestCloudInterface::DeleteEnumeratedUserFiles(bool bCloudDelete,bool bLocalDelete,FOnDeleteUserFileCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0560.md#sym-559585)

Комментарий исходника

```
Delete cloud files currently enumerated

@param bCloudDelete delete from the cloud, but not local version
@param bLocalDelete delete local copy of file, but not cloud version
@param Delegate delegate to trigger for each file deleted
```

<a id="sym-559600"></a>

## FTestCloudInterface::OnEnumerateUserFilesComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 172 · prototype

```
void FTestCloudInterface::OnEnumerateUserFilesComplete(bool bWasSuccessful,const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0560.md#sym-559576)

Комментарий исходника

```
Delegate triggered when all user files have been enumerated
@param bWasSuccessful did the operation complete successfully
@param UserId user that triggered the operation
```

<a id="sym-559601"></a>

## FTestCloudInterface::OnWriteUserCloudFileComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 180 · prototype

```
void FTestCloudInterface::OnWriteUserCloudFileComplete(bool bWasSuccessful,const FUniqueNetId & UserId,const FString & FileName)
```

[Разбор связанной реализации](symbols-0560.md#sym-559580)

Комментарий исходника

```
Delegate triggered for each user cloud file written
@param bWasSuccessful did the operation complete successfully
@param UserId user that triggered the operation
@param FileName filename written to cloud
```

<a id="sym-559602"></a>

## FTestCloudInterface::OnCancelWriteUserCloudFileComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 188 · prototype

```
void FTestCloudInterface::OnCancelWriteUserCloudFileComplete(bool bWasSuccessful,const FUniqueNetId & InUserId,const FString & FileName)
```

[Разбор связанной реализации](symbols-0560.md#sym-559582)

Комментарий исходника

```
Delegate triggered for each user cloud file write cancellation
@param bWasSuccessful did the operation complete successfully
@param UserId user that triggered the operation
@param FileName name of the file for which writing was cancelled
```

<a id="sym-559603"></a>

## FTestCloudInterface::OnReadEnumeratedUserFilesComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 196 · prototype

```
void FTestCloudInterface::OnReadEnumeratedUserFilesComplete(bool bWasSuccessful,const FUniqueNetId & UserId,const FString & FileName)
```

[Разбор связанной реализации](symbols-0560.md#sym-559584)

Комментарий исходника

```
Delegate triggered for each user cloud file read
@param bWasSuccessful did the operation complete successfully
@param UserId user that triggered the operation
@param FileName filename read from cloud
```

<a id="sym-559604"></a>

## FTestCloudInterface::OnDeleteEnumeratedUserFilesComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 204 · prototype

```
void FTestCloudInterface::OnDeleteEnumeratedUserFilesComplete(bool bWasSuccessful,const FUniqueNetId & UserId,const FString & FileName)
```

[Разбор связанной реализации](symbols-0560.md#sym-559586)

Комментарий исходника

```
Delegate triggered for each user cloud file deleted
@param bWasSuccessful did the operation complete successfully
@param UserId user that triggered the operation
@param FileName filename deleted from cloud
```

<a id="sym-559605"></a>

## FTestCloudInterface::OnWriteSharedCloudFileComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 213 · prototype

```
void FTestCloudInterface::OnWriteSharedCloudFileComplete(bool bWasSuccessful,const FUniqueNetId & UserId,const FString & FileName,const TSharedRef<FSharedContentHandle> & SharedHandle)
```

[Разбор связанной реализации](symbols-0560.md#sym-559587)

Комментарий исходника

```
Delegate triggered for each user cloud file shared 
@param bWasSuccessful did the operation complete successfully
@param UserId user that triggered the operation
@param FileName filename written to cloud
@param SharedHandle handle given to newly shared filed
```

<a id="sym-559606"></a>

## FTestCloudInterface::OnReadEnumeratedSharedFileCompleteDelegate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 220 · prototype

```
void FTestCloudInterface::OnReadEnumeratedSharedFileCompleteDelegate(bool bWasSuccessful,const FSharedContentHandle & SharedHandle)
```

[Разбор связанной реализации](symbols-0560.md#sym-559589)

Комментарий исходника

```
Delegate triggered for each shared file read from the cloud
@param bWasSuccessful did the operation complete successfully
@param SharedHandle shared handle for the read file
```

<a id="sym-559607"></a>

## FTestCloudInterface::Cleanup

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 223 · prototype

```
bool FTestCloudInterface::Cleanup()
```

[Разбор связанной реализации](symbols-0560.md#sym-559574)

Комментарий исходника

```
Call various cloud cleanup functions and test for success
```

<a id="sym-559608"></a>

## FTestCloudInterface::FTestCloudInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 226 · function

```
FTestCloudInterface::FTestCloudInterface()
```

AST · строки 226–229

```
227 Инициализирует — : Subsystem()
228 Пустое тело функции.
```

<a id="sym-559609"></a>

## FTestCloudInterface::FTestCloudInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 237 · function

```
FTestCloudInterface::FTestCloudInterface(const FString & InSubsystem)
```

AST · строки 237–250

```
237 Инициализирует — : Subsystem(InSubsystem), bOverallSuccess(true), UserCloud(NULL), SharedCloud(NULL), WriteUserCloudFileCount(0), WriteSharedCloudFileCount(0), ReadUserFileCount(0), ReadSharedFileCount(0), DeleteUserFileCount(0), CurrentTestPhase(EUserCloudTestPhase::EnumerateFiles), LastTestPhase(EUserCloudTestPhase::Invalid)
249 Пустое тело функции.
```

<a id="sym-559610"></a>

## FTestCloudInterface::~FTestCloudInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 252 · function

```
FTestCloudInterface::~FTestCloudInterface()
```

AST · строки 252–256

```
254 Записывает в UserCloud значение NULL
255 Записывает в SharedCloud значение NULL
```

<a id="sym-559611"></a>

## FTestCloudInterface::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 260 · prototype

```
bool FTestCloudInterface::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0560.md#sym-559573)

<a id="sym-559612"></a>

## FTestCloudInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestCloudInterface.h, строка 267 · prototype

```
void FTestCloudInterface::Test(class UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0560.md#sym-559572)

Комментарий исходника

```
Kicks off all of the testing process
```

<a id="sym-559613"></a>

## FTestEntitlementsInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestEntitlementsInterface.cpp, строка 8 · function

```
void FTestEntitlementsInterface::Test(UWorld * InWorld)
```

AST · строки 8–43

```
10 Объявляет — IOnlineSubsystem* OSS = Online::GetSubsystem(InWorld, SubsystemName.Len() ? FName(*SubsystemName, FNAME_Find) : NAME_None);
12 Записывает в IdentityOSS значение OSS->GetIdentityInterface()
13 Если (IdentityOSS.IsValid())
15   Записывает в UserId значение IdentityOSS->GetUniquePlayerId(LocalUserIdx)
17 Если (UserId.IsValid() && UserId->IsValid())
19   Записывает в EntitlementsOSS значение OSS->GetEntitlementsInterface()
20   Если (EntitlementsOSS.IsValid())
23     Записывает в OnQueryEntitlementsCompleteDelegateHandle значение EntitlementsOSS->AddOnQueryEntitlementsCompleteDelegate_Handle(OnQueryEntitlementsCompleteDelegate)
26     Вызывает StartNextTest()
28   Иначе
30     Вызывает UE_LOG_ONLINE_ENTITLEMENT(Warning, TEXT("Entitlement test failed. Failed to get entitlement service API"))
33     Вызывает FinishTest()
36 Иначе
38   Вызывает UE_LOG_ONLINE_ENTITLEMENT(Warning, TEXT("Entitlement test failed. No logged in user"))
41   Вызывает FinishTest()
```

<a id="sym-559614"></a>

## FTestEntitlementsInterface::StartNextTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestEntitlementsInterface.cpp, строка 48 · function

```
void FTestEntitlementsInterface::StartNextTest()
```

AST · строки 48–58

```
50 Если (bQueryEntitlements)
52   Вызывает EntitlementsOSS->QueryEntitlements(*UserId, FString())
54 Иначе
56   Вызывает FinishTest()
```

<a id="sym-559615"></a>

## FTestEntitlementsInterface::FinishTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestEntitlementsInterface.cpp, строка 60 · function

```
void FTestEntitlementsInterface::FinishTest()
```

AST · строки 60–69

```
62 Если (EntitlementsOSS.IsValid())
65   Вызывает EntitlementsOSS->ClearOnQueryEntitlementsCompleteDelegate_Handle(OnQueryEntitlementsCompleteDelegateHandle)
68 Операция — delete this
```

<a id="sym-559616"></a>

## FTestEntitlementsInterface::OnQueryEntitlementsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestEntitlementsInterface.cpp, строка 71 · function

```
void FTestEntitlementsInterface::OnQueryEntitlementsComplete(bool bWasSuccessful,const FUniqueNetId & InUserId,const FString & Namespace,const FString & Error)
```

AST · строки 71–90

```
73 Вызывает UE_LOG_ONLINE_ENTITLEMENT(Log, TEXT("enumerated entitlements. UserId=%s Result=%s Error=[%s]"), *InUserId.ToDebugString(), bWasSuccessful ? TEXT("true") : TEXT("false"), *Error)
77 Объявляет — TArray<TSharedRef<FOnlineEntitlement>> Entitlements;
78 Вызывает EntitlementsOSS->GetAllEntitlements(InUserId, FString(), Entitlements)
80 Цикл — for (auto It = Entitlements.CreateConstIterator(); It; ++It)
82   Объявляет — const TSharedRef<FOnlineEntitlement> Entry = *It;
83   Вызывает UE_LOG_ONLINE_ENTITLEMENT(Log, TEXT("	entitlement id=%s name=%s"), *Entry->Id, *Entry->Name)
88 Записывает в bQueryEntitlements значение false
89 Вызывает StartNextTest()
```

<a id="sym-559617"></a>

## FTestEntitlementsInterface::FTestEntitlementsInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestEntitlementsInterface.h, строка 38 · function

```
FTestEntitlementsInterface::FTestEntitlementsInterface()
```

AST · строки 38–42

```
39 Инициализирует — : SubsystemName() , LocalUserIdx(0)
41 Пустое тело функции.
```

<a id="sym-559618"></a>

## FTestEntitlementsInterface::StartNextTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestEntitlementsInterface.h, строка 47 · prototype

```
void FTestEntitlementsInterface::StartNextTest()
```

[Разбор связанной реализации](symbols-0560.md#sym-559614)

Комментарий исходника

```
Step through the various tests that should be run and initiate the next one
```

<a id="sym-559619"></a>

## FTestEntitlementsInterface::FinishTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestEntitlementsInterface.h, строка 52 · prototype

```
void FTestEntitlementsInterface::FinishTest()
```

[Разбор связанной реализации](symbols-0560.md#sym-559615)

Комментарий исходника

```
Finish/cleanup the tests
```

<a id="sym-559620"></a>

## FTestEntitlementsInterface::OnQueryEntitlementsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestEntitlementsInterface.h, строка 61 · prototype

```
void FTestEntitlementsInterface::OnQueryEntitlementsComplete(bool bWasSuccessful,const FUniqueNetId & UserId,const FString & Namespace,const FString & Error)
```

[Разбор связанной реализации](symbols-0560.md#sym-559616)

Комментарий исходника

```
Called when the async task for enumerating entitlements has completed

@param bWasSuccessful true if server was contacted and a valid result received
@param UserId of the user who was granted entitlements in this callback
@param Error string representing the error condition if any
```

<a id="sym-559621"></a>

## FTestEntitlementsInterface::FTestEntitlementsInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestEntitlementsInterface.h, строка 65 · function

```
FTestEntitlementsInterface::FTestEntitlementsInterface(const FString & InSubsystemName)
```

AST · строки 65–73

```
66 Инициализирует — : SubsystemName(InSubsystemName) , IdentityOSS(NULL) , EntitlementsOSS(NULL) , OnQueryEntitlementsCompleteDelegate(FOnQueryEntitlementsCompleteDelegate::CreateRaw(this, &FTestEntitlementsInterface::OnQueryEntitlementsComplete)) , bQueryEntitlements(true) , LocalUserIdx(0)
72 Пустое тело функции.
```

<a id="sym-559622"></a>

## FTestEntitlementsInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestEntitlementsInterface.h, строка 78 · prototype

```
void FTestEntitlementsInterface::Test(class UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0560.md#sym-559613)

Комментарий исходника

```
Kicks off all of the testing process
```

<a id="sym-559623"></a>

## FTestExternalUIInterface::PrepareTests

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.cpp, строка 9 · function

```
void FTestExternalUIInterface::PrepareTests()
```

AST · строки 9–21

```
12 Записывает в OnlineSub значение IOnlineSubsystem::Get(FName(*SubsystemName))
13 Вызывает check(OnlineSub)
15 Записывает в ExternalUI значение OnlineSub->GetExternalUIInterface()
16 Вызывает check(ExternalUI.IsValid())
19 Записывает в ExternalUIChangeDelegate значение FOnExternalUIChangeDelegate::CreateRaw(this, &FTestExternalUIInterface::OnExternalUIChange)
20 Записывает в ExternalUIChangeDelegateHandle значение ExternalUI->AddOnExternalUIChangeDelegate_Handle(ExternalUIChangeDelegate)
```

<a id="sym-559624"></a>

## FTestExternalUIInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.cpp, строка 23 · function

```
void FTestExternalUIInterface::Test()
```

AST · строки 23–37

```
25 Вызывает PrepareTests()
28 Если (bTestLoginUI == false && bTestFriendsUI == false && bTestInviteUI == false && bTestAchievementsUI == false && bTestWebURL == false && bTestProfileUI == false)
30   Вызывает UE_LOG_ONLINE_EXTERNALUI(Error, TEXT("ExternalUI test -- No UIs selected to test"))
31   Вызывает FinishTest()
33 Иначе
35   Вызывает StartNextTest()
```

<a id="sym-559625"></a>

## FTestExternalUIInterface::TestSendMessage

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.cpp, строка 39 · function

```
void FTestExternalUIInterface::TestSendMessage(const FString & InMsgRecepient,const FString & InMessage)
```

AST · строки 39–68

```
41 Вызывает PrepareTests()
42 Записывает в bIsolatedTest значение true
44 Если (InMsgRecepient.IsEmpty())
46   Вызывает UE_LOG_ONLINE_EXTERNALUI(Error, TEXT("ExternalUI TestSendMessage -- InMsgRecepient must not be empty!"))
47   Вызывает FinishTest()
48   Завершает вызов без значения
51 Объявляет — FUniqueNetIdPtr TargetUser = OnlineSub->GetIdentityInterface()->CreateUniquePlayerId(InMsgRecepient);
52 Если (!TargetUser.IsValid())
54   Вызывает UE_LOG_ONLINE_EXTERNALUI(Error, TEXT("ExternalUI TestSendMessage -- Message target user is invalid!"))
55   Вызывает FinishTest()
56   Завершает вызов без значения
59 Объявляет — FShowSendMessageParams MessageParams;
60 Записывает в MessageParams.DisplayMessage значение FText::FromString(InMessage)
62 Объявляет — bool bWasOpened = ExternalUI->ShowSendMessageToUserUI(0, *TargetUser, MessageParams, FOnShowSendMessageUIClosedDelegate::CreateRaw(this, &FTestExternalUIInterface::OnSendMessageUIClosed));
63 Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("ExternalUI TestSendMessage -- Message test opened %d"), bWasOpened)
64 Если (!bWasOpened)
66   Вызывает FinishTest()
```

<a id="sym-559626"></a>

## FTestExternalUIInterface::TestStorePage

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.cpp, строка 70 · function

```
void FTestExternalUIInterface::TestStorePage(const FString & InProductId,bool bShouldAddToCart)
```

AST · строки 70–92

```
72 Вызывает PrepareTests()
73 Записывает в bIsolatedTest значение true
75 Если (InProductId.IsEmpty())
77   Вызывает UE_LOG_ONLINE_EXTERNALUI(Error, TEXT("ExternalUI TestStorePage -- Product Id must not be empty!"))
78   Вызывает FinishTest()
79   Завершает вызов без значения
82 Объявляет — FShowStoreParams StoreParams;
83 Записывает в StoreParams.ProductId значение InProductId
84 Записывает в StoreParams.bAddToCart значение bShouldAddToCart
86 Объявляет — bool bWasOpened = ExternalUI->ShowStoreUI(0, StoreParams, FOnShowStoreUIClosedDelegate::CreateRaw(this, &FTestExternalUIInterface::OnStoreUIClosed));
87 Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("ExternalUI TestStorePage -- Store test opened %d"), bWasOpened)
88 Если (!bWasOpened)
90   Вызывает FinishTest()
```

<a id="sym-559627"></a>

## FTestExternalUIInterface::FinishTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.cpp, строка 94 · function

```
void FTestExternalUIInterface::FinishTest()
```

AST · строки 94–99

```
96 Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("FTestExternalUIInterface::FinishTest -- completed testing"))
97 Вызывает ExternalUI->ClearOnExternalUIChangeDelegate_Handle(ExternalUIChangeDelegateHandle)
98 Операция — delete this
```

<a id="sym-559628"></a>

## FTestExternalUIInterface::StartNextTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.cpp, строка 101 · function

```
void FTestExternalUIInterface::StartNextTest()
```

AST · строки 101–142

```
103 Записывает в State значение ETestExternalUIInterfaceState::Type(int(State) + 1)
104 Объявляет — bool bShowedUI = false;
106 Если (State >= ETestExternalUIInterfaceState::End)
109   Вызывает FinishTest()
110   Завершает вызов без значения
112 Иначе
112   Если (State == ETestExternalUIInterfaceState::ShowLoginUI)
114     Записывает в bShowedUI значение TestLoginUI()
116   Иначе
116     Если (State == ETestExternalUIInterfaceState::ShowFriendsUI)
118       Записывает в bShowedUI значение TestFriendsUI()
120     Иначе
120       Если (State == ETestExternalUIInterfaceState::ShowInviteUI)
122         Записывает в bShowedUI значение TestInviteUI()
124       Иначе
124         Если (State == ETestExternalUIInterfaceState::ShowAchievementsUI)
126           Записывает в bShowedUI значение TestAchievementsUI()
128         Иначе
128           Если (State == ETestExternalUIInterfaceState::ShowWebURL)
130             Записывает в bShowedUI значение TestWebURL()
132           Иначе
132             Если (State == ETestExternalUIInterfaceState::ShowProfileUI)
134               Записывает в bShowedUI значение TestProfileUI()
137 Если (!bShowedUI)
140   Вызывает StartNextTest()
```

<a id="sym-559629"></a>

## FTestExternalUIInterface::TestLoginUI

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.cpp, строка 144 · function

```
bool FTestExternalUIInterface::TestLoginUI()
```

AST · строки 144–155

```
146 Если (bTestLoginUI == false)
148   Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("TestLoginUI (skipping)"))
149   Возвращает false
152 Объявляет — bool bShowingUI = ExternalUI->ShowLoginUI(0, true, false, FOnLoginUIClosedDelegate::CreateRaw(this, &FTestExternalUIInterface::OnLoginUIClosed));
153 Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("TestLoginUI bShowingUI: %d"), bShowingUI)
154 Возвращает bShowingUI
```

<a id="sym-559630"></a>

## FTestExternalUIInterface::TestFriendsUI

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.cpp, строка 157 · function

```
bool FTestExternalUIInterface::TestFriendsUI()
```

AST · строки 157–168

```
159 Если (bTestFriendsUI == false)
161   Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("TestFriendsUI (skipping)"))
162   Возвращает false
165 Объявляет — bool bShowingUI = ExternalUI->ShowFriendsUI(0);
166 Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("TestFriendsUI bShowingUI: %d"), bShowingUI)
167 Возвращает bShowingUI
```

<a id="sym-559631"></a>

## FTestExternalUIInterface::TestInviteUI

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.cpp, строка 170 · function

```
bool FTestExternalUIInterface::TestInviteUI()
```

AST · строки 170–181

```
172 Если (bTestInviteUI == false)
174   Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("TestInviteUI (skipping)"))
175   Возвращает false
178 Объявляет — bool bShowingUI = ExternalUI->ShowInviteUI(0);
179 Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("TestInviteUI bShowingUI: %d"), bShowingUI)
180 Возвращает bShowingUI
```

<a id="sym-559632"></a>

## FTestExternalUIInterface::TestAchievementsUI

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.cpp, строка 184 · function

```
bool FTestExternalUIInterface::TestAchievementsUI()
```

AST · строки 184–195

```
186 Если (bTestAchievementsUI == false)
188   Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("TestAchievementsUI (skipping)"))
189   Возвращает false
192 Объявляет — bool bShowingUI = ExternalUI->ShowAchievementsUI(0);
193 Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("TestAchievementsUI bShowingUI: %d"), bShowingUI)
194 Возвращает bShowingUI
```

<a id="sym-559633"></a>

## FTestExternalUIInterface::TestWebURL

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.cpp, строка 198 · function

```
bool FTestExternalUIInterface::TestWebURL()
```

AST · строки 198–213

```
200 Если (bTestWebURL == false)
202   Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("TestWebURL (skipping)"))
203   Возвращает false
206 Объявляет — bool bShowingUI = ExternalUI->ShowWebURL( TEXT("https://www.unrealengine.com"), FShowWebUrlParams(), FOnShowWebUrlClosedDelegate::CreateRaw(this, &FTestExternalUIInterface::OnShowWebUrlClosed));
211 Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("TestWebURL bShowingUI: %d"), bShowingUI)
212 Возвращает bShowingUI
```

<a id="sym-559634"></a>

## FTestExternalUIInterface::TestProfileUI

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.cpp, строка 215 · function

```
bool FTestExternalUIInterface::TestProfileUI()
```

AST · строки 215–232

```
217 Если (bTestProfileUI == false)
219   Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("TestProfileUI (skipping)"))
220   Возвращает false
224 Объявляет — FUniqueNetIdPtr UserId = OnlineSub->GetIdentityInterface()->GetUniquePlayerId(0);
225 Объявляет — bool bShowingUI = ExternalUI->ShowProfileUI( *UserId.Get(), *UserId.Get(), FOnProfileUIClosedDelegate::CreateRaw(this, &FTestExternalUIInterface::OnProfileUIClosed));
230 Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("TestProfileUI bShowingUI: %d"), bShowingUI)
231 Возвращает bShowingUI
```

<a id="sym-559635"></a>

## FTestExternalUIInterface::OnExternalUIChange

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.cpp, строка 234 · function

```
void FTestExternalUIInterface::OnExternalUIChange(bool bIsOpening)
```

AST · строки 234–251

```
236 Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("OnExternalUIChange delegate invoked. bIsOpening = %d"), bIsOpening)
238 Если (bIsOpening == false)
240   Если (bIsolatedTest)
242     Вызывает FinishTest()
244   Иначе
248     Вызывает StartNextTest()
```

<a id="sym-559636"></a>

## FTestExternalUIInterface::OnLoginUIClosed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.cpp, строка 253 · function

```
void FTestExternalUIInterface::OnLoginUIClosed(FUniqueNetIdPtr LoggedInUserId,const int LocalUserId,const FOnlineError & Error)
```

AST · строки 253–256

```
255 Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("Login UI closed by local user %d. Logged-in user = %s. Error = %s"), LocalUserId, *LoggedInUserId->ToString(), *Error.ToLogString())
```

<a id="sym-559637"></a>

## FTestExternalUIInterface::OnProfileUIClosed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.cpp, строка 258 · function

```
void FTestExternalUIInterface::OnProfileUIClosed()
```

AST · строки 258–261

```
260 Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("Profile UI closed by user."))
```

<a id="sym-559638"></a>

## FTestExternalUIInterface::OnShowWebUrlClosed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.cpp, строка 263 · function

```
void FTestExternalUIInterface::OnShowWebUrlClosed(const FString & FinalUrl)
```

AST · строки 263–266

```
265 Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("Show Web Url closed with FinalUrl=%s."), *FinalUrl)
```

<a id="sym-559639"></a>

## FTestExternalUIInterface::OnStoreUIClosed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.cpp, строка 268 · function

```
void FTestExternalUIInterface::OnStoreUIClosed(bool bWasPurchased)
```

AST · строки 268–271

```
270 Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("Store UI was closed. Purchase Made: %d"), bWasPurchased)
```

<a id="sym-559640"></a>

## FTestExternalUIInterface::OnSendMessageUIClosed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.cpp, строка 273 · function

```
void FTestExternalUIInterface::OnSendMessageUIClosed(bool bWasSent)
```

AST · строки 273–276

```
275 Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("Send Message UI closed. Message sent: %d"), bWasSent)
```

<a id="sym-559641"></a>

## FTestExternalUIInterface::PrepareTests

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.h, строка 65 · prototype

```
void FTestExternalUIInterface::PrepareTests()
```

[Разбор связанной реализации](symbols-0560.md#sym-559623)

Комментарий исходника

```
Prepares the testing harness environment
```

<a id="sym-559642"></a>

## FTestExternalUIInterface::FinishTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.h, строка 68 · prototype

```
void FTestExternalUIInterface::FinishTest()
```

[Разбор связанной реализации](symbols-0560.md#sym-559627)

Комментарий исходника

```
Completes testing and cleans up after itself
```

<a id="sym-559643"></a>

## FTestExternalUIInterface::StartNextTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.h, строка 71 · prototype

```
void FTestExternalUIInterface::StartNextTest()
```

[Разбор связанной реализации](symbols-0560.md#sym-559628)

Комментарий исходника

```
Go to the next test
```

<a id="sym-559644"></a>

## FTestExternalUIInterface::TestLoginUI

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.h, строка 74 · prototype

```
bool FTestExternalUIInterface::TestLoginUI()
```

[Разбор связанной реализации](symbols-0560.md#sym-559629)

Комментарий исходника

```
Specific test functions
```

<a id="sym-559645"></a>

## FTestExternalUIInterface::TestFriendsUI

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.h, строка 75 · prototype

```
bool FTestExternalUIInterface::TestFriendsUI()
```

[Разбор связанной реализации](symbols-0560.md#sym-559630)

<a id="sym-559646"></a>

## FTestExternalUIInterface::TestInviteUI

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.h, строка 76 · prototype

```
bool FTestExternalUIInterface::TestInviteUI()
```

[Разбор связанной реализации](symbols-0560.md#sym-559631)

<a id="sym-559647"></a>

## FTestExternalUIInterface::TestAchievementsUI

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.h, строка 77 · prototype

```
bool FTestExternalUIInterface::TestAchievementsUI()
```

[Разбор связанной реализации](symbols-0560.md#sym-559632)

<a id="sym-559648"></a>

## FTestExternalUIInterface::TestWebURL

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.h, строка 78 · prototype

```
bool FTestExternalUIInterface::TestWebURL()
```

[Разбор связанной реализации](symbols-0560.md#sym-559633)

<a id="sym-559649"></a>

## FTestExternalUIInterface::TestProfileUI

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.h, строка 79 · prototype

```
bool FTestExternalUIInterface::TestProfileUI()
```

[Разбор связанной реализации](symbols-0560.md#sym-559634)

<a id="sym-559650"></a>

## FTestExternalUIInterface::OnExternalUIChange

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.h, строка 82 · prototype

```
void FTestExternalUIInterface::OnExternalUIChange(bool bIsOpening)
```

[Разбор связанной реализации](symbols-0560.md#sym-559635)

Комментарий исходника

```
Delegate called when external UI is opening and closing
```

<a id="sym-559651"></a>

## FTestExternalUIInterface::OnLoginUIClosed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.h, строка 85 · prototype

```
void FTestExternalUIInterface::OnLoginUIClosed(FUniqueNetIdPtr LoggedInUserId,const int LocalUserId,const FOnlineError & Error)
```

[Разбор связанной реализации](symbols-0560.md#sym-559636)

Комментарий исходника

```
Delegate executed when the user login UI has been closed.
```

<a id="sym-559652"></a>

## FTestExternalUIInterface::OnProfileUIClosed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.h, строка 88 · prototype

```
void FTestExternalUIInterface::OnProfileUIClosed()
```

[Разбор связанной реализации](symbols-0560.md#sym-559637)

Комментарий исходника

```
Delegate executed when the user profile UI has been closed.
```

<a id="sym-559653"></a>

## FTestExternalUIInterface::OnShowWebUrlClosed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.h, строка 91 · prototype

```
void FTestExternalUIInterface::OnShowWebUrlClosed(const FString & FinalUrl)
```

[Разбор связанной реализации](symbols-0560.md#sym-559638)

Комментарий исходника

```
Delegate executed when the show web UI has been closed.
```

<a id="sym-559654"></a>

## FTestExternalUIInterface::OnStoreUIClosed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.h, строка 94 · prototype

```
void FTestExternalUIInterface::OnStoreUIClosed(bool bWasPurchased)
```

[Разбор связанной реализации](symbols-0560.md#sym-559639)

Комментарий исходника

```
Delegate executed when the store UI has been closed.
```

<a id="sym-559655"></a>

## FTestExternalUIInterface::OnSendMessageUIClosed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.h, строка 97 · prototype

```
void FTestExternalUIInterface::OnSendMessageUIClosed(bool bWasSent)
```

[Разбор связанной реализации](symbols-0560.md#sym-559640)

Комментарий исходника

```
Delegate executed when the send message UI has been closed.
```

<a id="sym-559656"></a>

## FTestExternalUIInterface::FTestExternalUIInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.h, строка 105 · function

```
FTestExternalUIInterface::FTestExternalUIInterface(const FString & InSubsystemName,bool bInTestLoginUI,bool bInTestFriendsUI,bool bInTestInviteUI,bool bInTestAchievementsUI,bool bInTestWebURL,bool bInTestProfileUI)
```

AST · строки 105–118

```
106 Инициализирует — : SubsystemName(InSubsystemName) , bTestLoginUI(bInTestLoginUI) , bTestFriendsUI(bInTestFriendsUI) , bTestInviteUI(bInTestInviteUI) , bTestAchievementsUI(bInTestAchievementsUI) , bTestWebURL(bInTestWebURL) , bTestProfileUI(bInTestProfileUI) , OnlineSub(NULL) , ExternalUI(NULL) , State(ETestExternalUIInterfaceState::Begin) , bIsolatedTest(false)
117 Пустое тело функции.
```

<a id="sym-559657"></a>

## FTestExternalUIInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.h, строка 124 · prototype

```
void FTestExternalUIInterface::Test()
```

[Разбор связанной реализации](symbols-0560.md#sym-559624)

Комментарий исходника

```
Kicks off all of the testing process
```

<a id="sym-559658"></a>

## FTestExternalUIInterface::TestSendMessage

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.h, строка 129 · prototype

```
void FTestExternalUIInterface::TestSendMessage(const FString & InMsgRecepient,const FString & InMessage)
```

[Разбор связанной реализации](symbols-0560.md#sym-559625)

Комментарий исходника

```
Runs a test for sending messages (not automated as this requires user input)
```

<a id="sym-559659"></a>

## FTestExternalUIInterface::TestStorePage

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestExternalUIInterface.h, строка 134 · prototype

```
void FTestExternalUIInterface::TestStorePage(const FString & InProductId,bool bShouldAddToCart)
```

[Разбор связанной реализации](symbols-0560.md#sym-559626)

Комментарий исходника

```
Runs a test for opening the store page
```

<a id="sym-559660"></a>

## FTestFriendsInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.cpp, строка 10 · function

```
void FTestFriendsInterface::Test(UWorld * InWorld,const TArray<FString> & Invites)
```

AST · строки 10–53

```
12 Записывает в OnlineSub значение Online::GetSubsystem(InWorld, SubsystemName.Len() ? FName(*SubsystemName, FNAME_Find) : NAME_None)
13 Если (OnlineSub != NULL && OnlineSub->GetIdentityInterface().IsValid() && OnlineSub->GetFriendsInterface().IsValid())
18   Объявляет — FString McpSubsystemString;
19   Вызывает MCP_SUBSYSTEM.ToString(McpSubsystemString)
20   Если (SubsystemName.Equals(McpSubsystemString, ESearchCase::IgnoreCase))
22     Записывает в FriendsListName значение TEXT("TestFriends")
26   Записывает в OnDeleteFriendCompleteDelegate значение FOnDeleteFriendCompleteDelegate::CreateRaw(this, &FTestFriendsInterface::OnDeleteFriendComplete)
27   Записывает в OnQueryRecentPlayersCompleteDelegate значение FOnQueryRecentPlayersCompleteDelegate::CreateRaw(this, &FTestFriendsInterface::OnQueryRecentPlayersComplete)
28   Записывает в OnQueryBlockedPlayersCompleteDelegate значение FOnQueryBlockedPlayersCompleteDelegate::CreateRaw(this, &FTestFriendsInterface::OnQueryBlockedPlayersComplete)
30   Записывает в OnDeleteFriendCompleteDelegateHandle значение OnlineSub->GetFriendsInterface()->AddOnDeleteFriendCompleteDelegate_Handle (0, OnDeleteFriendCompleteDelegate)
31   Записывает в OnQueryRecentPlayersCompleteDelegateHandle значение OnlineSub->GetFriendsInterface()->AddOnQueryRecentPlayersCompleteDelegate_Handle (OnQueryRecentPlayersCompleteDelegate)
32   Записывает в OnQueryBlockedPlayersCompleteDelegateHandle значение OnlineSub->GetFriendsInterface()->AddOnQueryBlockedPlayersCompleteDelegate_Handle (OnQueryBlockedPlayersCompleteDelegate)
35   Цикл — for (int32 Idx=0; Idx < Invites.Num(); Idx++)
37     Объявляет — FUniqueNetIdPtr FriendId = OnlineSub->GetIdentityInterface()->CreateUniquePlayerId(Invites[Idx]);
38     Если (FriendId.IsValid())
40       Вызывает InvitesToSend.Add(FriendId)
44   Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("Starting friends interface tests for %s"), *SubsystemName)
46   Вызывает StartNextTest()
48 Иначе
50   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Failed to get friends interface for %s"), *SubsystemName)
51   Вызывает FinishTest()
```

<a id="sym-559661"></a>

## FTestFriendsInterface::OnRequestNewPermissionsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.cpp, строка 55 · function

```
void FTestFriendsInterface::OnRequestNewPermissionsComplete(int32 LocalUserNum,bool bWasSuccessful)
```

AST · строки 55–65

```
57 Объявляет — IOnlineSharingPtr SharingInt = OnlineSub->GetSharingInterface();
58 Если (SharingInt.IsValid())
60   Вызывает SharingInt->ClearOnRequestNewReadPermissionsCompleteDelegate_Handle(0, OnRequestNewReadPermissionsDelegateHandle)
63 Объявляет — FOnReadFriendsListComplete Delegate = FOnReadFriendsListComplete::CreateRaw(this, &FTestFriendsInterface::OnReadFriendsComplete);
64 Вызывает OnlineSub->GetFriendsInterface()->ReadFriendsList(LocalUserNum, FriendsListName, Delegate)
```

<a id="sym-559662"></a>

## FTestFriendsInterface::StartNextTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.cpp, строка 67 · function

```
void FTestFriendsInterface::StartNextTest()
```

AST · строки 67–146

```
69 Если (bReadFriendsList)
71   Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("Reading friends list"))
73   Объявляет — IOnlineSharingPtr SharingInt = OnlineSub->GetSharingInterface();
74   Если (SharingInt.IsValid())
76     Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("Sharing interface valid. Requesting permissions"))
78     Объявляет — FOnRequestNewReadPermissionsCompleteDelegate Delegate = FOnRequestNewReadPermissionsCompleteDelegate::CreateRaw(this, &FTestFriendsInterface::OnRequestNewPermissionsComplete);
79     Записывает в OnRequestNewReadPermissionsDelegateHandle значение SharingInt->AddOnRequestNewReadPermissionsCompleteDelegate_Handle(0, Delegate)
80     Вызывает SharingInt->RequestNewReadPermissions(0, EOnlineSharingCategory::Friends)
82   Иначе
84     Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("Sharing interface invalid. Skipping permission request"))
86     Вызывает OnRequestNewPermissionsComplete(0, true)
89 Иначе
89   Если (bQueryRecentPlayers)
91     Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("Querying recent players"))
93     Если (OnlineSub->GetIdentityInterface().IsValid() && OnlineSub->GetIdentityInterface()->GetUniquePlayerId(0).IsValid())
96       Вызывает OnlineSub->GetFriendsInterface()->QueryRecentPlayers(*OnlineSub->GetIdentityInterface()->GetUniquePlayerId(0), RecentPlayersNamespace)
99   Иначе
99     Если (bAcceptInvites && InvitesToAccept.Num() > 0)
101       Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("Accepting invites"))
103       Объявляет — FOnAcceptInviteComplete Delegate = FOnAcceptInviteComplete::CreateRaw(this, &FTestFriendsInterface::OnAcceptInviteComplete);
104       Вызывает OnlineSub->GetFriendsInterface()->AcceptInvite(0, *InvitesToAccept[0], FriendsListName, Delegate)
106     Иначе
106       Если (bSendInvites && InvitesToSend.Num() > 0)
108         Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("Sending invites"))
110         Объявляет — FOnSendInviteComplete OnSendInviteCompleteDelegate = FOnSendInviteComplete::CreateRaw(this, &FTestFriendsInterface::OnSendInviteComplete);
111         Вызывает OnlineSub->GetFriendsInterface()->SendInvite(0, *InvitesToSend[0], FriendsListName, OnSendInviteCompleteDelegate)
113       Иначе
113         Если (bDeleteFriends && FriendsToDelete.Num() > 0)
115           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("Deleting friends"))
117           Вызывает OnlineSub->GetFriendsInterface()->DeleteFriend(0, *FriendsToDelete[0], FriendsListName)
119         Иначе
119           Если (bDeleteFriendsList)
121             Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("Deleting friends list"))
123             Объявляет — FOnDeleteFriendsListComplete Delegate = FOnDeleteFriendsListComplete::CreateRaw(this, &FTestFriendsInterface::OnDeleteFriendsListComplete);
124             Вызывает OnlineSub->GetFriendsInterface()->DeleteFriendsList(0, FriendsListName, Delegate)
126           Иначе
126             Если (bQueryBlockedPlayers)
128               Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("Querying blocked players"))
130               Если (OnlineSub->GetIdentityInterface()->GetUniquePlayerId(0).IsValid())
132                 Вызывает OnlineSub->GetFriendsInterface()->QueryBlockedPlayers(*OnlineSub->GetIdentityInterface()->GetUniquePlayerId(0))
134               Иначе
136                 Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("Player unique id invalid. Skipping Test"))
138                 Записывает в bQueryBlockedPlayers значение false
139                 Вызывает StartNextTest()
142             Иначе
144               Вызывает FinishTest()
```

<a id="sym-559663"></a>

## FTestFriendsInterface::FinishTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.cpp, строка 148 · function

```
void FTestFriendsInterface::FinishTest()
```

AST · строки 148–161

```
150 Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("All tests finished"))
152 Если (OnlineSub != NULL && OnlineSub->GetFriendsInterface().IsValid())
156   Вызывает OnlineSub->GetFriendsInterface()->ClearOnDeleteFriendCompleteDelegate_Handle (0, OnDeleteFriendCompleteDelegateHandle)
157   Вызывает OnlineSub->GetFriendsInterface()->ClearOnQueryRecentPlayersCompleteDelegate_Handle(OnQueryRecentPlayersCompleteDelegateHandle)
158   Вызывает OnlineSub->GetFriendsInterface()->ClearOnQueryBlockedPlayersCompleteDelegate_Handle(OnQueryBlockedPlayersCompleteDelegateHandle)
160 Операция — delete this
```

<a id="sym-559664"></a>

## FTestFriendsInterface::OnReadFriendsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.cpp, строка 163 · function

```
void FTestFriendsInterface::OnReadFriendsComplete(int32 LocalPlayer,bool bWasSuccessful,const FString & ListName,const FString & ErrorStr)
```

AST · строки 163–223

```
165 Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("ReadFriendsList() for player (%d) was success=%d error=%s"), LocalPlayer, bWasSuccessful, *ErrorStr)
167 Если (bWasSuccessful)
169   Объявляет — TArray< TSharedRef<FOnlineFriend> > Friends;
171   Если (OnlineSub->GetFriendsInterface()->GetFriendsList(LocalPlayer, ListName, Friends))
173     Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("GetFriendsList(%d) returned %d friends"), LocalPlayer, Friends.Num())
177     Вызывает InvitesToAccept.Empty()
178     Вызывает FriendsToDelete.Empty()
180     Цикл — for (int32 Index = 0; Index < Friends.Num(); Index++)
182       Объявляет — const FOnlineFriend& Friend = *Friends[Index];
183       Объявляет — const FOnlineUserPresence& Presence = Friend.GetPresence();
184       Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t%s has unique id (%s)"), *Friend.GetDisplayName(), *Friend.GetUserId()->ToDebugString())
186       Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t Invite status (%s)"), EInviteStatus::ToString(Friend.GetInviteStatus()))
188       Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t Presence: %s"), *Presence.Status.StatusStr)
190       Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t State: %s"), EOnlinePresenceState::ToString(Presence.Status.State))
192       Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t bIsOnline (%s)"), Presence.bIsOnline ? TEXT("true") : TEXT("false"))
194       Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t bIsPlaying (%s)"), Presence.bIsPlaying ? TEXT("true") : TEXT("false"))
196       Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t bIsPlayingThisGame (%s)"), Presence.bIsPlayingThisGame ? TEXT("true") : TEXT("false"))
198       Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t bIsJoinable (%s)"), Presence.bIsJoinable ? TEXT("true") : TEXT("false"))
200       Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t bHasVoiceSupport (%s)"), Presence.bHasVoiceSupport ? TEXT("true") : TEXT("false"))
204       Если (Friend.GetInviteStatus() == EInviteStatus::PendingInbound)
206         Вызывает InvitesToAccept.AddUnique(Friend.GetUserId())
209       Вызывает FriendsToDelete.AddUnique(Friend.GetUserId())
212   Иначе
214     Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("GetFriendsList(%d) failed"), LocalPlayer)
220 Записывает в bReadFriendsList значение false
222 Вызывает StartNextTest()
```

<a id="sym-559665"></a>

## FTestFriendsInterface::OnQueryRecentPlayersComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.cpp, строка 225 · function

```
void FTestFriendsInterface::OnQueryRecentPlayersComplete(const FUniqueNetId & UserId,const FString & Namespace,bool bWasSuccessful,const FString & ErrorStr)
```

AST · строки 225–254

```
227 Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("QueryRecentPlayers() for player (%s) was success=%d error=%s"), *UserId.ToDebugString(), bWasSuccessful, *ErrorStr)
230 Если (bWasSuccessful)
232   Объявляет — TArray< TSharedRef<FOnlineRecentPlayer> > Players;
234   Если (OnlineSub->GetFriendsInterface()->GetRecentPlayers(UserId, Namespace, Players))
236     Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("GetRecentPlayers returned %d players"), Players.Num())
240     Перебор — for (auto RecentPlayer : Players)
242       Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t%s has unique id (%s)"), *RecentPlayer->GetDisplayName(), *RecentPlayer->GetUserId()->ToDebugString())
244       Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t LastSeen (%s)"), *RecentPlayer->GetLastSeen().ToString())
251 Записывает в bQueryRecentPlayers значение false
253 Вызывает StartNextTest()
```

<a id="sym-559666"></a>

## FTestFriendsInterface::OnAcceptInviteComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.cpp, строка 256 · function

```
void FTestFriendsInterface::OnAcceptInviteComplete(int32 LocalPlayer,bool bWasSuccessful,const FUniqueNetId & FriendId,const FString & ListName,const FString & ErrorStr)
```

AST · строки 256–274

```
258 Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("AcceptInvite() for player (%d) from friend (%s) was success=%d. %s"), LocalPlayer, *FriendId.ToDebugString(), bWasSuccessful, *ErrorStr)
262 Если (InvitesToAccept.Num() > 0)
264   Вызывает InvitesToAccept.RemoveAt(0)
267 Если (InvitesToAccept.Num() == 0)
269   Записывает в bAcceptInvites значение false
270   Записывает в bReadFriendsList значение true
273 Вызывает StartNextTest()
```

<a id="sym-559667"></a>

## FTestFriendsInterface::OnSendInviteComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.cpp, строка 276 · function

```
void FTestFriendsInterface::OnSendInviteComplete(int32 LocalPlayer,bool bWasSuccessful,const FUniqueNetId & FriendId,const FString & ListName,const FString & ErrorStr)
```

AST · строки 276–294

```
278 Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("SendInvite() for player (%d) to friend (%s) was success=%d. %s"), LocalPlayer, *FriendId.ToDebugString(), bWasSuccessful, *ErrorStr)
282 Если (InvitesToSend.Num() > 0)
284   Вызывает InvitesToSend.RemoveAt(0)
287 Если (InvitesToSend.Num() == 0)
289   Записывает в bSendInvites значение false
290   Записывает в bReadFriendsList значение true
293 Вызывает StartNextTest()
```

<a id="sym-559668"></a>

## FTestFriendsInterface::OnDeleteFriendComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.cpp, строка 296 · function

```
void FTestFriendsInterface::OnDeleteFriendComplete(int32 LocalPlayer,bool bWasSuccessful,const FUniqueNetId & FriendId,const FString & ListName,const FString & ErrorStr)
```

AST · строки 296–314

```
298 Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("DeleteFriend() for player (%d) to friend (%s) was success=%d. %s"), LocalPlayer, *FriendId.ToDebugString(), bWasSuccessful, *ErrorStr)
302 Если (FriendsToDelete.Num() > 0)
304   Вызывает FriendsToDelete.RemoveAt(0)
307 Если (FriendsToDelete.Num() == 0)
309   Записывает в bDeleteFriends значение false
310   Записывает в bReadFriendsList значение bWasSuccessful
313 Вызывает StartNextTest()
```

<a id="sym-559669"></a>

## FTestFriendsInterface::OnDeleteFriendsListComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.cpp, строка 316 · function

```
void FTestFriendsInterface::OnDeleteFriendsListComplete(int32 LocalPlayer,bool bWasSuccessful,const FString & ListName,const FString & ErrorStr)
```

AST · строки 316–326

```
318 Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("DeleteFriendsList() for player (%d) was success=%d"), LocalPlayer, bWasSuccessful)
322 Записывает в bDeleteFriendsList значение false
323 Записывает в bQueryBlockedPlayers значение true
325 Вызывает StartNextTest()
```

<a id="sym-559670"></a>

## FTestFriendsInterface::OnQueryBlockedPlayersComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.cpp, строка 328 · function

```
void FTestFriendsInterface::OnQueryBlockedPlayersComplete(const FUniqueNetId & UserId,bool bWasSuccessful,const FString & Error)
```

AST · строки 328–353

```
330 Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("QueryBlockedPlayers() for player (%s) was success=%d error=%s"), *UserId.ToDebugString(), bWasSuccessful, *Error)
331 Записывает в bQueryBlockedPlayers значение false
333 Если (bWasSuccessful)
335   Объявляет — TArray<TSharedRef<FOnlineBlockedPlayer>> BlockedPlayers;
336   Если (OnlineSub->GetFriendsInterface()->GetBlockedPlayers(UserId, BlockedPlayers))
338     Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("GetBlockedPlayers() (%s) returned %d blocked users"), *UserId.ToDebugString(), BlockedPlayers.Num())
340     Цикл — for (int32 Index = 0; Index < BlockedPlayers.Num(); Index++)
342       Объявляет — const FOnlineBlockedPlayer& BlockedPlayer = *BlockedPlayers[Index];
343       Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t%s (%s) is blocked"), *BlockedPlayer.GetRealName(), *BlockedPlayer.GetUserId()->ToDebugString())
346   Иначе
348     Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("GetBlockedPlayers() for player %s failed"), *UserId.ToDebugString())
352 Вызывает StartNextTest()
```

<a id="sym-559671"></a>

## FTestFriendsInterface::FTestFriendsInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.h, строка 59 · function

```
FTestFriendsInterface::FTestFriendsInterface()
```

AST · строки 59–62

```
60 Инициализирует — : SubsystemName()
61 Пустое тело функции.
```

<a id="sym-559672"></a>

## FTestFriendsInterface::StartNextTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.h, строка 67 · prototype

```
void FTestFriendsInterface::StartNextTest()
```

[Разбор связанной реализации](symbols-0560.md#sym-559662)

Комментарий исходника

```
Step through the various tests that should be run and initiate the next one
```

<a id="sym-559673"></a>

## FTestFriendsInterface::FinishTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.h, строка 72 · prototype

```
void FTestFriendsInterface::FinishTest()
```

[Разбор связанной реализации](symbols-0560.md#sym-559663)

Комментарий исходника

```
Finish/cleanup the tests
```

<a id="sym-559674"></a>

## FTestFriendsInterface::OnRequestNewPermissionsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.h, строка 77 · prototype

```
void FTestFriendsInterface::OnRequestNewPermissionsComplete(int32 LocalUserNum,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559661)

<a id="sym-559675"></a>

## FTestFriendsInterface::OnReadFriendsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.h, строка 87 · prototype

```
void FTestFriendsInterface::OnReadFriendsComplete(int32 LocalPlayer,bool bWasSuccessful,const FString & ListName,const FString & ErrorStr)
```

[Разбор связанной реализации](symbols-0560.md#sym-559664)

Комментарий исходника

```
Delegate used when the friends read request has completed

@param LocalPlayer the controller number of the associated user that made the request
@param bWasSuccessful true if the async action completed without error, false if there was an error
@param ListName name of the friends list that was operated on
@param ErrorStr string representing the error condition
```

<a id="sym-559676"></a>

## FTestFriendsInterface::OnQueryRecentPlayersComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.h, строка 96 · prototype

```
void FTestFriendsInterface::OnQueryRecentPlayersComplete(const FUniqueNetId & UserId,const FString & Namespace,bool bWasSuccessful,const FString & ErrorStr)
```

[Разбор связанной реализации](symbols-0560.md#sym-559665)

Комментарий исходника

```
Delegate used when the query for recent players has completed

@param UserId the id of the user that made the request
@param bWasSuccessful true if the async action completed without error, false if there was an error
@param Error string representing the error condition
```

<a id="sym-559677"></a>

## FTestFriendsInterface::OnAcceptInviteComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.h, строка 107 · prototype

```
void FTestFriendsInterface::OnAcceptInviteComplete(int32 LocalPlayer,bool bWasSuccessful,const FUniqueNetId & FriendId,const FString & ListName,const FString & ErrorStr)
```

[Разбор связанной реализации](symbols-0560.md#sym-559666)

Комментарий исходника

```
Delegate used when an invite accept request has completed

@param LocalPlayer the controller number of the associated user that made the request
@param bWasSuccessful true if the async action completed without error, false if there was an error
@param FriendId player that invited us
@param ListName name of the friends list that was operated on
@param ErrorStr string representing the error condition
```

<a id="sym-559678"></a>

## FTestFriendsInterface::OnSendInviteComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.h, строка 118 · prototype

```
void FTestFriendsInterface::OnSendInviteComplete(int32 LocalPlayer,bool bWasSuccessful,const FUniqueNetId & FriendId,const FString & ListName,const FString & ErrorStr)
```

[Разбор связанной реализации](symbols-0560.md#sym-559667)

Комментарий исходника

```
Delegate used when an invite send request has completed

@param LocalPlayer the controller number of the associated user that made the request
@param bWasSuccessful true if the async action completed without error, false if there was an error
@param FriendId player that was invited
@param ListName name of the friends list that was operated on
@param ErrorStr string representing the error condition
```

<a id="sym-559679"></a>

## FTestFriendsInterface::OnDeleteFriendComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.h, строка 129 · prototype

```
void FTestFriendsInterface::OnDeleteFriendComplete(int32 LocalPlayer,bool bWasSuccessful,const FUniqueNetId & FriendId,const FString & ListName,const FString & ErrorStr)
```

[Разбор связанной реализации](symbols-0560.md#sym-559668)

Комментарий исходника

```
Delegate used when an friend delete request has completed

@param LocalUserNum the controller number of the associated user that made the request
@param bWasSuccessful true if the async action completed without error, false if there was an error
@param FriendId player that was deleted
@param ListName name of the friends list that was operated on
@param ErrorStr string representing the error condition
```

<a id="sym-559680"></a>

## FTestFriendsInterface::OnDeleteFriendsListComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.h, строка 139 · prototype

```
void FTestFriendsInterface::OnDeleteFriendsListComplete(int32 LocalPlayer,bool bWasSuccessful,const FString & ListName,const FString & ErrorStr)
```

[Разбор связанной реализации](symbols-0560.md#sym-559669)

Комментарий исходника

```
Delegate used when the friends list delete request has completed

@param LocalPlayer the controller number of the associated user that made the request
@param bWasSuccessful true if the async action completed without error, false if there was an error
@param ListName name of the friends list that was operated on
@param ErrorStr string representing the error condition
```

<a id="sym-559681"></a>

## FTestFriendsInterface::OnQueryBlockedPlayersComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.h, строка 148 · prototype

```
void FTestFriendsInterface::OnQueryBlockedPlayersComplete(const FUniqueNetId & UserId,bool bWasSuccessful,const FString & Error)
```

[Разбор связанной реализации](symbols-0560.md#sym-559670)

Комментарий исходника

```
Delegate used when the friends list delete request has completed

@param UserId the UniqueNetId of the associated user that made the request
@param bWasSuccessful true if the async action completed without error, false if there was an error
@param ErrorStr string representing the error condition
```

<a id="sym-559682"></a>

## FTestFriendsInterface::FTestFriendsInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.h, строка 156 · function

```
FTestFriendsInterface::FTestFriendsInterface(const FString & InSubsystemName)
```

AST · строки 156–168

```
157 Инициализирует — : SubsystemName(InSubsystemName) , OnlineSub(NULL) , FriendsListName(EFriendsLists::ToString(EFriendsLists::Default)) , bReadFriendsList(true) , bAcceptInvites(true) , bSendInvites(true) , bDeleteFriends(true) , bDeleteFriendsList(false) , bQueryRecentPlayers(true) , RecentPlayersNamespace(TEXT("ut"))
167 Пустое тело функции.
```

<a id="sym-559683"></a>

## FTestFriendsInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestFriendsInterface.h, строка 175 · prototype

```
void FTestFriendsInterface::Test(class UWorld * InWorld,const TArray<FString> & Invites)
```

[Разбор связанной реализации](symbols-0560.md#sym-559660)

Комментарий исходника

```
Kicks off all of the testing process

@param Invites list of friend ids to send invites for
```

<a id="sym-559684"></a>

## FTestIdentityInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestIdentityInterface.cpp, строка 8 · function

```
void FTestIdentityInterface::Test(UWorld * InWorld,const FOnlineAccountCredentials & InAccountCredentials,bool bOnlyRunLogoutTest)
```

AST · строки 8–36

```
11 Если (bOnlyRunLogoutTest)
13   Записывает в bRunLoginTest значение false
14   Записывает в bRunLogoutTest значение true
17 Записывает в AccountCredentials значение InAccountCredentials
18 Записывает в OnlineIdentity значение Online::GetIdentityInterface(InWorld, SubsystemName.Len() ? FName(*SubsystemName, FNAME_Find) : NAME_None)
19 Если (OnlineIdentity.IsValid())
22   Записывает в OnLoginCompleteDelegateHandle значение OnlineIdentity->AddOnLoginCompleteDelegate_Handle(LocalUserIdx, OnLoginCompleteDelegate)
23   Записывает в OnLogoutCompleteDelegateHandle значение OnlineIdentity->AddOnLogoutCompleteDelegate_Handle(LocalUserIdx, OnLogoutCompleteDelegate)
26   Вызывает StartNextTest()
28 Иначе
30   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Failed to get online identity interface for %s"), *SubsystemName)
34   Вызывает FinishTest()
```

<a id="sym-559685"></a>

## FTestIdentityInterface::StartNextTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestIdentityInterface.cpp, строка 38 · function

```
void FTestIdentityInterface::StartNextTest()
```

AST · строки 38–55

```
40 Если (bRunLoginTest)
43   Вызывает OnlineIdentity->Login(LocalUserIdx, AccountCredentials)
45 Иначе
45   Если (bRunLogoutTest)
47     Вызывает IsTheUserLoggedIn()
48     Вызывает OnlineIdentity->Logout(LocalUserIdx)
50   Иначе
53     Вызывает FinishTest()
```

<a id="sym-559686"></a>

## FTestIdentityInterface::FinishTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestIdentityInterface.cpp, строка 57 · function

```
void FTestIdentityInterface::FinishTest()
```

AST · строки 57–67

```
59 Если (OnlineIdentity.IsValid())
62   Вызывает OnlineIdentity->ClearOnLoginCompleteDelegate_Handle(LocalUserIdx, OnLoginCompleteDelegateHandle)
63   Вызывает OnlineIdentity->ClearOnLogoutCompleteDelegate_Handle(LocalUserIdx, OnLogoutCompleteDelegateHandle)
65 Вызывает SetTestStatus(true)
66 Операция — delete this
```

<a id="sym-559687"></a>

## FTestIdentityInterface::OnLoginComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestIdentityInterface.cpp, строка 69 · function

```
void FTestIdentityInterface::OnLoginComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UserId,const FString & Error)
```

AST · строки 69–89

```
71 Если (bWasSuccessful)
73   Вызывает UE_LOG_ONLINE_IDENTITY(Display, TEXT("Successful logged in user. UserId=[%s] "), *UserId.ToDebugString())
77   Записывает в UserInfo значение OnlineIdentity->GetUserAccount(UserId)
79 Иначе
81   Вызывает UE_LOG_ONLINE_IDENTITY(Error, TEXT("Failed to log in new user. Error=[%s]"), *Error)
86 Записывает в bRunLoginTest значение false
88 Вызывает StartNextTest()
```

<a id="sym-559688"></a>

## FTestIdentityInterface::OnLogoutComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestIdentityInterface.cpp, строка 91 · function

```
void FTestIdentityInterface::OnLogoutComplete(int32 LocalUserNum,bool bWasSuccessful)
```

AST · строки 91–113

```
93 Если (bWasSuccessful)
95   Вызывает UE_LOG_ONLINE_IDENTITY(Display, TEXT("Successful logged out user. LocalUserNum=[%d] "), LocalUserNum)
98 Иначе
98   Если (!bIsUserLoggedIn)
100     Вызывает UE_LOG_ONLINE_IDENTITY(Display, TEXT("User is not logged in to be able to be logged out."))
103   Иначе
105     Вызывает UE_LOG_ONLINE_IDENTITY(Error, TEXT("Failed to log out user."))
108 Вызывает UserInfo.Reset()
110 Записывает в bRunLogoutTest значение false
112 Вызывает StartNextTest()
```

<a id="sym-559689"></a>

## FTestIdentityInterface::GetTestStatus

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestIdentityInterface.cpp, строка 115 · function

```
bool FTestIdentityInterface::GetTestStatus() const
```

AST · строки 115–118

```
117 Возвращает bIsTestFinished
```

<a id="sym-559690"></a>

## FTestIdentityInterface::SetTestStatus

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestIdentityInterface.cpp, строка 120 · function

```
void FTestIdentityInterface::SetTestStatus(const bool & NewStatus)
```

Выполняет присваивание bIsTestFinished из NewStatus. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–123

```
122 Записывает в bIsTestFinished значение NewStatus
```

<a id="sym-559691"></a>

## FTestIdentityInterface::IsTheUserLoggedIn

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestIdentityInterface.cpp, строка 125 · function

```
bool FTestIdentityInterface::IsTheUserLoggedIn()
```

AST · строки 125–141

```
128 Объявляет — IOnlineIdentityPtr TempInterfacePointer = Online::GetIdentityInterface( GEngine->GetWorld(), SubsystemName.Len() ? FName( *SubsystemName, FNAME_Find ) : NAME_None );
132 Объявляет — ELoginStatus::Type CurrentLoginStatus = TempInterfacePointer->GetLoginStatus(LocalUserIdx);
133 Записывает в bIsUserLoggedIn значение false
135 Если ( CurrentLoginStatus == ELoginStatus::LoggedIn )
137   Записывает в bIsUserLoggedIn значение true
140 Возвращает bIsUserLoggedIn
```

<a id="sym-559692"></a>

## FTestIdentityInterface::FTestIdentityInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestIdentityInterface.h, строка 45 · function

```
FTestIdentityInterface::FTestIdentityInterface()
```

AST · строки 45–49

```
46 Инициализирует — : SubsystemName() , LocalUserIdx(0)
48 Пустое тело функции.
```

<a id="sym-559693"></a>

## FTestIdentityInterface::StartNextTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestIdentityInterface.h, строка 54 · prototype

```
void FTestIdentityInterface::StartNextTest()
```

[Разбор связанной реализации](symbols-0560.md#sym-559685)

Комментарий исходника

```
Step through the various tests that should be run and initiate the next one
```

<a id="sym-559694"></a>

## FTestIdentityInterface::FinishTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestIdentityInterface.h, строка 59 · prototype

```
void FTestIdentityInterface::FinishTest()
```

[Разбор связанной реализации](symbols-0560.md#sym-559686)

Комментарий исходника

```
Finish/cleanup the tests
```

<a id="sym-559695"></a>

## FTestIdentityInterface::OnLoginComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestIdentityInterface.h, строка 64 · prototype

```
void FTestIdentityInterface::OnLoginComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UserId,const FString & Error)
```

[Разбор связанной реализации](symbols-0560.md#sym-559687)

Комментарий исходника

```
See OnlineIdentityInterface
```

<a id="sym-559696"></a>

## FTestIdentityInterface::OnLogoutComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestIdentityInterface.h, строка 65 · prototype

```
void FTestIdentityInterface::OnLogoutComplete(int32 LocalUserNum,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559688)

<a id="sym-559697"></a>

## FTestIdentityInterface::FTestIdentityInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestIdentityInterface.h, строка 73 · function

```
FTestIdentityInterface::FTestIdentityInterface(const FString & InSubsystemName)
```

AST · строки 73–83

```
74 Инициализирует — : SubsystemName(InSubsystemName) , OnlineIdentity(NULL) , OnLoginCompleteDelegate(FOnLoginCompleteDelegate::CreateRaw(this, &FTestIdentityInterface::OnLoginComplete)) , OnLogoutCompleteDelegate(FOnLogoutCompleteDelegate::CreateRaw(this, &FTestIdentityInterface::OnLogoutComplete)) , bRunLoginTest(true) , bRunLogoutTest(false) , LocalUserIdx(0) , bIsTestFinished(false)
82 Пустое тело функции.
```

<a id="sym-559698"></a>

## FTestIdentityInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestIdentityInterface.h, строка 88 · prototype

```
void FTestIdentityInterface::Test(UWorld * InWorld,const FOnlineAccountCredentials & InAccountCredentials,bool bOnlyRunLogoutTest=false)
```

[Разбор связанной реализации](symbols-0560.md#sym-559684)

Комментарий исходника

```
Kicks off all of the testing process
```

<a id="sym-559699"></a>

## FTestIdentityInterface::GetTestStatus

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestIdentityInterface.h, строка 93 · prototype

```
bool FTestIdentityInterface::GetTestStatus() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559689)

Комментарий исходника

```
Used to get and set the private variables.
```

<a id="sym-559700"></a>

## FTestIdentityInterface::SetTestStatus

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestIdentityInterface.h, строка 94 · prototype

```
void FTestIdentityInterface::SetTestStatus(const bool & NewStatus)
```

[Разбор связанной реализации](symbols-0560.md#sym-559690)

<a id="sym-559701"></a>

## FTestIdentityInterface::IsTheUserLoggedIn

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestIdentityInterface.h, строка 96 · prototype

```
bool FTestIdentityInterface::IsTheUserLoggedIn()
```

[Разбор связанной реализации](symbols-0560.md#sym-559691)

<a id="sym-559702"></a>

## TestKeyValuePairs

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestKeyValuePairs.cpp, строка 9 · function

```
void TestKeyValuePairs()
```

AST · строки 9–212

```
11 Объявляет — bool bSuccess = true;
13 Объявляет — TArray<uint8> TestData;
14 Вызывает TestData.Add((uint8)200)
16 Операция — typedef FOnlineKeyValuePairs<FName, FVariantData> TestDataType;
17 Объявляет — TestDataType TestKeyValuePairs;
20 Вызывает TestKeyValuePairs.Add(TEXT("INTValue"), FVariantData(512))
21 Вызывает TestKeyValuePairs.Add(TEXT("FLOATValue"), FVariantData(512.0f))
22 Вызывает TestKeyValuePairs.Add(TEXT("QWORDValue"), FVariantData((uint64)512))
23 Вызывает TestKeyValuePairs.Add(TEXT("DOUBLEValue"), FVariantData(512000.0))
24 Вызывает TestKeyValuePairs.Add(TEXT("STRINGValue"), FVariantData(TEXT("This Is A Test!")))
25 Вызывает TestKeyValuePairs.Add(TEXT("BLOBValue"), FVariantData(TestData))
27 Вызывает UE_LOG_ONLINE(Display, TEXT("ConstIterator"))
28 Цикл — for (TestDataType::TConstIterator It(TestKeyValuePairs); It; ++It)
30   Вызывает UE_LOG_ONLINE(Display, TEXT("%s = %s"), *It.Key().ToString(), *It.Value().ToString())
33 Вызывает UE_LOG_ONLINE(Display, TEXT("Iterator"))
34 Цикл — for (TestDataType::TIterator It(TestKeyValuePairs); It; ++It)
36   Вызывает UE_LOG_ONLINE(Display, TEXT("Iterator %s = %s"), *It.Key().ToString(), *It.Value().ToString())
39 Вызывает UE_LOG_ONLINE(Display, TEXT("Finding all elements"))
40 Если (TestKeyValuePairs.Find(TEXT("INTValue")) == NULL)
42   Записывает в bSuccess значение false
44 Если (TestKeyValuePairs.Find(TEXT("FLOATValue")) == NULL)
46   Записывает в bSuccess значение false
48 Если (TestKeyValuePairs.Find(TEXT("QWORDValue")) == NULL)
50   Записывает в bSuccess значение false
52 Если (TestKeyValuePairs.Find(TEXT("DOUBLEValue")) == NULL)
54   Записывает в bSuccess значение false
56 Если (TestKeyValuePairs.Find(TEXT("STRINGValue")) == NULL)
58   Записывает в bSuccess значение false
60 Если (TestKeyValuePairs.Find(TEXT("BLOBValue")) == NULL)
62   Записывает в bSuccess значение false
65 Если (!bSuccess)
67   Вызывает UE_LOG_ONLINE(Display, TEXT("Not all elements found!"))
70 Вызывает TestKeyValuePairs.Remove(TEXT("INTValue"))
71 Вызывает TestKeyValuePairs.Remove(TEXT("BLOBValue"))
73 Вызывает UE_LOG_ONLINE(Display, TEXT("Iterator AFTER removing int32 and Blob elements"))
74 Цикл — for (TestDataType::TIterator It(TestKeyValuePairs); It; ++It)
76   Вызывает UE_LOG_ONLINE(Display, TEXT("Iterator %s = %s"), *It.Key().ToString(), *It.Value().ToString())
79 Вызывает TestKeyValuePairs.Empty()
80 Вызывает UE_LOG_ONLINE(Display, TEXT("Iterator AFTER emptying structure"))
81 Цикл — for (TestDataType::TIterator It(TestKeyValuePairs); It; ++It)
83   Вызывает UE_LOG_ONLINE(Display, TEXT("Iterator %s = %s"), *It.Key().ToString(), *It.Value().ToString())
86 Записывает в bSuccess значение TestKeyValuePairs.Num() == 0 ? true : false
89 Объявляет — FVariantData OrigKeyValuePair;
90 Объявляет — FVariantData CopyValue;
94 Объявляет — int32 OutValue = 0;
95 Объявляет — int32 TestValue = 5;
96 Вызывает OrigKeyValuePair.SetValue(TestValue)
97 Вызывает OrigKeyValuePair.GetValue(OutValue)
98 Записывает в bSuccess значение bSuccess && (OutValue == TestValue)
100 Записывает в CopyValue значение OrigKeyValuePair
101 Вызывает UE_LOG_ONLINE(Display, TEXT("int32 Test %s == %s"), *OrigKeyValuePair.ToString(), *CopyValue.ToString())
103 Вызывает OrigKeyValuePair.Increment<int32,EOnlineKeyValuePairDataType::Int32>((int32)1)
104 Вызывает UE_LOG_ONLINE(Display, TEXT("+1 Now is %s"), *OrigKeyValuePair.ToString())
106 Вызывает OrigKeyValuePair.Decrement<int32,EOnlineKeyValuePairDataType::Int32>((int32)1)
107 Вызывает UE_LOG_ONLINE(Display, TEXT("-1 Now is %s"), *OrigKeyValuePair.ToString())
109 Записывает в bSuccess значение bSuccess && (OrigKeyValuePair == CopyValue)
110 Записывает в bSuccess значение bSuccess && OrigKeyValuePair.FromString(TEXT("5"))
111 Вызывает UE_LOG_ONLINE(Display, TEXT("int32 Test %s == %s"), *OrigKeyValuePair.ToString(), *CopyValue.ToString())
116 Объявляет — float OutValue = 0.0f;
117 Объявляет — float TestValue = 5.0f;
118 Вызывает OrigKeyValuePair.SetValue(TestValue)
119 Вызывает OrigKeyValuePair.GetValue(OutValue)
120 Записывает в bSuccess значение bSuccess && (OutValue == TestValue)
122 Записывает в CopyValue значение OrigKeyValuePair
123 Вызывает UE_LOG_ONLINE(Display, TEXT("float Test %s == %s"), *OrigKeyValuePair.ToString(), *CopyValue.ToString())
125 Вызывает OrigKeyValuePair.Increment<float,EOnlineKeyValuePairDataType::Float>(1.0f)
126 Вызывает UE_LOG_ONLINE(Display, TEXT("+1 Now is %s"), *OrigKeyValuePair.ToString())
128 Вызывает OrigKeyValuePair.Decrement<float,EOnlineKeyValuePairDataType::Float>(1.0f)
129 Вызывает UE_LOG_ONLINE(Display, TEXT("-1 Now is %s"), *OrigKeyValuePair.ToString())
131 Записывает в bSuccess значение bSuccess && (OrigKeyValuePair == CopyValue)
132 Записывает в bSuccess значение bSuccess && OrigKeyValuePair.FromString(TEXT("5.0"))
133 Вызывает UE_LOG_ONLINE(Display, TEXT("float Test %s == %s"), *OrigKeyValuePair.ToString(), *CopyValue.ToString())
138 Объявляет — double OutValue = 0.0;
139 Объявляет — double TestValue = 5.0;
140 Вызывает OrigKeyValuePair.SetValue(TestValue)
141 Вызывает OrigKeyValuePair.GetValue(OutValue)
142 Записывает в bSuccess значение bSuccess && (OutValue == TestValue)
144 Записывает в CopyValue значение OrigKeyValuePair
145 Вызывает UE_LOG_ONLINE(Display, TEXT("double Test %s == %s"), *OrigKeyValuePair.ToString(), *CopyValue.ToString())
147 Вызывает OrigKeyValuePair.Increment<double,EOnlineKeyValuePairDataType::Double>(1.0)
148 Вызывает UE_LOG_ONLINE(Display, TEXT("+1 Now is %s"), *OrigKeyValuePair.ToString())
150 Вызывает OrigKeyValuePair.Decrement<double,EOnlineKeyValuePairDataType::Double>(1.0)
151 Вызывает UE_LOG_ONLINE(Display, TEXT("-1 Now is %s"), *OrigKeyValuePair.ToString())
153 Записывает в bSuccess значение bSuccess && (OrigKeyValuePair == CopyValue)
154 Записывает в bSuccess значение bSuccess && OrigKeyValuePair.FromString(TEXT("5.0"))
155 Вызывает UE_LOG_ONLINE(Display, TEXT("double Test %s == %s"), *OrigKeyValuePair.ToString(), *CopyValue.ToString())
160 Объявляет — uint64 OutValue = 0;
161 Объявляет — uint64 TestValue = 524288;
162 Вызывает OrigKeyValuePair.SetValue(TestValue)
163 Вызывает OrigKeyValuePair.GetValue(OutValue)
164 Записывает в bSuccess значение bSuccess && (OutValue == TestValue)
166 Записывает в CopyValue значение OrigKeyValuePair
167 Вызывает UE_LOG_ONLINE(Display, TEXT("uint64 Test %s == %s"), *OrigKeyValuePair.ToString(), *CopyValue.ToString())
169 Вызывает OrigKeyValuePair.Increment<uint64,EOnlineKeyValuePairDataType::Int64>(1)
170 Вызывает UE_LOG_ONLINE(Display, TEXT("+1 Now is %s"), *OrigKeyValuePair.ToString())
172 Вызывает OrigKeyValuePair.Decrement<uint64,EOnlineKeyValuePairDataType::Int64>(1)
173 Вызывает UE_LOG_ONLINE(Display, TEXT("-1 Now is %s"), *OrigKeyValuePair.ToString())
175 Записывает в bSuccess значение bSuccess && (OrigKeyValuePair == CopyValue)
176 Записывает в bSuccess значение bSuccess && OrigKeyValuePair.FromString(TEXT("524288"))
177 Вызывает UE_LOG_ONLINE(Display, TEXT("uint64 Test %s == %s"), *OrigKeyValuePair.ToString(), *CopyValue.ToString())
182 Объявляет — FString OutValue;
183 Объявляет — FString TestValue(TEXT("This is a test!"));
184 Вызывает OrigKeyValuePair.SetValue(TestValue)
185 Вызывает OrigKeyValuePair.GetValue(OutValue)
186 Записывает в bSuccess значение bSuccess && (OutValue == TestValue)
188 Записывает в CopyValue значение OrigKeyValuePair
189 Записывает в bSuccess значение bSuccess && (OrigKeyValuePair == CopyValue)
190 Вызывает UE_LOG_ONLINE(Display, TEXT("STRING Test %s == %s"), *OrigKeyValuePair.ToString(), *CopyValue.ToString())
195 Объявляет — TArray<uint8> OutValue;
196 Объявляет — TArray<uint8> TestValue;
197 Цикл — for (int32 i=0; i<512; i++)
199   Вызывает TestValue.Add(FMath::Rand() % 255)
202 Вызывает OrigKeyValuePair.SetValue(TestValue)
203 Вызывает OrigKeyValuePair.GetValue(OutValue)
204 Записывает в bSuccess значение bSuccess && (OutValue == TestValue)
206 Записывает в CopyValue значение OrigKeyValuePair
207 Записывает в bSuccess значение bSuccess && (OrigKeyValuePair == CopyValue)
208 Вызывает UE_LOG_ONLINE(Display, TEXT("BLOB Test %s == %s"), *OrigKeyValuePair.ToString(), *CopyValue.ToString())
211 Вызывает UE_LOG_ONLINE(Warning, TEXT("KeyValuePairTest: %s!"), bSuccess ? TEXT("PASSED") : TEXT("FAILED"))
```

<a id="sym-559703"></a>

## TestLeaderboardWrite::TestLeaderboardWrite

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.cpp, строка 15 · function

```
TestLeaderboardWrite::TestLeaderboardWrite()
```

AST · строки 15–23

```
18 Операция — new (LeaderboardNames) FString("TestLeaderboard")
19 Записывает в RatedStat значение FString("TestIntStat1")
20 Записывает в DisplayFormat значение ELeaderboardFormat::Number
21 Записывает в SortMethod значение ELeaderboardSort::Descending
22 Записывает в UpdateMethod значение ELeaderboardUpdateMethod::KeepBest
```

<a id="sym-559704"></a>

## TestLeaderboardRead::TestLeaderboardRead

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.cpp, строка 32 · function

```
TestLeaderboardRead::TestLeaderboardRead(const FString & InLeaderboardName,const FString & InSortedColumn,const TMap<FString,EOnlineKeyValuePairDataType::Type> & InColumns)
```

AST · строки 32–41

```
34 Записывает в LeaderboardName значение InLeaderboardName
35 Записывает в SortedColumn значение InSortedColumn
37 Перебор — for (TPair<FString, EOnlineKeyValuePairDataType::Type> Column : InColumns)
39   Операция — new (ColumnMetadata) FColumnMetaData(Column.Key, Column.Value)
```

<a id="sym-559705"></a>

## FTestLeaderboardInterface::FTestLeaderboardInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.cpp, строка 44 · function

```
FTestLeaderboardInterface::FTestLeaderboardInterface(const FString & InSubsystem)
```

AST · строки 44–57

```
44 Инициализирует — : Subsystem(InSubsystem), bOverallSuccess(true), bReadLeaderboardAttempted(false), Leaderboards(NULL), TestPhase(0), LastTestPhase(-1)
53 Записывает в LeaderboardFlushDelegate значение FOnLeaderboardFlushCompleteDelegate::CreateRaw(this, &FTestLeaderboardInterface::OnLeaderboardFlushComplete)
54 Записывает в LeaderboardReadCompleteDelegate значение FOnLeaderboardReadCompleteDelegate::CreateRaw(this, &FTestLeaderboardInterface::OnLeaderboardReadComplete)
55 Записывает в LeaderboardReadRankCompleteDelegate значение FOnLeaderboardReadCompleteDelegate::CreateRaw(this, &FTestLeaderboardInterface::OnLeaderboardRankReadComplete)
56 Записывает в LeaderboardReadRankUserCompleteDelegate значение FOnLeaderboardReadCompleteDelegate::CreateRaw(this, &FTestLeaderboardInterface::OnLeaderboardUserRankReadComplete)
```

<a id="sym-559706"></a>

## FTestLeaderboardInterface::~FTestLeaderboardInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.cpp, строка 59 · function

```
FTestLeaderboardInterface::~FTestLeaderboardInterface()
```

AST · строки 59–70

```
61 Если (Leaderboards.IsValid())
63   Вызывает Leaderboards->ClearOnLeaderboardReadCompleteDelegate_Handle(LeaderboardReadCompleteDelegateHandle)
64   Вызывает Leaderboards->ClearOnLeaderboardReadCompleteDelegate_Handle(LeaderboardReadRankCompleteDelegateHandle)
65   Вызывает Leaderboards->ClearOnLeaderboardReadCompleteDelegate_Handle(LeaderboardReadRankUserCompleteDelegateHandle)
66   Вызывает Leaderboards->ClearOnLeaderboardFlushCompleteDelegate_Handle(LeaderboardFlushDelegateHandle)
69 Записывает в Leaderboards значение NULL
```

<a id="sym-559707"></a>

## FTestLeaderboardInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.cpp, строка 72 · function

```
void FTestLeaderboardInterface::Test(UWorld * InWorld,const FString & InLeaderboardName,const FString & InColumnName,TMap<FString,EOnlineKeyValuePairDataType::Type> && InColumns,const FString & InUserId)
```

AST · строки 72–102

```
74 Записывает в FindRankUserId значение InUserId
75 Записывает в OnlineSub значение Online::GetSubsystem(InWorld, FName(*Subsystem))
76 Если (!OnlineSub)
78   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Failed to get online subsystem for %s"), *Subsystem)
80   Записывает в bOverallSuccess значение false
81   Завершает вызов без значения
84 Если (OnlineSub->GetIdentityInterface().IsValid())
86   Записывает в UserId значение OnlineSub->GetIdentityInterface()->GetUniquePlayerId(0)
90 Записывает в Leaderboards значение OnlineSub->GetLeaderboardsInterface()
91 Если (!Leaderboards.IsValid())
93   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Failed to get online leaderboards interface for %s"), *Subsystem)
95   Записывает в bOverallSuccess значение false
96   Завершает вызов без значения
99 Записывает в LeaderboardName значение InLeaderboardName
100 Записывает в SortedColumn значение InColumnName
101 Записывает в Columns значение MoveTemp(InColumns)
```

<a id="sym-559708"></a>

## FTestLeaderboardInterface::TestFromConfig

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.cpp, строка 104 · function

```
void FTestLeaderboardInterface::TestFromConfig(UWorld * InWorld)
```

AST · строки 104–194

```
106 Записывает в OnlineSub значение Online::GetSubsystem(InWorld, FName(*Subsystem))
107 Если (!OnlineSub)
109   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Failed to get online subsystem for %s"), *Subsystem)
111   Записывает в bOverallSuccess значение false
112   Завершает вызов без значения
115 Если (OnlineSub->GetIdentityInterface().IsValid())
117   Записывает в UserId значение OnlineSub->GetIdentityInterface()->GetUniquePlayerId(0)
121 Записывает в Leaderboards значение OnlineSub->GetLeaderboardsInterface()
122 Если (!Leaderboards.IsValid())
124   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Failed to get online leaderboards interface for %s"), *Subsystem)
126   Записывает в bOverallSuccess значение false
127   Завершает вызов без значения
130 Объявляет — FString ConfigLeaderboardName;
131 Объявляет — FString ConfigSortedColumn;
132 Объявляет — TArray<FString> ConfigAllColumns;
133 Объявляет — TArray<FString> ConfigAllColumnTypes;
134 Объявляет — FString ConfigWriteColumnName;
135 Объявляет — FString ConfigUserLookup;
137 Если (!GConfig->GetString(TEXT("TestLeaderboardInterface"), TEXT("LeaderboardName"), ConfigLeaderboardName, GEngineIni))
139   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Config setup for leaderboards had no LeaderboardName!"))
140   Записывает в bOverallSuccess значение false
141   Завершает вызов без значения
144 Если (!GConfig->GetString(TEXT("TestLeaderboardInterface"), TEXT("LeaderboardSortedColumn"), ConfigSortedColumn, GEngineIni))
146   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Config setup for leaderboards had no LeaderboardSortedColumn!"))
147   Записывает в bOverallSuccess значение false
148   Завершает вызов без значения
151 Если (!GConfig->GetArray(TEXT("TestLeaderboardInterface"), TEXT("LeaderboardColumns"), ConfigAllColumns, GEngineIni))
153   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Config setup for leaderboards had no LeaderboardColumns!"))
154   Записывает в bOverallSuccess значение false
155   Завершает вызов без значения
158 Если (!GConfig->GetArray(TEXT("TestLeaderboardInterface"), TEXT("LeaderboardColumnTypes"), ConfigAllColumnTypes, GEngineIni))
160   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Config setup for leaderboards had no LeaderboardColumnTypes!"))
161   Записывает в bOverallSuccess значение false
162   Завершает вызов без значения
165 Если (!GConfig->GetString(TEXT("TestLeaderboardInterface"), TEXT("LeaderboardWriteColumnName"), ConfigWriteColumnName, GEngineIni))
170 Если (!GConfig->GetString(TEXT("TestLeaderboardInterface"), TEXT("LeaderboardUserIdLookup"), ConfigUserLookup, GEngineIni))
175 Если (ConfigAllColumns.Num() != ConfigAllColumnTypes.Num())
177   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Differing numbers of columns vs column types!!"))
178   Записывает в bOverallSuccess значение false
179   Завершает вызов без значения
182 Записывает в LeaderboardName значение ConfigLeaderboardName
183 Записывает в SortedColumn значение ConfigSortedColumn
184 Записывает в WriteColumn значение ConfigWriteColumnName
185 Записывает в FindRankUserId значение ConfigUserLookup
187 Цикл — for(int i = 0; i < ConfigAllColumns.Num(); i++)
189   Объявляет — FString& ColumnName = ConfigAllColumns[i];
190   Объявляет — FString& ColumnType = ConfigAllColumnTypes[i];
192   Вызывает Columns.Add(ColumnName, EOnlineKeyValuePairDataType::FromString(ColumnType))
```

<a id="sym-559709"></a>

## FTestLeaderboardInterface::WriteLeaderboards

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.cpp, строка 196 · function

```
void FTestLeaderboardInterface::WriteLeaderboards()
```

AST · строки 196–207

```
198 Объявляет — TestLeaderboardWrite WriteObject;
201 Вызывает WriteObject.SetIntStat(FString("TestIntStat1"), 50)
202 Вызывает WriteObject.SetFloatStat(FString("TestFloatStat1"), 99.5f)
205 Вызывает Leaderboards->WriteLeaderboards(TEXT("TEST"), *UserId, WriteObject)
206 Операция — TestPhase++
```

<a id="sym-559710"></a>

## FTestLeaderboardInterface::OnLeaderboardFlushComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.cpp, строка 209 · function

```
void FTestLeaderboardInterface::OnLeaderboardFlushComplete(FName SessionName,bool bWasSuccessful)
```

AST · строки 209–216

```
211 Вызывает UE_LOG_ONLINE_LEADERBOARD(Verbose, TEXT("OnLeaderboardFlushComplete Session: %s bWasSuccessful: %d"), *SessionName.ToString(), bWasSuccessful)
212 Записывает в bOverallSuccess значение bOverallSuccess && bWasSuccessful
214 Вызывает Leaderboards->ClearOnLeaderboardFlushCompleteDelegate_Handle(LeaderboardFlushDelegateHandle)
215 Операция — TestPhase++
```

<a id="sym-559711"></a>

## FTestLeaderboardInterface::FlushLeaderboards

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.cpp, строка 218 · function

```
void FTestLeaderboardInterface::FlushLeaderboards()
```

AST · строки 218–222

```
220 Записывает в LeaderboardFlushDelegateHandle значение Leaderboards->AddOnLeaderboardFlushCompleteDelegate_Handle(LeaderboardFlushDelegate)
221 Вызывает Leaderboards->FlushLeaderboards(TEXT("TEST"))
```

<a id="sym-559712"></a>

## FTestLeaderboardInterface::PrintLeaderboards

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.cpp, строка 224 · function

```
void FTestLeaderboardInterface::PrintLeaderboards()
```

AST · строки 224–236

```
226 Цикл — for (int32 RowIdx = 0; RowIdx < ReadObject->Rows.Num(); ++RowIdx)
228   Объявляет — const FOnlineStatsRow& StatsRow = ReadObject->Rows[RowIdx];
229   Вызывает UE_LOG_ONLINE_LEADERBOARD(Log, TEXT("   Leaderboard stats for: Nickname = %s, Rank = %d"), *StatsRow.NickName, StatsRow.Rank)
231   Цикл — for (FStatsColumnArray::TConstIterator It(StatsRow.Columns); It; ++It)
233     Вызывает UE_LOG_ONLINE_LEADERBOARD(Log, TEXT("     %s = %s"), *It.Key(), *It.Value().ToString())
```

<a id="sym-559713"></a>

## FTestLeaderboardInterface::OnLeaderboardReadComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.cpp, строка 238 · function

```
void FTestLeaderboardInterface::OnLeaderboardReadComplete(bool bWasSuccessful)
```

AST · строки 238–248

```
240 Вызывает UE_LOG_ONLINE_LEADERBOARD(Verbose, TEXT("OnLeaderboardReadComplete bWasSuccessful: %d"), bWasSuccessful)
241 Записывает в bOverallSuccess значение bOverallSuccess && (bReadLeaderboardAttempted == bWasSuccessful)
243 Вызывает PrintLeaderboards()
245 Вызывает Leaderboards->ClearOnLeaderboardReadCompleteDelegate_Handle(LeaderboardReadCompleteDelegateHandle)
246 Записывает в bReadLeaderboardAttempted значение false
247 Операция — TestPhase++
```

<a id="sym-559714"></a>

## FTestLeaderboardInterface::OnLeaderboardRankReadComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.cpp, строка 250 · function

```
void FTestLeaderboardInterface::OnLeaderboardRankReadComplete(bool bWasSuccessful)
```

AST · строки 250–260

```
252 Вызывает UE_LOG_ONLINE_LEADERBOARD(Verbose, TEXT("OnLeaderboardRankReadComplete bWasSuccessful: %d"), bWasSuccessful)
253 Записывает в bOverallSuccess значение bOverallSuccess && (bReadLeaderboardAttempted == bWasSuccessful)
255 Вызывает PrintLeaderboards()
257 Вызывает Leaderboards->ClearOnLeaderboardReadCompleteDelegate_Handle(LeaderboardReadRankCompleteDelegateHandle)
258 Записывает в bReadLeaderboardAttempted значение false
259 Операция — TestPhase++
```

<a id="sym-559715"></a>

## FTestLeaderboardInterface::OnLeaderboardUserRankReadComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.cpp, строка 262 · function

```
void FTestLeaderboardInterface::OnLeaderboardUserRankReadComplete(bool bWasSuccessful)
```

AST · строки 262–272

```
264 Вызывает UE_LOG_ONLINE_LEADERBOARD(Verbose, TEXT("OnLeaderboardUserRankReadComplete bWasSuccessful: %d"), bWasSuccessful)
265 Записывает в bOverallSuccess значение bOverallSuccess && (bReadLeaderboardAttempted == bWasSuccessful)
267 Вызывает PrintLeaderboards()
269 Вызывает Leaderboards->ClearOnLeaderboardReadCompleteDelegate_Handle(LeaderboardReadRankUserCompleteDelegateHandle)
270 Записывает в bReadLeaderboardAttempted значение false
271 Операция — TestPhase++
```

<a id="sym-559716"></a>

## FTestLeaderboardInterface::ReadLeaderboards

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.cpp, строка 274 · function

```
void FTestLeaderboardInterface::ReadLeaderboards()
```

AST · строки 274–284

```
276 Записывает в ReadObject значение MakeShareable(new TestLeaderboardRead(LeaderboardName, SortedColumn, Columns))
277 Объявляет — FOnlineLeaderboardReadRef ReadObjectRef = ReadObject.ToSharedRef();
279 Объявляет — TArray<FUniqueNetIdRef> QueryPlayers;
280 Вызывает QueryPlayers.Add(UserId.ToSharedRef())
282 Записывает в LeaderboardReadCompleteDelegateHandle значение Leaderboards->AddOnLeaderboardReadCompleteDelegate_Handle(LeaderboardReadCompleteDelegate)
283 Записывает в bReadLeaderboardAttempted значение Leaderboards->ReadLeaderboards(QueryPlayers, ReadObjectRef)
```

<a id="sym-559717"></a>

## FTestLeaderboardInterface::ReadLeaderboardsFriends

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.cpp, строка 286 · function

```
void FTestLeaderboardInterface::ReadLeaderboardsFriends()
```

AST · строки 286–293

```
288 Записывает в ReadObject значение MakeShareable(new TestLeaderboardRead(LeaderboardName, SortedColumn, Columns))
289 Объявляет — FOnlineLeaderboardReadRef ReadObjectRef = ReadObject.ToSharedRef();
291 Записывает в LeaderboardReadCompleteDelegateHandle значение Leaderboards->AddOnLeaderboardReadCompleteDelegate_Handle(LeaderboardReadCompleteDelegate)
292 Записывает в bReadLeaderboardAttempted значение Leaderboards->ReadLeaderboardsForFriends(0, ReadObjectRef)
```

<a id="sym-559718"></a>

## FTestLeaderboardInterface::ReadLeaderboardsRank

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.cpp, строка 295 · function

```
void FTestLeaderboardInterface::ReadLeaderboardsRank(int32 Rank,int32 Range)
```

AST · строки 295–302

```
297 Записывает в ReadObject значение MakeShareable(new TestLeaderboardRead(LeaderboardName, SortedColumn, Columns))
298 Объявляет — FOnlineLeaderboardReadRef ReadObjectRef = ReadObject.ToSharedRef();
300 Записывает в LeaderboardReadRankCompleteDelegateHandle значение Leaderboards->AddOnLeaderboardReadCompleteDelegate_Handle(LeaderboardReadRankCompleteDelegate)
301 Записывает в bReadLeaderboardAttempted значение Leaderboards->ReadLeaderboardsAroundRank(Rank, Range, ReadObjectRef)
```

<a id="sym-559719"></a>

## FTestLeaderboardInterface::ReadLeaderboardsUser

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.cpp, строка 304 · function

```
void FTestLeaderboardInterface::ReadLeaderboardsUser(const FUniqueNetId & InUserId,int32 Range)
```

AST · строки 304–331

```
306 Если (!OnlineSub || !OnlineSub->GetIdentityInterface().IsValid())
308   Записывает в bOverallSuccess значение false
309   Операция — ++TestPhase
310   Завершает вызов без значения
313 Записывает в ReadObject значение MakeShareable(new TestLeaderboardRead(LeaderboardName, SortedColumn, Columns))
314 Объявляет — FOnlineLeaderboardReadRef ReadObjectRef = ReadObject.ToSharedRef();
317 Объявляет — FUniqueNetIdPtr ArbitraryId = OnlineSub->GetIdentityInterface()->CreateUniquePlayerId(InUserId.ToString());
319 Если (ArbitraryId.IsValid())
321   Записывает в LeaderboardReadRankUserCompleteDelegateHandle значение Leaderboards->AddOnLeaderboardReadCompleteDelegate_Handle(LeaderboardReadRankUserCompleteDelegate)
322   Записывает в bReadLeaderboardAttempted значение Leaderboards->ReadLeaderboardsAroundUser(ArbitraryId.ToSharedRef(), Range, ReadObjectRef)
324 Иначе
326   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Cannot run the leaderboards around user test as it failed to start. UserId not valid"))
327   Записывает в bOverallSuccess значение false
328   Вызывает Leaderboards->ClearOnLeaderboardReadCompleteDelegate_Handle(LeaderboardReadRankUserCompleteDelegateHandle)
329   Операция — ++TestPhase
```

<a id="sym-559720"></a>

## FTestLeaderboardInterface::ReadLeaderboardsUser

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.cpp, строка 333 · function

```
void FTestLeaderboardInterface::ReadLeaderboardsUser(int32 Range)
```

AST · строки 333–337

```
335 Объявляет — FUniqueNetIdRef FindUser = OnlineSub->GetIdentityInterface()->CreateUniquePlayerId(FindRankUserId).ToSharedRef();
336 Вызывает ReadLeaderboardsUser(*FindUser, Range)
```

<a id="sym-559721"></a>

## FTestLeaderboardInterface::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.cpp, строка 339 · function

```
bool FTestLeaderboardInterface::Tick(float DeltaTime)
```

AST · строки 339–408

```
341 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FTestLeaderboardInterface_Tick)
343 Если (TestPhase != LastTestPhase)
345   Если (!bOverallSuccess)
347     Вызывает UE_LOG_ONLINE_LEADERBOARD(Log, TEXT("Testing failed in phase %d"), LastTestPhase)
348     Записывает в TestPhase значение 7
351   Записывает в LastTestPhase значение TestPhase
353   Выбор ветви — switch(TestPhase)
355     Ветка 0
356       Если (FindRankUserId.IsEmpty())
358         Вызывает UE_LOG_ONLINE_LEADERBOARD(Log, TEXT("Test will be skipping write test as a column was not provided."))
359         Операция — ++TestPhase
360         Возвращает true
362       Иначе
364         Вызывает WriteLeaderboards()
366       Выходит из ближайшего цикла или switch — break;
367     Ветка 1
368       Вызывает UE_LOG_ONLINE_LEADERBOARD(Log, TEXT("// Beginning FlushLeaderboards"))
369       Вызывает FlushLeaderboards()
370       Выходит из ближайшего цикла или switch — break;
371     Ветка 2
372       Вызывает UE_LOG_ONLINE_LEADERBOARD(Log, TEXT("// Beginning ReadLeaderboards (reading self)"))
373       Вызывает ReadLeaderboards()
374       Выходит из ближайшего цикла или switch — break;
375     Ветка 3
376       Вызывает UE_LOG_ONLINE_LEADERBOARD(Log, TEXT("// Beginning ReadLeaderboardsFriends"))
377       Вызывает ReadLeaderboardsFriends()
378       Выходит из ближайшего цикла или switch — break;
379     Ветка 4
380       Вызывает UE_LOG_ONLINE_LEADERBOARD(Log, TEXT("// Beginning ReadLeaderboardsRank polling users from 1 to 8"))
381       Вызывает ReadLeaderboardsRank(3, 5)
382       Выходит из ближайшего цикла или switch — break;
383     Ветка 5
384       Вызывает UE_LOG_ONLINE_LEADERBOARD(Log, TEXT("// Beginning ReadLeaderboardsUser polling all users +- 5 spaces from the local user"))
385       Вызывает ReadLeaderboardsUser(*UserId, 5)
386       Выходит из ближайшего цикла или switch — break;
387     Ветка 6
389       Если (FindRankUserId.IsEmpty())
391         Операция — ++TestPhase
392         Вызывает UE_LOG_ONLINE_LEADERBOARD(Log, TEXT("Test will be skipping arbitrary lookup as an id was not provided."))
393         Возвращает true
395       Иначе
397         Вызывает UE_LOG_ONLINE_LEADERBOARD(Log, TEXT("// Beginning ReadLeaderboardsUser polling all users +- 1 from the designated user (%s)"), *FindRankUserId)
398         Вызывает ReadLeaderboardsUser(1)
400       Выходит из ближайшего цикла или switch — break;
401     Ветка 7
402       Вызывает UE_LOG_ONLINE_LEADERBOARD(Log, TEXT("TESTING COMPLETE Success:%s!"), bOverallSuccess ? TEXT("true") : TEXT("false"))
403       Операция — delete this
404       Возвращает false
407 Возвращает true
```

<a id="sym-559722"></a>

## FTestLeaderboardInterface::FTestLeaderboardInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.h, строка 73 · function

```
FTestLeaderboardInterface::FTestLeaderboardInterface()
```

AST · строки 73–76

```
74 Инициализирует — : Subsystem()
75 Пустое тело функции.
```

<a id="sym-559723"></a>

## FTestLeaderboardInterface::WriteLeaderboards

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.h, строка 81 · prototype

```
void FTestLeaderboardInterface::WriteLeaderboards()
```

[Разбор связанной реализации](symbols-0560.md#sym-559709)

Комментарий исходника

```
Write out some test data to a leaderboard
```

<a id="sym-559724"></a>

## FTestLeaderboardInterface::OnLeaderboardFlushComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.h, строка 86 · prototype

```
void FTestLeaderboardInterface::OnLeaderboardFlushComplete(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559710)

Комментарий исходника

```
Delegate called when leaderboard data has been successfully committed to the backend service
```

<a id="sym-559725"></a>

## FTestLeaderboardInterface::FlushLeaderboards

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.h, строка 91 · prototype

```
void FTestLeaderboardInterface::FlushLeaderboards()
```

[Разбор связанной реализации](symbols-0560.md#sym-559711)

Комментарий исходника

```
Commit the leaderboard writes to the backend service
```

<a id="sym-559726"></a>

## FTestLeaderboardInterface::OnLeaderboardReadComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.h, строка 96 · prototype

```
void FTestLeaderboardInterface::OnLeaderboardReadComplete(bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559713)

Комментарий исходника

```
Delegate called when a leaderboard has been successfully read
```

<a id="sym-559727"></a>

## FTestLeaderboardInterface::OnLeaderboardRankReadComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.h, строка 97 · prototype

```
void FTestLeaderboardInterface::OnLeaderboardRankReadComplete(bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559714)

<a id="sym-559728"></a>

## FTestLeaderboardInterface::OnLeaderboardUserRankReadComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.h, строка 98 · prototype

```
void FTestLeaderboardInterface::OnLeaderboardUserRankReadComplete(bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559715)

<a id="sym-559729"></a>

## FTestLeaderboardInterface::ReadLeaderboards

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.h, строка 103 · prototype

```
void FTestLeaderboardInterface::ReadLeaderboards()
```

[Разбор связанной реализации](symbols-0560.md#sym-559716)

Комментарий исходника

```
Read in some predefined data from a leaderboard
```

<a id="sym-559730"></a>

## FTestLeaderboardInterface::ReadLeaderboardsFriends

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.h, строка 104 · prototype

```
void FTestLeaderboardInterface::ReadLeaderboardsFriends()
```

[Разбор связанной реализации](symbols-0560.md#sym-559717)

<a id="sym-559731"></a>

## FTestLeaderboardInterface::ReadLeaderboardsRank

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.h, строка 105 · prototype

```
void FTestLeaderboardInterface::ReadLeaderboardsRank(int32 Rank,int32 Range)
```

[Разбор связанной реализации](symbols-0560.md#sym-559718)

<a id="sym-559732"></a>

## FTestLeaderboardInterface::ReadLeaderboardsUser

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.h, строка 106 · prototype

```
void FTestLeaderboardInterface::ReadLeaderboardsUser(const FUniqueNetId & InUserId,int32 Range)
```

[Разбор связанной реализации](symbols-0560.md#sym-559719)

<a id="sym-559733"></a>

## FTestLeaderboardInterface::ReadLeaderboardsUser

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.h, строка 107 · prototype

```
void FTestLeaderboardInterface::ReadLeaderboardsUser(int32 Range)
```

[Разбор связанной реализации](symbols-0560.md#sym-559720)

<a id="sym-559734"></a>

## FTestLeaderboardInterface::PrintLeaderboards

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.h, строка 110 · prototype

```
void FTestLeaderboardInterface::PrintLeaderboards()
```

[Разбор связанной реализации](symbols-0560.md#sym-559712)

Комментарий исходника

```
Utilities
```

<a id="sym-559735"></a>

## FTestLeaderboardInterface::FTestLeaderboardInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.h, строка 118 · prototype

```
FTestLeaderboardInterface::FTestLeaderboardInterface(const FString & InSubsystem)
```

[Разбор связанной реализации](symbols-0560.md#sym-559705)

Комментарий исходника

```
Sets the subsystem name to test

@param InSubsystem the subsystem to test
```

<a id="sym-559736"></a>

## FTestLeaderboardInterface::~FTestLeaderboardInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.h, строка 120 · prototype

```
FTestLeaderboardInterface::~FTestLeaderboardInterface()
```

[Разбор связанной реализации](symbols-0560.md#sym-559706)

<a id="sym-559737"></a>

## FTestLeaderboardInterface::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.h, строка 124 · prototype

```
bool FTestLeaderboardInterface::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0560.md#sym-559721)

<a id="sym-559738"></a>

## FTestLeaderboardInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.h, строка 131 · prototype

```
void FTestLeaderboardInterface::Test(UWorld * InWorld,const FString & InLeaderboardName,const FString & InSortedColumn,TMap<FString,EOnlineKeyValuePairDataType::Type> && InColumns,const FString & InUserId)
```

[Разбор связанной реализации](symbols-0560.md#sym-559707)

Комментарий исходника

```
Kicks off all of the testing process
```

<a id="sym-559739"></a>

## FTestLeaderboardInterface::TestFromConfig

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestLeaderboardInterface.h, строка 133 · prototype

```
void FTestLeaderboardInterface::TestFromConfig(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0560.md#sym-559708)

<a id="sym-559740"></a>

## TestAttribute::TestAttribute

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestMessageInterface.cpp, строка 14 · function

```
TestAttribute::TestAttribute(const FString & InName,const FVariantData & InValue)
```

AST · строки 14–18

```
14 Инициализирует — : Name(InName), Value(InValue)
17 Пустое тело функции.
```

<a id="sym-559741"></a>

## FTestMessageInterface::FTestMessageInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestMessageInterface.cpp, строка 35 · function

```
FTestMessageInterface::FTestMessageInterface(const FString & InSubsystem)
```

AST · строки 35–44

```
36 Инициализирует — : OnlineSub(NULL) , bEnumerateMessages(true) , bReadMessages(true) , bSendMessages(true) , bDeleteMessages(false)
42 Вызывает UE_LOG_ONLINE(Display, TEXT("FTestMessageInterface::FTestMessageInterface"))
43 Записывает в SubsystemName значение InSubsystem
```

<a id="sym-559742"></a>

## FTestMessageInterface::~FTestMessageInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestMessageInterface.cpp, строка 47 · function

```
FTestMessageInterface::~FTestMessageInterface()
```

AST · строки 47–50

```
49 Вызывает UE_LOG_ONLINE(Display, TEXT("FTestMessageInterface::~FTestMessageInterface"))
```

<a id="sym-559743"></a>

## FTestMessageInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestMessageInterface.cpp, строка 52 · function

```
void FTestMessageInterface::Test(UWorld * InWorld,const TArray<FString> & InRecipients)
```

AST · строки 52–92

```
54 Вызывает UE_LOG_ONLINE(Display, TEXT("FTestMessageInterface::Test"))
56 Записывает в OnlineSub значение Online::GetSubsystem(InWorld, SubsystemName.Len() ? FName(*SubsystemName, FNAME_Find) : NAME_None)
57 Если (OnlineSub != NULL && OnlineSub->GetIdentityInterface().IsValid() && OnlineSub->GetMessageInterface().IsValid())
62   Записывает в OnEnumerateMessagesCompleteDelegate значение FOnEnumerateMessagesCompleteDelegate::CreateRaw(this, &FTestMessageInterface::OnEnumerateMessagesComplete)
63   Записывает в OnReadMessageCompleteDelegate значение FOnReadMessageCompleteDelegate ::CreateRaw(this, &FTestMessageInterface::OnReadMessageComplete)
64   Записывает в OnSendMessageCompleteDelegate значение FOnSendMessageCompleteDelegate ::CreateRaw(this, &FTestMessageInterface::OnSendMessageComplete)
65   Записывает в OnDeleteMessageCompleteDelegate значение FOnDeleteMessageCompleteDelegate ::CreateRaw(this, &FTestMessageInterface::OnDeleteMessageComplete)
67   Записывает в OnEnumerateMessagesCompleteDelegateHandle значение OnlineSub->GetMessageInterface()->AddOnEnumerateMessagesCompleteDelegate_Handle(0, OnEnumerateMessagesCompleteDelegate)
68   Записывает в OnReadMessageCompleteDelegateHandle значение OnlineSub->GetMessageInterface()->AddOnReadMessageCompleteDelegate_Handle (0, OnReadMessageCompleteDelegate)
69   Записывает в OnSendMessageCompleteDelegateHandle значение OnlineSub->GetMessageInterface()->AddOnSendMessageCompleteDelegate_Handle (0, OnSendMessageCompleteDelegate)
70   Записывает в OnDeleteMessageCompleteDelegateHandle значение OnlineSub->GetMessageInterface()->AddOnDeleteMessageCompleteDelegate_Handle (0, OnDeleteMessageCompleteDelegate)
73   Цикл — for (int32 Idx=0; Idx < InRecipients.Num(); Idx++)
75     Объявляет — FUniqueNetIdPtr UserId = OnlineSub->GetIdentityInterface()->CreateUniquePlayerId(InRecipients[Idx]);
76     Если (UserId.IsValid())
78       Вызывает Recipients.Add(UserId.ToSharedRef())
83   Вызывает StartNextTest()
85 Иначе
87   Вызывает UE_LOG_ONLINE(Warning, TEXT("Failed to get message interface for %s"), *SubsystemName)
90   Вызывает FinishTest()
```

<a id="sym-559744"></a>

## FTestMessageInterface::StartNextTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestMessageInterface.cpp, строка 94 · function

```
void FTestMessageInterface::StartNextTest()
```

AST · строки 94–140

```
96 Если (bEnumerateMessages)
98   Вызывает OnlineSub->GetMessageInterface()->EnumerateMessages(0)
100 Иначе
100   Если (bReadMessages && MessagesToRead.Num() > 0)
102     Вызывает OnlineSub->GetMessageInterface()->ReadMessage(0, *MessagesToRead[0])
104   Иначе
104     Если (bSendMessages && Recipients.Num() > 0)
106       Объявляет — FUniqueNetIdPtr UserId = OnlineSub->GetIdentityInterface()->GetUniquePlayerId(0);
107       Если (UserId.IsValid())
109         Объявляет — FOnlineMessagePayload TestPayload;
111         Объявляет — int AttributeCount = sizeof(TestAttributeList)/sizeof(TestAttribute);
112         Цикл — for (int i = 0; i < AttributeCount; ++i)
114           Вызывает TestPayload.SetAttribute(TestAttributeList[i].Name, TestAttributeList[i].Value)
117         Объявляет — TArray<uint8> TestData;
118         Цикл — for (int i = 0; i < sizeof(BLOBTestValue); ++i)
120           Вызывает TestData.Add(BLOBTestValue[i])
122         Вызывает TestPayload.SetAttribute(TEXT("BLOBValue"), FVariantData(TestData))
124         Вызывает OnlineSub->GetMessageInterface()->SendMessage(0, Recipients, TEXT("TestType"), TestPayload)
126       Иначе
128         Записывает в bSendMessages значение false
129         Вызывает StartNextTest()
132     Иначе
132       Если (bDeleteMessages && MessagesToDelete.Num() > 0)
134         Вызывает OnlineSub->GetMessageInterface()->DeleteMessage(0, *MessagesToDelete[0])
136       Иначе
138         Вызывает FinishTest()
```

<a id="sym-559745"></a>

## FTestMessageInterface::FinishTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestMessageInterface.cpp, строка 142 · function

```
void FTestMessageInterface::FinishTest()
```

AST · строки 142–154

```
144 Если (OnlineSub != NULL && OnlineSub->GetMessageInterface().IsValid())
148   Вызывает OnlineSub->GetMessageInterface()->ClearOnEnumerateMessagesCompleteDelegate_Handle(0, OnEnumerateMessagesCompleteDelegateHandle)
149   Вызывает OnlineSub->GetMessageInterface()->ClearOnReadMessageCompleteDelegate_Handle (0, OnReadMessageCompleteDelegateHandle)
150   Вызывает OnlineSub->GetMessageInterface()->ClearOnSendMessageCompleteDelegate_Handle (0, OnSendMessageCompleteDelegateHandle)
151   Вызывает OnlineSub->GetMessageInterface()->ClearOnDeleteMessageCompleteDelegate_Handle (0, OnDeleteMessageCompleteDelegateHandle)
153 Операция — delete this
```

<a id="sym-559746"></a>

## FTestMessageInterface::OnEnumerateMessagesComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestMessageInterface.cpp, строка 156 · function

```
void FTestMessageInterface::OnEnumerateMessagesComplete(int32 LocalPlayer,bool bWasSuccessful,const FString & ErrorStr)
```

AST · строки 156–204

```
158 Вызывает UE_LOG_ONLINE(Log, TEXT("EnumerateMessages() for player (%d) was success=%d"), LocalPlayer, bWasSuccessful)
161 Если (bWasSuccessful)
163   Объявляет — TArray< TSharedRef<FOnlineMessageHeader> > MessageHeaders;
164   Если (OnlineSub->GetMessageInterface()->GetMessageHeaders(LocalPlayer, MessageHeaders))
166     Вызывает UE_LOG_ONLINE(Log, TEXT("GetMessageHeaders(%d) returned %d message headers"), LocalPlayer, MessageHeaders.Num())
170     Вызывает MessagesToRead.Empty()
171     Вызывает MessagesToDelete.Empty()
174     Цикл — for (int32 Index = 0; Index < MessageHeaders.Num(); Index++)
176       Объявляет — const FOnlineMessageHeader& Header = *MessageHeaders[Index];
177       Вызывает UE_LOG_ONLINE(Log, TEXT("\t message id (%s)"), *Header.MessageId->ToDebugString())
179       Вызывает UE_LOG_ONLINE(Log, TEXT("\t\t from user id (%s)"), *Header.FromUserId->ToDebugString())
181       Вызывает UE_LOG_ONLINE(Log, TEXT("\t\t from name: %s"), *Header.FromName)
183       Вызывает UE_LOG_ONLINE(Log, TEXT("\t\t type (%s)"), *Header.Type)
185       Вызывает UE_LOG_ONLINE(Log, TEXT("\t\t time stamp (%s)"), *Header.TimeStamp)
189       Вызывает MessagesToRead.AddUnique(Header.MessageId)
191       Вызывает MessagesToDelete.AddUnique(Header.MessageId)
194   Иначе
196     Вызывает UE_LOG_ONLINE(Log, TEXT("GetMessageHeaders(%d) failed"), LocalPlayer)
201 Записывает в bEnumerateMessages значение false
203 Вызывает StartNextTest()
```

<a id="sym-559747"></a>

## FTestMessageInterface::OnReadMessageComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestMessageInterface.cpp, строка 206 · function

```
void FTestMessageInterface::OnReadMessageComplete(int32 LocalPlayer,bool bWasSuccessful,const FUniqueMessageId & MessageId,const FString & ErrorStr)
```

AST · строки 206–287

```
208 Вызывает UE_LOG_ONLINE(Log, TEXT("ReadMessage() for player (%d) was success=%d"), LocalPlayer, bWasSuccessful)
212 Если (bWasSuccessful)
214   Объявляет — TSharedPtr<class FOnlineMessage> Message = OnlineSub->GetMessageInterface()->GetMessage(LocalPlayer, MessageId);
216   Объявляет — int AttributeCount = sizeof(TestAttributeList)/sizeof(TestAttribute);
217   Цикл — for (int i = 0; i < AttributeCount; ++i)
219     Объявляет — FVariantData Value;
220     Если (Message->Payload.GetAttribute(TestAttributeList[i].Name, Value))
222       Если (Value != TestAttributeList[i].Value)
224         Вызывает UE_LOG_ONLINE(Log, TEXT("Attribute %s is the wrong value in the received message payload"), *TestAttributeList[i].Name)
227       Иначе
229         Вызывает UE_LOG_ONLINE(Log, TEXT("Attribute %s MATCHED in the received message payload"), *TestAttributeList[i].Name)
233     Иначе
235       Вызывает UE_LOG_ONLINE(Log, TEXT("Attribute %s is missing from the received message payload"), *TestAttributeList[i].Name)
241   Объявляет — FVariantData BLOBValue;
242   Если (Message->Payload.GetAttribute(TEXT("BLOBValue"), BLOBValue))
244     Объявляет — TArray<uint8> TestData;
245     Вызывает BLOBValue.GetValue(TestData)
246     Если (TestData.Num() != sizeof(BLOBTestValue))
248       Вызывает UE_LOG_ONLINE(Log, TEXT("Attribute BLOBValue is the wrong size in the received message payload"))
251     Иначе
253       Объявляет — bool bIsDataGood = true;
254       Цикл — for (int i = 0; i < sizeof(BLOBTestValue); ++i)
256         Если (TestData[i] != BLOBTestValue[i])
258           Вызывает UE_LOG_ONLINE(Log, TEXT("Attribute BLOBValue contains the wrong data at position %d in the received message payload"), i)
260           Записывает в bIsDataGood значение false
261           Выходит из ближайшего цикла или switch — break;
265       Если (bIsDataGood)
267         Вызывает UE_LOG_ONLINE(Log, TEXT("Attribute BLOBValue MATCHED in the received message payload"))
272   Иначе
274     Вызывает UE_LOG_ONLINE(Log, TEXT("Attribute BLOBValue is missing from the received message payload"))
280 Вызывает MessagesToRead.RemoveAt(0)
281 Если (MessagesToRead.Num() == 0)
283   Записывает в bReadMessages значение false
286 Вызывает StartNextTest()
```

<a id="sym-559748"></a>

## FTestMessageInterface::OnSendMessageComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestMessageInterface.cpp, строка 289 · function

```
void FTestMessageInterface::OnSendMessageComplete(int32 LocalPlayer,bool bWasSuccessful,const FString & ErrorStr)
```

AST · строки 289–299

```
291 Вызывает UE_LOG_ONLINE(Log, TEXT("SendMessage() for player (%d) was success=%d"), LocalPlayer, bWasSuccessful)
295 Записывает в bSendMessages значение false
296 Записывает в bEnumerateMessages значение true
298 Вызывает StartNextTest()
```

<a id="sym-559749"></a>

## FTestMessageInterface::OnDeleteMessageComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestMessageInterface.cpp, строка 301 · function

```
void FTestMessageInterface::OnDeleteMessageComplete(int32 LocalPlayer,bool bWasSuccessful,const FUniqueMessageId & MessageId,const FString & ErrorStr)
```

AST · строки 301–314

```
303 Вызывает UE_LOG_ONLINE(Log, TEXT("DeleteMessage() for player (%d) was success=%d"), LocalPlayer, bWasSuccessful)
307 Вызывает MessagesToDelete.RemoveAt(0)
308 Если (MessagesToDelete.Num() == 0)
310   Записывает в bDeleteMessages значение false
313 Вызывает StartNextTest()
```

<a id="sym-559750"></a>

## FTestMessageInterface::StartNextTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestMessageInterface.h, строка 54 · prototype

```
void FTestMessageInterface::StartNextTest()
```

[Разбор связанной реализации](symbols-0560.md#sym-559744)

Комментарий исходника

```
Step through the various tests that should be run and initiate the next one
```

<a id="sym-559751"></a>

## FTestMessageInterface::FinishTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestMessageInterface.h, строка 59 · prototype

```
void FTestMessageInterface::FinishTest()
```

[Разбор связанной реализации](symbols-0560.md#sym-559745)

Комментарий исходника

```
Finish/cleanup the tests
```

<a id="sym-559752"></a>

## FTestMessageInterface::OnEnumerateMessagesComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestMessageInterface.h, строка 64 · prototype

```
void FTestMessageInterface::OnEnumerateMessagesComplete(int32 LocalPlayer,bool bWasSuccessful,const FString & ErrorStr)
```

[Разбор связанной реализации](symbols-0560.md#sym-559746)

Комментарий исходника

```
See OnlineMessageInterface.h
```

<a id="sym-559753"></a>

## FTestMessageInterface::OnReadMessageComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestMessageInterface.h, строка 65 · prototype

```
void FTestMessageInterface::OnReadMessageComplete(int32 LocalPlayer,bool bWasSuccessful,const FUniqueMessageId & MessageId,const FString & ErrorStr)
```

[Разбор связанной реализации](symbols-0560.md#sym-559747)

<a id="sym-559754"></a>

## FTestMessageInterface::OnSendMessageComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestMessageInterface.h, строка 66 · prototype

```
void FTestMessageInterface::OnSendMessageComplete(int32 LocalPlayer,bool bWasSuccessful,const FString & ErrorStr)
```

[Разбор связанной реализации](symbols-0560.md#sym-559748)

<a id="sym-559755"></a>

## FTestMessageInterface::OnDeleteMessageComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestMessageInterface.h, строка 67 · prototype

```
void FTestMessageInterface::OnDeleteMessageComplete(int32 LocalPlayer,bool bWasSuccessful,const FUniqueMessageId & MessageId,const FString & ErrorStr)
```

[Разбор связанной реализации](symbols-0560.md#sym-559749)

<a id="sym-559756"></a>

## FTestMessageInterface::FTestMessageInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestMessageInterface.h, строка 76 · prototype

```
FTestMessageInterface::FTestMessageInterface(const FString & InSubsystem)
```

[Разбор связанной реализации](symbols-0560.md#sym-559741)

Комментарий исходника

```
Constructor which sets the subsystem name to test

@param InSubsystem the subsystem to test
```

<a id="sym-559757"></a>

## FTestMessageInterface::~FTestMessageInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestMessageInterface.h, строка 81 · prototype

```
FTestMessageInterface::~FTestMessageInterface()
```

[Разбор связанной реализации](symbols-0560.md#sym-559742)

Комментарий исходника

```
Destructor
```

<a id="sym-559758"></a>

## FTestMessageInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestMessageInterface.h, строка 88 · prototype

```
void FTestMessageInterface::Test(class UWorld * InWorld,const TArray<FString> & InRecipients)
```

[Разбор связанной реализации](symbols-0560.md#sym-559743)

Комментарий исходника

```
Kicks off all of the testing process

@param InRecipients list of user ids to send test messages to
```

<a id="sym-559759"></a>

## FTestPresenceInterface::~FTestPresenceInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.cpp, строка 14 · function

```
FTestPresenceInterface::~FTestPresenceInterface()
```

Передаёт управление CleanupTest без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает CleanupTest()
```

<a id="sym-559760"></a>

## FTestPresenceInterface::CleanupTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.cpp, строка 19 · function

```
void FTestPresenceInterface::CleanupTest()
```

AST · строки 19–44

```
21 Если (PresenceInt.IsValid())
23   Вызывает PresenceInt->ClearOnPresenceReceivedDelegate_Handle(OnPresenceRecievedDelegateHandle)
26 Если (SessionInt.IsValid())
28   Вызывает SessionInt->ClearOnCreateSessionCompleteDelegate_Handle(OnCreateSessionCompleteDelegateHandle)
29   Если (bHasCreatedSession)
31     Вызывает SessionInt->DestroySession(NAME_GameSession)
35 Если (World != nullptr)
37   Вызывает World->GetTimerManager().ClearTimer(DelayedSessionPresenceWriteHandle)
40 Если (GEngine)
42   Вызывает GEngine->OnWorldDestroyed().RemoveAll(this)
```

<a id="sym-559761"></a>

## FTestPresenceInterface::OnWorldDestroyed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.cpp, строка 46 · function

```
void FTestPresenceInterface::OnWorldDestroyed(UWorld * InWorld)
```

AST · строки 46–52

```
48 Если (InWorld == World)
50   Записывает в World значение nullptr
```

<a id="sym-559762"></a>

## FTestPresenceInterface::PrintTestFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.cpp, строка 54 · function

```
FString FTestPresenceInterface::PrintTestFailure() const
```

AST · строки 54–93

```
56 Объявляет — FString ReturnStr;
57 Если (EnumHasAllFlags(CompletedTasks, RequiredFlags))
59   Возвращает TEXT("No failures")
62 Если (!EnumHasAnyFlags(CompletedTasks, EPresenceTestStatus::PushSelf))
64   Обновляет ReturnStr операцией += с TEXT("<Self Push> ")
67 Если (!EnumHasAnyFlags(CompletedTasks, EPresenceTestStatus::PushSelfSession))
69   Обновляет ReturnStr операцией += с TEXT("<Self Session Push> ")
72 Если (!EnumHasAnyFlags(CompletedTasks, EPresenceTestStatus::FetchSelf))
74   Обновляет ReturnStr операцией += с TEXT("<Self Fetch> ")
77 Если (!EnumHasAnyFlags(CompletedTasks, EPresenceTestStatus::FetchFriend))
79   Обновляет ReturnStr операцией += с TEXT("<Friend Fetch> ")
82 Если (!EnumHasAnyFlags(CompletedTasks, EPresenceTestStatus::WorkingDelegate))
84   Обновляет ReturnStr операцией += с TEXT("<Delegate Updates> ")
87 Если (EnumHasAnyFlags(RequiredFlags, EPresenceTestStatus::FetchRandom) && !EnumHasAnyFlags(CompletedTasks, EPresenceTestStatus::FetchRandom))
89   Обновляет ReturnStr операцией += с TEXT("<Random User Fetch> ")
92 Возвращает ReturnStr
```

<a id="sym-559763"></a>

## FTestPresenceInterface::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.cpp, строка 95 · function

```
bool FTestPresenceInterface::Tick(float DeltaTime)
```

AST · строки 95–163

```
97 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FTestPresenceInterface_Tick)
100 Если (!EnumHasAnyFlags(CompletedTasks, EPresenceTestStatus::WorkingDelegate) && FPlatformTime::Seconds() - TestTimeStart > PRESENCE_TEST_TIMEOUT && TestTimeStart > 0)
104   Записывает в bHasFailed значение true
105   Обновляет TasksAttempted операцией |= с EPresenceTestStatus::WorkingDelegate
106   Записывает в TestTimeStart значение 0
110 Если (!EnumHasAnyFlags(CompletedTasks, EPresenceTestStatus::FetchRandom) && EnumHasAnyFlags(RequiredFlags, EPresenceTestStatus::FetchRandom) && FPlatformTime::Seconds() - ArbitraryFetchTimeStart > PRESENCE_TEST_TIMEOUT && ArbitraryFetchTimeStart > 0)
115   Записывает в bHasFailed значение true
116   Обновляет TasksAttempted операцией |= с EPresenceTestStatus::FetchRandom
117   Записывает в ArbitraryFetchTimeStart значение 0
120 Если (EnumHasAllFlags(CompletedTasks, RequiredFlags) || (bHasFailed && EnumHasAllFlags(TasksAttempted, RequiredFlags)))
122   Вызывает UE_LOG_ONLINE_PRESENCE(Log, TEXT("Presence testing completed! Success: %d Failed Tasks: %s"), !bHasFailed, *PrintTestFailure())
123   Если (GEngine)
125     Вызывает GEngine->AddOnScreenDebugMessage(PRESENCE_TEST_LOG_KEY, 5.f, (bHasFailed) ? FColor::Red : FColor::Green, TEXT("Presence Test has completed. See log for details."))
128   Операция — delete this
129   Возвращает false
131 Иначе
131   Если (EnumHasAnyFlags(TasksAttempted, EPresenceTestStatus::PushSelf) && !bHasCreatedSession)
134     Если (SessionInt->GetNumSessions() != 0)
136       Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Presence testing was aborted as another session was detected."))
137       Операция — delete this
138       Возвращает false
141     Записывает в bHasCreatedSession значение true
144     Объявляет — FOnlineSessionSettings SessionSettings;
145     Вызывает SessionSettings.Set(SETTING_MAPNAME, FString(TEXT("PresenceTest")), EOnlineDataAdvertisementType::ViaOnlineService)
146     Записывает в SessionSettings.bAllowJoinViaPresence значение true
147     Записывает в SessionSettings.NumPublicConnections значение 2
148     Записывает в SessionSettings.bIsLANMatch значение false
149     Записывает в SessionSettings.bUsesPresence значение true
150     Записывает в SessionSettings.bUseLobbiesIfAvailable значение true
151     Записывает в SessionSettings.bShouldAdvertise значение true
152     Записывает в SessionSettings.bAllowJoinInProgress значение true
153     Записывает в SessionSettings.bAllowInvites значение true
155     Если (!SessionInt->CreateSession(*CurrentUser, NAME_GameSession, SessionSettings))
157       Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Presence test session failed to create!"))
158       Обновляет TasksAttempted операцией |= с EPresenceTestStatus::DelayedWriteFlags
159       Записывает в bHasFailed значение true
162 Возвращает true
```

<a id="sym-559764"></a>

## FTestPresenceInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.cpp, строка 165 · function

```
void FTestPresenceInterface::Test(UWorld * InWorld,const FString & RandomUser)
```

AST · строки 165–259

```
167 Вызывает UE_LOG_ONLINE_PRESENCE(Log, TEXT("Starting Presence Interface Tests"))
170 Записывает в OnlineSub значение Online::GetSubsystem(InWorld, FName(*SubsystemName))
171 Вызывает check(OnlineSub)
172 Вызывает check(GEngine)
174 Записывает в SessionInt значение OnlineSub->GetSessionInterface()
175 Записывает в PresenceInt значение OnlineSub->GetPresenceInterface()
176 Записывает в FriendsInt значение OnlineSub->GetFriendsInterface()
178 Если (!SessionInt.IsValid() || !PresenceInt.IsValid() || !FriendsInt.IsValid() || !OnlineSub->GetIdentityInterface().IsValid())
180   Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("The Presence test must be ran in an OSS that implements the Session, Identity, Presence and Friends interfaces"))
181   Операция — delete this
182   Завершает вызов без значения
186 Если (SessionInt->GetNumSessions() != 0)
188   Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Presence test cannot be run while already in a session."))
189   Операция — delete this
190   Завершает вызов без значения
194 Записывает в TestTimeStart значение FPlatformTime::Seconds()
197 Записывает в OnPresenceRecievedDelegate значение FOnPresenceReceivedDelegate::CreateRaw(this, &FTestPresenceInterface::OnPresenceRecieved)
198 Записывает в OnPresenceRecievedDelegateHandle значение PresenceInt->AddOnPresenceReceivedDelegate_Handle(OnPresenceRecievedDelegate)
200 Записывает в OnCreateSessionCompleteDelegate значение FOnCreateSessionCompleteDelegate::CreateRaw(this, &FTestPresenceInterface::OnCreateSessionComplete)
201 Записывает в OnCreateSessionCompleteDelegateHandle значение SessionInt->AddOnCreateSessionCompleteDelegate_Handle(OnCreateSessionCompleteDelegate)
204 Записывает в CurrentUser значение OnlineSub->GetIdentityInterface()->GetUniquePlayerId(0)
207 Если (!CurrentUser.IsValid() || !CurrentUser->IsValid())
209   Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Presence test requires a valid user logged in!"))
210   Операция — delete this
211   Завершает вызов без значения
214 Записывает в World значение InWorld
216 Вызывает GEngine->AddOnScreenDebugMessage(PRESENCE_TEST_LOG_KEY, 145.0f, FColor::Yellow, TEXT("Presence Test is running. Please wait until it completes."))
217 Вызывает GEngine->OnWorldDestroyed().AddRaw(this, &FTestPresenceInterface::OnWorldDestroyed)
221 Вызывает UE_LOG_ONLINE_PRESENCE(Log, TEXT("Reading Friends List"))
223 Вызывает FriendsInt->ReadFriendsList(0, EFriendsLists::ToString(EFriendsLists::Default), FOnReadFriendsListComplete::CreateRaw(this, &FTestPresenceInterface::OnReadFriendsListComplete))
226 Вызывает PresenceInt->QueryPresence(*CurrentUser, IOnlinePresence::FOnPresenceTaskCompleteDelegate::CreateRaw(this, &FTestPresenceInterface::OnSelfPresenceFetchComplete))
229 Если (!RandomUser.IsEmpty())
231   Объявляет — FUniqueNetIdPtr ArbitraryId = OnlineSub->GetIdentityInterface()->CreateUniquePlayerId(RandomUser);
232   Если (ArbitraryId.IsValid())
234     Вызывает PresenceInt->QueryPresence(*ArbitraryId, IOnlinePresence::FOnPresenceTaskCompleteDelegate::CreateRaw(this, &FTestPresenceInterface::OnRandomUserFetchComplete))
235     Записывает в ArbitraryFetchTimeStart значение FPlatformTime::Seconds()
236     Обновляет RequiredFlags операцией |= с EPresenceTestStatus::FetchRandom
238   Иначе
240     Вызывает UE_LOG_ONLINE(Warning, TEXT("Presence Interface Test could not create a player id for the given arbitrary user id! Skipping test!"))
243 Иначе
245   Вызывает UE_LOG_ONLINE_PRESENCE(Log, TEXT("Presence Interface Test is skipping random user presence fetch"))
249 Объявляет — FVariantData Val1, Val2, Val3;
250 Вызывает Val1.SetValue(TEXT("PresenceTestString"))
251 Вызывает Val2.SetValue(6)
252 Вызывает Val3.SetValue(-3.5f)
253 Записывает в CachedPresence.StatusStr значение TEXT("CurrentlyTesting")
254 Вызывает CachedPresence.Properties.Add(DefaultPlatformKey, Val1)
255 Вызывает CachedPresence.Properties.Add(DefaultAppIdKey, Val2)
256 Вызывает CachedPresence.Properties.Add(CustomPresenceDataKey, Val3)
258 Вызывает PresenceInt->SetPresence(*CurrentUser, CachedPresence, IOnlinePresence::FOnPresenceTaskCompleteDelegate::CreateRaw(this, &FTestPresenceInterface::OnPresencePushComplete))
```

<a id="sym-559765"></a>

## FTestPresenceInterface::PrintPresence

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.cpp, строка 261 · function

```
void FTestPresenceInterface::PrintPresence(const FUniqueNetId & UserId,TSharedPtr<FOnlineUserPresence> & PresenceData) const
```

AST · строки 261–286

```
263 Если (!UserId.IsValid() || !PresenceData.IsValid())
265   Вызывает UE_LOG_ONLINE_PRESENCE(Log, TEXT("Could not print out status data as it is invalid!"))
266   Завершает вызов без значения
269 Вызывает UE_LOG_ONLINE_PRESENCE(Log, TEXT("UserId %s [%s] has presence: InSession[%d] Online[%d] Playing[%d] ThisGame[%d] Joinable[%d] StatusStr[%s]"), *UserId.ToString(), EOnlinePresenceState::ToString(PresenceData->Status.State), ((PresenceData->SessionId.IsValid()) ? PresenceData->SessionId->IsValid() : 0), PresenceData->bIsOnline, PresenceData->bIsPlaying, PresenceData->bIsPlayingThisGame, PresenceData->bIsJoinable, ((PresenceData->Status.StatusStr.IsEmpty()) ? TEXT("No Status") : *PresenceData->Status.StatusStr))
279 Вызывает UE_LOG_ONLINE_PRESENCE(Log, TEXT("Properties [%d] Key=Value"), PresenceData->Status.Properties.Num())
280 Цикл — for (FPresenceProperties::TConstIterator Itr(PresenceData->Status.Properties); Itr; ++Itr)
282   Объявляет — const FString& Key = Itr.Key();
283   Объявляет — const FString& Value = Itr.Value().ToString();
284   Вызывает UE_LOG_ONLINE_PRESENCE(Log, TEXT("%s=%s"), *Key, *Value)
```

<a id="sym-559766"></a>

## FTestPresenceInterface::DoesPresenceMatchWithCache

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.cpp, строка 288 · function

```
bool FTestPresenceInterface::DoesPresenceMatchWithCache(const TSharedPtr<FOnlineUserPresence> & PresenceToTest) const
```

AST · строки 288–336

```
298 Если (!PresenceToTest.IsValid())
300   Возвращает false
303 Если (CachedPresence.StatusStr != PresenceToTest->Status.StatusStr)
305   Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Presence test fails, status strings are different"))
306   Возвращает false
309 Если (PresenceToTest->Status.Properties.Num() < CachedPresence.Properties.Num())
311   Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Presence test fails. Tested presence has %d keys over %d keys"), PresenceToTest->Status.Properties.Num(), CachedPresence.Properties.Num())
314   Возвращает false
317 Цикл — for (FPresenceProperties::TConstIterator Itr(CachedPresence.Properties); Itr; ++Itr)
319   Объявляет — const FString& Key = Itr.Key();
320   Объявляет — const FString& Value = Itr.Value().ToString();
321   Если (PresenceToTest->Status.Properties.Find(Key) == nullptr)
323     Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Presence test fails, missing key %s"), *Key)
324     Возвращает false
327   Объявляет — const FString& TestValue = PresenceToTest->Status.Properties.Find(Key)->ToString();
328   Если (Value != TestValue)
330     Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Presence test fails, key %s has different values. Cached=%s Has=%s"), *Key, *Value, *TestValue)
331     Возвращает false
335 Возвращает true
```

<a id="sym-559767"></a>

## FTestPresenceInterface::OnSelfPresenceFetchComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.cpp, строка 338 · function

```
void FTestPresenceInterface::OnSelfPresenceFetchComplete(const FUniqueNetId & UserId,const bool bWasSuccessful)
```

AST · строки 338–353

```
340 Вызывает UE_LOG_ONLINE_PRESENCE(Log, TEXT("FTestPresenceInterface::OnSelfPresenceFetchComplete Success=%d"), bWasSuccessful)
341 Обновляет TasksAttempted операцией |= с EPresenceTestStatus::FetchSelf
342 Если (bWasSuccessful)
344   Объявляет — TSharedPtr<FOnlineUserPresence> PresenceData;
345   Если (PresenceInt.IsValid() && PresenceInt->GetCachedPresence(UserId, PresenceData) == EOnlineCachedResult::Success)
347     Вызывает PrintPresence(UserId, PresenceData)
348     Обновляет CompletedTasks операцией |= с EPresenceTestStatus::FetchSelf
349     Завершает вызов без значения
352 Записывает в bHasFailed значение true
```

<a id="sym-559768"></a>

## FTestPresenceInterface::OnPresencePushComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.cpp, строка 355 · function

```
void FTestPresenceInterface::OnPresencePushComplete(const FUniqueNetId & UserId,const bool bWasSuccessful)
```

AST · строки 355–380

```
357 Объявляет — bool bPushCorrect = false;
358 Если (bWasSuccessful)
360   Объявляет — TSharedPtr<FOnlineUserPresence> PresenceData;
361   Если (PresenceInt.IsValid() && PresenceInt->GetCachedPresence(*CurrentUser, PresenceData) == EOnlineCachedResult::Success)
363     Вызывает PrintPresence(UserId, PresenceData)
365     Если (DoesPresenceMatchWithCache(PresenceData))
367       Обновляет CompletedTasks операцией |= с EPresenceTestStatus::PushSelf
368       Записывает в bPushCorrect значение true
373 Если (!bPushCorrect)
375   Записывает в bHasFailed значение true
378 Обновляет TasksAttempted операцией |= с EPresenceTestStatus::PushSelf
379 Вызывает UE_LOG_ONLINE_PRESENCE(Log, TEXT("FTestPresenceInterface::OnPresencePushComplete Task Success=%d. Data correct=%d"), bWasSuccessful, bPushCorrect)
```

<a id="sym-559769"></a>

## FTestPresenceInterface::OnPresencePushWithSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.cpp, строка 382 · function

```
void FTestPresenceInterface::OnPresencePushWithSessionComplete(const FUniqueNetId & UserId,const bool bWasSuccessful)
```

AST · строки 382–407

```
384 Объявляет — bool bPushCorrect = false;
385 Если (bWasSuccessful)
387   Объявляет — TSharedPtr<FOnlineUserPresence> PresenceData;
388   Если (PresenceInt.IsValid() && PresenceInt->GetCachedPresence(*CurrentUser, PresenceData) == EOnlineCachedResult::Success)
390     Вызывает PrintPresence(UserId, PresenceData)
391     Если (PresenceData->bIsPlaying && PresenceData->bIsPlayingThisGame && PresenceData->SessionId.IsValid() && PresenceData->SessionId->IsValid() && DoesPresenceMatchWithCache(PresenceData))
394       Обновляет CompletedTasks операцией |= с EPresenceTestStatus::PushSelfSession
395       Записывает в bPushCorrect значение true
400 Если (!bPushCorrect)
402   Записывает в bHasFailed значение true
405 Обновляет TasksAttempted операцией |= с EPresenceTestStatus::PushSelfSession
406 Вызывает UE_LOG_ONLINE_PRESENCE(Log, TEXT("FTestPresenceInterface::OnPresencePushWithSessionComplete Task Success=%d. Data correct=%d"), bWasSuccessful, bPushCorrect)
```

<a id="sym-559770"></a>

## FTestPresenceInterface::OnFriendPresenceFetchComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.cpp, строка 409 · function

```
void FTestPresenceInterface::OnFriendPresenceFetchComplete(const FUniqueNetId & UserId,const bool bWasSuccessful)
```

AST · строки 409–425

```
411 Вызывает UE_LOG_ONLINE_PRESENCE(Log, TEXT("FTestPresenceInterface::OnFriendPresenceFetchComplete. User: %s. Success=%d"), *UserId.ToString(), bWasSuccessful)
413 Обновляет TasksAttempted операцией |= с EPresenceTestStatus::FetchFriend
414 Если (bWasSuccessful)
416   Объявляет — TSharedPtr<FOnlineUserPresence> PresenceData;
417   Если (PresenceInt.IsValid() && PresenceInt->GetCachedPresence(UserId, PresenceData) == EOnlineCachedResult::Success)
419     Вызывает PrintPresence(UserId, PresenceData)
420     Обновляет CompletedTasks операцией |= с EPresenceTestStatus::FetchFriend
421     Завершает вызов без значения
424 Записывает в bHasFailed значение true
```

<a id="sym-559771"></a>

## FTestPresenceInterface::OnRandomUserFetchComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.cpp, строка 427 · function

```
void FTestPresenceInterface::OnRandomUserFetchComplete(const FUniqueNetId & UserId,const bool bWasSuccessful)
```

AST · строки 427–442

```
429 Вызывает UE_LOG_ONLINE_PRESENCE(Log, TEXT("FTestPresenceInterface::OnRandomUserFetchComplete User: %s Success=%d"), *UserId.ToString(), bWasSuccessful)
430 Обновляет TasksAttempted операцией |= с EPresenceTestStatus::FetchRandom
431 Если (bWasSuccessful)
433   Объявляет — TSharedPtr<FOnlineUserPresence> PresenceData;
434   Если (PresenceInt.IsValid() && PresenceInt->GetCachedPresence(UserId, PresenceData) == EOnlineCachedResult::Success)
436     Вызывает PrintPresence(UserId, PresenceData)
437     Обновляет CompletedTasks операцией |= с EPresenceTestStatus::FetchRandom
438     Завершает вызов без значения
441 Записывает в bHasFailed значение true
```

<a id="sym-559772"></a>

## FTestPresenceInterface::OnPresenceRecieved

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.cpp, строка 444 · function

```
void FTestPresenceInterface::OnPresenceRecieved(const FUniqueNetId & UserId,const TSharedRef<FOnlineUserPresence> & PresenceData)
```

AST · строки 444–450

```
446 Вызывает UE_LOG_ONLINE_PRESENCE(Verbose, TEXT("Received a presence update event about user %s"), *UserId.ToString())
448 Обновляет CompletedTasks операцией |= с EPresenceTestStatus::WorkingDelegate
449 Обновляет TasksAttempted операцией |= с EPresenceTestStatus::WorkingDelegate
```

<a id="sym-559773"></a>

## FTestPresenceInterface::OnReadFriendsListComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.cpp, строка 452 · function

```
void FTestPresenceInterface::OnReadFriendsListComplete(int32 LocalUserNum,bool bWasSuccessful,const FString & ListName,const FString & ErrorStr)
```

AST · строки 452–487

```
454 Вызывает UE_LOG_ONLINE_PRESENCE(Log, TEXT("Friends list fetch task for presence test complete. Success=%d. Error=%s"), bWasSuccessful, *ErrorStr)
456 Если (bWasSuccessful)
458   Вызывает FriendsInt->GetFriendsList(0, EFriendsLists::ToString(EFriendsLists::Default), FriendsCache)
460   Вызывает UE_LOG_ONLINE_PRESENCE(Log, TEXT("Found %d friends!"), FriendsCache.Num())
462   Если (FriendsCache.Num() > 0)
464     Объявляет — int32 FriendToFetch = FMath::RandRange(0, FriendsCache.Num() - 1);
465     Если (FriendsCache.IsValidIndex(FriendToFetch))
467       Вызывает UE_LOG_ONLINE_PRESENCE(Log, TEXT("Fetching presence for friend number %d"), FriendToFetch)
470       Вызывает PresenceInt->QueryPresence(FriendsCache[FriendToFetch]->GetUserId().Get(), IOnlinePresence::FOnPresenceTaskCompleteDelegate::CreateRaw(this, &FTestPresenceInterface::OnFriendPresenceFetchComplete))
472       Завершает вызов без значения
474     Иначе
476       Вызывает UE_LOG_ONLINE_PRESENCE(Log, TEXT("Friend index not valid: %d"), FriendToFetch)
479   Иначе
481     Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Test user has no friends! Cannot fetch friend presence data if user has no friends!"))
485 Обновляет TasksAttempted операцией |= с EPresenceTestStatus::FetchFriend
486 Записывает в bHasFailed значение true
```

<a id="sym-559774"></a>

## FTestPresenceInterface::OnCreateSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.cpp, строка 489 · function

```
void FTestPresenceInterface::OnCreateSessionComplete(FName SessionName,bool bWasSuccessful)
```

AST · строки 489–504

```
491 Вызывает UE_LOG_ONLINE_PRESENCE(Log, TEXT("Session creation task for presence test complete. Success? %d"), bWasSuccessful)
492 Если (bWasSuccessful && World != nullptr)
497   Вызывает World->GetTimerManager().SetTimer(DelayedSessionPresenceWriteHandle, FTimerDelegate::CreateRaw(this, &FTestPresenceInterface::DelayedSessionPresenceWrite), 1.0f, false, 5.0f)
499   Завершает вызов без значения
502 Обновляет TasksAttempted операцией |= с EPresenceTestStatus::DelayedWriteFlags
503 Записывает в bHasFailed значение true
```

<a id="sym-559775"></a>

## FTestPresenceInterface::DelayedSessionPresenceWrite

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.cpp, строка 506 · function

```
void FTestPresenceInterface::DelayedSessionPresenceWrite()
```

AST · строки 506–519

```
510 Обновляет TasksAttempted операцией |= с EPresenceTestStatus::WorkingDelegate
513 Объявляет — FVariantData Val1;
514 Вызывает Val1.SetValue(TEXT("UnrealEngine"))
515 Вызывает CachedPresence.Properties.Add(TEXT("Callsign"), Val1)
516 Вызывает CachedPresence.Properties[DefaultAppIdKey].SetValue(32)
517 Вызывает PresenceInt->SetPresence(*CurrentUser, CachedPresence, IOnlinePresence::FOnPresenceTaskCompleteDelegate::CreateRaw(this, &FTestPresenceInterface::OnPresencePushWithSessionComplete))
```

<a id="sym-559776"></a>

## ENUM_CLASS_FLAGS

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.h, строка 31 · prototype

```
ENUM_CLASS_FLAGS(EPresenceTestStatus)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-559777"></a>

## FTestPresenceInterface::FTestPresenceInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.h, строка 36 · function

```
FTestPresenceInterface::FTestPresenceInterface(const FString & InSubName)
```

AST · строки 36–47

```
36 Инициализирует — : SubsystemName(InSubName), World(nullptr), RequiredFlags(EPresenceTestStatus::RequiredPassingFlags), CompletedTasks(EPresenceTestStatus::None), TasksAttempted(EPresenceTestStatus::None), bHasCreatedSession(false), bHasFailed(false), TestTimeStart(0.0), ArbitraryFetchTimeStart(0.0)
46 Пустое тело функции.
```

<a id="sym-559778"></a>

## FTestPresenceInterface::~FTestPresenceInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.h, строка 49 · prototype

```
FTestPresenceInterface::~FTestPresenceInterface()
```

[Разбор связанной реализации](symbols-0560.md#sym-559759)

<a id="sym-559779"></a>

## FTestPresenceInterface::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.h, строка 52 · prototype

```
bool FTestPresenceInterface::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0560.md#sym-559763)

Комментарий исходника

```
FTSTickerObjectBase
```

<a id="sym-559780"></a>

## FTestPresenceInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.h, строка 54 · prototype

```
void FTestPresenceInterface::Test(class UWorld * InWorld,const FString & RandomUser)
```

[Разбор связанной реализации](symbols-0560.md#sym-559764)

<a id="sym-559781"></a>

## FTestPresenceInterface::PrintPresence

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.h, строка 56 · prototype

```
void FTestPresenceInterface::PrintPresence(const FUniqueNetId & UserId,TSharedPtr<FOnlineUserPresence> & PresenceData) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559765)

<a id="sym-559782"></a>

## FTestPresenceInterface::FTestPresenceInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.h, строка 59 · function

```
FTestPresenceInterface::FTestPresenceInterface()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-559783"></a>

## FTestPresenceInterface::OnSelfPresenceFetchComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.h, строка 106 · prototype

```
void FTestPresenceInterface::OnSelfPresenceFetchComplete(const FUniqueNetId & UserId,const bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559767)

Комментарий исходника

```
Delegate functions
```

<a id="sym-559784"></a>

## FTestPresenceInterface::OnPresencePushComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.h, строка 107 · prototype

```
void FTestPresenceInterface::OnPresencePushComplete(const FUniqueNetId & UserId,const bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559768)

<a id="sym-559785"></a>

## FTestPresenceInterface::OnPresencePushWithSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.h, строка 108 · prototype

```
void FTestPresenceInterface::OnPresencePushWithSessionComplete(const FUniqueNetId & UserId,const bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559769)

<a id="sym-559786"></a>

## FTestPresenceInterface::OnFriendPresenceFetchComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.h, строка 109 · prototype

```
void FTestPresenceInterface::OnFriendPresenceFetchComplete(const FUniqueNetId & UserId,const bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559770)

<a id="sym-559787"></a>

## FTestPresenceInterface::OnRandomUserFetchComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.h, строка 110 · prototype

```
void FTestPresenceInterface::OnRandomUserFetchComplete(const FUniqueNetId & UserId,const bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559771)

<a id="sym-559788"></a>

## FTestPresenceInterface::OnPresenceRecieved

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.h, строка 111 · prototype

```
void FTestPresenceInterface::OnPresenceRecieved(const FUniqueNetId & UserId,const TSharedRef<FOnlineUserPresence> & PresenceData)
```

[Разбор связанной реализации](symbols-0560.md#sym-559772)

<a id="sym-559789"></a>

## FTestPresenceInterface::OnReadFriendsListComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.h, строка 112 · prototype

```
void FTestPresenceInterface::OnReadFriendsListComplete(int32 LocalUserNum,bool bWasSuccessful,const FString & ListName,const FString & ErrorStr)
```

[Разбор связанной реализации](symbols-0560.md#sym-559773)

<a id="sym-559790"></a>

## FTestPresenceInterface::OnCreateSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.h, строка 113 · prototype

```
void FTestPresenceInterface::OnCreateSessionComplete(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559774)

<a id="sym-559791"></a>

## FTestPresenceInterface::OnWorldDestroyed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.h, строка 114 · prototype

```
void FTestPresenceInterface::OnWorldDestroyed(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0560.md#sym-559761)

<a id="sym-559792"></a>

## FTestPresenceInterface::DelayedSessionPresenceWrite

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.h, строка 118 · prototype

```
void FTestPresenceInterface::DelayedSessionPresenceWrite()
```

[Разбор связанной реализации](symbols-0560.md#sym-559775)

<a id="sym-559793"></a>

## FTestPresenceInterface::PrintTestFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.h, строка 121 · prototype

```
FString FTestPresenceInterface::PrintTestFailure() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559762)

Комментарий исходника

```
Human readable str of failed tests
```

<a id="sym-559794"></a>

## FTestPresenceInterface::DoesPresenceMatchWithCache

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.h, строка 124 · prototype

```
bool FTestPresenceInterface::DoesPresenceMatchWithCache(const TSharedPtr<FOnlineUserPresence> & PresenceToTest) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559766)

Комментарий исходника

```
Testing if presence push is correct
```

<a id="sym-559795"></a>

## FTestPresenceInterface::CleanupTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPresenceInterface.h, строка 127 · prototype

```
void FTestPresenceInterface::CleanupTest()
```

[Разбор связанной реализации](symbols-0560.md#sym-559760)

Комментарий исходника

```
Clean up
```

<a id="sym-559796"></a>

## FTestPurchaseInterface::FTestPurchaseInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPurchaseInterface.cpp, строка 9 · function

```
FTestPurchaseInterface::FTestPurchaseInterface(const FString & InSubsystem)
```

AST · строки 9–14

```
10 Инициализирует — : OnlineSub(nullptr)
12 Вызывает UE_LOG_ONLINE_PURCHASE(Display, TEXT("FTestPurchaseInterface::FTestPurchaseInterface"))
13 Записывает в SubsystemName значение InSubsystem
```

<a id="sym-559797"></a>

## FTestPurchaseInterface::~FTestPurchaseInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPurchaseInterface.cpp, строка 16 · function

```
FTestPurchaseInterface::~FTestPurchaseInterface()
```

AST · строки 16–19

```
18 Вызывает UE_LOG_ONLINE_PURCHASE(Display, TEXT("FTestPurchaseInterface::~FTestPurchaseInterface"))
```

<a id="sym-559798"></a>

## FTestPurchaseInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPurchaseInterface.cpp, строка 21 · function

```
void FTestPurchaseInterface::Test(UWorld * InWorld,const FString & Namespace,const TArray<FString> & InOffersIds)
```

AST · строки 21–72

```
23 Вызывает UE_LOG_ONLINE_PURCHASE(Display, TEXT("FTestPurchaseInterface::Test"))
25 Записывает в OnlineSub значение Online::GetSubsystem(InWorld, SubsystemName.Len() ? FName(*SubsystemName, FNAME_Find) : NAME_None)
26 Если (OnlineSub != nullptr)
28   Если (OnlineSub->GetIdentityInterface().IsValid())
30     Записывает в LocalUserId значение OnlineSub->GetIdentityInterface()->GetUniquePlayerId(0)
32   Если (LocalUserId.IsValid())
34     Если (OnlineSub->GetPurchaseInterface().IsValid())
36       Если (InOffersIds.Num() > 0)
39         Перебор — for (const FString& OfferId : InOffersIds)
41           Вызывает CheckoutRequest.AddPurchaseOffer(FOfferNamespace(Namespace), FUniqueOfferId(OfferId), 1)
44         Вызывает StartNextTest()
45         Завершает вызов без значения
47       Иначе
49         Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("No offer ids specified for purchase"))
53     Иначе
55       Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("Failed to get Purchase interface for %s"), *SubsystemName)
59   Иначе
61     Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("No logged in user."))
65 Иначе
67   Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("Failed to get OSS interface for %s."), *SubsystemName)
71 Вызывает FinishTest()
```

<a id="sym-559799"></a>

## FTestPurchaseInterface::StartNextTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPurchaseInterface.cpp, строка 74 · function

```
void FTestPurchaseInterface::StartNextTest()
```

AST · строки 74–89

```
76 Если (!OnlineSub->GetPurchaseInterface()->IsAllowedToPurchase(*LocalUserId))
78   Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("Purchasing not allowed for user %s"), *LocalUserId->ToDebugString())
81   Вызывает FinishTest()
83 Иначе
86   Вызывает OnlineSub->GetPurchaseInterface()->QueryReceipts(*LocalUserId, true, FOnQueryReceiptsComplete::CreateRaw(this, &FTestPurchaseInterface::OnQueryReceiptsPreCheckout))
```

<a id="sym-559800"></a>

## DumpReceiptInfo

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPurchaseInterface.cpp, строка 91 · function

```
void DumpReceiptInfo(const TArray<FPurchaseReceipt> & Receipts)
```

AST · строки 91–98

```
93 Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT("Receipts=[%d]"), Receipts.Num())
94 Перебор — for (const FPurchaseReceipt& Receipt : Receipts)
96   Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT("%s"), *Receipt.ToJson())
```

<a id="sym-559801"></a>

## FTestPurchaseInterface::OnQueryReceiptsPreCheckout

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPurchaseInterface.cpp, строка 100 · function

```
void FTestPurchaseInterface::OnQueryReceiptsPreCheckout(const FOnlineError & Result)
```

AST · строки 100–111

```
102 Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT("Query receipts pre-checkout completed with Result=[%s]"), *Result.ToLogString())
104 Объявляет — TArray<FPurchaseReceipt> Receipts;
105 Вызывает OnlineSub->GetPurchaseInterface()->GetReceipts(*LocalUserId, Receipts)
106 Вызывает DumpReceiptInfo(Receipts)
109 Вызывает OnlineSub->GetPurchaseInterface()->Checkout(*LocalUserId, CheckoutRequest, FOnPurchaseCheckoutComplete::CreateRaw(this, &FTestPurchaseInterface::OnCheckoutComplete))
```

<a id="sym-559802"></a>

## FTestPurchaseInterface::OnCheckoutComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPurchaseInterface.cpp, строка 113 · function

```
void FTestPurchaseInterface::OnCheckoutComplete(const FOnlineError & Result,const TSharedRef<FPurchaseReceipt> & Receipt)
```

AST · строки 113–120

```
115 Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT("Checkout completed with Result=[%s]"), *Result.ToLogString())
118 Вызывает OnlineSub->GetPurchaseInterface()->QueryReceipts(*LocalUserId, true, FOnQueryReceiptsComplete::CreateRaw(this, &FTestPurchaseInterface::OnQueryReceiptsPostCheckout))
```

<a id="sym-559803"></a>

## FTestPurchaseInterface::OnQueryReceiptsPostCheckout

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPurchaseInterface.cpp, строка 122 · function

```
void FTestPurchaseInterface::OnQueryReceiptsPostCheckout(const FOnlineError & Result)
```

AST · строки 122–132

```
124 Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT("Query receipts post-checkout completed with Result=[%s]"), *Result.ToLogString())
126 Объявляет — TArray<FPurchaseReceipt> Receipts;
127 Вызывает OnlineSub->GetPurchaseInterface()->GetReceipts(*LocalUserId, Receipts)
128 Вызывает DumpReceiptInfo(Receipts)
131 Вызывает FinishTest()
```

<a id="sym-559804"></a>

## FTestPurchaseInterface::FinishTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPurchaseInterface.cpp, строка 134 · function

```
void FTestPurchaseInterface::FinishTest()
```

AST · строки 134–137

```
136 Операция — delete this
```

<a id="sym-559805"></a>

## FTestPurchaseInterface::StartNextTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPurchaseInterface.h, строка 35 · prototype

```
void FTestPurchaseInterface::StartNextTest()
```

[Разбор связанной реализации](symbols-0560.md#sym-559799)

Комментарий исходника

```
Step through the various tests that should be run and initiate the next one
```

<a id="sym-559806"></a>

## FTestPurchaseInterface::FinishTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPurchaseInterface.h, строка 40 · prototype

```
void FTestPurchaseInterface::FinishTest()
```

[Разбор связанной реализации](symbols-0560.md#sym-559804)

Комментарий исходника

```
Finish/cleanup the tests
```

<a id="sym-559807"></a>

## FTestPurchaseInterface::OnCheckoutComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPurchaseInterface.h, строка 43 · prototype

```
void FTestPurchaseInterface::OnCheckoutComplete(const FOnlineError & Result,const TSharedRef<FPurchaseReceipt> & Receipt)
```

[Разбор связанной реализации](symbols-0560.md#sym-559802)

Комментарий исходника

```
checkout completion
```

<a id="sym-559808"></a>

## FTestPurchaseInterface::OnQueryReceiptsPreCheckout

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPurchaseInterface.h, строка 45 · prototype

```
void FTestPurchaseInterface::OnQueryReceiptsPreCheckout(const FOnlineError & Result)
```

[Разбор связанной реализации](symbols-0560.md#sym-559801)

Комментарий исходника

```
receipt query completion
```

<a id="sym-559809"></a>

## FTestPurchaseInterface::OnQueryReceiptsPostCheckout

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPurchaseInterface.h, строка 47 · prototype

```
void FTestPurchaseInterface::OnQueryReceiptsPostCheckout(const FOnlineError & Result)
```

[Разбор связанной реализации](symbols-0560.md#sym-559803)

Комментарий исходника

```
receipt query completion
```

<a id="sym-559810"></a>

## FTestPurchaseInterface::FTestPurchaseInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPurchaseInterface.h, строка 56 · prototype

```
FTestPurchaseInterface::FTestPurchaseInterface(const FString & InSubsystem)
```

[Разбор связанной реализации](symbols-0560.md#sym-559796)

Комментарий исходника

```
Constructor which sets the subsystem name to test

@param InSubsystem the subsystem to test
```

<a id="sym-559811"></a>

## FTestPurchaseInterface::~FTestPurchaseInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPurchaseInterface.h, строка 61 · prototype

```
FTestPurchaseInterface::~FTestPurchaseInterface()
```

[Разбор связанной реализации](symbols-0560.md#sym-559797)

Комментарий исходника

```
Destructor
```

<a id="sym-559812"></a>

## FTestPurchaseInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestPurchaseInterface.h, строка 69 · prototype

```
void FTestPurchaseInterface::Test(class UWorld * InWorld,const FString & Namespace,const TArray<FString> & InOffersIds)
```

[Разбор связанной реализации](symbols-0560.md#sym-559798)

Комментарий исходника

```
Kicks off all of the testing process

@param Namespace for the offers
@param InPurchaseIds list of offer/product ids to to purchase
```

<a id="sym-559813"></a>

## TestOnlineGameSettings::TestOnlineGameSettings

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 19 · function

```
TestOnlineGameSettings::TestOnlineGameSettings(bool bTestingLAN=false,const FOnlineSessionSettings & SettingsOverride=FOnlineSessionSettings ())
```

AST · строки 19–48

```
21 Записывает в NumPublicConnections значение 10
22 Записывает в NumPrivateConnections значение 0
23 Записывает в bIsLANMatch значение bTestingLAN
24 Записывает в bShouldAdvertise значение true
25 Записывает в bAllowJoinInProgress значение true
26 Записывает в bAllowInvites значение true
27 Записывает в bAllowJoinViaPresence значение true
28 Записывает в bAllowJoinViaPresenceFriendsOnly значение false
30 Вызывает Set(FName(TEXT("TESTSETTING1")), (int32)5, EOnlineDataAdvertisementType::ViaOnlineService, 0)
31 Вызывает Set(FName(TEXT("TESTSETTING2")), (float)5.0f, EOnlineDataAdvertisementType::ViaOnlineService, 1)
32 Вызывает Set(FName(TEXT("TESTSETTING3")), FString(TEXT("Hello")), EOnlineDataAdvertisementType::ViaOnlineService, 2)
33 Вызывает Set(FName(TEXT("TESTSETTING4")), FString(TEXT("Test4")), EOnlineDataAdvertisementType::ViaPingOnly)
34 Вызывает Set(FName(TEXT("TESTSETTING5")), FString(TEXT("Test5")), EOnlineDataAdvertisementType::ViaPingOnly)
35 Вызывает Set(SETTING_CUSTOM, FString(TEXT("CustomData123")), EOnlineDataAdvertisementType::ViaOnlineService)
37 Цикл — for (FSessionSettings::TConstIterator It(SettingsOverride.Settings); It; ++It)
39   Объявляет — FName Key = It.Key();
40   Объявляет — const FOnlineSessionSetting& Setting = It.Value();
42   Объявляет — FOnlineSessionSetting* HostSetting = Settings.Find(Key);
43   Если (HostSetting)
45     Записывает в HostSetting->Data значение Setting.Data
```

<a id="sym-559814"></a>

## TestOnlineGameSettings::~TestOnlineGameSettings

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 50 · function

```
TestOnlineGameSettings::~TestOnlineGameSettings()
```

AST · строки 50–53

```
51 Пустое тело функции.
```

<a id="sym-559815"></a>

## TestOnlineGameSettings::AddWorldSettings

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 55 · function

```
void TestOnlineGameSettings::AddWorldSettings(UWorld * InWorld)
```

AST · строки 55–77

```
57 Если (InWorld)
59   Объявляет — const FString MapName = InWorld->GetMapName();
60   Вызывает Set(SETTING_MAPNAME, MapName, EOnlineDataAdvertisementType::ViaOnlineService)
62   Объявляет — AGameModeBase const* const GameModeBase = InWorld->GetAuthGameMode();
63   Объявляет — AGameMode const* const GameMode = Cast<AGameMode>(GameModeBase);
64   Если (GameModeBase != NULL)
67     Объявляет — FString GameModeStr = GameModeBase->GetClass()->GetName();
68     Вызывает Set(SETTING_GAMEMODE, GameModeStr, EOnlineDataAdvertisementType::ViaOnlineService)
71   Если (GameMode != NULL)
74     Вызывает Set(SETTING_NUMBOTS, GameMode->NumBots, EOnlineDataAdvertisementType::ViaOnlineService)
```

<a id="sym-559816"></a>

## TestOnlineSearchSettings::TestOnlineSearchSettings

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 86 · function

```
TestOnlineSearchSettings::TestOnlineSearchSettings(bool bSearchingLAN=false,const FOnlineSessionSettings & SettingsOverride=FOnlineSessionSettings ())
```

AST · строки 86–108

```
88 Записывает в bIsLanQuery значение bSearchingLAN
89 Записывает в MaxSearchResults значение 10
90 Записывает в PingBucketSize значение 50
92 Вызывает QuerySettings.Set(FName(TEXT("TESTSETTING1")), (int32)5, EOnlineComparisonOp::Equals, 0)
93 Вызывает QuerySettings.Set(FName(TEXT("TESTSETTING2")), (float)5.0f, EOnlineComparisonOp::Equals, 1)
94 Вызывает QuerySettings.Set(FName(TEXT("TESTSETTING3")), FString(TEXT("Hello")), EOnlineComparisonOp::Equals, 2)
96 Цикл — for (FSessionSettings::TConstIterator It(SettingsOverride.Settings); It; ++It)
98   Объявляет — FName Key = It.Key();
99   Объявляет — const FOnlineSessionSetting& Setting = It.Value();
101   Объявляет — FOnlineSessionSearchParam* QuerySetting = QuerySettings.SearchParams.Find(Key);
102   Если (QuerySetting)
104     Записывает в QuerySetting->Data значение Setting.Data
```

<a id="sym-559817"></a>

## TestOnlineSearchSettings::~TestOnlineSearchSettings

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 110 · function

```
TestOnlineSearchSettings::~TestOnlineSearchSettings()
```

AST · строки 110–113

```
111 Пустое тело функции.
```

<a id="sym-559818"></a>

## FTestSessionInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 116 · function

```
void FTestSessionInterface::Test(UWorld * InWorld,bool bTestLAN,bool bIsMatchmaking,const FOnlineSessionSettings & SettingsOverride)
```

AST · строки 116–200

```
118 Объявляет — IOnlineSubsystem* OnlineSub = Online::GetSubsystem(InWorld, FName(*Subsystem));
119 Вызывает check(OnlineSub)
121 Записывает в World значение InWorld
122 Вызывает GEngine->OnWorldDestroyed().AddRaw(this, &FTestSessionInterface::WorldDestroyed)
124 Если (OnlineSub->GetIdentityInterface().IsValid())
126   Записывает в UserId значение OnlineSub->GetIdentityInterface()->GetUniquePlayerId(0)
130 Записывает в Identity значение OnlineSub->GetIdentityInterface()
131 Записывает в SessionInt значение OnlineSub->GetSessionInterface()
132 Вызывает check(SessionInt.IsValid())
133 Записывает в Friends значение OnlineSub->GetFriendsInterface()
136 Записывает в OnCreateSessionCompleteDelegate значение FOnCreateSessionCompleteDelegate::CreateRaw(this, &FTestSessionInterface::OnCreateSessionComplete)
137 Записывает в OnStartSessionCompleteDelegate значение FOnStartSessionCompleteDelegate::CreateRaw(this, &FTestSessionInterface::OnStartSessionComplete)
138 Записывает в OnEndSessionCompleteDelegate значение FOnEndSessionCompleteDelegate::CreateRaw(this, &FTestSessionInterface::OnEndSessionComplete)
139 Записывает в OnDestroySessionCompleteDelegate значение FOnDestroySessionCompleteDelegate::CreateRaw(this, &FTestSessionInterface::OnDestroySessionComplete)
141 Записывает в OnUpdateSessionCompleteDelegate значение FOnUpdateSessionCompleteDelegate::CreateRaw(this, &FTestSessionInterface::OnUpdateSessionComplete)
143 Записывает в OnJoinSessionCompleteDelegate значение FOnJoinSessionCompleteDelegate::CreateRaw(this, &FTestSessionInterface::OnJoinSessionComplete)
144 Записывает в OnEndForJoinSessionCompleteDelegate значение FOnEndSessionCompleteDelegate::CreateRaw(this, &FTestSessionInterface::OnEndForJoinSessionComplete)
145 Записывает в OnDestroyForJoinSessionCompleteDelegate значение FOnDestroySessionCompleteDelegate::CreateRaw(this, &FTestSessionInterface::OnDestroyForJoinSessionComplete)
147 Записывает в OnFindFriendSessionCompleteDelegate значение FOnFindFriendSessionCompleteDelegate::CreateRaw(this, &FTestSessionInterface::OnFindFriendSessionComplete)
148 Записывает в OnFindFriendSessionForListFriendSessionsCompleteDelegate значение FOnFindFriendSessionCompleteDelegate::CreateRaw(this, &FTestSessionInterface::OnFindFriendSessionForListFriendSessionsComplete)
150 Записывает в OnRegisterPlayersCompleteDelegate значение FOnRegisterPlayersCompleteDelegate::CreateRaw(this, &FTestSessionInterface::OnRegisterPlayerComplete)
151 Записывает в OnUnregisterPlayersCompleteDelegate значение FOnRegisterPlayersCompleteDelegate::CreateRaw(this, &FTestSessionInterface::OnUnregisterPlayerComplete)
153 Записывает в OnFindSessionsCompleteDelegate значение FOnFindSessionsCompleteDelegate::CreateRaw(this, &FTestSessionInterface::OnFindSessionsComplete)
154 Записывает в OnCancelFindSessionsCompleteDelegate значение FOnCancelFindSessionsCompleteDelegate::CreateRaw(this, &FTestSessionInterface::OnCancelFindSessionsComplete)
156 Записывает в OnMatchmakingCompleteDelegate значение FOnMatchmakingCompleteDelegate::CreateRaw(this, &FTestSessionInterface::OnMatchmakingComplete)
159 Если (Friends.IsValid())
161   Вызывает Friends->ReadFriendsList(0, EFriendsLists::ToString(EFriendsLists::Default), FOnReadFriendsListComplete::CreateRaw(this, &FTestSessionInterface::OnReadFriendsListComplete))
164 Если (bIsMatchmaking)
166   Записывает в HostSettings значение MakeShareable(new TestOnlineGameSettings(bTestLAN, SettingsOverride))
167   Вызывает HostSettings->AddWorldSettings(InWorld)
169   Записывает в SearchSettings значение MakeShareable(new TestOnlineSearchSettings(bTestLAN, SettingsOverride))
170   Объявляет — TSharedRef<FOnlineSessionSearch> SearchSettingsRef = SearchSettings.ToSharedRef();
172   Записывает в OnMatchmakingCompleteDelegateHandle значение SessionInt->AddOnMatchmakingCompleteDelegate_Handle(OnMatchmakingCompleteDelegate)
174   Объявляет — TArray<FUniqueNetIdRef> LocalPlayers;
175   Вызывает LocalPlayers.Add(UserId.ToSharedRef())
177   Вызывает SessionInt->StartMatchmaking(LocalPlayers, NAME_GameSession, *HostSettings, SearchSettingsRef)
180 Иначе
180   Если (bIsHost)
182     Записывает в HostSettings значение MakeShareable(new TestOnlineGameSettings(bTestLAN, SettingsOverride))
183     Вызывает HostSettings->AddWorldSettings(InWorld)
185     Записывает в OnCreateSessionCompleteDelegateHandle значение SessionInt->AddOnCreateSessionCompleteDelegate_Handle(OnCreateSessionCompleteDelegate)
186     Вызывает SessionInt->CreateSession(0, NAME_GameSession, *HostSettings)
188   Иначе
190     Записывает в SearchSettings значение MakeShareable(new TestOnlineSearchSettings(bTestLAN, SettingsOverride))
191     Объявляет — TSharedRef<FOnlineSessionSearch> SearchSettingsRef = SearchSettings.ToSharedRef();
193     Записывает в OnFindSessionsCompleteDelegateHandle значение SessionInt->AddOnFindSessionsCompleteDelegate_Handle(OnFindSessionsCompleteDelegate)
194     Вызывает SessionInt->FindSessions(0, SearchSettingsRef)
198 Записывает в OnSessionUserInviteAcceptedDelegate значение FOnSessionUserInviteAcceptedDelegate::CreateRaw(this, &FTestSessionInterface::OnSessionUserInviteAccepted)
199 Записывает в OnSessionUserInviteAcceptedDelegateHandle значение SessionInt->AddOnSessionUserInviteAcceptedDelegate_Handle(OnSessionUserInviteAcceptedDelegate)
```

<a id="sym-559819"></a>

## FTestSessionInterface::ClearDelegates

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 202 · function

```
void FTestSessionInterface::ClearDelegates()
```

AST · строки 202–206

```
204 Вызывает SessionInt->ClearOnSessionUserInviteAcceptedDelegate_Handle(OnSessionUserInviteAcceptedDelegateHandle)
205 Вызывает GEngine->OnWorldDestroyed().RemoveAll(this)
```

<a id="sym-559820"></a>

## FTestSessionInterface::WorldDestroyed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 208 · function

```
void FTestSessionInterface::WorldDestroyed(UWorld * InWorld)
```

AST · строки 208–214

```
210 Если (InWorld == World)
212   Записывает в World значение NULL
```

<a id="sym-559821"></a>

## FTestSessionInterface::OnReadFriendsListComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 216 · function

```
void FTestSessionInterface::OnReadFriendsListComplete(int32 LocalUserNum,bool bWasSuccessful,const FString & ListName,const FString & ErrorStr)
```

AST · строки 216–223

```
218 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("OnReadFriendsListComplete LocalUserNum: %d bSuccess: %d %s"), LocalUserNum, bWasSuccessful, *ErrorStr)
219 Если (bWasSuccessful)
221   Вызывает Friends->GetFriendsList(LocalUserNum, ListName, FriendsCache)
```

<a id="sym-559822"></a>

## FTestSessionInterface::OnSessionUserInviteAccepted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 225 · function

```
void FTestSessionInterface::OnSessionUserInviteAccepted(bool bWasSuccessful,int32 ControllerId,FUniqueNetIdPtr InUserId,const FOnlineSessionSearchResult & SearchResult)
```

AST · строки 225–234

```
227 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("OnSessionInviteAccepted ControllerId: %d bSuccess: %d"), ControllerId, bWasSuccessful)
230 Если (bWasSuccessful)
232   Вызывает JoinSession(ControllerId, NAME_GameSession, SearchResult)
```

<a id="sym-559823"></a>

## FTestSessionInterface::OnEndForJoinSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 236 · function

```
void FTestSessionInterface::OnEndForJoinSessionComplete(FName SessionName,bool bWasSuccessful)
```

AST · строки 236–241

```
238 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("OnEndForJoinSessionComplete %s bSuccess: %d"), *SessionName.ToString(), bWasSuccessful)
239 Вызывает SessionInt->ClearOnEndSessionCompleteDelegate_Handle(OnEndForJoinSessionCompleteDelegateHandle)
240 Записывает в OnDestroyForJoinSessionCompleteDelegateHandle значение DestroyExistingSession(SessionName, OnDestroyForJoinSessionCompleteDelegate)
```

<a id="sym-559824"></a>

## FTestSessionInterface::EndExistingSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 243 · function

```
FDelegateHandle FTestSessionInterface::EndExistingSession(FName SessionName,FOnEndSessionCompleteDelegate & Delegate)
```

AST · строки 243–248

```
245 Объявляет — FDelegateHandle DelegateHandle = SessionInt->AddOnEndSessionCompleteDelegate_Handle(Delegate);
246 Вызывает SessionInt->EndSession(SessionName)
247 Возвращает DelegateHandle
```

<a id="sym-559825"></a>

## FTestSessionInterface::OnDestroyForJoinSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 250 · function

```
void FTestSessionInterface::OnDestroyForJoinSessionComplete(FName SessionName,bool bWasSuccessful)
```

AST · строки 250–255

```
252 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("OnDestroyForJoinSessionComplete %s bSuccess: %d"), *SessionName.ToString(), bWasSuccessful)
253 Вызывает SessionInt->ClearOnDestroySessionCompleteDelegate_Handle(OnDestroyForJoinSessionCompleteDelegateHandle)
254 Вызывает JoinSession(0, SessionName, CachedSessionResult)
```

<a id="sym-559826"></a>

## FTestSessionInterface::DestroyExistingSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 257 · function

```
FDelegateHandle FTestSessionInterface::DestroyExistingSession(FName SessionName,FOnDestroySessionCompleteDelegate & Delegate)
```

AST · строки 257–262

```
259 Объявляет — FDelegateHandle DelegateHandle = SessionInt->AddOnDestroySessionCompleteDelegate_Handle(Delegate);
260 Вызывает SessionInt->DestroySession(SessionName)
261 Возвращает DelegateHandle
```

<a id="sym-559827"></a>

## FTestSessionInterface::OnRegisterPlayerComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 264 · function

```
void FTestSessionInterface::OnRegisterPlayerComplete(FName SessionName,const TArray<FUniqueNetIdRef> & Players,bool bWasSuccessful)
```

AST · строки 264–268

```
266 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("OnRegisterPlayerComplete %s bSuccess: %d"), *SessionName.ToString(), bWasSuccessful)
267 Вызывает SessionInt->ClearOnRegisterPlayersCompleteDelegate_Handle(OnRegisterPlayersCompleteDelegateHandle)
```

<a id="sym-559828"></a>

## FTestSessionInterface::OnUnregisterPlayerComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 270 · function

```
void FTestSessionInterface::OnUnregisterPlayerComplete(FName SessionName,const TArray<FUniqueNetIdRef> & Players,bool bWasSuccessful)
```

AST · строки 270–274

```
272 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("OnUnregisterPlayerComplete %s bSuccess: %d"), *SessionName.ToString(), bWasSuccessful)
273 Вызывает SessionInt->ClearOnUnregisterPlayersCompleteDelegate_Handle(OnUnregisterPlayersCompleteDelegateHandle)
```

<a id="sym-559829"></a>

## FTestSessionInterface::JoinSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 276 · function

```
void FTestSessionInterface::JoinSession(int32 ControllerId,FName SessionName,const FOnlineSessionSearchResult & SearchResult)
```

AST · строки 276–290

```
279 Объявляет — EOnlineSessionState::Type SessionState = SessionInt->GetSessionState(SessionName);
280 Если (SessionState != EOnlineSessionState::NoSession)
282   Записывает в CachedSessionResult значение SearchResult
283   Записывает в OnEndForJoinSessionCompleteDelegateHandle значение EndExistingSession(SessionName, OnEndForJoinSessionCompleteDelegate)
285 Иначе
287   Записывает в OnJoinSessionCompleteDelegateHandle значение SessionInt->AddOnJoinSessionCompleteDelegate_Handle(OnJoinSessionCompleteDelegate)
288   Вызывает SessionInt->JoinSession(ControllerId, SessionName, SearchResult)
```

<a id="sym-559830"></a>

## FTestSessionInterface::OnCreateSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 292 · function

```
void FTestSessionInterface::OnCreateSessionComplete(FName SessionName,bool bWasSuccessful)
```

AST · строки 292–298

```
294 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("OnCreateSessionComplete %s bSuccess: %d"), *SessionName.ToString(), bWasSuccessful)
295 Вызывает SessionInt->ClearOnCreateSessionCompleteDelegate_Handle(OnCreateSessionCompleteDelegateHandle)
297 Записывает в bWasLastCommandSuccessful значение bWasSuccessful
```

<a id="sym-559831"></a>

## FTestSessionInterface::OnStartSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 300 · function

```
void FTestSessionInterface::OnStartSessionComplete(FName SessionName,bool bWasSuccessful)
```

AST · строки 300–306

```
302 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("OnStartSessionComplete %s bSuccess: %d"), *SessionName.ToString(), bWasSuccessful)
303 Вызывает SessionInt->ClearOnStartSessionCompleteDelegate_Handle(OnStartSessionCompleteDelegateHandle)
305 Записывает в bWasLastCommandSuccessful значение bWasSuccessful
```

<a id="sym-559832"></a>

## FTestSessionInterface::OnEndSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 308 · function

```
void FTestSessionInterface::OnEndSessionComplete(FName SessionName,bool bWasSuccessful)
```

AST · строки 308–314

```
310 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("OnEndSessionComplete %s bSuccess: %d"), *SessionName.ToString(), bWasSuccessful)
311 Вызывает SessionInt->ClearOnEndSessionCompleteDelegate_Handle(OnEndSessionCompleteDelegateHandle)
313 Записывает в bWasLastCommandSuccessful значение bWasSuccessful
```

<a id="sym-559833"></a>

## FTestSessionInterface::OnDestroySessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 316 · function

```
void FTestSessionInterface::OnDestroySessionComplete(FName SessionName,bool bWasSuccessful)
```

AST · строки 316–320

```
318 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("OnDestroySessionComplete %s bSuccess: %d"), *SessionName.ToString(), bWasSuccessful)
319 Вызывает SessionInt->ClearOnDestroySessionCompleteDelegate_Handle(OnDestroySessionCompleteDelegateHandle)
```

<a id="sym-559834"></a>

## FTestSessionInterface::OnUpdateSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 322 · function

```
void FTestSessionInterface::OnUpdateSessionComplete(FName SessionName,bool bWasSuccessful)
```

AST · строки 322–326

```
324 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("OnUpdateSessionComplete %s bSuccess: %d"), *SessionName.ToString(), bWasSuccessful)
325 Вызывает SessionInt->ClearOnUpdateSessionCompleteDelegate_Handle(OnUpdateSessionCompleteDelegateHandle)
```

<a id="sym-559835"></a>

## FTestSessionInterface::OnJoinSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 328 · function

```
void FTestSessionInterface::OnJoinSessionComplete(FName SessionName,EOnJoinSessionCompleteResult::Type Result)
```

AST · строки 328–349

```
330 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("OnJoinSessionComplete %s bSuccess: %d"), *SessionName.ToString(), static_cast<int32>(Result))
331 Вызывает SessionInt->ClearOnJoinSessionCompleteDelegate_Handle(OnJoinSessionCompleteDelegateHandle)
333 Если (Result == EOnJoinSessionCompleteResult::Success)
335   Объявляет — FString URL;
336   Если (World && SessionInt->GetResolvedConnectString(SessionName, URL))
338     Объявляет — APlayerController* PC = UGameplayStatics::GetPlayerController(World, 0);
339     Если (PC)
341       Вызывает PC->ClientTravel(URL, TRAVEL_Absolute)
344   Иначе
346     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to join session %s"), *SessionName.ToString())
```

<a id="sym-559836"></a>

## FTestSessionInterface::OnFindFriendSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 351 · function

```
void FTestSessionInterface::OnFindFriendSessionComplete(int32 LocalUserNum,bool bWasSuccessful,const TArray<FOnlineSessionSearchResult> & SearchResult)
```

AST · строки 351–370

```
353 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("OnFindFriendSessionComplete LocalUserNum: %d bSuccess: %d"), LocalUserNum, bWasSuccessful)
355 Объявляет — FDelegateHandle DelegateHandle = OnFindFriendSessionCompleteDelegateHandles.FindRef(LocalUserNum);
356 Вызывает SessionInt->ClearOnFindFriendSessionCompleteDelegate_Handle(LocalUserNum, DelegateHandle)
357 Вызывает OnFindFriendSessionCompleteDelegateHandles.Remove(LocalUserNum)
358 Если (bWasSuccessful)
361   Если (SearchResult.Num() > 0 && SearchResult[0].Session.OwningUserId.IsValid() && SearchResult[0].Session.SessionInfo.IsValid())
363     Вызывает JoinSession(LocalUserNum, NAME_GameSession, SearchResult[0])
365   Иначе
367     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Join friend returned no search result."))
```

<a id="sym-559837"></a>

## FTestSessionInterface::OnFindFriendSessionForListFriendSessionsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 372 · function

```
void FTestSessionInterface::OnFindFriendSessionForListFriendSessionsComplete(int32 LocalUserNum,bool bWasSuccessful,const TArray<FOnlineSessionSearchResult> & SearchResult)
```

AST · строки 372–385

```
374 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("OnFindFriendSessionComplete LocalUserNum: %d bSuccess: %d Result Count: %d"), LocalUserNum, bWasSuccessful, SearchResult.Num())
376 Объявляет — FDelegateHandle DelegateHandle = OnFindFriendSessionCompleteDelegateHandles.FindRef(LocalUserNum);
377 Вызывает SessionInt->ClearOnFindFriendSessionCompleteDelegate_Handle(LocalUserNum, DelegateHandle)
378 Вызывает OnFindFriendSessionCompleteDelegateHandles.Remove(LocalUserNum)
380 Перебор — for (const FOnlineSessionSearchResult& Result : SearchResult)
382   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("\tSession:"))
383   Вызывает DumpSession(&Result.Session)
```

<a id="sym-559838"></a>

## FTestSessionInterface::OnFindSessionsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 387 · function

```
void FTestSessionInterface::OnFindSessionsComplete(bool bWasSuccessful)
```

AST · строки 387–398

```
389 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("OnFindSessionsComplete bSuccess: %d"), bWasSuccessful)
390 Вызывает SessionInt->ClearOnFindSessionsCompleteDelegate_Handle(OnFindSessionsCompleteDelegateHandle)
392 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Num Search Results: %d"), SearchSettings->SearchResults.Num())
393 Цикл — for (int32 SearchIdx=0; SearchIdx<SearchSettings->SearchResults.Num(); SearchIdx++)
395   Объявляет — const FOnlineSessionSearchResult& SearchResult = SearchSettings->SearchResults[SearchIdx];
396   Вызывает DumpSession(&SearchResult.Session)
```

<a id="sym-559839"></a>

## FTestSessionInterface::OnFindSessionByIdComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 400 · function

```
void FTestSessionInterface::OnFindSessionByIdComplete(int32 LocalUserNum,bool bWasSuccessful,const FOnlineSessionSearchResult & SearchResult)
```

AST · строки 400–408

```
402 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("OnFindSessionByIdComplete bSuccess: %d"), bWasSuccessful)
404 Вызывает DumpSession(&SearchResult.Session)
406 Записывает в SearchSettings значение MakeShared<TestOnlineSearchSettings>(false)
407 Вызывает SearchSettings->SearchResults.Emplace(SearchResult)
```

<a id="sym-559840"></a>

## FTestSessionInterface::OnCancelFindSessionsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 410 · function

```
void FTestSessionInterface::OnCancelFindSessionsComplete(bool bWasSuccessful)
```

AST · строки 410–414

```
412 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("OnCancelFindSessionsComplete bSuccess: %d"), bWasSuccessful)
413 Вызывает SessionInt->ClearOnCancelFindSessionsCompleteDelegate_Handle(OnCancelFindSessionsCompleteDelegateHandle)
```

<a id="sym-559841"></a>

## FTestSessionInterface::OnMatchmakingComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 416 · function

```
void FTestSessionInterface::OnMatchmakingComplete(FName SessionName,bool bWasSuccessful)
```

AST · строки 416–424

```
418 Вызывает SessionInt->ClearOnMatchmakingCompleteDelegate_Handle(OnMatchmakingCompleteDelegateHandle)
419 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("OnMatchmakingComplete %s bSuccess: %d"), *SessionName.ToString(), bWasSuccessful)
420 Если (bWasSuccessful)
422   Вызывает SessionInt->DumpSessionState()
```

<a id="sym-559842"></a>

## FTestSessionInterface::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 426 · function

```
bool FTestSessionInterface::Tick(float DeltaTime)
```

AST · строки 426–450

```
428 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FTestSessionInterface_Tick)
430 Если (TestPhase != LastTestPhase)
432   Записывает в LastTestPhase значение TestPhase
433   Если (!bOverallSuccess)
435     Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Testing failed in phase %d"), LastTestPhase)
436     Записывает в TestPhase значение 3
439   Выбор ветви — switch(TestPhase)
441     Ветка 0
442       Выходит из ближайшего цикла или switch — break;
443     Ветка 1
444       Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("TESTING COMPLETE Success:%s!"), bOverallSuccess ? TEXT("true") : TEXT("false"))
445       Операция — delete this
446       Возвращает false
449 Возвращает true
```

<a id="sym-559843"></a>

## FTestSessionInterface::Exec_Runtime

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.cpp, строка 452 · function

```
bool FTestSessionInterface::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 452–665

```
454 Объявляет — bool bWasHandled = false;
456 Объявляет — int32 LocalUserNum = 0;
459 Если (FParse::Command(&Cmd, TEXT("TESTSESSION")))
462   Объявляет — FString Token;
463   Объявляет — FName SessionName = FParse::Value(Cmd, TEXT("Name="), Token) ? FName(*Token) : NAME_GameSession;
464   Если (Token.Len() > 0)
466     Обновляет Cmd операцией += с FCString::Strlen(TEXT("Name=")) + Token.Len()
469   Если (FParse::Command(&Cmd, TEXT("SEARCH")))
471     Если (SearchSettings.IsValid())
473       Объявляет — TSharedRef<FOnlineSessionSearch> SearchSettingsRef = SearchSettings.ToSharedRef();
475       Записывает в OnFindSessionsCompleteDelegateHandle значение SessionInt->AddOnFindSessionsCompleteDelegate_Handle(OnFindSessionsCompleteDelegate)
476       Вызывает SessionInt->FindSessions(LocalUserNum, SearchSettingsRef)
478     Записывает в bWasHandled значение true
480   Иначе
480     Если (FParse::Command(&Cmd, TEXT("FINDBYID")))
482       Объявляет — FString SessionIdStr;
483       Если (FParse::Token(Cmd, SessionIdStr, true))
485         Объявляет — FUniqueNetIdPtr SessionId = SessionInt->CreateSessionIdFromString(SessionIdStr);
486         Если (SessionId.IsValid())
488           Объявляет — FOnSingleSessionResultCompleteDelegate CompletionDelegate;
489           Вызывает CompletionDelegate.BindRaw(this, &FTestSessionInterface::OnFindSessionByIdComplete)
490           Объявляет — FUniqueNetIdPtr LocalUserId = Identity->GetUniquePlayerId(LocalUserNum);
491           Вызывает check(LocalUserId.IsValid())
492           Вызывает SessionInt->FindSessionById(*LocalUserId, *SessionId, *LocalUserId, CompletionDelegate)
495       Записывает в bWasHandled значение true
497     Иначе
497       Если (FParse::Command(&Cmd, TEXT("JOIN")))
499         Объявляет — int32 SearchIdx = 0;
500         Объявляет — TCHAR SearchIdxStr[256];
501         Если (FParse::Token(Cmd, SearchIdxStr, UE_ARRAY_COUNT(SearchIdxStr), true))
503           Записывает в SearchIdx значение FCString::Atoi(SearchIdxStr)
505         Если (SearchSettings->SearchResults.IsValidIndex(SearchIdx))
507           Вызывает JoinSession(LocalUserNum, SessionName, SearchSettings->SearchResults[SearchIdx])
509         Записывает в bWasHandled значение true
511       Иначе
511         Если (FParse::Command(&Cmd, TEXT("JOINFRIEND")))
513           Если (FParse::Command(&Cmd, TEXT("LOBBY")))
515             Объявляет — TCHAR FriendNameStr[256];
516             Если (FParse::Token(Cmd, FriendNameStr, UE_ARRAY_COUNT(FriendNameStr), true))
518               Цикл — for (int32 FriendIdx=0; FriendIdx<FriendsCache.Num(); FriendIdx++)
520                 Объявляет — const FOnlineFriend& Friend = *FriendsCache[FriendIdx];
521                 Если (Friend.GetDisplayName() == FriendNameStr)
523                   Вызывает OnFindFriendSessionCompleteDelegateHandles.Add(LocalUserNum, SessionInt->AddOnFindFriendSessionCompleteDelegate_Handle(LocalUserNum, OnFindFriendSessionCompleteDelegate))
524                   Вызывает SessionInt->FindFriendSession(LocalUserNum, *Friend.GetUserId())
525                   Выходит из ближайшего цикла или switch — break;
530           Иначе
532             Объявляет — TCHAR FriendIdStr[256];
533             Если (FParse::Token(Cmd, FriendIdStr, UE_ARRAY_COUNT(FriendIdStr), true))
535               Объявляет — FUniqueNetIdPtr FriendId = Identity->CreateUniquePlayerId((uint8*)FriendIdStr, FCString::Strlen(FriendIdStr));
536               Если (!FriendId.IsValid())
538                 Записывает в FriendId значение Identity->CreateUniquePlayerId(FriendIdStr)
541               Если (FriendId.IsValid())
543                 Вызывает OnFindFriendSessionCompleteDelegateHandles.Add(LocalUserNum, SessionInt->AddOnFindFriendSessionCompleteDelegate_Handle(LocalUserNum, OnFindFriendSessionCompleteDelegate))
544                 Вызывает SessionInt->FindFriendSession(LocalUserNum, *FriendId)
548           Записывает в bWasHandled значение true
550         Иначе
550           Если (FParse::Command(&Cmd, TEXT("LISTFRIENDSESSIONS")))
552             Объявляет — TArray<FUniqueNetIdRef> FriendList;
553             Цикл — for (int32 FriendIdx = 0; FriendIdx < FriendsCache.Num(); FriendIdx++)
555               Объявляет — const FOnlineFriend& Friend = *FriendsCache[FriendIdx];
556               Вызывает FriendList.Add(Friend.GetUserId())
558             Вызывает SessionInt->FindFriendSession(*Identity->GetUniquePlayerId(LocalUserNum).ToSharedRef(), FriendList)
559             Вызывает OnFindFriendSessionCompleteDelegateHandles.Add(LocalUserNum, SessionInt->AddOnFindFriendSessionCompleteDelegate_Handle(LocalUserNum, OnFindFriendSessionForListFriendSessionsCompleteDelegate))
560             Записывает в bWasHandled значение true
562           Иначе
562             Если (FParse::Command(&Cmd, TEXT("CREATE")))
565               Объявляет — bool bTestLAN = FParse::Command(&Cmd, TEXT("LAN")) ? true : false;
566               Объявляет — bool bTestPresence = FParse::Command(&Cmd, TEXT("PRESENCE")) ? true : false;
568               Записывает в HostSettings значение MakeShareable(new TestOnlineGameSettings(bTestLAN))
569               Записывает в HostSettings->bUsesPresence значение bTestPresence
570               Вызывает HostSettings->AddWorldSettings(InWorld)
572               Записывает в OnCreateSessionCompleteDelegateHandle значение SessionInt->AddOnCreateSessionCompleteDelegate_Handle(OnCreateSessionCompleteDelegate)
573               Вызывает SessionInt->CreateSession(0, SessionName, *HostSettings)
574               Записывает в bWasHandled значение true
576             Иначе
576               Если (FParse::Command(&Cmd, TEXT("START")))
578                 Записывает в OnStartSessionCompleteDelegateHandle значение SessionInt->AddOnStartSessionCompleteDelegate_Handle(OnStartSessionCompleteDelegate)
579                 Вызывает SessionInt->StartSession(SessionName)
580                 Записывает в bWasHandled значение true
582               Иначе
582                 Если (FParse::Command(&Cmd, TEXT("UPDATE")))
584                   Объявляет — bool bUpdateOnline = FParse::Command(&Cmd, TEXT("ONLINE")) ? true : false;
585                   Записывает в OnUpdateSessionCompleteDelegateHandle значение SessionInt->AddOnUpdateSessionCompleteDelegate_Handle(OnUpdateSessionCompleteDelegate)
586                   Вызывает HostSettings->Set(FName(TEXT("UPDATESETTING1")), FString(TEXT("Test1")), EOnlineDataAdvertisementType::ViaOnlineService)
587                   Вызывает HostSettings->Set(FName(TEXT("UPDATESETTING2")), 99, EOnlineDataAdvertisementType::ViaOnlineService)
588                   Вызывает SessionInt->UpdateSession(SessionName, *HostSettings, bUpdateOnline)
589                   Записывает в bWasHandled значение true
591                 Иначе
591                   Если (FParse::Command(&Cmd, TEXT("END")))
593                     Записывает в OnEndSessionCompleteDelegateHandle значение EndExistingSession(SessionName, OnEndSessionCompleteDelegate)
594                     Записывает в bWasHandled значение true
596                   Иначе
596                     Если (FParse::Command(&Cmd, TEXT("DESTROY")))
598                       Записывает в OnDestroySessionCompleteDelegateHandle значение DestroyExistingSession(SessionName, OnDestroySessionCompleteDelegate)
599                       Записывает в bWasHandled значение true
601                     Иначе
601                       Если (FParse::Command(&Cmd, TEXT("REGISTER")))
603                         Объявляет — bool bWasInvited = FParse::Command(&Cmd, TEXT("INVITED")) ? true : false;
604                         Записывает в OnRegisterPlayersCompleteDelegateHandle значение SessionInt->AddOnRegisterPlayersCompleteDelegate_Handle(OnRegisterPlayersCompleteDelegate)
605                         Вызывает SessionInt->RegisterPlayer(SessionName, *UserId, bWasInvited)
606                         Записывает в bWasHandled значение true
608                       Иначе
608                         Если (FParse::Command(&Cmd, TEXT("UNREGISTER")))
610                           Записывает в OnUnregisterPlayersCompleteDelegateHandle значение SessionInt->AddOnUnregisterPlayersCompleteDelegate_Handle(OnUnregisterPlayersCompleteDelegate)
611                           Вызывает SessionInt->UnregisterPlayer(SessionName, *UserId)
612                           Записывает в bWasHandled значение true
614                         Иначе
614                           Если (FParse::Command(&Cmd, TEXT("INVITE")))
616                             Если (FParse::Command(&Cmd, TEXT("UI")))
618                               Вызывает Online::GetSubsystem(InWorld, FName(*Subsystem))->GetExternalUIInterface()->ShowInviteUI(LocalUserNum)
620                             Иначе
622                               Объявляет — FString FriendStr = FParse::Token(Cmd, true);
623                               Если (!FriendStr.IsEmpty())
625                                 Объявляет — bool bFound = false;
626                                 Перебор — for (auto Friend : FriendsCache)
628                                   Если (Friend->GetDisplayName() == FriendStr)
630                                     Вызывает SessionInt->SendSessionInviteToFriend(LocalUserNum, SessionName, *Friend->GetUserId())
631                                     Записывает в bFound значение true
632                                     Выходит из ближайшего цикла или switch — break;
635                                 Если (!bFound)
638                                   Объявляет — FUniqueNetIdPtr FriendUserId = Identity->CreateUniquePlayerId(FriendStr);
639                                   Если (FriendUserId.IsValid())
641                                     Вызывает SessionInt->SendSessionInviteToFriend(LocalUserNum, SessionName, *FriendUserId)
647                             Записывает в bWasHandled значение true
649                           Иначе
649                             Если (FParse::Command(&Cmd, TEXT("DUMPSESSIONS")))
651                               Вызывает SessionInt->DumpSessionState()
652                               Записывает в bWasHandled значение true
654                             Иначе
654                               Если (FParse::Command(&Cmd, TEXT("QUIT")))
656                                 Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("Destroying TestSession."))
657                                 Вызывает SessionInt->CancelFindSessions()
658                                 Записывает в bWasHandled значение true
660                                 Операция — delete this
664 Возвращает bWasHandled
```

<a id="sym-559844"></a>

## FTestSessionInterface::EndExistingSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 122 · prototype

```
FDelegateHandle FTestSessionInterface::EndExistingSession(FName SessionName,FOnEndSessionCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0560.md#sym-559824)

Комментарий исходника

```
Ends an existing session of a given name

@param SessionName name of session to end
@param Delegate delegate to call at session end

@return delegate handle created when assigning the passed in delegate parameter
```

<a id="sym-559845"></a>

## FTestSessionInterface::DestroyExistingSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 132 · prototype

```
FDelegateHandle FTestSessionInterface::DestroyExistingSession(FName SessionName,FOnDestroySessionCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0560.md#sym-559826)

Комментарий исходника

```
Destroys an existing session of a given name

@param SessionName name of session to destroy
@param Delegate delegate to call at session destruction

@return delegate handle created when assigning the passed in delegate parameter
```

<a id="sym-559846"></a>

## FTestSessionInterface::JoinSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 141 · prototype

```
void FTestSessionInterface::JoinSession(int32 ControllerId,FName SessionName,const FOnlineSessionSearchResult & SearchResult)
```

[Разбор связанной реализации](symbols-0560.md#sym-559829)

Комментарий исходника

```
Join a session of a given name after potentially tearing down an existing one

@param LocalUserNum local user id
@param SessionName name of session to join
@param SearchResult the session to join
```

<a id="sym-559847"></a>

## FTestSessionInterface::OnEndForJoinSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 149 · prototype

```
void FTestSessionInterface::OnEndForJoinSessionComplete(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559823)

Комментарий исходника

```
Transition from ending a session to destroying a session

@param SessionName session that just ended
@param bWasSuccessful was the end session attempt successful
```

<a id="sym-559848"></a>

## FTestSessionInterface::OnDestroyForJoinSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 157 · prototype

```
void FTestSessionInterface::OnDestroyForJoinSessionComplete(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559825)

Комментарий исходника

```
Transition from destroying a session to joining a new one of the same name

@param SessionName name of session recently destroyed
@param bWasSuccessful was the destroy attempt successful
```

<a id="sym-559849"></a>

## FTestSessionInterface::OnReadFriendsListComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 167 · prototype

```
void FTestSessionInterface::OnReadFriendsListComplete(int32 LocalUserNum,bool bWasSuccessful,const FString & ListName,const FString & ErrorStr)
```

[Разбор связанной реализации](symbols-0560.md#sym-559821)

Комментарий исходника

```
Delegate used when the friends read request has completed

@param LocalUserNum the controller number of the associated user that made the request
@param bWasSuccessful true if the async action completed without error, false if there was an error
@param ListName name of the friends list that was operated on
@param ErrorStr string representing the error condition
```

<a id="sym-559850"></a>

## FTestSessionInterface::OnSessionUserInviteAccepted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 177 · prototype

```
void FTestSessionInterface::OnSessionUserInviteAccepted(const bool bWasSuccessful,const int32 LocalUserNum,FUniqueNetIdPtr UserId,const FOnlineSessionSearchResult & SearchResult)
```

[Разбор связанной реализации](symbols-0560.md#sym-559822)

Комментарий исходника

```
Delegate fired when an invite request has been accepted (via external client)

@param bWasSuccessful true if the async action completed without error, false if there was an error
@param ControllerId the controller number of the accepting user
@param UserId the user being invited
@param InviteResult the search/settings for the session we're joining via invite
```

<a id="sym-559851"></a>

## FTestSessionInterface::OnCreateSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 185 · prototype

```
void FTestSessionInterface::OnCreateSessionComplete(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559830)

Комментарий исходника

```
Delegate fired when a session create request has completed

@param SessionName the name of the session this callback is for
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-559852"></a>

## FTestSessionInterface::OnStartSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 193 · prototype

```
void FTestSessionInterface::OnStartSessionComplete(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559831)

Комментарий исходника

```
Delegate fired when the online session has transitioned to the started state

@param SessionName the name of the session the that has transitioned to started
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-559853"></a>

## FTestSessionInterface::OnEndSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 201 · prototype

```
void FTestSessionInterface::OnEndSessionComplete(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559832)

Комментарий исходника

```
Delegate fired when the online session has transitioned to the ending state

@param SessionName the name of the session the that was ended
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-559854"></a>

## FTestSessionInterface::OnDestroySessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 209 · prototype

```
void FTestSessionInterface::OnDestroySessionComplete(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559833)

Комментарий исходника

```
Delegate fired when a destroying an online session has completed

@param SessionName the name of the session this callback is for
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-559855"></a>

## FTestSessionInterface::OnUpdateSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 217 · prototype

```
void FTestSessionInterface::OnUpdateSessionComplete(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559834)

Комментарий исходника

```
Delegate fired when an update to an online session has completed

@param SessionName the name of the session this callback is for
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-559856"></a>

## FTestSessionInterface::OnRegisterPlayerComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 226 · prototype

```
void FTestSessionInterface::OnRegisterPlayerComplete(FName SessionName,const TArray<FUniqueNetIdRef> & Players,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559827)

Комментарий исходника

```
Delegate fired when player(s) have been registered with the session

@param SessionName the name of the session this callback is for
@param Players array of players registered with the call
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-559857"></a>

## FTestSessionInterface::OnUnregisterPlayerComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 235 · prototype

```
void FTestSessionInterface::OnUnregisterPlayerComplete(FName SessionName,const TArray<FUniqueNetIdRef> & Players,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559828)

Комментарий исходника

```
Delegate fired when player(s) have been unregistered with the session

@param SessionName the name of the session this callback is for
@param Players array of players unregistered with the call
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-559858"></a>

## FTestSessionInterface::OnJoinSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 243 · prototype

```
void FTestSessionInterface::OnJoinSessionComplete(FName SessionName,EOnJoinSessionCompleteResult::Type Result)
```

[Разбор связанной реализации](symbols-0560.md#sym-559835)

Комментарий исходника

```
Delegate fired when the joining process for an online session has completed

@param SessionName the name of the session this callback is for
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-559859"></a>

## FTestSessionInterface::OnFindFriendSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 252 · prototype

```
void FTestSessionInterface::OnFindFriendSessionComplete(int32 LocalUserNum,bool bWasSuccessful,const TArray<FOnlineSessionSearchResult> & SearchResult)
```

[Разбор связанной реализации](symbols-0560.md#sym-559836)

Комментарий исходника

```
Delegate fired when after finding a friend's session to join

@param LocalUserNum local user attempting to join friend
@param bWasSuccessful true if the async action completed without error, false if there was an 
@param SearchResult search result containing friend's session information
```

<a id="sym-559860"></a>

## FTestSessionInterface::OnFindFriendSessionForListFriendSessionsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 261 · prototype

```
void FTestSessionInterface::OnFindFriendSessionForListFriendSessionsComplete(int32 LocalUserNum,bool bWasSuccessful,const TArray<FOnlineSessionSearchResult> & SearchResult)
```

[Разбор связанной реализации](symbols-0560.md#sym-559837)

Комментарий исходника

```
Delegate fired when after requesting all friend sessions

@param LocalUserNum local user attempting to join friend
@param bWasSuccessful true if the async action completed without error, false if there was an
@param SearchResult search result containing all friends' session information
```

<a id="sym-559861"></a>

## FTestSessionInterface::OnFindSessionsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 268 · prototype

```
void FTestSessionInterface::OnFindSessionsComplete(bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559838)

Комментарий исходника

```
Delegate fired when the search for an online session has completed

@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-559862"></a>

## FTestSessionInterface::OnFindSessionByIdComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 277 · prototype

```
void FTestSessionInterface::OnFindSessionByIdComplete(int32 LocalUserNum,bool bWasSuccessful,const FOnlineSessionSearchResult & SearchResult)
```

[Разбор связанной реализации](symbols-0560.md#sym-559839)

Комментарий исходника

```
Delegate fired when the search for an online session has completed

@param LocalUserNum the controller number of the accepting user
@param bWasSuccessful the session was found and is joinable, false otherwise
@param SearchResult the search/settings for the session result we've been given
```

<a id="sym-559863"></a>

## FTestSessionInterface::OnCancelFindSessionsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 284 · prototype

```
void FTestSessionInterface::OnCancelFindSessionsComplete(bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559840)

Комментарий исходника

```
Delegate fired when the cancellation of a search for an online session has completed

@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-559864"></a>

## FTestSessionInterface::OnMatchmakingComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 292 · prototype

```
void FTestSessionInterface::OnMatchmakingComplete(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559841)

Комментарий исходника

```
Delegate fired when matchmaking has been completed

@param SessionName the name of the session this callback is for
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-559865"></a>

## FTestSessionInterface::WorldDestroyed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 295 · prototype

```
void FTestSessionInterface::WorldDestroyed(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0560.md#sym-559820)

Комментарий исходника

```
Allows the world pointer to be cleaned up if it is going to be destroyed
```

<a id="sym-559866"></a>

## FTestSessionInterface::FTestSessionInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 305 · function

```
FTestSessionInterface::FTestSessionInterface()
```

AST · строки 305–316

```
305 Инициализирует — : Subsystem(), bOverallSuccess(false), bIsHost(false), Identity(NULL), SessionInt(NULL), Friends(NULL), TestPhase(0), LastTestPhase(-1), bWasLastCommandSuccessful(true)
315 Пустое тело функции.
```

<a id="sym-559867"></a>

## FTestSessionInterface::FTestSessionInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 324 · function

```
FTestSessionInterface::FTestSessionInterface(const FString & InSubsystem,bool bInIsHost)
```

AST · строки 324–335

```
324 Инициализирует — : Subsystem(InSubsystem), bOverallSuccess(true), bIsHost(bInIsHost), Identity(NULL), SessionInt(NULL), Friends(NULL), TestPhase(0), LastTestPhase(-1), bWasLastCommandSuccessful(true)
334 Пустое тело функции.
```

<a id="sym-559868"></a>

## FTestSessionInterface::~FTestSessionInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 337 · function

```
FTestSessionInterface::~FTestSessionInterface()
```

AST · строки 337–342

```
339 Вызывает ClearDelegates()
340 Записывает в SessionInt значение NULL
341 Записывает в Friends значение NULL
```

<a id="sym-559869"></a>

## FTestSessionInterface::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 345 · prototype

```
bool FTestSessionInterface::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0560.md#sym-559842)

Комментарий исходника

```
FTSTickerObjectBase
```

<a id="sym-559870"></a>

## FTestSessionInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 354 · prototype

```
void FTestSessionInterface::Test(UWorld * InWorld,bool bTestLAN,bool bIsMatchmaking,const FOnlineSessionSettings & SettingsOverride)
```

[Разбор связанной реализации](symbols-0560.md#sym-559818)

Комментарий исходника

```
Kicks off all of the testing process
z
@param bTestLAN setup settings for LAN test
```

<a id="sym-559871"></a>

## FTestSessionInterface::ClearDelegates

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 359 · prototype

```
void FTestSessionInterface::ClearDelegates()
```

[Разбор связанной реализации](symbols-0560.md#sym-559819)

Комментарий исходника

```
Clear out any existing delegates created
```

<a id="sym-559872"></a>

## FTestSessionInterface::Exec_Runtime

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSessionInterface.h, строка 363 · prototype

```
bool FTestSessionInterface::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0560.md#sym-559843)

Комментарий исходника

```
FSelfRegisteringExec
```

<a id="sym-559873"></a>

## FTestSharingInterface::FTestSharingInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.cpp, строка 10 · function

```
FTestSharingInterface::FTestSharingInterface(const FString & InSubsystem)
```

AST · строки 10–14

```
12 Вызывает UE_LOG_ONLINE_SHARING(Verbose, TEXT("FTestSharingInterface::FTestSharingInterface"))
13 Записывает в SubsystemName значение InSubsystem
```

<a id="sym-559874"></a>

## FTestSharingInterface::~FTestSharingInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.cpp, строка 17 · function

```
FTestSharingInterface::~FTestSharingInterface()
```

AST · строки 17–26

```
19 Вызывает UE_LOG_ONLINE_SHARING(Verbose, TEXT("FTestSharingInterface::~FTestSharingInterface"))
21 Если (TestStatusUpdate.Image)
23   Операция — delete TestStatusUpdate.Image
24   Записывает в TestStatusUpdate.Image значение NULL
```

<a id="sym-559875"></a>

## FTestSharingInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.cpp, строка 29 · function

```
void FTestSharingInterface::Test(UWorld * InWorld,bool bWithImage)
```

AST · строки 29–54

```
31 Вызывает UE_LOG_ONLINE_SHARING(Verbose, TEXT("FTestSharingInterface::Test"))
33 Объявляет — IOnlineSubsystem* OnlineSub = Online::GetSubsystem(InWorld, FName(*SubsystemName));
34 Вызывает check(OnlineSub)
36 Записывает в SharingInterface значение OnlineSub->GetSharingInterface()
37 Если (SharingInterface.IsValid())
39   Записывает в TestStatusUpdate.Message значение FString::Printf(TEXT("This is a test post for UE Sharing support! Date = %s"), *FDateTime::Now().ToString())
40   Записывает в TestStatusUpdate.PostPrivacy значение EOnlineStatusUpdatePrivacy::OnlyMe
41   Если (bWithImage)
43     Записывает в TestStatusUpdate.Image значение new FImage(256, 256, ERawImageFormat::BGRA8, EGammaSpace::Linear)
47   Вызывает RequestPermissionsToSharePosts()
49 Иначе
51   Вызывает UE_LOG_ONLINE_SHARING(Display, TEXT("FTestSharingInterface TESTS SKIPPED. Sharing Interface implementation not found"))
52   Операция — delete this
```

<a id="sym-559876"></a>

## FTestSharingInterface::RequestPermissionsToSharePosts

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.cpp, строка 57 · function

```
void FTestSharingInterface::RequestPermissionsToSharePosts()
```

AST · строки 57–72

```
59 Вызывает UE_LOG_ONLINE_SHARING(Verbose, TEXT("FTestSharingInterface::RequestPermissionsToSharePosts"))
61 Записывает в ResponsesReceived значение 0
62 Записывает в RequestPermissionsToPostToFeedDelegate значение FOnRequestNewPublishPermissionsCompleteDelegate::CreateRaw(this, &FTestSharingInterface::OnStatusPostingPermissionsUpdated)
65 Объявляет — EOnlineSharingCategory PublishPermissions = EOnlineSharingCategory::SubmitPosts;
67 Цикл — for (int32 PlayerIndex = 0; PlayerIndex < MAX_LOCAL_PLAYERS; PlayerIndex++)
69   Вызывает RequestPermissionsToPostToFeedDelegateHandles.Add(PlayerIndex, SharingInterface->AddOnRequestNewPublishPermissionsCompleteDelegate_Handle(PlayerIndex, RequestPermissionsToPostToFeedDelegate))
70   Вызывает SharingInterface->RequestNewPublishPermissions(PlayerIndex, PublishPermissions, TestStatusUpdate.PostPrivacy)
```

<a id="sym-559877"></a>

## FTestSharingInterface::OnStatusPostingPermissionsUpdated

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.cpp, строка 75 · function

```
void FTestSharingInterface::OnStatusPostingPermissionsUpdated(int32 LocalUserNum,bool bWasSuccessful)
```

AST · строки 75–87

```
77 Вызывает UE_LOG_ONLINE_SHARING(Display, TEXT("FTestSharingInterface::OnStatusPostingPermissionsUpdated() - %d"), bWasSuccessful)
79 Объявляет — FDelegateHandle DelegateHandle = RequestPermissionsToPostToFeedDelegateHandles.FindRef(LocalUserNum);
80 Вызывает SharingInterface->ClearOnRequestNewPublishPermissionsCompleteDelegate_Handle(LocalUserNum, DelegateHandle)
81 Вызывает RequestPermissionsToPostToFeedDelegateHandles.Remove(LocalUserNum)
83 Если ( ++ResponsesReceived == MAX_LOCAL_PLAYERS )
85   Вызывает SharePost()
```

<a id="sym-559878"></a>

## FTestSharingInterface::SharePost

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.cpp, строка 90 · function

```
void FTestSharingInterface::SharePost()
```

AST · строки 90–102

```
92 Вызывает UE_LOG_ONLINE_SHARING(Verbose, TEXT("FTestSharingInterface::SharePost"))
94 Записывает в ResponsesReceived значение 0
95 Записывает в OnPostSharedDelegate значение FOnSharePostCompleteDelegate::CreateRaw(this, &FTestSharingInterface::OnPostShared)
97 Цикл — for (int32 PlayerIndex = 0; PlayerIndex < MAX_LOCAL_PLAYERS; PlayerIndex++)
99   Вызывает OnPostSharedDelegateHandles.Add(PlayerIndex, SharingInterface->AddOnSharePostCompleteDelegate_Handle(PlayerIndex, OnPostSharedDelegate))
100   Вызывает SharingInterface->ShareStatusUpdate(PlayerIndex, TestStatusUpdate)
```

<a id="sym-559879"></a>

## FTestSharingInterface::OnPostShared

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.cpp, строка 105 · function

```
void FTestSharingInterface::OnPostShared(int32 LocalPlayer,bool bWasSuccessful)
```

AST · строки 105–116

```
107 Вызывает UE_LOG_ONLINE_SHARING(Verbose, TEXT("FTestSharingInterface::OnPostShared[PlayerIdx:%i - Successful:%i]"), LocalPlayer, bWasSuccessful)
109 Объявляет — FDelegateHandle DelegateHandle = OnPostSharedDelegateHandles.FindRef(LocalPlayer);
110 Вызывает SharingInterface->ClearOnSharePostCompleteDelegate_Handle(LocalPlayer, DelegateHandle)
111 Вызывает OnPostSharedDelegateHandles.Remove(LocalPlayer)
112 Если ( ++ResponsesReceived == MAX_LOCAL_PLAYERS )
114   Вызывает RequestPermissionsToReadNewsFeed()
```

<a id="sym-559880"></a>

## FTestSharingInterface::RequestPermissionsToReadNewsFeed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.cpp, строка 119 · function

```
void FTestSharingInterface::RequestPermissionsToReadNewsFeed()
```

AST · строки 119–134

```
121 Вызывает UE_LOG_ONLINE_SHARING(Verbose, TEXT("FTestSharingInterface::RequestPermissionsToReadNewsFeed"))
123 Записывает в ResponsesReceived значение 0
124 Записывает в RequestPermissionsToReadFeedDelegate значение FOnRequestNewReadPermissionsCompleteDelegate::CreateRaw(this, &FTestSharingInterface::OnReadFeedPermissionsUpdated)
127 Объявляет — EOnlineSharingCategory ReadPermissions = EOnlineSharingCategory::ReadPosts;
129 Цикл — for (int32 PlayerIndex = 0; PlayerIndex < MAX_LOCAL_PLAYERS; PlayerIndex++)
131   Вызывает RequestPermissionsToReadFeedDelegateHandles.Add(PlayerIndex, SharingInterface->AddOnRequestNewReadPermissionsCompleteDelegate_Handle(PlayerIndex, RequestPermissionsToReadFeedDelegate))
132   Вызывает SharingInterface->RequestNewReadPermissions(PlayerIndex, ReadPermissions)
```

<a id="sym-559881"></a>

## FTestSharingInterface::OnReadFeedPermissionsUpdated

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.cpp, строка 137 · function

```
void FTestSharingInterface::OnReadFeedPermissionsUpdated(int32 LocalUserNum,bool bWasSuccessful)
```

AST · строки 137–149

```
139 Вызывает UE_LOG_ONLINE_SHARING(Display, TEXT("FTestSharingInterface::OnReadFeedPermissionsUpdated() - %d"), bWasSuccessful)
141 Объявляет — FDelegateHandle DelegateHandle = RequestPermissionsToReadFeedDelegateHandles.FindRef(LocalUserNum);
142 Вызывает SharingInterface->ClearOnRequestNewReadPermissionsCompleteDelegate_Handle(LocalUserNum, DelegateHandle)
143 Вызывает RequestPermissionsToReadFeedDelegateHandles.Remove(LocalUserNum)
145 Если ( ++ResponsesReceived == MAX_LOCAL_PLAYERS )
147   Вызывает ReadNewsFeed()
```

<a id="sym-559882"></a>

## FTestSharingInterface::ReadNewsFeed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.cpp, строка 152 · function

```
void FTestSharingInterface::ReadNewsFeed()
```

AST · строки 152–164

```
154 Вызывает UE_LOG_ONLINE_SHARING(Verbose, TEXT("FTestSharingInterface::ReadNewsFeed"))
156 Записывает в ResponsesReceived значение 0
157 Записывает в OnNewsFeedReadDelegate значение FOnReadNewsFeedCompleteDelegate::CreateRaw(this, &FTestSharingInterface::OnNewsFeedRead)
159 Цикл — for (int32 PlayerIndex = 0; PlayerIndex < MAX_LOCAL_PLAYERS; PlayerIndex++)
161   Вызывает OnNewsFeedReadDelegateHandles.Add(PlayerIndex, SharingInterface->AddOnReadNewsFeedCompleteDelegate_Handle(PlayerIndex, OnNewsFeedReadDelegate))
162   Вызывает SharingInterface->ReadNewsFeed(PlayerIndex)
```

<a id="sym-559883"></a>

## FTestSharingInterface::OnNewsFeedRead

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.cpp, строка 167 · function

```
void FTestSharingInterface::OnNewsFeedRead(int32 LocalPlayer,bool bWasSuccessful)
```

AST · строки 167–197

```
169 Вызывает UE_LOG_ONLINE_SHARING(Display, TEXT("FTestSharingInterface::OnNewsFeedRead[PlayerIdx:%i - Successful:%i]"), LocalPlayer, bWasSuccessful)
171 Если (bWasSuccessful)
174   Объявляет — FOnlineStatusUpdate FirstReadStatusUpdate;
175   Вызывает SharingInterface->GetCachedNewsFeed(LocalPlayer, 0, FirstReadStatusUpdate)
176   Вызывает UE_LOG_ONLINE_SHARING(Display, TEXT("FTestSharingInterface first read update: %s"), *FirstReadStatusUpdate.Message)
179   Объявляет — TArray<FOnlineStatusUpdate> AllReadStatusUpdates;
180   Вызывает SharingInterface->GetCachedNewsFeeds(LocalPlayer, AllReadStatusUpdates)
181   Вызывает UE_LOG_ONLINE_SHARING(Display, TEXT("FTestSharingInterface number of read updates: %d"), AllReadStatusUpdates.Num())
183   Цикл — for (int Idx = 0; Idx < AllReadStatusUpdates.Num(); ++Idx)
185     Объявляет — const FOnlineStatusUpdate& StatusUpdate = AllReadStatusUpdates[Idx];
186     Вызывает UE_LOG_ONLINE_SHARING(Display, TEXT("FTestSharingInterface status update [%d]: %s"), Idx, *StatusUpdate.Message)
190 Объявляет — FDelegateHandle DelegateHandle = OnNewsFeedReadDelegateHandles.FindRef(LocalPlayer);
191 Вызывает SharingInterface->ClearOnReadNewsFeedCompleteDelegate_Handle(LocalPlayer, DelegateHandle)
192 Если ( ++ResponsesReceived == MAX_LOCAL_PLAYERS )
194   Вызывает UE_LOG_ONLINE_SHARING(Display, TEXT("FTestSharingInterface TESTS COMPLETED"))
195   Операция — delete this
```

<a id="sym-559884"></a>

## FTestSharingInterface::RequestPermissionsToSharePosts

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.h, строка 41 · prototype

```
void FTestSharingInterface::RequestPermissionsToSharePosts()
```

[Разбор связанной реализации](symbols-0560.md#sym-559876)

Комментарий исходника

```
Use the OSS to request permissions so we can post to the news feed.
```

<a id="sym-559885"></a>

## FTestSharingInterface::OnStatusPostingPermissionsUpdated

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.h, строка 49 · prototype

```
void FTestSharingInterface::OnStatusPostingPermissionsUpdated(int32 LocalUserNum,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559877)

Комментарий исходника

```
Delegate fired when we have a response after we have requested publish permissions to a users news feed.

@param LocalUserNum		- The local player number of the user posting to fb
@param bWasSuccessful	- Whether the permissions were updated successfully
```

<a id="sym-559886"></a>

## FTestSharingInterface::RequestPermissionsToReadNewsFeed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.h, строка 62 · prototype

```
void FTestSharingInterface::RequestPermissionsToReadNewsFeed()
```

[Разбор связанной реализации](symbols-0560.md#sym-559880)

Комментарий исходника

```
Use the OSS to request permissions so we can read the news feed.
```

<a id="sym-559887"></a>

## FTestSharingInterface::OnReadFeedPermissionsUpdated

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.h, строка 70 · prototype

```
void FTestSharingInterface::OnReadFeedPermissionsUpdated(int32 LocalUserNum,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559881)

Комментарий исходника

```
Delegate fired when we have a response after we have requested read permissions of a users news feed

@param LocalUserNum		- The local player number of the user posting to fb
@param bWasSuccessful	- Whether the permissions were updated successfully
```

<a id="sym-559888"></a>

## FTestSharingInterface::SharePost

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.h, строка 85 · prototype

```
void FTestSharingInterface::SharePost()
```

[Разбор связанной реализации](symbols-0560.md#sym-559878)

Комментарий исходника

```
Create a test message and post it through the OSS to a feed
```

<a id="sym-559889"></a>

## FTestSharingInterface::OnPostShared

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.h, строка 102 · prototype

```
void FTestSharingInterface::OnPostShared(int32 LocalUserNum,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559879)

Комментарий исходника

```
Fn bound to the FOnSharePostCompleteDelegate

@param LocalUserNum		- The controller number of the associated user
@param bWasSuccessful	- True if a post was successfully uploaded
```

<a id="sym-559890"></a>

## FTestSharingInterface::ReadNewsFeed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.h, строка 110 · prototype

```
void FTestSharingInterface::ReadNewsFeed()
```

[Разбор связанной реализации](symbols-0560.md#sym-559882)

Комментарий исходника

```
Read the news feeds through the OSS
```

<a id="sym-559891"></a>

## FTestSharingInterface::OnNewsFeedRead

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.h, строка 127 · prototype

```
void FTestSharingInterface::OnNewsFeedRead(int32 LocalPlayer,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0560.md#sym-559883)

Комментарий исходника

```
Fn bound to the FOnReadNewsFeedCompleteDelegate

@param LocalUserNum		- The controller number of the associated user
@param bWasSuccessful	- True if a post was successfully uploaded
```

<a id="sym-559892"></a>

## FTestSharingInterface::FTestSharingInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.h, строка 137 · prototype

```
FTestSharingInterface::FTestSharingInterface(const FString & InSubsystem)
```

[Разбор связанной реализации](symbols-0560.md#sym-559873)

Комментарий исходника

```
Constructor which sets the subsystem name to test

@param InSubsystem the subsystem to test
```

<a id="sym-559893"></a>

## FTestSharingInterface::~FTestSharingInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.h, строка 143 · prototype

```
FTestSharingInterface::~FTestSharingInterface()
```

[Разбор связанной реализации](symbols-0560.md#sym-559874)

Комментарий исходника

```
Destructor
```

<a id="sym-559894"></a>

## FTestSharingInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestSharingInterface.h, строка 151 · prototype

```
void FTestSharingInterface::Test(class UWorld * InWorld,bool bWithImage)
```

[Разбор связанной реализации](symbols-0560.md#sym-559875)

Комментарий исходника

```
Kicks off all of the testing process

@param bWithImage - Do we want to test sharing an image
```

<a id="sym-559895"></a>

## FTestStatsInterface::FTestStatsInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStatsInterface.cpp, строка 8 · function

```
FTestStatsInterface::FTestStatsInterface(const FString & InSubsystem)
```

AST · строки 8–15

```
8 Инициализирует — : Subsystem(InSubsystem), bOverallSuccess(true), Stats(NULL), CurrentTestPhase(EStatsTestPhase::ReadStatsForOneUser), LastTestPhase(EStatsTestPhase::Invalid)
14 Пустое тело функции.
```

<a id="sym-559896"></a>

## FTestStatsInterface::~FTestStatsInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStatsInterface.cpp, строка 17 · function

```
FTestStatsInterface::~FTestStatsInterface()
```

Выполняет присваивание Stats из NULL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в Stats значение NULL
```

<a id="sym-559897"></a>

## FTestStatsInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStatsInterface.cpp, строка 22 · function

```
void FTestStatsInterface::Test(UWorld * InWorld,const TCHAR * Cmd)
```

AST · строки 22–70

```
24 Записывает в OnlineSub значение Online::GetSubsystem(InWorld, FName(*Subsystem))
25 Если (!OnlineSub)
27   Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("[FTestStatsInterface::Test] Failed to get online subsystem %s"), *Subsystem)
29   Записывает в bOverallSuccess значение false
30   Завершает вызов без значения
33 Если (OnlineSub->GetIdentityInterface().IsValid())
35   Записывает в UserId значение OnlineSub->GetIdentityInterface()->GetUniquePlayerId(0)
37   Если (!UserId.IsValid())
39     Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("[FTestStatsInterface::Test] Couldn't find any valid user in identity interface"))
41     Записывает в bOverallSuccess значение false
42     Завершает вызов без значения
47 Записывает в Stats значение OnlineSub->GetStatsInterface()
48 Если (!Stats.IsValid())
50   Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("[FTestStatsInterface::Test] Failed to get online Stats interface for online subsystem %s"), *Subsystem)
52   Записывает в bOverallSuccess значение false
53   Завершает вызов без значения
56 Объявляет — FString StatToRead = FParse::Token(Cmd, false);
57 Цикл с условием — while (!StatToRead.IsEmpty())
59   Вызывает StatsToRead.Add(StatToRead)
60   Записывает в StatToRead значение FParse::Token(Cmd, false)
63 Если (StatsToRead.Num() == 0)
65   Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("[FTestStatsInterface::Test] No stat names were specified. Please add the stat names you want to use for the test."))
67   Записывает в bOverallSuccess значение false
68   Завершает вызов без значения
```

<a id="sym-559898"></a>

## FTestStatsInterface::WriteStats

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStatsInterface.cpp, строка 72 · function

```
void FTestStatsInterface::WriteStats(bool bIncrementStats)
```

AST · строки 72–119

```
74 Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("[FTestStatsInterface::WriteStats]"))
76 Объявляет — TArray<FOnlineStatsUserUpdatedStats> Writes;
77 Объявляет — FOnlineStatsUserUpdatedStats& UpdatedValues = Writes.Emplace_GetRef(UserId.ToSharedRef());
79 Объявляет — TSharedPtr<const FOnlineStatsUserStats> ReadUserStats = Stats->GetStats(UserId.ToSharedRef());
80 Если (ReadUserStats.IsValid())
82   Перебор — for (const FString& StatName : StatsToRead)
84     Если (const FOnlineStatValue* StatRead = ReadUserStats->Stats.Find(StatName))
86       Если (StatRead->IsNumeric())
88         Объявляет — FOnlineStatValue NewData(*StatRead);
90         Операция — bIncrementStats ? NewData.Increment() : NewData.Decrement()
92         Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("Stat %s is being %s"), *StatName, bIncrementStats ? TEXT("incremented") : TEXT("decremented"))
93         Вызывает UpdatedValues.Stats.Add(*StatName, FOnlineStatUpdate(NewData, FOnlineStatUpdate::EOnlineStatModificationType::Set))
95       Иначе
97         Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("Stat %s doesn't have a numeric value, skipped"), *StatName)
102 Иначе
104   Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("Stats not found for user %s"), *UserId->ToString())
108 Вызывает Stats->UpdateStats(UserId.ToSharedRef(), Writes, FOnlineStatsUpdateStatsComplete::CreateLambda([this](const FOnlineError& Error) { UE_LOG_ONLINE_STATS(Log, TEXT("[FTestStatsInterface::WriteStats] Write test finished")); CurrentTestPhase++; if(!Error.bSucceeded) { UE_LOG_ONLINE_STATS(Error, TEXT("[FTestStatsInterface::WriteStats] WriteStats test failed with error: %s"), *Error.GetErrorMessage().ToString()); bOverallSuccess = false; } }))
```

<a id="sym-559899"></a>

## FTestStatsInterface::WriteStats::__anon6900cb2f0102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStatsInterface.cpp, строка 108 · function

```
FTestStatsInterface::WriteStats::__anon6900cb2f0102(const FOnlineError& Error)
```

Лямбда AST · строки 108–118

```
108 Захват лямбды — [this]
109 Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("[FTestStatsInterface::WriteStats] Write test finished"))
111 Операция — CurrentTestPhase++
113 Если (!Error.bSucceeded)
115   Вызывает UE_LOG_ONLINE_STATS(Error, TEXT("[FTestStatsInterface::WriteStats] WriteStats test failed with error: %s"), *Error.GetErrorMessage().ToString())
116   Записывает в bOverallSuccess значение false
```

<a id="sym-559900"></a>

## FTestStatsInterface::ReadStats

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStatsInterface.cpp, строка 121 · function

```
void FTestStatsInterface::ReadStats(bool bIncludeStatsToRead)
```

AST · строки 121–131

```
123 Если (bIncludeStatsToRead)
125   Вызывает Stats->QueryStats(UserId.ToSharedRef(), { UserId.ToSharedRef() }, StatsToRead, FOnlineStatsQueryUsersStatsComplete::CreateRaw(this, &FTestStatsInterface::OnQueryUsersStatsComplete))
127 Иначе
129   Вызывает Stats->QueryStats(UserId.ToSharedRef(), UserId.ToSharedRef(), FOnlineStatsQueryUserStatsComplete::CreateRaw(this, &FTestStatsInterface::OnQueryUserStatsComplete))
```

<a id="sym-559901"></a>

## FTestStatsInterface::OnQueryUserStatsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStatsInterface.cpp, строка 133 · function

```
void FTestStatsInterface::OnQueryUserStatsComplete(const FOnlineError & ResultState,const TSharedPtr<const FOnlineStatsUserStats> & QueriedStats)
```

AST · строки 133–164

```
135 Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("[FTestStatsInterface::OnQueryUserStatsComplete] Read test finish with %d queried stats"), QueriedStats->Stats.Num())
137 Если (!ResultState.bSucceeded)
139   Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("[FTestStatsInterface::OnQueryUserStatsComplete] ReadStats first attempt failed with error: %s"), *ResultState.GetErrorMessage().ToString())
141   Если (ResultState.GetErrorResult() != EOnlineErrorResult::NotImplemented)
143     Записывает в bOverallSuccess значение false
146 Иначе
148   Перебор — for (const TPair<FString, FOnlineStatValue>& StatReads : QueriedStats->Stats)
150     Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("[FTestStatsInterface::OnQueryUserStatsComplete] Queried stat with name %s has value %s"), *StatReads.Key, *StatReads.Value.ToString())
153   Объявляет — const TSharedPtr<const FOnlineStatsUserStats> ReadUserStats = Stats->GetStats(UserId.ToSharedRef());
154   Если (ReadUserStats.IsValid())
156     Перебор — for (const TPair<FString, FOnlineStatValue>& StatReads : ReadUserStats->Stats)
158       Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("[FTestStatsInterface::OnQueryUserStatsComplete] Cached stat with name %s has value %s"), *StatReads.Key, *StatReads.Value.ToString())
163 Операция — CurrentTestPhase++
```

<a id="sym-559902"></a>

## FTestStatsInterface::OnQueryUsersStatsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStatsInterface.cpp, строка 166 · function

```
void FTestStatsInterface::OnQueryUsersStatsComplete(const FOnlineError & ResultState,const TArray<TSharedRef<const FOnlineStatsUserStats>> & UsersStatsResult)
```

AST · строки 166–201

```
168 Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("[FTestStatsInterface::OnQueryUsersStatsComplete] Read test finish for %d users with queried stats"), UsersStatsResult.Num())
170 Если (!ResultState.bSucceeded)
172   Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("[FTestStatsInterface::OnQueryUsersStatsComplete] ReadStats first attempt failed with error: %s"), *ResultState.GetErrorMessage().ToString())
174   Если (ResultState.GetErrorResult() != EOnlineErrorResult::NotImplemented)
176     Записывает в bOverallSuccess значение false
179 Иначе
181   Перебор — for (const TSharedRef<const FOnlineStatsUserStats>& QueriedStats : UsersStatsResult)
183     Перебор — for (const TPair<FString, FOnlineStatValue>& StatReads : QueriedStats->Stats)
185       Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("[FTestStatsInterface::OnQueryUsersStatsComplete] Queried stat with name %s has value %s"), *StatReads.Key, *StatReads.Value.ToString())
189     Объявляет — const TSharedPtr<const FOnlineStatsUserStats> ReadUserStats = Stats->GetStats(UserId.ToSharedRef());
190     Если (ReadUserStats.IsValid())
192       Перебор — for (const TPair<FString, FOnlineStatValue>& StatReads : ReadUserStats->Stats)
194         Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("[FTestStatsInterface::OnQueryUsersStatsComplete] Cached stat with name %s has value %s"), *StatReads.Key, *StatReads.Value.ToString())
200 Операция — CurrentTestPhase++
```

<a id="sym-559903"></a>

## FTestStatsInterface::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStatsInterface.cpp, строка 203 · function

```
bool FTestStatsInterface::Tick(float DeltaTime)
```

AST · строки 203–258

```
205 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FTestStatsInterface_Tick)
207 Если (CurrentTestPhase != LastTestPhase)
209   Если (!bOverallSuccess)
211     Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("[FTestStatsInterface::Tick] Testing failed in phase %d"), EnumToUnderlyingType(LastTestPhase))
212     Записывает в CurrentTestPhase значение EStatsTestPhase::End
215   Записывает в LastTestPhase значение CurrentTestPhase
217   Выбор ветви — switch (CurrentTestPhase)
219     Ветка EStatsTestPhase::ReadStatsForOneUser
220       Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("[FTestStatsInterface::Tick] Beginning ReadStats (reading self, pre-increment, no stat names)"))
221       Вызывает ReadStats(false)
222       Выходит из ближайшего цикла или switch — break;
223     Ветка EStatsTestPhase::ReadStatsForManyUsers
224       Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("[FTestStatsInterface::Tick] Beginning ReadStats (reading self, pre-increment, including stat names)"))
225       Вызывает ReadStats(true)
226       Выходит из ближайшего цикла или switch — break;
227     Ветка EStatsTestPhase::WriteIncrementedStats
228       Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("[FTestStatsInterface::Tick] Beginning Write (incrementing stats)"))
229       Вызывает WriteStats(true)
230       Выходит из ближайшего цикла или switch — break;
231     Ветка EStatsTestPhase::ReadStatsForOneUserAfterIncrement
232       Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("[FTestStatsInterface::Tick] Beginning ReadStats (reading self, post-increment, no stat names)"))
233       Вызывает ReadStats(false)
234       Выходит из ближайшего цикла или switch — break;
235     Ветка EStatsTestPhase::ReadStatsForManyUsersaAfterIncrement
236       Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("[FTestStatsInterface::Tick] Beginning ReadStats (reading self, post-increment, including stat names)"))
237       Вызывает ReadStats(true)
238       Выходит из ближайшего цикла или switch — break;
239     Ветка EStatsTestPhase::WriteDecrementedStats
240       Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("[FTestStatsInterface::Tick] Beginning Write (decrementing stats)"))
241       Вызывает WriteStats(false)
242       Выходит из ближайшего цикла или switch — break;
243     Ветка EStatsTestPhase::ReadStatsForOneUserAfterDecrement
244       Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("[FTestStatsInterface::Tick] Beginning ReadStats (reading self, post-decrement, no stat names)"))
245       Вызывает ReadStats(false)
246       Выходит из ближайшего цикла или switch — break;
247     Ветка EStatsTestPhase::ReadStatsForManyUsersaAfterDecrement
248       Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("[FTestStatsInterface::Tick] Beginning ReadStats (reading self, post-decrement, including stat names)"))
249       Вызывает ReadStats(true)
250       Выходит из ближайшего цикла или switch — break;
251     Ветка EStatsTestPhase::End
252       Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("[FTestStatsInterface::Tick] TESTING COMPLETE Success: %s!"), *LexToString(bOverallSuccess))
253       Операция — delete this
254       Возвращает false
257 Возвращает true
```

<a id="sym-559904"></a>

## operator ++

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStatsInterface.h, строка 48 · function

```
EStatsTestPhase & operator ++(EStatsTestPhase & TestPhase)
```

Границы Ctags · строки 48–53

```
49 Объявляет — const int TestPhaseInt = int(TestPhase) + 1;
50 Объявляет — const int EndPhaseInt = int(EStatsTestPhase::End);
51 Записывает в TestPhase значение EStatsTestPhase((TestPhaseInt > EndPhaseInt) ? EndPhaseInt : TestPhaseInt)
52 Возвращает TestPhase
```

<a id="sym-559905"></a>

## operator ++

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStatsInterface.h, строка 55 · function

```
EStatsTestPhase operator ++(EStatsTestPhase & TestPhase,int)
```

AST · строки 55–59

```
56 Объявляет — const EStatsTestPhase Result = TestPhase;
57 Операция — ++TestPhase
58 Возвращает Result
```

<a id="sym-559906"></a>

## FTestStatsInterface::FTestStatsInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStatsInterface.h, строка 67 · function

```
FTestStatsInterface::FTestStatsInterface()
```

AST · строки 67–70

```
68 Инициализирует — : Subsystem()
69 Пустое тело функции.
```

<a id="sym-559907"></a>

## FTestStatsInterface::WriteStats

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStatsInterface.h, строка 77 · prototype

```
void FTestStatsInterface::WriteStats(bool bIncrementStats)
```

[Разбор связанной реализации](symbols-0560.md#sym-559898)

Комментарий исходника

```
Write out some test data to a Stats

@param bIncrementStats If this is true, stats written will be incremented, if it's not, they will be decremented
```

<a id="sym-559908"></a>

## FTestStatsInterface::OnQueryUserStatsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStatsInterface.h, строка 82 · prototype

```
void FTestStatsInterface::OnQueryUserStatsComplete(const FOnlineError & Error,const TSharedPtr<const FOnlineStatsUserStats> & QueriedStats)
```

[Разбор связанной реализации](symbols-0560.md#sym-559901)

Комментарий исходника

```
Delegates called when a Stats has been successfully read, both for a single and multiple users
```

<a id="sym-559909"></a>

## FTestStatsInterface::OnQueryUsersStatsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStatsInterface.h, строка 83 · prototype

```
void FTestStatsInterface::OnQueryUsersStatsComplete(const FOnlineError & ResultState,const TArray<TSharedRef<const FOnlineStatsUserStats>> & UsersStatsResult)
```

[Разбор связанной реализации](symbols-0560.md#sym-559902)

<a id="sym-559910"></a>

## FTestStatsInterface::ReadStats

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStatsInterface.h, строка 90 · prototype

```
void FTestStatsInterface::ReadStats(bool bIncludeStatsToRead)
```

[Разбор связанной реализации](symbols-0560.md#sym-559900)

Комментарий исходника

```
Read values for stats

@param bIncludeStatsToRead Specify if the call should include stats defined in command line
```

<a id="sym-559911"></a>

## FTestStatsInterface::PrintStats

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStatsInterface.h, строка 93 · prototype

```
void FTestStatsInterface::PrintStats()
```

Комментарий исходника

```
Utilities
```

<a id="sym-559912"></a>

## FTestStatsInterface::FTestStatsInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStatsInterface.h, строка 101 · prototype

```
FTestStatsInterface::FTestStatsInterface(const FString & InSubsystem)
```

[Разбор связанной реализации](symbols-0560.md#sym-559895)

Комментарий исходника

```
Sets the subsystem name to test

@param InSubsystem the subsystem to test
```

<a id="sym-559913"></a>

## FTestStatsInterface::~FTestStatsInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStatsInterface.h, строка 103 · prototype

```
FTestStatsInterface::~FTestStatsInterface()
```

[Разбор связанной реализации](symbols-0560.md#sym-559896)

<a id="sym-559914"></a>

## FTestStatsInterface::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStatsInterface.h, строка 107 · prototype

```
bool FTestStatsInterface::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0560.md#sym-559903)

<a id="sym-559915"></a>

## FTestStatsInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStatsInterface.h, строка 114 · prototype

```
void FTestStatsInterface::Test(UWorld * InWorld,const TCHAR * Cmd)
```

[Разбор связанной реализации](symbols-0560.md#sym-559897)

Комментарий исходника

```
Kicks off all of the testing process
```

<a id="sym-559916"></a>

## FTestStoreInterface::FTestStoreInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStoreInterface.cpp, строка 9 · function

```
FTestStoreInterface::FTestStoreInterface(const FString & InSubsystem)
```

AST · строки 9–14

```
10 Инициализирует — : OnlineSub(nullptr)
12 Вызывает UE_LOG_ONLINE_STOREV2(Display, TEXT("FTestStoreInterface::FTestStoreInterface"))
13 Записывает в SubsystemName значение InSubsystem
```

<a id="sym-559917"></a>

## FTestStoreInterface::~FTestStoreInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStoreInterface.cpp, строка 16 · function

```
FTestStoreInterface::~FTestStoreInterface()
```

AST · строки 16–19

```
18 Вызывает UE_LOG_ONLINE_STOREV2(Display, TEXT("FTestStoreInterface::~FTestStoreInterface"))
```

<a id="sym-559918"></a>

## FTestStoreInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStoreInterface.cpp, строка 21 · function

```
void FTestStoreInterface::Test(UWorld * InWorld,const TArray<FString> & InOffersIds)
```

AST · строки 21–64

```
23 Вызывает UE_LOG_ONLINE_STOREV2(Display, TEXT("FTestStoreInterface::Test"))
25 Записывает в OnlineSub значение Online::GetSubsystem(InWorld, SubsystemName.Len() ? FName(*SubsystemName, FNAME_Find) : NAME_None)
26 Если (OnlineSub != nullptr)
28   Если (OnlineSub->GetIdentityInterface().IsValid())
30     Записывает в LocalUserId значение OnlineSub->GetIdentityInterface()->GetUniquePlayerId(0)
32   Если (LocalUserId.IsValid())
34     Если (OnlineSub->GetStoreV2Interface().IsValid())
37       Перебор — for (const FString& OfferId : InOffersIds)
39         Вызывает RequestOfferIds.Add(FUniqueOfferId(OfferId))
42       Вызывает StartNextTest()
43       Завершает вызов без значения
45     Иначе
47       Вызывает UE_LOG_ONLINE_STOREV2(Warning, TEXT("Failed to get Store interface for %s"), *SubsystemName)
51   Иначе
53     Вызывает UE_LOG_ONLINE_STOREV2(Warning, TEXT("No logged in user."))
57 Иначе
59   Вызывает UE_LOG_ONLINE_STOREV2(Warning, TEXT("Failed to get OSS interface for %s."), *SubsystemName)
63 Вызывает FinishTest()
```

<a id="sym-559919"></a>

## FTestStoreInterface::StartNextTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStoreInterface.cpp, строка 66 · function

```
void FTestStoreInterface::StartNextTest()
```

AST · строки 66–78

```
68 Если (RequestOfferIds.Num() > 0)
70   Вызывает OnlineSub->GetStoreV2Interface()->QueryOffersById(*LocalUserId, RequestOfferIds, FOnQueryOnlineStoreOffersComplete::CreateRaw(this, &FTestStoreInterface::OnQueryOnlineStoreOffersComplete))
73 Иначе
75   Вызывает OnlineSub->GetStoreV2Interface()->QueryOffersByFilter(*LocalUserId, FOnlineStoreFilter(), FOnQueryOnlineStoreOffersComplete::CreateRaw(this, &FTestStoreInterface::OnQueryOnlineStoreOffersComplete))
```

<a id="sym-559920"></a>

## FTestStoreInterface::OnQueryOnlineStoreOffersComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStoreInterface.cpp, строка 80 · function

```
void FTestStoreInterface::OnQueryOnlineStoreOffersComplete(bool bWasSuccessful,const TArray<FUniqueOfferId> & OfferIds,const FString & ErrorString)
```

AST · строки 80–110

```
82 Вызывает UE_LOG_ONLINE_STOREV2(Log, TEXT("Query store offers completed with status bWasSuccessful=[%d] Error=[%s] OfferIds=[%d]"), bWasSuccessful, ErrorString.IsEmpty() ? TEXT("None") : *ErrorString, OfferIds.Num())
84 Если (bWasSuccessful)
86   Объявляет — TArray<FOnlineStoreOfferRef> StoreOffers;
87   Вызывает OnlineSub->GetStoreV2Interface()->GetOffers(StoreOffers)
89   Объявляет — TArray<FOnlineStoreOfferRef> FoundOffers;
90   Вызывает UE_LOGF(LogOnline, Log, "Found %d offers in cache", StoreOffers.Num())
91   Перебор — for (const FOnlineStoreOfferRef& OfferRef : StoreOffers)
93     Вызывает UE_LOGF(LogOnline, Log, "  Title=[%ls] Desc=[%ls] OfferId=[%ls] CurrencyCode=[%ls] PriceInt=[%lld] DisplayPrice=[%ls]", *OfferRef->Title.ToString(), *OfferRef->Description.ToString(), *OfferRef->OfferId, *OfferRef->CurrencyCode, OfferRef->NumericPrice, *OfferRef->GetDisplayPrice().ToString() )
101     Если (RequestOfferIds.Contains(OfferRef->OfferId))
103       Вызывает FoundOffers.Add(OfferRef)
106   Вызывает UE_LOGF(LogOnline, Log, "Requested %d offers and found %d offers", RequestOfferIds.Num(), FoundOffers.Num())
109 Вызывает FinishTest()
```

<a id="sym-559921"></a>

## FTestStoreInterface::FinishTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStoreInterface.cpp, строка 112 · function

```
void FTestStoreInterface::FinishTest()
```

AST · строки 112–115

```
114 Операция — delete this
```

<a id="sym-559922"></a>

## FTestStoreInterface::StartNextTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStoreInterface.h, строка 36 · prototype

```
void FTestStoreInterface::StartNextTest()
```

[Разбор связанной реализации](symbols-0560.md#sym-559919)

Комментарий исходника

```
Step through the various tests that should be run and initiate the next one
```

<a id="sym-559923"></a>

## FTestStoreInterface::FinishTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStoreInterface.h, строка 41 · prototype

```
void FTestStoreInterface::FinishTest()
```

[Разбор связанной реализации](symbols-0560.md#sym-559921)

Комментарий исходника

```
Finish/cleanup the tests
```

<a id="sym-559924"></a>

## FTestStoreInterface::OnQueryOnlineStoreOffersComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStoreInterface.h, строка 44 · prototype

```
void FTestStoreInterface::OnQueryOnlineStoreOffersComplete(bool bWasSuccessful,const TArray<FUniqueOfferId> & OfferIds,const FString & ErrorString)
```

[Разбор связанной реализации](symbols-0560.md#sym-559920)

Комментарий исходника

```
Callback for store query
```

<a id="sym-559925"></a>

## FTestStoreInterface::FTestStoreInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStoreInterface.h, строка 53 · prototype

```
FTestStoreInterface::FTestStoreInterface(const FString & InSubsystem)
```

[Разбор связанной реализации](symbols-0560.md#sym-559916)

Комментарий исходника

```
Constructor which sets the subsystem name to test

@param InSubsystem the subsystem to test
```

<a id="sym-559926"></a>

## FTestStoreInterface::~FTestStoreInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStoreInterface.h, строка 58 · prototype

```
FTestStoreInterface::~FTestStoreInterface()
```

[Разбор связанной реализации](symbols-0560.md#sym-559917)

Комментарий исходника

```
Destructor
```

<a id="sym-559927"></a>

## FTestStoreInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestStoreInterface.h, строка 65 · prototype

```
void FTestStoreInterface::Test(class UWorld * InWorld,const TArray<FString> & InOffersIds)
```

[Разбор связанной реализации](symbols-0560.md#sym-559918)

Комментарий исходника

```
Kicks off all of the testing process

@param InOffersIds list of product ids to query
```

<a id="sym-559928"></a>

## FTestTimeInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestTimeInterface.cpp, строка 8 · function

```
void FTestTimeInterface::Test(UWorld * InWorld)
```

AST · строки 8–26

```
10 Записывает в OnlineTime значение Online::GetTimeInterface(InWorld, SubsystemName.Len() ? FName(*SubsystemName, FNAME_Find) : NAME_None)
11 Если (OnlineTime.IsValid())
14   Записывает в OnQueryServerUtcTimeCompleteDelegate значение FOnQueryServerUtcTimeCompleteDelegate::CreateRaw(this, &FTestTimeInterface::OnQueryServerUtcTimeComplete)
15   Записывает в OnQueryServerUtcTimeCompleteDelegateHandle значение OnlineTime->AddOnQueryServerUtcTimeCompleteDelegate_Handle(OnQueryServerUtcTimeCompleteDelegate)
17   Вызывает OnlineTime->QueryServerUtcTime()
19 Иначе
21   Вызывает UE_LOG_ONLINE(Warning, TEXT("Failed to get server time interface for %s"), *SubsystemName)
24   Операция — delete this
```

<a id="sym-559929"></a>

## FTestTimeInterface::OnQueryServerUtcTimeComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestTimeInterface.cpp, строка 28 · function

```
void FTestTimeInterface::OnQueryServerUtcTimeComplete(bool bWasSuccessful,const FString & DateTimeStr,const FString & Error)
```

AST · строки 28–43

```
30 Вызывает OnlineTime->ClearOnQueryServerUtcTimeCompleteDelegate_Handle(OnQueryServerUtcTimeCompleteDelegateHandle)
32 Если (bWasSuccessful)
34   Вызывает UE_LOG_ONLINE(Log, TEXT("Successful query for server time. Result=[%s]"), *DateTimeStr)
36 Иначе
38   Вызывает UE_LOG_ONLINE(Log, TEXT("Failed to query server time. Error=[%s]"), *Error)
42 Операция — delete this
```

<a id="sym-559930"></a>

## FTestTimeInterface::FTestTimeInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestTimeInterface.h, строка 26 · function

```
FTestTimeInterface::FTestTimeInterface()
```

AST · строки 26–29

```
27 Инициализирует — : SubsystemName()
28 Пустое тело функции.
```

<a id="sym-559931"></a>

## FTestTimeInterface::OnQueryServerUtcTimeComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestTimeInterface.h, строка 38 · prototype

```
void FTestTimeInterface::OnQueryServerUtcTimeComplete(bool bWasSuccessful,const FString & DateTimeStr,const FString & Error)
```

[Разбор связанной реализации](symbols-0560.md#sym-559929)

Комментарий исходника

```
Called when the time request from the server is complete

@param bWasSuccessful true if server was contacted and a valid result received
@param DateTimeStr string representing UTC server time (yyyy.MM.dd-HH.mm.ss)
@param Error string representing the error condition
```

<a id="sym-559932"></a>

## FTestTimeInterface::FTestTimeInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestTimeInterface.h, строка 46 · function

```
FTestTimeInterface::FTestTimeInterface(const FString & InSubsystemName)
```

AST · строки 46–50

```
47 Инициализирует — : SubsystemName(InSubsystemName) , OnlineTime(NULL)
49 Пустое тело функции.
```

<a id="sym-559933"></a>

## FTestTimeInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestTimeInterface.h, строка 55 · prototype

```
void FTestTimeInterface::Test(class UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0560.md#sym-559928)

Комментарий исходника

```
Kicks off all of the testing process
```

<a id="sym-559934"></a>

## FTestTitleFileInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestTitleFileInterface.cpp, строка 8 · function

```
void FTestTitleFileInterface::Test(UWorld * InWorld)
```

AST · строки 8–21

```
10 Записывает в OnlineTitleFile значение Online::GetTitleFileInterface(InWorld, SubsystemName.Len() ? FName(*SubsystemName, FNAME_Find) : NAME_None)
11 Если (OnlineTitleFile.IsValid())
13   Записывает в OnEnumerateFilesCompleteDelegateHandle значение OnlineTitleFile->AddOnEnumerateFilesCompleteDelegate_Handle(OnEnumerateFilesCompleteDelegate)
14   Записывает в OnReadFileCompleteDelegateHandle значение OnlineTitleFile->AddOnReadFileCompleteDelegate_Handle (OnReadFileCompleteDelegate)
15   Вызывает OnlineTitleFile->EnumerateFiles()
17 Иначе
19   Вызывает UE_LOG_ONLINE_TITLEFILE(Warning, TEXT("Failed to get title file interface for %s"), *SubsystemName)
```

<a id="sym-559935"></a>

## FTestTitleFileInterface::FTestTitleFileInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestTitleFileInterface.cpp, строка 23 · function

```
FTestTitleFileInterface::FTestTitleFileInterface(const FString & InSubsystemName)
```

AST · строки 23–29

```
24 Инициализирует — : SubsystemName(InSubsystemName) , OnEnumerateFilesCompleteDelegate(FOnEnumerateFilesCompleteDelegate::CreateRaw(this, &FTestTitleFileInterface::OnEnumerateFilesComplete)) , OnReadFileCompleteDelegate(FOnReadFileCompleteDelegate::CreateRaw(this, &FTestTitleFileInterface::OnReadFileComplete)) , NumPendingFileReads(0)
28 Пустое тело функции.
```

<a id="sym-559936"></a>

## FTestTitleFileInterface::FinishTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestTitleFileInterface.cpp, строка 31 · function

```
void FTestTitleFileInterface::FinishTest()
```

AST · строки 31–44

```
33 Если (OnlineTitleFile.IsValid())
35   Вызывает OnlineTitleFile->DeleteCachedFiles(false)
37   Вызывает OnlineTitleFile->ClearOnEnumerateFilesCompleteDelegate_Handle(OnEnumerateFilesCompleteDelegateHandle)
38   Вызывает OnlineTitleFile->ClearOnReadFileCompleteDelegate_Handle (OnReadFileCompleteDelegateHandle)
41 Вызывает UE_LOG_ONLINE_TITLEFILE(Log, TEXT("Test finished"))
43 Операция — delete this
```

<a id="sym-559937"></a>

## FTestTitleFileInterface::OnEnumerateFilesComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestTitleFileInterface.cpp, строка 46 · function

```
void FTestTitleFileInterface::OnEnumerateFilesComplete(bool bSuccess,const FString & ErrorStr)
```

AST · строки 46–67

```
48 Объявляет — TArray<FCloudFileHeader> Files;
49 Вызывает OnlineTitleFile->GetFileList(Files)
50 Вызывает UE_LOG_ONLINE_TITLEFILE(Log, TEXT("Found %i files"), Files.Num())
52 Записывает в NumPendingFileReads значение Files.Num()
53 Если (NumPendingFileReads > 0)
55   Цикл — for (TArray<FCloudFileHeader>::TConstIterator It(Files); It; ++It)
58     Объявляет — const FCloudFileHeader& CloudFile = *It;
59     Вызывает OnlineTitleFile->ReadFile(CloudFile.DLName)
62 Иначе
65   Вызывает FinishTest()
```

<a id="sym-559938"></a>

## FTestTitleFileInterface::OnReadFileComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestTitleFileInterface.cpp, строка 69 · function

```
void FTestTitleFileInterface::OnReadFileComplete(bool bSuccess,const FString & Filename)
```

AST · строки 69–89

```
71 Если (bSuccess)
73   Вызывает UE_LOG_ONLINE_TITLEFILE(Log, TEXT("File read. file=[%s]"), *Filename)
74   Объявляет — TArray<uint8> FileContents;
75   Вызывает OnlineTitleFile->GetFileContents(Filename, FileContents)
76   Вызывает UE_LOG_ONLINE_TITLEFILE(Log, TEXT("File length=%d. file=[%s]"), FileContents.Num(), *Filename)
77   Вызывает OnlineTitleFile->ClearFile(Filename)
79 Иначе
81   Вызывает UE_LOG_ONLINE_TITLEFILE(Log, TEXT("File not read. file=[%s]"), *Filename)
84 Операция — NumPendingFileReads--
85 Если (NumPendingFileReads <= 0)
87   Вызывает FinishTest()
```

<a id="sym-559939"></a>

## FTestTitleFileInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestTitleFileInterface.h, строка 12 · prototype

```
void FTestTitleFileInterface::Test(class UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0560.md#sym-559934)

<a id="sym-559940"></a>

## FTestTitleFileInterface::FTestTitleFileInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestTitleFileInterface.h, строка 19 · prototype

```
FTestTitleFileInterface::FTestTitleFileInterface(const FString & InSubsystemName)
```

[Разбор связанной реализации](symbols-0560.md#sym-559935)

Комментарий исходника

```
Sets the subsystem name to test

@param InSubsystemName the subsystem to test
```

<a id="sym-559941"></a>

## FTestTitleFileInterface::FinishTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestTitleFileInterface.h, строка 22 · prototype

```
void FTestTitleFileInterface::FinishTest()
```

[Разбор связанной реализации](symbols-0560.md#sym-559936)

<a id="sym-559942"></a>

## FTestTitleFileInterface::OnEnumerateFilesComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestTitleFileInterface.h, строка 39 · prototype

```
void FTestTitleFileInterface::OnEnumerateFilesComplete(bool bSuccess,const FString & ErrorStr)
```

[Разбор связанной реализации](symbols-0560.md#sym-559937)

<a id="sym-559943"></a>

## FTestTitleFileInterface::OnReadFileComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestTitleFileInterface.h, строка 41 · prototype

```
void FTestTitleFileInterface::OnReadFileComplete(bool bSuccess,const FString & Filename)
```

[Разбор связанной реализации](symbols-0560.md#sym-559938)

<a id="sym-559944"></a>

## FTestUserInterface::FTestUserInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestUserInterface.cpp, строка 9 · function

```
FTestUserInterface::FTestUserInterface(const FString & InSubsystem)
```

AST · строки 9–15

```
10 Инициализирует — : OnlineSub(NULL) , bQueryUserInfo(true)
13 Вызывает UE_LOG_ONLINE_USER(Display, TEXT("FTestUserInterface::FTestUserInterface"))
14 Записывает в SubsystemName значение InSubsystem
```

<a id="sym-559945"></a>

## FTestUserInterface::~FTestUserInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestUserInterface.cpp, строка 18 · function

```
FTestUserInterface::~FTestUserInterface()
```

AST · строки 18–21

```
20 Вызывает UE_LOG_ONLINE_USER(Display, TEXT("FTestUserInterface::~FTestUserInterface"))
```

<a id="sym-559946"></a>

## FTestUserInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestUserInterface.cpp, строка 23 · function

```
void FTestUserInterface::Test(UWorld * InWorld,const TArray<FString> & InUserIds)
```

AST · строки 23–65

```
25 Вызывает UE_LOG_ONLINE_USER(Display, TEXT("FTestUserInterface::Test"))
27 Записывает в OnlineSub значение Online::GetSubsystem(InWorld, SubsystemName.Len() ? FName(*SubsystemName, FNAME_Find) : NAME_None)
28 Если (OnlineSub != NULL && OnlineSub->GetIdentityInterface().IsValid() && OnlineSub->GetUserInterface().IsValid())
33   Записывает в OnQueryUserInfoCompleteDelegate значение FOnQueryUserInfoCompleteDelegate::CreateRaw(this, &FTestUserInterface::OnQueryUserInfoComplete)
34   Записывает в OnQueryUserInfoCompleteDelegateHandle значение OnlineSub->GetUserInterface()->AddOnQueryUserInfoCompleteDelegate_Handle(0, OnQueryUserInfoCompleteDelegate)
37   Цикл — for (int32 Idx=0; Idx < InUserIds.Num(); Idx++)
39     Объявляет — FUniqueNetIdPtr UserId = OnlineSub->GetIdentityInterface()->CreateUniquePlayerId(InUserIds[Idx]);
40     Если (UserId.IsValid())
42       Вызывает QueryUserIds.Add(UserId.ToSharedRef())
48   Объявляет — FUniqueNetIdPtr UserId = OnlineSub->GetIdentityInterface()->GetUniquePlayerId(0);
49   Если (UserId.IsValid() && QueryUserIds.Contains(UserId.ToSharedRef()) == false)
51     Вызывает QueryUserIds.Add(UserId.ToSharedRef())
56   Вызывает StartNextTest()
58 Иначе
60   Вызывает UE_LOG_ONLINE_USER(Warning, TEXT("Failed to get user interface for %s"), *SubsystemName)
63   Вызывает FinishTest()
```

<a id="sym-559947"></a>

## FTestUserInterface::StartNextTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestUserInterface.cpp, строка 67 · function

```
void FTestUserInterface::StartNextTest()
```

AST · строки 67–77

```
69 Если (bQueryUserInfo)
71   Вызывает OnlineSub->GetUserInterface()->QueryUserInfo(0, QueryUserIds)
73 Иначе
75   Вызывает FinishTest()
```

<a id="sym-559948"></a>

## FTestUserInterface::FinishTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestUserInterface.cpp, строка 79 · function

```
void FTestUserInterface::FinishTest()
```

AST · строки 79–88

```
81 Если (OnlineSub != NULL && OnlineSub->GetUserInterface().IsValid())
85   Вызывает OnlineSub->GetUserInterface()->ClearOnQueryUserInfoCompleteDelegate_Handle(0, OnQueryUserInfoCompleteDelegateHandle)
87 Операция — delete this
```

<a id="sym-559949"></a>

## FTestUserInterface::OnQueryUserInfoComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestUserInterface.cpp, строка 90 · function

```
void FTestUserInterface::OnQueryUserInfoComplete(int32 LocalPlayer,bool bWasSuccessful,const TArray<FUniqueNetIdRef> & UserIds,const FString & ErrorStr)
```

AST · строки 90–124

```
92 Вызывает UE_LOG_ONLINE_USER(Log, TEXT("GetUserInterface() for player (%d) was success=%d"), LocalPlayer, bWasSuccessful)
95 Если (bWasSuccessful)
97   Цикл — for (int32 UserIdx=0; UserIdx < UserIds.Num(); UserIdx++)
99     Объявляет — TSharedPtr<FOnlineUser> User = OnlineSub->GetUserInterface()->GetUserInfo(LocalPlayer, *UserIds[UserIdx]);
100     Если (User.IsValid())
102       Вызывает UE_LOG_ONLINE_USER(Log, TEXT("PlayerId=%s found"), *UserIds[UserIdx]->ToDebugString())
104       Вызывает UE_LOG_ONLINE_USER(Log, TEXT("	DisplayName=%s"), *User->GetDisplayName())
106       Вызывает UE_LOG_ONLINE_USER(Log, TEXT("	RealName=%s"), *User->GetRealName())
109     Иначе
111       Вызывает UE_LOG_ONLINE_USER(Log, TEXT("PlayerId=%s not found"), *UserIds[UserIdx]->ToDebugString())
116 Иначе
118   Вызывает UE_LOG_ONLINE_USER(Error, TEXT("GetUserInterface() failure. Error = %s"), *ErrorStr)
122 Записывает в bQueryUserInfo значение false
123 Вызывает StartNextTest()
```

<a id="sym-559950"></a>

## FTestUserInterface::StartNextTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestUserInterface.h, строка 40 · prototype

```
void FTestUserInterface::StartNextTest()
```

[Разбор связанной реализации](symbols-0560.md#sym-559947)

Комментарий исходника

```
Step through the various tests that should be run and initiate the next one
```

<a id="sym-559951"></a>

## FTestUserInterface::FinishTest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestUserInterface.h, строка 45 · prototype

```
void FTestUserInterface::FinishTest()
```

[Разбор связанной реализации](symbols-0560.md#sym-559948)

Комментарий исходника

```
Finish/cleanup the tests
```

<a id="sym-559952"></a>

## FTestUserInterface::OnQueryUserInfoComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestUserInterface.h, строка 50 · prototype

```
void FTestUserInterface::OnQueryUserInfoComplete(int32 LocalPlayer,bool bWasSuccessful,const TArray<FUniqueNetIdRef> & UserIds,const FString & ErrorStr)
```

[Разбор связанной реализации](symbols-0560.md#sym-559949)

Комментарий исходника

```
See OnlineUserInterface.h
```

<a id="sym-559953"></a>

## FTestUserInterface::FTestUserInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestUserInterface.h, строка 59 · prototype

```
FTestUserInterface::FTestUserInterface(const FString & InSubsystem)
```

[Разбор связанной реализации](symbols-0560.md#sym-559944)

Комментарий исходника

```
Constructor which sets the subsystem name to test

@param InSubsystem the subsystem to test
```

<a id="sym-559954"></a>

## FTestUserInterface::~FTestUserInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestUserInterface.h, строка 64 · prototype

```
FTestUserInterface::~FTestUserInterface()
```

[Разбор связанной реализации](symbols-0560.md#sym-559945)

Комментарий исходника

```
Destructor
```

<a id="sym-559955"></a>

## FTestUserInterface::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestUserInterface.h, строка 71 · prototype

```
void FTestUserInterface::Test(class UWorld * InWorld,const TArray<FString> & InUserIds)
```

[Разбор связанной реализации](symbols-0560.md#sym-559946)

Комментарий исходника

```
Kicks off all of the testing process

@param InUserIds list of user ids to query
```

<a id="sym-559956"></a>

## FTestVoice::FTestVoice

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.cpp, строка 22 · function

```
FTestVoice::FTestVoice()
```

AST · строки 22–48

```
22 Инициализирует — : VoiceComp(nullptr), SoundStreaming(nullptr), VoiceCapture(nullptr), VoiceEncoder(nullptr), VoiceDecoder(nullptr), EncodeHint(UVOIPStatics::GetAudioEncodingHint()), InputSampleRate(UVOIPStatics::GetVoiceSampleRate()), OutputSampleRate(UVOIPStatics::GetVoiceSampleRate()), NumInChannels(UVOIPStatics::GetVoiceNumChannels()), NumOutChannels(UVOIPStatics::GetVoiceNumChannels()), bLastWasPlaying(false), StarvedDataCount(0), MaxRawCaptureDataSize(0), MaxCompressedDataSize(0), MaxUncompressedDataSize(0), CurrentUncompressedDataQueueSize(0), MaxUncompressedDataQueueSize(0), MaxRemainderSize(0), LastRemainderSize(0), CachedSampleCount(0), bUseTestSample(false), bZeroInput(false), bUseDecompressed(true), bZeroOutput(false)
47 Пустое тело функции.
```

<a id="sym-559957"></a>

## FTestVoice::~FTestVoice

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.cpp, строка 50 · function

```
FTestVoice::~FTestVoice()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает Shutdown()
```

<a id="sym-559958"></a>

## FTestVoice::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.cpp, строка 55 · function

```
void FTestVoice::Test()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает Init()
```

<a id="sym-559959"></a>

## FTestVoice::Init

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.cpp, строка 60 · function

```
bool FTestVoice::Init()
```

AST · строки 60–74

```
62 Записывает в DeviceName значение TEXT("Line 1 (Virtual Audio Cable)")
63 Записывает в EncodeHint значение EAudioEncodeHint::VoiceEncode_Audio
64 Записывает в InputSampleRate значение 48000
65 Записывает в OutputSampleRate значение 48000
66 Записывает в NumInChannels значение 2
67 Записывает в NumOutChannels значение 2
69 Вызывает InitVoiceCapture()
70 Вызывает InitVoiceEncoder()
71 Вызывает InitVoiceDecoder()
73 Возвращает true
```

<a id="sym-559960"></a>

## FTestVoice::InitVoiceCapture

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.cpp, строка 76 · function

```
void FTestVoice::InitVoiceCapture()
```

AST · строки 76–89

```
78 Вызывает ensure(!VoiceCapture.IsValid())
79 Записывает в VoiceCapture значение FVoiceModule::Get().CreateVoiceCapture(DeviceName, InputSampleRate, NumInChannels)
80 Если (VoiceCapture.IsValid())
82   Записывает в MaxRawCaptureDataSize значение VoiceCapture->GetBufferSize()
84   Вызывает RawCaptureData.Empty(MaxRawCaptureDataSize)
85   Вызывает RawCaptureData.AddUninitialized(MaxRawCaptureDataSize)
87   Вызывает VoiceCapture->Start()
```

<a id="sym-559961"></a>

## FTestVoice::InitVoiceEncoder

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.cpp, строка 91 · function

```
void FTestVoice::InitVoiceEncoder()
```

AST · строки 91–107

```
93 Вызывает ensure(!VoiceEncoder.IsValid())
94 Записывает в VoiceEncoder значение FVoiceModule::Get().CreateVoiceEncoder(InputSampleRate, NumInChannels, EncodeHint)
95 Если (VoiceEncoder.IsValid())
97   Записывает в MaxRemainderSize значение VOICE_STARTING_REMAINDER_SIZE
98   Записывает в LastRemainderSize значение 0
99   Записывает в MaxCompressedDataSize значение VOICE_MAX_COMPRESSED_BUFFER
101   Вызывает CompressedData.Empty(MaxCompressedDataSize)
102   Вызывает CompressedData.AddUninitialized(MaxCompressedDataSize)
104   Вызывает Remainder.Empty(MaxRemainderSize)
105   Вызывает Remainder.AddUninitialized(MaxRemainderSize)
```

<a id="sym-559962"></a>

## FTestVoice::InitVoiceDecoder

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.cpp, строка 109 · function

```
void FTestVoice::InitVoiceDecoder()
```

AST · строки 109–130

```
111 Вызывает ensure(!VoiceDecoder.IsValid())
112 Если (VoiceCapture.IsValid())
114   Записывает в VoiceDecoder значение FVoiceModule::Get().CreateVoiceDecoder(OutputSampleRate, NumOutChannels)
115   Если (VoiceDecoder.IsValid())
118     Записывает в MaxUncompressedDataSize значение NumOutChannels * OutputSampleRate * sizeof(uint16)
120     Вызывает UncompressedData.Empty(MaxUncompressedDataSize)
121     Вызывает UncompressedData.AddUninitialized(MaxUncompressedDataSize)
123     Записывает в MaxUncompressedDataQueueSize значение MaxUncompressedDataSize * 5
125     Объявляет — FScopeLock ScopeLock(&QueueLock);
126     Вызывает UncompressedDataQueue.Empty(MaxUncompressedDataQueueSize)
```

<a id="sym-559963"></a>

## FTestVoice::Shutdown

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.cpp, строка 132 · function

```
void FTestVoice::Shutdown()
```

AST · строки 132–146

```
134 Вызывает RawCaptureData.Empty()
135 Вызывает CompressedData.Empty()
136 Вызывает UncompressedData.Empty()
137 Вызывает Remainder.Empty()
140 Объявляет — FScopeLock ScopeLock(&QueueLock);
141 Вызывает UncompressedDataQueue.Empty()
144 Вызывает CleanupVoice()
145 Вызывает CleanupAudioComponent()
```

<a id="sym-559964"></a>

## FTestVoice::CleanupVoice

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.cpp, строка 148 · function

```
void FTestVoice::CleanupVoice()
```

AST · строки 148–158

```
150 Если (VoiceCapture.IsValid())
152   Вызывает VoiceCapture->Shutdown()
153   Записывает в VoiceCapture значение nullptr
156 Записывает в VoiceEncoder значение nullptr
157 Записывает в VoiceDecoder значение nullptr
```

<a id="sym-559965"></a>

## FTestVoice::CleanupAudioComponent

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.cpp, строка 160 · function

```
void FTestVoice::CleanupAudioComponent()
```

AST · строки 160–174

```
162 Если (VoiceComp != nullptr)
164   Вызывает VoiceComp->Stop()
166   Вызывает SoundStreaming->OnSoundWaveProceduralUnderflow.Unbind()
167   Записывает в SoundStreaming значение nullptr
169   Вызывает VoiceComp->RemoveFromRoot()
170   Записывает в VoiceComp значение nullptr
172   Записывает в bLastWasPlaying значение false
```

<a id="sym-559966"></a>

## FTestVoice::CleanupQueue

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.cpp, строка 176 · function

```
void FTestVoice::CleanupQueue()
```

AST · строки 176–180

```
178 Объявляет — FScopeLock ScopeLock(&QueueLock);
179 Вызывает UncompressedDataQueue.Reset()
```

<a id="sym-559967"></a>

## FTestVoice::SetStaticVoiceData

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.cpp, строка 182 · function

```
void FTestVoice::SetStaticVoiceData(TArray<uint8> & VoiceData,uint32 & TotalVoiceBytes)
```

AST · строки 182–206

```
184 Объявляет — static bool bTimeToQueue = true;
185 Объявляет — static double LastQueueTime = 0;
186 Объявляет — double CurrentTime = FPlatformTime::Seconds();
188 Если (LastQueueTime > 0 && CurrentTime - LastQueueTime > 2)
190   Записывает в bTimeToQueue значение true
193 Если (bTimeToQueue)
195   Записывает в TotalVoiceBytes значение UE_ARRAY_COUNT(RawVoiceTestData)
197   Вызывает VoiceData.Empty(TotalVoiceBytes)
198   Вызывает VoiceData.AddUninitialized(TotalVoiceBytes)
200   Вызывает VOICE_BUFFER_CHECK(VoiceData, UE_ARRAY_COUNT(RawVoiceTestData))
201   Вызывает FMemory::Memcpy(VoiceData.GetData(), RawVoiceTestData, UE_ARRAY_COUNT(RawVoiceTestData))
203   Записывает в LastQueueTime значение CurrentTime
204   Записывает в bTimeToQueue значение false
```

<a id="sym-559968"></a>

## FTestVoice::GenerateData

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.cpp, строка 208 · function

```
void FTestVoice::GenerateData(USoundWaveProcedural * InProceduralWave,int32 SamplesRequired)
```

AST · строки 208–223

```
210 Объявляет — const int32 SampleSize = sizeof(uint16) * NumOutChannels;
213 Объявляет — FScopeLock ScopeLock(&QueueLock);
214 Записывает в CurrentUncompressedDataQueueSize значение UncompressedDataQueue.Num()
215 Объявляет — const int32 AvailableSamples = CurrentUncompressedDataQueueSize / SampleSize;
216 Если (AvailableSamples >= SamplesRequired)
218   Вызывает InProceduralWave->QueueAudio(UncompressedDataQueue.GetData(), AvailableSamples * SampleSize)
219   Вызывает UncompressedDataQueue.RemoveAt(0, AvailableSamples * SampleSize, EAllowShrinking::No)
220   Обновляет CurrentUncompressedDataQueueSize операцией -= с (AvailableSamples * SampleSize)
```

<a id="sym-559969"></a>

## FTestVoice::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.cpp, строка 225 · function

```
bool FTestVoice::Tick(float DeltaTime)
```

AST · строки 225–398

```
227 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FTestVoice_Tick)
229 Если (VoiceCapture.IsValid())
231   Если (!IsRunningDedicatedServer() && VoiceComp == nullptr)
233     Записывает в VoiceComp значение CreateVoiceAudioComponent(OutputSampleRate, NumOutChannels)
234     Вызывает VoiceComp->AddToRoot()
235     Записывает в SoundStreaming значение CastChecked<USoundWaveProcedural>(VoiceComp->Sound)
236     Если (SoundStreaming)
239       Записывает в SoundStreaming->OnSoundWaveProceduralUnderflow значение FOnSoundWaveProceduralUnderflow::CreateRaw(this, &FTestVoice::GenerateData)
243   Если (VoiceComp)
245     Вызывает check(SoundStreaming)
247     Объявляет — bool bIsPlaying = VoiceComp->IsPlaying();
248     Если (bIsPlaying != bLastWasPlaying)
250       Вызывает UE_LOGF(LogVoice, Log, "VOIP audio component %ls playing!", bIsPlaying ? TEXT("is") : TEXT("is not"))
251       Записывает в bLastWasPlaying значение bIsPlaying
254     Записывает в StarvedDataCount значение (!bIsPlaying || (SoundStreaming->GetAvailableAudioByteCount() != 0)) ? 0 : (StarvedDataCount + 1)
255     Если (StarvedDataCount > 1)
257       Вызывает UE_LOGF(LogVoice, Log, "VOIP audio component starved %d frames!", StarvedDataCount)
260     Объявляет — bool bDoWork = false;
261     Объявляет — uint32 TotalVoiceBytes = 0;
263     Если (bUseTestSample)
265       Вызывает SetStaticVoiceData(RawCaptureData, TotalVoiceBytes)
266       Записывает в bDoWork значение true
268     Иначе
270       Объявляет — uint32 NewVoiceDataBytes = 0;
271       Объявляет — EVoiceCaptureState::Type MicState = VoiceCapture->GetCaptureState(NewVoiceDataBytes);
272       Если (MicState == EVoiceCaptureState::Ok && NewVoiceDataBytes > 0)
275         Если (LastRemainderSize > 0)
278           Вызывает VOICE_BUFFER_CHECK(RawCaptureData, LastRemainderSize)
279           Вызывает FMemory::Memcpy(RawCaptureData.GetData(), Remainder.GetData(), LastRemainderSize)
283         Объявляет — uint64 SampleCount;
284         Записывает в MicState значение VoiceCapture->GetVoiceData(RawCaptureData.GetData() + LastRemainderSize, NewVoiceDataBytes, NewVoiceDataBytes, SampleCount)
285         Записывает в TotalVoiceBytes значение NewVoiceDataBytes + LastRemainderSize
288         Если (SampleCount <= CachedSampleCount)
290           Вызывает UE_LOGF(LogVoice, Log, "Out of order or ambiguous sample count detected! This sample count: %llu Previous sample count: %llu", SampleCount, CachedSampleCount)
293         Записывает в CachedSampleCount значение SampleCount
295         Вызывает VOICE_BUFFER_CHECK(RawCaptureData, TotalVoiceBytes)
296         Записывает в bDoWork значение (MicState == EVoiceCaptureState::Ok)
300     Если (bDoWork && TotalVoiceBytes > 0)
303       Если (bZeroInput)
305         Вызывает FMemory::Memzero(RawCaptureData.GetData(), TotalVoiceBytes)
310       Объявляет — uint32 CompressedDataSize = 0;
311       Если (VoiceEncoder.IsValid())
313         Записывает в CompressedDataSize значение MaxCompressedDataSize
314         Записывает в LastRemainderSize значение VoiceEncoder->Encode(RawCaptureData.GetData(), TotalVoiceBytes, CompressedData.GetData(), CompressedDataSize)
315         Вызывает VOICE_BUFFER_CHECK(RawCaptureData, CompressedDataSize)
317         Если (LastRemainderSize > 0)
319           Если (LastRemainderSize > MaxRemainderSize)
321             Вызывает UE_LOGF(LogVoice, Verbose, "Overflow!")
322             Вызывает Remainder.AddUninitialized(LastRemainderSize - MaxRemainderSize)
323             Записывает в MaxRemainderSize значение Remainder.Num()
326           Вызывает VOICE_BUFFER_CHECK(Remainder, LastRemainderSize)
327           Вызывает FMemory::Memcpy(Remainder.GetData(), RawCaptureData.GetData() + (TotalVoiceBytes - LastRemainderSize), LastRemainderSize)
333       Объявляет — uint32 UncompressedDataSize = 0;
334       Если (VoiceDecoder.IsValid() && CompressedDataSize > 0)
336         Записывает в UncompressedDataSize значение MaxUncompressedDataSize
337         Вызывает VoiceDecoder->Decode(CompressedData.GetData(), CompressedDataSize, UncompressedData.GetData(), UncompressedDataSize)
339         Вызывает VOICE_BUFFER_CHECK(UncompressedData, UncompressedDataSize)
343       Объявляет — const uint8* VoiceDataPtr = nullptr;
344       Объявляет — uint32 VoiceDataSize = 0;
346       Если (bUseDecompressed)
348         Если (UncompressedDataSize > 0)
351           Если (bZeroOutput)
353             Вызывает FMemory::Memzero((uint8*)UncompressedData.GetData(), UncompressedDataSize)
356           Записывает в VoiceDataSize значение UncompressedDataSize
357           Записывает в VoiceDataPtr значение UncompressedData.GetData()
360       Иначе
363         Записывает в VoiceDataPtr значение RawCaptureData.GetData()
364         Записывает в VoiceDataSize значение (TotalVoiceBytes - LastRemainderSize)
367       Если (VoiceDataPtr && VoiceDataSize > 0)
369         Объявляет — FScopeLock ScopeLock(&QueueLock);
371         Объявляет — const int32 OldSize = UncompressedDataQueue.Num();
372         Объявляет — const int32 AmountToBuffer = (OldSize + (int32)VoiceDataSize);
373         Если (AmountToBuffer <= MaxUncompressedDataQueueSize)
375           Вызывает UncompressedDataQueue.AddUninitialized(VoiceDataSize)
377           Вызывает VOICE_BUFFER_CHECK(UncompressedDataQueue, AmountToBuffer)
378           Вызывает FMemory::Memcpy(UncompressedDataQueue.GetData() + OldSize, VoiceDataPtr, VoiceDataSize)
379           Обновляет CurrentUncompressedDataQueueSize операцией += с VoiceDataSize
381         Иначе
383           Вызывает UE_LOGF(LogVoice, Warning, "UncompressedDataQueue Overflow!")
388       Если (!bIsPlaying && (CurrentUncompressedDataQueueSize > (MaxUncompressedDataSize / 2)))
390         Вызывает UE_LOGF(LogVoice, Log, "Playback started")
391         Вызывает VoiceComp->Play()
397 Возвращает true
```

<a id="sym-559970"></a>

## FTestVoice::Exec_Runtime

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.cpp, строка 400 · function

```
bool FTestVoice::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 400–608

```
402 Объявляет — bool bWasHandled = false;
403 Если (FParse::Command(&Cmd, TEXT("killtestvoice")))
405   Операция — delete this
406   Записывает в bWasHandled значение true
408 Иначе
408   Если (FParse::Command(&Cmd, TEXT("vcstart")))
410     Если (VoiceCapture.IsValid() && !VoiceCapture->IsCapturing())
412       Вызывает VoiceCapture->Start()
415     Записывает в bWasHandled значение true
417   Иначе
417     Если (FParse::Command(&Cmd, TEXT("vcstop")))
419       Если (VoiceCapture.IsValid() && VoiceCapture->IsCapturing())
421         Вызывает VoiceCapture->Stop()
424       Записывает в bWasHandled значение true
426     Иначе
426       Если (FParse::Command(&Cmd, TEXT("vchint")))
429         Объявляет — FString NewHintStr = FParse::Token(Cmd, false);
430         Если (!NewHintStr.IsEmpty())
432           Объявляет — EAudioEncodeHint NewHint = (EAudioEncodeHint)FPlatformString::Atoi(*NewHintStr);
433           Если (NewHint >= EAudioEncodeHint::VoiceEncode_Voice && NewHint <= EAudioEncodeHint::VoiceEncode_Audio)
435             Если (EncodeHint != NewHint)
437               Записывает в EncodeHint значение NewHint
439               Вызывает CleanupAudioComponent()
440               Вызывает CleanupQueue()
442               Записывает в VoiceEncoder значение nullptr
443               Вызывает InitVoiceEncoder()
445               Вызывает VoiceDecoder->Reset()
450         Записывает в bWasHandled значение true
452       Иначе
452         Если (FParse::Command(&Cmd, TEXT("vcdevice")))
455           Объявляет — FString NewDeviceName = FParse::Token(Cmd, false);
456           Если (!NewDeviceName.IsEmpty())
458             Объявляет — bool bQuotesRemoved = false;
459             Записывает в NewDeviceName значение NewDeviceName.TrimQuotes(&bQuotesRemoved)
460             Если (VoiceCapture.IsValid())
462               Если (VoiceCapture->ChangeDevice(NewDeviceName, InputSampleRate, NumInChannels))
464                 Записывает в DeviceName значение NewDeviceName
465                 Вызывает CleanupAudioComponent()
466                 Вызывает CleanupQueue()
467                 Вызывает VoiceEncoder->Reset()
468                 Вызывает VoiceDecoder->Reset()
469                 Вызывает VoiceCapture->Start()
471               Иначе
473                 Вызывает UE_LOGF(LogVoice, Warning, "Failed to change device name %ls", *DeviceName)
478           Записывает в bWasHandled значение true
480         Иначе
480           Если (FParse::Command(&Cmd, TEXT("vcin")))
483             Объявляет — FString SampleRateStr = FParse::Token(Cmd, false);
484             Объявляет — int32 NewInSampleRate = !SampleRateStr.IsEmpty() ? FPlatformString::Atoi(*SampleRateStr) : InputSampleRate;
486             Объявляет — FString NumChannelsStr = FParse::Token(Cmd, false);
487             Объявляет — int32 NewNumInChannels = !NumChannelsStr.IsEmpty() ? FPlatformString::Atoi(*NumChannelsStr) : NumInChannels;
489             Если (NewInSampleRate != InputSampleRate || NewNumInChannels != NumInChannels)
492               Записывает в InputSampleRate значение NewInSampleRate
493               Записывает в NumInChannels значение NewNumInChannels
495               Если (VoiceCapture.IsValid())
497                 Вызывает VoiceCapture->Shutdown()
498                 Записывает в VoiceCapture значение nullptr
501               Вызывает InitVoiceCapture()
503               Записывает в VoiceEncoder значение nullptr
504               Вызывает InitVoiceEncoder()
507             Записывает в bWasHandled значение true
509           Иначе
509             Если (FParse::Command(&Cmd, TEXT("vcout")))
512               Объявляет — FString SampleRateStr = FParse::Token(Cmd, false);
513               Объявляет — int32 NewOutSampleRate = !SampleRateStr.IsEmpty() ? FPlatformString::Atoi(*SampleRateStr) : OutputSampleRate;
515               Объявляет — FString NumChannelsStr = FParse::Token(Cmd, false);
516               Объявляет — int32 NewNumOutChannels = !NumChannelsStr.IsEmpty() ? FPlatformString::Atoi(*NumChannelsStr) : NumOutChannels;
518               Если (NewOutSampleRate != OutputSampleRate || NewNumOutChannels != NumOutChannels)
521                 Записывает в OutputSampleRate значение NewOutSampleRate
522                 Записывает в NumOutChannels значение NewNumOutChannels
524                 Записывает в VoiceDecoder значение nullptr
525                 Вызывает InitVoiceDecoder()
527                 Вызывает CleanupAudioComponent()
530               Записывает в bWasHandled значение true
532             Иначе
532               Если (FParse::Command(&Cmd, TEXT("vcvbr")))
535                 Объявляет — FString VBRStr = FParse::Token(Cmd, false);
536                 Объявляет — int32 ShouldVBR = FPlatformString::Atoi(*VBRStr);
537                 Объявляет — bool bVBR = ShouldVBR != 0;
538                 Если (VoiceEncoder.IsValid())
540                   Если (!VoiceEncoder->SetVBR(bVBR))
542                     Вызывает UE_LOGF(LogVoice, Warning, "Failed to set VBR %d", bVBR)
546                 Записывает в bWasHandled значение true
548               Иначе
548                 Если (FParse::Command(&Cmd, TEXT("vcbitrate")))
551                   Объявляет — FString BitrateStr = FParse::Token(Cmd, false);
552                   Объявляет — int32 NewBitrate = !BitrateStr.IsEmpty() ? FPlatformString::Atoi(*BitrateStr) : 0;
553                   Если (VoiceEncoder.IsValid() && NewBitrate > 0)
555                     Если (!VoiceEncoder->SetBitrate(NewBitrate))
557                       Вызывает UE_LOGF(LogVoice, Warning, "Failed to set bitrate %d", NewBitrate)
561                   Записывает в bWasHandled значение true
563                 Иначе
563                   Если (FParse::Command(&Cmd, TEXT("vccomplexity")))
566                     Объявляет — FString ComplexityStr = FParse::Token(Cmd, false);
567                     Объявляет — int32 NewComplexity = !ComplexityStr.IsEmpty() ? FPlatformString::Atoi(*ComplexityStr) : -1;
568                     Если (VoiceEncoder.IsValid() && NewComplexity >= 0)
570                       Если (!VoiceEncoder->SetComplexity(NewComplexity))
572                         Вызывает UE_LOGF(LogVoice, Warning, "Failed to set complexity %d", NewComplexity)
576                     Записывает в bWasHandled значение true
578                   Иначе
578                     Если (FParse::Command(&Cmd, TEXT("vcdecompress")))
581                       Объявляет — FString DecompressStr = FParse::Token(Cmd, false);
582                       Объявляет — int32 ShouldDecompress = FPlatformString::Atoi(*DecompressStr);
583                       Записывает в bUseDecompressed значение (ShouldDecompress != 0)
585                       Записывает в bWasHandled значение true
587                     Иначе
587                       Если (FParse::Command(&Cmd, TEXT("vcdump")))
589                         Если (VoiceCapture.IsValid())
591                           Вызывает VoiceCapture->DumpState()
594                         Если (VoiceEncoder.IsValid())
596                           Вызывает VoiceEncoder->DumpState()
599                         Если (VoiceDecoder.IsValid())
601                           Вызывает VoiceDecoder->DumpState()
604                         Записывает в bWasHandled значение true
607 Возвращает bWasHandled
```

<a id="sym-559971"></a>

## FTestVoice::FTestVoice

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.h, строка 24 · prototype

```
FTestVoice::FTestVoice()
```

[Разбор связанной реализации](symbols-0560.md#sym-559956)

<a id="sym-559972"></a>

## FTestVoice::~FTestVoice

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.h, строка 25 · prototype

```
FTestVoice::~FTestVoice()
```

[Разбор связанной реализации](symbols-0560.md#sym-559957)

<a id="sym-559973"></a>

## FTestVoice::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.h, строка 28 · prototype

```
bool FTestVoice::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0560.md#sym-559969)

Комментарий исходника

```
FTSTickerObjectBase
```

<a id="sym-559974"></a>

## FTestVoice::Test

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.h, строка 30 · prototype

```
void FTestVoice::Test()
```

[Разбор связанной реализации](symbols-0560.md#sym-559958)

<a id="sym-559975"></a>

## FTestVoice::Exec_Runtime

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.h, строка 34 · prototype

```
bool FTestVoice::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0560.md#sym-559970)

Комментарий исходника

```
FSelfRegisteringExec
```

<a id="sym-559976"></a>

## FTestVoice::Init

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.h, строка 107 · prototype

```
bool FTestVoice::Init()
```

[Разбор связанной реализации](symbols-0560.md#sym-559959)

Комментарий исходника

```
First time initialization of all components necessary for end to end capture -> encode -> decode -> playback
```

<a id="sym-559977"></a>

## FTestVoice::InitVoiceCapture

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.h, строка 109 · prototype

```
void FTestVoice::InitVoiceCapture()
```

[Разбор связанной реализации](symbols-0560.md#sym-559960)

Комментарий исходника

```
(Re)Initialize the audio capture object with current settings, reallocating buffers
```

<a id="sym-559978"></a>

## FTestVoice::InitVoiceEncoder

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.h, строка 111 · prototype

```
void FTestVoice::InitVoiceEncoder()
```

[Разбор связанной реализации](symbols-0560.md#sym-559961)

Комментарий исходника

```
(Re)Initialize the audio encoder with current settings, reallocating buffers
```

<a id="sym-559979"></a>

## FTestVoice::InitVoiceDecoder

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.h, строка 113 · prototype

```
void FTestVoice::InitVoiceDecoder()
```

[Разбор связанной реализации](symbols-0560.md#sym-559962)

Комментарий исходника

```
(Re)Initialize the audio decoder with current settings, reallocating buffers
```

<a id="sym-559980"></a>

## FTestVoice::Shutdown

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.h, строка 115 · prototype

```
void FTestVoice::Shutdown()
```

[Разбор связанной реализации](symbols-0560.md#sym-559963)

Комментарий исходника

```
Cleanup and shutdown the entire object
```

<a id="sym-559981"></a>

## FTestVoice::CleanupVoice

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.h, строка 118 · prototype

```
void FTestVoice::CleanupVoice()
```

[Разбор связанной реализации](symbols-0560.md#sym-559964)

Комментарий исходника

```
Free all audio objects (capture/encode/decode)
```

<a id="sym-559982"></a>

## FTestVoice::CleanupAudioComponent

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.h, строка 120 · prototype

```
void FTestVoice::CleanupAudioComponent()
```

[Разбор связанной реализации](symbols-0560.md#sym-559965)

Комментарий исходника

```
Free audio component
```

<a id="sym-559983"></a>

## FTestVoice::CleanupQueue

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.h, строка 122 · prototype

```
void FTestVoice::CleanupQueue()
```

[Разбор связанной реализации](symbols-0560.md#sym-559966)

Комментарий исходника

```
Empty and reset the outgoing audio data queue
```

<a id="sym-559984"></a>

## FTestVoice::GenerateData

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.h, строка 130 · prototype

```
void FTestVoice::GenerateData(USoundWaveProcedural * InProceduralWave,int32 SamplesRequired)
```

[Разбор связанной реализации](symbols-0560.md#sym-559968)

Комментарий исходника

```
Callback from streaming audio when data is requested for playback

@param InProceduralWave SoundWave requesting more data
@param SamplesRequired number of samples needed for immediate playback
```

<a id="sym-559985"></a>

## FTestVoice::SetStaticVoiceData

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/Tests/TestVoice.h, строка 138 · prototype

```
void FTestVoice::SetStaticVoiceData(TArray<uint8> & VoiceData,uint32 & TotalVoiceBytes)
```

[Разбор связанной реализации](symbols-0560.md#sym-559967)

Комментарий исходника

```
Play static audio from TestVoiceData.h in a loop

@param VoiceData out buffer to fill with data
@param TotalVoiceBytes amount of data added to the buffer
```

<a id="sym-559986"></a>

## UTurnBasedBlueprintLibrary::UTurnBasedBlueprintLibrary

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/TurnBasedBlueprintLibrary.cpp, строка 10 · function

```
UTurnBasedBlueprintLibrary::UTurnBasedBlueprintLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-559987"></a>

## UTurnBasedBlueprintLibrary::GetIsMyTurn

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/TurnBasedBlueprintLibrary.cpp, строка 15 · function

```
void UTurnBasedBlueprintLibrary::GetIsMyTurn(UObject * WorldContextObject,APlayerController * PlayerController,FString MatchID,bool & bIsMyTurn)
```

AST · строки 15–43

```
17 Записывает в bIsMyTurn значение false
19 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("GetIsMyTurn"), WorldContextObject);
20 Вызывает Helper.QueryIDFromPlayerController(PlayerController)
22 Если (Helper.IsValid())
24   Объявляет — IOnlineTurnBasedPtr OnlineTurnBasedPtr = Helper.OnlineSub->GetTurnBasedInterface();
25   Если (OnlineTurnBasedPtr.IsValid())
27     Объявляет — FTurnBasedMatchPtr Match = OnlineTurnBasedPtr->GetMatchWithID(MatchID);
28     Если (Match.IsValid())
30       Записывает в bIsMyTurn значение Match->GetCurrentPlayerIndex() == Match->GetLocalPlayerIndex()
32     Иначе
34       Объявляет — FString Message = FString::Printf(TEXT("Match ID %s not found"), *MatchID);
35       Вызывает FFrame::KismetExecutionMessage(*Message, ELogVerbosity::Warning)
38   Иначе
40     Вызывает FFrame::KismetExecutionMessage(TEXT("Turn Based Matches not supported by Online Subsystem"), ELogVerbosity::Warning)
```

<a id="sym-559988"></a>

## UTurnBasedBlueprintLibrary::GetMyPlayerIndex

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/TurnBasedBlueprintLibrary.cpp, строка 45 · function

```
void UTurnBasedBlueprintLibrary::GetMyPlayerIndex(UObject * WorldContextObject,APlayerController * PlayerController,FString MatchID,int32 & PlayerIndex)
```

AST · строки 45–73

```
47 Записывает в PlayerIndex значение -1
49 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("GetMyPlayerIndex"), WorldContextObject);
50 Вызывает Helper.QueryIDFromPlayerController(PlayerController)
52 Если (Helper.IsValid())
54   Объявляет — IOnlineTurnBasedPtr OnlineTurnBasedPtr = Helper.OnlineSub->GetTurnBasedInterface();
55   Если (OnlineTurnBasedPtr.IsValid())
57     Объявляет — FTurnBasedMatchPtr Match = OnlineTurnBasedPtr->GetMatchWithID(MatchID);
58     Если (Match.IsValid())
60       Записывает в PlayerIndex значение Match->GetLocalPlayerIndex()
62     Иначе
64       Объявляет — FString Message = FString::Printf(TEXT("Match ID %s not found"), *MatchID);
65       Вызывает FFrame::KismetExecutionMessage(*Message, ELogVerbosity::Warning)
68   Иначе
70     Вызывает FFrame::KismetExecutionMessage(TEXT("Turn Based Matches not supported by Online Subsystem"), ELogVerbosity::Warning)
```

<a id="sym-559989"></a>

## UTurnBasedBlueprintLibrary::RegisterTurnBasedMatchInterfaceObject

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/TurnBasedBlueprintLibrary.cpp, строка 75 · function

```
void UTurnBasedBlueprintLibrary::RegisterTurnBasedMatchInterfaceObject(UObject * WorldContextObject,APlayerController * PlayerController,UObject * Object)
```

AST · строки 75–88

```
77 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("GetIsMyTurn"), WorldContextObject);
78 Вызывает Helper.QueryIDFromPlayerController(PlayerController)
80 Если (Helper.IsValid())
82   Объявляет — IOnlineTurnBasedPtr OnlineTurnBasedPtr = Helper.OnlineSub->GetTurnBasedInterface();
83   Если (OnlineTurnBasedPtr.IsValid())
85     Вызывает OnlineTurnBasedPtr->RegisterTurnBasedMatchInterfaceObject(Object)
```

<a id="sym-559990"></a>

## UTurnBasedBlueprintLibrary::GetPlayerDisplayName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/TurnBasedBlueprintLibrary.cpp, строка 90 · function

```
void UTurnBasedBlueprintLibrary::GetPlayerDisplayName(UObject * WorldContextObject,APlayerController * PlayerController,FString MatchID,int32 PlayerIndex,FString & PlayerDisplayName)
```

AST · строки 90–120

```
92 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("GetMyPlayerIndex"), WorldContextObject);
93 Вызывает Helper.QueryIDFromPlayerController(PlayerController)
95 Если (Helper.IsValid())
97   Объявляет — IOnlineTurnBasedPtr OnlineTurnBasedPtr = Helper.OnlineSub->GetTurnBasedInterface();
98   Если (OnlineTurnBasedPtr.IsValid())
100     Объявляет — FTurnBasedMatchPtr Match = OnlineTurnBasedPtr->GetMatchWithID(MatchID);
101     Если (Match.IsValid())
103       Если (Match->GetPlayerDisplayName(PlayerIndex, PlayerDisplayName) == false)
105         Объявляет — FString Message = FString::Printf(TEXT("Player index %d not within bounds of player array."), PlayerIndex);
106         Вызывает FFrame::KismetExecutionMessage(*Message, ELogVerbosity::Warning)
109     Иначе
111       Объявляет — FString Message = FString::Printf(TEXT("Match ID %s not found"), *MatchID);
112       Вызывает FFrame::KismetExecutionMessage(*Message, ELogVerbosity::Warning)
115   Иначе
117     Вызывает FFrame::KismetExecutionMessage(TEXT("Turn Based Matches not supported by Online Subsystem"), ELogVerbosity::Warning)
```

<a id="sym-559991"></a>

## VoiceEngineUtilities::DownmixBuffer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 17 · function

```
void VoiceEngineUtilities::DownmixBuffer(const float * InAudio,float * OutAudio,int32 NumFrames,int32 InNumChannels,int32 OutNumChannels)
```

AST · строки 17–34

```
19 Объявляет — const float Attenuation = FMath::Clamp<float>(((float)OutNumChannels) / InNumChannels, 0.0f, 1.0f);
20 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; FrameIndex++)
22   Цикл — for (int32 OutChannelIndex = 0; OutChannelIndex < OutNumChannels; OutChannelIndex++)
24     Объявляет — const int32 OutSampleIndex = FrameIndex * OutNumChannels + OutChannelIndex;
25     Записывает в OutAudio[OutSampleIndex] значение Attenuation * InAudio[FrameIndex * InNumChannels]
27     Цикл — for (int32 InChannelIndex = 1; InChannelIndex < InNumChannels; InChannelIndex++)
29       Объявляет — const int32 InSampleIndex = FrameIndex * InNumChannels + InChannelIndex;
30       Обновляет OutAudio[OutSampleIndex] операцией += с Attenuation * InAudio[InSampleIndex]
```

<a id="sym-559992"></a>

## FRemoteTalkerDataImpl::FRemoteTalkerDataImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 37 · function

```
FRemoteTalkerDataImpl::FRemoteTalkerDataImpl()
```

AST · строки 37–59

```
37 Инициализирует — : MaxUncompressedDataSize(0), MaxUncompressedDataQueueSize(0), CurrentUncompressedDataQueueSize(0), LastSeen(0.0), NumFramesStarved(0), VoipSynthComponent(nullptr), VoiceDecoder(nullptr), MicrophoneAmplitude(0.0f)
47 Объявляет — int32 SampleRate = UVOIPStatics::GetVoiceSampleRate();
48 Объявляет — int32 NumChannels = UVOIPStatics::GetVoiceNumChannels();
49 Записывает в VoiceDecoder значение FVoiceModule::Get().CreateVoiceDecoder(SampleRate, NumChannels)
50 Вызывает check(VoiceDecoder.IsValid())
53 Записывает в MaxUncompressedDataSize значение UVOIPStatics::GetMaxUncompressedVoiceDataSizePerChannel() * 2
54 Записывает в MaxUncompressedDataQueueSize значение MaxUncompressedDataSize * 5
56 Объявляет — FScopeLock ScopeLock(&QueueLock);
57 Вызывает UncompressedDataQueue.Empty(MaxUncompressedDataQueueSize)
```

<a id="sym-559993"></a>

## FRemoteTalkerDataImpl::FRemoteTalkerDataImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 61 · function

```
FRemoteTalkerDataImpl::FRemoteTalkerDataImpl(const FRemoteTalkerDataImpl & Other)
```

AST · строки 61–76

```
63 Записывает в LastSeen значение Other.LastSeen
64 Записывает в NumFramesStarved значение Other.NumFramesStarved
65 Записывает в VoipSynthComponent значение Other.VoipSynthComponent
66 Записывает в VoiceDecoder значение Other.VoiceDecoder
67 Записывает в MaxUncompressedDataSize значение Other.MaxUncompressedDataSize
68 Записывает в MaxUncompressedDataQueueSize значение Other.MaxUncompressedDataQueueSize
69 Записывает в CurrentUncompressedDataQueueSize значение Other.CurrentUncompressedDataQueueSize
70 Записывает в MicrophoneAmplitude значение Other.MicrophoneAmplitude
73 Объявляет — FScopeLock ScopeLock(&Other.QueueLock);
74 Записывает в UncompressedDataQueue значение Other.UncompressedDataQueue
```

<a id="sym-559994"></a>

## FRemoteTalkerDataImpl::FRemoteTalkerDataImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 78 · function

```
FRemoteTalkerDataImpl::FRemoteTalkerDataImpl(FRemoteTalkerDataImpl && Other)
```

AST · строки 78–108

```
80 Записывает в LastSeen значение Other.LastSeen
81 Записывает в Other.LastSeen значение 0.0
83 Записывает в NumFramesStarved значение Other.NumFramesStarved
84 Записывает в Other.NumFramesStarved значение 0
86 Записывает в VoipSynthComponent значение Other.VoipSynthComponent
87 Записывает в Other.VoipSynthComponent значение nullptr
89 Записывает в VoiceDecoder значение MoveTemp(Other.VoiceDecoder)
90 Записывает в Other.VoiceDecoder значение nullptr
92 Записывает в MaxUncompressedDataSize значение Other.MaxUncompressedDataSize
93 Записывает в Other.MaxUncompressedDataSize значение 0
95 Записывает в MaxUncompressedDataQueueSize значение Other.MaxUncompressedDataQueueSize
96 Записывает в Other.MaxUncompressedDataQueueSize значение 0
98 Записывает в CurrentUncompressedDataQueueSize значение Other.CurrentUncompressedDataQueueSize
99 Записывает в Other.CurrentUncompressedDataQueueSize значение 0
101 Записывает в MicrophoneAmplitude значение Other.MicrophoneAmplitude
102 Записывает в Other.MicrophoneAmplitude значение 0.0f
105 Объявляет — FScopeLock ScopeLock(&Other.QueueLock);
106 Записывает в UncompressedDataQueue значение MoveTemp(Other.UncompressedDataQueue)
```

<a id="sym-559995"></a>

## FRemoteTalkerDataImpl::~FRemoteTalkerDataImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 110 · function

```
FRemoteTalkerDataImpl::~FRemoteTalkerDataImpl()
```

AST · строки 110–115

```
112 Записывает в VoiceDecoder значение nullptr
114 Вызывает Reset()
```

<a id="sym-559996"></a>

## FRemoteTalkerDataImpl::Reset

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 117 · function

```
void FRemoteTalkerDataImpl::Reset()
```

AST · строки 117–156

```
120 Записывает в LastSeen значение MAX_FLT
121 Записывает в NumFramesStarved значение 0
123 Если (UObjectInitialized() && VoipSynthComponent.IsValid())
125   Вызывает VoipSynthComponent->Stop()
127   Объявляет — UAudioComponent* AudioComponent = VoipSynthComponent->GetAudioComponent();
128   Если (AudioComponent && AudioComponent->IsRegistered())
130     Вызывает AudioComponent->UnregisterComponent()
134   Если (UVOIPStatics::IsVOIPTalkerStillAlive(CachedTalkerPtr))
136     Вызывает CachedTalkerPtr->OnTalkingEnd()
139   Записывает в bIsActive значение false
141   Если (VoipSynthComponent->IsRegistered())
143     Вызывает VoipSynthComponent->UnregisterComponent()
146   Записывает в VoipSynthComponent значение nullptr
149 Записывает в CurrentUncompressedDataQueueSize значение 0
150 Записывает в MicrophoneAmplitude значение 0.0f
153 Объявляет — FScopeLock ScopeLock(&QueueLock);
154 Вызывает UncompressedDataQueue.Empty()
```

<a id="sym-559997"></a>

## FRemoteTalkerDataImpl::Cleanup

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 158 · function

```
void FRemoteTalkerDataImpl::Cleanup()
```

AST · строки 158–167

```
160 Если (VoipSynthComponent.IsValid())
162   Вызывает VoipSynthComponent->Stop()
163   Записывает в bIsActive значение false
166 Записывает в VoipSynthComponent значение nullptr
```

<a id="sym-559998"></a>

## FVoiceEngineImpl::FVoiceEngineImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 169 · function

```
FVoiceEngineImpl::FVoiceEngineImpl()
```

AST · строки 169–181

```
170 Инициализирует — : OnlineInstanceName(NAME_None) , VoiceCapture(nullptr) , VoiceEncoder(nullptr) , OwningUserIndex(INVALID_INDEX) , UncompressedBytesAvailable(0) , CompressedBytesAvailable(0) , AvailableVoiceResult(EVoiceCaptureState::UnInitialized) , bPendingFinalCapture(false) , bIsCapturing(false) , SerializeHelper(nullptr)
180 Пустое тело функции.
```

<a id="sym-559999"></a>

## FVoiceEngineImpl::FVoiceEngineImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 183 · function

```
FVoiceEngineImpl::FVoiceEngineImpl(IOnlineSubsystem * InSubsystem)
```

AST · строки 183–201

```
183 Инициализирует — : OnlineInstanceName(NAME_None), VoiceCapture(nullptr), VoiceEncoder(nullptr), OwningUserIndex(INVALID_INDEX), UncompressedBytesAvailable(0), CompressedBytesAvailable(0), AvailableVoiceResult(EVoiceCaptureState::UnInitialized), bPendingFinalCapture(false), bIsCapturing(false), SerializeHelper(nullptr)
195 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.AddRaw(this, &FVoiceEngineImpl::OnPostLoadMap)
197 Если (InSubsystem)
199   Записывает в OnlineInstanceName значение InSubsystem->GetInstanceName()
```

<a id="sym-560000"></a>

## FVoiceEngineImpl::~FVoiceEngineImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 203 · function

```
FVoiceEngineImpl::~FVoiceEngineImpl()
```

AST · строки 203–217

```
205 Если (bIsCapturing)
207   Вызывает VoiceCapture->Stop()
210 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.RemoveAll(this)
212 Записывает в VoiceCapture значение nullptr
213 Записывает в VoiceEncoder значение nullptr
215 Операция — delete SerializeHelper
```

