# Записи 1359001–1360000

[По модулям](README.md) · [Предыдущий том](symbols-1359.md) · [Следующий том](symbols-1361.md)

<a id="sym-1359001"></a>

## UEngine::FindFirstLocalPlayerFromPlatformUserId

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14502 · function

```
ULocalPlayer * UEngine::FindFirstLocalPlayerFromPlatformUserId(FPlatformUserId PlatformUserId) const
```

AST · строки 14502–14522

```
14504 Цикл — for (auto It = WorldList.CreateConstIterator(); It; ++It)
14506   Объявляет — const FWorldContext& Context = *It;
14507   Если (Context.World() && Context.OwningGameInstance && (Context.WorldType == EWorldType::Game || Context.WorldType == EWorldType::PIE))
14509     Объявляет — const TArray<class ULocalPlayer*>& LocalPlayers = Context.OwningGameInstance->GetLocalPlayers();
14511     Перебор — for (ULocalPlayer* LocalPlayer : LocalPlayers)
14513       Если (LocalPlayer && (!PlatformUserId.IsValid() || LocalPlayer->GetPlatformUserId() == PlatformUserId))
14515         Возвращает LocalPlayer
14521 Возвращает nullptr
```

<a id="sym-1359002"></a>

## UEngine::GetLocalPlayerFromPlatformUserId

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14524 · function

```
ULocalPlayer * UEngine::GetLocalPlayerFromPlatformUserId(UWorld * InWorld,const FPlatformUserId PlatformUserId) const
```

AST · строки 14524–14535

```
14526 Перебор — for (ULocalPlayer* const Player : GetGamePlayers(InWorld))
14528   Если (Player && Player->GetPlatformUserId() == PlatformUserId)
14530     Возвращает Player
14534 Возвращает nullptr
```

<a id="sym-1359003"></a>

## UEngine::GetNumGamePlayers

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14537 · function

```
int32 UEngine::GetNumGamePlayers(UWorld * InWorld)
```

AST · строки 14537–14540

```
14539 Возвращает GetGamePlayers(InWorld).Num()
```

<a id="sym-1359004"></a>

## UEngine::GetNumGamePlayers

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14542 · function

```
int32 UEngine::GetNumGamePlayers(const UGameViewportClient * InViewport)
```

AST · строки 14542–14545

```
14544 Возвращает GetGamePlayers(InViewport).Num()
```

<a id="sym-1359005"></a>

## UEngine::GetGamePlayer

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14547 · function

```
ULocalPlayer * UEngine::GetGamePlayer(UWorld * InWorld,int32 InPlayer)
```

AST · строки 14547–14552

```
14549 Объявляет — const TArray<class ULocalPlayer*>& PlayerList = GetGamePlayers(InWorld);
14550 Вызывает check( InPlayer < PlayerList.Num() )
14551 Возвращает PlayerList[ InPlayer ]
```

<a id="sym-1359006"></a>

## UEngine::GetGamePlayer

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14554 · function

```
ULocalPlayer * UEngine::GetGamePlayer(const UGameViewportClient * InViewport,int32 InPlayer)
```

AST · строки 14554–14559

```
14556 Объявляет — const TArray<class ULocalPlayer*>& PlayerList = GetGamePlayers(InViewport);
14557 Вызывает check( InPlayer < PlayerList.Num() )
14558 Возвращает PlayerList[ InPlayer ]
```

<a id="sym-1359007"></a>

## UEngine::GetFirstGamePlayer

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14561 · function

```
ULocalPlayer * UEngine::GetFirstGamePlayer(UWorld * InWorld)
```

AST · строки 14561–14565

```
14563 Объявляет — const TArray<class ULocalPlayer*>& PlayerList = GetGamePlayers(InWorld);
14564 Возвращает PlayerList.Num() != 0 ? PlayerList[0] : NULL
```

<a id="sym-1359008"></a>

## UEngine::GetFirstGamePlayer

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14567 · function

```
ULocalPlayer * UEngine::GetFirstGamePlayer(UPendingNetGame * PendingNetGame)
```

AST · строки 14567–14577

```
14569 Цикл — for (auto It = WorldList.CreateConstIterator(); It; ++It)
14571   Если (It->PendingNetGame == PendingNetGame)
14573     Возвращает ( It->OwningGameInstance != NULL ) ? It->OwningGameInstance->GetFirstGamePlayer() : NULL
14576 Возвращает NULL
```

<a id="sym-1359009"></a>

## UEngine::GetFirstGamePlayer

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14579 · function

```
ULocalPlayer * UEngine::GetFirstGamePlayer(const UGameViewportClient * InViewport)
```

AST · строки 14579–14589

```
14581 Цикл — for (auto It = WorldList.CreateConstIterator(); It; ++It)
14583   Если (It->GameViewport == InViewport)
14585     Возвращает ( It->OwningGameInstance != NULL ) ? It->OwningGameInstance->GetFirstGamePlayer() : NULL
14588 Возвращает NULL
```

<a id="sym-1359010"></a>

## UEngine::GetDebugLocalPlayer

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14591 · function

```
ULocalPlayer * UEngine::GetDebugLocalPlayer()
```

AST · строки 14591–14606

```
14593 Цикл — for (auto It = WorldList.CreateConstIterator(); It; ++It)
14595   Если (It->WorldType == EWorldType::GameRPC)
14597     Переходит к следующей итерации — continue;
14600   Если (It->OwningGameInstance != NULL && It->OwningGameInstance->GetFirstGamePlayer() != NULL )
14602     Возвращает It->OwningGameInstance->GetFirstGamePlayer()
14605 Возвращает NULL
```

<a id="sym-1359011"></a>

## FCDODump::ObjectString

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14612 · function

```
FString FCDODump::ObjectString(UObject * Object)
```

AST · строки 14612–14624

```
14614 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
14616 Объявляет — FStringOutputDevice Archive;
14617 Объявляет — const FExportObjectInnerContext Context;
14618 Вызывает UExporter::ExportToOutputDevice(&Context, Object, NULL, Archive, TEXT("copy"), 0, PPF_Copy | PPF_DebugDump, false)
14619 Вызывает Archive.Log(TEXT("\r\n\r\n"))
14621 Объявляет — FString ExportedText;
14622 Записывает в ExportedText значение Archive
14623 Возвращает ExportedText
```

<a id="sym-1359012"></a>

## FCDODump::Exec_Dev

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14627 · function

```
bool FCDODump::Exec_Dev(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 14627–14652

```
14629 Если (FParse::Command(&Cmd,TEXT("CDODump")))
14631   Объявляет — FString All;
14632   Объявляет — TArray<UClass*> Classes;
14633   Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
14635     Объявляет — UClass* Cls = *ClassIt;
14636     Если (!Cls->IsChildOf(UClass::StaticClass()) && (Cls != UObject::StaticClass()) && (Cls->GetName() != TEXT("World")) && (Cls->GetName() != TEXT("Level")))
14638       Вызывает Classes.Add(Cls)
14641   Вызывает Classes.Sort()
14643   Цикл — for (int32 Index = 0; Index < Classes.Num(); Index++)
14645     Обновляет All операцией += с ObjectString(Classes[Index]->GetDefaultObject())
14647   Объявляет — FString Filename = FPaths::ProjectSavedDir() / TEXT("CDO.txt");
14648   Вызывает verify(FFileHelper::SaveStringToFile(All, *Filename))
14649   Возвращает true
14651 Возвращает false
```

<a id="sym-1359013"></a>

## UEngine::ShutdownWorldNetDriver

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14656 · function

```
void UEngine::ShutdownWorldNetDriver(UWorld * World)
```

AST · строки 14656–14689

```
14658 Если (World)
14664   Объявляет — UNetDriver* NetDriver = World->GetNetDriver();
14665   Если (NetDriver)
14667     Вызывает UE_LOGF(LogNet, Log, "World NetDriver shutdown %ls [%ls]", *NetDriver->GetName(), *NetDriver->NetDriverName.ToString())
14668     Вызывает World->SetNetDriver(NULL)
14669     Вызывает DestroyNamedNetDriver(World, NetDriver->NetDriverName)
14673   Вызывает World->DestroyDemoNetDriver()
14676   Объявляет — FWorldContext &Context = GEngine->GetWorldContextFromWorldChecked(World);
14678   Цикл — for (int32 Index = 0; Index < Context.ActiveNetDrivers.Num(); Index++)
14680     Записывает в NetDriver значение Context.ActiveNetDrivers[Index].NetDriver
14681     Если (NetDriver && NetDriver->GetWorld() == World && !NetDriver->GetPendingDestruction())
14683       Вызывает UE_LOGF(LogNet, Log, "World NetDriver shutdown %ls [%ls]", *NetDriver->GetName(), *NetDriver->NetDriverName.ToString())
14684       Вызывает DestroyNamedNetDriver(World, NetDriver->NetDriverName)
14685       Операция — Index--
```

<a id="sym-1359014"></a>

## UEngine::ShutdownAllNetDrivers

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14691 · function

```
void UEngine::ShutdownAllNetDrivers()
```

AST · строки 14691–14717

```
14693 Цикл — for (auto It = WorldList.CreateIterator(); It; ++It)
14695   Объявляет — TArray<FNamedNetDriver> & ActiveNetDrivers = It->ActiveNetDrivers;
14697   Цикл — for (int32 Index = 0; Index < ActiveNetDrivers.Num(); Index++)
14699     Объявляет — FNamedNetDriver& NamedNetDriver = ActiveNetDrivers[Index];
14700     Объявляет — UNetDriver* NetDriver = NamedNetDriver.NetDriver;
14701     Если (NetDriver)
14703       Вызывает UE_LOGF(LogNet, Log, "World NetDriver shutdown %ls [%ls]", *NetDriver->GetName(), *NetDriver->NetDriverName.ToString())
14704       Объявляет — UWorld * World = NetDriver->GetWorld();
14705       Если (World)
14707         Вызывает World->SetNetDriver(NULL)
14709       Вызывает NetDriver->SetWorld(NULL)
14710       Вызывает DestroyNamedNetDriver(It->World(), NetDriver->NetDriverName)
14711       Операция — Index--
14715   Вызывает ActiveNetDrivers.Empty()
```

<a id="sym-1359015"></a>

## FindNamedNetDriver_Local

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14719 · function

```
UNetDriver * FindNamedNetDriver_Local(const TArray<FNamedNetDriver> & ActiveNetDrivers,FName NetDriverName)
```

AST · строки 14719–14731

```
14721 Цикл — for (int32 Index = 0; Index < ActiveNetDrivers.Num(); Index++)
14723   Объявляет — const FNamedNetDriver& NamedNetDriver = ActiveNetDrivers[Index];
14724   Объявляет — UNetDriver* NetDriver = NamedNetDriver.NetDriver;
14725   Если (NetDriver && NetDriver->NetDriverName == NetDriverName)
14727     Возвращает NetDriver
14730 Возвращает NULL
```

<a id="sym-1359016"></a>

## UEngine::FindNamedNetDriver

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14733 · function

```
UNetDriver * UEngine::FindNamedNetDriver(const UWorld * InWorld,FName NetDriverName)
```

AST · строки 14733–14746

```
14735 Ветка препроцессора — #if WITH_EDITOR
14736   Объявляет — const FWorldContext* WorldContext = GetWorldContextFromWorld(InWorld);
14737   Если (WorldContext)
14739     Возвращает FindNamedNetDriver_Local(WorldContext->ActiveNetDrivers, NetDriverName)
14742   Возвращает nullptr
14743   Ветка препроцессора — #else
14744     Возвращает FindNamedNetDriver_Local(GetWorldContextFromWorldChecked(InWorld).ActiveNetDrivers, NetDriverName)
```

<a id="sym-1359017"></a>

## UEngine::FindNamedNetDriver

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14748 · function

```
UNetDriver * UEngine::FindNamedNetDriver(const UPendingNetGame * InPendingNetGame,FName NetDriverName)
```

AST · строки 14748–14751

```
14750 Возвращает FindNamedNetDriver_Local(GetWorldContextFromPendingNetGameChecked(InPendingNetGame).ActiveNetDrivers, NetDriverName)
```

<a id="sym-1359018"></a>

## UEngine::GetIrisNetDriverConfig

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14753 · function

```
const FIrisNetDriverConfig * UEngine::GetIrisNetDriverConfig(FName InNetDriverDefinition,FName InNetDriverName) const
```

AST · строки 14753–14796

```
14755 Объявляет — const FIrisNetDriverConfig* IrisConfig = nullptr;
14768 Если (IrisConfig == nullptr)
14770   Записывает в IrisConfig значение IrisNetDriverConfigs.FindByPredicate([InNetDriverName](const FIrisNetDriverConfig& Config) { return Config.NetDriverName.IsNone() ? false : Config.NetDriverName == InNetDriverName; })
14777 Если (IrisConfig == nullptr)
14779   Объявляет — const FString TempNetDriverName = InNetDriverName.ToString();
14780   Записывает в IrisConfig значение IrisNetDriverConfigs.FindByPredicate([TempNetDriverName](const FIrisNetDriverConfig& Config) { return Config.NetDriverWildcardName.IsEmpty() ? false : TempNetDriverName.MatchesWildcard(Config.NetDriverWildcardName); })
14787 Если (IrisConfig == nullptr)
14789   Записывает в IrisConfig значение IrisNetDriverConfigs.FindByPredicate([InNetDriverDefinition](const FIrisNetDriverConfig& Config) { return Config.NetDriverDefinition.IsNone() ? false : Config.NetDriverDefinition == InNetDriverDefinition; })
14795 Возвращает IrisConfig
```

<a id="sym-1359019"></a>

## UEngine::GetIrisNetDriverConfig::__anond22f5df52e02

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14771 · function

```
UEngine::GetIrisNetDriverConfig::__anond22f5df52e02(const FIrisNetDriverConfig& Config)
```

Лямбда AST · строки 14771–14773

```
14770 Захват лямбды — [InNetDriverName]
14772 Возвращает Config.NetDriverName.IsNone() ? false : Config.NetDriverName == InNetDriverName
```

<a id="sym-1359020"></a>

## UEngine::GetIrisNetDriverConfig::__anond22f5df52f02

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14781 · function

```
UEngine::GetIrisNetDriverConfig::__anond22f5df52f02(const FIrisNetDriverConfig& Config)
```

Лямбда AST · строки 14781–14783

```
14780 Захват лямбды — [TempNetDriverName]
14782 Возвращает Config.NetDriverWildcardName.IsEmpty() ? false : TempNetDriverName.MatchesWildcard(Config.NetDriverWildcardName)
```

<a id="sym-1359021"></a>

## UEngine::GetIrisNetDriverConfig::__anond22f5df53002

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14790 · function

```
UEngine::GetIrisNetDriverConfig::__anond22f5df53002(const FIrisNetDriverConfig& Config)
```

Лямбда AST · строки 14790–14792

```
14789 Захват лямбды — [InNetDriverDefinition]
14791 Возвращает Config.NetDriverDefinition.IsNone() ? false : Config.NetDriverDefinition == InNetDriverDefinition
```

<a id="sym-1359022"></a>

## UEngine::WillNetDriverUseIris

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14798 · function

```
bool UEngine::WillNetDriverUseIris(const FWorldContext & Context,FName InNetDriverDefinition,FName InNetDriverName) const
```

AST · строки 14798–14887

```
14800 Объявляет — const FIrisNetDriverConfig* IrisConfig = GetIrisNetDriverConfig(InNetDriverDefinition, InNetDriverName);
14802 Объявляет — const bool bConfigCanUseIris = IrisConfig && IrisConfig->bCanUseIris;
14803 Объявляет — const bool bIsEngineDefaultIris = UE::Net::ShouldUseIrisReplication();
14806 Объявляет — bool bUseIrisRepSystem = bConfigCanUseIris && bIsEngineDefaultIris;
14808 Если (IrisConfig)
14810   Если (IrisConfig->PreferredReplicationSystem == EReplicationSystem::Iris)
14813     Вызывает UE_CLOGF(!bConfigCanUseIris, LogNet, Log, "NetDriver %ls (NetDefinition %ls) is configured to prefer the Iris replication system, but bCanUseIris is false.", *InNetDriverName.ToString(), *InNetDriverDefinition.ToString())
14814     Записывает в bUseIrisRepSystem значение bConfigCanUseIris
14816   Иначе
14816     Если (IrisConfig->PreferredReplicationSystem == EReplicationSystem::Generic)
14819       Записывает в bUseIrisRepSystem значение false
14823 Если (UGameInstance* ContextGameInstance = Context.OwningGameInstance)
14825   Объявляет — EReplicationSystem GameInstanceDesiredRepSystem = ContextGameInstance->GetDesiredReplicationSystem(InNetDriverDefinition);
14828   Если (GameInstanceDesiredRepSystem == EReplicationSystem::Generic)
14830     Вызывает UE_CLOGF(bUseIrisRepSystem, LogNet, Log, "GameInstance %ls is forcing NetDriver %ls (NetDefinition %ls) to use the Generic replication system.", *GetNameSafe(ContextGameInstance), *InNetDriverName.ToString(), *InNetDriverDefinition.ToString())
14831     Записывает в bUseIrisRepSystem значение false
14834   Иначе
14834     Если (GameInstanceDesiredRepSystem == EReplicationSystem::Iris)
14836       Вызывает UE_CLOGF(!bUseIrisRepSystem && bConfigCanUseIris, LogNet, Log, "GameInstance %ls is forcing NetDriver %ls (NetDefinition %ls) to use the Iris replication system.", *GetNameSafe(ContextGameInstance), *InNetDriverName.ToString(), *InNetDriverDefinition.ToString())
14839       Записывает в bUseIrisRepSystem значение bConfigCanUseIris
14842   Ветка препроцессора — #if WITH_EDITOR
14844     Если (Context.WorldType == EWorldType::PIE && !Context.RunAsDedicated && InNetDriverDefinition == NAME_GameNetDriver)
14846       Если (FWorldContext* ServerPIEContext = GEngine->GetWorldContextFromPIEInstance(0))
14848         Если (ServerPIEContext->RunAsDedicated)
14850           Перебор — for (const FNamedNetDriver& PieNetDriver : ServerPIEContext->ActiveNetDrivers)
14852             Если (PieNetDriver.NetDriverDef->DefName == NAME_GameNetDriver)
14854               Записывает в bUseIrisRepSystem значение PieNetDriver.NetDriver->IsUsingIrisReplication()
14855               Выходит из ближайшего цикла или switch — break;
14865 Объявляет — const EReplicationSystem CmdlineRequest = UE::Net::GetUseIrisReplicationCmdlineValue();
14866 Если (CmdlineRequest == EReplicationSystem::Iris)
14868   Вызывает UE_CLOGF(!bUseIrisRepSystem && bConfigCanUseIris, LogNet, Log, "Cmdline -UseIrisReplication=1 is forcing NetDriver %ls (NetDefinition %ls) to use the Iris replication system.", *InNetDriverName.ToString(), *InNetDriverDefinition.ToString())
14869   Записывает в bUseIrisRepSystem значение bConfigCanUseIris
14871 Иначе
14871   Если (CmdlineRequest == EReplicationSystem::Generic)
14873     Вызывает UE_CLOGF(bUseIrisRepSystem, LogNet, Log, "Cmdline -UseIrisReplication=0 is forcing NetDriver %ls (NetDefinition %ls) to use the Generic replication system.", *InNetDriverName.ToString(), *InNetDriverDefinition.ToString())
14874     Записывает в bUseIrisRepSystem значение false
14878 Если (bUseIrisRepSystem)
14880   Если (!ensureMsgf(FModuleManager::Get().IsModuleLoaded("IrisCore"), TEXT("%s is not using Iris because the IrisCore module isn't loaded. Check whether the Iris plugin is enabled."), *InNetDriverName.ToString()))
14882     Возвращает false
14886 Возвращает bUseIrisRepSystem
```

<a id="sym-1359023"></a>

## UEngine::WillNetDriverUseParallelNetConnectionTick

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14889 · function

```
bool UEngine::WillNetDriverUseParallelNetConnectionTick(const FWorldContext & Context,const FName InNetDriverDefinition,const FName InNetDriverName) const
```

AST · строки 14889–14894

```
14891 Объявляет — const FIrisNetDriverConfig* IrisConfig = GetIrisNetDriverConfig(InNetDriverDefinition, InNetDriverName);
14892 Объявляет — const bool bWithParallelNetTick = IrisConfig ? IrisConfig->bCanUseParallelNetConnectionTick : false;
14893 Возвращает bWithParallelNetTick
```

<a id="sym-1359024"></a>

## UE::Private::CreateNetDriver_Local

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14898 · function

```
UNetDriver * UE::Private::CreateNetDriver_Local(UEngine * Engine,FWorldContext & Context,FName NetDriverDefinition,FName InNetDriverName)
```

AST с фрагментами · строки 14898–15058

```
14900 Объявляет — UNetDriver* ReturnVal = nullptr;
14901 Объявляет — FNetDriverDefinition* Definition = nullptr;
14902 Объявляет — auto FindNetDriverDefPred = [NetDriverDefinition](const FNetDriverDefinition& CurDef) { return CurDef.DefName == NetDriverDefinition; };
14908 Ветка препроцессора — #if !UE_BUILD_SHIPPING
14934   Объявляет — static TArray<FNetDriverDefinition> NetDriverOverrides = TArray<FNetDriverDefinition>();
14935   Объявляет — FString OverrideCmdLine;
14937   Если (NetDriverOverrides.Num() == 0 && FParse::Value(FCommandLine::Get(), TEXT("NetDriverOverrides="), OverrideCmdLine))
14939     Объявляет — TArray<FString> OverrideEntries;
14940     Вызывает OverrideCmdLine.ParseIntoArray(OverrideEntries, TEXT(";"), false)
14942     Вызывает UE_LOGF(LogNet, Log, "NetDriverOverrides:")
14944     Перебор — for (FString& CurOverrideEntry : OverrideEntries)
14946       Объявляет — TArray<FString> CurEntryParms;
14947       Вызывает CurOverrideEntry.ParseIntoArray(CurEntryParms, TEXT(","), false)
14949       Если (CurEntryParms.Num() == 0)
14951         Переходит к следующей итерации — continue;
14955       Объявляет — FString TargetDefName = (CurEntryParms.Num() > 1 ? CurEntryParms[0] : FName(NAME_GameNetDriver).ToString());
14956       Объявляет — FString OverrideClass = (CurEntryParms.Num() > 1 ? CurEntryParms[1] : CurEntryParms[0]);
14957       Объявляет — FString OverrideFallback;
14958       Объявляет — auto FindTargetDefPred = [TargetDefName](const FNetDriverDefinition& CurDef) { return CurDef.DefName == *TargetDefName; };
14964       Если (CurEntryParms.Num() > 2)
14966         Записывает в OverrideFallback значение CurEntryParms[2]
14968       Иначе
14968         Если (FNetDriverDefinition* FallbackDef = Engine->NetDriverDefinitions.FindByPredicate(FindTargetDefPred))
14970           Записывает в OverrideFallback значение FallbackDef->DriverClassNameFallback.ToString()
14972         Иначе
14974           Записывает в OverrideFallback значение TEXT("/Script/OnlineSubsystemUtils.IpNetDriver")
14977       Если (TargetDefName.Len() == 0 || OverrideClass.Len() == 0 || OverrideFallback.Len() == 0)
14979         Переходит к следующей итерации — continue;
14983       Если (!NetDriverOverrides.ContainsByPredicate(FindTargetDefPred))
14985         Объявляет — FNetDriverDefinition NewDef;
14987         Записывает в NewDef.DefName значение *TargetDefName
14988         Записывает в NewDef.DriverClassName значение FName(*OverrideClass)
14989         Записывает в NewDef.DriverClassNameFallback значение FName(*OverrideFallback)
14991         Вызывает NetDriverOverrides.Add(NewDef)
14993         Вызывает UE_LOGF(LogNet, Log, "- DefName: %ls, DriverClassName: %ls, DriverClassNameFallback: %ls", *TargetDefName, *OverrideClass, *OverrideFallback)
15000   Записывает в Definition значение NetDriverOverrides.FindByPredicate(FindNetDriverDefPred)
15002   Если (Definition != nullptr)
15004     Вызывает UE_LOGF(LogNet, Log, "Overriding NetDriver '%ls' with class: %ls", *NetDriverDefinition.ToString(), *Definition->DriverClassName.ToString())
15007   Фрагмент с неоднозначным синтаксисом — else
15010 Записывает в Definition значение Engine->NetDriverDefinitions.FindByPredicate(FindNetDriverDefPred)
15013 Если (Definition != nullptr)
15015   Объявляет — const FString RedirectedDriverClassName = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Class, FCoreRedirectObjectName(Definition->DriverClassName.ToString())).ToString();
15017   Объявляет — UClass* NetDriverClass = StaticLoadClass(UNetDriver::StaticClass(), nullptr, *RedirectedDriverClassName, nullptr, LOAD_Quiet);
15020   Если (NetDriverClass == nullptr || !NetDriverClass->GetDefaultObject<UNetDriver>()->IsAvailable())
15022     Записывает в NetDriverClass значение StaticLoadClass(UNetDriver::StaticClass(), nullptr, *Definition->DriverClassNameFallback.ToString(), nullptr, LOAD_None)
15026   Если (NetDriverClass != nullptr)
15028     Записывает в ReturnVal значение NewObject<UNetDriver>(GetTransientPackage(), NetDriverClass)
15030     Вызывает check(ReturnVal != nullptr)
15032     Объявляет — const FName DriverName = InNetDriverName.IsNone() ? ReturnVal->GetFName() : InNetDriverName;
15033     Объявляет — const bool bInitializeWithIris = Engine->WillNetDriverUseIris(Context, NetDriverDefinition, DriverName);
15034     Объявляет — const bool bUseParallelNetConnectionTick = Engine->WillNetDriverUseParallelNetConnectionTick(Context, NetDriverDefinition, DriverName);
15036     Если (bInitializeWithIris)
15038       Вызывает UE::Net::FNetObjectFactoryRegistry::SetFactoryRegistrationAllowed(false)
15041     Вызывает ReturnVal->SetNetDriverName(DriverName)
15042     Вызывает ReturnVal->SetNetDriverDefinition(NetDriverDefinition)
15043     Вызывает ReturnVal->PostCreation(bInitializeWithIris, bUseParallelNetConnectionTick)
15045     Операция — new(Context.ActiveNetDrivers) FNamedNetDriver(ReturnVal, Definition)
15047     Вызывает FWorldDelegates::OnNetDriverCreated.Broadcast(Context.World(), ReturnVal)
15052 Если (ReturnVal == nullptr)
15054   Вызывает UE_LOGF(LogNet, Log, "CreateNamedNetDriver failed to create driver from definition %ls", *NetDriverDefinition.ToString())
15057 Возвращает ReturnVal
```

<a id="sym-1359025"></a>

## UE::Private::CreateNetDriver_Local::__anond22f5df53102

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14904 · function

```
UE::Private::CreateNetDriver_Local::__anond22f5df53102(const FNetDriverDefinition& CurDef)
```

Лямбда AST · строки 14904–14906

```
14903 Захват лямбды — [NetDriverDefinition]
14905 Возвращает CurDef.DefName == NetDriverDefinition
```

<a id="sym-1359026"></a>

## UE::Private::CreateNetDriver_Local::__anond22f5df53202

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 14960 · function

```
UE::Private::CreateNetDriver_Local::__anond22f5df53202(const FNetDriverDefinition& CurDef)
```

Лямбда AST · строки 14960–14962

```
14959 Захват лямбды — [TargetDefName]
14961 Возвращает CurDef.DefName == *TargetDefName
```

<a id="sym-1359027"></a>

## UE::Private::CreateNamedNetDriver_Local

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15060 · function

```
bool UE::Private::CreateNamedNetDriver_Local(UEngine * Engine,FWorldContext & Context,FName NetDriverName,FName NetDriverDefinition)
```

AST · строки 15060–15082

```
15062 Объявляет — UNetDriver* NetDriver = FindNamedNetDriver_Local(Context.ActiveNetDrivers, NetDriverName);
15063 Если (NetDriver == nullptr)
15065   Записывает в NetDriver значение CreateNetDriver_Local(Engine, Context, NetDriverDefinition, NetDriverName)
15066   Если (NetDriver)
15068     Возвращает true
15072 Если (NetDriver)
15074   Вызывает UE_LOGF(LogNet, Log, "CreateNamedNetDriver %ls already exists as %ls", *NetDriverName.ToString(), *NetDriver->GetName())
15076 Иначе
15078   Вызывает UE_LOGF(LogNet, Log, "CreateNamedNetDriver failed to create driver %ls from definition %ls", *NetDriverName.ToString(), *NetDriverDefinition.ToString())
15081 Возвращает false
```

<a id="sym-1359028"></a>

## UE::Private::DestroyNamedNetDriver_Local

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15084 · function

```
void UE::Private::DestroyNamedNetDriver_Local(FWorldContext & Context,FName NetDriverName)
```

AST · строки 15084–15137

```
15086 Цикл — for (int32 Index = 0; Index < Context.ActiveNetDrivers.Num(); Index++)
15088   Объявляет — FNamedNetDriver& NamedNetDriver = Context.ActiveNetDrivers[Index];
15089   Объявляет — UNetDriver* NetDriver = NamedNetDriver.NetDriver;
15091   Если (NetDriver && NetDriver->NetDriverName == NetDriverName)
15094     Если (NetDriver && NetDriver->IsInTick())
15096       Вызывает NetDriver->RequestNetDriverDestruction()
15097       Переходит к следующей итерации — continue;
15100     Вызывает UE_LOGF(LogNet, Log, "DestroyNamedNetDriver: %ls ", *NetDriver->GetDescription())
15102     Вызывает Context.ActiveNetDrivers.RemoveAtSwap(Index)
15103     Вызывает Context.GarbageObjectsToVerify.Add(NetDriver)
15104     Вызывает NetDriver->SetWorld(NULL)
15105     Вызывает NetDriver->Shutdown()
15106     Вызывает NetDriver->LowLevelDestroy()
15108     Если (UWorld* World = Context.World())
15110       Вызывает World->ClearNetDriver(NetDriver)
15113     Выходит из ближайшего цикла или switch — break;
15117 Объявляет — auto IsAnyNetDriverUsingIris = []() { const TIndirectArray<FWorldContext>& Worlds = GEngine->GetWorldContexts(); for (const FWorldContext& Context : Worlds) { for (const FNamedNetDriver& NetDriver : Context.ActiveNetDrivers) { if (NetDriver.NetDriver && NetDriver.NetDriver->IsUsingIrisReplication()) { return true; } } } return false; };
15133 Если (!IsAnyNetDriverUsingIris())
15135   Вызывает UE::Net::FNetObjectFactoryRegistry::SetFactoryRegistrationAllowed(true)
```

<a id="sym-1359029"></a>

## UE::Private::DestroyNamedNetDriver_Local::__anond22f5df53302

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15118 · function

```
UE::Private::DestroyNamedNetDriver_Local::__anond22f5df53302()
```

Лямбда AST · строки 15118–15131

```
15117 Захват лямбды — []
15119 Объявляет — const TIndirectArray<FWorldContext>& Worlds = GEngine->GetWorldContexts();
15120 Перебор — for (const FWorldContext& Context : Worlds)
15122   Перебор — for (const FNamedNetDriver& NetDriver : Context.ActiveNetDrivers)
15124     Если (NetDriver.NetDriver && NetDriver.NetDriver->IsUsingIrisReplication())
15126       Возвращает true
15130 Возвращает false
```

<a id="sym-1359030"></a>

## UEngine::CreateNetDriver

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15140 · function

```
UNetDriver * UEngine::CreateNetDriver(UWorld * InWorld,FName NetDriverDefinition)
```

AST · строки 15140–15144

```
15142 Вызывает LLM_SCOPE(ELLMTag::Networking)
15143 Возвращает UE::Private::CreateNetDriver_Local(this, GetWorldContextFromWorldChecked(InWorld), NetDriverDefinition, NAME_None)
```

<a id="sym-1359031"></a>

## UEngine::CreateNamedNetDriver

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15146 · function

```
bool UEngine::CreateNamedNetDriver(UWorld * InWorld,FName NetDriverName,FName NetDriverDefinition)
```

AST · строки 15146–15149

```
15148 Возвращает UE::Private::CreateNamedNetDriver_Local(this, GetWorldContextFromWorldChecked(InWorld), NetDriverName, NetDriverDefinition)
```

<a id="sym-1359032"></a>

## UEngine::CreateNamedNetDriver

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15151 · function

```
bool UEngine::CreateNamedNetDriver(UPendingNetGame * PendingNetGame,FName NetDriverName,FName NetDriverDefinition)
```

AST · строки 15151–15154

```
15153 Возвращает UE::Private::CreateNamedNetDriver_Local(this, GetWorldContextFromPendingNetGameChecked(PendingNetGame), NetDriverName, NetDriverDefinition)
```

<a id="sym-1359033"></a>

## UEngine::DestroyNamedNetDriver

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15156 · function

```
void UEngine::DestroyNamedNetDriver(UWorld * InWorld,FName NetDriverName)
```

AST · строки 15156–15159

```
15158 Вызывает UE::Private::DestroyNamedNetDriver_Local(GetWorldContextFromWorldChecked(InWorld), NetDriverName)
```

<a id="sym-1359034"></a>

## UEngine::DestroyNamedNetDriver

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15161 · function

```
void UEngine::DestroyNamedNetDriver(UPendingNetGame * PendingNetGame,FName NetDriverName)
```

AST · строки 15161–15164

```
15163 Вызывает UE::Private::DestroyNamedNetDriver_Local(GetWorldContextFromPendingNetGameChecked(PendingNetGame), NetDriverName)
```

<a id="sym-1359035"></a>

## UEngine::GetNetMode

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15166 · function

```
ENetMode UEngine::GetNetMode(const UWorld * World) const
```

AST · строки 15166–15174

```
15168 Если (World)
15170   Возвращает World->GetNetMode()
15173 Возвращает NM_Standalone
```

<a id="sym-1359036"></a>

## CallHandleDisconnectForFailure

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15176 · function

```
void CallHandleDisconnectForFailure(UWorld * InWorld,UNetDriver * NetDriver)
```

AST · строки 15176–15207

```
15181 Вызывает FGameDelegates::Get().GetHandleDisconnectDelegate().Broadcast(InWorld, NetDriver)
15184 Если (InWorld)
15186   Если (InWorld->GetGameInstance() != nullptr && InWorld->GetGameInstance()->GetOnlineSession() != nullptr)
15188     Вызывает InWorld->GetGameInstance()->GetOnlineSession()->HandleDisconnect(InWorld, NetDriver)
15191 Иначе
15191   Если (NetDriver && NetDriver->NetDriverName == NAME_PendingNetDriver)
15194     Объявляет — FWorldContext &Context = GEngine->GetWorldContextFromPendingNetGameNetDriverChecked(NetDriver);
15195     Вызывает check(Context.OwningGameInstance != NULL && Context.OwningGameInstance->GetFirstGamePlayer() != NULL)
15197     Если ( Context.OwningGameInstance->GetOnlineSession() != nullptr )
15199       Вызывает Context.OwningGameInstance->GetOnlineSession()->HandleDisconnect(Context.World(), NetDriver)
15202   Иначе
15205     Вызывает UE_LOGF(LogNet, Error, "CallHandleDisconnectForFailure called without valid world or netdriver. (NetDriver: %ls", NetDriver ? *NetDriver->GetName() : TEXT("NULL") )
```

<a id="sym-1359037"></a>

## UEngine::HandleTravelFailure

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15209 · function

```
void UEngine::HandleTravelFailure(UWorld * InWorld,ETravelFailure::Type FailureType,const FString & ErrorString)
```

AST · строки 15209–15228

```
15211 Если (InWorld == NULL)
15213   Вызывает UE_LOGF(LogNet, Error, "TravelFailure: %ls, Reason for Failure: '%ls' with a NULL UWorld", ETravelFailure::ToString(FailureType), *ErrorString)
15215 Иначе
15217   Вызывает UE_LOGF(LogNet, Log, "TravelFailure: %ls, Reason for Failure: '%ls'", ETravelFailure::ToString(FailureType), *ErrorString)
15220   Вызывает HandleTravelFailure_NotifyGameInstance(InWorld, FailureType)
15223   Вызывает CancelPending(InWorld)
15226   Вызывает CallHandleDisconnectForFailure(InWorld, InWorld->GetNetDriver())
```

<a id="sym-1359038"></a>

## UEngine::HandleNetworkFailure

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15230 · function

```
void UEngine::HandleNetworkFailure(UWorld * World,UNetDriver * NetDriver,ENetworkFailure::Type FailureType,const FString & ErrorString)
```

AST · строки 15230–15297

```
15232 Объявляет — static double LastTimePrinted = 0.0f;
15233 Если (FPlatformTime::Seconds() - LastTimePrinted > NetErrorLogInterval)
15235   Вызывает UE_LOGF(LogNet, Log, "NetworkFailure: %ls, Error: '%ls'", ENetworkFailure::ToString(FailureType), *ErrorString)
15236   Записывает в LastTimePrinted значение FPlatformTime::Seconds()
15239 Если (!NetDriver)
15241   Завершает вызов без значения
15245 Объявляет — FName NetDriverName = NetDriver->NetDriverName;
15246 Если (NetDriverName == NAME_GameNetDriver || NetDriverName == NAME_PendingNetDriver)
15249   Если (World)
15251     Если (!FindNamedNetDriver(World, NetDriverName))
15254       Завершает вызов без значения
15259   Вызывает HandleNetworkFailure_NotifyGameInstance(World, NetDriver, FailureType)
15261   Объявляет — ENetMode FailureNetMode = NetDriver->GetNetMode();
15262   Объявляет — bool bShouldTravel = true;
15264   Выбор ветви — switch (FailureType)
15266     Ветка ENetworkFailure::FailureReceived
15267       Выходит из ближайшего цикла или switch — break;
15268     Ветка ENetworkFailure::PendingConnectionFailure
15270       Выходит из ближайшего цикла или switch — break;
15271     Ветка ENetworkFailure::ConnectionLost
15273       Записывает в bShouldTravel значение (FailureNetMode == NM_Client)
15274       Выходит из ближайшего цикла или switch — break;
15275     Ветка ENetworkFailure::ConnectionTimeout
15277       Записывает в bShouldTravel значение (FailureNetMode == NM_Client)
15278       Выходит из ближайшего цикла или switch — break;
15279     Ветка ENetworkFailure::NetGuidMismatch
15280     Ветка ENetworkFailure::NetChecksumMismatch
15282       Записывает в bShouldTravel значение (FailureNetMode == NM_Client)
15283       Выходит из ближайшего цикла или switch — break;
15284     Ветка ENetworkFailure::NetDriverAlreadyExists
15285     Ветка ENetworkFailure::NetDriverCreateFailure
15286     Ветка ENetworkFailure::OutdatedClient
15287     Ветка ENetworkFailure::OutdatedServer
15288     Ветка default
15289       Выходит из ближайшего цикла или switch — break;
15292   Если (bShouldTravel)
15294     Вызывает CallHandleDisconnectForFailure(World, NetDriver)
```

<a id="sym-1359039"></a>

## UEngine::HandleNetworkLagStateChanged

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15299 · function

```
void UEngine::HandleNetworkLagStateChanged(UWorld * World,UNetDriver * NetDriver,ENetworkLagState::Type LagType)
```

AST · строки 15299–15302

```
15300 Пустое тело функции.
```

<a id="sym-1359040"></a>

## UEngine::HandleNetworkFailure_NotifyGameInstance

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15304 · function

```
void UEngine::HandleNetworkFailure_NotifyGameInstance(UWorld * World,UNetDriver * NetDriver,ENetworkFailure::Type FailureType)
```

AST · строки 15304–15332

```
15306 Объявляет — bool bIsServer = true;
15308 Если (NetDriver != nullptr)
15310   Записывает в bIsServer значение NetDriver->GetNetMode() != NM_Client
15313 Если (World != nullptr && World->GetGameInstance() != nullptr)
15315   Вызывает World->GetGameInstance()->HandleNetworkError(FailureType, bIsServer)
15317 Иначе
15321   Перебор — for (auto& Context : WorldList)
15323     Если (Context.PendingNetGame != nullptr && Context.PendingNetGame->NetDriver == NetDriver && Context.OwningGameInstance != nullptr)
15328       Вызывает Context.OwningGameInstance->HandleNetworkError(FailureType, bIsServer)
```

<a id="sym-1359041"></a>

## UEngine::HandleTravelFailure_NotifyGameInstance

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15334 · function

```
void UEngine::HandleTravelFailure_NotifyGameInstance(UWorld * World,ETravelFailure::Type FailureType)
```

AST · строки 15334–15340

```
15336 Если (World != nullptr && World->GetGameInstance() != nullptr)
15338   Вызывает World->GetGameInstance()->HandleTravelError(FailureType)
```

<a id="sym-1359042"></a>

## UEngine::SpawnServerActors

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15342 · function

```
void UEngine::SpawnServerActors(UWorld * World)
```

AST · строки 15342–15376

```
15344 Объявляет — TArray<FString> FullServerActors;
15346 Вызывает FullServerActors.Append(ServerActors)
15347 Вызывает FullServerActors.Append(RuntimeServerActors)
15349 Цикл — for( int32 i=0; i < FullServerActors.Num(); i++ )
15351   Объявляет — TCHAR Str[2048];
15352   Объявляет — const TCHAR* Ptr = * FullServerActors[i];
15353   Если ( FParse::Token( Ptr, Str, UE_ARRAY_COUNT(Str), 1 ) )
15355     Вызывает UE_LOGF(LogNet, Log, "Spawning: %ls", Str )
15356     Объявляет — UClass* HelperClass = StaticLoadClass( AActor::StaticClass(), NULL, Str, NULL, LOAD_None, NULL );
15357     Объявляет — AActor* Actor = World->SpawnActor( HelperClass );
15358     Цикл с условием — while( Actor && FParse::Token(Ptr,Str,UE_ARRAY_COUNT(Str),1) )
15360       Объявляет — TCHAR* Value = FCString::Strchr(Str,'=');
15361       Если ( Value )
15363         Записывает в *Value++ значение 0
15364         Цикл — for( TFieldIterator<FProperty> It(Actor->GetClass()); It; ++It )
15366           Если ( FCString::Stricmp(*It->GetName(),Str)==0 && (It->PropertyFlags & CPF_Config) )
15369             Вызывает It->ImportText_InContainer( Value, Actor, Actor, 0 )
```

<a id="sym-1359043"></a>

## UEngine::HandleOpenCommand

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15378 · function

```
bool UEngine::HandleOpenCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST с фрагментами · строки 15378–15412

```
15380 Объявляет — FWorldContext &WorldContext = GetWorldContextFromWorldChecked(InWorld);
15381 Объявляет — FURL TestURL(&WorldContext.LastURL, Cmd, TRAVEL_Absolute);
15382 Если (TestURL.IsLocalInternal())
15385   Если (!MakeSureMapNameIsValid(TestURL.Map))
15387     Вызывает Ar.Logf(TEXT("ERROR: The map '%s' does not exist."), *TestURL.Map)
15388     Возвращает true
15390   Ветка препроцессора — #if WITH_EDITOR
15391     Операция — else { // Next comes a complicated but necessary way of blocking a crash caused by opening a level when playing multiprocess as a client (that's not allowed because of streaming levels) ULevelEditorPlaySettings* PlayInSettings = GetMutableDefault<ULevelEditorPlaySettings>()
15395     Вызывает check(PlayInSettings)
15396     Объявляет — bool bMultiProcess = !([&PlayInSettings] { bool RunUnderOneProcess(false); return (PlayInSettings->GetRunUnderOneProcess(RunUnderOneProcess) && RunUnderOneProcess); }());
15398     Объявляет — const EPlayNetMode PlayNetMode = [&PlayInSettings] { EPlayNetMode NetMode(PIE_Standalone); return (PlayInSettings->GetPlayNetMode(NetMode) ? NetMode : PIE_Standalone); }();
15399     Объявляет — bool bClientMode = PlayNetMode == EPlayNetMode::PIE_Client;
15401     Если (bMultiProcess && bClientMode)
15403       Вызывает UE_LOGF(LogNet, Log, "%ls", TEXT("Opening a map is not allowed in this play mode (client mode + multiprocess)!"))
15404       Возвращает true
15406     Фрагмент с неоднозначным синтаксисом — }
15410 Вызывает SetClientTravel(InWorld, Cmd, TRAVEL_Absolute)
15411 Возвращает true
```

<a id="sym-1359044"></a>

## UEngine::HandleOpenCommand::__anond22f5df53402

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15396 · function

```
UEngine::HandleOpenCommand::__anond22f5df53402
```

Лямбда AST · строки 15396–15396

```
15396 Захват лямбды — [&PlayInSettings]
15396 Объявляет — bool RunUnderOneProcess(false);
15396 Возвращает (PlayInSettings->GetRunUnderOneProcess(RunUnderOneProcess) && RunUnderOneProcess)
```

<a id="sym-1359045"></a>

## UEngine::HandleOpenCommand::__anond22f5df53502

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15398 · function

```
UEngine::HandleOpenCommand::__anond22f5df53502
```

Лямбда AST · строки 15398–15398

```
15398 Захват лямбды — [&PlayInSettings]
15398 Объявляет — EPlayNetMode NetMode(PIE_Standalone);
15398 Возвращает (PlayInSettings->GetPlayNetMode(NetMode) ? NetMode : PIE_Standalone)
```

<a id="sym-1359046"></a>

## UEngine::HandleTravelCommand

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15414 · function

```
bool UEngine::HandleTravelCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 15414–15431

```
15416 Объявляет — FWorldContext &WorldContext = GetWorldContextFromWorldChecked(InWorld);
15417 Объявляет — FURL TestURL(&WorldContext.LastURL, Cmd, TRAVEL_Partial);
15418 Если (TestURL.IsLocalInternal())
15421   Объявляет — bool bMapFound = MakeSureMapNameIsValid(TestURL.Map);
15422   Если (!bMapFound)
15424     Вызывает Ar.Logf(TEXT("ERROR: The map '%s' does not exist."), *TestURL.Map)
15425     Возвращает true
15429 Вызывает SetClientTravel( InWorld, Cmd, TRAVEL_Partial )
15430 Возвращает true
```

<a id="sym-1359047"></a>

## UEngine::HandleStreamMapCommand

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15433 · function

```
bool UEngine::HandleStreamMapCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 15433–15470

```
15435 Объявляет — FWorldContext &WorldContext = GetWorldContextFromWorldChecked(InWorld);
15436 Объявляет — FURL TestURL(&WorldContext.LastURL, Cmd, TRAVEL_Partial);
15437 Если (TestURL.IsLocalInternal())
15440   Если (MakeSureMapNameIsValid(TestURL.Map) && TestURL.Valid)
15442     Перебор — for (const ULevel* const Level : InWorld->GetLevels())
15444       Если (Level->URL.Map == TestURL.Map)
15446         Вызывает Ar.Logf(TEXT("ERROR: The map '%s' is already loaded."), *TestURL.Map)
15447         Возвращает true
15451     Объявляет — TArray<FName> LevelNames;
15452     Вызывает LevelNames.Add(*TestURL.Map)
15454     Объявляет — FWorldContext &Context = GetWorldContextFromWorldChecked(InWorld);
15456     Вызывает PrepareMapChange(Context, LevelNames)
15457     Записывает в Context.bShouldCommitPendingMapChange значение true
15458     Вызывает ConditionalCommitMapChange(Context)
15460   Иначе
15462     Вызывает Ar.Logf(TEXT("ERROR: The map '%s' does not exist."), *TestURL.Map)
15465 Иначе
15467   Вызывает Ar.Logf(TEXT("ERROR: Can only perform streaming load for local URLs."))
15469 Возвращает true
```

<a id="sym-1359048"></a>

## UEngine::HandleServerTravelCommand

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15473 · function

```
bool UEngine::HandleServerTravelCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 15473–15499

```
15475 Если (!InWorld->IsNetMode(NM_Client))
15477   Объявляет — FString URL(Cmd);
15478   Объявляет — FString MapName, Options;
15481   Если (URL.Split(TEXT("?"), &MapName, &Options, ESearchCase::CaseSensitive) == false)
15483     Записывает в MapName значение URL
15486   Если (MakeSureMapNameIsValid(MapName))
15489     Записывает в URL значение (Options.IsEmpty() ? MapName : MapName + TEXT("?") + Options)
15490     Вызывает InWorld->ServerTravel(URL)
15491     Возвращает true
15493   Иначе
15495     Вызывает Ar.Logf(TEXT("ERROR: The map '%s' is either short package name or does not exist."), *MapName)
15498 Возвращает false
```

<a id="sym-1359049"></a>

## UEngine::HandleDisconnectCommand

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15502 · function

```
bool UEngine::HandleDisconnectCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 15502–15510

```
15505 Вызывает check(InWorld)
15506 Вызывает check(GetWorldContextFromWorld(InWorld))
15508 Вызывает HandleDisconnect(InWorld, InWorld->GetNetDriver())
15509 Возвращает true
```

<a id="sym-1359050"></a>

## UEngine::HandleDisconnect

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15512 · function

```
void UEngine::HandleDisconnect(UWorld * InWorld,UNetDriver * NetDriver)
```

AST · строки 15512–15563

```
15515 Вызывает check(InWorld || NetDriver)
15519 Если (FWorldContext* WorldContext = GetWorldContextFromWorld(InWorld))
15522   Вызывает WorldContext->LastURL.RemoveOption( TEXT("Listen") )
15523   Вызывает WorldContext->LastURL.RemoveOption( TEXT("LAN") )
15527   Вызывает SetClientTravel( InWorld, TEXT("?closed"), TRAVEL_Absolute )
15529 Иначе
15529   Если (NetDriver)
15532     Вызывает CancelPending(NetDriver)
15535     Если (InWorld)
15538       Вызывает DestroyNamedNetDriver(InWorld, NetDriver->NetDriverName)
15540     Иначе
15542       Вызывает NetDriver->Shutdown()
15543       Вызывает NetDriver->LowLevelDestroy()
15547       Перебор — for (FWorldContext& PotentialWorldContext : WorldList)
15549         Если (PotentialWorldContext.WorldType == EWorldType::Game)
15551           Объявляет — FURL DefaultURL;
15552           Вызывает DefaultURL.LoadURLConfig(TEXT("DefaultPlayer"), GGameIni)
15553           Объявляет — const UGameMapsSettings* GameMapsSettings = GetDefault<UGameMapsSettings>();
15554           Если (GameMapsSettings)
15556             Записывает в PotentialWorldContext.TravelURL значение FURL(&DefaultURL, *(GameMapsSettings->GetGameDefaultMap() + GameMapsSettings->LocalMapOptions), TRAVEL_Partial).ToString()
15557             Записывает в PotentialWorldContext.TravelType значение TRAVEL_Partial
```

<a id="sym-1359051"></a>

## UEngine::HandleReconnectCommand

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15565 · function

```
bool UEngine::HandleReconnectCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 15565–15573

```
15567 Объявляет — FWorldContext &WorldContext = GetWorldContextFromWorldChecked(InWorld);
15568 Если (WorldContext.LastRemoteURL.Valid && WorldContext.LastRemoteURL.Host != TEXT(""))
15570   Вызывает SetClientTravel(InWorld, *WorldContext.LastRemoteURL.ToString(), TRAVEL_Absolute)
15572 Возвращает true
```

<a id="sym-1359052"></a>

## UEngine::MakeSureMapNameIsValid

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15575 · function

```
bool UEngine::MakeSureMapNameIsValid(FString & InOutMapName)
```

AST · строки 15575–15607

```
15577 Объявляет — const FString TestMapName = UWorld::RemovePIEPrefix(InOutMapName);
15581 Объявляет — bool bIsValid = !FPackageName::IsShortPackageName(TestMapName);
15582 Если (bIsValid)
15586   Записывает в bIsValid значение (FindObjectFast<UPackage>(nullptr, FName(*TestMapName)) != nullptr) || FPackageName::DoesPackageExist(TestMapName)
15590   Если (bIsValid && !GIsEditor)
15592     Записывает в InOutMapName значение TestMapName
15595 Иначе
15598   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
15599   Объявляет — FName ExistingPackageName = AssetRegistry.GetFirstPackageByName(TestMapName);
15600   Если (!ExistingPackageName.IsNone())
15602     Вызывает ExistingPackageName.ToString(InOutMapName)
15603     Записывает в bIsValid значение true
15606 Возвращает bIsValid
```

<a id="sym-1359053"></a>

## UEngine::SetClientTravel

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15609 · function

```
void UEngine::SetClientTravel(UWorld * InWorld,const TCHAR * NextURL,ETravelType InTravelType)
```

AST · строки 15609–15622

```
15611 Объявляет — FWorldContext &Context = GetWorldContextFromWorldChecked(InWorld);
15614 Записывает в Context.TravelURL значение NextURL
15615 Записывает в Context.TravelType значение InTravelType
15618 Если ( Context.LastURL.HasOption(TEXT("Listen")) )
15620   Вызывает Context.LastURL.RemoveOption(TEXT("Listen"))
```

<a id="sym-1359054"></a>

## UEngine::SetClientTravel

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15624 · function

```
void UEngine::SetClientTravel(UPendingNetGame * PendingNetGame,const TCHAR * NextURL,ETravelType InTravelType)
```

AST · строки 15624–15637

```
15626 Объявляет — FWorldContext &Context = GetWorldContextFromPendingNetGameChecked(PendingNetGame);
15629 Записывает в Context.TravelURL значение NextURL
15630 Записывает в Context.TravelType значение InTravelType
15633 Если ( Context.LastURL.HasOption(TEXT("Listen")) )
15635   Вызывает Context.LastURL.RemoveOption(TEXT("Listen"))
```

<a id="sym-1359055"></a>

## UEngine::SetClientTravelFromPendingGameNetDriver

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15639 · function

```
void UEngine::SetClientTravelFromPendingGameNetDriver(UNetDriver * PendingGameNetDriverGame,const TCHAR * NextURL,ETravelType InTravelType)
```

AST · строки 15639–15652

```
15642 Цикл — for( int32 idx=0; idx < WorldList.Num(); ++idx)
15644   Объявляет — FWorldContext &Context = WorldList[idx];
15645   Если (Context.PendingNetGame && Context.PendingNetGame->NetDriver == PendingGameNetDriverGame)
15647     Вызывает SetClientTravel( Context.PendingNetGame, NextURL, InTravelType )
15648     Завершает вызов без значения
15651 Вызывает check(false)
```

<a id="sym-1359056"></a>

## UEngine::Browse

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15654 · function

```
EBrowseReturnVal::Type UEngine::Browse(FWorldContext & WorldContext,FURL URL,FString & Error)
```

AST · строки 15654–15842

```
15656 Записывает в Error значение TEXT("")
15657 Записывает в WorldContext.TravelURL значение TEXT("")
15659 Вызывает UE_LOGSTATUS(Log, TEXT("Started Browse: \"%s\""), *URL.ToString())
15661 Если (WorldContext.World() && WorldContext.World()->GetNetDriver())
15663   Объявляет — const TCHAR* InTickErrorString = TEXT("Attempting to call UEngine::Browse and destroy the net driver while the net driver is ticking. Instead try using UWorld::ServerTravel or APlayerController::ClientTravel.");
15664   Если (!ensureMsgf(!WorldContext.World()->GetNetDriver()->IsInTick(), TEXT("%s"), InTickErrorString))
15666     Записывает в Error значение InTickErrorString
15667     Возвращает EBrowseReturnVal::Failure
15672 Объявляет — const TCHAR* LinkStr = TEXT(".unreal");
15673 Если ( FCString::Strstr(*URL.Map,LinkStr)-*URL.Map==FCString::Strlen(*URL.Map)-FCString::Strlen(LinkStr) )
15675   Вызывает UE_LOGF(LogNet, Log, "Link: %ls", *URL.Map )
15676   Объявляет — FString NewUrlString;
15677   Если ( GConfig->GetString( TEXT("Link")/*!!*/, TEXT("Server"), NewUrlString, *URL.Map ) )
15680     Записывает в URL значение FURL( NULL, *NewUrlString, TRAVEL_Absolute )
15682   Иначе
15685     Записывает в Error значение FText::Format( NSLOCTEXT("Engine", "InvalidLink", "Invalid Link: {0}"), FText::FromString( URL.Map ) ).ToString()
15686     Возвращает EBrowseReturnVal::Failure
15691 Вызывает UE_LOGF(LogNet, Log, "Browse: %ls", *URL.ToString() )
15694 Если ( !URL.Valid )
15697   Записывает в Error значение FText::Format( NSLOCTEXT("Engine", "InvalidUrl", "Invalid URL: {0}"), FText::FromString( URL.ToString() ) ).ToString()
15698   Вызывает BroadcastTravelFailure(WorldContext.World(), ETravelFailure::InvalidURL, Error)
15699   Возвращает EBrowseReturnVal::Failure
15701 Иначе
15701   Если (URL.HasOption(TEXT("failed")) || URL.HasOption(TEXT("closed")))
15703     Если (WorldContext.PendingNetGame)
15705       Вызывает CancelPending(WorldContext)
15707     Если (WorldContext.World() != NULL)
15709       Вызывает ResetLoaders( WorldContext.World()->GetOuter() )
15712     Если (WorldContext.WorldType == EWorldType::GameRPC)
15714       Вызывает UE_LOGF(LogNet, Log, "RPC connection failed; retrying...")
15719       Объявляет — TArray<FNamedNetDriver> ActiveNetDrivers = WorldContext.ActiveNetDrivers;
15720       Перебор — for (const FNamedNetDriver& ActiveNetDriver : ActiveNetDrivers)
15722         Если (ActiveNetDriver.NetDriver)
15724           Вызывает UE::Private::DestroyNamedNetDriver_Local(WorldContext, ActiveNetDriver.NetDriver->NetDriverName)
15727       Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
15731       Вызывает LLM_SCOPE(ELLMTag::Networking)
15734       Записывает в WorldContext.PendingNetGame значение NewObject<UPendingNetGame>()
15735       Вызывает WorldContext.PendingNetGame->Initialize(WorldContext.LastURL)
15736       Вызывает WorldContext.PendingNetGame->InitNetDriver()
15739       Если (!WorldContext.PendingNetGame->NetDriver)
15743         Вызывает BroadcastTravelFailure(WorldContext.World(), ETravelFailure::PendingNetGameCreateFailure, WorldContext.PendingNetGame->ConnectionError)
15744         Записывает в WorldContext.PendingNetGame значение NULL
15745         Возвращает EBrowseReturnVal::Failure
15748       Возвращает EBrowseReturnVal::Pending
15752     Вызывает UE_LOGF(LogNet, Log, "Connection failed; returning to Entry")
15754     Объявляет — const UGameMapsSettings* GameMapsSettings = GetDefault<UGameMapsSettings>();
15755     Объявляет — const FURL DefaultURL = FURL(&URL, *(GameMapsSettings->GetGameDefaultMap() + GameMapsSettings->LocalMapOptions), TRAVEL_Partial);
15757     Если (!LoadMap(WorldContext, DefaultURL, NULL, Error))
15759       Вызывает HandleBrowseToDefaultMapFailure(WorldContext, DefaultURL.ToString(), Error)
15760       Возвращает EBrowseReturnVal::Failure
15763     Вызывает CollectGarbage( GARBAGE_COLLECTION_KEEPFLAGS )
15766     Вызывает WorldContext.LastURL.RemoveOption(TEXT("failed"))
15767     Вызывает WorldContext.LastURL.RemoveOption(TEXT("closed"))
15768     Возвращает EBrowseReturnVal::Success
15770   Иначе
15770     Если ( URL.HasOption(TEXT("restart")) )
15773       Записывает в URL значение WorldContext.LastURL
15777 Если (GDisallowNetworkTravel && URL.HasOption(TEXT("listen")))
15779   Записывает в Error значение NSLOCTEXT("Engine", "UsedCheatCommands", "Console commands were used which are disallowed in netplay.  You must restart the game to create a match.").ToString()
15780   Вызывает BroadcastTravelFailure(WorldContext.World(), ETravelFailure::CheatCommands, Error)
15781   Возвращает EBrowseReturnVal::Failure
15784 Если (OnOverrideBrowseURL.IsBound())
15786   Возвращает OnOverrideBrowseURL.Execute(WorldContext, URL, Error)
15789 Если ( URL.IsLocalInternal() )
15792   Возвращает LoadMap( WorldContext, URL, NULL, Error ) ? EBrowseReturnVal::Success : EBrowseReturnVal::Failure
15794 Иначе
15794   Если ( URL.IsInternal() && GIsClient )
15797     Если ( WorldContext.PendingNetGame )
15799       Вызывает CancelPending(WorldContext)
15803     Если (WorldContext.World() && ShouldShutdownWorldNetDriver())
15805       Вызывает ShutdownWorldNetDriver(WorldContext.World())
15808     Записывает в WorldContext.PendingNetGame значение NewObject<UPendingNetGame>()
15809     Вызывает WorldContext.PendingNetGame->Initialize(URL)
15810     Вызывает WorldContext.PendingNetGame->InitNetDriver()
15812     Если ( !WorldContext.PendingNetGame )
15815       Записывает в Error значение NSLOCTEXT("Engine", "PendingNetGameInitFailure", "Error initializing the network driver.").ToString()
15816       Вызывает BroadcastTravelFailure(WorldContext.World(), ETravelFailure::PendingNetGameCreateFailure, Error)
15817       Возвращает EBrowseReturnVal::Failure
15820     Если ( !WorldContext.PendingNetGame->NetDriver )
15824       Вызывает BroadcastTravelFailure(WorldContext.World(), ETravelFailure::PendingNetGameCreateFailure, WorldContext.PendingNetGame->ConnectionError)
15825       Записывает в WorldContext.PendingNetGame значение NULL
15826       Возвращает EBrowseReturnVal::Failure
15828     Возвращает EBrowseReturnVal::Pending
15830   Иначе
15830     Если ( URL.IsInternal() )
15833       Записывает в Error значение NSLOCTEXT("Engine", "ServerOpen", "Servers can't open network URLs").ToString()
15834       Возвращает EBrowseReturnVal::Failure
15840 Возвращает EBrowseReturnVal::Failure
```

<a id="sym-1359057"></a>

## UEngine::CancelPending

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15844 · function

```
void UEngine::CancelPending(UNetDriver * PendingNetGameDriver)
```

AST · строки 15844–15862

```
15846 Если (PendingNetGameDriver==NULL)
15848   Завершает вызов без значения
15852 Цикл — for( int32 idx=0; idx < WorldList.Num(); ++idx)
15854   Объявляет — FWorldContext &Context = WorldList[idx];
15855   Если (Context.PendingNetGame && Context.PendingNetGame->NetDriver == PendingNetGameDriver)
15858     Вызывает CancelPending(Context)
15859     Вызывает check(Context.PendingNetGame == NULL)
```

<a id="sym-1359058"></a>

## UEngine::CancelPending

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15864 · function

```
void UEngine::CancelPending(FWorldContext & Context)
```

AST · строки 15864–15874

```
15866 Если (Context.PendingNetGame && Context.PendingNetGame->NetDriver && Context.PendingNetGame->NetDriver->ServerConnection)
15868   Вызывает Context.PendingNetGame->NetDriver->ServerConnection->Close()
15869   Вызывает UE::Private::DestroyNamedNetDriver_Local(Context, Context.PendingNetGame->NetDriver->NetDriverName)
15870   Записывает в Context.PendingNetGame->NetDriver значение NULL
15873 Записывает в Context.PendingNetGame значение NULL
```

<a id="sym-1359059"></a>

## UEngine::WorldIsPIEInNewViewport

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15876 · function

```
bool UEngine::WorldIsPIEInNewViewport(UWorld * InWorld)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 15876–15880

```
15879 Возвращает false
```

<a id="sym-1359060"></a>

## UEngine::CancelPending

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15882 · function

```
void UEngine::CancelPending(UWorld * InWorld,UPendingNetGame * NewPendingNetGame)
```

AST · строки 15882–15887

```
15884 Объявляет — FWorldContext &Context = GetWorldContextFromWorldChecked(InWorld);
15885 Вызывает CancelPending(Context)
15886 Записывает в Context.PendingNetGame значение NewPendingNetGame
```

<a id="sym-1359061"></a>

## UEngine::CancelAllPending

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15889 · function

```
void UEngine::CancelAllPending()
```

AST · строки 15889–15896

```
15891 Цикл — for( int32 idx=0; idx < WorldList.Num(); ++idx)
15893   Объявляет — FWorldContext &Context = WorldList[idx];
15894   Вызывает CancelPending(Context)
```

<a id="sym-1359062"></a>

## UEngine::BrowseToDefaultMap

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15898 · function

```
void UEngine::BrowseToDefaultMap(FWorldContext & Context)
```

AST · строки 15898–15910

```
15900 Объявляет — FString Error;
15901 Объявляет — FURL DefaultURL;
15902 Вызывает DefaultURL.LoadURLConfig( TEXT("DefaultPlayer"), GGameIni )
15903 Объявляет — const UGameMapsSettings* GameMapsSettings = GetDefault<UGameMapsSettings>();
15904 Объявляет — const FString& TextURL = GameMapsSettings->GetGameDefaultMap() + GameMapsSettings->LocalMapOptions;
15906 Если (Browse( Context, FURL(&DefaultURL, *TextURL, TRAVEL_Partial), Error ) != EBrowseReturnVal::Success)
15908   Вызывает HandleBrowseToDefaultMapFailure(Context, TextURL, Error)
```

<a id="sym-1359063"></a>

## UEngine::HandleBrowseToDefaultMapFailure

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15912 · function

```
void UEngine::HandleBrowseToDefaultMapFailure(FWorldContext & Context,const FString & TextURL,const FString & Error)
```

AST · строки 15912–15923

```
15914 Вызывает UE_LOGF(LogNet, Error, "Failed to load default map (%ls). Error: (%ls)", *TextURL, *Error)
15915 Объявляет — const FText Message = FText::Format(NSLOCTEXT("Engine", "FailedToLoadDefaultMap", "Error '{0}'. Exiting."), FText::FromString(Error));
15916 Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
15919 Если (Context.World() == nullptr)
15921   Вызывает Context.SetCurrentWorld( UWorld::CreateWorld( Context.WorldType, false ) )
```

<a id="sym-1359064"></a>

## UEngine::TickWorldTravel

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 15925 · function

```
void UEngine::TickWorldTravel(FWorldContext & Context,float DeltaSeconds)
```

AST · строки 15925–16076

```
15928 Если (Context.SeamlessTravelHandler.IsInTransition())
15931   Вызывает Context.SeamlessTravelHandler.Tick()
15935 Если (Context.World() == nullptr)
15937   Вызывает UE_LOGF(LogLoad, Error, "UEngine::TickWorldTravel has no world after ticking seamless travel handler.")
15938   Вызывает BrowseToDefaultMap(Context)
15939   Вызывает BroadcastTravelFailure(Context.World(), ETravelFailure::ServerTravelFailure, TEXT("UEngine::TickWorldTravel has no world after ticking seamless travel handler."))
15940   Завершает вызов без значения
15943 Если ( !Context.World()->NextURL.IsEmpty() )
15945   Обновляет Context.World()->NextSwitchCountdown операцией -= с DeltaSeconds
15946   Если ( Context.World()->NextSwitchCountdown <= 0.f )
15948     Вызывает UE_LOGF(LogEngine, Log, "Server switch level: %ls", *Context.World()->NextURL )
15949     Если (Context.World()->GetAuthGameMode() != NULL)
15951       Вызывает Context.World()->GetAuthGameMode()->StartToLeaveMap()
15953     Объявляет — FString Error;
15954     Объявляет — FString NextURL = Context.World()->NextURL;
15955     Объявляет — EBrowseReturnVal::Type Ret = Browse( Context, FURL(&Context.LastURL,*NextURL,(ETravelType)Context.World()->NextTravelType), Error );
15956     Если (Ret != EBrowseReturnVal::Success )
15958       Вызывает UE_LOGF(LogLoad, Warning, "UEngine::TickWorldTravel failed to Handle server travel to URL: %ls. Error: %ls", *NextURL, *Error)
15959       Вызывает ensureMsgf(Ret != EBrowseReturnVal::Pending, TEXT("Server travel should never create a pending net game"))
15962       Если (Context.World() != nullptr)
15965         Записывает в Context.World()->NextURL значение TEXT("")
15967       Иначе
15970         Вызывает BrowseToDefaultMap(Context)
15974       Вызывает BroadcastTravelFailure(Context.World(), ETravelFailure::ServerTravelFailure, Error)
15976     Завершает вызов без значения
15981 Если ( !Context.TravelURL.IsEmpty() )
15983   Объявляет — AGameModeBase* const GameMode = Context.World()->GetAuthGameMode();
15984   Если (GameMode)
15986     Вызывает GameMode->StartToLeaveMap()
15989   Объявляет — FString Error, TravelURLCopy = Context.TravelURL;
15990   Если (Browse( Context, FURL(&Context.LastURL,*TravelURLCopy,(ETravelType)Context.TravelType), Error ) == EBrowseReturnVal::Failure)
15994     Если (Context.World() == NULL)
15996       Вызывает BrowseToDefaultMap(Context)
16000     Вызывает BroadcastTravelFailure(Context.World(), ETravelFailure::ClientTravelFailure, Error)
16002   Вызывает check(Context.World() != NULL)
16003   Завершает вызов без значения
16007 Если ( OnOverridePendingNetGameUpdate.ExecuteIfBound(Context, DeltaSeconds) )
16009   Завершает вызов без значения
16012 Если ( Context.PendingNetGame )
16014   Вызывает Context.PendingNetGame->Tick( DeltaSeconds )
16015   Если ( Context.PendingNetGame && Context.PendingNetGame->ConnectionError.Len() > 0 )
16017     Вызывает BroadcastNetworkFailure(NULL, Context.PendingNetGame->NetDriver, ENetworkFailure::PendingConnectionFailure, Context.PendingNetGame->ConnectionError)
16018     Вызывает CancelPending(Context)
16020   Иначе
16020     Если (Context.PendingNetGame && Context.PendingNetGame->bSuccessfullyConnected && !Context.PendingNetGame->bSentJoinRequest && !Context.PendingNetGame->bLoadedMapSuccessfully && (Context.OwningGameInstance == NULL || !Context.OwningGameInstance->DelayPendingNetGameTravel()))
16022       Если (Context.PendingNetGame->HasFailedTravel())
16024         Вызывает BrowseToDefaultMap(Context)
16025         Вызывает BroadcastTravelFailure(Context.World(), ETravelFailure::TravelFailure, TEXT("Travel failed for unknown reason"))
16027       Иначе
16027         Если (!MakeSureMapNameIsValid(Context.PendingNetGame->URL.Map))
16029           Вызывает BrowseToDefaultMap(Context)
16030           Вызывает BroadcastTravelFailure(Context.World(), ETravelFailure::PackageMissing, Context.PendingNetGame->URL.Map)
16032         Иначе
16032           Если (!Context.PendingNetGame->bLoadedMapSuccessfully)
16035             Объявляет — FString Error;
16037             Объявляет — const bool bLoadedMapSuccessfully = LoadMap(Context, Context.PendingNetGame->URL, Context.PendingNetGame, Error);
16039             Если (Context.PendingNetGame != nullptr)
16041               Если (!Context.PendingNetGame->LoadMapCompleted(this, Context, bLoadedMapSuccessfully, Error))
16043                 Вызывает BrowseToDefaultMap(Context)
16044                 Вызывает BroadcastTravelFailure(Context.World(), ETravelFailure::LoadMapFailure, Error)
16047             Иначе
16049               Вызывает BrowseToDefaultMap(Context)
16050               Вызывает BroadcastTravelFailure(Context.World(), ETravelFailure::TravelFailure, Error)
16055   Если (Context.PendingNetGame && Context.PendingNetGame->bLoadedMapSuccessfully && (Context.OwningGameInstance == NULL || !Context.OwningGameInstance->DelayCompletionOfPendingNetGameTravel()))
16057     Если (!Context.PendingNetGame->HasFailedTravel() )
16059       Вызывает Context.PendingNetGame->TravelCompleted(this, Context)
16060       Записывает в Context.PendingNetGame значение nullptr
16062     Иначе
16064       Вызывает CancelPending(Context)
16065       Вызывает BrowseToDefaultMap(Context)
16066       Вызывает BroadcastTravelFailure(Context.World(), ETravelFailure::LoadMapFailure, TEXT("Travel failed for unknown reason"))
16070 Иначе
16070   Если (TransitionType == ETransitionType::WaitingToConnect)
16072     Записывает в TransitionType значение ETransitionType::None
16075 Завершает вызов без значения
```

<a id="sym-1359065"></a>

## UEngine::LoadMap

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 16078 · function

```
bool UEngine::LoadMap(FWorldContext & WorldContext,FURL URL,class UPendingNetGame * Pending,FString & Error)
```

AST · строки 16078–16714

```
16080 Вызывает UE_SCOPED_ENGINE_ACTIVITY(TEXT("Loading Map %s"), *URL.Map)
16081 Вызывает TRACE_LOADTIME_REQUEST_GROUP_SCOPE(TEXT("LoadMap - %s"), *URL.Map)
16082 Вызывает STAT_ADD_CUSTOMMESSAGE_NAME( STAT_NamedMarker, *(FString( TEXT( "LoadMap - " ) + URL.Map )) )
16083 Вызывает TRACE_BOOKMARK(TEXT("LoadMap - %s"), *URL.Map)
16085 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("UEngine::LoadMap"), STAT_LoadMap, STATGROUP_LoadTime)
16087 Вызывает LLM_SCOPE(ELLMTag::LoadMapMisc)
16089 Объявляет — const FString OriginalURLMap = URL.Map;
16090 Записывает в URL.Map значение UWorld::RemovePIEPrefix(URL.Map)
16092 Объявляет — FDisableHitchDetectorScope SuspendHitchDetector;
16094 Вызывает NETWORK_PROFILER(GNetworkProfiler.TrackSessionChange(true,URL))
16096 Объявляет — FMoviePlayerProxyBlock MoviePlayerBlock;
16097 Записывает в Error значение TEXT("")
16099 Вызывает FLoadTimeTracker::Get().ResetRawLoadTimes()
16102 Если (WorldContext.World())
16104   Записывает в WorldContext.World()->bIsLevelStreamingFrozen значение false
16108 Вызывает FCoreUObjectDelegates::PreLoadMapWithContext.Broadcast(WorldContext, URL.Map)
16109 Вызывает FCoreUObjectDelegates::PreLoadMap.Broadcast(URL.Map)
16110 Вызывает FMoviePlayerProxy::BlockingTick()
16113 Объявляет — struct FPostLoadMapCaller { FPostLoadMapCaller() : bCalled(false) {} ~FPostLoadMapCaller() { if (!bCalled) { FCoreUObjectDelegates::PostLoadMapWithWorld.Broadcast(nullptr); } } void Broadcast(UWorld* World) { if (ensure(!bCalled)) { bCalled = true; FCoreUObjectDelegates::PostLoadMapWithWorld.Broadcast(World); } } private: bool bCalled; } PostLoadMapCaller;
16143 Вызывает UTexture2D::CancelPendingTextureStreaming()
16146 Записывает в bStartedLoadMapMovie значение false
16149 Если (WorldContext.World() && WorldContext.World()->PersistentLevel)
16151   Вызывает CleanupPackagesToFullyLoad(WorldContext, FULLYLOAD_Map, WorldContext.World()->PersistentLevel->GetOutermost()->GetName())
16157 Вызывает CleanupPackagesToFullyLoad(WorldContext, FULLYLOAD_Game_PreLoadClass, TEXT(""))
16158 Вызывает CleanupPackagesToFullyLoad(WorldContext, FULLYLOAD_Game_PostLoadClass, TEXT(""))
16159 Вызывает CleanupPackagesToFullyLoad(WorldContext, FULLYLOAD_Mutator, TEXT(""))
16165 Вызывает FlushAsyncLoading()
16166 Вызывает CancelPendingMapChange(WorldContext)
16167 Вызывает WorldContext.SeamlessTravelHandler.CancelTravel()
16169 Объявляет — double StartTime = FPlatformTime::Seconds();
16171 Вызывает UE_LOGF(LogLoad, Log, "LoadMap: %ls", *URL.ToString() )
16172 Вызывает GInitRunaway()
16174 Ветка препроцессора — #if !UE_BUILD_SHIPPING
16175   Объявляет — const bool bOldWorldWasShowingCollisionForHiddenComponents = WorldContext.World() && WorldContext.World()->bCreateRenderStateForHiddenComponentsWithCollsion;
16179 Если ( WorldContext.World() )
16182   Вызывает FWorldDelegates::PreLevelRemovedFromWorld.Broadcast(nullptr, WorldContext.World())
16183   Вызывает WorldContext.World()->BeginTearingDown()
16185   Если (!URL.HasOption(TEXT("quiet")) )
16187     Записывает в TransitionType значение ETransitionType::Loading
16188     Записывает в TransitionDescription значение URL.Map
16189     Если (URL.HasOption(TEXT("Game=")))
16191       Записывает в TransitionGameMode значение URL.GetOption(TEXT("Game="), TEXT(""))
16193     Иначе
16195       Записывает в TransitionGameMode значение TEXT("")
16200     Объявляет — bool bIsDesktopLoadingMovieCurrentlyPlaying = FCoreDelegates::IsLoadingMovieCurrentlyPlaying.IsBound() ? FCoreDelegates::IsLoadingMovieCurrentlyPlaying.Execute() : false;
16204     Объявляет — bool bIsXRLoadingMovieCurrentlyPlaying = false;
16205     Если (GEngine && GEngine->XRSystem.IsValid())
16207       Объявляет — IXRLoadingScreen* XRLoadingScreen = GEngine->XRSystem->GetLoadingScreen();
16208       Записывает в bIsXRLoadingMovieCurrentlyPlaying значение XRLoadingScreen ? XRLoadingScreen->IsPlayingLoadingMovie() : false
16211     Если (!bIsDesktopLoadingMovieCurrentlyPlaying && !bIsXRLoadingMovieCurrentlyPlaying)
16213       Вызывает LoadMapRedrawViewports()
16216     Записывает в TransitionType значение ETransitionType::None
16220   Вызывает ShutdownWorldNetDriver(WorldContext.World())
16223   Записывает в WorldContext.World()->bIsLevelStreamingFrozen значение false
16224   Вызывает WorldContext.World()->SetShouldForceUnloadStreamingLevels(true)
16227   Вызывает WorldContext.World()->FlushLevelStreaming(EFlushLevelStreamingType::Visibility)
16234   Вызывает FWorldDelegates::LevelRemovedFromWorld.Broadcast(nullptr, WorldContext.World())
16238   Если (WorldContext.OwningGameInstance != nullptr)
16240     Цикл — for(auto It = WorldContext.OwningGameInstance->GetLocalPlayerIterator(); It; ++It)
16242       Объявляет — ULocalPlayer *Player = *It;
16243       Если (Player->PlayerController && Player->PlayerController->GetWorld() == WorldContext.World())
16245         Если (Player->PlayerController->GetPawn())
16247           Вызывает WorldContext.World()->DestroyActor(Player->PlayerController->GetPawn(), true)
16249         Вызывает WorldContext.World()->DestroyActor(Player->PlayerController, true)
16250         Записывает в Player->PlayerController значение nullptr
16253       Записывает в Player->bSentSplitJoin значение false
16255       Вызывает Player->CleanupViewState()
16259   Вызывает WorldContext.World()->EndPlay(EEndPlayReason::LevelTransition)
16262   Вызывает WorldContext.World()->CleanupWorld()
16264   Если ( GEngine )
16267     Если (GEngine->GameViewport != nullptr)
16269       Вызывает ClearDebugDisplayProperties()
16272     Вызывает GEngine->WorldDestroyed(WorldContext.World())
16274   Вызывает WorldContext.World()->RemoveFromRoot()
16277   Цикл — for (auto LevelIt(WorldContext.World()->GetLevelIterator()); LevelIt; ++LevelIt)
16279     Объявляет — const ULevel* Level = *LevelIt;
16280     Если (Level)
16282       Вызывает CastChecked<UWorld>(Level->GetOuter())->MarkObjectsPendingKill()
16286   Перебор — for (ULevelStreaming* LevelStreaming : WorldContext.World()->GetStreamingLevels())
16289     Если (LevelStreaming->GetLoadedLevel() && (!LevelStreaming->ShouldBeLoaded() || !LevelStreaming->ShouldBeVisible()))
16291       Вызывает CastChecked<UWorld>(LevelStreaming->GetLoadedLevel()->GetOuter())->MarkObjectsPendingKill()
16296   Если (FAudioDevice* AudioDevice = WorldContext.World()->GetAudioDeviceRaw())
16298     Вызывает AudioDevice->Flush(WorldContext.World())
16299     Вызывает AudioDevice->SetTransientPrimaryVolume(1.0f)
16302   Вызывает WorldContext.SetCurrentWorld(nullptr)
16305 Вызывает FMoviePlayerProxy::BlockingTick()
16306 Объявляет — const bool bGcAllowed = FGarbageCollectionPause::Get().OnGc(EGcRequestType::LoadMapTrim);
16307 Если (!bGcAllowed)
16310   Вызывает ForceGarbageCollection(true)
16312 Иначе
16312   Если (GDelayTrimMemoryDuringMapLoadMode == 0)
16315     Вызывает TrimMemory()
16319 Если (!IStreamingManager::HasShutdown())
16321   Вызывает IStreamingManager::Get().CancelForcedResources()
16324 Если (FPlatformProperties::RequiresCookedData())
16326   Вызывает appDefragmentTexturePool()
16327   Вызывает appDumpTextureMemoryStats(TEXT(""))
16331 Если (GDelayTrimMemoryDuringMapLoadMode == 0 && bGcAllowed)
16334   Вызывает CheckAndHandleStaleWorldObjectReferences(&WorldContext)
16337 Вызывает FMoviePlayerProxy::BlockingTick()
16339 Вызывает WorldContext.OwningGameInstance->PreloadContentForURL(URL)
16341 Объявляет — UPackage* WorldPackage = NULL;
16342 Объявляет — UWorld* NewWorld = NULL;
16347 Если (!WorldContext.PIEPrefix.IsEmpty())
16349   Перебор — for (const FWorldContext& WorldContextFromList : WorldList)
16353     Если (WorldContextFromList.World() != WorldContext.World())
16355       Если (!WorldContextFromList.PIEPrefix.IsEmpty() && OriginalURLMap.Contains(WorldContextFromList.PIEPrefix))
16357         Объявляет — FString SourceWorldPackage = URL.Map;
16361         Вызывает UE::SetPlayInEditorID(WorldContext.PIEInstance)
16362         Вызывает UpdatePlayInEditorWorldDebugString(&WorldContext)
16363         Вызывает FLazyObjectPtr::ResetPIEFixups()
16365         Записывает в NewWorld значение UWorld::DuplicateWorldForPIE(SourceWorldPackage, nullptr)
16366         Если (NewWorld == nullptr)
16368           Записывает в NewWorld значение CreatePIEWorldByLoadingFromPackage(WorldContext, SourceWorldPackage, WorldPackage)
16369           Если (NewWorld == nullptr)
16371             Записывает в Error значение FString::Printf(TEXT("Failed to load package '%s' while in PIE"), *SourceWorldPackage)
16372             Возвращает false
16375         Иначе
16377           Записывает в WorldPackage значение CastChecked<UPackage>(NewWorld->GetOuter())
16380         Записывает в NewWorld->StreamingLevelsPrefix значение UWorld::BuildPIEPackagePrefix(WorldContext.PIEInstance)
16381         Записывает в GIsPlayInEditorWorld значение true
16388 Если (WorldContext.WorldType == EWorldType::GameRPC)
16390   Вызывает UGameInstance::CreateMinimalNetRPCWorld(*URL.Map, WorldPackage, NewWorld)
16393 Объявляет — const FString URLTrueMapName = URL.Map;
16396 Если (NewWorld == NULL)
16399   Объявляет — const FName URLMapFName = FName(*URL.Map);
16400   Записывает в UWorld::WorldTypePreLoadMap.FindOrAdd( URLMapFName ) значение WorldContext.WorldType
16403   Записывает в WorldPackage значение FindPackage(nullptr, *URL.Map)
16405   Объявляет — bool bPackageAlreadyLoaded = (WorldPackage != nullptr);
16408   Если (WorldPackage == nullptr)
16410     Записывает в WorldPackage значение LoadPackage(nullptr, *URL.Map, (WorldContext.WorldType == EWorldType::PIE ? LOAD_PackageForPIE : LOAD_None))
16414   Вызывает UWorld::WorldTypePreLoadMap.Remove( URLMapFName )
16416   Если (WorldPackage == nullptr)
16419     Записывает в Error значение FString::Printf(TEXT("Failed to load package '%s'"), *URL.Map)
16420     Возвращает false
16424   Записывает в NewWorld значение UWorld::FindWorldInPackage(WorldPackage)
16427   Если ( !NewWorld )
16429     Записывает в NewWorld значение UWorld::FollowWorldRedirectorInPackage(WorldPackage)
16430     Если ( NewWorld )
16433       Записывает в bPackageAlreadyLoaded значение true
16434       Записывает в WorldPackage значение NewWorld->GetOutermost()
16440   Если (NewWorld == nullptr)
16443     Записывает в Error значение FString::Printf(TEXT("Failed to load package '%s'"), *URL.Map)
16444     Возвращает false
16448   Вызывает NewWorld->PersistentLevel->HandleLegacyMapBuildData()
16450   Объявляет — FScopeCycleCounterUObject MapScope(WorldPackage);
16452   Если (WorldContext.WorldType == EWorldType::PIE)
16456     Если (bPackageAlreadyLoaded || NewWorld->WorldType == EWorldType::Editor)
16458       Если (WorldContext.PIEInstance == -1)
16464         Записывает в WorldContext.PIEInstance значение 0
16467       Записывает в NewWorld значение CreatePIEWorldByDuplication(WorldContext, NewWorld, URL.Map)
16469       Записывает в GIsPlayInEditorWorld значение true
16472     Иначе
16472       Если (WorldContext.PIEInstance != -1)
16474         Вызывает NewWorld->RenameToPIEWorld(WorldContext.PIEInstance)
16476     Вызывает ResetPIEAudioSetting(NewWorld)
16478     Ветка препроцессора — #if WITH_EDITOR
16480       Если (WorldContext.PIEWorldFeatureLevel != ERHIFeatureLevel::Num && NewWorld->GetFeatureLevel() != WorldContext.PIEWorldFeatureLevel)
16482         Вызывает NewWorld->ShaderPlatformChanged(GShaderPlatformForFeatureLevel[WorldContext.PIEWorldFeatureLevel])
16486   Иначе
16486     Если (WorldContext.WorldType == EWorldType::Game)
16492       Если (NewWorld->bIsWorldInitialized && WorldContext.PIEInstance != -1)
16494         Записывает в NewWorld значение CreatePIEWorldByLoadingFromPackage(WorldContext, URL.Map, WorldPackage)
16496         Если (NewWorld == nullptr)
16498           Записывает в Error значение FString::Printf(TEXT("Failed to load package '%s' into a new game world."), *URL.Map)
16499           Возвращает false
16504 Вызывает NewWorld->SetGameInstance(WorldContext.OwningGameInstance)
16506 Записывает в GWorld значение NewWorld
16508 Вызывает WorldContext.SetCurrentWorld(NewWorld)
16509 Записывает в WorldContext.World()->WorldType значение WorldContext.WorldType
16511 Ветка препроцессора — #if !UE_BUILD_SHIPPING
16512   Записывает в GWorld->bCreateRenderStateForHiddenComponentsWithCollsion значение bOldWorldWasShowingCollisionForHiddenComponents
16516 Если (WorldContext.WorldType == EWorldType::PIE)
16518   Вызывает check(WorldContext.World()->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor))
16519   Вызывает WorldContext.World()->ClearFlags(RF_Standalone)
16521   Вызывает PostCreatePIEWorld(WorldContext.World())
16523 Иначе
16525   Вызывает WorldContext.World()->AddToRoot()
16528   Если (ensure(!WorldContext.World()->bIsWorldInitialized))
16530     Вызывает WorldContext.World()->InitWorld()
16534 Ветка препроцессора — #if WITH_STATE_STREAM
16535   Объявляет — FStateStreamLaneScope LaneScope(NewWorld->GetStateStreamManager(), NewWorld->GetLaneId());
16539 Если ( Pending )
16541   Вызывает check(Pending == WorldContext.PendingNetGame)
16542   Вызывает MovePendingLevel(WorldContext)
16544 Иначе
16546   Вызывает check(!WorldContext.World()->GetNetDriver())
16549 Вызывает WorldContext.World()->SetGameMode(URL)
16551 Если (FAudioDevice* AudioDevice = WorldContext.World()->GetAudioDeviceRaw())
16553   Если (AWorldSettings* WorldSettings = WorldContext.World()->GetWorldSettings())
16555     Вызывает AudioDevice->SetDefaultBaseSoundMix(WorldSettings->DefaultBaseSoundMix)
16557   Иначе
16559     Вызывает UE_LOGF(LogInit, Warning, "Unable to get world settings. Can't initialize default base soundmix.")
16564 Если (Pending == NULL && (!GIsClient || URL.HasOption(TEXT("Listen"))))
16566   Если (!WorldContext.World()->Listen(URL))
16568     Вызывает UE_LOGF(LogNet, Error, "LoadMap: failed to Listen(%ls)", *URL.ToString())
16572 Объявляет — const TCHAR* MutatorString = URL.GetOption(TEXT("Mutator="), TEXT(""));
16573 Если (MutatorString)
16575   Объявляет — TArray<FString> Mutators;
16576   Вызывает FString(MutatorString).ParseIntoArray(Mutators, TEXT(","), true)
16578   Цикл — for (int32 MutatorIndex = 0; MutatorIndex < Mutators.Num(); MutatorIndex++)
16580     Вызывает LoadPackagesFully(WorldContext.World(), FULLYLOAD_Mutator, Mutators[MutatorIndex])
16586 Если (GShaderCompilingManager)
16588   Вызывает GShaderCompilingManager->ProcessAsyncResults(false, true)
16592 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("UEngine::LoadMap.LoadPackagesFully"), STAT_LoadMap_LoadPackagesFully, STATGROUP_LoadTime)
16595 Вызывает check(WorldContext.World()->PersistentLevel)
16596 Вызывает LoadPackagesFully(WorldContext.World(), FULLYLOAD_Map, WorldContext.World()->PersistentLevel->GetOutermost()->GetName())
16599 Вызывает WorldContext.World()->FlushLevelStreaming(EFlushLevelStreamingType::Visibility)
16601 Если (!GIsEditor && !IsRunningDedicatedServer())
16604   Вызывает WorldContext.World()->DuplicateRequestedLevels(FName(*URL.Map))
16607 Вызывает FMoviePlayerProxy::BlockingTick()
16609 Ветка препроцессора — #if WITH_EDITOR
16611   Вызывает FAssetCompilingManager::Get().ProcessAsyncTasks()
16615 Вызывает WorldContext.World()->CreateAISystem()
16619 Объявляет — FRegisterComponentContext Context(WorldContext.World());
16620 Вызывает WorldContext.World()->InitializeActorsForPlay(URL, true, &Context)
16624 Вызывает FNavigationSystem::AddNavigationSystemToWorld(*WorldContext.World(), FNavigationSystemRunMode::GameMode)
16627 Вызывает WorldContext.World()->FlushLevelStreaming(EFlushLevelStreamingType::Visibility)
16632 Записывает в WorldContext.LastURL значение URL
16633 Записывает в WorldContext.LastURL.Map значение URLTrueMapName
16635 Если (WorldContext.World()->GetNetMode() == NM_Client)
16637   Записывает в WorldContext.LastRemoteURL значение URL
16639 Вызывает FMoviePlayerProxy::BlockingTick()
16642 Если (WorldContext.OwningGameInstance != NULL)
16644   Цикл — for(auto It = WorldContext.OwningGameInstance->GetLocalPlayerIterator(); It; ++It)
16646     Объявляет — FString Error2;
16647     Если (!(*It)->SpawnPlayActor(URL.ToString(1),Error2,WorldContext.World()))
16649       Вызывает UE_LOGF(LogEngine, Fatal, "Couldn't spawn player: %ls", *Error2)
16655 Вызывает IStreamingManager::Get().NotifyLevelChange()
16657 Если (GEngine && GEngine->XRSystem.IsValid())
16659   Вызывает GEngine->XRSystem->OnBeginPlay(WorldContext)
16661 Вызывает WorldContext.World()->BeginPlay()
16663 Вызывает FMoviePlayerProxy::BlockingTick()
16665 Вызывает PostLoadMapCaller.Broadcast(WorldContext.World())
16666 Вызывает MoviePlayerBlock.Finish()
16667 Вызывает FMoviePlayerProxy::BlockingForceFinished()
16669 Записывает в WorldContext.World()->bWorldWasLoadedThisTick значение true
16673 Вызывает RedrawViewports(false)
16676 Вызывает IStreamingManager::Get().RemoveStreamingViews( RemoveStreamingViews_All )
16679 Если ( WorldContext.World()->GetAuthGameMode() == NULL || !WorldContext.World()->GetAuthGameMode()->IsHandlingReplays() )
16681   Если ( URL.HasOption( TEXT( "DemoRec" ) ) && WorldContext.OwningGameInstance != nullptr )
16683     Объявляет — const TCHAR* DemoRecName = URL.GetOption( TEXT( "DemoRec=" ), NULL );
16686     Вызывает WorldContext.OwningGameInstance->StartRecordingReplay( FString(DemoRecName), WorldContext.World()->GetMapName(), URL.Op )
16690 Вызывает STAT_ADD_CUSTOMMESSAGE_NAME( STAT_NamedMarker, *(FString( TEXT( "LoadMapComplete - " ) + URL.Map )) )
16691 Вызывает TRACE_BOOKMARK(TEXT("LoadMapComplete - %s"), *URL.Map)
16693 Объявляет — double StopTime = FPlatformTime::Seconds();
16695 Вызывает UE_LOGF(LogLoad, Log, "Took %f seconds to LoadMap(%ls)", StopTime - StartTime, *URL.Map)
16696 Вызывает FLoadTimeTracker::Get().DumpRawLoadTimes()
16697 Вызывает WorldContext.OwningGameInstance->LoadComplete(StopTime - StartTime, *URL.Map)
16700 Если (GDelayTrimMemoryDuringMapLoadMode != 0 && bGcAllowed)
16702   Вызывает TrimMemory()
16704   Если (GDelayTrimMemoryDuringMapLoadMode == 1)
16707     Записывает в GDelayTrimMemoryDuringMapLoadMode значение 0
16712 Вызывает UE_LOGSTATUS(Log, TEXT("Load map complete %s"), *URL.Map)
16713 Возвращает true
```

<a id="sym-1359066"></a>

## UEngine::LoadMap::FPostLoadMapCaller::FPostLoadMapCaller

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 16115 · function

```
UEngine::LoadMap::FPostLoadMapCaller::FPostLoadMapCaller()
```

AST · строки 16115–16117

```
16116 Инициализирует — : bCalled(false)
16117 Пустое тело функции.
```

<a id="sym-1359067"></a>

## UEngine::LoadMap::FPostLoadMapCaller::~FPostLoadMapCaller

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 16119 · function

```
UEngine::LoadMap::FPostLoadMapCaller::~FPostLoadMapCaller()
```

AST · строки 16119–16125

```
16121 Если (!bCalled)
16123   Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.Broadcast(nullptr)
```

<a id="sym-1359068"></a>

## UEngine::LoadMap::FPostLoadMapCaller::Broadcast

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 16127 · function

```
void UEngine::LoadMap::FPostLoadMapCaller::Broadcast(UWorld * World)
```

AST · строки 16127–16134

```
16129 Если (ensure(!bCalled))
16131   Записывает в bCalled значение true
16132   Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.Broadcast(World)
```

<a id="sym-1359069"></a>

## UEngine::TrimMemory

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 16716 · function

```
void UEngine::TrimMemory()
```

AST · строки 16716–16753

```
16720 Если (GEngine != nullptr)
16722   Записывает в GEngine->bGCPerformingFullPurge значение true
16725   Записывает в GEngine->bFullPurgeTriggered значение false
16726   Записывает в GEngine->TimeSinceLastPendingKillPurge значение 0.0f
16729 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS, true)
16731 Если (GEngine != nullptr)
16733   Записывает в GEngine->bGCPerformingFullPurge значение false
16740 Вызывает ENQUEUE_RENDER_COMMAND(FlushCommand)( [](FRHICommandListImmediate& RHICmdList) { RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread); #if !WITH_EDITOR GetRendererModule().ReleaseVirtualTexturePendingResources(); #endif RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources); })
16749 Вызывает FlushRenderingCommands()
16752 Вызывает FCoreDelegates::GetMemoryTrimDelegate().Broadcast()
```

<a id="sym-1359070"></a>

## UEngine::TrimMemory::__anond22f5df53602

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 16742 · function

```
UEngine::TrimMemory::__anond22f5df53602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 16742–16748

```
16741 Захват лямбды — []
16743 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
16744 Ветка препроцессора — #if !WITH_EDITOR
16745   Вызывает GetRendererModule().ReleaseVirtualTexturePendingResources()
16747 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
```

<a id="sym-1359071"></a>

## UEngine::BlockTillLevelStreamingCompleted

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 16755 · function

```
void UEngine::BlockTillLevelStreamingCompleted(UWorld * InWorld)
```

AST · строки 16755–16761

```
16757 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UEngine_BlockTillLevelStreamingCompleted)
16759 Вызывает check(InWorld)
16760 Вызывает InWorld->BlockTillLevelStreamingCompleted()
```

<a id="sym-1359072"></a>

## UEngine::CleanupPackagesToFullyLoad

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 16763 · function

```
void UEngine::CleanupPackagesToFullyLoad(FWorldContext & Context,EFullyLoadPackageType FullyLoadType,const FString & Tag)
```

AST · строки 16763–16782

```
16766 Цикл — for (int32 MapIndex = 0; MapIndex < Context.PackagesToFullyLoad.Num(); MapIndex++)
16768   Объявляет — FFullyLoadedPackagesInfo& PackagesInfo = Context.PackagesToFullyLoad[MapIndex];
16770   Если (PackagesInfo.FullyLoadType == FullyLoadType && (PackagesInfo.Tag == Tag || Tag == TEXT("")))
16773     Цикл — for (int32 ObjectIndex = 0; ObjectIndex < PackagesInfo.LoadedObjects.Num(); ObjectIndex++)
16776       Вызывает PackagesInfo.LoadedObjects[ObjectIndex]->RemoveFromRoot()
16779     Вызывает PackagesInfo.LoadedObjects.Empty()
```

<a id="sym-1359073"></a>

## UEngine::CancelPendingMapChange

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 16784 · function

```
void UEngine::CancelPendingMapChange(FWorldContext & Context)
```

AST · строки 16784–16799

```
16787 Вызывает Context.LevelsToLoadForPendingMapChange.Empty()
16788 Вызывает Context.LoadedLevelsForPendingMapChange.Empty()
16791 Записывает в Context.PendingMapChangeFailureDescription значение TEXT("")
16792 Записывает в Context.bShouldCommitPendingMapChange значение false
16795 Если ( Context.World() )
16797   Вызывает Context.World()->PreparingLevelNames.Empty()
```

<a id="sym-1359074"></a>

## UEngine::ClearDebugDisplayProperties

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 16802 · function

```
void UEngine::ClearDebugDisplayProperties()
```

AST · строки 16802–16824

```
16804 Цикл — for (int32 i = 0; i < GameViewport->DebugProperties.Num(); i++)
16806   Если (GameViewport->DebugProperties[i].Obj == NULL)
16808     Вызывает GameViewport->DebugProperties.RemoveAt(i, 1)
16809     Операция — i--
16811   Иначе
16813     Цикл — for (UObject* TestObj = GameViewport->DebugProperties[i].Obj; TestObj != NULL; TestObj = TestObj->GetOuter())
16815       Если (TestObj->IsA(ULevel::StaticClass()) || TestObj->IsA(UWorld::StaticClass()) || TestObj->IsA(AActor::StaticClass()))
16817         Вызывает GameViewport->DebugProperties.RemoveAt(i, 1)
16818         Операция — i--
16819         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1359075"></a>

## UEngine::MovePendingLevel

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 16826 · function

```
void UEngine::MovePendingLevel(FWorldContext & Context)
```

AST · строки 16826–16861

```
16828 Вызывает check(Context.World())
16829 Вызывает check(Context.PendingNetGame)
16831 Вызывает Context.World()->SetNetDriver(Context.PendingNetGame->NetDriver)
16833 Объявляет — UNetDriver* NetDriver = Context.PendingNetGame->NetDriver;
16834 Если (NetDriver)
16837   Вызывает NetDriver->SetNetDriverName(NAME_GameNetDriver)
16838   Вызывает NetDriver->SetWorld(Context.World())
16840   Объявляет — FLevelCollection& SourceLevels = Context.World()->FindOrAddCollectionByType(ELevelCollectionType::DynamicSourceLevels);
16841   Вызывает SourceLevels.SetNetDriver(NetDriver)
16843   Если (FLevelCollection* StaticLevels = Context.World()->FindCollectionByType(ELevelCollectionType::StaticLevels))
16845     Вызывает StaticLevels->SetNetDriver(NetDriver)
16850 Если (UDemoNetDriver* DemoNetDriver = Context.PendingNetGame->GetDemoNetDriver())
16852   Вызывает DemoNetDriver->SetWorld(Context.World())
16853   Вызывает Context.World()->SetDemoNetDriver(DemoNetDriver)
16855   Объявляет — FLevelCollection& MainLevels = Context.World()->FindOrAddCollectionByType(ELevelCollectionType::DynamicSourceLevels);
16856   Вызывает MainLevels.SetDemoNetDriver(DemoNetDriver)
16860 Вызывает Context.World()->SetNavigationSystem(nullptr)
```

<a id="sym-1359076"></a>

## UEngine::LoadPackagesFully

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 16863 · function

```
void UEngine::LoadPackagesFully(UWorld * InWorld,EFullyLoadPackageType FullyLoadType,const FString & Tag)
```

AST · строки 16863–16942

```
16865 Объявляет — FWorldContext &Context = GetWorldContextFromWorldChecked(InWorld);
16869 Цикл — for (int32 MapIndex = ((Tag == TEXT("___TAILONLY___")) ? Context.PackagesToFullyLoad.Num() - 1 : 0); MapIndex < Context.PackagesToFullyLoad.Num(); MapIndex++)
16871   Объявляет — FFullyLoadedPackagesInfo& PackagesInfo = Context.PackagesToFullyLoad[MapIndex];
16880   Если (PackagesInfo.FullyLoadType == FullyLoadType && (PackagesInfo.Tag == Tag || Tag == TEXT("") || Tag == TEXT("___TAILONLY___")))
16883     Цикл — for (int32 PackageIndex = 0; PackageIndex < PackagesInfo.PackagesToLoad.Num(); PackageIndex++)
16888       Объявляет — FString SFPackageName = PackagesInfo.PackagesToLoad[PackageIndex].ToString() + STANDALONE_SEEKFREE_SUFFIX;
16889       Объявляет — bool bFoundFile = false;
16890       Объявляет — FString PackagePath;
16891       Если (FPackageName::DoesPackageExist(SFPackageName, &PackagePath))
16893         Записывает в bFoundFile значение true
16895       Иначе
16895         Если ( (FPackageName::DoesPackageExist(PackagesInfo.PackagesToLoad[PackageIndex].ToString(), &PackagePath)) )
16897           Записывает в bFoundFile значение true
16899       Если (bFoundFile)
16904         Объявляет — UPackage* Package = LoadPackage(NULL, *PackagePath, 0);
16907         Вызывает Package->AddToRoot()
16910         Вызывает PackagesInfo.LoadedObjects.Add(Package)
16913         Цикл — for (TObjectIterator<UObject> It; It; ++It)
16915           Если (It->IsIn(Package))
16918             Вызывает It->AddToRoot()
16921             Вызывает PackagesInfo.LoadedObjects.Add(*It)
16925       Иначе
16927         Вызывает UE_LOGF(LogEngine, Log, "Failed to find Package %ls to FullyLoad [FullyLoadType = %d, Tag = %ls]", *PackagesInfo.PackagesToLoad[PackageIndex].ToString(), (int32)FullyLoadType, *Tag)
```

<a id="sym-1359077"></a>

## UEngine::UpdateTransitionType

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 16945 · function

```
void UEngine::UpdateTransitionType(UWorld * CurrentWorld)
```

AST · строки 16945–16972

```
16948 Если (TransitionType == ETransitionType::Connecting)
16951   Записывает в TransitionType значение ETransitionType::None
16953   Объявляет — FWorldContext &Context = GetWorldContextFromWorldChecked(CurrentWorld);
16954   Если (Context.OwningGameInstance != NULL)
16956     Цикл — for(auto It = Context.OwningGameInstance->GetLocalPlayerIterator(); It; ++It)
16958       Если (!(*It)->PlayerController)
16961         Записывает в TransitionType значение ETransitionType::Connecting
16962         Выходит из ближайшего цикла или switch — break;
16967 Иначе
16967   Если (TransitionType == ETransitionType::None || TransitionType == ETransitionType::Paused)
16970     Записывает в TransitionType значение (CurrentWorld->GetWorldSettings()->GetPauserPlayerState() != NULL) ? ETransitionType::Paused : ETransitionType::None
```

<a id="sym-1359078"></a>

## UEngine::CreateNewWorldContext

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 16974 · function

```
FWorldContext & UEngine::CreateNewWorldContext(EWorldType::Type WorldType)
```

Границы Ctags · строки 16974–16982

```
16976 Объявляет — FWorldContext* NewWorldContext = new FWorldContext;
16977 Вызывает WorldList.Add(NewWorldContext)
16978 Записывает в NewWorldContext->WorldType значение WorldType
16979 Записывает в NewWorldContext->ContextHandle значение FName(*FString::Printf(TEXT("Context_%d"), NextWorldContextHandle++))
16981 Возвращает *NewWorldContext
```

<a id="sym-1359079"></a>

## HandleInvalidWorldContext

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 16984 · function

```
FWorldContext & HandleInvalidWorldContext()
```

Границы Ctags · строки 16984–16993

```
16986 Если (!IsRunningCommandlet())
16988   Вызывает UE_LOGF(LogLoad, Error, "WorldContext requested with invalid context object." )
16989   Вызывает check(false)
16992 Возвращает GEngine->CreateNewWorldContext(EWorldType::None)
```

<a id="sym-1359080"></a>

## UEngine::GetWorldContextFromHandle

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 16995 · function

```
FWorldContext * UEngine::GetWorldContextFromHandle(const FName WorldContextHandle)
```

AST · строки 16995–17005

```
16997 Перебор — for (FWorldContext& WorldContext : WorldList)
16999   Если (WorldContext.ContextHandle == WorldContextHandle)
17001     Возвращает &WorldContext
17004 Возвращает nullptr
```

<a id="sym-1359081"></a>

## UEngine::GetWorldContextFromHandle

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17007 · function

```
const FWorldContext * UEngine::GetWorldContextFromHandle(const FName WorldContextHandle) const
```

AST · строки 17007–17017

```
17009 Перебор — for (const FWorldContext& WorldContext : WorldList)
17011   Если (WorldContext.ContextHandle == WorldContextHandle)
17013     Возвращает &WorldContext
17016 Возвращает nullptr
```

<a id="sym-1359082"></a>

## UEngine::GetWorldContextFromHandleChecked

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17019 · function

```
FWorldContext & UEngine::GetWorldContextFromHandleChecked(const FName WorldContextHandle)
```

Границы Ctags · строки 17019–17028

```
17021 Если (FWorldContext* WorldContext = GetWorldContextFromHandle(WorldContextHandle))
17023   Возвращает *WorldContext
17026 Вызывает UE_LOGF(LogLoad, Warning, "WorldContext requested with invalid context handle %ls", *WorldContextHandle.ToString())
17027 Возвращает HandleInvalidWorldContext()
```

<a id="sym-1359083"></a>

## UEngine::GetWorldContextFromHandleChecked

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17030 · function

```
const FWorldContext & UEngine::GetWorldContextFromHandleChecked(const FName WorldContextHandle) const
```

Границы Ctags · строки 17030–17039

```
17032 Если (const FWorldContext* WorldContext = GetWorldContextFromHandle(WorldContextHandle))
17034   Возвращает *WorldContext
17037 Вызывает UE_LOGF(LogLoad, Warning, "WorldContext requested with invalid context handle %ls", *WorldContextHandle.ToString())
17038 Возвращает HandleInvalidWorldContext()
```

<a id="sym-1359084"></a>

## UEngine::GetWorldContextFromWorld

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17041 · function

```
FWorldContext * UEngine::GetWorldContextFromWorld(const UWorld * InWorld)
```

AST · строки 17041–17051

```
17043 Перебор — for (FWorldContext& WorldContext : WorldList)
17045   Если (WorldContext.World() == InWorld)
17047     Возвращает &WorldContext
17050 Возвращает nullptr
```

<a id="sym-1359085"></a>

## UEngine::GetWorldContextFromWorld

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17053 · function

```
const FWorldContext * UEngine::GetWorldContextFromWorld(const UWorld * InWorld) const
```

AST · строки 17053–17063

```
17055 Перебор — for (const FWorldContext& WorldContext : WorldList)
17057   Если (WorldContext.World() == InWorld)
17059     Возвращает &WorldContext
17062 Возвращает nullptr
```

<a id="sym-1359086"></a>

## UEngine::GetWorldContextFromWorldChecked

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17065 · function

```
FWorldContext & UEngine::GetWorldContextFromWorldChecked(const UWorld * InWorld)
```

Границы Ctags · строки 17065–17072

```
17067 Если (FWorldContext* WorldContext = GetWorldContextFromWorld(InWorld))
17069   Возвращает *WorldContext
17071 Возвращает HandleInvalidWorldContext()
```

<a id="sym-1359087"></a>

## UEngine::GetWorldContextFromWorldChecked

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17074 · function

```
const FWorldContext & UEngine::GetWorldContextFromWorldChecked(const UWorld * InWorld) const
```

Границы Ctags · строки 17074–17081

```
17076 Если (const FWorldContext* WorldContext = GetWorldContextFromWorld(InWorld))
17078   Возвращает *WorldContext
17080 Возвращает HandleInvalidWorldContext()
```

<a id="sym-1359088"></a>

## UEngine::GameViewportForWorld

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17083 · function

```
UGameViewportClient * UEngine::GameViewportForWorld(const UWorld * InWorld) const
```

AST · строки 17083–17087

```
17085 Объявляет — const FWorldContext* Context = GetWorldContextFromWorld(InWorld);
17086 Возвращает (Context ? Context->GameViewport : NULL)
```

<a id="sym-1359089"></a>

## UEngine::SetIsVanillaProduct

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17089 · function

```
void UEngine::SetIsVanillaProduct(bool bInIsVanillaProduct)
```

AST · строки 17089–17099

```
17092 Объявляет — static bool bFirstCall = true;
17093 Если (bFirstCall || bInIsVanillaProduct != bIsVanillaProduct)
17095   Записывает в bFirstCall значение false
17096   Записывает в bIsVanillaProduct значение bInIsVanillaProduct
17097   Вызывает FCoreDelegates::IsVanillaProductChanged.Broadcast(bIsVanillaProduct)
```

<a id="sym-1359090"></a>

## UEngine::GetWorldContextFromGameViewport

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17101 · function

```
FWorldContext * UEngine::GetWorldContextFromGameViewport(const UGameViewportClient * InViewport)
```

AST · строки 17101–17111

```
17103 Перебор — for (FWorldContext& WorldContext : WorldList)
17105   Если (WorldContext.GameViewport == InViewport)
17107     Возвращает &WorldContext
17110 Возвращает nullptr
```

<a id="sym-1359091"></a>

## UEngine::GetWorldContextFromGameViewport

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17113 · function

```
const FWorldContext * UEngine::GetWorldContextFromGameViewport(const UGameViewportClient * InViewport) const
```

AST · строки 17113–17123

```
17115 Перебор — for (const FWorldContext& WorldContext : WorldList)
17117   Если (WorldContext.GameViewport == InViewport)
17119     Возвращает &WorldContext
17122 Возвращает nullptr
```

<a id="sym-1359092"></a>

## UEngine::GetWorldContextFromGameViewportChecked

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17125 · function

```
FWorldContext & UEngine::GetWorldContextFromGameViewportChecked(const UGameViewportClient * InViewport)
```

Границы Ctags · строки 17125–17132

```
17127 Если (FWorldContext* WorldContext = GetWorldContextFromGameViewport(InViewport))
17129   Возвращает *WorldContext
17131 Возвращает HandleInvalidWorldContext()
```

<a id="sym-1359093"></a>

## UEngine::GetWorldContextFromGameViewportChecked

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17134 · function

```
const FWorldContext & UEngine::GetWorldContextFromGameViewportChecked(const UGameViewportClient * InViewport) const
```

Границы Ctags · строки 17134–17141

```
17136 Если (const FWorldContext* WorldContext = GetWorldContextFromGameViewport(InViewport))
17138   Возвращает *WorldContext
17140 Возвращает HandleInvalidWorldContext()
```

<a id="sym-1359094"></a>

## UEngine::GetWorldContextFromPendingNetGame

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17143 · function

```
FWorldContext * UEngine::GetWorldContextFromPendingNetGame(const UPendingNetGame * InPendingNetGame)
```

AST · строки 17143–17153

```
17145 Перебор — for (FWorldContext& WorldContext : WorldList)
17147   Если (WorldContext.PendingNetGame == InPendingNetGame)
17149     Возвращает &WorldContext
17152 Возвращает nullptr
```

<a id="sym-1359095"></a>

## UEngine::GetWorldContextFromPendingNetGame

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17155 · function

```
const FWorldContext * UEngine::GetWorldContextFromPendingNetGame(const UPendingNetGame * InPendingNetGame) const
```

AST · строки 17155–17165

```
17157 Перебор — for (const FWorldContext& WorldContext : WorldList)
17159   Если (WorldContext.PendingNetGame == InPendingNetGame)
17161     Возвращает &WorldContext
17164 Возвращает nullptr
```

<a id="sym-1359096"></a>

## UEngine::GetWorldContextFromPendingNetGameChecked

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17167 · function

```
FWorldContext & UEngine::GetWorldContextFromPendingNetGameChecked(const UPendingNetGame * InPendingNetGame)
```

Границы Ctags · строки 17167–17174

```
17169 Если (FWorldContext* WorldContext = GetWorldContextFromPendingNetGame(InPendingNetGame))
17171   Возвращает *WorldContext
17173 Возвращает HandleInvalidWorldContext()
```

<a id="sym-1359097"></a>

## UEngine::GetWorldContextFromPendingNetGameChecked

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17176 · function

```
const FWorldContext & UEngine::GetWorldContextFromPendingNetGameChecked(const UPendingNetGame * InPendingNetGame) const
```

Границы Ctags · строки 17176–17183

```
17178 Если (const FWorldContext* WorldContext = GetWorldContextFromPendingNetGame(InPendingNetGame))
17180   Возвращает *WorldContext
17182 Возвращает HandleInvalidWorldContext()
```

<a id="sym-1359098"></a>

## UEngine::GetWorldContextFromPendingNetGameNetDriver

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17185 · function

```
FWorldContext * UEngine::GetWorldContextFromPendingNetGameNetDriver(const UNetDriver * InPendingNetDriver)
```

AST · строки 17185–17195

```
17187 Перебор — for (FWorldContext& WorldContext : WorldList)
17189   Если (WorldContext.PendingNetGame && WorldContext.PendingNetGame->NetDriver == InPendingNetDriver)
17191     Возвращает &WorldContext
17194 Возвращает nullptr
```

<a id="sym-1359099"></a>

## UEngine::GetWorldContextFromPendingNetGameNetDriver

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17197 · function

```
const FWorldContext * UEngine::GetWorldContextFromPendingNetGameNetDriver(const UNetDriver * InPendingNetDriver) const
```

AST · строки 17197–17207

```
17199 Перебор — for (const FWorldContext& WorldContext : WorldList)
17201   Если (WorldContext.PendingNetGame && WorldContext.PendingNetGame->NetDriver == InPendingNetDriver)
17203     Возвращает &WorldContext
17206 Возвращает nullptr
```

<a id="sym-1359100"></a>

## UEngine::GetWorldContextFromPendingNetGameNetDriverChecked

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17209 · function

```
FWorldContext & UEngine::GetWorldContextFromPendingNetGameNetDriverChecked(const UNetDriver * InPendingNetDriver)
```

Границы Ctags · строки 17209–17216

```
17211 Если (FWorldContext* WorldContext = GetWorldContextFromPendingNetGameNetDriver(InPendingNetDriver))
17213   Возвращает *WorldContext
17215 Возвращает HandleInvalidWorldContext()
```

<a id="sym-1359101"></a>

## UEngine::GetWorldContextFromPendingNetGameNetDriverChecked

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17218 · function

```
const FWorldContext & UEngine::GetWorldContextFromPendingNetGameNetDriverChecked(const UNetDriver * InPendingNetDriver) const
```

Границы Ctags · строки 17218–17225

```
17220 Если (const FWorldContext* WorldContext = GetWorldContextFromPendingNetGameNetDriver(InPendingNetDriver))
17222   Возвращает *WorldContext
17224 Возвращает HandleInvalidWorldContext()
```

<a id="sym-1359102"></a>

## UEngine::GetWorldContextFromPIEInstance

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17227 · function

```
FWorldContext * UEngine::GetWorldContextFromPIEInstance(const int32 PIEInstance)
```

AST · строки 17227–17237

```
17229 Перебор — for (FWorldContext& WorldContext : WorldList)
17231   Если (WorldContext.WorldType == EWorldType::PIE && WorldContext.PIEInstance == PIEInstance)
17233     Возвращает &WorldContext
17236 Возвращает nullptr
```

<a id="sym-1359103"></a>

## UEngine::GetWorldContextFromPIEInstance

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17239 · function

```
const FWorldContext * UEngine::GetWorldContextFromPIEInstance(const int32 PIEInstance) const
```

AST · строки 17239–17249

```
17241 Перебор — for (const FWorldContext& WorldContext : WorldList)
17243   Если (WorldContext.WorldType == EWorldType::PIE && WorldContext.PIEInstance == PIEInstance)
17245     Возвращает &WorldContext
17248 Возвращает nullptr
```

<a id="sym-1359104"></a>

## UEngine::GetWorldContextFromPIEInstanceChecked

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17251 · function

```
FWorldContext & UEngine::GetWorldContextFromPIEInstanceChecked(const int32 PIEInstance)
```

Границы Ctags · строки 17251–17258

```
17253 Если (FWorldContext* WorldContext = GetWorldContextFromPIEInstance(PIEInstance))
17255   Возвращает *WorldContext
17257 Возвращает HandleInvalidWorldContext()
```

<a id="sym-1359105"></a>

## UEngine::GetWorldContextFromPIEInstanceChecked

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17260 · function

```
const FWorldContext & UEngine::GetWorldContextFromPIEInstanceChecked(const int32 PIEInstance) const
```

Границы Ctags · строки 17260–17267

```
17262 Если (const FWorldContext* WorldContext = GetWorldContextFromPIEInstance(PIEInstance))
17264   Возвращает *WorldContext
17266 Возвращает HandleInvalidWorldContext()
```

<a id="sym-1359106"></a>

## UEngine::GetCurrentPlayWorld

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17269 · function

```
UWorld * UEngine::GetCurrentPlayWorld(UWorld * PossiblePlayWorld) const
```

AST с фрагментами · строки 17269–17323

```
17271 Объявляет — UWorld* BestWorld = nullptr;
17272 Перебор — for (const FWorldContext& WorldContext : WorldList)
17274   Если (PossiblePlayWorld && WorldContext.World() == PossiblePlayWorld)
17277     Если (WorldContext.WorldType == EWorldType::Game)
17279       Возвращает WorldContext.World()
17282     Ветка препроцессора — #if WITH_EDITOR
17283       Если (WorldContext.WorldType == EWorldType::PIE)
17286         Если (UE::GetPlayInEditorID() == -1 || UE::GetPlayInEditorID() == WorldContext.PIEInstance)
17288           Возвращает WorldContext.World()
17290         Иначе
17293           Вызывает UE_LOGF(LogEngine, Warning, "GetCurrentPlayWorld failed with ambiguous PIE world! GPlayInEditorID %d does not match %ls", UE::GetPlayInEditorID(), *PossiblePlayWorld->GetPathName())
17299     Возвращает nullptr
17302   Если (BestWorld)
17305     Переходит к следующей итерации — continue;
17309   Если (WorldContext.WorldType == EWorldType::Game)
17311     Записывает в BestWorld значение WorldContext.World()
17313   Ветка препроцессора — #if WITH_EDITOR
17315     Объявляет — else if (WorldContext.WorldType == EWorldType::PIE && UE::GetPlayInEditorID() != -1 && UE::GetPlayInEditorID() == WorldContext.PIEInstance)
17317     Записывает в BestWorld значение WorldContext.World()
17322 Возвращает BestWorld
```

<a id="sym-1359107"></a>

## UEngine::PendingNetGameFromWorld

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17325 · function

```
UPendingNetGame * UEngine::PendingNetGameFromWorld(UWorld * InWorld)
```

AST · строки 17325–17328

```
17327 Возвращает GetWorldContextFromWorldChecked(InWorld).PendingNetGame
```

<a id="sym-1359108"></a>

## UEngine::DestroyWorldContext

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17330 · function

```
void UEngine::DestroyWorldContext(UWorld * InWorld)
```

AST · строки 17330–17344

```
17332 Цикл — for (int32 idx=0; idx < WorldList.Num(); ++idx)
17334   Если (WorldList[idx].World() == InWorld)
17336     Вызывает WorldContextDestroyedEvent.Broadcast(WorldList[idx])
17339     Вызывает WorldList[idx].SetCurrentWorld(NULL)
17340     Вызывает WorldList.RemoveAt(idx)
17341     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1359109"></a>

## UEngine::WorldHasValidContext

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17346 · function

```
bool UEngine::WorldHasValidContext(UWorld * InWorld)
```

AST · строки 17346–17349

```
17348 Возвращает (GetWorldContextFromWorld(InWorld) != NULL)
```

<a id="sym-1359110"></a>

## UEngine::IsWorldDuplicate

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17351 · function

```
bool UEngine::IsWorldDuplicate(const UWorld * const InWorld)
```

AST · строки 17351–17373

```
17354 Перебор — for (const FWorldContext& Context : WorldList)
17356   Если (Context.World())
17358     Объявляет — const FLevelCollection* const Collection = Context.World()->FindCollectionByType(ELevelCollectionType::DynamicDuplicatedLevels);
17359     Если (Collection)
17361       Перебор — for (const ULevel* const Level : Collection->GetLevels())
17363         Если (Level->GetOuter() == InWorld)
17365           Возвращает true
17372 Возвращает false
```

<a id="sym-1359111"></a>

## UEngine::CheckAndHandleStaleWorldObjectReferences

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17375 · function

```
void UEngine::CheckAndHandleStaleWorldObjectReferences(FWorldContext * WorldContext)
```

AST · строки 17375–17481

```
17377 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CheckAndHandleStaleWorldObjectReferences)
17380 Объявляет — TArray<UObject*> LeakedObjects;
17381 Объявляет — TSet<UPackage*> LeakedPackages;
17382 Цикл — for( TObjectIterator<UWorld> It; It; ++It )
17384   Объявляет — UWorld* World = *It;
17385   Объявляет — const bool bIsPersistentWorldType = (World->WorldType == EWorldType::Inactive) || (World->WorldType == EWorldType::EditorPreview);
17386   Если (!bIsPersistentWorldType && !WorldHasValidContext(World))
17388     Если ((World->PersistentLevel == nullptr || !WorldHasValidContext(World->PersistentLevel->OwningWorld)) && !IsWorldDuplicate(World))
17390       Вызывает LeakedObjects.Add(World)
17391       Вызывает LeakedPackages.Add(World->GetPackage())
17396 Если (WorldContext)
17398   Перебор — for (FObjectKey Key : WorldContext->GarbageObjectsToVerify)
17400     Если (UObject* Obj = Key.ResolveObjectPtrEvenIfGarbage())
17402       Вызывает LeakedObjects.Add(Obj)
17405   Вызывает WorldContext->GarbageObjectsToVerify.Reset()
17408 Если (LeakedObjects.Num())
17410   Вызывает UE_LOGF(LogLoad, Error, "Some previously active worlds or related objects were not cleaned up by garbage collection!")
17411   Вызывает UE_LOGF(LogLoad, Error, "Once a world has become active, it cannot be reused and must be destroyed and reloaded.")
17413   Если (GVerifyLoadMapWorldCleanup_Severity != 0)
17415     Объявляет — EPrintStaleReferencesOptions Options = EPrintStaleReferencesOptions::None;
17416     Выбор ветви — switch (GVerifyLoadMapWorldCleanup_Severity)
17418       Ветка 3
17419         Записывает в Options значение EPrintStaleReferencesOptions::Fatal
17420         Выходит из ближайшего цикла или switch — break;
17421       Ветка 2
17422         Записывает в Options значение EPrintStaleReferencesOptions::Ensure | EPrintStaleReferencesOptions::Error
17423         Выходит из ближайшего цикла или switch — break;
17424       Ветка 1
17425       Ветка default
17426         Записывает в Options значение EPrintStaleReferencesOptions::Error
17427         Выходит из ближайшего цикла или switch — break;
17430     Если (UObjectBaseUtility::IsGarbageEliminationEnabled())
17432       Записывает в Options значение EPrintStaleReferencesOptions::Fatal
17435     Если (GVerifyLoadMapWorldCleanup_TraceMode == 0)
17437       Обновляет Options операцией |= с EPrintStaleReferencesOptions::Minimal
17442     Если (!(Options & EPrintStaleReferencesOptions::Minimal))
17444       Цикл — for (int32 i = LeakedObjects.Num() - 1; i >= 0; --i)
17446         Объявляет — UObject* LeakedObject = LeakedObjects[i];
17447         Если (UWorld* World = Cast<UWorld>(LeakedObject))
17449           Если (!World->PersistentLevel || World->PersistentLevel->OwningWorld == World)
17451             Переходит к следующей итерации — continue;
17454           Если (LeakedObjects.Contains(World->PersistentLevel->OwningWorld))
17456             Вызывает LeakedObjects.RemoveAt(i, EAllowShrinking::No)
17462     Вызывает UE_LOGF(LogLoad, Error, "Dumping reference chains:")
17463     Вызывает FReferenceChainSearch::FindAndPrintStaleReferencesToObjects(LeakedObjects, Options)
17466   Если (!UObjectBaseUtility::IsGarbageEliminationEnabled())
17468     Вызывает UE_LOGF(LogLoad, Warning, "Renaming leaked objects in case they need to be reloaded.")
17469     Перебор — for (UPackage* Pkg : LeakedPackages)
17471       Вызывает FCoreUObjectInternalDelegates::GetOnLeakedPackageRenameDelegate().Broadcast(Pkg)
17472       Объявляет — FName BaseName = FName(Pkg->GetFName(), NAME_NO_NUMBER_INTERNAL);
17473       Объявляет — TStringBuilder<NAME_SIZE> Builder;
17474       Операция — Builder << TEXT("/Leaked")
17475       Операция — Builder << BaseName
17476       Объявляет — FName NewName = MakeUniqueObjectName(nullptr, Pkg->GetClass(), FName(*Builder));
17477       Вызывает Pkg->Rename(*NewName.ToString(), nullptr, REN_DontCreateRedirectors | REN_DoNotDirty | REN_AllowPackageLinkerMismatch)
```

<a id="sym-1359112"></a>

## AsyncMapChangeLevelLoadCompletionCallback

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17493 · function

```
void AsyncMapChangeLevelLoadCompletionCallback(const FName & PackageName,UPackage * LevelPackage,EAsyncLoadingResult::Type Result,FName InWorldHandle)
```

AST · строки 17493–17536

```
17495 Объявляет — FWorldContext &Context = GEngine->GetWorldContextFromHandleChecked( InWorldHandle );
17497 Если ( LevelPackage )
17500   Объявляет — UWorld* World = UWorld::FindWorldInPackage(LevelPackage);
17503   Если ( !World )
17505     Записывает в World значение UWorld::FollowWorldRedirectorInPackage(LevelPackage)
17506     Если ( World )
17508       Записывает в LevelPackage значение World->GetOutermost()
17512   Объявляет — ULevel* Level = World ? ToRawPtr(World->PersistentLevel) : nullptr;
17515   Если ( !Level )
17518     Записывает в Context.PendingMapChangeFailureDescription значение FString::Printf(TEXT("Couldn't find level in package %s"), *LevelPackage->GetName())
17519     Вызывает UE_LOGF(LogEngine, Error, "ERROR ERROR %ls was not found in the PackageCache It must exist or the Level Loading Action will FAIL!!!! ", *LevelPackage->GetName() )
17520     Вызывает UE_LOGF(LogEngine, Warning, "%ls", *Context.PendingMapChangeFailureDescription )
17521     Вызывает UE_LOGF(LogEngine, Error, "ERROR ERROR %ls was not found in the PackageCache It must exist or the Level Loading Action will FAIL!!!! ", *LevelPackage->GetName() )
17525   Вызывает Context.LoadedLevelsForPendingMapChange.Add( Level )
17527 Иначе
17530   Вызывает Context.LoadedLevelsForPendingMapChange.Add( nullptr )
17531   Вызывает UE_LOGF(LogEngine, Warning, "NULL LevelPackage as argument to AsyncMapChangeLevelCompletionCallback" )
17534 Вызывает STAT_ADD_CUSTOMMESSAGE_NAME( STAT_NamedMarker, *(FString( TEXT( "PrepareMapChangeComplete - " ) + PackageName.ToString() )) )
17535 Вызывает TRACE_BOOKMARK(TEXT("PrepareMapChangeComplete - %s"), *PackageName.ToString())
```

<a id="sym-1359113"></a>

## UEngine::PrepareMapChange

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17539 · function

```
bool UEngine::PrepareMapChange(FWorldContext & Context,const TArray<FName> & LevelNames)
```

AST · строки 17539–17594

```
17542 Записывает в Context.World()->bIsLevelStreamingFrozen значение false
17545 Если ( !IsPreparingMapChange(Context) )
17547   Вызывает Context.LevelsToLoadForPendingMapChange.Reset()
17548   Вызывает Context.LevelsToLoadForPendingMapChange.Append(LevelNames)
17550   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
17552     Перебор — for (const FName& LevelName : Context.LevelsToLoadForPendingMapChange)
17554       Если ( !FPackageName::DoesPackageExist( LevelName.ToString() ) )
17556         Вызывает Context.LevelsToLoadForPendingMapChange.Empty()
17557         Записывает в Context.PendingMapChangeFailureDescription значение FString::Printf(TEXT("Couldn't find package for level '%s'"), *LevelName.ToString())
17559         Вызывает UE_LOGF(LogEngine, Warning, "PREPAREMAPCHANGE: %ls", *Context.PendingMapChangeFailureDescription)
17562         Объявляет — extern bool GIsPrepareMapChangeBroken;
17563         Записывает в GIsPrepareMapChangeBroken значение true
17565         Возвращает false
17572   Если (Context.World() != nullptr)
17574     Записывает в Context.World()->PreparingLevelNames значение LevelNames
17578   Перебор — for (const FName& LevelName : Context.LevelsToLoadForPendingMapChange)
17580     Вызывает STAT_ADD_CUSTOMMESSAGE_NAME( STAT_NamedMarker, *(FString( TEXT( "PrepareMapChange - " ) + LevelName.ToString() )) )
17581     Вызывает TRACE_BOOKMARK(TEXT("PrepareMapChange - %s"), *LevelName.ToString())
17582     Вызывает LoadPackageAsync(LevelName.ToString(), FLoadPackageAsyncDelegate::CreateStatic(&AsyncMapChangeLevelLoadCompletionCallback, Context.ContextHandle) )
17587   Возвращает true
17589 Иначе
17591   Записывает в Context.PendingMapChangeFailureDescription значение TEXT("Current map change still in progress")
17592   Возвращает false
```

<a id="sym-1359114"></a>

## UEngine::GetMapChangeFailureDescription

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17597 · function

```
FString UEngine::GetMapChangeFailureDescription(FWorldContext & Context)
```

AST · строки 17597–17600

```
17599 Возвращает Context.PendingMapChangeFailureDescription
```

<a id="sym-1359115"></a>

## UEngine::IsPreparingMapChange

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17603 · function

```
bool UEngine::IsPreparingMapChange(FWorldContext & Context)
```

AST · строки 17603–17606

```
17605 Возвращает Context.LevelsToLoadForPendingMapChange.Num() > 0
```

<a id="sym-1359116"></a>

## UEngine::IsReadyForMapChange

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17609 · function

```
bool UEngine::IsReadyForMapChange(FWorldContext & Context)
```

AST · строки 17609–17612

```
17611 Возвращает IsPreparingMapChange(Context) && (Context.LevelsToLoadForPendingMapChange.Num() == Context.LoadedLevelsForPendingMapChange.Num())
```

<a id="sym-1359117"></a>

## UEngine::ConditionalCommitMapChange

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17615 · function

```
void UEngine::ConditionalCommitMapChange(FWorldContext & Context)
```

AST · строки 17615–17641

```
17618 Если ( Context.bShouldCommitPendingMapChange && IsPreparingMapChange(Context) )
17621   Если ( !IsReadyForMapChange(Context) )
17623     Вызывает FlushAsyncLoading()
17624     Вызывает check( IsReadyForMapChange(Context) )
17628   Если (!CommitMapChange(Context.World()))
17630     Вызывает UE_LOGF(LogEngine, Warning, "Committing map change via %ls was not successful: %ls", *GetFullName(), *GetMapChangeFailureDescription(Context))
17633   Иначе
17635     Вызывает UE_LOGF(LogEngine, Log, "Committed map change via %ls", *GetFullName())
17639   Записывает в Context.bShouldCommitPendingMapChange значение false
```

<a id="sym-1359118"></a>

## FPendingStreamingLevelHolder::AddReferencedObjects

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17649 · function

```
void FPendingStreamingLevelHolder::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами  Levels . Сам вызов записан как отдельная инструкция.

AST · строки 17649–17652

```
17651 Вызывает Collector.AddReferencedObjects( Levels )
```

<a id="sym-1359119"></a>

## FPendingStreamingLevelHolder::GetReferencerName

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17654 · function

```
FString FPendingStreamingLevelHolder::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FPendingStreamingLevelHolder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17654–17657

```
17656 Возвращает TEXT("FPendingStreamingLevelHolder")
```

<a id="sym-1359120"></a>

## UEngine::CommitMapChange

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17661 · function

```
bool UEngine::CommitMapChange(FWorldContext & Context)
```

AST · строки 17661–17909

```
17663 Если (!IsPreparingMapChange(Context))
17665   Записывает в Context.PendingMapChangeFailureDescription значение TEXT("No map change is being prepared")
17666   Возвращает false
17668 Иначе
17668   Если (!IsReadyForMapChange(Context))
17670     Записывает в Context.PendingMapChangeFailureDescription значение TEXT("Map change is not ready yet")
17671     Возвращает false
17673   Иначе
17675     Вызывает check(Context.World())
17677     Объявляет — AGameModeBase* GameMode = Context.World()->GetAuthGameMode();
17680     Если (GameMode)
17683       Объявляет — FString PreviousMapName = Context.World()->PersistentLevel->GetOutermost()->GetName();
17684       Объявляет — FString NextMapName = Context.LevelsToLoadForPendingMapChange[0].ToString();
17687       Перебор — for (ULevelStreaming* LevelStreaming : Context.World()->GetStreamingLevels())
17689         Объявляет — ULevelStreamingPersistent* PersistentLevel = Cast<ULevelStreamingPersistent>(LevelStreaming);
17690         Если (PersistentLevel)
17692           Записывает в PreviousMapName значение PersistentLevel->GetWorldAssetPackageName()
17694           Выходит из ближайшего цикла или switch — break;
17697       Вызывает FGameDelegates::Get().GetPreCommitMapChangeDelegate().Broadcast(PreviousMapName, NextMapName)
17701     Объявляет — FPendingStreamingLevelHolder LevelHolder;
17702     Если (Context.PendingLevelStreamingStatusUpdates.Num() > 0)
17705       Цикл — for (TObjectIterator<UObject> It(true); It; ++It)
17707         Объявляет — ULevel* Level = Cast<ULevel>(*It);
17708         Если ( Level )
17710           Цикл — for (int32 i = 0; i < Context.PendingLevelStreamingStatusUpdates.Num(); i++)
17712             Если ( Level->GetOutermost()->GetFName() == Context.PendingLevelStreamingStatusUpdates[i].PackageName && (Context.PendingLevelStreamingStatusUpdates[i].bShouldBeLoaded || Context.PendingLevelStreamingStatusUpdates[i].bShouldBeVisible) )
17715               Вызывает LevelHolder.Levels.Add(Level)
17716               Выходит из ближайшего цикла или switch — break;
17724     Вызывает Context.World()->PreparingLevelNames.Empty()
17727     Перебор — for (ULevelStreaming* StreamingLevel : Context.World()->GetStreamingLevels())
17729       Если ( StreamingLevel )
17731         Вызывает StreamingLevel->SetIsRequestingUnloadAndRemoval(true)
17737     Объявляет — TGuardValue<bool> _FullGC(bGCPerformingFullPurge, true);
17738     Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS, true)
17742     Объявляет — FName FakePersistentLevelName = Context.LevelsToLoadForPendingMapChange[0];
17743     Объявляет — ULevel* FakePersistentLevel = nullptr;
17746     Записывает в Context.World()->CommittedPersistentLevelName значение FakePersistentLevelName
17749     Цикл — for( int32 LevelIndex=0; LevelIndex < Context.LoadedLevelsForPendingMapChange.Num(); LevelIndex++ )
17751       Объявляет — ULevel* Level = Context.LoadedLevelsForPendingMapChange[LevelIndex];
17754       Если ( Level && (FakePersistentLevelName == Level->GetOutermost()->GetFName()) )
17756         Записывает в FakePersistentLevel значение Level
17757         Выходит из ближайшего цикла или switch — break;
17760     Вызывает check( FakePersistentLevel )
17763     Объявляет — ULevelStreamingPersistent* LevelStreamingPersistent = NewObject<ULevelStreamingPersistent>( Context.World(), *FString::Printf(TEXT("LevelStreamingPersistent_%s"), *FakePersistentLevel->GetOutermost()->GetName()) );
17768     Вызывает Context.World()->AddStreamingLevel(LevelStreamingPersistent)
17771     Вызывает FStreamingLevelPrivateAccessor::SetLoadedLevel(LevelStreamingPersistent, FakePersistentLevel)
17772     Вызывает LevelStreamingPersistent->SetWorldAssetByPackageName(FakePersistentLevelName)
17774     Объявляет — UWorld* FakeWorld = CastChecked<UWorld>(FakePersistentLevel->GetOuter());
17778     Объявляет — TArray<ULevelStreaming*> StreamingLevelsToMove;
17779     Вызывает StreamingLevelsToMove.SetNumUninitialized(FakeWorld->GetStreamingLevels().Num())
17780     Цикл — for (int32 Index = FakeWorld->GetStreamingLevels().Num() - 1; Index >= 0; --Index)
17782       Объявляет — ULevelStreaming* const FakeWorldStreamingLevel = FakeWorld->GetStreamingLevels()[Index];
17783       Вызывает FakeWorldStreamingLevel->Rename(nullptr, Context.World(), REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
17784       Вызывает FakeWorld->RemoveStreamingLevelAt(Index)
17785       Записывает в StreamingLevelsToMove[Index] значение FakeWorldStreamingLevel
17789     Вызывает Context.World()->AddStreamingLevels(StreamingLevelsToMove)
17793     Перебор — for (ULevelStreaming* StreamingLevel : Context.World()->GetStreamingLevels())
17796       Если (StreamingLevel)
17798         Объявляет — bool bWasFound = false;
17800         Цикл — for (int32 LoadLevelIndex = 0; LoadLevelIndex < Context.LevelsToLoadForPendingMapChange.Num(); LoadLevelIndex++)
17802           Если (Context.LevelsToLoadForPendingMapChange[LoadLevelIndex] == StreamingLevel->GetWorldAssetPackageFName())
17804             Записывает в bWasFound значение true
17805             Выходит из ближайшего цикла или switch — break;
17810         Если (bWasFound)
17812           Вызывает StreamingLevel->SetShouldBeLoaded(true)
17813           Вызывает StreamingLevel->SetShouldBeVisible(true)
17815           Ветка препроцессора — #if WITH_SERVER_CODE
17816             Если (!Context.World()->IsNetMode(NM_Client))
17818               Объявляет — const bool bShouldBeLoaded = StreamingLevel->ShouldBeLoaded();
17819               Объявляет — const bool bShouldBeVisible = StreamingLevel->ShouldBeVisible();
17822               Цикл — for( FConstPlayerControllerIterator Iterator = Context.World()->GetPlayerControllerIterator(); Iterator; ++Iterator )
17824                 Если (APlayerController* PlayerController = Iterator->Get())
17826                   Вызывает PlayerController->LevelStreamingStatusChanged( StreamingLevel, bShouldBeLoaded, bShouldBeVisible, StreamingLevel->bShouldBlockOnLoad, StreamingLevel->bShouldBlockOnUnload, StreamingLevel->GetLevelLODIndex())
17844     Вызывает Context.World()->FlushLevelStreaming(EFlushLevelStreamingType::Visibility)
17848     Если (FAudioDevice* AudioDevice = Context.World()->GetAudioDeviceRaw())
17850       Вызывает AudioDevice->StopAllSounds()
17855     Объявляет — TGuardValue<bool> _FullGC(bGCPerformingFullPurge, true);
17856     Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS, true)
17860     Если (Context.PendingLevelStreamingStatusUpdates.Num() > 0)
17862       Перебор — for (const FLevelStreamingStatus& PendingUpdate : Context.PendingLevelStreamingStatusUpdates)
17864         Объявляет — ULevelStreaming*const* Found = Context.World()->GetStreamingLevels().FindByPredicate([&](ULevelStreaming* Level){ return Level && Level->GetWorldAssetPackageFName() == PendingUpdate.PackageName; });
17868         Если (Found)
17870           Вызывает (*Found)->SetShouldBeLoaded(PendingUpdate.bShouldBeLoaded)
17871           Вызывает (*Found)->SetShouldBeVisible(PendingUpdate.bShouldBeVisible)
17872           Вызывает (*Found)->SetLevelLODIndex(PendingUpdate.LODIndex)
17874         Иначе
17876           Вызывает UE_LOGF(LogStreaming, Log, "Unable to find streaming object %ls", *PendingUpdate.PackageName.ToString())
17880       Вызывает Context.PendingLevelStreamingStatusUpdates.Empty()
17882       Вызывает Context.World()->FlushLevelStreaming(EFlushLevelStreamingType::Full)
17884     Иначе
17887       Вызывает Context.World()->FlushLevelStreaming(EFlushLevelStreamingType::Visibility)
17891     Вызывает Context.World()->DelayStreamingVolumeUpdates(3)
17894     Вызывает Context.LevelsToLoadForPendingMapChange.Empty()
17895     Вызывает Context.LoadedLevelsForPendingMapChange.Empty()
17896     Записывает в Context.PendingMapChangeFailureDescription значение TEXT("")
17899     Вызывает IStreamingManager::Get().NotifyLevelChange()
17902     Если (GameMode)
17904       Вызывает FGameDelegates::Get().GetPostCommitMapChangeDelegate().Broadcast()
17907     Возвращает true
```

<a id="sym-1359121"></a>

## UEngine::CommitMapChange::__anond22f5df53702

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17864 · function

```
UEngine::CommitMapChange::__anond22f5df53702(ULevelStreaming* Level)
```

Лямбда AST · строки 17864–17866

```
17864 Захват лямбды — [&]
17865 Возвращает Level && Level->GetWorldAssetPackageFName() == PendingUpdate.PackageName
```

<a id="sym-1359122"></a>

## UEngine::AddNewPendingStreamingLevel

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17910 · function

```
void UEngine::AddNewPendingStreamingLevel(UWorld * InWorld,FName PackageName,bool bNewShouldBeLoaded,bool bNewShouldBeVisible,int32 LODIndex)
```

AST · строки 17910–17914

```
17912 Объявляет — FWorldContext &Context = GetWorldContextFromWorldChecked(InWorld);
17913 Операция — new(Context.PendingLevelStreamingStatusUpdates) FLevelStreamingStatus(PackageName, bNewShouldBeLoaded, bNewShouldBeVisible, LODIndex)
```

<a id="sym-1359123"></a>

## UEngine::ShouldCommitPendingMapChange

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17916 · function

```
bool UEngine::ShouldCommitPendingMapChange(const UWorld * InWorld) const
```

AST · строки 17916–17920

```
17918 Объявляет — const FWorldContext* WorldContext = GetWorldContextFromWorld(InWorld);
17919 Возвращает (WorldContext ? WorldContext->bShouldCommitPendingMapChange : false)
```

<a id="sym-1359124"></a>

## UEngine::SetShouldCommitPendingMapChange

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17922 · function

```
void UEngine::SetShouldCommitPendingMapChange(UWorld * InWorld,bool NewShouldCommitPendingMapChange)
```

AST · строки 17922–17926

```
17924 Объявляет — FWorldContext &Context = GetWorldContextFromWorldChecked(InWorld);
17925 Записывает в Context.bShouldCommitPendingMapChange значение NewShouldCommitPendingMapChange
```

<a id="sym-1359125"></a>

## UEngine::SeamlessTravelHandlerForWorld

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17928 · function

```
FSeamlessTravelHandler & UEngine::SeamlessTravelHandlerForWorld(UWorld * World)
```

Границы Ctags · строки 17928–17931

```
17930 Возвращает GetWorldContextFromWorldChecked(World).SeamlessTravelHandler
```

<a id="sym-1359126"></a>

## UEngine::LastURLFromWorld

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17933 · function

```
FURL & UEngine::LastURLFromWorld(UWorld * World)
```

Границы Ctags · строки 17933–17936

```
17935 Возвращает GetWorldContextFromWorldChecked(World).LastURL
```

<a id="sym-1359127"></a>

## UEngine::CreateGameUserSettings

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17938 · function

```
void UEngine::CreateGameUserSettings()
```

AST · строки 17938–17944

```
17940 Вызывает UGameUserSettings::LoadConfigIni()
17941 Записывает в GameUserSettings значение NewObject<UGameUserSettings>(GetTransientPackage(), GEngine->GameUserSettingsClass)
17942 Вызывает GameUserSettings->SetToDefaults()
17943 Вызывает GameUserSettings->LoadSettings()
```

<a id="sym-1359128"></a>

## UEngine::GetGameUserSettings

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17946 · function

```
const UGameUserSettings * UEngine::GetGameUserSettings() const
```

AST · строки 17946–17954

```
17948 Если (GameUserSettings == NULL)
17950   Объявляет — UEngine* ConstThis = const_cast< UEngine* >( this );
17951   Вызывает ConstThis->CreateGameUserSettings()
17953 Возвращает GameUserSettings
```

<a id="sym-1359129"></a>

## UEngine::GetGameUserSettings

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17956 · function

```
UGameUserSettings * UEngine::GetGameUserSettings()
```

AST · строки 17956–17963

```
17958 Если (GameUserSettings == NULL)
17960   Вызывает CreateGameUserSettings()
17962 Возвращает GameUserSettings
```

<a id="sym-1359130"></a>

## FCPFUOArchive::FCPFUOArchive

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17986 · function

```
FCPFUOArchive::FCPFUOArchive(bool bIncludeUntaggedDataIn)
```

AST · строки 17986–17989

```
17987 Инициализирует — : bIncludeUntaggedData(bIncludeUntaggedDataIn) , TaggedDataScope(0)
17989 Пустое тело функции.
```

<a id="sym-1359131"></a>

## FCPFUOArchive::FCPFUOArchive

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17991 · function

```
FCPFUOArchive::FCPFUOArchive(const FCPFUOArchive & DataSrc)
```

AST · строки 17991–17994

```
17992 Инициализирует — : bIncludeUntaggedData(DataSrc.bIncludeUntaggedData) , TaggedDataScope(0)
17994 Пустое тело функции.
```

<a id="sym-1359132"></a>

## FCPFUOArchive::OpenTaggedDataScope

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17997 · function

```
void FCPFUOArchive::OpenTaggedDataScope()
```

AST · строки 17997–17997

```
17997 Операция — ++TaggedDataScope
```

<a id="sym-1359133"></a>

## FCPFUOArchive::CloseTaggedDataScope

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 17998 · function

```
void FCPFUOArchive::CloseTaggedDataScope()
```

AST · строки 17998–17998

```
17998 Операция — --TaggedDataScope
```

<a id="sym-1359134"></a>

## FCPFUOArchive::IsSerializationEnabled

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18000 · function

```
bool FCPFUOArchive::IsSerializationEnabled()
```

AST · строки 18000–18003

```
18002 Возвращает bIncludeUntaggedData || (TaggedDataScope > 0)
```

<a id="sym-1359135"></a>

## FObjectCellWriter::FObjectCellWriter

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18014 · function

```
FObjectCellWriter::FObjectCellWriter(TArray<uint8> & InBytes,Verse::FDuplicationContext & InDuplicatedCells)
```

AST · строки 18014–18018

```
18015 Инициализирует — : FObjectWriter(InBytes) , DuplicatedCells(InDuplicatedCells)
18017 Пустое тело функции.
```

<a id="sym-1359136"></a>

## FObjectCellWriter::operator <<

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18021 · function

```
FArchive & FObjectCellWriter::operator <<(Verse::VCell * & Cell)
```

Границы Ctags · строки 18021–18026

```
18023 Вызывает DuplicatedCells.WriteCellReference(Cell)
18024 Вызывает FObjectWriter::operator<<(Cell)
18025 Возвращает *this
```

<a id="sym-1359137"></a>

## FCPFUOWriter::FCPFUOWriter

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18042 · function

```
FCPFUOWriter::FCPFUOWriter(UObject * SrcObject,UObject * DstObject,const UEngine::FCopyPropertiesForUnrelatedObjectsParams & Params,Verse::FDuplicationContext & InDuplicatedCells)
```

AST · строки 18042–18074

```
18043 Инициализирует — : FObjectCellWriter(SavedPropertyData, InDuplicatedCells) // -V1050 // if the two objects don't share a common native base class, then they may have different // serialization methods, which is dangerous (the data is not guaranteed to be homogeneous) // in that case, we have to stick with tagged properties only , FCPFUOArchive(FindNativeSuperClass(SrcObject) == FindNativeSuperClass(DstObject)) , SourceObject(SrcObject) , SourceArchetype(Params.SourceObjectArchetype) , bSkipCompilerGeneratedDefaults(Params.bSkipCompilerGeneratedDefaults)
18052 Записывает в ArIgnoreArchetypeRef значение true
18053 Записывает в ArNoDelta значение !Params.bDoDelta
18054 Записывает в ArIgnoreClassRef значение true
18055 Записывает в ArPortFlags значение PPF_None
18056 Если (Params.bCopyDeprecatedProperties)
18058   Обновляет ArPortFlags операцией |= с PPF_UseDeprecatedProperties
18060 Если (Params.bPerformDuplication)
18062   Обновляет ArPortFlags операцией |= с PPF_Duplicate
18065 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
18066   Если (GIsEditor && !(ArPortFlags & (PPF_DuplicateVerbatim | PPF_DuplicateForPIE)))
18068     Вызывает SetLocalizationNamespace(TextNamespaceUtil::EnsurePackageNamespace(DstObject))
18072 Объявляет — UE::FScopedObjectSerializeContext ObjectSerializeContext(SrcObject, *this);
18073 Вызывает SrcObject->Serialize(*this)
```

<a id="sym-1359138"></a>

## FCPFUOWriter::Serialize

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18077 · function

```
void FCPFUOWriter::Serialize(void * Data,int64 Num)
```

AST · строки 18077–18083

```
18079 Если (IsSerializationEnabled())
18081   Вызывает FObjectWriter::Serialize(Data, Num)
```

<a id="sym-1359139"></a>

## FCPFUOWriter::GetArchetypeFromLoader

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18085 · function

```
UObject * FCPFUOWriter::GetArchetypeFromLoader(const UObject * Obj)
```

AST · строки 18085–18088

```
18087 Возвращает (Obj == SourceObject && SourceArchetype ? SourceArchetype : nullptr)
```

<a id="sym-1359140"></a>

## FCPFUOWriter::MarkScriptSerializationStart

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18090 · function

```
void FCPFUOWriter::MarkScriptSerializationStart(const UObject * Object)
```

Передаёт управление OpenTaggedDataScope без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18090–18090

```
18090 Вызывает OpenTaggedDataScope()
```

<a id="sym-1359141"></a>

## FCPFUOWriter::MarkScriptSerializationEnd

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18091 · function

```
void FCPFUOWriter::MarkScriptSerializationEnd(const UObject * Object)
```

Передаёт управление CloseTaggedDataScope без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18091–18091

```
18091 Вызывает CloseTaggedDataScope()
```

<a id="sym-1359142"></a>

## FCPFUOWriter::ShouldSkipProperty

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18094 · function

```
bool FCPFUOWriter::ShouldSkipProperty(const class FProperty * InProperty) const
```

AST · строки 18094–18097

```
18096 Возвращает (bSkipCompilerGeneratedDefaults && InProperty->HasMetaData(BlueprintCompilerGeneratedDefaultsName))
```

<a id="sym-1359143"></a>

## FCPFUOWriter::FindNativeSuperClass

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18102 · function

```
UClass * FCPFUOWriter::FindNativeSuperClass(UObject * Object)
```

AST · строки 18102–18113

```
18104 Объявляет — UClass* Class = Object->GetClass();
18105 Цикл — for (; Class; Class = Class->GetSuperClass())
18107   Если ((Class->ClassFlags & CLASS_Native) != 0)
18109     Выходит из ближайшего цикла или switch — break;
18112 Возвращает Class
```

<a id="sym-1359144"></a>

## FObjectReaderWithReplacement::FObjectReaderWithReplacement

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18124 · function

```
FObjectReaderWithReplacement::FObjectReaderWithReplacement(UObject * Obj,const TArray<uint8> & InBytes,Verse::FDuplicationContext & InDuplicatedCells,bool bIgnoreClassRef=false,bool bIgnoreArchetypeRef=false,const TMap<UObject *,UObject * > * InReferenceReplacementMap=nullptr,const TMap<UClass *,UClass * > * InClassReferenceReplacementMap=nullptr)
```

AST · строки 18124–18142

```
18125 Инициализирует — : FObjectReader(InBytes) , ReferenceReplacementMap(InReferenceReplacementMap) , ClassReferenceReplacementMap(InClassReferenceReplacementMap) , DuplicatedCells(InDuplicatedCells)
18130 Записывает в ArIgnoreClassRef значение bIgnoreClassRef
18131 Записывает в ArIgnoreArchetypeRef значение bIgnoreArchetypeRef
18133 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
18134   Если (GIsEditor && !(ArPortFlags & (PPF_DuplicateVerbatim | PPF_DuplicateForPIE)))
18136     Вызывает SetLocalizationNamespace(TextNamespaceUtil::EnsurePackageNamespace(Obj))
18140 Объявляет — UE::FScopedObjectSerializeContext ObjectSerializeContext(Obj, *this);
18141 Вызывает Obj->Serialize(*this)
```

<a id="sym-1359145"></a>

## FObjectReaderWithReplacement::FObjectReaderWithReplacement

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18144 · function

```
FObjectReaderWithReplacement::FObjectReaderWithReplacement(const TArray<uint8> & InBytes,Verse::FDuplicationContext & InDuplicatedCells,const TMap<UObject *,UObject * > * InReferenceReplacementMap=nullptr,const TMap<UClass *,UClass * > * InClassReferenceReplacementMap=nullptr)
```

AST · строки 18144–18150

```
18145 Инициализирует — : FObjectReader(InBytes) , ReferenceReplacementMap(InReferenceReplacementMap) , ClassReferenceReplacementMap(InClassReferenceReplacementMap) , DuplicatedCells(InDuplicatedCells)
18149 Пустое тело функции.
```

<a id="sym-1359146"></a>

## FObjectReaderWithReplacement::ReplaceObjectReference

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18157 · function

```
void FObjectReaderWithReplacement::ReplaceObjectReference(UObject * Object,VALUE_TYPE & Value) const
```

AST · строки 18157–18177

```
18159 Если (!Object)
18161   Завершает вызов без значения
18163 Если (UObject*const* Reference = ReferenceReplacementMap ? ReferenceReplacementMap->Find(Object) : nullptr)
18165   Записывает в Value значение const_cast<UObject*>(*Reference)
18167 Иначе
18167   Если (ClassReferenceReplacementMap)
18169     Если (UClass* Class = Cast<UClass>(Object))
18171       Если (UClass*const* ClassReference = ClassReferenceReplacementMap->Find(Class))
18173         Записывает в Value значение const_cast<UClass*>(*ClassReference)
```

<a id="sym-1359147"></a>

## FObjectReaderWithReplacement::operator <<

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18179 · function

```
FArchive & FObjectReaderWithReplacement::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 18179–18184

```
18181 Вызывает FObjectReader::operator<<(Value)
18182 Вызывает ReplaceObjectReference(Value.Get(), Value)
18183 Возвращает *this
```

<a id="sym-1359148"></a>

## FObjectReaderWithReplacement::operator <<

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18186 · function

```
FArchive & FObjectReaderWithReplacement::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 18186–18191

```
18188 Вызывает FObjectReader::operator<<(Value)
18189 Вызывает ReplaceObjectReference(Value.Get(), Value)
18190 Возвращает *this
```

<a id="sym-1359149"></a>

## FObjectReaderWithReplacement::operator <<

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18193 · function

```
FArchive & FObjectReaderWithReplacement::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 18193–18198

```
18195 Вызывает FObjectReader::operator<<(Value)
18196 Вызывает ReplaceObjectReference(Value.ResolveObject(), Value)
18197 Возвращает *this
```

<a id="sym-1359150"></a>

## FObjectReaderWithReplacement::operator <<

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18200 · function

```
FArchive & FObjectReaderWithReplacement::operator <<(FLazyObjectPtr & Value)
```

Границы Ctags · строки 18200–18205

```
18202 Вызывает FObjectReader::operator<<(Value)
18203 Вызывает ReplaceObjectReference(Value.Get(), Value)
18204 Возвращает *this
```

<a id="sym-1359151"></a>

## FObjectReaderWithReplacement::operator <<

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18207 · function

```
FArchive & FObjectReaderWithReplacement::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 18207–18212

```
18209 Вызывает FObjectReader::operator<<(Value)
18210 Вызывает ReplaceObjectReference(Value.Get(), Value)
18211 Возвращает *this
```

<a id="sym-1359152"></a>

## FObjectReaderWithReplacement::operator <<

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18214 · function

```
FArchive & FObjectReaderWithReplacement::operator <<(UObject * & Value)
```

Границы Ctags · строки 18214–18219

```
18216 Вызывает FObjectReader::operator<<(Value)
18217 Вызывает ReplaceObjectReference(Value, Value)
18218 Возвращает *this
```

<a id="sym-1359153"></a>

## FObjectReaderWithReplacement::operator <<

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18222 · function

```
FArchive & FObjectReaderWithReplacement::operator <<(Verse::VCell * & Value)
```

Границы Ctags · строки 18222–18227

```
18224 Вызывает FObjectReader::operator<<(Value)
18225 Записывает в Value значение DuplicatedCells.ReadCellReference(Value)
18226 Возвращает *this
```

<a id="sym-1359154"></a>

## FCPFUOReader::FCPFUOReader

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18235 · function

```
FCPFUOReader::FCPFUOReader(FCPFUOWriter & DataSrc,UObject * DstObject,const UEngine::FCopyPropertiesForUnrelatedObjectsParams & Params,Verse::FDuplicationContext & InDuplicatedCells,const TMap<UObject *,UObject * > * InReferenceReplacementMap=nullptr,const TMap<UClass *,UClass * > * InClassReferenceReplacementMap=nullptr)
```

AST · строки 18235–18259

```
18239 Инициализирует — : FObjectReaderWithReplacement(DataSrc.SavedPropertyData, InDuplicatedCells, InReferenceReplacementMap, InClassReferenceReplacementMap) , FCPFUOArchive(DataSrc)
18242 Записывает в ArIgnoreArchetypeRef значение true
18243 Записывает в ArIgnoreClassRef значение true
18245 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
18246   Если (GIsEditor && !(ArPortFlags & (PPF_DuplicateVerbatim | PPF_DuplicateForPIE)))
18248     Вызывает SetLocalizationNamespace(TextNamespaceUtil::EnsurePackageNamespace(DstObject))
18252 Если (Params.bPerformDuplication)
18254   Обновляет ArPortFlags операцией |= с PPF_Duplicate
18257 Объявляет — UE::FScopedObjectSerializeContext ObjectSerializeContext(DstObject, *this);
18258 Вызывает DstObject->Serialize(*this)
```

<a id="sym-1359155"></a>

## FCPFUOReader::Serialize

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18262 · function

```
void FCPFUOReader::Serialize(void * Data,int64 Num)
```

AST · строки 18262–18268

```
18264 Если (IsSerializationEnabled())
18266   Вызывает FObjectReaderWithReplacement::Serialize(Data, Num)
```

<a id="sym-1359156"></a>

## FCPFUOReader::MarkScriptSerializationStart

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18270 · function

```
void FCPFUOReader::MarkScriptSerializationStart(const UObject * Object)
```

Передаёт управление OpenTaggedDataScope без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18270–18270

```
18270 Вызывает OpenTaggedDataScope()
```

<a id="sym-1359157"></a>

## FCPFUOReader::MarkScriptSerializationEnd

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18271 · function

```
void FCPFUOReader::MarkScriptSerializationEnd(const UObject * Object)
```

Передаёт управление CloseTaggedDataScope без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18271–18271

```
18271 Вызывает CloseTaggedDataScope()
```

<a id="sym-1359158"></a>

## UE::Engine::Private::DuplicateEditInlineSubObjects

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18285 · function

```
void UE::Engine::Private::DuplicateEditInlineSubObjects(UObject * OldObject,UObject * NewObject,TMap<UObject *,UObject * > & ReferenceReplacementMap,TArray<UObject * > & DuplicatedObjects,TMap<UObject *,UObject * > * OptionalMappings)
```

AST · строки 18285–18419

```
18292 Если (bUseOldDuplicateEditInlineSubObjectsPath)
18294   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FFindInstancedReferenceSubobjectHelper::Duplicate(OldObject, NewObject, ReferenceReplacementMap, DuplicatedObjects, OptionalMappings);
18296   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return;
18300 Если (!OldObject->GetClass()->HasAnyClassFlags(CLASS_HasInstancedReference) || !NewObject->GetClass()->HasAnyClassFlags(CLASS_HasInstancedReference))
18303   Завершает вызов без значения
18307 Объявляет — TArray<UObject*> OldObjectReferences;
18308 Вызывает FReferenceFinder(OldObjectReferences, OldObject).FindReferences(OldObject)
18309 Если (OldObjectReferences.IsEmpty())
18311   Завершает вызов без значения
18316 Цикл — for (TPropertyValueIterator<FObjectProperty> It(NewObject->GetClass(), NewObject); It; ++It)
18318   Объявляет — const FObjectProperty* ObjectProperty = It.Key();
18320   Вызывает check(ObjectProperty)
18321   Объявляет — UObject* Obj = ObjectProperty->GetObjectPropertyValue(It.Value());
18322   Если (!Obj)
18324     Переходит к следующей итерации — continue;
18328   Объявляет — const bool bNewObjectHasOldOuter = (Obj->GetOuter() == OldObject);
18329   Если (!bNewObjectHasOldOuter)
18331     Переходит к следующей итерации — continue;
18336   Объявляет — const bool bKeptByOld = OldObjectReferences.Contains(Obj);
18337   Если (!bKeptByOld)
18339     Переходит к следующей итерации — continue;
18344   Объявляет — const bool bIsTransient = ObjectProperty->HasAnyPropertyFlags(CPF_Transient);
18345   Если (bIsTransient)
18347     Переходит к следующей итерации — continue;
18352   Объявляет — const bool bNotHandledYet = !ReferenceReplacementMap.Contains(Obj) && (!OptionalMappings || !OptionalMappings->Contains(Obj));
18354   Если (bNotHandledYet)
18360     Объявляет — UObject* ExistingObject = StaticFindObjectFast(UObject::StaticClass(), NewObject, Obj->GetFName());
18361     Если (ExistingObject)
18363       Вызывает ExistingObject->Rename( nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
18369     Объявляет — UObject* NewEditInlineSubobject = StaticDuplicateObject(Obj, NewObject, Obj->GetFName());
18370     Вызывает ReferenceReplacementMap.Add(Obj, NewEditInlineSubobject)
18371     Если (OptionalMappings)
18373       Вызывает OptionalMappings->Add(Obj, NewEditInlineSubobject)
18381     Вызывает DuplicatedObjects.Add(NewEditInlineSubobject)
18383   Иначе
18386     Вызывает check(bNewObjectHasOldOuter)
18387     Объявляет — UObject* RealNewSubobject = nullptr;
18388     Если (OptionalMappings)
18390       Объявляет — UObject* const* Entry = OptionalMappings->Find(Obj);
18391       Если (Entry)
18393         Записывает в RealNewSubobject значение *Entry
18397     Если (!RealNewSubobject)
18399       Записывает в RealNewSubobject значение ReferenceReplacementMap.FindChecked(Obj)
18401     Если (RealNewSubobject->GetOuter() != NewObject)
18403       Объявляет — UObject* ExistingObject = StaticFindObjectFast(UObject::StaticClass(), NewObject, RealNewSubobject->GetFName());
18404       Если (ExistingObject)
18406         Вызывает ExistingObject->Rename( nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
18410         Вызывает ReferenceReplacementMap.Add(ExistingObject, RealNewSubobject)
18412       Вызывает RealNewSubobject->Rename( *(RealNewSubobject->GetName()), NewObject, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
```

<a id="sym-1359159"></a>

## UEngine::FCopyPropertiesForUnrelatedObjectsParams::FCopyPropertiesForUnrelatedObjectsParams

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18423 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UEngine::FCopyPropertiesForUnrelatedObjectsParams::FCopyPropertiesForUnrelatedObjectsParams()
```

Границы Ctags · строки 18423–18438

```
18438 Пустое тело функции.
```

<a id="sym-1359160"></a>

## UEngine::FCopyPropertiesForUnrelatedObjectsParams::FCopyPropertiesForUnrelatedObjectsParams

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18439 · prototype

```
UEngine::FCopyPropertiesForUnrelatedObjectsParams::FCopyPropertiesForUnrelatedObjectsParams(const FCopyPropertiesForUnrelatedObjectsParams &)
```

Явное объявление · строки 18439–18439

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1359161"></a>

## FAggressiveReplacementAuditArchive::FAggressiveReplacementAuditArchive

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18461 · function

```
FAggressiveReplacementAuditArchive::FAggressiveReplacementAuditArchive(UObject * InSearchObject,const TMap<UObject *,UObject * > & InReplacementMap,UPackage * InDestPackage,const TMap<UObject *,UObject * > & InAggressiveReplacements)
```

AST · строки 18461–18466

```
18462 Инициализирует — : TSuper(InSearchObject, InReplacementMap, InDestPackage, EArchiveReplaceObjectFlags::DelayStart) , AggressiveReplacements(InAggressiveReplacements)
18465 Вызывает this->SerializeSearchObject()
```

<a id="sym-1359162"></a>

## FAggressiveReplacementAuditArchive::operator <<

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18468 · function

```
FArchive & FAggressiveReplacementAuditArchive::operator <<(UObject * & Obj)
```

Границы Ctags · строки 18468–18478

```
18470 Объявляет — UObject* PreResolveObj = Obj;
18471 Вызывает TSuper::operator<<(Obj)
18472 Если (UObject* const * AggressiveReplacementObj = AggressiveReplacements.Find(PreResolveObj))
18474   Вызывает ensureAlwaysMsgf(false, TEXT("UE-91735: Attempted aggressive reference replacement. '%s' would have been replaced by '%s' in '%s' for property '%s'"), *GetNameSafe(PreResolveObj), *GetNameSafe(*AggressiveReplacementObj), *GetNameSafe(GetSearchObject()), *GetNameSafe(GetSerializedProperty()))
18477 Возвращает *this
```

<a id="sym-1359163"></a>

## CreateLooseSubobjectsForCPFUO

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18488 · function

```
void CreateLooseSubobjectsForCPFUO(const UObject * OldObject,UObject * NewObject,TArray<UObject * > & InOutSubobjectArray,const TMap<FString,int32> & OldInstanceMap,const TIndirectArray<FInstancedObjectRecord> & SavedInstances,const UEngine::FCopyPropertiesForUnrelatedObjectsParams & Params)
```

AST · строки 18488–18586

```
18491 Объявляет — TArray<UObject*> UnsortedNewInstances = MoveTemp(InOutSubobjectArray);
18493 Объявляет — TArray<int32> OldToNewIndex;
18494 Вызывает OldToNewIndex.Init(INDEX_NONE, SavedInstances.Num())
18495 Цикл — for (int32 NewInstanceIndex = 0; NewInstanceIndex < UnsortedNewInstances.Num(); ++NewInstanceIndex)
18497   Объявляет — UObject* NewInstance = UnsortedNewInstances[NewInstanceIndex];
18498   Если (const int32* pOldInstanceIndex = OldInstanceMap.Find(NewInstance->GetPathName(NewObject)))
18500     Записывает в OldToNewIndex[*pOldInstanceIndex] значение NewInstanceIndex
18502   Иначе
18505     Вызывает InOutSubobjectArray.Add(NewInstance)
18509 Цикл — for (int32 OldInstanceIndex = 0; OldInstanceIndex < SavedInstances.Num(); ++OldInstanceIndex)
18511   Если (OldToNewIndex[OldInstanceIndex] != INDEX_NONE)
18513     Вызывает InOutSubobjectArray.Add(UnsortedNewInstances[OldToNewIndex[OldInstanceIndex]])
18514     Переходит к следующей итерации — continue;
18517   Объявляет — const FInstancedObjectRecord& Record = SavedInstances[OldInstanceIndex];
18520   Объявляет — UObject* DestinationOuter = nullptr;
18522   Если (const int32* pOldOuterIndex = OldInstanceMap.Find(Record.OldInstance->GetOuter()->GetPathName(OldObject)))
18524     Объявляет — const int32 NewOuterIndex = OldToNewIndex[*pOldOuterIndex];
18525     Если (UnsortedNewInstances.IsValidIndex(NewOuterIndex))
18527       Записывает в DestinationOuter значение UnsortedNewInstances[NewOuterIndex]
18531   Если (Params.OptionalReplacementMappings && DestinationOuter == nullptr)
18533     Если (UObject* const* FoundOuter = Params.OptionalReplacementMappings->Find(Record.OldInstance->GetOuter()))
18535       Записывает в DestinationOuter значение *FoundOuter
18539   Если (DestinationOuter == nullptr)
18541     Записывает в DestinationOuter значение NewObject
18545   Объявляет — UClass* OldClass = Record.OldInstance->GetClass();
18546   Объявляет — UClass* NewClass = OldClass;
18547   Если (Params.OptionalOldToNewClassMappings)
18549     Если (UClass* const* FoundClass = Params.OptionalOldToNewClassMappings->Find(NewClass))
18551       Записывает в NewClass значение *FoundClass
18554   Если (NewClass->HasAnyClassFlags(CLASS_NewerVersionExists))
18558     Если (UE::FPropertyBagRepository::IsPropertyBagPlaceholderObjectFeatureEnabled(UE::FPropertyBagRepository::EPlaceholderObjectFeature::ReplaceMissingReinstancedTypes))
18560       Объявляет — FTopLevelAssetPath OldSubObjectClassPath = NewClass->GetReinstancedClassPathName();
18561       Если (OldSubObjectClassPath.IsValid())
18563         Если (UPackage* OldSubObjectClassPackage = FindPackage(nullptr, *OldSubObjectClassPath.GetPackageName().ToString()))
18565           Записывает в NewClass значение UE::FPropertyBagRepository::CreatePropertyBagPlaceholderClass(OldSubObjectClassPackage, NewClass->GetClass(), OldSubObjectClassPath.GetAssetName(), NewClass->GetFlags() & ~RF_Transient)
18571   Объявляет — FName NewName = Record.OldInstance->GetFName();
18572   Объявляет — EObjectFlags ObjectFlags = Record.OldInstance->GetFlags() & RF_Reinst;
18575   Объявляет — UObject* Template = NewClass->GetDefaultObject();
18576   Если (Params.OptionalReplacementMappings)
18578     Объявляет — FArchiveReplaceObjectRef<UObject> ReplaceInCDOAr(Template, *Params.OptionalReplacementMappings);
18581   Объявляет — UObject* NewInstance = ::NewObject<UObject>(DestinationOuter, NewClass, NewName, ObjectFlags, Template);
18582   Вызывает InOutSubobjectArray.Add(NewInstance)
18583   Записывает в OldToNewIndex[OldInstanceIndex] значение UnsortedNewInstances.Num()
18584   Вызывает UnsortedNewInstances.Add(NewInstance)
```

<a id="sym-1359164"></a>

## UEngine::CopyPropertiesForUnrelatedObjects

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18589 · function

```
void UEngine::CopyPropertiesForUnrelatedObjects(UObject * OldObject,UObject * NewObject,FCopyPropertiesForUnrelatedObjectsParams Params)
```

AST с фрагментами · строки 18589–19014

```
18595 Объявляет — const auto CollectAllSubobjects = [&Params](UObject* Object, TArray<UObject*>& OutSubobjectArray) { auto ShouldExcludeSubobjectFromCopy = FOverridableManager::Get().IsEnabled(Object) ? [](UObject* SubObject) { // Here we are trying to prevent an extra copy of COD direct subobjects. The problem is that IsDefaultSubobject() // method is it not consistent when called on subobjects of an instance vs on subobjects of a CDO. The method // PreCreateSubObjectsForReinstantiation creates and return non default sub objects to be copied. But if those // subobject are then considered here by IsDefaultSubobject() as default sub object, it will trigger an extra copy. // This double copy might be handle ok by Delta Serialization but the Overridable Serialization is unable to support it. // The reason is that it implements container removal operations and might remove wrong items during the subsequent copies. // So for that reason the object that enabled Overridable serialization, we are just checking if the archetype // of the subobject is a CDO which is partially what IsDefaultSubobject() does. return SubObject->GetArchetype()->HasAnyFlags(RF_ClassDefaultObject) && !SubObject->HasAnyFlags(RF_DefaultSubObject); } : [](UObject* SubObject) { return !SubObject->IsDefaultSubobject() && !SubObject->HasAnyFlags(RF_DefaultSubObject); }; GetObjectsWithOuter(Object, OutSubobjectArray, Params.bOnlyHandleDirectSubObjects ? EGetObjectsFlags::None : EGetObjectsFlags::IncludeNestedObjects); // Remove contained objects that are not subobjects. for ( int32 ComponentIndex = 0; ComponentIndex < OutSubobjectArray.Num(); ComponentIndex++ ) { UObject* PotentialComponent = OutSubobjectArray[ComponentIndex]; if (ShouldExcludeSubobjectFromCopy(PotentialComponent)) { OutSubobjectArray.RemoveAtSwap(ComponentIndex--); } else if(Params.bOnlyHandleDirectSubObjects) { // If it is a default sub object, get its default GetObjectsWithOuter(PotentialComponent, OutSubobjectArray, EGetObjectsFlags::None); } } };
18634 Вызывает check(OldObject && NewObject)
18636 Ветка препроцессора — #if WITH_EDITOR
18637   Объявляет — FGuid NewActorGuid;
18638   Объявляет — FGuid NewActorInstanceGuid;
18639   Объявляет — const UExternalDataLayerAsset* NewExternalDataLayerAsset = nullptr;
18643 Объявляет — AActor* NewActor = Cast<AActor>(NewObject);
18644 Если (NewActor != nullptr)
18646   Перебор — for (UActorComponent* Component : NewActor->GetComponents())
18648     Вызывает ensure(Component == nullptr || !Component->IsRegistered())
18651   Ветка препроцессора — #if WITH_EDITOR
18652     Записывает в NewActorGuid значение NewActor->GetActorGuid()
18653     Записывает в NewActorInstanceGuid значение NewActor->GetActorInstanceGuid()
18654     Записывает в NewExternalDataLayerAsset значение NewActor->GetExternalDataLayerAsset()
18659 Объявляет — USceneComponent* SavedRootComponent = nullptr;
18660 Объявляет — FObjectProperty* RootComponentProperty = nullptr;
18661 Если (NewActor != nullptr && Params.bPreserveRootComponent)
18663   Записывает в RootComponentProperty значение FindFProperty<FObjectProperty>(NewActor->GetClass(), "RootComponent")
18664   Если (RootComponentProperty != nullptr)
18666     Записывает в SavedRootComponent значение Cast<USceneComponent>(RootComponentProperty->GetObjectPropertyValue_InContainer(NewActor))
18670 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
18671   Объявляет — Verse::FAllocationContext Context = Verse::FAllocationContextPromise{};
18675 Объявляет — TIndirectArray<FInstancedObjectRecord> SavedInstances;
18676 Объявляет — TMap<FString, int32> OldInstanceMap;
18677 Объявляет — Verse::FDuplicationContext DuplicatedCells;
18679 Объявляет — FCPFUOWriter Writer(OldObject, NewObject, Params, DuplicatedCells);
18683 Объявляет — TArray<UObject*> Components;
18684 Вызывает CollectAllSubobjects( OldObject, Components )
18686 Перебор — for (UObject* OldInstance : Components)
18688   Объявляет — FInstancedObjectRecord* pRecord = new FInstancedObjectRecord();
18689   Вызывает SavedInstances.Add(pRecord)
18690   Записывает в pRecord->OldInstance значение OldInstance
18691   Вызывает OldInstanceMap.Add(OldInstance->GetPathName(OldObject), SavedInstances.Num() - 1)
18693   Объявляет — FObjectCellWriter SubObjWriter(pRecord->SavedProperties, DuplicatedCells);
18695   Записывает в SubObjWriter.ArIgnoreArchetypeRef значение true
18696   Записывает в SubObjWriter.ArIgnoreClassRef значение true
18697   Записывает в SubObjWriter.ArNoDelta значение !Params.bDoDelta
18698   Записывает в SubObjWriter.ArPortFlags значение PPF_None
18699   Если (Params.bCopyDeprecatedProperties)
18701     Обновляет SubObjWriter.ArPortFlags операцией |= с PPF_UseDeprecatedProperties
18704   Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
18705     Если (GIsEditor && !(SubObjWriter.ArPortFlags & (PPF_DuplicateVerbatim | PPF_DuplicateForPIE)))
18707       Вызывает SubObjWriter.SetLocalizationNamespace(TextNamespaceUtil::EnsurePackageNamespace(OldInstance))
18711   Объявляет — UE::FScopedObjectSerializeContext ObjectSerializeContext(OldInstance, SubObjWriter);
18712   Вызывает OldInstance->Serialize(SubObjWriter)
18716 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
18721   Объявляет — TArray<uint8> SavedCellData;
18723   Объявляет — FObjectCellWriter CellWriter(SavedCellData, DuplicatedCells);
18724   Вызывает DuplicatedCells.WriteUnserializedCells(Context, CellWriter)
18726   Объявляет — FObjectReaderWithReplacement Reader(SavedCellData, DuplicatedCells);
18727   Вызывает DuplicatedCells.CreateSerializedCells(Context, Reader)
18732 Объявляет — TMap<UObject*, UObject*> ReferenceReplacementMap;
18733 Вызывает ReferenceReplacementMap.Add(OldObject, NewObject)
18734 Объявляет — UObject* OldArchetype = OldObject->GetArchetype();
18735 Объявляет — UObject* NewArchetype = NewObject->GetArchetype();
18736 Если (OldArchetype != NewArchetype)
18740   Если (!Params.OptionalReplacementMappings || !Params.OptionalReplacementMappings->FindKey(NewArchetype))
18742     Вызывает ReferenceReplacementMap.Add(OldArchetype, NewArchetype)
18745 Если (OldObject->GetClass() != NewObject->GetClass())
18747   Если (Params.bReplaceObjectClassReferences)
18749     Вызывает ReferenceReplacementMap.Add(OldObject->GetClass(), NewObject->GetClass())
18751   Вызывает ReferenceReplacementMap.Add(OldObject->GetClass()->GetDefaultObject(), NewObject->GetClass()->GetDefaultObject())
18754 Объявляет — TArray<UObject*> ComponentsOnNewObject;
18755 Объявляет — TMap<UObject*, UObject*> AggressiveReplaceReferences;
18756 Ветка препроцессора — #if !UE_BUILD_SHIPPING
18757   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bAuditAggressiveReplacement = Params.bAggressiveDefaultSubobjectReplacement && CVarAuditAggressiveReferenceReplacement.GetValueOnAnyThread();
18759   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
18760   Ветка препроцессора — #else
18761     Объявляет — constexpr bool bAuditAggressiveReplacement = false;
18763 Объявляет — const bool bDoAggressiveReplacement = CVarUseAggressiveReferenceReplacement.GetValueOnAnyThread();
18766 Вызывает CollectAllSubobjects( NewObject, ComponentsOnNewObject )
18768 Ветка препроцессора — #if WITH_EDITOR
18769   Если (UE::IsInstanceDataObjectSupportEnabled(NewObject))
18771     Вызывает CreateLooseSubobjectsForCPFUO(OldObject, NewObject, ComponentsOnNewObject, OldInstanceMap, SavedInstances, Params)
18776 Цикл — for (int32 Index = 0; Index < ComponentsOnNewObject.Num(); Index++)
18778   Объявляет — UObject* NewInstance = ComponentsOnNewObject[Index];
18779   Если (int32* pOldInstanceIndex = OldInstanceMap.Find(NewInstance->GetPathName(NewObject)))
18781     Объявляет — FInstancedObjectRecord& Record = SavedInstances[*pOldInstanceIndex];
18782     Вызывает ReferenceReplacementMap.Add(Record.OldInstance, NewInstance)
18783     Если (Params.OptionalReplacementMappings)
18785       Вызывает Params.OptionalReplacementMappings->Add(Record.OldInstance, NewInstance)
18787     Если (bDoAggressiveReplacement || bAuditAggressiveReplacement)
18789       Объявляет — UClass* Class = OldObject->GetClass()->GetSuperClass();
18790       Если (Class)
18792         Объявляет — UObject* CDOInst = Class->GetDefaultSubobjectByName(NewInstance->GetFName());
18793         Если (CDOInst)
18795           Если (bAuditAggressiveReplacement)
18797             Вызывает AggressiveReplaceReferences.Add(CDOInst, NewInstance)
18799           Если (bDoAggressiveReplacement)
18801             Вызывает ReferenceReplacementMap.Add(CDOInst, NewInstance)
18803           Ветка препроцессора — #if WITH_EDITOR
18804             Объявляет — UBlueprint* BPGeneratedBy = CastChecked<UBlueprint>(Class->ClassGeneratedBy.Get(), ECastCheckedType::NullAllowed);
18805             Если (BPGeneratedBy && BPGeneratedBy->SkeletonGeneratedClass)
18807               Объявляет — UObject* CDOInstS = BPGeneratedBy->SkeletonGeneratedClass->GetDefaultSubobjectByName(NewInstance->GetFName());
18808               Если (CDOInstS)
18810                 Если (bAuditAggressiveReplacement)
18812                   Вызывает AggressiveReplaceReferences.Add(CDOInstS, NewInstance)
18814                 Если (bDoAggressiveReplacement)
18816                   Вызывает ReferenceReplacementMap.Add(CDOInstS, NewInstance)
18825   Иначе
18827     Объявляет — bool bContainedInsideNewInstance = false;
18828     Цикл — for (UObject* Parent = NewInstance->GetOuter(); Parent != NULL; Parent = Parent->GetOuter())
18830       Если (Parent == NewObject)
18832         Записывает в bContainedInsideNewInstance значение true
18833         Выходит из ближайшего цикла или switch — break;
18837     Если (!bContainedInsideNewInstance)
18840       Вызывает UE_LOGF(LogEngine, Log, "Warning: The CDO '%ls' references a component that does not have the CDO in its outer chain!", *NewObject->GetFullName())
18845 Объявляет — TMap<UObject*, UObject*>* OptionalReferenceReplacementMap = nullptr;
18846 Объявляет — const TMap<UClass*, UClass*>* OptionalClassReferenceReplacementMap = nullptr;
18847 Если (Params.bReplaceInternalReferenceUponRead)
18849   Записывает в OptionalReferenceReplacementMap значение Params.OptionalReplacementMappings ? Params.OptionalReplacementMappings : &ReferenceReplacementMap
18850   Записывает в OptionalClassReferenceReplacementMap значение Params.OptionalOldToNewClassMappings
18854 Если (Writer.SavedPropertyData.Num() > 0)
18856   Объявляет — FCPFUOReader Reader(Writer, NewObject, Params, DuplicatedCells, OptionalReferenceReplacementMap, OptionalClassReferenceReplacementMap);
18859 Объявляет — TArray<UObject*> EditInlineSubobjectsOfComponents;
18860 Перебор — for (UObject* NewInstance : ComponentsOnNewObject)
18862   Если (int32* pOldInstanceIndex = OldInstanceMap.Find(NewInstance->GetPathName(NewObject)))
18865     Объявляет — FInstancedObjectRecord& Record = SavedInstances[*pOldInstanceIndex];
18866     Объявляет — FObjectReaderWithReplacement Reader(NewInstance, Record.SavedProperties, DuplicatedCells, true, true, OptionalReferenceReplacementMap, OptionalClassReferenceReplacementMap);
18867     Вызывает UE::Engine::Private::DuplicateEditInlineSubObjects(Record.OldInstance, NewInstance, ReferenceReplacementMap, EditInlineSubobjectsOfComponents, Params.OptionalReplacementMappings)
18870 Вызывает ComponentsOnNewObject.Append(MoveTemp(EditInlineSubobjectsOfComponents))
18873 Вызывает UE::Engine::Private::DuplicateEditInlineSubObjects(OldObject, NewObject, ReferenceReplacementMap, ComponentsOnNewObject, Params.OptionalReplacementMappings)
18875 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
18878   Объявляет — const TMap<UObject*, UObject*>* ObjectMap = Params.OptionalReplacementMappings ? Params.OptionalReplacementMappings : &ReferenceReplacementMap;
18880   Объявляет — const TMap<UClass*, UClass*>* ClassMap = Params.OptionalOldToNewClassMappings;
18882   Объявляет — FObjectReaderWithReplacement Reader(SavedCellData, DuplicatedCells, ObjectMap, ClassMap);
18883   Вызывает DuplicatedCells.ReadSerializedCells(Context, Reader)
18889 Вызывает ForEachObjectWithOuter(OldObject, [&ReferenceReplacementMap, &Params](UObject* ObjectInOuter) { if (!ReferenceReplacementMap.Contains(ObjectInOuter) && (!Params.OptionalReplacementMappings || !Params.OptionalReplacementMappings->Contains(ObjectInOuter))) { ReferenceReplacementMap.Add(ObjectInOuter, nullptr); } }, EGetObjectsFlags::IncludeNestedObjects, RF_NoFlags, EInternalObjectFlags::Garbage)
18897 Если (Params.bClearReferences)
18899   Объявляет — UPackage* NewPackage = NewObject->GetOutermost();
18901   Если (bAuditAggressiveReplacement)
18903     Объявляет — FAggressiveReplacementAuditArchive ReplaceInCDOAr(NewObject, ReferenceReplacementMap, NewPackage, AggressiveReplaceReferences);
18905   Иначе
18907     Если (Params.OptionalReplacementMappings)
18909       Объявляет — FArchiveReplaceObjectRef<UObject> OptionalReplaceInCDOAr(NewObject, *Params.OptionalReplacementMappings);
18911     Объявляет — FArchiveReplaceOrClearExternalReferences<UObject> ReplaceInCDOAr(NewObject, ReferenceReplacementMap, NewPackage);
18915   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < ComponentsOnNewObject.Num(); ++ComponentIndex)
18917     Объявляет — UObject* NewComponent = ComponentsOnNewObject[ComponentIndex];
18918     Если (bAuditAggressiveReplacement)
18920       Объявляет — FAggressiveReplacementAuditArchive ReplaceInComponentAr(NewComponent, ReferenceReplacementMap, NewPackage, AggressiveReplaceReferences);
18922     Иначе
18924       Если (Params.OptionalReplacementMappings)
18926         Объявляет — FArchiveReplaceObjectRef<UObject> OptionalReplaceInCDOAr(NewComponent, *Params.OptionalReplacementMappings);
18928       Объявляет — FArchiveReplaceOrClearExternalReferences<UObject> ReplaceInComponentAr(NewComponent, ReferenceReplacementMap, NewPackage);
18934 Если (NewActor != nullptr && Params.bPreserveRootComponent)
18936   Если (RootComponentProperty != nullptr)
18938     Вызывает RootComponentProperty->SetObjectPropertyValue_InContainer(NewActor, SavedRootComponent)
18941   Вызывает NewActor->ResetOwnedComponents()
18943   Ветка препроцессора — #if WITH_EDITOR
18944     Если (NewActorGuid.IsValid())
18946       Объявляет — FSetActorGuid SetActorGuid(NewActor, NewActorGuid);
18949     Если (NewActorInstanceGuid.IsValid())
18951       Объявляет — FSetActorInstanceGuid SetActorInstanceGuid(NewActor, NewActorInstanceGuid);
18955     Объявляет — const UExternalDataLayerAsset* ExternalDataLayerAsset = NewActor->GetExternalDataLayerAsset();
18956     Если (!GIsReinstancing && (ExternalDataLayerAsset != NewExternalDataLayerAsset))
18958       Если (ExternalDataLayerAsset)
18960         Вызывает FAssignActorDataLayer::RemoveDataLayerAsset(NewActor, ExternalDataLayerAsset)
18962       Если (NewExternalDataLayerAsset)
18964         Вызывает FAssignActorDataLayer::AddDataLayerAsset(NewActor, NewExternalDataLayerAsset)
18970 Объявляет — bool bDumpProperties = CVarDumpCopyPropertiesForUnrelatedObjects.GetValueOnAnyThread() != 0;
18973 Если (bDumpProperties)
18975   Вызывает DumpObject(*FString::Printf(TEXT("CopyPropertiesForUnrelatedObjects: Old (%s)"), *OldObject->GetFullName()), OldObject)
18976   Вызывает DumpObject(*FString::Printf(TEXT("CopyPropertiesForUnrelatedObjects: New (%s)"), *NewObject->GetFullName()), NewObject)
18980 Если (Params.bNotifyObjectReplacement && GEngine != nullptr && !OldObject->HasAnyInternalFlags(EInternalObjectFlags::Async | EInternalObjectFlags_AsyncLoading))
18983   Если (IsInGameThread())
18985     Вызывает GEngine->NotifyToolsOfObjectReplacement(ReferenceReplacementMap)
18987   Иначе
18989     Объявляет — TMap<FWeakObjectPtr, FWeakObjectPtr> WeakReferenceReplacementMap;
18990     Вызывает Algo::Transform(ReferenceReplacementMap, WeakReferenceReplacementMap, [](const auto& InPair) { return TTuple<FWeakObjectPtr, FWeakObjectPtr>(InPair.Key, InPair.Value); })
18995     Вызывает ExecuteOnGameThread( TEXT("NotifyToolsOfObjectReplacement"), [WeakReferenceReplacementMap = MoveTemp(WeakReferenceReplacementMap)]() { TMap<UObject*, UObject*> ValidReferenceReplacementMap; Algo::TransformIf(WeakReferenceReplacementMap, ValidReferenceReplacementMap, [](const auto& InPair) { return InPair.Key.IsValid(); }, [](const auto& InPair) { return TTuple<UObject*, UObject*>( InPair.Key.Get(), InPair.Value.Get() ); }); GEngine->NotifyToolsOfObjectReplacement(ValidReferenceReplacementMap); } )
```

<a id="sym-1359165"></a>

## UEngine::CopyPropertiesForUnrelatedObjects::__anond22f5df53802

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18596 · function

```
UEngine::CopyPropertiesForUnrelatedObjects::__anond22f5df53802(UObject* Object, TArray<UObject*>& OutSubobjectArray)
```

Лямбда AST · строки 18596–18632

```
18595 Захват лямбды — [&Params]
18597 Объявляет — auto ShouldExcludeSubobjectFromCopy = FOverridableManager::Get().IsEnabled(Object) ? [](UObject* SubObject) { // Here we are trying to prevent an extra copy of COD direct subobjects. The problem is that IsDefaultSubobject() // method is it not consistent when called on subobjects of an instance vs on subobjects of a CDO. The method // PreCreateSubObjectsForReinstantiation creates and return non default sub objects to be copied. But if those // subobject are then considered here by IsDefaultSubobject() as default sub object, it will trigger an extra copy. // This double copy might be handle ok by Delta Serialization but the Overridable Serialization is unable to support it. // The reason is that it implements container removal operations and might remove wrong items during the subsequent copies. // So for that reason the object that enabled Overridable serialization, we are just checking if the archetype // of the subobject is a CDO which is partially what IsDefaultSubobject() does. return SubObject->GetArchetype()->HasAnyFlags(RF_ClassDefaultObject) && !SubObject->HasAnyFlags(RF_DefaultSubObject); } : [](UObject* SubObject) { return !SubObject->IsDefaultSubobject() && !SubObject->HasAnyFlags(RF_DefaultSubObject); };
18616 Вызывает GetObjectsWithOuter(Object, OutSubobjectArray, Params.bOnlyHandleDirectSubObjects ? EGetObjectsFlags::None : EGetObjectsFlags::IncludeNestedObjects)
18619 Цикл — for ( int32 ComponentIndex = 0; ComponentIndex < OutSubobjectArray.Num(); ComponentIndex++ )
18621   Объявляет — UObject* PotentialComponent = OutSubobjectArray[ComponentIndex];
18622   Если (ShouldExcludeSubobjectFromCopy(PotentialComponent))
18624     Вызывает OutSubobjectArray.RemoveAtSwap(ComponentIndex--)
18626   Иначе
18626     Если (Params.bOnlyHandleDirectSubObjects)
18629       Вызывает GetObjectsWithOuter(PotentialComponent, OutSubobjectArray, EGetObjectsFlags::None)
```

<a id="sym-1359166"></a>

## UEngine::CopyPropertiesForUnrelatedObjects::__anond22f5df53802::__anond22f5df53902

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18599 · function

```
UEngine::CopyPropertiesForUnrelatedObjects::__anond22f5df53802::__anond22f5df53902(UObject* SubObject)
```

Лямбда AST · строки 18599–18609

```
18598 Захват лямбды — []
18608 Возвращает SubObject->GetArchetype()->HasAnyFlags(RF_ClassDefaultObject) && !SubObject->HasAnyFlags(RF_DefaultSubObject)
```

<a id="sym-1359167"></a>

## UEngine::CopyPropertiesForUnrelatedObjects::__anond22f5df53802::__anond22f5df53a02

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18612 · function

```
UEngine::CopyPropertiesForUnrelatedObjects::__anond22f5df53802::__anond22f5df53a02(UObject* SubObject)
```

Лямбда AST · строки 18612–18614

```
18611 Захват лямбды — []
18613 Возвращает !SubObject->IsDefaultSubobject() && !SubObject->HasAnyFlags(RF_DefaultSubObject)
```

<a id="sym-1359168"></a>

## UEngine::CopyPropertiesForUnrelatedObjects::__anond22f5df53b02

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18890 · function

```
UEngine::CopyPropertiesForUnrelatedObjects::__anond22f5df53b02(UObject* ObjectInOuter)
```

Лямбда AST · строки 18890–18895

```
18889 Захват лямбды — [&ReferenceReplacementMap, &Params]
18891 Если (!ReferenceReplacementMap.Contains(ObjectInOuter) && (!Params.OptionalReplacementMappings || !Params.OptionalReplacementMappings->Contains(ObjectInOuter)))
18893   Вызывает ReferenceReplacementMap.Add(ObjectInOuter, nullptr)
```

<a id="sym-1359169"></a>

## UEngine::CopyPropertiesForUnrelatedObjects::__anond22f5df53c02

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18991 · function

```
UEngine::CopyPropertiesForUnrelatedObjects::__anond22f5df53c02(const auto& InPair)
```

Лямбда AST · строки 18991–18993

```
18990 Захват лямбды — []
18992 Возвращает TTuple<FWeakObjectPtr, FWeakObjectPtr>(InPair.Key, InPair.Value)
```

<a id="sym-1359170"></a>

## UEngine::CopyPropertiesForUnrelatedObjects::__anond22f5df53d02

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 18998 · function

```
UEngine::CopyPropertiesForUnrelatedObjects::__anond22f5df53d02()
```

Лямбда AST · строки 18998–19010

```
18997 Захват лямбды — [WeakReferenceReplacementMap = MoveTemp(WeakReferenceReplacementMap)]
18999 Объявляет — TMap<UObject*, UObject*> ValidReferenceReplacementMap;
19000 Вызывает Algo::TransformIf(WeakReferenceReplacementMap, ValidReferenceReplacementMap, [](const auto& InPair) { return InPair.Key.IsValid(); }, [](const auto& InPair) { return TTuple<UObject*, UObject*>( InPair.Key.Get(), InPair.Value.Get() ); })
19009 Вызывает GEngine->NotifyToolsOfObjectReplacement(ValidReferenceReplacementMap)
```

<a id="sym-1359171"></a>

## UEngine::CopyPropertiesForUnrelatedObjects::__anond22f5df53d02::__anond22f5df53e02

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19002 · function

```
UEngine::CopyPropertiesForUnrelatedObjects::__anond22f5df53d02::__anond22f5df53e02(const auto& InPair)
```

Лямбда AST · строки 19002–19004

```
19001 Захват лямбды — []
19003 Возвращает InPair.Key.IsValid()
```

<a id="sym-1359172"></a>

## UEngine::CopyPropertiesForUnrelatedObjects::__anond22f5df53d02::__anond22f5df53f02

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19006 · function

```
UEngine::CopyPropertiesForUnrelatedObjects::__anond22f5df53d02::__anond22f5df53f02(const auto& InPair)
```

Лямбда AST · строки 19006–19008

```
19005 Захват лямбды — []
19007 Возвращает TTuple<UObject*, UObject*>( InPair.Key.Get(), InPair.Value.Get() )
```

<a id="sym-1359173"></a>

## UEngine::GetGlobalFunctionCallspace

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19016 · function

```
int32 UEngine::GetGlobalFunctionCallspace(UFunction * Function,UObject * FunctionTarget,FFrame * Stack)
```

AST · строки 19016–19066

```
19018 Вызывает check(Function)
19020 Объявляет — const bool bIsAuthoritativeFunc = Function->HasAnyFunctionFlags(FUNC_BlueprintAuthorityOnly);
19021 Объявляет — const bool bIsCosmeticFunc = Function->HasAnyFunctionFlags(FUNC_BlueprintCosmetic);
19024 Если (bIsAuthoritativeFunc || bIsCosmeticFunc)
19026   Объявляет — UWorld* CurrentWorld = nullptr;
19027   Ветка препроцессора — #if !WITH_EDITOR
19029     Записывает в CurrentWorld значение GetCurrentPlayWorld()
19030     Ветка препроцессора — #else
19032       Объявляет — UWorld* PossibleWorld = nullptr;
19035       Если (FunctionTarget)
19037         Записывает в PossibleWorld значение FunctionTarget->GetWorld()
19041       Если (!PossibleWorld && Stack && Stack->Object)
19043         Записывает в PossibleWorld значение Stack->Object->GetWorld()
19046       Записывает в CurrentWorld значение GetCurrentPlayWorld(PossibleWorld)
19050   Если (CurrentWorld)
19052     Объявляет — ENetMode WorldNetMode = CurrentWorld->GetNetMode();
19053     Если (WorldNetMode == NM_DedicatedServer && bIsCosmeticFunc)
19055       Возвращает FunctionCallspace::Absorbed
19057     Если (WorldNetMode == NM_Client && bIsAuthoritativeFunc)
19059       Возвращает FunctionCallspace::Absorbed
19065 Возвращает FunctionCallspace::Local
```

<a id="sym-1359174"></a>

## UEngine::ShouldAbsorbAuthorityOnlyEvent

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19068 · function

```
bool UEngine::ShouldAbsorbAuthorityOnlyEvent()
```

AST · строки 19068–19077

```
19070 Объявляет — UWorld* CurrentWorld = GetCurrentPlayWorld();
19071 Если (CurrentWorld)
19073   Возвращает (CurrentWorld->GetNetMode() == NM_Client)
19076 Возвращает false
```

<a id="sym-1359175"></a>

## UEngine::ShouldAbsorbCosmeticOnlyEvent

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19079 · function

```
bool UEngine::ShouldAbsorbCosmeticOnlyEvent()
```

AST · строки 19079–19088

```
19081 Объявляет — UWorld* CurrentWorld = GetCurrentPlayWorld();
19082 Если (CurrentWorld)
19084   Возвращает (CurrentWorld->GetNetMode() == NM_DedicatedServer)
19087 Возвращает false
```

<a id="sym-1359176"></a>

## SetNearClipPlane

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19090 · function

```
void SetNearClipPlane(const TArray<FString> & Args)
```

AST · строки 19090–19101

```
19092 Объявляет — const float MinClipPlane = 1.0f;
19093 Объявляет — float NewClipPlane = 20.0f;
19094 Если (Args.Num())
19096   Записывает в NewClipPlane значение FCString::Atof(*Args[0])
19099 Вызывает SetNearClipPlaneGlobals(FMath::Max(NewClipPlane, MinClipPlane))
```

<a id="sym-1359177"></a>

## AllowHighQualityLightmaps

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19111 · function

```
bool AllowHighQualityLightmaps(const FStaticFeatureLevel FeatureLevel)
```

AST · строки 19111–19117

```
19113 Возвращает FPlatformProperties::SupportsHighQualityLightmaps() && (FeatureLevel > ERHIFeatureLevel::ES3_1) && (CVarAllowHighQualityLightMaps.GetValueOnAnyThread() != 0) && !IsMobilePlatform(GShaderPlatformForFeatureLevel[FeatureLevel])
```

<a id="sym-1359178"></a>

## FSystemResolution::SetMonitorIndex

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19119 · function

```
void FSystemResolution::SetMonitorIndex(int32 MonitorIndex)
```

Передаёт управление CVarMonitorIndex->Set с аргументами MonitorIndex. Сам вызов записан как отдельная инструкция.

AST · строки 19119–19122

```
19121 Вызывает CVarMonitorIndex->Set(MonitorIndex)
```

<a id="sym-1359179"></a>

## FSystemResolution::RequestResolutionChange

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19125 · function

```
void FSystemResolution::RequestResolutionChange(int32 InResX,int32 InResY,EWindowMode::Type InWindowMode)
```

AST · строки 19125–19151

```
19127 Если (FPlatformMisc::FullscreenSameAsWindowedFullscreen() && (InWindowMode == EWindowMode::Fullscreen))
19129   Записывает в InWindowMode значение EWindowMode::WindowedFullscreen
19132 Объявляет — FString WindowModeSuffix;
19133 Выбор ветви — switch (InWindowMode)
19135   Ветка EWindowMode::Windowed
19137     Записывает в WindowModeSuffix значение TEXT("w")
19138     Выходит из ближайшего цикла или switch — break;
19139   Ветка EWindowMode::WindowedFullscreen
19141     Записывает в WindowModeSuffix значение TEXT("wf")
19142     Выходит из ближайшего цикла или switch — break;
19143   Ветка EWindowMode::Fullscreen
19145     Записывает в WindowModeSuffix значение TEXT("f")
19146     Выходит из ближайшего цикла или switch — break;
19149 Объявляет — FString NewValue = FString::Printf(TEXT("%dx%d%s"), InResX, InResY, *WindowModeSuffix);
19150 Вызывает CVarSystemResolution->SetWithCurrentPriority(*NewValue)
```

<a id="sym-1359180"></a>

## FSystemResolution::ForceRefresh

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19153 · function

```
void FSystemResolution::ForceRefresh()
```

AST · строки 19153–19158

```
19155 Вызывает SetMonitorIndex(MonitorIndex)
19156 Вызывает RequestResolutionChange(ResX, ResY, WindowMode)
19157 Записывает в bForceRefresh значение true
```

<a id="sym-1359181"></a>

## UEngine::ExecEngineStat

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19162 · function

```
void UEngine::ExecEngineStat(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * InName)
```

AST · строки 19162–19170

```
19165 Записывает в GStatProcessingViewportClient значение ViewportClient
19167 Объявляет — FString StatCommand = "STAT ";
19168 Обновляет StatCommand операцией += с InName
19169 Вызывает Exec(World, *StatCommand, *GLog)
```

<a id="sym-1359182"></a>

## UEngine::IsEngineStat

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19172 · function

```
bool UEngine::IsEngineStat(const FString & InName)
```

AST · строки 19172–19183

```
19174 Цикл — for (int32 StatIdx = 0; StatIdx < EngineStats.Num(); StatIdx++)
19176   Объявляет — const FEngineStatFuncs& EngineStat = EngineStats[StatIdx];
19177   Если (EngineStat.CommandNameString == InName)
19179     Возвращает true
19182 Возвращает false
```

<a id="sym-1359183"></a>

## UEngine::SetEngineStat

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19185 · function

```
void UEngine::SetEngineStat(UWorld * World,FCommonViewportClient * ViewportClient,const FString & InName,const bool bShow)
```

AST · строки 19185–19191

```
19187 Если (ViewportClient && IsEngineStat(InName) && ViewportClient->IsStatEnabled(*InName) != bShow)
19189   Вызывает ExecEngineStat(World, ViewportClient, *InName)
```

<a id="sym-1359184"></a>

## UEngine::SetEngineStats

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19193 · function

```
void UEngine::SetEngineStats(UWorld * World,FCommonViewportClient * ViewportClient,const TArray<FString> & InNames,const bool bShow)
```

AST · строки 19193–19201

```
19195 Цикл — for (int32 StatIdx = 0; StatIdx < InNames.Num(); StatIdx++)
19198   Объявляет — const int32 StatIndex = bShow ? StatIdx : (InNames.Num() - 1) - StatIdx;
19199   Вызывает SetEngineStat(World, ViewportClient, *InNames[StatIndex], bShow)
```

<a id="sym-1359185"></a>

## UEngine::RenderEngineStats

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19203 · function

```
void UEngine::RenderEngineStats(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 LHSX,int32 & InOutLHSY,int32 RHSX,int32 & InOutRHSY,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 19203–19216

```
19205 Цикл — for (int32 StatIdx = 0; StatIdx < EngineStats.Num(); StatIdx++)
19207   Объявляет — const FEngineStatFuncs& EngineStat = EngineStats[StatIdx];
19208   Если (EngineStat.RenderFunc.IsBound() && (!Viewport->GetClient() || Viewport->GetClient()->IsStatEnabled(EngineStat.CommandNameString)))
19211     Объявляет — const int32 StatX = EngineStat.bIsRHS ? RHSX : LHSX;
19212     Объявляет — int32* StatY = EngineStat.bIsRHS ? &InOutRHSY : &InOutLHSY;
19213     Записывает в *StatY значение EngineStat.RenderFunc.Execute(World, Viewport, Canvas, StatX, *StatY, ViewLocation, ViewRotation)
```

<a id="sym-1359186"></a>

## UEngine::AddEngineStat

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19218 · function

```
void UEngine::AddEngineStat(const FName & InCommandName,const FName & InCategoryName,const FText & InDescriptionString,UEngine::FEngineStatRender InRenderFunc,UEngine::FEngineStatToggle InToggleFunc,const bool bInIsRHS)
```

AST · строки 19218–19223

```
19221 Объявляет — const FEngineStatFuncs& EngineStat = EngineStats.Add_GetRef(FEngineStatFuncs(InCommandName, InCategoryName, InDescriptionString, InRenderFunc, InToggleFunc, bInIsRHS));
19222 Вызывает NewStatDelegate.Broadcast(EngineStat.CommandName, EngineStat.CategoryName, EngineStat.DescriptionString)
```

<a id="sym-1359187"></a>

## UEngine::RemoveEngineStat

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19225 · function

```
void UEngine::RemoveEngineStat(const FName & InCommandName)
```

AST · строки 19225–19231

```
19227 Если (int32 Index = EngineStats.IndexOfByPredicate([InCommandName](const FEngineStatFuncs& CheckStat) { return CheckStat.CommandName == InCommandName; }))
19229   Вызывает EngineStats.RemoveAt(Index)
```

<a id="sym-1359188"></a>

## UEngine::RemoveEngineStat::__anond22f5df54002

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19227 · function

```
UEngine::RemoveEngineStat::__anond22f5df54002(const FEngineStatFuncs& CheckStat)
```

Лямбда AST · строки 19227–19227

```
19227 Захват лямбды — [InCommandName]
19227 Возвращает CheckStat.CommandName == InCommandName
```

<a id="sym-1359189"></a>

## UEngine::RenderStatVersion

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19235 · function

```
int32 UEngine::RenderStatVersion(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 19235–19253

```
19237 Если (!GIsHighResScreenshot && !GIsDumpingMovie && GAreScreenMessagesEnabled)
19239   Если (!bSuppressMapWarnings)
19241     Объявляет — FText Text = FText::FromString(Viewport->AppVersionString);
19242     Объявляет — int32 XSize = 0;
19243     Объявляет — int32 YSize = 0;
19244     Вызывает StringSize(GEngine->GetSmallFont(), XSize, YSize, *Text.ToString())
19246     Объявляет — FCanvasTextItem TextItem(FVector2D(X - XSize, Y), Text, GetSmallFont(), FLinearColor::Yellow);
19247     Вызывает TextItem.EnableShadow(FLinearColor::Black)
19248     Вызывает Canvas->DrawItem(TextItem)
19249     Обновляет Y операцией += с TextItem.DrawnSize.Y
19252 Возвращает Y
```

<a id="sym-1359190"></a>

## UEngine::ToggleStatDetailed

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19257 · function

```
bool UEngine::ToggleStatDetailed(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

AST · строки 19257–19294

```
19259 Если ( ViewportClient == nullptr )
19262   Возвращает false
19266 Объявляет — static bool bSetup = false;
19267 Объявляет — static TArray<FString> DetailedStats;
19268 Если (!bSetup)
19270   Записывает в bSetup значение true
19271   Вызывает DetailedStats.Add(TEXT("FPS"))
19272   Вызывает DetailedStats.Add(TEXT("Unit"))
19273   Вызывает DetailedStats.Add(TEXT("UnitCriticalPath"))
19274   Вызывает DetailedStats.Add(TEXT("UnitMax"))
19275   Вызывает DetailedStats.Add(TEXT("UnitGraph"))
19276   Вызывает DetailedStats.Add(TEXT("Raw"))
19277   Вызывает DetailedStats.Add(TEXT("Version"))
19278   Вызывает DetailedStats.Add(TEXT("TSR"))
19282 Объявляет — const bool bSkip = Stream ? FParse::Param(Stream, TEXT("Skip")) : false;
19283 Если (!bSkip)
19286   Объявляет — const bool bShowDetailed = ViewportClient->IsStatEnabled(TEXT("Detailed"));
19287   Вызывает SetEngineStats(World, ViewportClient, DetailedStats, bShowDetailed)
19290   Вызывает SetEngineStat(World, ViewportClient, TEXT("UnitTime"), !bShowDetailed)
19293 Возвращает true
```

<a id="sym-1359191"></a>

## UEngine::ToggleStatFPS

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19297 · function

```
bool UEngine::ToggleStatFPS(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

AST · строки 19297–19308

```
19299 Объявляет — const bool bShowFPS = ViewportClient->IsStatEnabled(TEXT("FPS"));
19300 Объявляет — const bool bShowDetailed = ViewportClient->IsStatEnabled(TEXT("Detailed"));
19301 Если (!bShowFPS && bShowDetailed)
19304   Вызывает ExecEngineStat(World, ViewportClient, TEXT("Detailed -Skip"))
19307 Возвращает true
```

<a id="sym-1359192"></a>

## UEngine::RenderStatFPS

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19310 · function

```
int32 UEngine::RenderStatFPS(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 19310–19368

```
19313 Объявляет — UFont* Font = FPlatformProperties::SupportsWindowedMode() ? GetSmallFont() : GetMediumFont();
19316 Объявляет — const FColor FPSColor = GetFrameTimeDisplayColor(GAverageMS);
19319 Объявляет — const int32 RowHeight = FMath::TruncToInt(Font->GetMaxCharHeight() * 1.1f);
19321 Если (CustomTimeStep)
19323   Объявляет — ECustomTimeStepSynchronizationState State = CustomTimeStep->GetSynchronizationState();
19324   Объявляет — FString CustomTimeStepName = CustomTimeStep->GetDisplayName();
19325   Объявляет — int32 NewX = X - Font->GetStringSize(*CustomTimeStepName);
19326   Выбор ветви — switch (State)
19328     Ветка ECustomTimeStepSynchronizationState::Closed
19329       Вызывает Canvas->DrawShadowedString(NewX, Y, *FString::Printf(TEXT("%s : Closed"), *CustomTimeStepName), Font, FColor::Red)
19330       Выходит из ближайшего цикла или switch — break;
19331     Ветка ECustomTimeStepSynchronizationState::Error
19332       Вызывает Canvas->DrawShadowedString(NewX, Y, *FString::Printf(TEXT("%s : Error"), *CustomTimeStepName), Font, FColor::Red)
19333       Выходит из ближайшего цикла или switch — break;
19334     Ветка ECustomTimeStepSynchronizationState::Synchronized
19335       Вызывает Canvas->DrawShadowedString(NewX, Y, *FString::Printf(TEXT("%s : Synchronized"), *CustomTimeStepName), Font, FColor::Green)
19336       Выходит из ближайшего цикла или switch — break;
19337     Ветка ECustomTimeStepSynchronizationState::Synchronizing
19338       Вызывает Canvas->DrawShadowedString(NewX, Y, *FString::Printf(TEXT("%s : Synchronizing"), *CustomTimeStepName), Font, FColor::Yellow)
19339       Выходит из ближайшего цикла или switch — break;
19340     Ветка default
19341       Вызывает check(false)
19342       Выходит из ближайшего цикла или switch — break;
19344   Обновляет Y операцией += с RowHeight
19348 Вызывает Canvas->DrawShadowedString( X, Y, *FString::Printf(TEXT("%5.2f FPS"), GAverageFPS), Font, FPSColor )
19355 Обновляет Y операцией += с RowHeight
19358 Вызывает Canvas->DrawShadowedString( X, Y, *FString::Printf(TEXT("%5.2f ms"), GAverageMS), Font, FPSColor )
19365 Обновляет Y операцией += с RowHeight
19367 Возвращает Y
```

<a id="sym-1359193"></a>

## UEngine::ToggleStatHitches

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19371 · function

```
bool UEngine::ToggleStatHitches(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

AST · строки 19371–19375

```
19373 Вызывает FPlatformProcess::Sleep(0.11f)
19374 Возвращает false
```

<a id="sym-1359194"></a>

## UEngine::RenderStatHitches

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19377 · function

```
int32 UEngine::RenderStatHitches(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 19377–19386

```
19380 Если (Viewport->GetClient())
19382   Вызывает checkf(Viewport->GetClient()->GetStatHitchesData(), TEXT("StatHitchesData must be allocated for this viewport if you wish to display stat."))
19383   Записывает в Y значение Viewport->GetClient()->GetStatHitchesData()->DrawStat(Viewport, Canvas, X, Y)
19385 Возвращает Y
```

<a id="sym-1359195"></a>

## UEngine::RenderStatSummary

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19389 · function

```
int32 UEngine::RenderStatSummary(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 19389–19410

```
19392 Объявляет — UFont* Font = FPlatformProperties::SupportsWindowedMode() ? GetSmallFont() : GetMediumFont();
19395 Объявляет — FPlatformMemoryStats MemoryStats = FPlatformMemory::GetStats();
19396 Объявляет — float MemoryInMByte = MemoryStats.UsedPhysical / 1024.f / 1024.f;
19399 Вызывает Canvas->DrawShadowedString( X, Y, *FString::Printf(TEXT("%5.2f MByte"), MemoryInMByte), Font, FColor(30, 144, 255) )
19407 Объявляет — const int32 RowHeight = FMath::TruncToInt(Font->GetMaxCharHeight() * 1.1f);
19408 Обновляет Y операцией += с RowHeight
19409 Возвращает Y
```

<a id="sym-1359196"></a>

## UEngine::ToggleStatNamedEvents

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19413 · function

```
bool UEngine::ToggleStatNamedEvents(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

AST · строки 19413–19440

```
19415 Если ( ViewportClient == nullptr )
19418   Возвращает false
19422 Если (ViewportClient->IsStatEnabled(TEXT("NamedEvents")))
19424   Если (GCycleStatsShouldEmitNamedEvents == 0)
19426     Вызывает StatsPrimaryEnableAdd()
19428   Операция — GCycleStatsShouldEmitNamedEvents++
19431 Иначе
19433   Если (GCycleStatsShouldEmitNamedEvents == 1)
19435     Вызывает StatsPrimaryEnableSubtract()
19437   Записывает в GCycleStatsShouldEmitNamedEvents значение FMath::Max(0, GCycleStatsShouldEmitNamedEvents - 1)
19439 Возвращает false
```

<a id="sym-1359197"></a>

## UEngine::ToggleStatVerboseNamedEvents

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19443 · function

```
bool UEngine::ToggleStatVerboseNamedEvents(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

AST · строки 19443–19453

```
19445 Записывает в GShouldEmitVerboseNamedEvents значение !GShouldEmitVerboseNamedEvents
19447 Если (GShouldEmitVerboseNamedEvents && ViewportClient && !ViewportClient->IsStatEnabled(TEXT("NamedEvents")))
19449   Вызывает SetEngineStat(World, ViewportClient, TEXT("NamedEvents"), true)
19452 Возвращает false
```

<a id="sym-1359198"></a>

## UEngine::RenderNamedEventsEnabled

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19455 · function

```
int32 UEngine::RenderNamedEventsEnabled(FCanvas * Canvas,int32 X,int32 Y)
```

AST · строки 19455–19469

```
19457 Если (GCycleStatsShouldEmitNamedEvents)
19459   Объявляет — const FText Text = GShouldEmitVerboseNamedEvents ? LOCTEXT("VERBOSENAMEDEVENTSENABLED", "VERBOSE NAMED EVENTS ENABLED") : LOCTEXT("NAMEDEVENTSENABLED", "NAMED EVENTS ENABLED");
19462   Обновляет X операцией -= с GShouldEmitVerboseNamedEvents ? 100 : 42
19463   Объявляет — FCanvasTextItem TextItem(FVector2D(X, Y), Text, GetSmallFont(), FLinearColor::Blue);
19464   Вызывает TextItem.EnableShadow(FLinearColor::Black)
19465   Вызывает Canvas->DrawItem(TextItem)
19466   Обновляет Y операцией += с TextItem.DrawnSize.Y
19468 Возвращает Y
```

<a id="sym-1359199"></a>

## UEngine::RenderStatColorList

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19472 · function

```
int32 UEngine::RenderStatColorList(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 19472–19512

```
19474 Объявляет — UFont* Font = GetTinyFont();
19476 Объявляет — const int32 LineHeight = FMath::TruncToInt(Font->GetMaxCharHeight());
19477 Объявляет — const int32 ColorsNum = GColorList.GetColorsNum();
19478 Объявляет — const int32 MaxLinesInColumn = 35;
19479 Объявляет — const int32 ColumnsNum = FMath::CeilToInt((float)ColorsNum / (float)MaxLinesInColumn);
19481 Обновляет Y операцией += с 16
19482 Объявляет — const int32 SavedY = Y;
19483 Объявляет — int32 LowestY = Y + MaxLinesInColumn * LineHeight;
19486 Цикл — for (int32 ColumnIndex = 0; ColumnIndex < ColumnsNum; ColumnIndex++)
19488   Объявляет — int32 LineWidthMax = 0;
19490   Цикл — for (int32 ColColorIndex = 0; ColColorIndex < MaxLinesInColumn; ColColorIndex++)
19492     Объявляет — const int32 ColorIndex = ColumnIndex * MaxLinesInColumn + ColColorIndex;
19493     Если (ColorIndex >= ColorsNum)
19495       Выходит из ближайшего цикла или switch — break;
19498     Объявляет — const FColor& Color = GColorList.GetFColorByIndex(ColorIndex);
19499     Объявляет — const FString Line = *FString::Printf(TEXT("%3i %s %s"), ColorIndex, *GColorList.GetColorNameByIndex(ColorIndex), *Color.ToString());
19501     Записывает в LineWidthMax значение FMath::Max(LineWidthMax, Font->GetStringSize(*Line))
19503     Вызывает Canvas->DrawShadowedString(X, Y, *Line, Font, FLinearColor(Color))
19504     Обновляет Y операцией += с LineHeight
19507   Обновляет X операцией += с LineWidthMax
19508   Записывает в LineWidthMax значение 0
19509   Записывает в Y значение SavedY
19511 Возвращает LowestY
```

<a id="sym-1359200"></a>

## UEngine::RenderStatLevels

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19516 · function

```
int32 UEngine::RenderStatLevels(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 19516–19604

```
19518 Объявляет — int32 MaxY = Y;
19519 Объявляет — const TArray<FSubLevelStatus> SubLevelsStatusList = GetSubLevelsStatus(World);
19525 Вызывает Canvas->DrawShadowedString(X, Y, TEXT("Levels"), GetSmallFont(), FLinearColor::White)
19526 Обновляет Y операцией += с 12
19528 Объявляет — FString MapShortName;
19529 Если (SubLevelsStatusList.Num())
19532   Объявляет — FString MapName = SubLevelsStatusList[0].PackageName.ToString();
19533   Записывает в MapShortName значение FPackageName::GetShortName(MapName)
19534   Объявляет — UPackage* LevelPackage = FindObjectFast<UPackage>(NULL, SubLevelsStatusList[0].PackageName);
19535   Если (SubLevelsStatusList[0].bPlayerInside)
19537     Записывает в MapName значение *FString::Printf(TEXT("->  %s - %4.1f sec"), *MapName, LevelPackage->GetLoadTime())
19539   Иначе
19541     Записывает в MapName значение *FString::Printf(TEXT("    %s - %4.1f sec"), *MapName, LevelPackage->GetLoadTime())
19544   Вызывает Canvas->DrawShadowedString(X, Y, *MapName, GetSmallFont(), FColor(127, 127, 127))
19545   Обновляет Y операцией += с 12
19548 Объявляет — int32 BaseY = Y;
19551 Объявляет — float CurrentColumnWidth = 0.f;
19552 Объявляет — float TextWidth = 0.f;
19553 Объявляет — float TextHeight = 0.f;
19555 Цикл — for (int32 LevelIdx = 1; LevelIdx < SubLevelsStatusList.Num(); ++LevelIdx)
19557   Объявляет — const FSubLevelStatus& LevelStatus = SubLevelsStatusList[LevelIdx];
19560   Если (Y > Canvas->GetRenderTarget()->GetSizeXY().Y - 30)
19562     Записывает в MaxY значение FMath::Max(MaxY, Y)
19563     Записывает в Y значение BaseY
19564     Обновляет X операцией += с CurrentColumnWidth
19565     Записывает в CurrentColumnWidth значение 0.f
19568   Объявляет — FColor Color = ULevelStreaming::GetLevelStreamingStatusColor(LevelStatus.StreamingStatus);
19569   Объявляет — const TCHAR* StatusDisplayName = ULevelStreaming::GetLevelStreamingStatusDisplayName(LevelStatus.StreamingStatus);
19570   Объявляет — FString LevelPackageName = LevelStatus.LevelLabel.IsEmpty() ? LevelStatus.PackageName.ToString() : LevelStatus.LevelLabel;
19571   Объявляет — FString DisplayName = UWorld::RemovePIEPrefix(FPackageName::GetShortName(LevelPackageName));
19573   Если (LevelStatus.LODIndex != INDEX_NONE)
19575     Обновляет DisplayName операцией += с FString::Printf(TEXT(" [LOD%d]"), LevelStatus.LODIndex+1)
19578   Объявляет — UPackage* LevelPackage = FindObjectFast<UPackage>(NULL, LevelStatus.PackageName);
19580   Если (LevelPackage && (LevelPackage->GetLoadTime() > 0) && (LevelStatus.StreamingStatus != LEVEL_Unloaded))
19584     Обновляет DisplayName операцией += с FString::Printf(TEXT(" - %4.1f sec"), LevelPackage->GetLoadTime())
19586   Иначе
19588     Объявляет — const float AsyncLoadPercentage = GetAsyncLoadPercentage(*LevelStatus.PackageName.ToString());
19589     Если (AsyncLoadPercentage >= 0.0f)
19591       Объявляет — const int32 Percentage = FMath::TruncToInt(AsyncLoadPercentage);
19592       Обновляет DisplayName операцией += с FString::Printf(TEXT(" - %3i %%"), Percentage)
19596   Записывает в DisplayName значение *FString::Printf(TEXT("%s %s %s (%s)"), (LevelStatus.bPlayerInside ? TEXT("->") : TEXT("  ")), (LevelStatus.bInConsiderList ? TEXT("*") : TEXT(" ")), *DisplayName, StatusDisplayName)
19598   Вызывает Canvas->DrawShadowedString(X + 4, Y, *DisplayName, GetSmallFont(), Color)
19599   Вызывает UCanvas::StrLen(GetSmallFont(), *DisplayName, TextWidth, TextHeight, /*bDPIAware*/false, Canvas)
19600   Записывает в CurrentColumnWidth значение FMath::Max(CurrentColumnWidth, TextWidth)
19601   Обновляет Y операцией += с TextHeight
19603 Возвращает FMath::Max(MaxY, Y)
```

<a id="sym-1359201"></a>

## UEngine::RenderStatLevelMap

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19607 · function

```
int32 UEngine::RenderStatLevelMap(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 19607–19687

```
19609 Объявляет — const FVector2D MapOrigin = FVector2D(512, 128);
19610 Объявляет — const FVector2D MapSize = FVector2D(512, 512);
19613 Объявляет — const TArray<FSubLevelStatus> SubLevelsStatusList = GetSubLevelsStatus(World);
19616 Объявляет — FBox AllVolBounds(ForceInit);
19617 Перебор — for (const FSubLevelStatus& LevelStatus : SubLevelsStatusList)
19619   Объявляет — ULevelStreaming* LevelStreaming = World->GetLevelStreamingForPackageName(LevelStatus.PackageName);
19620   Если (LevelStreaming && LevelStreaming->bDrawOnLevelStatusMap)
19622     Обновляет AllVolBounds операцией += с LevelStreaming->GetStreamingVolumeBounds()
19629 Объявляет — FVector VolBoundsSize = (AllVolBounds.Max - AllVolBounds.Min);
19630 Объявляет — float ScaleX = MapSize.X / VolBoundsSize.X;
19631 Объявляет — float ScaleY = MapSize.Y / VolBoundsSize.Y;
19632 Объявляет — float UseScale = FMath::Min(ScaleX, ScaleY);
19635 Объявляет — FVector NewVolBoundsSize = VolBoundsSize;
19636 Записывает в NewVolBoundsSize.X значение MapSize.X / UseScale
19637 Записывает в NewVolBoundsSize.Y значение MapSize.Y / UseScale
19638 Объявляет — FVector DeltaBounds = (NewVolBoundsSize - VolBoundsSize);
19639 Обновляет AllVolBounds.Min операцией -= с 0.5f * DeltaBounds
19640 Обновляет AllVolBounds.Max операцией += с 0.5f * DeltaBounds
19643 Объявляет — FVector2D TopLeftPos(AllVolBounds.Max.X, AllVolBounds.Min.Y);
19644 Объявляет — FVector2D BottomRightPos(AllVolBounds.Min.X, AllVolBounds.Max.Y);
19648 Перебор — for (const FSubLevelStatus& LevelStatus : SubLevelsStatusList)
19651   Объявляет — FColor StatusColor = ULevelStreaming::GetLevelStreamingStatusColor(LevelStatus.StreamingStatus);
19652   Записывает в StatusColor.A значение 64
19654   Объявляет — ULevelStreaming* LevelStreaming = World->GetLevelStreamingForPackageName(LevelStatus.PackageName);
19655   Если (LevelStreaming && LevelStreaming->bDrawOnLevelStatusMap)
19657     Цикл — for (int32 VolIdx = 0; VolIdx < LevelStreaming->EditorStreamingVolumes.Num(); VolIdx++)
19659       Объявляет — ALevelStreamingVolume* StreamingVol = LevelStreaming->EditorStreamingVolumes[VolIdx];
19660       Если (StreamingVol)
19662         Вызывает DrawVolumeOnCanvas(StreamingVol, Canvas, TopLeftPos, BottomRightPos, MapOrigin, MapSize, StatusColor)
19673 Вызывает check(ViewLocation)
19674 Объявляет — const FVector2D PlayerMapPos = TransformLocationToMap(TopLeftPos, BottomRightPos, MapOrigin, MapSize, *ViewLocation);
19677 Вызывает check(ViewRotation)
19678 Объявляет — float PlayerYaw = (ViewRotation->Yaw * UE_PI / 180.f) - (0.5f * UE_PI);
19679 Объявляет — const FVector2D M0 = PlayerMapPos + RotateVec2D(FVector2D(7, 0), PlayerYaw);
19680 Объявляет — const FVector2D M1 = PlayerMapPos + RotateVec2D(FVector2D(-7, 5), PlayerYaw);
19681 Объявляет — const FVector2D M2 = PlayerMapPos + RotateVec2D(FVector2D(-7, -5), PlayerYaw);
19683 Объявляет — FCanvasTriangleItem TriItem(M0, M1, M2, GWhiteTexture);
19684 Вызывает Canvas->DrawItem(TriItem)
19686 Возвращает Y
```

<a id="sym-1359202"></a>

## UEngine::ToggleStatUnit

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19690 · function

```
bool UEngine::ToggleStatUnit(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

AST · строки 19690–19717

```
19692 Если ( ViewportClient == nullptr )
19695   Возвращает false
19698 Объявляет — const bool bShowUnitMaxTimes = ViewportClient->IsStatEnabled(TEXT("UnitMax"));
19699 Если (bShowUnitMaxTimes != false)
19702   Вызывает ExecEngineStat(World, ViewportClient, TEXT("UnitMax"))
19705   Вызывает SetEngineStat(World, ViewportClient, TEXT("Unit"), true)
19708 Объявляет — const bool bShowUnitTimes = ViewportClient->IsStatEnabled(TEXT("Unit"));
19709 Объявляет — const bool bShowDetailed = ViewportClient->IsStatEnabled(TEXT("Detailed"));
19710 Если (!bShowUnitTimes && bShowDetailed)
19713   Вызывает ExecEngineStat(World, ViewportClient, TEXT("Detailed -Skip"))
19716 Возвращает true
```

<a id="sym-1359203"></a>

## UEngine::RenderStatUnit

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19719 · function

```
int32 UEngine::RenderStatUnit(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 19719–19729

```
19722 Если (Viewport->GetClient())
19724   Вызывает checkf(Viewport->GetClient()->GetStatUnitData(), TEXT("StatUnitData must be allocated for this viewport if you wish to display stat."))
19725   Записывает в Y значение Viewport->GetClient()->GetStatUnitData()->DrawStat(Viewport, Canvas, X, Y)
19728 Возвращает Y
```

<a id="sym-1359204"></a>

## UEngine::ToggleStatThermals

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19732 · function

```
bool UEngine::ToggleStatThermals(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

AST · строки 19732–19741

```
19734 Если (ViewportClient == nullptr)
19737   Возвращает false
19740 Возвращает true
```

<a id="sym-1359205"></a>

## UEngine::RenderStatThermals

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19743 · function

```
int32 UEngine::RenderStatThermals(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 19743–19753

```
19746 Если (Viewport->GetClient())
19748   Вызывает checkf(Viewport->GetClient()->GetStatThermalsData(), TEXT("StatThermalsData must be allocated for this viewport if you wish to display stat."))
19749   Записывает в Y значение Viewport->GetClient()->GetStatThermalsData()->DrawStat(Viewport, Canvas, X, Y)
19752 Возвращает Y
```

<a id="sym-1359206"></a>

## UEngine::RenderStatDrawCount

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19756 · function

```
int32 UEngine::RenderStatDrawCount(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 19756–19816

```
19758 Ветка препроцессора — #if HAS_GPU_STATS
19760   Объявляет — int32 TotalCount[MAX_NUM_GPUS] = { 0 };
19762   Объявляет — FRHIDrawStatsCategory::FManager const& Manager = FRHIDrawStatsCategory::GetManager();
19765   Объявляет — FScopeLock Lock(&Manager.DisplayCountsCS);
19767   Цикл — for (int32 Index = 0; Index < Manager.NumCategory; ++Index)
19769     Перебор — for (uint32 GPUIndex : FRHIGPUMask::All())
19771       Обновляет TotalCount[GPUIndex] операцией += с Manager.DisplayCounts[Index][GPUIndex]
19772       Объявляет — FRHIDrawStatsCategory* CategoryName = Manager.Array[Index];
19774       Вызывает Canvas->DrawShadowedString( X - 100, Y, *FString::Printf( TEXT("%s%s: %i"), *CategoryName->Name.ToString(), GNumExplicitGPUsForRendering > 1 ? *FString::Printf(TEXT(" (GPU%u)"), GPUIndex) : TEXT(""), Manager.DisplayCounts[Index][GPUIndex] ), GetSmallFont(), FColor::Green )
19786       Обновляет Y операцией += с 12
19791   Перебор — for (uint32 GPUIndex : FRHIGPUMask::All())
19793     Вызывает Canvas->DrawShadowedString( X - 100, Y, *FString::Printf( TEXT("Total%s: %i"), GNumExplicitGPUsForRendering > 1 ? *FString::Printf(TEXT(" (GPU%u)"), GPUIndex) : TEXT(""), TotalCount[GPUIndex] ), GetSmallFont(), FColor::Green )
19804     Обновляет Y операцией += с 12
19807   Ветка препроцессора — #else
19808     Вызывает Canvas->DrawShadowedString(X - 200, Y, *FString::Printf(TEXT("DrawCount only supported with HAS_GPU_STATS")), GetSmallFont(), FColor::Red)
19815 Возвращает Y
```

<a id="sym-1359207"></a>

## UEngine::ToggleStatUnitCriticalPath

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19821 · function

```
bool UEngine::ToggleStatUnitCriticalPath(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

AST · строки 19821–19847

```
19823 Если (ViewportClient == nullptr)
19826   Возвращает false
19828 Объявляет — const bool bShowUnitCriticalPathTimes = ViewportClient->IsStatEnabled(TEXT("UnitCriticalPath"));
19829 Если (bShowUnitCriticalPathTimes)
19832   Вызывает SetEngineStat(World, ViewportClient, TEXT("Unit"), true)
19835   Вызывает SetEngineStat(World, ViewportClient, TEXT("UnitCriticalPath"), true)
19837 Иначе
19839   Объявляет — const bool bShowDetailed = ViewportClient->IsStatEnabled(TEXT("Detailed"));
19840   Если (bShowDetailed)
19843     Вызывает ExecEngineStat(World, ViewportClient, TEXT("Detailed -Skip"))
19846 Возвращает true
```

<a id="sym-1359208"></a>

## UEngine::ToggleStatUnitMax

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19850 · function

```
bool UEngine::ToggleStatUnitMax(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

AST · строки 19850–19876

```
19852 Если ( ViewportClient == nullptr )
19855   Возвращает false
19857 Объявляет — const bool bShowUnitMaxTimes = ViewportClient->IsStatEnabled(TEXT("UnitMax"));
19858 Если (bShowUnitMaxTimes)
19861   Вызывает SetEngineStat(World, ViewportClient, TEXT("Unit"), true)
19864   Вызывает SetEngineStat(World, ViewportClient, TEXT("UnitMax"), true)
19866 Иначе
19868   Объявляет — const bool bShowDetailed = ViewportClient->IsStatEnabled(TEXT("Detailed"));
19869   Если (bShowDetailed)
19872     Вызывает ExecEngineStat(World, ViewportClient, TEXT("Detailed -Skip"))
19875 Возвращает true
```

<a id="sym-1359209"></a>

## UEngine::ToggleStatUnitGraph

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19879 · function

```
bool UEngine::ToggleStatUnitGraph(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

AST · строки 19879–19905

```
19881 Если ( ViewportClient == nullptr )
19884   Возвращает false
19886 Объявляет — const bool bShowUnitGraph = ViewportClient->IsStatEnabled(TEXT("UnitGraph"));
19887 Если (bShowUnitGraph)
19890   Вызывает SetEngineStat(World, ViewportClient, TEXT("Unit"), true)
19893   Вызывает SetEngineStat(World, ViewportClient, TEXT("UnitTime"), true)
19895 Иначе
19897   Объявляет — const bool bShowDetailed = ViewportClient->IsStatEnabled(TEXT("Detailed"));
19898   Если (bShowDetailed)
19901     Вызывает ExecEngineStat(World, ViewportClient, TEXT("Detailed -Skip"))
19904 Возвращает true
```

<a id="sym-1359210"></a>

## UEngine::ToggleStatUnitTime

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19908 · function

```
bool UEngine::ToggleStatUnitTime(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

AST · строки 19908–19922

```
19910 Если ( ViewportClient == nullptr )
19913   Возвращает false
19915 Объявляет — const bool bShowUnitTime = ViewportClient->IsStatEnabled(TEXT("UnitTime"));
19916 Если (bShowUnitTime)
19919   Вызывает SetEngineStat(World, ViewportClient, TEXT("UnitGraph"), true)
19921 Возвращает true
```

<a id="sym-1359211"></a>

## UEngine::ToggleStatRaw

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19925 · function

```
bool UEngine::ToggleStatRaw(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

AST · строки 19925–19940

```
19927 Объявляет — const bool bShowRaw = ViewportClient->IsStatEnabled(TEXT("Raw"));
19928 Объявляет — const bool bShowDetailed = ViewportClient->IsStatEnabled(TEXT("Detailed"));
19929 Если (bShowRaw)
19932   Вызывает SetEngineStat(World, ViewportClient, TEXT("UnitGraph"), true)
19934 Иначе
19934   Если (bShowDetailed)
19937     Вызывает ExecEngineStat(World, ViewportClient, TEXT("Detailed -Skip"))
19939 Возвращает true
```

<a id="sym-1359212"></a>

## UEngine::ToggleStatTSR

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19943 · function

```
bool UEngine::ToggleStatTSR(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

AST · строки 19943–19969

```
19945 Если (ViewportClient == nullptr)
19948   Возвращает false
19950 Объявляет — const bool bShowTSR = ViewportClient->IsStatEnabled(TEXT("TSR"));
19951 Если (bShowTSR)
19954   Вызывает SetEngineStat(World, ViewportClient, TEXT("Unit"), true)
19957   Вызывает SetEngineStat(World, ViewportClient, TEXT("TSR"), true)
19959 Иначе
19961   Объявляет — const bool bShowDetailed = ViewportClient->IsStatEnabled(TEXT("Detailed"));
19962   Если (bShowDetailed)
19965     Вызывает ExecEngineStat(World, ViewportClient, TEXT("Detailed -Skip"))
19968 Возвращает true
```

<a id="sym-1359213"></a>

## TickAssetLoadTest

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 19977 · function

```
void TickAssetLoadTest(bool bInfinite=false)
```

AST · строки 19977–20034

```
19979 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UEngine_TickAssetLoadTest)
19981 Вызывает check(IsInGameThread())
19982 Объявляет — static FRandomStream RNG(FPlatformTime::Cycles());
19983 Объявляет — static int32 RequestsOutstanding = 0;
19984 Объявляет — static int32 NumProcessed = 0;
19985 Если (!IsEngineExitRequested())
19987   Если (RequestsOutstanding < 100)
19989     Объявляет — int32 IndexToDo;
19990     Объявляет — bool bFirstTime = false;
19991     Если (NumProcessed < AssetLoadTest_Filenames.Num())
19993       Записывает в IndexToDo значение (NumProcessed * 9973) % AssetLoadTest_Filenames.Num()
19994       Записывает в bFirstTime значение true
19996     Иначе
19998       Записывает в IndexToDo значение RNG.RandRange(0, AssetLoadTest_Filenames.Num() - 1)
20000     Объявляет — FString TestFile = AssetLoadTest_Filenames[IndexToDo];
20001     Объявляет — int32 CapturedNumProcessed = NumProcessed;
20002     Вызывает LoadPackageAsync(TestFile, FLoadPackageAsyncDelegate::CreateLambda( [CapturedNumProcessed, bFirstTime](const FName& PackageName, UPackage* LoadedPackage, EAsyncLoadingResult::Type Result) { check(IsInGameThread()); check(Result == EAsyncLoadingResult::Succeeded); UE_LOGF(LogStreaming, Log, "UAssetLoadTest[%9d] - %ls %ls", CapturedNumProcessed, bFirstTime ? TEXT("Loaded") : TEXT("Reloaded"), *PackageName.ToString()); RequestsOutstanding--; } ))
20011     Операция — RequestsOutstanding++
20012     Операция — NumProcessed++
20014   Объявляет — uint64 LocalFrameCounter = GFrameCounter;
20015   Если (bInfinite)
20017     Записывает в LocalFrameCounter значение NumProcessed / 10
20021   Если (LocalFrameCounter % (30 * 13) == 0)
20023     Вызывает UE_LOGF(LogStreaming, Log, "Flushing Async Loading Test***************************************************")
20024     Вызывает FlushAsyncLoading()
20025     Вызывает check(RequestsOutstanding == 0)
20027   Если (bInfinite && LocalFrameCounter % (30 * 10) == 0)
20029     Вызывает UE_LOGF(LogStreaming, Log, "GC****************************************************************************")
20030     Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS, true)
20031     Вызывает check(RequestsOutstanding == 0)
```

<a id="sym-1359214"></a>

## TickAssetLoadTest::__anond22f5df54102

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20004 · function

```
TickAssetLoadTest::__anond22f5df54102(const FName& PackageName, UPackage* LoadedPackage, EAsyncLoadingResult::Type Result)
```

Лямбда AST · строки 20004–20009

```
20003 Захват лямбды — [CapturedNumProcessed, bFirstTime]
20005 Вызывает check(IsInGameThread())
20006 Вызывает check(Result == EAsyncLoadingResult::Succeeded)
20007 Вызывает UE_LOGF(LogStreaming, Log, "UAssetLoadTest[%9d] - %ls %ls", CapturedNumProcessed, bFirstTime ? TEXT("Loaded") : TEXT("Reloaded"), *PackageName.ToString())
20008 Операция — RequestsOutstanding--
```

<a id="sym-1359215"></a>

## DoUAssetLoadTest

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20036 · function

```
void DoUAssetLoadTest(const TArray<FString> & Args)
```

AST · строки 20036–20085

```
20038 Вызывает check(IsInGameThread())
20039 Если (AssetLoadTest_Filenames.Num())
20041   Вызывает UE_LOGF(LogConsoleResponse, Display, "Already running")
20042   Завершает вызов без значения
20044 Объявляет — FString MountPoint = FPaths::ProjectContentDir();
20045 Если (Args.Num() > 0 && !Args[0].StartsWith(TEXT("-")))
20047   Записывает в MountPoint значение Args[0]
20049 Объявляет — bool bInfinite = (Args.Num() > 0 && Args[0].StartsWith(TEXT("-infiniteloop"))) || (Args.Num() > 1 && Args[1].StartsWith(TEXT("-infiniteloop")));
20051 Вызывает UE_LOGF(LogConsoleResponse, Display, "Scanning disk, this might take 30s or more with a big game.")
20053 Вызывает IFileManager::Get().FindFilesRecursive(AssetLoadTest_Filenames, *MountPoint, TEXT("*.uasset"), true, false)
20054 Если (!AssetLoadTest_Filenames.Num())
20056   Вызывает UE_LOGF(LogConsoleResponse, Display, "Try again, no uasset files in %ls", *MountPoint)
20057   Завершает вызов без значения
20060 Если (bInfinite)
20062   Объявляет — static FRandomStream RNG(FPlatformTime::Cycles());
20063   Вызывает GEngine->Exec(nullptr, TEXT("log logstreaming log"))
20064   Вызывает UE_LOGF(LogConsoleResponse, Display, "Not all aspects of the game are running in an infinite loop like this. Things like stats may not get flushed because the frame never ends. This might appear to be leaking memory.")
20065   Цикл с условием — while (true)
20067     Вызывает TickAssetLoadTest(true)
20068     Вызывает GLog->FlushThreadedLogs()
20069     Объявляет — bool bUseTimeLimit = RNG.FRand() < .995f;
20070     Объявляет — bool bUseFullTimeLimit = bUseTimeLimit && RNG.FRand() < .5f;
20071     Объявляет — float TimeLimit = RNG.FRandRange(0.0011f, 0.025f);
20073     Вызывает ProcessAsyncLoading(bUseTimeLimit, bUseFullTimeLimit, TimeLimit)
20076 Иначе
20078   Вызывает GEngine->Exec(nullptr, TEXT("gc.TimeBetweenPurgingPendingKillObjects 10"))
20079   Вызывает UE_LOGF(LogConsoleResponse, Display, "gc.TimeBetweenPurgingPendingKillObjects set to 10, you might want to adjust that or do gc.CollectGarbageEveryFrame 1")
20081   Вызывает UE_LOGF(LogConsoleResponse, Display, "Testing %d uasset files in %ls", AssetLoadTest_Filenames.Num(), *MountPoint)
20082   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([](float Delta) -> bool { TickAssetLoadTest(); return true; }))
```

<a id="sym-1359216"></a>

## DoUAssetLoadTest::__anond22f5df54202

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20082 · function

```
bool DoUAssetLoadTest::__anond22f5df54202(float Delta)
```

Лямбда AST · строки 20082–20082

```
20082 Захват лямбды — []
20082 Вызывает TickAssetLoadTest()
20082 Возвращает true
```

<a id="sym-1359217"></a>

## FThreadConfig::FThreadConfig

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20097 · function

```
FThreadConfig::FThreadConfig()
```

AST · строки 20097–20097

```
20097 Записывает в Priority значение EThreadPriority::TPri_Normal
20097 Записывает в Affinity значение 0xFFFFFFFFFFFFFFFF
```

<a id="sym-1359218"></a>

## GetDefaultThreadConfigs

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20108 · function

```
void GetDefaultThreadConfigs()
```

AST · строки 20108–20121

```
20110 Записывает в TaskThreadConfig.Affinity значение FPlatformAffinity::GetTaskGraphThreadMask()
20111 Записывает в TaskBPThreadConfig.Affinity значение FPlatformAffinity::GetTaskGraphBackgroundTaskMask()
20112 Записывает в GameThreadConfig.Affinity значение FPlatformAffinity::GetMainGameMask()
20113 Записывает в RenderThreadConfig.Affinity значение FPlatformAffinity::GetRenderingThreadMask()
20114 Записывает в RHIThreadConfig.Affinity значение FPlatformAffinity::GetRHIThreadMask()
20116 Записывает в TaskThreadConfig.Priority значение FPlatformAffinity::GetTaskThreadPriority()
20117 Записывает в TaskBPThreadConfig.Priority значение FPlatformAffinity::GetTaskBPThreadPriority()
20118 Записывает в GameThreadConfig.Priority значение FPlatformAffinity::GetGameThreadPriority()
20119 Записывает в RenderThreadConfig.Priority значение FPlatformAffinity::GetRenderingThreadPriority()
20120 Записывает в RHIThreadConfig.Priority значение FPlatformAffinity::GetRHIThreadPriority()
```

<a id="sym-1359219"></a>

## StringToThreadPriority

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20123 · function

```
EThreadPriority StringToThreadPriority(FString InString)
```

AST · строки 20123–20154

```
20125 Если (InString == TEXT("TPri_Normal"))
20127   Возвращает EThreadPriority::TPri_Normal
20129 Если (InString == TEXT("TPri_AboveNormal"))
20131   Возвращает EThreadPriority::TPri_AboveNormal
20133 Если (InString == TEXT("TPri_BelowNormal"))
20135   Возвращает EThreadPriority::TPri_BelowNormal
20137 Если (InString == TEXT("TPri_Highest"))
20139   Возвращает EThreadPriority::TPri_Highest
20141 Если (InString == TEXT("TPri_Lowest"))
20143   Возвращает EThreadPriority::TPri_Lowest
20145 Если (InString == TEXT("TPri_SlightlyBelowNormal"))
20147   Возвращает EThreadPriority::TPri_SlightlyBelowNormal
20149 Если (InString == TEXT("TPri_TimeCritical"))
20151   Возвращает EThreadPriority::TPri_TimeCritical
20153 Возвращает EThreadPriority::TPri_Num
```

<a id="sym-1359220"></a>

## ThreadPriorityToString

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20157 · function

```
FString ThreadPriorityToString(EThreadPriority InPriority)
```

AST · строки 20157–20180

```
20159 Выбор ветви — switch (InPriority)
20161   Ветка EThreadPriority::TPri_Normal
20162     Возвращает FString("TPri_Normal")
20163   Ветка EThreadPriority::TPri_AboveNormal
20164     Возвращает FString("TPri_AboveNormal")
20165   Ветка EThreadPriority::TPri_BelowNormal
20166     Возвращает FString("TPri_BelowNormal")
20167   Ветка EThreadPriority::TPri_Highest
20168     Возвращает FString("TPri_Highest")
20169   Ветка EThreadPriority::TPri_Lowest
20170     Возвращает FString("TPri_Lowest")
20171   Ветка EThreadPriority::TPri_SlightlyBelowNormal
20172     Возвращает FString("TPri_SlightlyBelowNormal")
20173   Ветка EThreadPriority::TPri_TimeCritical
20174     Возвращает FString("TPri_TimeCritical")
20175   Ветка EThreadPriority::TPri_Num
20176   Ветка default
20177     Выходит из ближайшего цикла или switch — break;
20178 Операция — ;
20179 Возвращает FString("TPri_Undefined")
```

<a id="sym-1359221"></a>

## SetPriorityAndAffinityOnGameThread

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20183 · function

```
void SetPriorityAndAffinityOnGameThread()
```

AST · строки 20183–20192

```
20185 Если (GameThreadConfig.Priority != EThreadPriority::TPri_Num)
20187   Вызывает FPlatformProcess::SetThreadPriority(GameThreadConfig.Priority)
20188   Вызывает UE_LOGF(LogConsoleResponse, Display, "GT Priority %ls", *ThreadPriorityToString(GameThreadConfig.Priority))
20190 Вызывает FPlatformProcess::SetThreadAffinityMask(GameThreadConfig.Affinity)
20191 Вызывает UE_LOGF(LogConsoleResponse, Display, "GT Affinity %016llX", GameThreadConfig.Affinity)
```

<a id="sym-1359222"></a>

## SetPriorityAndAffinityOnRenderThread

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20194 · function

```
void SetPriorityAndAffinityOnRenderThread()
```

AST · строки 20194–20203

```
20196 Если (RenderThreadConfig.Priority != EThreadPriority::TPri_Num)
20198   Вызывает FPlatformProcess::SetThreadPriority(RenderThreadConfig.Priority)
20199   Вызывает UE_LOGF(LogConsoleResponse, Display, "RT Priority %ls", *ThreadPriorityToString(RenderThreadConfig.Priority))
20201 Вызывает FPlatformProcess::SetThreadAffinityMask(RenderThreadConfig.Affinity)
20202 Вызывает UE_LOGF(LogConsoleResponse, Display, "RT Affinity %016llX", RenderThreadConfig.Affinity)
```

<a id="sym-1359223"></a>

## SetPriorityAndAffinityOnRHIThread

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20205 · function

```
void SetPriorityAndAffinityOnRHIThread()
```

AST · строки 20205–20214

```
20207 Если (RHIThreadConfig.Priority != EThreadPriority::TPri_Num)
20209   Вызывает FPlatformProcess::SetThreadPriority(RHIThreadConfig.Priority)
20210   Вызывает UE_LOGF(LogConsoleResponse, Display, "RHI Priority %ls", *ThreadPriorityToString(RHIThreadConfig.Priority))
20212 Вызывает FPlatformProcess::SetThreadAffinityMask(RHIThreadConfig.Affinity)
20213 Вызывает UE_LOGF(LogConsoleResponse, Display, "RHI Affinity %016llX", RHIThreadConfig.Affinity)
```

<a id="sym-1359224"></a>

## SetupThreadConfig

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20218 · function

```
void SetupThreadConfig(const TArray<FString> & Args)
```

AST · строки 20218–20343

```
20220 Вызывает UE_LOGF(LogConsoleResponse, Display, "Setting thread configurations")
20223 Объявляет — static bool bLoadedDefaults = false;
20224 Объявляет — bool bResetToDefaults = (Args.Num() && Args[0] == TEXT("default"));
20225 Если (!bLoadedDefaults || bResetToDefaults)
20227   Вызывает GetDefaultThreadConfigs()
20228   Записывает в bLoadedDefaults значение true
20231 Если (!bResetToDefaults)
20233   Перебор — for (const FString& ThreadConfigStr : Args)
20235     Объявляет — TArray<FString> ThreadConfigEntries;
20236     Вызывает ThreadConfigStr.ParseIntoArray(ThreadConfigEntries, TEXT(":"), true)
20237     Если (ThreadConfigEntries.Num() >= 2)
20239       Объявляет — FString ThreadName = ThreadConfigEntries[0];
20240       Объявляет — FThreadConfig* ThreadConfigToSet = nullptr;
20241       Если (ThreadName == TEXT("GT"))
20243         Записывает в ThreadConfigToSet значение &GameThreadConfig
20245       Иначе
20245         Если (ThreadName == TEXT("RT"))
20247           Записывает в ThreadConfigToSet значение &RenderThreadConfig
20249         Иначе
20249           Если (ThreadName == TEXT("RHI"))
20251             Записывает в ThreadConfigToSet значение &RHIThreadConfig
20253           Иначе
20253             Если (ThreadName == TEXT("Task"))
20255               Записывает в ThreadConfigToSet значение &TaskThreadConfig
20257             Иначе
20257               Если (ThreadName == TEXT("TaskBP"))
20259                 Записывает в ThreadConfigToSet значение &TaskBPThreadConfig
20261       Если (ThreadConfigToSet == nullptr)
20263         Вызывает UE_LOGF(LogConsoleResponse, Warning, "Thread name not found: %ls", *ThreadName)
20264         Переходит к следующей итерации — continue;
20267       Цикл — for (int i = 1; i < ThreadConfigEntries.Num(); i++)
20270         Объявляет — const FString& Value = ThreadConfigEntries[i];
20271         Если (Value.StartsWith(TEXT("0x")))
20273           Записывает в ThreadConfigToSet->Affinity значение FParse::HexNumber64(*Value)
20276         Если (Value.StartsWith(TEXT("TPri")))
20278           Записывает в ThreadConfigToSet->Priority значение StringToThreadPriority(Value)
20285 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateStatic(&SetPriorityAndAffinityOnRenderThread), TStatId(), NULL, ENamedThreads::GetRenderThread())
20289 Если (IsRHIThreadRunning())
20291   Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateStatic(&SetPriorityAndAffinityOnRHIThread), TStatId(), NULL, ENamedThreads::RHIThread)
20295 Вызывает check(IsInGameThread())
20296 Вызывает SetPriorityAndAffinityOnGameThread()
20297 Вызывает FlushRenderingCommands()
20300 Объявляет — UE::FManualResetEvent ReadyEvent;
20301 Объявляет — UE::FManualResetEvent WaitEvent;
20302 Объявляет — UE::FManualResetEvent ExitEvent;
20303 Вызывает ENQUEUE_RENDER_COMMAND(StallRT)( [&](FRHICommandListImmediate& RHICmdList) { ReadyEvent.Notify(); WaitEvent.Wait(); ExitEvent.Notify(); } )
20313 Вызывает ReadyEvent.Wait()
20316 Объявляет — FTaskGraphInterface& TaskGraph = FTaskGraphInterface::Get();
20317 Объявляет — const int32 NumWorkerThreads = FPlatformMisc::NumberOfWorkerThreadsToSpawn();
20318 Объявляет — const int32 NumBackgroundWorkers = FMath::Max(1, TaskGraph.GetNumBackgroundThreads());
20319 Объявляет — const int32 NumForegroundWorkers = FMath::Max(1, FMath::Max(TaskGraph.GetNumForegroundThreads(), NumWorkerThreads - NumBackgroundWorkers));
20322 Объявляет — int32 TaskGraphStackSize = 0;
20324 Объявляет — const IConsoleVariable* TaskGraphStackSizeCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("TaskGraph.ThreadStackSize"));
20326 Если (TaskGraphStackSizeCVar)
20328   Записывает в TaskGraphStackSize значение TaskGraphStackSizeCVar->GetInt()
20331 Вызывает LowLevelTasks::FScheduler::Get().RestartWorkers(NumForegroundWorkers, NumBackgroundWorkers, FForkProcessHelper::IsForkedMultithreadInstance() ? FThread::Forkable : FThread::NonForkable, TaskThreadConfig.Priority, TaskBPThreadConfig.Priority, TaskThreadConfig.Affinity, TaskBPThreadConfig.Affinity, TaskGraphStackSize)
20333 Вызывает WaitEvent.Notify()
20334 Вызывает ExitEvent.Wait()
20336 Вызывает UE_LOGF(LogConsoleResponse, Display, "Task Priority %ls", *ThreadPriorityToString(TaskThreadConfig.Priority))
20337 Вызывает UE_LOGF(LogConsoleResponse, Display, "Task Affinity %016llX", TaskThreadConfig.Affinity)
20339 Вызывает UE_LOGF(LogConsoleResponse, Display, "TaskBP Priority %ls", *ThreadPriorityToString(TaskBPThreadConfig.Priority))
20340 Вызывает UE_LOGF(LogConsoleResponse, Display, "TaskBP Affinity %016llX", TaskBPThreadConfig.Affinity)
20342 Вызывает GLog->FlushThreadedLogs()
```

<a id="sym-1359225"></a>

## SetupThreadConfig::__anond22f5df54302

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20305 · function

```
SetupThreadConfig::__anond22f5df54302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 20305–20309

```
20304 Захват лямбды — [&]
20306 Вызывает ReadyEvent.Notify()
20307 Вызывает WaitEvent.Wait()
20308 Вызывает ExitEvent.Notify()
```

<a id="sym-1359226"></a>

## InitThreadConfig

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20353 · function

```
void InitThreadConfig()
```

AST · строки 20353–20395

```
20355 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InitThreadConfig)
20356 Вызывает GetDefaultThreadConfigs()
20358 Если (GConfig)
20360   Объявляет — FString PlatformVariant = FPlatformProperties::PlatformVariantName();
20361   Объявляет — TArray<FString> ThreadConfigEntries;
20363   Если (PlatformVariant.IsEmpty())
20365     Вызывает GConfig->GetArray(TEXT("/Script/Engine.Engine"), TEXT("ThreadConfigs"), ThreadConfigEntries, GEngineIni)
20367   Иначе
20369     Вызывает GConfig->GetArray(TEXT("/Script/Engine.Engine"), *FString::Printf(TEXT("ThreadConfigs_%s"), *PlatformVariant), ThreadConfigEntries, GEngineIni)
20372   Объявляет — auto IsCVarModified = [](const TCHAR* CVarName) -> bool { if (IConsoleObject* ConsoleObject = IConsoleManager::Get().FindConsoleObject(CVarName)) { return (ConsoleObject->GetFlags() & EConsoleVariableFlags::ECVF_SetByMask) != 0; } return false; };
20384   Объявляет — bool bRequiresRestart = IsCVarModified(TEXT("TaskGraph.UseDynamicPrioritization")) || IsCVarModified(TEXT("TaskGraph.UseDynamicThreadCreation")) || IsCVarModified(TEXT("TaskGraph.OversubscriptionRatio")) || IsCVarModified(TEXT("TaskGraph.ThreadStackSize"));
20390   Если (bRequiresRestart || !ThreadConfigEntries.IsEmpty())
20392     Вызывает SetupThreadConfig(ThreadConfigEntries)
```

<a id="sym-1359227"></a>

## InitThreadConfig::__anond22f5df54402

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20374 · function

```
bool InitThreadConfig::__anond22f5df54402(const TCHAR* CVarName)
```

Лямбда AST · строки 20374–20381

```
20373 Захват лямбды — []
20375 Если (IConsoleObject* ConsoleObject = IConsoleManager::Get().FindConsoleObject(CVarName))
20377   Возвращает (ConsoleObject->GetFlags() & EConsoleVariableFlags::ECVF_SetByMask) != 0
20380 Возвращает false
```

<a id="sym-1359228"></a>

## UEngine::SetPriorityAndAffinityOnGameThread

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20397 · function

```
void UEngine::SetPriorityAndAffinityOnGameThread()
```

AST · строки 20397–20400

```
20399 Вызывает ::SetPriorityAndAffinityOnGameThread()
```

<a id="sym-1359229"></a>

## PakFileTest

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20404 · function

```
void PakFileTest(const TArray<FString> & Args)
```

AST · строки 20404–20701

```
20406 Объявляет — FString PakFilename = "D:\\work\\Dev-Core\\Samples\\Games\\ShooterGame\\Saved\\StagedBuilds\\Windows\\ShooterGame\\Content\\Paks\\test.pak";
20407 Если (Args.Num() < 1)
20409   Вызывает UE_LOGF(LogConsoleResponse, Error, "Usage: PakFileTest path-to-pak-file")
20411 Иначе
20413   Записывает в PakFilename значение Args[0]
20415 Если (!PakFilename.IsEmpty())
20417   Объявляет — const FString MountPoint = FPaths::ProjectSavedDir() / TEXT("PakFileTest");
20418   Вызывает FFileManagerGeneric::Get().DeleteDirectory(*MountPoint, false, true)
20420   Объявляет — FString MountCmd = FString::Printf(TEXT("mount %s %s"), *PakFilename, *MountPoint);
20421   Вызывает GEngine->Exec(nullptr, *MountCmd)
20423   Объявляет — static TArray<FString> FileNames;
20424   Вызывает check(!FileNames.Num())
20425   Вызывает IFileManager::Get().FindFilesRecursive(FileNames, *MountPoint, TEXT("*.*"), true, false)
20426   Вызывает check(FileNames.Num())
20429   Объявляет — static FString ReloadTestFile;
20430   Объявляет — static int64 ReloadTestSize = -1;
20431   Объявляет — static uint32 ReloadTestCRC = 0;
20432   Объявляет — static FCriticalSection ReloadLock;
20433   Объявляет — static FThreadSafeCounter Processed;
20436   Объявляет — static TFunction<void()> Broadcast = [ ] () { FRandomStream RNG(FPlatformTime::Cycles()); { int32 NumProc = Processed.Increment(); if (NumProc % 1000 == 1 || NumProc == 11 || NumProc == 101 || NumProc == 501) { UE_LOGF(LogTemp, Display, "Processed %d files (Thread  %x)", NumProc - 1, FPlatformTLS::GetCurrentThreadId()); } bool bMyReload = false; FString TestFile; int64 TestSize = 0; uint32 TestCRC = 0; if (RNG.GetFraction() > .75f) { FScopeLock Lock(&ReloadLock); if (ReloadTestSize != -1) { TestSize = ReloadTestSize; TestCRC = ReloadTestCRC; TestFile = ReloadTestFile; ReloadTestFile.Empty(); ReloadTestSize = -1; ReloadTestCRC = 0; bMyReload = true; } } if (TestFile.IsEmpty()) { TestFile = FileNames[RNG.RandRange(0, FileNames.Num() - 1)]; } IAsyncReadFileHandle* IORequestHandle = FPlatformFileManager::Get().GetPlatformFile().OpenAsyncRead(*TestFile); check(IORequestHandle); IAsyncReadRequest* SizeReq = IORequestHandle->SizeRequest(); if (!SizeReq->PollCompletion()) // this should already be done with pak files { //check(0); UE_LOGF(LogTemp, Display, "Had to wait for size!!! =  %ls", *TestFile); SizeReq->WaitCompletion(); } if (bMyReload) { check(TestSize == SizeReq->GetSizeResults()); } TestSize = SizeReq->GetSizeResults(); SizeReq->WaitCompletion(); delete SizeReq; check(TestSize >= 0); uint32 NewCRC = 0; bool bAbortAfterCancel = RNG.GetFraction() > .95f; if (TestSize > 0) { uint8* Memory = (uint8*)FMemory::Malloc(TestSize); TArray<int64> SpanOffsets; TArray<int64> SpanSizes; int64 CurrentOffset = 0; while (CurrentOffset < TestSize) { SpanOffsets.Add(CurrentOffset); int64 Span = int64(RNG.RandRange(int32(FMath::Min<int64>(8192, TestSize - CurrentOffset)), TestSize - CurrentOffset)); SpanSizes.Add(Span); CurrentOffset += Span; check(CurrentOffset <= TestSize); } TArray<IAsyncReadRequest*> PrecacheReqs; if (RNG.GetFraction() > .75f) { for (int32 i = 0; i < SpanOffsets.Num() / 5; i++) { int32 Index = RNG.RandRange(0, SpanOffsets.Num() - 1); CurrentOffset = SpanOffsets[Index]; int64 Span = SpanSizes[Index]; PrecacheReqs.Add(IORequestHandle->ReadRequest(CurrentOffset, Span, AIOP_FLAG_PRECACHE | AIOP_MIN)); } } while (SpanOffsets.Num()) { int32 Index = RNG.RandRange(0, SpanOffsets.Num() - 1); CurrentOffset = SpanOffsets[Index]; int64 Span = SpanSizes[Index]; bool CallbackCalled = false; FAsyncFileCallBack AsyncFileCallBack = [&CallbackCalled](bool bWasCancelled, IAsyncReadRequest* Req) { CallbackCalled = true; }; bool bUserMem = !!RNG.RandRange(0, 1); EAsyncIOPriorityAndFlags Pri = (EAsyncIOPriorityAndFlags)RNG.RandRange((int32)AIOP_Low, (int32)AIOP_CriticalPath); IAsyncReadRequest* ReadReq = IORequestHandle->ReadRequest(CurrentOffset, Span, Pri, &AsyncFileCallBack, bUserMem ? Memory + CurrentOffset : nullptr); bool bCancel = RNG.RandRange(0, 5) == 0; if (bCancel) { float s = float(RNG.RandRange(0, 5)) / 1000.0f; if (s >= .001f) { FPlatformProcess::Sleep(s); } ReadReq->Cancel(); } switch (RNG.RandRange(0, 4)) { default: ReadReq->WaitCompletion(); break; case 1: while (!ReadReq->PollCompletion()) { FPlatformProcess::SleepNoStats(0.016f); } break; case 2: while (!ReadReq->PollCompletion()) { FPlatformProcess::SleepNoStats(0); } break; case 3: while (!ReadReq->WaitCompletion(.016f)) { } break; case 4: // can't wait for the callback after we have canceled if (bCancel) { ReadReq->WaitCompletion(); } else { while (!CallbackCalled) //-V654 { FPlatformProcess::SleepNoStats(0); } } break; } if (!bUserMem) { uint8 *Mem = ReadReq->GetReadResults(); check(Mem || bCancel); if (Mem) { FMemory::Memcpy(Memory + CurrentOffset, Mem, Span); bCancel = false; // we should have the memory anyway FMemory::Free(Mem); } } ReadReq->WaitCompletion(); delete ReadReq; if (!bCancel) { SpanOffsets.RemoveAtSwap(Index); SpanSizes.RemoveAtSwap(Index); } else if (bAbortAfterCancel) { break; } } if (!bAbortAfterCancel) { NewCRC = FCrc::MemCrc32(Memory, TestSize, 0x56); } FMemory::Free(Memory); for (IAsyncReadRequest* Req : PrecacheReqs) { Req->Cancel(); Req->WaitCompletion(); delete Req; } } if (!bAbortAfterCancel) { if (bMyReload) { //UE_LOGF(LogTemp, Display, "Reload pass CRC = %x    %ls", NewCRC, *TestFile); check(NewCRC == TestCRC); } else { //UE_LOGF(LogTemp, Display, "CRC = %x    %ls", NewCRC, *TestFile); } if (RNG.GetFraction() > .75f) { FScopeLock Lock(&ReloadLock); if (ReloadTestSize == -1) { ReloadTestSize = TestSize; ReloadTestCRC = NewCRC; ReloadTestFile = TestFile; } } } delete IORequestHandle; } if (!IsEngineExitRequested()) { switch (RNG.RandRange(0, 2)) { case 1: if (ENamedThreads::bHasBackgroundThreads) { FFunctionGraphTask::CreateAndDispatchWhenReady(Broadcast, TStatId(), NULL, ENamedThreads::AnyBackgroundThreadNormalTask); return; } break; case 2: if (ENamedThreads::bHasHighPriorityThreads) { FFunctionGraphTask::CreateAndDispatchWhenReady(Broadcast, TStatId(), NULL, ENamedThreads::AnyHiPriThreadNormalTask); return; } break; } FFunctionGraphTask::CreateAndDispatchWhenReady(Broadcast, TStatId(), NULL, ENamedThreads::AnyThread); } };
20680   Объявляет — int32 NumThreads = 1;
20681   Вызывает check(NumThreads > 0)
20682   Цикл — for (int32 i = 0; i < NumThreads; i++)
20684     Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady(Broadcast, TStatId(), NULL, ENamedThreads::AnyThread)
20686   Если (ENamedThreads::bHasBackgroundThreads)
20688     Цикл — for (int32 i = 0; i < NumThreads; i++)
20690       Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady(Broadcast, TStatId(), NULL, ENamedThreads::AnyBackgroundThreadNormalTask)
20693   Если (ENamedThreads::bHasHighPriorityThreads)
20695     Цикл — for (int32 i = 0; i < NumThreads; i++)
20697       Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady(Broadcast, TStatId(), NULL, ENamedThreads::AnyHiPriThreadNormalTask)
```

<a id="sym-1359230"></a>

## PakFileTest::__anond22f5df54502

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20440 · function

```
PakFileTest::__anond22f5df54502()
```

Лямбда AST · строки 20440–20678

```
20437 Захват лямбды — [ ]
20441 Объявляет — FRandomStream RNG(FPlatformTime::Cycles());
20443 Объявляет — int32 NumProc = Processed.Increment();
20444 Если (NumProc % 1000 == 1 || NumProc == 11 || NumProc == 101 || NumProc == 501)
20446   Вызывает UE_LOGF(LogTemp, Display, "Processed %d files (Thread  %x)", NumProc - 1, FPlatformTLS::GetCurrentThreadId())
20449 Объявляет — bool bMyReload = false;
20450 Объявляет — FString TestFile;
20451 Объявляет — int64 TestSize = 0;
20452 Объявляет — uint32 TestCRC = 0;
20453 Если (RNG.GetFraction() > .75f)
20455   Объявляет — FScopeLock Lock(&ReloadLock);
20456   Если (ReloadTestSize != -1)
20458     Записывает в TestSize значение ReloadTestSize
20459     Записывает в TestCRC значение ReloadTestCRC
20460     Записывает в TestFile значение ReloadTestFile
20462     Вызывает ReloadTestFile.Empty()
20463     Записывает в ReloadTestSize значение -1
20464     Записывает в ReloadTestCRC значение 0
20466     Записывает в bMyReload значение true
20469 Если (TestFile.IsEmpty())
20471   Записывает в TestFile значение FileNames[RNG.RandRange(0, FileNames.Num() - 1)]
20474 Объявляет — IAsyncReadFileHandle* IORequestHandle = FPlatformFileManager::Get().GetPlatformFile().OpenAsyncRead(*TestFile);
20475 Вызывает check(IORequestHandle)
20476 Объявляет — IAsyncReadRequest* SizeReq = IORequestHandle->SizeRequest();
20477 Если (!SizeReq->PollCompletion())
20480   Вызывает UE_LOGF(LogTemp, Display, "Had to wait for size!!! =  %ls", *TestFile)
20481   Вызывает SizeReq->WaitCompletion()
20483 Если (bMyReload)
20485   Вызывает check(TestSize == SizeReq->GetSizeResults())
20487 Записывает в TestSize значение SizeReq->GetSizeResults()
20488 Вызывает SizeReq->WaitCompletion()
20489 Операция — delete SizeReq
20491 Вызывает check(TestSize >= 0)
20493 Объявляет — uint32 NewCRC = 0;
20494 Объявляет — bool bAbortAfterCancel = RNG.GetFraction() > .95f;
20495 Если (TestSize > 0)
20497   Объявляет — uint8* Memory = (uint8*)FMemory::Malloc(TestSize);
20499   Объявляет — TArray<int64> SpanOffsets;
20500   Объявляет — TArray<int64> SpanSizes;
20502   Объявляет — int64 CurrentOffset = 0;
20503   Цикл с условием — while (CurrentOffset < TestSize)
20505     Вызывает SpanOffsets.Add(CurrentOffset)
20506     Объявляет — int64 Span = int64(RNG.RandRange(int32(FMath::Min<int64>(8192, TestSize - CurrentOffset)), TestSize - CurrentOffset));
20507     Вызывает SpanSizes.Add(Span)
20508     Обновляет CurrentOffset операцией += с Span
20509     Вызывает check(CurrentOffset <= TestSize)
20511   Объявляет — TArray<IAsyncReadRequest*> PrecacheReqs;
20512   Если (RNG.GetFraction() > .75f)
20514     Цикл — for (int32 i = 0; i < SpanOffsets.Num() / 5; i++)
20516       Объявляет — int32 Index = RNG.RandRange(0, SpanOffsets.Num() - 1);
20517       Записывает в CurrentOffset значение SpanOffsets[Index]
20518       Объявляет — int64 Span = SpanSizes[Index];
20520       Вызывает PrecacheReqs.Add(IORequestHandle->ReadRequest(CurrentOffset, Span, AIOP_FLAG_PRECACHE | AIOP_MIN))
20523   Цикл с условием — while (SpanOffsets.Num())
20525     Объявляет — int32 Index = RNG.RandRange(0, SpanOffsets.Num() - 1);
20526     Записывает в CurrentOffset значение SpanOffsets[Index]
20527     Объявляет — int64 Span = SpanSizes[Index];
20529     Объявляет — bool CallbackCalled = false;
20531     Объявляет — FAsyncFileCallBack AsyncFileCallBack = [&CallbackCalled](bool bWasCancelled, IAsyncReadRequest* Req) { CallbackCalled = true; };
20537     Объявляет — bool bUserMem = !!RNG.RandRange(0, 1);
20538     Объявляет — EAsyncIOPriorityAndFlags Pri = (EAsyncIOPriorityAndFlags)RNG.RandRange((int32)AIOP_Low, (int32)AIOP_CriticalPath);
20539     Объявляет — IAsyncReadRequest* ReadReq = IORequestHandle->ReadRequest(CurrentOffset, Span, Pri, &AsyncFileCallBack, bUserMem ? Memory + CurrentOffset : nullptr);
20541     Объявляет — bool bCancel = RNG.RandRange(0, 5) == 0;
20543     Если (bCancel)
20545       Объявляет — float s = float(RNG.RandRange(0, 5)) / 1000.0f;
20546       Если (s >= .001f)
20548         Вызывает FPlatformProcess::Sleep(s)
20550       Вызывает ReadReq->Cancel()
20553     Выбор ветви — switch (RNG.RandRange(0, 4))
20555       Ветка default
20556         Вызывает ReadReq->WaitCompletion()
20557         Выходит из ближайшего цикла или switch — break;
20558       Ветка 1
20559         Цикл с условием — while (!ReadReq->PollCompletion())
20561           Вызывает FPlatformProcess::SleepNoStats(0.016f)
20563         Выходит из ближайшего цикла или switch — break;
20564       Ветка 2
20565         Цикл с условием — while (!ReadReq->PollCompletion())
20567           Вызывает FPlatformProcess::SleepNoStats(0)
20569         Выходит из ближайшего цикла или switch — break;
20570       Ветка 3
20571         Цикл с условием — while (!ReadReq->WaitCompletion(.016f))
20574         Выходит из ближайшего цикла или switch — break;
20575       Ветка 4
20577         Если (bCancel)
20579           Вызывает ReadReq->WaitCompletion()
20581         Иначе
20583           Цикл с условием — while (!CallbackCalled) //-V654
20585             Вызывает FPlatformProcess::SleepNoStats(0)
20588         Выходит из ближайшего цикла или switch — break;
20591     Если (!bUserMem)
20593       Объявляет — uint8 *Mem = ReadReq->GetReadResults();
20594       Вызывает check(Mem || bCancel)
20595       Если (Mem)
20597         Вызывает FMemory::Memcpy(Memory + CurrentOffset, Mem, Span)
20598         Записывает в bCancel значение false
20599         Вызывает FMemory::Free(Mem)
20602     Вызывает ReadReq->WaitCompletion()
20603     Операция — delete ReadReq
20604     Если (!bCancel)
20606       Вызывает SpanOffsets.RemoveAtSwap(Index)
20607       Вызывает SpanSizes.RemoveAtSwap(Index)
20609     Иначе
20609       Если (bAbortAfterCancel)
20611         Выходит из ближайшего цикла или switch — break;
20615   Если (!bAbortAfterCancel)
20617     Записывает в NewCRC значение FCrc::MemCrc32(Memory, TestSize, 0x56)
20620   Вызывает FMemory::Free(Memory)
20622   Перебор — for (IAsyncReadRequest* Req : PrecacheReqs)
20624     Вызывает Req->Cancel()
20625     Вызывает Req->WaitCompletion()
20626     Операция — delete Req
20631 Если (!bAbortAfterCancel)
20633   Если (bMyReload)
20636     Вызывает check(NewCRC == TestCRC)
20638   Иначе
20642   Если (RNG.GetFraction() > .75f)
20644     Объявляет — FScopeLock Lock(&ReloadLock);
20645     Если (ReloadTestSize == -1)
20647       Записывает в ReloadTestSize значение TestSize
20648       Записывает в ReloadTestCRC значение NewCRC
20649       Записывает в ReloadTestFile значение TestFile
20654 Операция — delete IORequestHandle
20656 Если (!IsEngineExitRequested())
20658   Выбор ветви — switch (RNG.RandRange(0, 2))
20660     Ветка 1
20661       Если (ENamedThreads::bHasBackgroundThreads)
20663         Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady(Broadcast, TStatId(), NULL, ENamedThreads::AnyBackgroundThreadNormalTask)
20664         Завершает вызов без значения
20666       Выходит из ближайшего цикла или switch — break;
20667     Ветка 2
20668       Если (ENamedThreads::bHasHighPriorityThreads)
20670         Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady(Broadcast, TStatId(), NULL, ENamedThreads::AnyHiPriThreadNormalTask)
20671         Завершает вызов без значения
20673       Выходит из ближайшего цикла или switch — break;
20676   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady(Broadcast, TStatId(), NULL, ENamedThreads::AnyThread)
```

<a id="sym-1359231"></a>

## PakFileTest::__anond22f5df54502::__anond22f5df54602

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20533 · function

```
PakFileTest::__anond22f5df54502::__anond22f5df54602(bool bWasCancelled, IAsyncReadRequest* Req)
```

Лямбда AST · строки 20533–20535

```
20532 Захват лямбды — [&CallbackCalled]
20534 Записывает в CallbackCalled значение true
```

<a id="sym-1359232"></a>

## UEngine::RenderStatAI

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20712 · function

```
int32 UEngine::RenderStatAI(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 20712–20772

```
20715 Объявляет — UFont* Font = FPlatformProperties::SupportsWindowedMode() ? GetSmallFont() : GetMediumFont();
20718 Объявляет — int32 NumAI = 0;
20719 Объявляет — int32 NumAIRendered = 0;
20720 Цикл — for (FConstControllerIterator Iterator = World->GetControllerIterator(); Iterator; ++Iterator)
20722   Объявляет — AController* Controller = Iterator->Get();
20723   Если (Controller && !Cast<APlayerController>(Controller))
20725     Операция — ++NumAI
20726     Если (Controller->GetPawn() && Controller->GetPawn()->WasRecentlyRendered(0.08f))
20728       Операция — ++NumAIRendered
20734 Операция — #define MAXDUDES 20
20735 Операция — #define BADAMTOFDUDES 12
20736 Объявляет — FColor TotalColor = FColor::Green;
20737 Если (NumAI > BADAMTOFDUDES)
20739   Объявляет — float Scalar = 1.0f - FMath::Clamp<float>((float)NumAI / (float)MAXDUDES, 0.f, 1.f);
20741   Записывает в TotalColor значение FColor::MakeRedToGreenColorFromScalar(Scalar)
20744 Объявляет — FColor RenderedColor = FColor::Green;
20745 Если (NumAIRendered > BADAMTOFDUDES)
20747   Объявляет — float Scalar = 1.0f - FMath::Clamp<float>((float)NumAIRendered / (float)MAXDUDES, 0.f, 1.f);
20749   Записывает в RenderedColor значение FColor::MakeRedToGreenColorFromScalar(Scalar)
20753 Объявляет — const int32 RowHeight = FMath::TruncToInt(Font->GetMaxCharHeight() * 1.1f);
20754 Вызывает Canvas->DrawShadowedString( X, Y, *FString::Printf(TEXT("%i AI"), NumAI), Font, TotalColor )
20761 Обновляет Y операцией += с RowHeight
20763 Вызывает Canvas->DrawShadowedString( X, Y, *FString::Printf(TEXT("%i AI Rendered"), NumAIRendered), Font, RenderedColor )
20770 Обновляет Y операцией += с RowHeight
20771 Возвращает Y
```

<a id="sym-1359233"></a>

## UEngine::RenderStatTimecode

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20775 · function

```
int32 UEngine::RenderStatTimecode(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 20775–20812

```
20777 Объявляет — UFont* Font = FPlatformProperties::SupportsWindowedMode() ? GetSmallFont() : GetMediumFont();
20778 Объявляет — const int32 RowHeight = FMath::TruncToInt(Font->GetMaxCharHeight() * 1.1f);
20780 Объявляет — const UTimecodeProvider* Provider = GetTimecodeProvider();
20781 Если (Provider)
20783   Объявляет — ETimecodeProviderSynchronizationState State = Provider->GetSynchronizationState();
20784   Объявляет — FString ProviderName = Provider->GetName();
20785   Объявляет — float CharWidth, CharHeight;
20786   Вызывает Font->GetCharSize(TEXT(' '), CharWidth, CharHeight)
20787   Объявляет — int32 NewX = X - Font->GetStringSize(*ProviderName) - (int32)CharWidth;
20788   Выбор ветви — switch (State)
20790     Ветка ETimecodeProviderSynchronizationState::Closed
20791       Вызывает Canvas->DrawShadowedString(NewX, Y, *FString::Printf(TEXT("%s TC: Closed"), *ProviderName), Font, FColor::Red)
20792       Выходит из ближайшего цикла или switch — break;
20793     Ветка ETimecodeProviderSynchronizationState::Error
20794       Вызывает Canvas->DrawShadowedString(NewX, Y, *FString::Printf(TEXT("%s TC: Error"), *ProviderName), Font, FColor::Red)
20795       Выходит из ближайшего цикла или switch — break;
20796     Ветка ETimecodeProviderSynchronizationState::Synchronized
20797       Вызывает Canvas->DrawShadowedString(NewX, Y, *FString::Printf(TEXT("%s TC: Synchronized"), *ProviderName), Font, FColor::Green)
20798       Выходит из ближайшего цикла или switch — break;
20799     Ветка ETimecodeProviderSynchronizationState::Synchronizing
20800       Вызывает Canvas->DrawShadowedString(NewX, Y, *FString::Printf(TEXT("%s TC: Synchronizing"), *ProviderName), Font, FColor::Yellow)
20801       Выходит из ближайшего цикла или switch — break;
20802     Ветка default
20803       Вызывает check(false)
20804       Выходит из ближайшего цикла или switch — break;
20807 Обновляет Y операцией += с RowHeight
20808 Вызывает Canvas->DrawShadowedString(X, Y, *FString::Printf(TEXT("TC: %s"), *FApp::GetTimecode().ToString()), Font, FColor::Green)
20809 Обновляет Y операцией += с RowHeight
20811 Возвращает Y
```

<a id="sym-1359234"></a>

## UEngine::RenderStatFrameCounter

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20815 · function

```
int32 UEngine::RenderStatFrameCounter(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST с фрагментами · строки 20815–20824

```
20817 Объявляет — UFont* Font = FPlatformProperties::SupportsWindowedMode() ? GetSmallFont() : GetMediumFont();
20818 Объявляет — const int32 RowHeight = FMath::TruncToInt(Font->GetMaxCharHeight() * 1.1f);
20820 Вызывает Canvas->DrawShadowedString(X, Y, *FString::Printf(TEXT("FC: %" UINT64_FMT), GFrameCounter), Font, FColor::Green)
20821 Обновляет Y операцией += с RowHeight
20823 Возвращает Y
```

<a id="sym-1359235"></a>

## UEngine::RenderStatSlateBatches

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20828 · function

```
int32 UEngine::RenderStatSlateBatches(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 20828–20867

```
20866 Возвращает Y
```

<a id="sym-1359236"></a>

## UEngine::ToggleStatParticlePerf

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20871 · function

```
bool UEngine::ToggleStatParticlePerf(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

AST · строки 20871–20877

```
20873 Ветка препроцессора — #if WITH_PARTICLE_PERF_STATS
20874   Вызывает FParticlePerfStatsManager::TogglePerfStatsRender(World)
20876 Возвращает false
```

<a id="sym-1359237"></a>

## UEngine::RenderStatParticlePerf

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20879 · function

```
int32 UEngine::RenderStatParticlePerf(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 20879–20885

```
20881 Ветка препроцессора — #if WITH_PARTICLE_PERF_STATS
20882   Записывает в Y значение FParticlePerfStatsManager::RenderStats(World, Viewport, Canvas, X, Y, ViewLocation, ViewRotation)
20884 Возвращает Y
```

<a id="sym-1359238"></a>

## UEngine::GetDefaultWorldFeatureLevel

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20888 · function

```
ERHIFeatureLevel::Type UEngine::GetDefaultWorldFeatureLevel() const
```

AST · строки 20888–20891

```
20890 Возвращает GMaxRHIFeatureLevel
```

<a id="sym-1359239"></a>

## UEngine::PostEditChangeProperty

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20894 · function

```
void UEngine::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 20894–20924

```
20896 Если (!HasAnyFlags(RF_ArchetypeObject|RF_ClassDefaultObject))
20898   Объявляет — FName PropertyName = PropertyChangedEvent.GetPropertyName();
20899   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UEngine, TimecodeProviderClassName) || PropertyName == GET_MEMBER_NAME_CHECKED(UEngine, bGenerateDefaultTimecode) || PropertyName == GET_MEMBER_NAME_CHECKED(UEngine, GenerateDefaultTimecodeFrameRate) || PropertyName == GET_MEMBER_NAME_CHECKED(UEngine, GenerateDefaultTimecodeFrameDelay))
20905     Объявляет — UTimecodeProvider* CurrentTimecodeProvider = GetTimecodeProvider();
20906     Если (CurrentTimecodeProvider == nullptr || CurrentTimecodeProvider->GetOuter() == this)
20908       Вызывает LoadTimecodeProvider(this)
20912   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UEngine, CustomTimeStepClassName))
20915     Объявляет — UEngineCustomTimeStep* CurrentCustomTimeStep = GetCustomTimeStep();
20916     Если (CurrentCustomTimeStep == nullptr || CurrentCustomTimeStep->GetOuter() == this)
20918       Вызывает LoadCustomTimeStep(this)
20923 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1359240"></a>

## UEngine::GetPreviewPlatformName

Source/Runtime/Engine/Private/UnrealEngine.cpp, строка 20926 · function

```
bool UEngine::GetPreviewPlatformName(FName & PlatformName) const
```

AST · строки 20926–20951

```
20930 Объявляет — static bool bHasCachedResult = false;
20931 Объявляет — static bool bCachedMobile = false;
20933 Если (!bHasCachedResult)
20935   Записывает в bHasCachedResult значение true
20936   Объявляет — ERHIFeatureLevel::Type FeatureLevel;
20938   Записывает в bCachedMobile значение (RHIGetPreviewFeatureLevel(FeatureLevel) && FeatureLevel <= ERHIFeatureLevel::ES3_1)
20941 Если (bCachedMobile)
20944   Записывает в PlatformName значение NAME_Mobile
20945   Возвращает true
20947 Иначе
20949   Возвращает false
```

<a id="sym-1359241"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogExporter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1359242"></a>

## UnrealExporterPrivate::GetOverriddenProperties

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 38 · function

```
FOverriddenPropertySet * UnrealExporterPrivate::GetOverriddenProperties(TNotNull<UObject * > Object)
```

AST · строки 38–45

```
40 Если (FOverridableSerializationLogic::HasCapabilities(FOverridableSerializationLogic::ECapabilities::T3DSerialization))
42   Возвращает FOverridableManager::Get().GetOverriddenProperties(Object)
44 Возвращает nullptr
```

<a id="sym-1359243"></a>

## UExporter::UExporter

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 52 · function

```
UExporter::UExporter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 52–72

```
53 Инициализирует — : Super(ObjectInitializer)
55 Если ( HasAnyFlags(RF_ClassDefaultObject) )
57   Объявляет — TWeakObjectPtr<UExporter> DefaultExporterObj(this);
58   Объявляет — TWeakObjectPtr<UExporter>* PreviousObj = RegisteredExporters.Find(DefaultExporterObj);
59   Если (!PreviousObj)
61     Вызывает RegisteredExporters.Add(DefaultExporterObj)
63   Иначе
63     Если (!PreviousObj->IsValid())
65       Вызывает RegisteredExporters.Remove(*PreviousObj)
66       Вызывает RegisteredExporters.Add(DefaultExporterObj)
69 Записывает в BatchExportMode значение false
70 Записывает в CancelBatch значение false
71 Записывает в ShowExportOption значение true
```

<a id="sym-1359244"></a>

## UExporter::Serialize

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 74 · function

```
void UExporter::Serialize(FArchive & Ar)
```

AST · строки 74–79

```
76 Вызывает Super::Serialize( Ar )
77 Операция — Ar << SupportedClass << FormatExtension << FormatDescription
78 Операция — Ar << PreferredFormatIndex
```

<a id="sym-1359245"></a>

## UExporter::SupportsObject

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 82 · function

```
bool UExporter::SupportsObject(UObject * Object) const
```

AST · строки 82–85

```
84 Возвращает (SupportedClass && Object->IsA(SupportedClass))
```

<a id="sym-1359246"></a>

## UExporter::GetBatchMode

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 87 · function

```
bool UExporter::GetBatchMode() const
```

AST · строки 87–90

```
89 Возвращает BatchExportMode
```

<a id="sym-1359247"></a>

## UExporter::SetBatchMode

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 92 · function

```
void UExporter::SetBatchMode(bool InBatchExportMode)
```

Выполняет присваивание BatchExportMode из InBatchExportMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в BatchExportMode значение InBatchExportMode
```

<a id="sym-1359248"></a>

## UExporter::GetCancelBatch

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 97 · function

```
bool UExporter::GetCancelBatch() const
```

AST · строки 97–100

```
99 Возвращает CancelBatch
```

<a id="sym-1359249"></a>

## UExporter::SetCancelBatch

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 102 · function

```
void UExporter::SetCancelBatch(bool InCancelBatch)
```

Выполняет присваивание CancelBatch из InCancelBatch. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в CancelBatch значение InCancelBatch
```

<a id="sym-1359250"></a>

## UExporter::GetShowExportOption

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 107 · function

```
bool UExporter::GetShowExportOption() const
```

AST · строки 107–110

```
109 Возвращает ShowExportOption
```

<a id="sym-1359251"></a>

## UExporter::SetShowExportOption

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 112 · function

```
void UExporter::SetShowExportOption(bool InShowExportOption)
```

Выполняет присваивание ShowExportOption из InShowExportOption. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–115

```
114 Записывает в ShowExportOption значение InShowExportOption
```

<a id="sym-1359252"></a>

## UExporter::FindExporter

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 117 · function

```
UExporter * UExporter::FindExporter(UObject * Object,const TCHAR * FileType)
```

AST · строки 117–163

```
119 Вызывает check(Object)
121 Если (Object->GetOutermost()->HasAnyPackageFlags(PKG_DisallowExport))
123   Возвращает NULL
126 Объявляет — TMap<UClass*,UClass*> Exporters;
128 Цикл — for (TSet< TWeakObjectPtr<UExporter> >::TIterator It(RegisteredExporters); It; ++It)
130   Объявляет — UExporter* Default = It->Get();
131   Если (Default && !Default->GetClass()->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
133     Вызывает check( Default->FormatExtension.Num() == Default->FormatDescription.Num() )
134     Если (Default->SupportsObject(Object))
136       Цикл — for( int32 i=0; i<Default->FormatExtension.Num(); i++ )
138         Объявляет — const bool bIsFileType = (FCString::Stricmp( *Default->FormatExtension[i], FileType ) == 0);
139         Объявляет — const bool bIsWildCardType = ( FCString::Stricmp( *Default->FormatExtension[i], TEXT("*") )== 0 );
140         Если ( bIsFileType==true || bIsWildCardType==true )
142           Вызывает Exporters.Add( Default->SupportedClass, Default->GetClass() )
150 Объявляет — UClass** E;
151 Объявляет — auto TransientPackage = GetTransientPackage();
152 Цикл — for (UClass* TempClass = Object->GetClass(); TempClass != NULL; TempClass = TempClass->GetSuperClass())
154   Объявляет — const bool bFoundExporter = ((E = Exporters.Find( TempClass )) != NULL);
156   Если ( bFoundExporter )
158     Возвращает NewObject<UExporter>(TransientPackage, *E)
162 Возвращает NULL
```

<a id="sym-1359253"></a>

## UExporter::ExportToArchive

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 166 · function

```
bool UExporter::ExportToArchive(UObject * Object,UExporter * InExporter,FArchive & Ar,const TCHAR * FileType,int32 FileIndex)
```

AST · строки 166–181

```
168 Вызывает check(Object)
169 Объявляет — UExporter* Exporter = InExporter;
170 Если ( !Exporter )
172   Записывает в Exporter значение FindExporter( Object, FileType )
174 Если ( !Exporter )
176   Вызывает UE_LOGF(LogExporter, Warning, "No %ls exporter found for %ls", FileType, *Object->GetFullName() )
177   Возвращает ( false )
179 Вызывает check( Object->IsA( Exporter->SupportedClass ) )
180 Возвращает ( Exporter->ExportBinary( Object, FileType, Ar, GWarn, FileIndex ) )
```

<a id="sym-1359254"></a>

## UExporter::ExportToOutputDevice

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 184 · function

```
bool UExporter::ExportToOutputDevice(const FExportObjectInnerContext * Context,UObject * Object,UExporter * InExporter,FOutputDevice & Out,const TCHAR * FileType,int32 Indent,uint32 PortFlags,bool bInSelectedOnly,UObject * ExportRootScope)
```

AST · строки 184–230

```
186 Вызывает check(Object)
187 Объявляет — UExporter* Exporter = InExporter;
188 Если ( !Exporter )
190   Записывает в Exporter значение FindExporter( Object, FileType )
192 Если ( !Exporter )
194   Вызывает UE_LOGF(LogExporter, Warning, "No %ls exporter found for %ls", FileType, *Object->GetFullName() )
195   Возвращает false
197 Вызывает check(Object->IsA(Exporter->SupportedClass))
198 Объявляет — int32 SavedIndent = Exporter->TextIndent;
199 Записывает в Exporter->TextIndent значение Indent
200 Записывает в Exporter->bSelectedOnly значение bInSelectedOnly
201 Записывает в Exporter->ExportRootScope значение ExportRootScope
205 Если ( (PortFlags&PPF_SubobjectsOnly) == 0 )
207   Обновляет PortFlags операцией |= с PPF_DeepComparison
216   Обновляет PortFlags операцией |= с PPF_DeepCompareDSOsOnly
219 Если ( FCString::Stricmp(FileType, TEXT("COPY")) == 0 )
223   Обновляет PortFlags операцией |= с PPF_Copy
226 Объявляет — const bool bSuccess = Exporter->ExportText( Context, Object, FileType, Out, GWarn, PortFlags );
227 Записывает в Exporter->TextIndent значение SavedIndent
229 Возвращает bSuccess
```

<a id="sym-1359255"></a>

## UExporter::ExportToFile

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 233 · function

```
int32 UExporter::ExportToFile(UObject * Object,UExporter * InExporter,const TCHAR * Filename,bool InSelectedOnly,bool NoReplaceIdentical,bool Prompt)
```

AST · строки 233–247

```
235 Объявляет — UAssetExportTask* ExportTask = NewObject<UAssetExportTask>();
236 Объявляет — FGCObjectScopeGuard ExportTaskGuard(ExportTask);
237 Записывает в ExportTask->Object значение Object
238 Записывает в ExportTask->Exporter значение InExporter
239 Записывает в ExportTask->Filename значение Filename
240 Записывает в ExportTask->bSelected значение InSelectedOnly
241 Записывает в ExportTask->bReplaceIdentical значение !NoReplaceIdentical
242 Записывает в ExportTask->bPrompt значение Prompt
243 Записывает в ExportTask->bUseFileArchive значение false
244 Записывает в ExportTask->bWriteEmptyFiles значение false
245 Записывает в ExportTask->bAutomated значение false
246 Возвращает RunAssetExportTask(ExportTask) ? 1 : 0
```

<a id="sym-1359256"></a>

## UExporter::RunAssetExportTask

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 250 · function

```
bool UExporter::RunAssetExportTask(class UAssetExportTask * Task)
```

AST · строки 250–436

```
252 Вызывает check(Task)
254 Записывает в CurrentFilename значение Task->Filename
255 Операция — struct FScopedCleanup { ~FScopedCleanup() { UExporter::CurrentFilename = TEXT(""); } }
259 Объявляет — FScopedCleanup ScopedCleanup;
261 Объявляет — UExporter* Exporter = Task->Exporter;
262 Объявляет — FString Extension = FPaths::GetExtension(Task->Filename);
265 Если (Exporter)
267   Если (UObject* Object = Task->Object.Get())
269     Если (!Object->IsA(Exporter->SupportedClass))
271       Вызывает Task->Errors.Add(FString::Printf(TEXT("Chosen exporter '%s' does not support the exported object's class '%s'!"), *Exporter->GetName(), *Object->GetClass()->GetName()))
272       Вызывает UE_LOGF(LogExporter, Warning, "%ls", *Task->Errors.Last())
273       Возвращает false
277 Иначе
280   Объявляет — int32 SearchStart = 0;
281   Объявляет — int32 DotLocation;
282   Цикл с условием — while (!Exporter && (DotLocation = CurrentFilename.Find(TEXT("."), ESearchCase::CaseSensitive, ESearchDir::FromStart, SearchStart)) != INDEX_NONE)
285     Записывает в Extension значение CurrentFilename.Mid(DotLocation + 1)
288     Записывает в Exporter значение FindExporter(Task->Object, *Extension )
291     Записывает в SearchStart значение DotLocation + 1
295 Если ( !Exporter )
297   Вызывает Task->Errors.Add(FString::Printf(TEXT("No %s exporter found for %s"), *Extension, *(Task->Object->GetFullName())))
298   Вызывает UE_LOGF(LogExporter, Warning, "%ls", *Task->Errors.Last())
299   Возвращает false
302 Записывает в Exporter->ExportTask значение Task
303 Записывает в Exporter->bSelectedOnly значение Task->bSelected
305 Если (Exporter->ScriptRunAssetExportTask(Task))
307   Возвращает true
309 Иначе
309   Если ( Exporter->bText )
311     Объявляет — TSharedPtr<FOutputDevice> TextBuffer;
312     Объявляет — bool bIsFileDevice = false;
313     Объявляет — FString TempFile = FPaths::GetPath(Task->Filename);
314     Если (Exporter->bForceFileOperations || Task->bUseFileArchive)
316       Вызывает IFileManager::Get().MakeDirectory(*TempFile)
318       Обновляет TempFile операцией += с TEXT("/UnrealExportFile.tmp")
319       Записывает в TextBuffer значение MakeShareable(new FOutputDeviceFile(*TempFile))
320       Если (TextBuffer.IsValid())
322         Вызывает TextBuffer->SetSuppressEventTag(true)
323         Вызывает TextBuffer->SetAutoEmitLineTerminator(false)
324         Записывает в bIsFileDevice значение true
328     Если (!TextBuffer.IsValid())
330       Если (Task->bUseFileArchive)
332         Вызывает UE_LOGF(LogExporter, Warning, "Failed to create file output device... defaulting to string buffer")
334       Записывает в TextBuffer значение MakeShareable(new FStringOutputDevice())
336     Объявляет — const FExportObjectInnerContext Context(Task->IgnoreObjectList);
337     Вызывает ExportToOutputDevice(&Context, Task->Object, Exporter, *TextBuffer, *Extension, 0, PPF_ExportsNotFullyQualified, Task->bSelected)
338     Если (bIsFileDevice)
340       Вызывает TextBuffer->TearDown()
341       Вызывает IFileManager::Get().Move(*Task->Filename, *TempFile, 1, 1)
343     Иначе
345       Объявляет — FStringOutputDevice& StringBuffer = *((FStringOutputDevice*)TextBuffer.Get());
346       Если ( StringBuffer.Len() == 0 )
349         Возвращает true
351       Иначе
353         Если ( !Task->bReplaceIdentical )
355           Объявляет — FString FileBytes;
356           Если ( FFileHelper::LoadFileToString(FileBytes, *Task->Filename) && FCString::Strcmp(*StringBuffer,*FileBytes)==0 )
360             Вызывает UE_LOGF(LogExporter, Log, "Not replacing %ls because identical", *Task->Filename)
361             Возвращает true
363           Если ( Task->bPrompt )
365             Если ( !GWarn->YesNof(FText::Format(NSLOCTEXT("Core", "Overwrite", "The file '{0}' needs to be updated.  Do you want to overwrite the existing version?"), FText::FromString( Task->Filename ) ) ) )
367               Возвращает true
371         Если (!FFileHelper::SaveStringToFile( StringBuffer, *Task->Filename ) )
373           Ветка препроцессора — #if 0
374             Если (GWarn->YesNof(FText::Format(NSLOCTEXT("Core", "OverwriteReadOnly", "'{0}' is marked read-only.  Would you like to try to force overwriting it?"), FText::FromString(Task->Filename))))
376               Вызывает IFileManager::Get().Delete( Task->Filename, 0, 1 )
377               Если (FFileHelper::SaveStringToFile( StringBuffer, *Task->Filename ) )
379                 Возвращает true
383           Вызывает UE_LOGF(LogExporter, Error, "%ls", *FString::Printf(TEXT("Error exporting %s: couldn't open file '%s'"), *(Task->Object->GetFullName()), *Task->Filename))
384           Возвращает false
386         Возвращает true
390   Иначе
392     Объявляет — const int32 FileCount = Exporter->GetFileCount(Task->Object);
393     Цикл — for( int32 i = 0; i < FileCount; i++ )
395       Объявляет — FBufferArchive64 Buffer;
396       Если (ExportToArchive(Task->Object, Exporter, Buffer, *Extension, i))
398         Объявляет — FString UniqueFilename = Exporter->GetUniqueFilename(Task->Object, *Task->Filename, i, FileCount);
400         Если (!Task->bReplaceIdentical)
402           Объявляет — TArray<uint8> FileBytes;
404           Если ( FFileHelper::LoadFileToArray( FileBytes, *UniqueFilename ) && FileBytes.Num() == Buffer.Num() && FMemory::Memcmp( &FileBytes[ 0 ], &Buffer[ 0 ], Buffer.Num() ) == 0 )
408             Вызывает UE_LOGF(LogExporter, Log, "Not replacing %ls because identical", *UniqueFilename )
409             Возвращает true
411           Если (Task->bPrompt)
413             Если ( !GWarn->YesNof( FText::Format( NSLOCTEXT("Core", "Overwrite", "The file '{0}' needs to be updated.  Do you want to overwrite the existing version?"), FText::FromString( UniqueFilename ) ) ) )
415               Возвращает true
420         Если (!Task->bWriteEmptyFiles && !Buffer.Num())
422           Возвращает true
425         Если ( !FFileHelper::SaveArrayToFile( Buffer, *UniqueFilename ) )
427           Вызывает Task->Errors.Add(FString::Printf(TEXT("Error exporting %s: couldn't open file '%s'"), *(Task->Object->GetFullName()), *UniqueFilename))
428           Вызывает UE_LOGF(LogExporter, Error, "%ls", *Task->Errors.Last())
429           Возвращает false
433     Возвращает true
435 Возвращает false
```

<a id="sym-1359257"></a>

## UExporter::RunAssetExportTask::FScopedCleanup::~FScopedCleanup

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 257 · function

```
UExporter::RunAssetExportTask::FScopedCleanup::~FScopedCleanup()
```

AST · строки 257–257

```
257 Записывает в UExporter::CurrentFilename значение TEXT("")
```

<a id="sym-1359258"></a>

## UExporter::RunAssetExportTasks

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 438 · function

```
bool UExporter::RunAssetExportTasks(const TArray<UAssetExportTask * > & ExportTasks)
```

AST · строки 438–449

```
440 Объявляет — bool bSuccess = true;
441 Перебор — for (UAssetExportTask* Task : ExportTasks)
443   Если (!RunAssetExportTask(Task))
445     Записывает в bSuccess значение false
448 Возвращает bSuccess
```

<a id="sym-1359259"></a>

## UExporter::EmitBeginObject

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 453 · function

```
void UExporter::EmitBeginObject(FOutputDevice & Ar,UObject * Obj,uint32 PortFlags)
```

AST · строки 453–503

```
455 Вызывает check(Obj)
458 Объявляет — bool bIsExportingDefaultObject = Obj->HasAnyFlags(RF_ClassDefaultObject) || Obj->GetArchetype()->HasAnyFlags(RF_ClassDefaultObject);
461 Вызывает Ar.Logf(TEXT("%sBegin Object"), FCString::Spc(TextIndent))
463 Если (!(PortFlags & PPF_SeparateDefine))
465   Вызывает Ar.Logf(TEXT(" Class=%s"), *Obj->GetClass()->GetPathName())
469 Вызывает Ar.Logf(TEXT(" Name=\"%s\""), *Obj->GetName())
471 Если (!(PortFlags & PPF_SeparateDefine))
474   Если (!bIsExportingDefaultObject)
476     Объявляет — UObject* Archetype = Obj->GetArchetype();
479     Вызывает Ar.Logf(TEXT(" Archetype=%s"), *FObjectPropertyBase::GetExportPath(Archetype, nullptr, /*ExportRootScope =*/nullptr, (PortFlags | PPF_Delimited) & ~PPF_ExportsNotFullyQualified))
482   Если (FOverriddenPropertySet* ObjectOverriddenProperties = UnrealExporterPrivate::GetOverriddenProperties(Obj))
484     Объявляет — const EOverriddenPropertyOperation Operation = ObjectOverriddenProperties->GetOverriddenPropertyOperation((FArchiveSerializedPropertyChain*)nullptr, (FProperty*)nullptr);
485     Вызывает Ar.Logf(TEXT(" OverriddenOperation=%s"), *GetOverriddenOperationString(Operation))
491 Если (!(PortFlags & PPF_ForDiff))
494   Вызывает Ar.Logf(TEXT(" ExportPath=%s"), *FObjectPropertyBase::GetExportPath(Obj, nullptr, nullptr, (PortFlags | PPF_Delimited) & ~PPF_ExportsNotFullyQualified))
497 Вызывает Ar.Logf(LINE_TERMINATOR)
499 Если ( bEnableDebugBrackets )
501   Вызывает Ar.Logf(TEXT("%s{%s"), FCString::Spc(TextIndent), LINE_TERMINATOR)
```

<a id="sym-1359260"></a>

## UExporter::EmitEndObject

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 506 · function

```
void UExporter::EmitEndObject(FOutputDevice & Ar)
```

AST · строки 506–513

```
508 Если ( bEnableDebugBrackets )
510   Вызывает Ar.Logf(TEXT("%s}%s"), FCString::Spc(TextIndent), LINE_TERMINATOR)
512 Вызывает Ar.Logf( TEXT("%sEnd Object\r\n"), FCString::Spc(TextIndent) )
```

<a id="sym-1359261"></a>

## FExportObjectInnerContext::FExportObjectInnerContext

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 515 · function

```
FExportObjectInnerContext::FExportObjectInnerContext()
```

AST · строки 515–522

```
518 Перебор — for (UObject* InnerObj : TObjectRange<UObject>(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage))
520   Вызывает AddObjectToInnerMap(InnerObj)
```

<a id="sym-1359262"></a>

## FExportObjectInnerContext::FExportObjectInnerContext

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 525 · function

```
FExportObjectInnerContext::FExportObjectInnerContext(const TArray<UObject * > & ObjsToIgnore)
```

AST · строки 525–535

```
528 Перебор — for (UObject* InnerObj : TObjectRange<UObject>(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage))
530   Если (!ObjsToIgnore.Contains(InnerObj))
532     Вызывает AddObjectToInnerMap(InnerObj)
```

<a id="sym-1359263"></a>

## FExportObjectInnerContext::AddObjectToInnerMap

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 537 · function

```
void FExportObjectInnerContext::AddObjectToInnerMap(UObject * InObject)
```

AST · строки 537–555

```
539 Объявляет — UObject* OuterObj = InObject->GetOuter();
540 Если (IsValid(OuterObj))
542   Объявляет — InnerList* Inners = ObjectToInnerMap.Find(OuterObj);
543   Если (Inners)
546     Вызывает Inners->Add(InObject)
548   Иначе
551     Объявляет — InnerList& InnersForOuterObject = ObjectToInnerMap.Add(OuterObj, InnerList());
552     Вызывает InnersForOuterObject.Add(InObject)
```

<a id="sym-1359264"></a>

## FExportObjectInnerContext::IsObjectSelected

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 557 · function

```
bool FExportObjectInnerContext::IsObjectSelected(const UObject * InObj) const
```

Возвращает результат InObj->IsSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–560

```
559 Возвращает InObj->IsSelected()
```

<a id="sym-1359265"></a>

## UExporter::IsObjectSelectedForExport

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 563 · function

```
bool UExporter::IsObjectSelectedForExport(const FExportObjectInnerContext * Context,const UObject * Object)
```

AST · строки 563–568

```
565 Возвращает Context ? Context->IsObjectSelected(Object) : Object->IsSelected()
```

<a id="sym-1359266"></a>

## UExporter::ExportObjectInner

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 571 · function

```
void UExporter::ExportObjectInner(const FExportObjectInnerContext * Context,UObject * Object,FOutputDevice & Ar,uint32 PortFlags)
```

AST · строки 571–655

```
574 Обновляет TextIndent операцией += с 3
576 Объявляет — FExportObjectInnerContext::InnerList TempInners;
577 Объявляет — const FExportObjectInnerContext::InnerList* ContextInners = NULL;
578 Если (Context)
580   Записывает в ContextInners значение Context->ObjectToInnerMap.Find(Object)
582 Иначе
585   Вызывает GetObjectsWithOuter(Object, TempInners, EGetObjectsFlags::None, RF_NoFlags, EInternalObjectFlags::Garbage)
587 Объявляет — FExportObjectInnerContext::InnerList const& UnsortedObjectInners = ContextInners ? *ContextInners : TempInners;
589 Объявляет — FExportObjectInnerContext::InnerList SortedObjectInners;
590 Если (PortFlags & PPF_DebugDump)
592   Записывает в SortedObjectInners значение UnsortedObjectInners
594   Вызывает SortedObjectInners.Sort([](const UObject& A, const UObject& B) -> bool { return A.GetName() < B.GetName(); })
600 Объявляет — FExportObjectInnerContext::InnerList const& ObjectInners = (PortFlags & PPF_DebugDump) ? SortedObjectInners : UnsortedObjectInners;
602 Если (!(PortFlags & PPF_SeparateDefine))
604   Перебор — for (UObject* Obj : ObjectInners)
606     Если (!Obj->HasAnyFlags(RF_TextExportTransient))
609       Вызывает UExporter::ExportToOutputDevice( Context, Obj, NULL, Ar, (PortFlags & PPF_Copy) ? TEXT("Copy") : TEXT("T3D"), TextIndent, PortFlags | PPF_SeparateDeclare, false, ExportRootScope )
614 Если (!(PortFlags & PPF_SeparateDeclare))
616   Перебор — for (UObject* Obj : ObjectInners)
618     Если (!Obj->HasAnyFlags(RF_TextExportTransient) && Obj->GetClass() != UModel::StaticClass())
621       Вызывает UExporter::ExportToOutputDevice( Context, Obj, NULL, Ar, (PortFlags & PPF_Copy) ? TEXT("Copy") : TEXT("T3D"), TextIndent, PortFlags | PPF_SeparateDefine, false, ExportRootScope )
624       Вызывает Obj->Mark(OBJECTMARK_TagImp)
631   Объявляет — uint8 *CompareObject;
632   Если (Object->HasAnyFlags(RF_ClassDefaultObject))
634     Записывает в CompareObject значение (uint8*)Object
636   Иначе
638     Записывает в CompareObject значение (uint8*)Object->GetArchetype()
640   Вызывает ExportProperties( Context, Ar, Object->GetClass(), (uint8*)Object, TextIndent, Object->GetClass(), CompareObject, Object, PortFlags, ExportRootScope )
642   Если (AActor* Actor = Cast<AActor>(Object))
647     Объявляет — TArray<UActorComponent*> Components;
648     Вызывает Actor->GetComponents(Components)
649     Вызывает ExportComponentExtra(Context, Components, Ar, PortFlags)
654 Обновляет TextIndent операцией -= с 3
```

<a id="sym-1359267"></a>

## UExporter::ExportObjectInner::__anone54f37780102

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 595 · function

```
bool UExporter::ExportObjectInner::__anone54f37780102(const UObject& A, const UObject& B)
```

Лямбда AST · строки 595–597

```
594 Захват лямбды — []
596 Возвращает A.GetName() < B.GetName()
```

<a id="sym-1359268"></a>

## ExportProperties_Overrides

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 658 · function

```
void ExportProperties_Overrides(const FExportObjectInnerContext * Context,FOutputDevice & Out,UStruct * Struct,uint8 * ValuePtr,int32 Indent,UStruct * DiffStruct,uint8 * Diff,UObject * Parent,uint32 PortFlags,UObject * ExportRootScope,FOverriddenPropertySet * OverriddenProperties,const FString & PropertyPrefix=FString ())
```

AST с фрагментами · строки 658–1107

```
674 Вызывает check(Struct != NULL)
676 Цикл — for (FProperty* Property = Struct->PropertyLink; Property; Property = Property->PropertyLinkNext)
678   Если (!Property->ShouldPort(PortFlags))
680     Переходит к следующей итерации — continue;
683   Объявляет — FString SanitizedPropertyName = Property->GetName();
684   Объявляет — constexpr FAsciiSet Whitespace("\t ");
685   Объявляет — constexpr FAsciiSet SpecialCharacters("=()[].\"\'");
686   Если (FAsciiSet::HasAny(SanitizedPropertyName, SpecialCharacters) || Whitespace.Contains(SanitizedPropertyName[0]))
689     Записывает в SanitizedPropertyName значение FString::Format(TEXT("\"{0}\""), {Property->GetName().ReplaceCharWithEscapedChar()})
691   Если (!PropertyPrefix.IsEmpty())
693     Записывает в SanitizedPropertyName значение PropertyPrefix + "." + SanitizedPropertyName
696   Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property);
697   Объявляет — FMapProperty* MapProperty = CastField<FMapProperty>(Property);
698   Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Property);
700   Объявляет — FObjectPropertyBase *const ExportObjectProp = (Property->PropertyFlags & CPF_ExportObject) != 0 ? CastField<FObjectPropertyBase>(Property) : NULL;
701   Объявляет — const uint32 ExportFlags = PortFlags | PPF_Delimited;
702   Объявляет — auto HandleExportObject = [Context, &Out, Indent, Parent, PortFlags](const FProperty* Property, uint8* Data, FObjectPropertyBase*const InExportObjectProp) { if (InExportObjectProp) { UObject* Obj = InExportObjectProp->GetObjectPropertyValue(Data); check(!Obj || Obj->IsValidLowLevel()); if (Obj && !Obj->HasAnyMarks(OBJECTMARK_TagImp)) { // only export the BEGIN OBJECT block for a component if Parent is the component's Outer....when importing subobject definitions,
					// (i.e. BEGIN OBJECT), whichever BEGIN OBJECT block a component's BEGIN OBJECT block is located within is the object that will be // used as the Outer to create the component // Is this an array of components? if (Property->HasAnyPropertyFlags(CPF_InstancedReference)) { if (Obj->GetOuter() == Parent) { // Don't export more than once.
							Obj->Mark(OBJECTMARK_TagImp);
							UExporter::ExportToOutputDevice(Context, Obj, NULL, Out, TEXT("T3D"), Indent, PortFlags);
						}
						else
						{
							// set the OBJECTMARK_TagExp flag so that the calling code knows we wanted to export this object
							Obj->Mark(OBJECTMARK_TagExp);
						}
					}
					else
					{
						// Don't export more than once. Obj->Mark(OBJECTMARK_TagImp); UExporter::ExportToOutputDevice(Context, Obj, NULL, Out, TEXT("T3D"), Indent, PortFlags); } } } };
739   Цикл — for (int32 PropertyArrayIndex=0; PropertyArrayIndex<Property->ArrayDim; PropertyArrayIndex++)
742     Если (ArrayProperty != nullptr)
745       Объявляет — FProperty* InnerProp = ArrayProperty->Inner;
746       Объявляет — FObjectPropertyBase*const ArrayExportObjectProp = (Property->PropertyFlags & CPF_ExportObject) != 0 ? CastField<FObjectPropertyBase>(InnerProp) : NULL;
749       Объявляет — uint8* StructDefaults = nullptr;
750       Объявляет — FStructProperty* InnerStructProperty = CastField<FStructProperty>(InnerProp);
751       Если (InnerStructProperty != nullptr)
753         Вызывает checkSlow(InnerStructProperty->Struct)
754         Записывает в StructDefaults значение (uint8*)FMemory::Malloc(InnerStructProperty->Struct->GetStructureSize())
755         Вызывает InnerStructProperty->InitializeValue(StructDefaults)
757       Операция — ON_SCOPE_EXIT { if (StructDefaults) { InnerStructProperty->DestroyValue(StructDefaults); FMemory::Free(StructDefaults); } }
766       Объявляет — void* Arr = Property->ContainerPtrToValuePtr<void>(ValuePtr, PropertyArrayIndex);
767       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Arr);
769       Объявляет — void* DiffArr = nullptr;
770       Если (DiffStruct)
772         Записывает в DiffArr значение Property->ContainerPtrToValuePtrForDefaults<void>(DiffStruct, Diff, PropertyArrayIndex)
775       Объявляет — FScriptArrayHelper DiffArrayHelper(ArrayProperty, DiffArr);
777       Объявляет — EOverriddenPropertyOperation Operation = EOverriddenPropertyOperation::None;
778       Объявляет — FArchiveSerializedPropertyChain Chain;
779       Если (OverriddenProperties)
781         Объявляет — FOverridableTextPortPropertyPathScope ScopePath(Property);
782         Объявляет — FPropertyVisitorPath* Path = FOverridableSerializationLogic::GetOverriddenPortTextPropertyPath();
783         Вызывает checkf(Path, TEXT("Expecting a path"))
784         Записывает в Chain значение Path->ToSerializedPropertyChain()
785         Записывает в Operation значение FOverridableSerializationLogic::GetOverriddenPropertyOperation(PortFlags, &Chain, nullptr, Arr, DiffArr)
788       Если (!OverriddenProperties && !Property->HasAnyPropertyFlags(CPF_ExperimentalOverridableLogic))
791         Если (ArrayHelper.Num() == 0 && DiffArrayHelper.Num() != 0)
793           Вызывает Out.Logf(TEXT("%s%s=\r\n"), FCString::Spc(Indent), *SanitizedPropertyName)
794           Переходит к следующей итерации — continue;
798         Цикл — for (int32 DynamicArrayIndex = 0; DynamicArrayIndex < ArrayHelper.Num(); DynamicArrayIndex++)
800           Объявляет — FOverridableTextPortPropertyPathScope ScopePath(Property, DynamicArrayIndex, EPropertyVisitorInfoType::ContainerIndex);
802           Объявляет — FString Value;
806           Объявляет — uint8* SourceData = ArrayHelper.GetRawPtr(DynamicArrayIndex);
807           Объявляет — bool bHasDiffData = DiffArr && DynamicArrayIndex < DiffArrayHelper.Num();
808           Объявляет — uint8* DiffData = bHasDiffData ? DiffArrayHelper.GetRawPtr(DynamicArrayIndex) : StructDefaults;
812           Объявляет — bool bExportItem = DiffData == NULL || (!bHasDiffData && (DynamicArrayIndex == ArrayHelper.Num()-1)) || (DiffData != SourceData && !InnerProp->Identical(SourceData, DiffData, ExportFlags));
813           Если (bExportItem)
815             Вызывает InnerProp->ExportTextItem_Direct(Value, SourceData, DiffData, Parent, ExportFlags, ExportRootScope)
816             Вызывает HandleExportObject(InnerProp, ArrayHelper.GetRawPtr(DynamicArrayIndex), ArrayExportObjectProp)
818             Вызывает Out.Logf(TEXT("%s%s(%i)=%s\r\n"), FCString::Spc(Indent), *SanitizedPropertyName, DynamicArrayIndex, *Value)
821         Цикл — for (int32 DynamicArrayIndex = DiffArrayHelper.Num()-1; DynamicArrayIndex >= ArrayHelper.Num(); --DynamicArrayIndex)
823           Вызывает Out.Logf(TEXT("%s%s.RemoveIndex(%d)\r\n"), FCString::Spc(Indent), *SanitizedPropertyName, DynamicArrayIndex)
825         Переходит к следующей итерации — continue;
829       Если (Operation == EOverriddenPropertyOperation::Modified)
831         Если (const FOverriddenPropertyNode* ArrayOverriddenPropertyNode = OverriddenProperties->GetOverriddenPropertyNode(&Chain))
833           Вызывает checkf(Arr && DiffArr, TEXT("Expecting a memory ptr to Array and its default"))
835           Объявляет — const FObjectProperty* InnerObjectProperty = CastField<FObjectProperty>(InnerProp);
838           Вызывает checkf(InnerObjectProperty&& InnerObjectProperty->HasAnyPropertyFlags(CPF_PersistentInstance), TEXT("Expecting only arrays of instanced subobjects"))
840           Объявляет — auto FindObject = [InnerObjectProperty](const FOverriddenPropertyNodeID& ObjectToFind, FScriptArrayHelper& ArrayHelper) -> int32 { const int32 ArrayNum = ArrayHelper.Num(); for (int i = 0; i < ArrayNum; ++i) { if (UObject* CurrentObject = InnerObjectProperty->GetObjectPropertyValue(ArrayHelper.GetElementPtr(i))) { if (ObjectToFind == FOverriddenPropertyNodeID(CurrentObject)) { return i; } } } return INDEX_NONE; };
856           Объявляет — TArray<int32> RemovedIndices;
857           Объявляет — TArray<int32> AddedIndices;
858           Объявляет — TArray<int32> ShadowIndices;
859           Объявляет — bool bExternalized = false;
861           Если (FOverridableSerializationLogic::ShouldPropertyShadowSerializeSubObject(ArrayProperty))
863             Объявляет — const int32 ArrayNum = ArrayHelper.Num();
864             Цикл — for (int i = 0; i < ArrayNum; i++)
866               Вызывает ShadowIndices.Add(i)
870           Перебор — for (const FOverriddenPropertyNode& SubNode: ArrayOverriddenPropertyNode->GetSubPropertyNodes())
872             Выбор ветви — switch (SubNode.GetOperation())
874               Ветка EOverriddenPropertyOperation::Remove
876                 Объявляет — const int32 DefaultIndex = FindObject(SubNode.GetNodeID(), DiffArrayHelper);
877                 Если (DefaultIndex != INDEX_NONE)
879                   Вызывает RemovedIndices.Add(DefaultIndex)
881                 Выходит из ближайшего цикла или switch — break;
883               Ветка EOverriddenPropertyOperation::Add
885                 Объявляет — const int32 Index = FindObject(SubNode.GetNodeID(), ArrayHelper);
886                 Если (Index != INDEX_NONE)
888                   Вызывает AddedIndices.Add(Index)
889                   Вызывает ShadowIndices.Remove(Index)
891                 Выходит из ближайшего цикла или switch — break;
893               Ветка EOverriddenPropertyOperation::Externalized
895                 Записывает в bExternalized значение true
896                 Выходит из ближайшего цикла или switch — break;
897               Ветка default
898                 Вызывает checkf(false, TEXT("Unsupported operation type"))
899                 Выходит из ближайшего цикла или switch — break;
903           Если (bExternalized)
905             Вызывает Out.Logf(TEXT("%s%s<%s>=%s\r\n"), FCString::Spc(Indent), *SanitizedPropertyName, *GetOverriddenOperationString(EOverriddenPropertyOperation::Externalized), TEXT("\"\""))
908           Перебор — for (int32 i : RemovedIndices)
910             Объявляет — FString Value;
911             Вызывает InnerProp->ExportTextItem_Direct(Value, DiffArrayHelper.GetRawPtr(i), nullptr, Parent, ExportFlags, ExportRootScope)
913             Вызывает Out.Logf(TEXT("%s%s<%s>=%s\r\n"), FCString::Spc(Indent), *SanitizedPropertyName, *GetOverriddenOperationString(EOverriddenPropertyOperation::Remove), *Value)
916           Объявляет — auto ExportArray = [&](TArray<int32> ExportIndices, const EOverriddenPropertyOperation Operation) { for (int32 i : ExportIndices) { FOverridableTextPortPropertyPathScope ScopePath(Property, i, EPropertyVisitorInfoType::ContainerIndex); FString Value; InnerProp->ExportTextItem_Direct(Value, ArrayHelper.GetRawPtr(i), nullptr, Parent, ExportFlags, ExportRootScope); HandleExportObject(InnerProp, ArrayHelper.GetRawPtr(i), ArrayExportObjectProp); Out.Logf(TEXT("%s%s<%s>=%s\r\n"), FCString::Spc(Indent), *SanitizedPropertyName, *GetOverriddenOperationString(Operation), *Value); } };
930           Вызывает ExportArray(AddedIndices, EOverriddenPropertyOperation::Add)
931           Вызывает ExportArray(ShadowIndices, EOverriddenPropertyOperation::SubObjectsShadowing)
933         Переходит к следующей итерации — continue;
938     Если (MapProperty != nullptr)
941       Объявляет — void* Map = Property->ContainerPtrToValuePtr<void>(ValuePtr, PropertyArrayIndex);
942       Объявляет — void* DiffMap = nullptr;
943       Если (DiffStruct)
945         Записывает в DiffMap значение Property->ContainerPtrToValuePtrForDefaults<void>(DiffStruct, Diff, PropertyArrayIndex)
948       Объявляет — EOverriddenPropertyOperation Operation = EOverriddenPropertyOperation::None;
949       Объявляет — FArchiveSerializedPropertyChain Chain;
950       Если (OverriddenProperties)
952         Объявляет — FOverridableTextPortPropertyPathScope ScopePath(Property);
953         Записывает в Operation значение FOverridableSerializationLogic::GetOverriddenPropertyOperationForPortText(Map, DiffMap, PortFlags)
954         Объявляет — FPropertyVisitorPath* Path = FOverridableSerializationLogic::GetOverriddenPortTextPropertyPath();
955         Вызывает checkf(Path, TEXT("Expecting a path"))
956         Записывает в Chain значение Path->ToSerializedPropertyChain()
960       Если (Operation == EOverriddenPropertyOperation::Modified)
962         Если (const FOverriddenPropertyNode* MapOverriddenPropertyNode = OverriddenProperties->GetOverriddenPropertyNode(&Chain))
964           Вызывает checkf(Map && DiffMap, TEXT("Expecting memory ptr to the map and its defaults"))
966           Объявляет — FScriptMapHelper MapHelper(MapProperty, Map);
967           Объявляет — FScriptMapHelper DiffMapHelper(MapProperty, DiffMap);
969           Объявляет — TArray<int32> RemovedIndices;
970           Объявляет — TArray<int32> ModifiedIndices;
971           Объявляет — TArray<int32> AddedIndices;
972           Объявляет — TArray<int32> ShadowedIndices;
974           Если (FOverridableSerializationLogic::ShouldPropertyShadowSerializeSubObject(MapProperty))
976             Цикл — for (FScriptMapHelper::FIterator It(MapHelper); It; ++It)
978               Вызывает ShadowedIndices.Add(It.GetInternalIndex())
983           Перебор — for (const FOverriddenPropertyNode& SubNode : MapOverriddenPropertyNode->GetSubPropertyNodes())
985             Выбор ветви — switch (SubNode.GetOperation())
987               Ветка EOverriddenPropertyOperation::Remove
989                 Объявляет — const int32 InternalIndex = SubNode.GetNodeID().ToMapInternalIndex(DiffMapHelper);
990                 Если (InternalIndex != INDEX_NONE)
992                   Вызывает RemovedIndices.Add(InternalIndex)
994                 Выходит из ближайшего цикла или switch — break;
996               Ветка EOverriddenPropertyOperation::Add
998                 Объявляет — const int32 InternalIndex = SubNode.GetNodeID().ToMapInternalIndex(MapHelper);
999                 Если (InternalIndex != INDEX_NONE)
1001                   Вызывает AddedIndices.Add(InternalIndex)
1002                   Вызывает ShadowedIndices.Remove(InternalIndex)
1004                 Выходит из ближайшего цикла или switch — break;
1006               Ветка EOverriddenPropertyOperation::Modified
1008                 Объявляет — const int32 InternalIndex = SubNode.GetNodeID().ToMapInternalIndex(MapHelper);
1009                 Если (InternalIndex != INDEX_NONE)
1011                   Вызывает ModifiedIndices.Add(InternalIndex)
1012                   Вызывает ShadowedIndices.Remove(InternalIndex)
1014                 Выходит из ближайшего цикла или switch — break;
1016               Ветка default
1017                 Вызывает checkf(false, TEXT("Unsupported map operation"))
1018                 Выходит из ближайшего цикла или switch — break;
1022           Объявляет — auto ExportArray = [&](TArray<int32> ExportIndices, const EOverriddenPropertyOperation Operation) { for (int32 i : ExportIndices) { FOverridableTextPortPropertyPathScope ScopePath(Property, i, EPropertyVisitorInfoType::ContainerIndex); FString Key; MapHelper.KeyProp->ExportTextItem_Direct(Key, MapHelper.GetKeyPtr(i), /*DefaultValue*/nullptr, Parent, ExportFlags, ExportRootScope); FString Value; MapHelper.ValueProp->ExportTextItem_Direct(Value, MapHelper.GetValuePtr(i), /*DefaultValue*/nullptr, Parent, ExportFlags, ExportRootScope); Out.Logf(TEXT("%s%s<%s>=(%s,%s)\r\n"), FCString::Spc(Indent), *SanitizedPropertyName, *GetOverriddenOperationString(Operation), *Key, *Value); } };
1038           Перебор — for (int32 i : RemovedIndices)
1040             Объявляет — FString Value;
1041             Вызывает DiffMapHelper.KeyProp->ExportTextItem_Direct(Value, DiffMapHelper.GetKeyPtr(i), nullptr, Parent, ExportFlags, ExportRootScope)
1043             Вызывает Out.Logf(TEXT("%s%s<%s>=%s\r\n"), FCString::Spc(Indent), *SanitizedPropertyName, *GetOverriddenOperationString(EOverriddenPropertyOperation::Remove), *Value)
1046           Вызывает ExportArray(ModifiedIndices, EOverriddenPropertyOperation::Modified)
1047           Вызывает ExportArray(AddedIndices, EOverriddenPropertyOperation::Add)
1048           Вызывает ExportArray(ShadowedIndices, EOverriddenPropertyOperation::SubObjectsShadowing)
1051         Переходит к следующей итерации — continue;
1056     Если (StructProperty != nullptr && Struct == DiffStruct && OverriddenProperties)
1058       Объявляет — FOverridableTextPortPropertyPathScope ScopePath(StructProperty);
1060       Вызывает ExportProperties_Overrides( Context, Out, StructProperty->Struct, Property->ContainerPtrToValuePtr<uint8>(ValuePtr, PropertyArrayIndex), Indent, StructProperty->Struct, Diff ? Property->ContainerPtrToValuePtr<uint8>(Diff, PropertyArrayIndex) : nullptr, Parent, PortFlags, ExportRootScope, OverriddenProperties, SanitizedPropertyName)
1073       Переходит к следующей итерации — continue;
1077     Объявляет — FString Value;
1078     Объявляет — const bool bStaticArray = Property->ArrayDim > 1;
1079     Объявляет — FOverridableTextPortPropertyPathScope ScopePath(Property, bStaticArray ? PropertyArrayIndex : INDEX_NONE, bStaticArray ? EPropertyVisitorInfoType::StaticArrayIndex : EPropertyVisitorInfoType::None);
1081     Объявляет — uint8* DiffData = (DiffStruct && Property->IsInContainer(DiffStruct->GetPropertiesSize())) ? Diff : NULL;
1082     Если (Property->ExportText_InContainer(PropertyArrayIndex, Value, ValuePtr, DiffData, Parent, ExportFlags, ExportRootScope))
1084       Вызывает HandleExportObject(Property, Property->ContainerPtrToValuePtr<uint8>(ValuePtr, PropertyArrayIndex), ExportObjectProp)
1086       Объявляет — FString OverridableOperation;
1087       Если (OverriddenProperties)
1089         Объявляет — const EOverriddenPropertyOperation Operation = FOverridableSerializationLogic::GetOverriddenPropertyOperationForPortText(ValuePtr, DiffData, PortFlags);
1090         Если (Operation!=EOverriddenPropertyOperation::None)
1092           Записывает в OverridableOperation значение FString::Printf(TEXT("<%s>"), *GetOverriddenOperationString(Operation))
1096       Если (!bStaticArray)
1098         Вызывает Out.Logf( TEXT("%s%s%s=%s\r\n"), FCString::Spc(Indent), *SanitizedPropertyName, *OverridableOperation, *Value )
1100       Иначе
1102         Вызывает Out.Logf( TEXT("%s%s(%i)%s=%s\r\n"), FCString::Spc(Indent), *SanitizedPropertyName, PropertyArrayIndex, *OverridableOperation, *Value )
```

<a id="sym-1359269"></a>

## ExportProperties_Overrides::__anone54f37780202

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 703 · function

```
ExportProperties_Overrides::__anone54f37780202(const FProperty* Property, uint8* Data, FObjectPropertyBase*const InExportObjectProp)
```

Лямбда AST · строки 703–737

```
702 Захват лямбды — [Context, &Out, Indent, Parent, PortFlags]
704 Если (InExportObjectProp)
706   Объявляет — UObject* Obj = InExportObjectProp->GetObjectPropertyValue(Data);
707   Вызывает check(!Obj || Obj->IsValidLowLevel())
708   Если (Obj && !Obj->HasAnyMarks(OBJECTMARK_TagImp))
715     Если (Property->HasAnyPropertyFlags(CPF_InstancedReference))
717       Если (Obj->GetOuter() == Parent)
720         Вызывает Obj->Mark(OBJECTMARK_TagImp)
721         Вызывает UExporter::ExportToOutputDevice(Context, Obj, NULL, Out, TEXT("T3D"), Indent, PortFlags)
723       Иначе
726         Вызывает Obj->Mark(OBJECTMARK_TagExp)
729     Иначе
732       Вызывает Obj->Mark(OBJECTMARK_TagImp)
733       Вызывает UExporter::ExportToOutputDevice(Context, Obj, NULL, Out, TEXT("T3D"), Indent, PortFlags)
```

<a id="sym-1359270"></a>

## ExportProperties_Overrides::__anone54f37780302

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 841 · function

```
int32 ExportProperties_Overrides::__anone54f37780302(const FOverriddenPropertyNodeID& ObjectToFind, FScriptArrayHelper& ArrayHelper)
```

Лямбда AST · строки 841–854

```
840 Захват лямбды — [InnerObjectProperty]
842 Объявляет — const int32 ArrayNum = ArrayHelper.Num();
843 Цикл — for (int i = 0; i < ArrayNum; ++i)
845   Если (UObject* CurrentObject = InnerObjectProperty->GetObjectPropertyValue(ArrayHelper.GetElementPtr(i)))
847     Если (ObjectToFind == FOverriddenPropertyNodeID(CurrentObject))
849       Возвращает i
853 Возвращает INDEX_NONE
```

<a id="sym-1359271"></a>

## ExportProperties_Overrides::__anone54f37780402

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 917 · function

```
ExportProperties_Overrides::__anone54f37780402(TArray<int32> ExportIndices, const EOverriddenPropertyOperation Operation)
```

Лямбда AST · строки 917–928

```
916 Захват лямбды — [&]
918 Перебор — for (int32 i : ExportIndices)
920   Объявляет — FOverridableTextPortPropertyPathScope ScopePath(Property, i, EPropertyVisitorInfoType::ContainerIndex);
922   Объявляет — FString Value;
923   Вызывает InnerProp->ExportTextItem_Direct(Value, ArrayHelper.GetRawPtr(i), nullptr, Parent, ExportFlags, ExportRootScope)
924   Вызывает HandleExportObject(InnerProp, ArrayHelper.GetRawPtr(i), ArrayExportObjectProp)
926   Вызывает Out.Logf(TEXT("%s%s<%s>=%s\r\n"), FCString::Spc(Indent), *SanitizedPropertyName, *GetOverriddenOperationString(Operation), *Value)
```

<a id="sym-1359272"></a>

## ExportProperties_Overrides::__anone54f37780502

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 1023 · function

```
ExportProperties_Overrides::__anone54f37780502(TArray<int32> ExportIndices, const EOverriddenPropertyOperation Operation)
```

Лямбда AST · строки 1023–1036

```
1022 Захват лямбды — [&]
1024 Перебор — for (int32 i : ExportIndices)
1026   Объявляет — FOverridableTextPortPropertyPathScope ScopePath(Property, i, EPropertyVisitorInfoType::ContainerIndex);
1028   Объявляет — FString Key;
1029   Вызывает MapHelper.KeyProp->ExportTextItem_Direct(Key, MapHelper.GetKeyPtr(i), /*DefaultValue*/nullptr, Parent, ExportFlags, ExportRootScope)
1031   Объявляет — FString Value;
1032   Вызывает MapHelper.ValueProp->ExportTextItem_Direct(Value, MapHelper.GetValuePtr(i), /*DefaultValue*/nullptr, Parent, ExportFlags, ExportRootScope)
1034   Вызывает Out.Logf(TEXT("%s%s<%s>=(%s,%s)\r\n"), FCString::Spc(Indent), *SanitizedPropertyName, *GetOverriddenOperationString(Operation), *Key, *Value)
```

<a id="sym-1359273"></a>

## ExportProperties_NoOverrides

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 1110 · function

```
void ExportProperties_NoOverrides(const FExportObjectInnerContext * Context,FOutputDevice & Out,UClass * ObjectClass,uint8 * Object,int32 Indent,UClass * DiffClass,uint8 * Diff,UObject * Parent,uint32 PortFlags,UObject * ExportRootScope)
```

AST · строки 1110–1302

```
1124 Вызывает check(ObjectClass != NULL)
1126 Цикл — for( FProperty* Property = ObjectClass->PropertyLink; Property; Property = Property->PropertyLinkNext )
1128   Если (!Property->ShouldPort(PortFlags))
1129     Переходит к следующей итерации — continue;
1131   Объявляет — FString SanitizedPropertyName = Property->GetName();
1132   Объявляет — constexpr FAsciiSet Whitespace("\t ");
1133   Объявляет — constexpr FAsciiSet SpecialCharacters("=()[].\"\'");
1134   Если (FAsciiSet::HasAny(SanitizedPropertyName, SpecialCharacters) || Whitespace.Contains(SanitizedPropertyName[0]))
1137     Записывает в SanitizedPropertyName значение FString::Format(TEXT("\"{0}\""), {Property->GetName().ReplaceCharWithEscapedChar()})
1140   Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property);
1141   Объявляет — FObjectPropertyBase* ExportObjectProp = (Property->PropertyFlags & CPF_ExportObject) != 0 ? CastField<FObjectPropertyBase>(Property) : NULL;
1142   Объявляет — const uint32 ExportFlags = PortFlags | PPF_Delimited;
1144   Если ( ArrayProperty != NULL )
1147     Объявляет — FProperty* InnerProp = ArrayProperty->Inner;
1148     Записывает в ExportObjectProp значение (Property->PropertyFlags & CPF_ExportObject) != 0 ? CastField<FObjectPropertyBase>(InnerProp) : NULL
1151     Объявляет — uint8* StructDefaults = NULL;
1152     Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(InnerProp);
1153     Если ( StructProperty != NULL )
1155       Вызывает checkSlow(StructProperty->Struct)
1156       Записывает в StructDefaults значение (uint8*)FMemory::Malloc(StructProperty->Struct->GetStructureSize())
1157       Вызывает StructProperty->InitializeValue(StructDefaults)
1160     Цикл — for( int32 PropertyArrayIndex=0; PropertyArrayIndex<Property->ArrayDim; PropertyArrayIndex++ )
1162       Объявляет — void* Arr = Property->ContainerPtrToValuePtr<void>(Object, PropertyArrayIndex);
1163       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Arr);
1165       Объявляет — void* DiffArr = NULL;
1166       Если ( DiffClass )
1168         Записывает в DiffArr значение Property->ContainerPtrToValuePtrForDefaults<void>(DiffClass, Diff, PropertyArrayIndex)
1171       Объявляет — FScriptArrayHelper DiffArrayHelper(ArrayProperty, DiffArr);
1174       Если ( ArrayHelper.Num() == 0 && DiffArrayHelper.Num() != 0 )
1176         Вызывает Out.Logf(TEXT("%s%s=\r\n"), FCString::Spc(Indent), *SanitizedPropertyName)
1178       Иначе
1181         Цикл — for (int32 DynamicArrayIndex = 0; DynamicArrayIndex < ArrayHelper.Num(); DynamicArrayIndex++)
1183           Объявляет — FString Value;
1187           Объявляет — uint8* SourceData = ArrayHelper.GetRawPtr(DynamicArrayIndex);
1188           Объявляет — bool bHasDiffData = DiffArr && DynamicArrayIndex < DiffArrayHelper.Num();
1189           Объявляет — uint8* DiffData = bHasDiffData ? DiffArrayHelper.GetRawPtr(DynamicArrayIndex) : StructDefaults;
1193           Объявляет — bool bExportItem = DiffData == NULL || (!bHasDiffData && (DynamicArrayIndex == ArrayHelper.Num()-1)) || (DiffData != SourceData && !InnerProp->Identical(SourceData, DiffData, ExportFlags));
1194           Если (bExportItem)
1196             Вызывает InnerProp->ExportTextItem_Direct(Value, SourceData, DiffData, Parent, ExportFlags, ExportRootScope)
1197             Если (ExportObjectProp)
1199               Объявляет — UObject* Obj = ExportObjectProp->GetObjectPropertyValue(ArrayHelper.GetRawPtr(DynamicArrayIndex));
1200               Вызывает check(!Obj || Obj->IsValidLowLevel())
1201               Если (Obj && !Obj->HasAnyMarks(OBJECTMARK_TagImp))
1208                 Если (InnerProp->HasAnyPropertyFlags(CPF_InstancedReference))
1210                   Если (Obj->GetOuter() == Parent)
1213                     Вызывает Obj->Mark(OBJECTMARK_TagImp)
1214                     Вызывает UExporter::ExportToOutputDevice(Context, Obj, NULL, Out, TEXT("T3D"), Indent, PortFlags)
1216                   Иначе
1219                     Вызывает Obj->Mark(OBJECTMARK_TagExp)
1222                 Иначе
1225                   Вызывает Obj->Mark(OBJECTMARK_TagImp)
1226                   Вызывает UExporter::ExportToOutputDevice(Context, Obj, NULL, Out, TEXT("T3D"), Indent, PortFlags)
1231             Вызывает Out.Logf(TEXT("%s%s(%i)=%s\r\n"), FCString::Spc(Indent), *SanitizedPropertyName, DynamicArrayIndex, *Value)
1234         Цикл — for (int32 DynamicArrayIndex = DiffArrayHelper.Num()-1; DynamicArrayIndex >= ArrayHelper.Num(); --DynamicArrayIndex)
1236           Вызывает Out.Logf(TEXT("%s%s.RemoveIndex(%d)\r\n"), FCString::Spc(Indent), *SanitizedPropertyName, DynamicArrayIndex)
1240     Если (StructDefaults)
1242       Вызывает StructProperty->DestroyValue(StructDefaults)
1243       Вызывает FMemory::Free(StructDefaults)
1246   Иначе
1248     Цикл — for( int32 PropertyArrayIndex=0; PropertyArrayIndex<Property->ArrayDim; PropertyArrayIndex++ )
1250       Объявляет — FString Value;
1253       Объявляет — uint8* DiffData = (DiffClass && Property->IsInContainer(DiffClass->GetPropertiesSize())) ? Diff : NULL;
1254       Если ( Property->ExportText_InContainer( PropertyArrayIndex, Value, Object, DiffData, Parent, ExportFlags, ExportRootScope ) )
1256         Если ( ExportObjectProp )
1258           Объявляет — UObject* Obj = ExportObjectProp->GetObjectPropertyValue(Property->ContainerPtrToValuePtr<void>(Object, PropertyArrayIndex));
1259           Если ( Obj && !Obj->HasAnyMarks(OBJECTMARK_TagImp) )
1264             Если ( Property->HasAnyPropertyFlags(CPF_InstancedReference) )
1266               Если ( Obj->GetOuter() == Parent )
1269                 Вызывает Obj->Mark(OBJECTMARK_TagImp)
1270                 Вызывает UExporter::ExportToOutputDevice( Context, Obj, NULL, Out, TEXT("T3D"), Indent, PortFlags )
1272               Иначе
1275                 Вызывает Obj->Mark(OBJECTMARK_TagExp)
1278             Иначе
1281               Вызывает Obj->Mark(OBJECTMARK_TagImp)
1282               Вызывает UExporter::ExportToOutputDevice( Context, Obj, NULL, Out, TEXT("T3D"), Indent, PortFlags )
1287         Если ( Property->ArrayDim == 1 )
1289           Вызывает Out.Logf( TEXT("%s%s=%s\r\n"), FCString::Spc(Indent), *SanitizedPropertyName, *Value )
1291         Иначе
1293           Вызывает Out.Logf( TEXT("%s%s(%i)=%s\r\n"), FCString::Spc(Indent), *SanitizedPropertyName, PropertyArrayIndex, *Value )
1301 Вызывает Parent->ExportCustomProperties(Out, Indent)
```

<a id="sym-1359274"></a>

## ExportProperties

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 1318 · function

```
void ExportProperties(const FExportObjectInnerContext * Context,FOutputDevice & Out,UClass * ObjectClass,uint8 * Object,int32 Indent,UClass * DiffClass,uint8 * Diff,UObject * Parent,uint32 PortFlags,UObject * ExportRootScope)
```

AST · строки 1318–1346

```
1332 Если (FOverridableSerializationLogic::HasCapabilities(FOverridableSerializationLogic::ECapabilities::T3DSerialization))
1334   Объявляет — FOverriddenPropertySet* OverriddenProperties = Object ? UnrealExporterPrivate::GetOverriddenProperties((UObject*)Object) : nullptr;
1335   Объявляет — FEnableOverridableSerializationScope Scope(OverriddenProperties != nullptr, OverriddenProperties);
1337   Вызывает ExportProperties_Overrides(Context, Out, ObjectClass, Object, Indent, DiffClass, Diff, Parent, PortFlags, ExportRootScope, OverriddenProperties)
1340   Вызывает Parent->ExportCustomProperties(Out, Indent)
1342 Иначе
1344   Вызывает ExportProperties_NoOverrides(Context, Out, ObjectClass, Object, Indent, DiffClass, Diff, Parent, PortFlags, ExportRootScope)
```

<a id="sym-1359275"></a>

## DumpComponents

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 1352 · function

```
void DumpComponents(UObject * Object)
```

AST · строки 1352–1376

```
1354 Цикл — for ( FThreadSafeObjectIterator It; It; ++It )
1356   Вызывает It->UnMark(EObjectMark(OBJECTMARK_TagImp | OBJECTMARK_TagExp))
1359 Если (FPlatformMisc::IsDebuggerPresent() )
1364   Вызывает UE_LOGF(LogExporter, Log, "Components for '%ls':", *Object->GetFullName())
1365   Вызывает ExportProperties( NULL, *GLog, Object->GetClass(), (uint8*)Object, 0, NULL, NULL, Object, PPF_SubobjectsOnly )
1366   Вызывает UE_LOGF(LogExporter, Log, "<--- DONE!")
1368 Иначе
1370   Объявляет — FStringOutputDevice Output;
1371   Вызывает Output.Logf(TEXT("Components for '%s':\r\n"), *Object->GetFullName())
1372   Вызывает ExportProperties( NULL, Output, Object->GetClass(), (uint8*)Object, 2, NULL, NULL, Object, PPF_SubobjectsOnly )
1373   Вызывает Output.Logf(TEXT("<--- DONE!\r\n"))
1374   Вызывает UE_LOGF(LogExporter, Log, "%ls", *Output)
```

<a id="sym-1359276"></a>

## DumpComponentsToString

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 1379 · function

```
FString DumpComponentsToString(UObject * Object)
```

AST · строки 1379–1388

```
1381 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
1383 Объявляет — FStringOutputDevice Output;
1384 Вызывает Output.Logf(TEXT("Components for '%s':\r\n"), *Object->GetFullName())
1385 Вызывает ExportProperties(NULL, Output, Object->GetClass(), (uint8*)Object, 2, NULL, NULL, Object, PPF_SubobjectsOnly)
1386 Вызывает Output.Logf(TEXT("<--- DONE!\r\n"))
1387 Возвращает MoveTemp(Output)
```

<a id="sym-1359277"></a>

## DumpObject

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 1392 · function

```
void DumpObject(const TCHAR * Label,UObject * Object)
```

AST · строки 1392–1397

```
1394 Объявляет — FString const ExportedText = DumpObjectToString(Object);
1395 Вызывает UE_LOGF(LogExporter, Display, "%ls", Label)
1396 Вызывает UE_LOGF(LogExporter, Display, "%ls", *ExportedText)
```

<a id="sym-1359278"></a>

## DumpObjectToString

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 1399 · function

```
FString DumpObjectToString(UObject * Object)
```

AST · строки 1399–1408

```
1401 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
1403 Объявляет — FStringOutputDevice Archive;
1404 Объявляет — const FExportObjectInnerContext Context;
1405 Вызывает UExporter::ExportToOutputDevice(&Context, Object, NULL, Archive, TEXT("copy"), 0, PPF_Copy | PPF_DebugDump, false)
1407 Возвращает MoveTemp(Archive)
```

<a id="sym-1359279"></a>

## FSelectedActorExportObjectInnerContext::FSelectedActorExportObjectInnerContext

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 1411 · function

```
FSelectedActorExportObjectInnerContext::FSelectedActorExportObjectInnerContext()
```

AST · строки 1411–1421

```
1412 Инициализирует — : FExportObjectInnerContext(false)
1415 Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
1417   Объявляет — AActor* Actor = (AActor*)*It;
1418   Вызывает checkSlow(Actor->IsA(AActor::StaticClass()))
1419   Вызывает AddSelectedActor(Actor)
```

<a id="sym-1359280"></a>

## FSelectedActorExportObjectInnerContext::FSelectedActorExportObjectInnerContext

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 1423 · function

```
FSelectedActorExportObjectInnerContext::FSelectedActorExportObjectInnerContext(const TArray<AActor * > InSelectedActors)
```

AST · строки 1423–1435

```
1424 Инициализирует — : FExportObjectInnerContext(false)
1427 Перебор — for (AActor* Actor : InSelectedActors)
1432   Вызывает AddObjectToInnerMap(Actor)
1433   Вызывает AddSelectedActor(Actor)
```

<a id="sym-1359281"></a>

## FSelectedActorExportObjectInnerContext::IsObjectSelected

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 1437 · function

```
bool FSelectedActorExportObjectInnerContext::IsObjectSelected(const UObject * InObj) const
```

AST · строки 1437–1441

```
1439 Объявляет — const AActor* Actor = Cast<AActor>(InObj);
1440 Возвращает Actor && SelectedActors.Contains(Actor)
```

<a id="sym-1359282"></a>

## FSelectedActorExportObjectInnerContext::AddSelectedActor

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 1443 · function

```
void FSelectedActorExportObjectInnerContext::AddSelectedActor(const AActor * InActor)
```

AST · строки 1443–1451

```
1445 Вызывает SelectedActors.Add(InActor)
1447 Вызывает ForEachObjectWithOuter(InActor, [this](UObject* InnerObj) { AddObjectToInnerMap(InnerObj); }, EGetObjectsFlags::IncludeNestedObjects, RF_NoFlags, EInternalObjectFlags::Garbage)
```

<a id="sym-1359283"></a>

## FSelectedActorExportObjectInnerContext::AddSelectedActor::__anone54f37780602

Source/Runtime/Engine/Private/UnrealExporter.cpp, строка 1448 · function

```
FSelectedActorExportObjectInnerContext::AddSelectedActor::__anone54f37780602(UObject* InnerObj)
```

Лямбда AST · строки 1448–1450

```
1447 Захват лямбды — [this]
1449 Вызывает AddObjectToInnerMap(InnerObj)
```

<a id="sym-1359284"></a>

## RegisterReplicatedLifetimeProperty

Source/Runtime/Engine/Private/UnrealNetwork.cpp, строка 29 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void RegisterReplicatedLifetimeProperty(const FProperty * ReplicatedProperty,TArray<FLifetimeProperty> & OutLifetimeProps,ELifetimeCondition InCondition,ELifetimeRepNotifyCondition InRepNotifyCondition)
```

AST · строки 29–39

```
35 Объявляет — FDoRepLifetimeParams Params;
36 Записывает в Params.Condition значение InCondition
37 Записывает в Params.RepNotifyCondition значение InRepNotifyCondition
38 Вызывает RegisterReplicatedLifetimeProperty(ReplicatedProperty, OutLifetimeProps, Params)
```

<a id="sym-1359285"></a>

## RegisterReplicatedLifetimeProperty

Source/Runtime/Engine/Private/UnrealNetwork.cpp, строка 42 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void RegisterReplicatedLifetimeProperty(const NetworkingPrivate::FRepPropertyDescriptor & PropertyDescriptor,TArray<FLifetimeProperty> & OutLifetimeProps,const FDoRepLifetimeParams & Params)
```

AST · строки 42–76

```
47 Вызывает checkf(Params.Condition != COND_NetGroup, TEXT("Invalid lifetime condition for %s. COND_NetGroup can only be used with registered subobjects"), PropertyDescriptor.PropertyName)
48 Цикл — for (int32 i = 0; i < PropertyDescriptor.ArrayDim; i++)
50   Объявляет — const uint16 RepIndex = PropertyDescriptor.RepIndex + i;
51   Объявляет — FLifetimeProperty* RegisteredPropertyPtr = OutLifetimeProps.FindByPredicate([&RepIndex](const FLifetimeProperty& Var) { return Var.RepIndex == RepIndex; });
53   Объявляет — FLifetimeProperty LifetimeProp(RepIndex, Params.Condition, Params.RepNotifyCondition, Params.bIsPushBased);
55   Записывает в LifetimeProp.CreateAndRegisterReplicationFragmentFunction значение Params.CreateAndRegisterReplicationFragmentFunction
57   Если (RegisteredPropertyPtr)
60     Если (RegisteredPropertyPtr->Condition == COND_Never)
63       Записывает в (*RegisteredPropertyPtr) значение LifetimeProp
65     Иначе
68       Вызывает checkf((*RegisteredPropertyPtr) == LifetimeProp, TEXT("Property %s was registered twice with different conditions (old:%d) (new:%d)"), PropertyDescriptor.PropertyName, RegisteredPropertyPtr->Condition, Params.Condition)
71   Иначе
73     Вызывает OutLifetimeProps.Add(LifetimeProp)
```

<a id="sym-1359286"></a>

## RegisterReplicatedLifetimeProperty::__anone9699fc90102

Source/Runtime/Engine/Private/UnrealNetwork.cpp, строка 51 · function

```
RegisterReplicatedLifetimeProperty::__anone9699fc90102(const FLifetimeProperty& Var)
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — [&RepIndex]
51 Возвращает Var.RepIndex == RepIndex
```

<a id="sym-1359287"></a>

## RegisterReplicatedLifetimeProperty

Source/Runtime/Engine/Private/UnrealNetwork.cpp, строка 78 · function

```
void RegisterReplicatedLifetimeProperty(const FProperty * ReplicatedProperty,TArray<FLifetimeProperty> & OutLifetimeProps,const FDoRepLifetimeParams & Params)
```

AST · строки 78–92

```
83 Если (ReplicatedProperty == nullptr)
85   Вызывает check(false)
86   Завершает вызов без значения
89 Объявляет — const FString ReplicatedPropertyName = ReplicatedProperty->GetName();
90 Объявляет — NetworkingPrivate::FRepPropertyDescriptor PropDesc(*ReplicatedPropertyName, ReplicatedProperty->RepIndex, ReplicatedProperty->ArrayDim);
91 Вызывает RegisterReplicatedLifetimeProperty(PropDesc, OutLifetimeProps, Params)
```

<a id="sym-1359288"></a>

## SetReplicatedPropertyToDisabled

Source/Runtime/Engine/Private/UnrealNetwork.cpp, строка 94 · function

```
void SetReplicatedPropertyToDisabled(const NetworkingPrivate::FRepPropertyDescriptor & PropertyDescriptor,TArray<FLifetimeProperty> & OutLifetimeProps)
```

AST · строки 94–110

```
96 Цикл — for (int32 i = 0; i < PropertyDescriptor.ArrayDim; i++)
98   Объявляет — const uint16 RepIndex = PropertyDescriptor.RepIndex + i;
99   Объявляет — FLifetimeProperty* RegisteredPropertyPtr = OutLifetimeProps.FindByPredicate([&RepIndex](const FLifetimeProperty& Var) { return Var.RepIndex == RepIndex; });
101   Если (RegisteredPropertyPtr)
103     Записывает в RegisteredPropertyPtr->Condition значение COND_Never
105   Иначе
107     Вызывает OutLifetimeProps.Add(FLifetimeProperty(RepIndex, COND_Never))
```

<a id="sym-1359289"></a>

## SetReplicatedPropertyToDisabled::__anone9699fc90202

Source/Runtime/Engine/Private/UnrealNetwork.cpp, строка 99 · function

```
SetReplicatedPropertyToDisabled::__anone9699fc90202(const FLifetimeProperty& Var)
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — [&RepIndex]
99 Возвращает Var.RepIndex == RepIndex
```

<a id="sym-1359290"></a>

## SetReplicatedPropertyToDisabled

Source/Runtime/Engine/Private/UnrealNetwork.cpp, строка 112 · function

```
void SetReplicatedPropertyToDisabled(const FProperty * ReplicatedProperty,TArray<FLifetimeProperty> & OutLifetimeProps)
```

AST · строки 112–117

```
114 Объявляет — const FString ReplicatedPropertyName = ReplicatedProperty->GetName();
115 Объявляет — NetworkingPrivate::FRepPropertyDescriptor PropDesc(*ReplicatedPropertyName, ReplicatedProperty->RepIndex, ReplicatedProperty->ArrayDim);
116 Вызывает SetReplicatedPropertyToDisabled(PropDesc, OutLifetimeProps)
```

<a id="sym-1359291"></a>

## DisableReplicatedLifetimeProperty

Source/Runtime/Engine/Private/UnrealNetwork.cpp, строка 119 · function

```
void DisableReplicatedLifetimeProperty(const NetworkingPrivate::FRepPropertyDescriptor & PropertyDescriptor,TArray<FLifetimeProperty> & OutLifetimeProps)
```

Передаёт управление SetReplicatedPropertyToDisabled с аргументами PropertyDescriptor, OutLifetimeProps. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает SetReplicatedPropertyToDisabled(PropertyDescriptor, OutLifetimeProps)
```

<a id="sym-1359292"></a>

## DisableReplicatedLifetimeProperty

Source/Runtime/Engine/Private/UnrealNetwork.cpp, строка 124 · function

```
void DisableReplicatedLifetimeProperty(const UClass * ThisClass,const UClass * PropertyClass,FName PropertyName,TArray<FLifetimeProperty> & OutLifetimeProps)
```

AST · строки 124–135

```
126 Объявляет — const FProperty* ReplicatedProperty = GetReplicatedProperty(ThisClass, PropertyClass, PropertyName);
127 Если (!ReplicatedProperty)
129   Завершает вызов без значения
132 Объявляет — const FString ReplicatedPropertyName = ReplicatedProperty->GetName();
133 Объявляет — NetworkingPrivate::FRepPropertyDescriptor PropDesc(*ReplicatedPropertyName, ReplicatedProperty->RepIndex, ReplicatedProperty->ArrayDim);
134 Вызывает SetReplicatedPropertyToDisabled(PropDesc, OutLifetimeProps)
```

<a id="sym-1359293"></a>

## ResetReplicatedLifetimeProperty

Source/Runtime/Engine/Private/UnrealNetwork.cpp, строка 137 · function

```
void ResetReplicatedLifetimeProperty(const NetworkingPrivate::FRepPropertyDescriptor & PropertyDescriptor,ELifetimeCondition LifetimeCondition,TArray<FLifetimeProperty> & OutLifetimeProps)
```

AST · строки 137–157

```
142 Цикл — for (int32 i = 0; i < PropertyDescriptor.ArrayDim; i++)
144   Объявляет — uint16 RepIndex = PropertyDescriptor.RepIndex + i;
145   Объявляет — FLifetimeProperty* RegisteredPropertyPtr = OutLifetimeProps.FindByPredicate([&RepIndex](const FLifetimeProperty& Var) { return Var.RepIndex == RepIndex; });
148   Если (RegisteredPropertyPtr)
150     Записывает в RegisteredPropertyPtr->Condition значение LifetimeCondition
152   Иначе
154     Вызывает OutLifetimeProps.Add(FLifetimeProperty(RepIndex, LifetimeCondition))
```

<a id="sym-1359294"></a>

## ResetReplicatedLifetimeProperty::__anone9699fc90302

Source/Runtime/Engine/Private/UnrealNetwork.cpp, строка 145 · function

```
ResetReplicatedLifetimeProperty::__anone9699fc90302(const FLifetimeProperty& Var)
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — [&RepIndex]
145 Возвращает Var.RepIndex == RepIndex
```

<a id="sym-1359295"></a>

## ResetReplicatedLifetimeProperty

Source/Runtime/Engine/Private/UnrealNetwork.cpp, строка 159 · function

```
void ResetReplicatedLifetimeProperty(const UClass * ThisClass,const UClass * PropertyClass,FName PropertyName,ELifetimeCondition LifetimeCondition,TArray<FLifetimeProperty> & OutLifetimeProps)
```

AST · строки 159–170

```
161 Объявляет — const FProperty* ReplicatedProperty = GetReplicatedProperty(ThisClass, PropertyClass, PropertyName);
162 Если (!ReplicatedProperty)
164   Завершает вызов без значения
167 Объявляет — const FString ReplicatedPropertyName = ReplicatedProperty->GetName();
168 Объявляет — NetworkingPrivate::FRepPropertyDescriptor PropDesc(*ReplicatedPropertyName, ReplicatedProperty->RepIndex, ReplicatedProperty->ArrayDim);
169 Вызывает ResetReplicatedLifetimeProperty(PropDesc, LifetimeCondition, OutLifetimeProps)
```

<a id="sym-1359296"></a>

## ResetReplicatedLifetimeProperty

Source/Runtime/Engine/Private/UnrealNetwork.cpp, строка 172 · function

```
void ResetReplicatedLifetimeProperty(const UClass * ThisClass,const UClass * PropertyClass,FName PropertyName,const FDoRepLifetimeParams & Params,TArray<FLifetimeProperty> & OutLifetimeProps)
```

AST · строки 172–183

```
174 Объявляет — const FProperty* ReplicatedProperty = GetReplicatedProperty(ThisClass, PropertyClass, PropertyName);
175 Если (!ReplicatedProperty)
177   Завершает вызов без значения
180 Объявляет — const FString ReplicatedPropertyName = ReplicatedProperty->GetName();
181 Объявляет — NetworkingPrivate::FRepPropertyDescriptor PropDesc(*ReplicatedPropertyName, ReplicatedProperty->RepIndex, ReplicatedProperty->ArrayDim);
182 Вызывает ResetReplicatedLifetimeProperty(PropDesc, Params, OutLifetimeProps)
```

<a id="sym-1359297"></a>

## ResetReplicatedLifetimeProperty

Source/Runtime/Engine/Private/UnrealNetwork.cpp, строка 185 · function

```
void ResetReplicatedLifetimeProperty(const NetworkingPrivate::FRepPropertyDescriptor & PropertyDescriptor,const FDoRepLifetimeParams & Params,TArray<FLifetimeProperty> & OutLifetimeProps)
```

AST · строки 185–204

```
187 Цикл — for (int32 i = 0; i < PropertyDescriptor.ArrayDim; i++)
189   Объявляет — uint16 RepIndex = PropertyDescriptor.RepIndex + i;
190   Объявляет — FLifetimeProperty* RegisteredPropertyPtr = OutLifetimeProps.FindByPredicate([&RepIndex](const FLifetimeProperty& Var) { return Var.RepIndex == RepIndex; });
193   Если (RegisteredPropertyPtr)
195     Записывает в RegisteredPropertyPtr->bIsPushBased значение Params.bIsPushBased
196     Записывает в RegisteredPropertyPtr->Condition значение Params.Condition
197     Записывает в RegisteredPropertyPtr->RepNotifyCondition значение Params.RepNotifyCondition
199   Иначе
201     Вызывает OutLifetimeProps.Add(FLifetimeProperty(RepIndex, Params.Condition, Params.RepNotifyCondition, Params.bIsPushBased))
```

<a id="sym-1359298"></a>

## ResetReplicatedLifetimeProperty::__anone9699fc90402

Source/Runtime/Engine/Private/UnrealNetwork.cpp, строка 190 · function

```
ResetReplicatedLifetimeProperty::__anone9699fc90402(const FLifetimeProperty& Var)
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — [&RepIndex]
190 Возвращает Var.RepIndex == RepIndex
```

<a id="sym-1359299"></a>

## DisableAllReplicatedPropertiesOfClass

Source/Runtime/Engine/Private/UnrealNetwork.cpp, строка 206 · function

```
void DisableAllReplicatedPropertiesOfClass(const NetworkingPrivate::FRepClassDescriptor & ClassDescriptor,EFieldIteratorFlags::SuperClassFlags SuperClassBehavior,TArray<FLifetimeProperty> & OutLifetimeProps)
```

AST · строки 206–222

```
208 Объявляет — const int32 StartIndex = (EFieldIteratorFlags::IncludeSuper == SuperClassBehavior) ? 0 : ClassDescriptor.StartRepIndex;
209 Цикл — for (int32 RepIndex = StartIndex; RepIndex <= ClassDescriptor.EndRepIndex; ++RepIndex)
211   Объявляет — FLifetimeProperty* RegisteredPropertyPtr = OutLifetimeProps.FindByPredicate([&RepIndex](const FLifetimeProperty& Var) { return Var.RepIndex == RepIndex; });
213   Если (RegisteredPropertyPtr)
215     Записывает в RegisteredPropertyPtr->Condition значение COND_Never
217   Иначе
219     Вызывает OutLifetimeProps.Add(FLifetimeProperty(RepIndex, COND_Never))
```

<a id="sym-1359300"></a>

## DisableAllReplicatedPropertiesOfClass::__anone9699fc90502

Source/Runtime/Engine/Private/UnrealNetwork.cpp, строка 211 · function

```
DisableAllReplicatedPropertiesOfClass::__anone9699fc90502(const FLifetimeProperty& Var)
```

Лямбда AST · строки 211–211

```
211 Захват лямбды — [&RepIndex]
211 Возвращает Var.RepIndex == RepIndex
```

<a id="sym-1359301"></a>

## DisableAllReplicatedPropertiesOfClass

Source/Runtime/Engine/Private/UnrealNetwork.cpp, строка 224 · function

```
void DisableAllReplicatedPropertiesOfClass(const UClass * ThisClass,const UClass * ClassToDisable,EFieldIteratorFlags::SuperClassFlags SuperClassBehavior,TArray<FLifetimeProperty> & OutLifetimeProps)
```

AST · строки 224–240

```
226 Если (!ThisClass->IsChildOf(ClassToDisable))
228   Вызывает ensureMsgf(false, TEXT("Attempting to disable replicated properties of '%s' but current class '%s' is not a child of '%s'"), *ClassToDisable->GetName(), *ThisClass->GetName(), *ClassToDisable->GetName())
229   Завершает вызов без значения
232 Цикл — for (TFieldIterator<FProperty> It(ClassToDisable, SuperClassBehavior); It; ++It)
234   Объявляет — const FProperty* Prop = *It;
235   Если (Prop && Prop->PropertyFlags & CPF_Net)
237     Вызывает SetReplicatedPropertyToDisabled(Prop, OutLifetimeProps)
```

<a id="sym-1359302"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/UpdateTextureShaders.cpp, строка 6 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FUpdateTexture2DSubresourceCS)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1359303"></a>

## IMPLEMENT_UPDATE_TEX2D_SUBRESOURCE_SHADER

Source/Runtime/Engine/Private/UpdateTextureShaders.cpp, строка 13 · prototype

```
IMPLEMENT_UPDATE_TEX2D_SUBRESOURCE_SHADER(Float)
```

[Одноимённые определения макроса](macros.md#macro-679)

<a id="sym-1359304"></a>

## IMPLEMENT_UPDATE_TEX2D_SUBRESOURCE_SHADER

Source/Runtime/Engine/Private/UpdateTextureShaders.cpp, строка 14 · prototype

```
IMPLEMENT_UPDATE_TEX2D_SUBRESOURCE_SHADER(Int32)
```

[Одноимённые определения макроса](macros.md#macro-679)

<a id="sym-1359305"></a>

## IMPLEMENT_UPDATE_TEX2D_SUBRESOURCE_SHADER

Source/Runtime/Engine/Private/UpdateTextureShaders.cpp, строка 15 · prototype

```
IMPLEMENT_UPDATE_TEX2D_SUBRESOURCE_SHADER(Uint32)
```

[Одноимённые определения макроса](macros.md#macro-679)

<a id="sym-1359306"></a>

## FUserActivityTracking::SetContextFilter

Source/Runtime/Engine/Private/UserActivityTracking.cpp, строка 13 · function

```
void FUserActivityTracking::SetContextFilter(EUserActivityContext InContext)
```

Выполняет присваивание ContextFilter из InContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–16

```
15 Записывает в ContextFilter значение InContext
```

<a id="sym-1359307"></a>

## FUserActivityTracking::SetActivity

Source/Runtime/Engine/Private/UserActivityTracking.cpp, строка 18 · function

```
void FUserActivityTracking::SetActivity(const FUserActivity & InUserActivity)
```

AST · строки 18–27

```
20 Если (InUserActivity.Context == ContextFilter)
22   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FUserActivityTracking_SetActivity)
23   Записывает в UserActivity значение InUserActivity
24   Вызывает OnActivityChanged.Broadcast(UserActivity)
25   Вызывает FCoreDelegates::UserActivityStringChanged.Broadcast(UserActivity.ActionName)
```

<a id="sym-1359308"></a>

## UUserDefinedEnum::UUserDefinedEnum

Source/Runtime/Engine/Private/UserDefinedEnum.cpp, строка 19 · function

```
UUserDefinedEnum::UUserDefinedEnum(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–23

```
20 Инициализирует — : Super(ObjectInitializer)
21 Пустое тело функции.
```

<a id="sym-1359309"></a>

## UUserDefinedEnum::Serialize

Source/Runtime/Engine/Private/UserDefinedEnum.cpp, строка 25 · function

```
void UUserDefinedEnum::Serialize(FArchive & Ar)
```

AST · строки 25–57

```
27 Вызывает Super::Serialize(Ar)
29 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
31 Ветка препроцессора — #if WITH_EDITOR
32   Если (Ar.IsLoading())
34     Если (Ar.IsPersistent())
36       Вызывает Names.MakeValuesSequentialFromZero()
38       Если (Ar.CustomVer(FEditorObjectVersion::GUID) < FEditorObjectVersion::StableUserDefinedEnumDisplayNames)
41         Вызывает DisplayNameMap.Reset()
46     Если (!Ar.IsObjectReferenceCollector() && !Ar.IsCountingMemory() && !Ar.IsTransacting())
48       Вызывает FEnumEditorUtils::UpdateAfterPathChanged(this)
49       Если (NumEnums() > 1 && DisplayNameMap.Num() == 0)
51         Вызывает FEnumEditorUtils::UpgradeDisplayNamesFromMetaData(this)
53       Вызывает FEnumEditorUtils::EnsureAllDisplayNamesExist(this)
```

<a id="sym-1359310"></a>

## UUserDefinedEnum::GenerateFullEnumName

Source/Runtime/Engine/Private/UserDefinedEnum.cpp, строка 59 · function

```
FString UUserDefinedEnum::GenerateFullEnumName(const TCHAR * InEnumName) const
```

AST · строки 59–65

```
61 Вызывает check(CppForm == ECppForm::Namespaced)
64 Возвращает Super::GenerateFullEnumName(InEnumName)
```

<a id="sym-1359311"></a>

## UUserDefinedEnum::Rename

Source/Runtime/Engine/Private/UserDefinedEnum.cpp, строка 68 · function

```
bool UUserDefinedEnum::Rename(const TCHAR * NewName,UObject * NewOuter,ERenameFlags Flags)
```

AST · строки 68–84

```
70 Если (!FEnumEditorUtils::IsNameAvailebleForUserDefinedEnum(FName(NewName)))
72   Вызывает UE_LOGF(LogClass, Warning, "UEnum::Rename: Name '%ls' is already used.", NewName)
73   Возвращает false
76 Объявляет — const bool bSucceeded = Super::Rename(NewName, NewOuter, Flags);
78 Если (bSucceeded)
80   Вызывает FEnumEditorUtils::UpdateAfterPathChanged(this)
83 Возвращает bSucceeded
```

<a id="sym-1359312"></a>

## UUserDefinedEnum::PostDuplicate

Source/Runtime/Engine/Private/UserDefinedEnum.cpp, строка 86 · function

```
void UUserDefinedEnum::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 86–93

```
88 Вызывает Super::PostDuplicate(bDuplicateForPIE)
89 Если (!bDuplicateForPIE)
91   Вызывает FEnumEditorUtils::UpdateAfterPathChanged(this)
```

<a id="sym-1359313"></a>

## UUserDefinedEnum::IsPostLoadThreadSafe

Source/Runtime/Engine/Private/UserDefinedEnum.cpp, строка 95 · function

```
bool UUserDefinedEnum::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–98

```
97 Возвращает true
```

<a id="sym-1359314"></a>

## UUserDefinedEnum::PostLoad

Source/Runtime/Engine/Private/UserDefinedEnum.cpp, строка 100 · function

```
void UUserDefinedEnum::PostLoad()
```

AST · строки 100–106

```
102 Вызывает Super::PostLoad()
105 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-1359315"></a>

## UUserDefinedEnum::PostEditUndo

Source/Runtime/Engine/Private/UserDefinedEnum.cpp, строка 108 · function

```
void UUserDefinedEnum::PostEditUndo()
```

AST · строки 108–112

```
110 Вызывает Super::PostEditUndo()
111 Вызывает FEnumEditorUtils::PostEditUndo(this)
```

<a id="sym-1359316"></a>

## UUserDefinedEnum::PostEditChangeProperty

Source/Runtime/Engine/Private/UserDefinedEnum.cpp, строка 114 · function

```
void UUserDefinedEnum::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 114–133

```
116 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
119 Объявляет — static const FName NAME_Tooltip("Tooltip");
121 Объявляет — UPackage* Package = GetOutermost();
122 Вызывает check(Package)
123 Объявляет — FMetaData& PackageMetaData = Package->GetMetaData();
125 Если (!EnumDescription.IsEmpty())
127   Вызывает PackageMetaData.SetValue(this, NAME_Tooltip, *EnumDescription.ToString())
129 Иначе
131   Вызывает PackageMetaData.RemoveValue(this, NAME_Tooltip)
```

<a id="sym-1359317"></a>

## UUserDefinedEnum::GetAssetRegistryTags

Source/Runtime/Engine/Private/UserDefinedEnum.cpp, строка 135 · function

```
void UUserDefinedEnum::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 135–142

```
137 Вызывает Super::GetAssetRegistryTags(Context)
139 Объявляет — FString DescriptionString;
140 Вызывает FTextStringHelper::WriteToBuffer(/*out*/ DescriptionString, EnumDescription)
141 Вызывает Context.AddTag(FAssetRegistryTag(GET_MEMBER_NAME_CHECKED(UUserDefinedEnum, EnumDescription), DescriptionString, FAssetRegistryTag::TT_Hidden))
```

<a id="sym-1359318"></a>

## UUserDefinedEnum::PreSaveRoot

Source/Runtime/Engine/Private/UserDefinedEnum.cpp, строка 144 · function

```
void UUserDefinedEnum::PreSaveRoot(FObjectPreSaveRootContext ObjectSaveContext)
```

AST · строки 144–162

```
146 Вызывает Super::PreSaveRoot(ObjectSaveContext)
148 Если (ObjectSaveContext.IsCooking() && (ObjectSaveContext.GetSaveFlags() & SAVE_Optional))
150   Объявляет — UEnumCookedMetaData* CookedMetaData = NewCookedMetaData();
151   Вызывает CookedMetaData->CacheMetaData(this)
153   Если (!CookedMetaData->HasMetaData())
155     Вызывает PurgeCookedMetaData()
158 Иначе
160   Вызывает PurgeCookedMetaData()
```

<a id="sym-1359319"></a>

## UUserDefinedEnum::PostSaveRoot

Source/Runtime/Engine/Private/UserDefinedEnum.cpp, строка 164 · function

```
void UUserDefinedEnum::PostSaveRoot(FObjectPostSaveRootContext ObjectSaveContext)
```

AST · строки 164–169

```
166 Вызывает Super::PostSaveRoot(ObjectSaveContext)
168 Вызывает PurgeCookedMetaData()
```

<a id="sym-1359320"></a>

## UUserDefinedEnum::GenerateNewEnumeratorName

Source/Runtime/Engine/Private/UserDefinedEnum.cpp, строка 171 · function

```
FString UUserDefinedEnum::GenerateNewEnumeratorName()
```

AST · строки 171–181

```
173 Объявляет — FString EnumNameString;
174 Тело цикла — do
176   Записывает в EnumNameString значение FString::Printf(TEXT("NewEnumerator%u"), UniqueNameIndex)
177   Операция — ++UniqueNameIndex
174 Условие продолжения — (!FEnumEditorUtils::IsProperNameForUserDefinedEnumerator(this, EnumNameString))
180 Возвращает EnumNameString
```

<a id="sym-1359321"></a>

## UUserDefinedEnum::ResolveEnumerator

Source/Runtime/Engine/Private/UserDefinedEnum.cpp, строка 185 · function

```
int64 UUserDefinedEnum::ResolveEnumerator(FArchive & Ar,int64 EnumeratorValue) const
```

AST · строки 185–193

```
187 Ветка препроцессора — #if WITH_EDITOR
188   Возвращает FEnumEditorUtils::ResolveEnumerator(this, Ar, EnumeratorValue)
189   Ветка препроцессора — #else // WITH_EDITOR
190     Вызывает ensure(false)
191     Возвращает EnumeratorValue
```

<a id="sym-1359322"></a>

## UUserDefinedEnum::GetDisplayNameTextByIndex

Source/Runtime/Engine/Private/UserDefinedEnum.cpp, строка 195 · function

```
FText UUserDefinedEnum::GetDisplayNameTextByIndex(int32 InIndex) const
```

AST · строки 195–206

```
197 Объявляет — const FName EnumEntryName = *GetNameStringByIndex(InIndex);
199 Объявляет — const FText* EnumEntryDisplayName = DisplayNameMap.Find(EnumEntryName);
200 Если (EnumEntryDisplayName)
202   Возвращает *EnumEntryDisplayName
205 Возвращает Super::GetDisplayNameTextByIndex(InIndex)
```

<a id="sym-1359323"></a>

## UUserDefinedEnum::GetAuthoredNameStringByIndex

Source/Runtime/Engine/Private/UserDefinedEnum.cpp, строка 208 · function

```
FString UUserDefinedEnum::GetAuthoredNameStringByIndex(int32 InIndex) const
```

AST · строки 208–221

```
210 Объявляет — const FName EnumEntryName = *GetNameStringByIndex(InIndex);
212 Если (const FText* EnumEntryDisplayName = DisplayNameMap.Find(EnumEntryName))
214   Если (const FString* SourceString = FTextInspector::GetSourceString(*EnumEntryDisplayName))
216     Возвращает *SourceString
220 Возвращает Super::GetAuthoredNameStringByIndex(InIndex)
```

<a id="sym-1359324"></a>

## UUserDefinedEnum::SetEnums

Source/Runtime/Engine/Private/UserDefinedEnum.cpp, строка 223 · function

```
bool UUserDefinedEnum::SetEnums(TArray<TPair<FName,int64>> & InNames,ECppForm InCppForm,EUnderlyingType InUnderlyingType,EEnumFlags InFlags,EAddMaxKeyIfMissing AddMaxKeyIfMissing)
```

AST · строки 223–265

```
225 Вызывает ensure(AddMaxKeyIfMissing == UEnum::EAddMaxKeyIfMissing::Yes)
226 Если (Names.Num() > 0)
228   Вызывает RemoveNamesFromPrimaryList()
231 Вызывает ensureMsgf(InCppForm == ECppForm::EnumClass || InNames.Num() < std::numeric_limits<uint8>::max(), TEXT("The number of name exceed what can fit in a FByteProperty."))
233 Объявляет — const int64 MaxEnumValue = (InNames.Num() == 0) ? 0 : GetMaxEnumValue(InNames, InFlags) + 1;
236 Вызывает Names.Empty()
237 Вызывает Names.InitializeWithPlaceholder(InNames, MaxEnumValue)
238 Записывает в CppForm значение InCppForm
239 Записывает в UnderlyingType значение InUnderlyingType
240 Записывает в EnumFlags значение InFlags
242 Объявляет — const FString BaseEnumPrefix = GenerateEnumPrefix();
243 Вызывает checkSlow(BaseEnumPrefix.Len())
245 Объявляет — const int32 MaxTryNum = 1024;
246 Цикл — for (int32 TryNum = 0; TryNum < MaxTryNum; ++TryNum)
248   Объявляет — const FString EnumPrefix = (TryNum == 0) ? BaseEnumPrefix : FString::Printf(TEXT("%s_%d"), *BaseEnumPrefix, TryNum - 1);
249   Объявляет — const FName MaxEnumItem = *GenerateFullEnumName(*(EnumPrefix + TEXT("_MAX")));
250   Объявляет — const int64 MaxEnumItemIndex = GetValueByName(MaxEnumItem);
251   Если ((MaxEnumItemIndex == INDEX_NONE) && (LookupEnumName(GetPackage()->GetFName(), MaxEnumItem) == INDEX_NONE))
253     Вызывает Names.UsePlaceholder(MaxEnumItem, MaxEnumValue)
254     Вызывает check(Names.Num() == (InNames.Num() + 1))
255     Вызывает AddNamesToPrimaryList()
256     Возвращает true
260 Вызывает Names.DiscardPlaceholder()
261 Вызывает check(Names.Num() == InNames.Num())
262 Вызывает UE_LOGF(LogClass, Error, "Unable to generate enum MAX entry due to name collision. Enum: %ls", *GetPathName())
264 Возвращает false
```

<a id="sym-1359325"></a>

## UUserDefinedEnum::GetCookedMetaDataClass

Source/Runtime/Engine/Private/UserDefinedEnum.cpp, строка 268 · function

```
TSubclassOf<UEnumCookedMetaData> UUserDefinedEnum::GetCookedMetaDataClass() const
```

Возвращает результат UEnumCookedMetaData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает UEnumCookedMetaData::StaticClass()
```

<a id="sym-1359326"></a>

## UUserDefinedEnum::NewCookedMetaData

Source/Runtime/Engine/Private/UserDefinedEnum.cpp, строка 273 · function

```
UEnumCookedMetaData * UUserDefinedEnum::NewCookedMetaData()
```

AST · строки 273–280

```
275 Если (!CachedCookedMetaDataPtr)
277   Записывает в CachedCookedMetaDataPtr значение CookedMetaDataUtil::NewCookedMetaData<UEnumCookedMetaData>(this, "CookedEnumMetaData", GetCookedMetaDataClass())
279 Возвращает CachedCookedMetaDataPtr
```

<a id="sym-1359327"></a>

## UUserDefinedEnum::FindCookedMetaData

Source/Runtime/Engine/Private/UserDefinedEnum.cpp, строка 282 · function

```
const UEnumCookedMetaData * UUserDefinedEnum::FindCookedMetaData()
```

AST · строки 282–289

```
284 Если (!CachedCookedMetaDataPtr)
286   Записывает в CachedCookedMetaDataPtr значение CookedMetaDataUtil::FindCookedMetaData<UEnumCookedMetaData>(this, TEXT("CookedEnumMetaData"))
288 Возвращает CachedCookedMetaDataPtr
```

<a id="sym-1359328"></a>

## UUserDefinedEnum::PurgeCookedMetaData

Source/Runtime/Engine/Private/UserDefinedEnum.cpp, строка 291 · function

```
void UUserDefinedEnum::PurgeCookedMetaData()
```

AST · строки 291–297

```
293 Если (CachedCookedMetaDataPtr)
295   Вызывает CookedMetaDataUtil::PurgeCookedMetaData<UEnumCookedMetaData>(CachedCookedMetaDataPtr)
```

<a id="sym-1359329"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 38 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCanvas,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1359330"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 41 · prototype

```
DEFINE_STAT(STAT_Canvas_FlushTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1359331"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 42 · prototype

```
DEFINE_STAT(STAT_Canvas_DrawTextureTileTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1359332"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 43 · prototype

```
DEFINE_STAT(STAT_Canvas_DrawMaterialTileTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1359333"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 44 · prototype

```
DEFINE_STAT(STAT_Canvas_DrawStringTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1359334"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 45 · prototype

```
DEFINE_STAT(STAT_Canvas_WordWrappingTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1359335"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 46 · prototype

```
DEFINE_STAT(STAT_Canvas_GetBatchElementsTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1359336"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 47 · prototype

```
DEFINE_STAT(STAT_Canvas_AddTileRenderTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1359337"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 48 · prototype

```
DEFINE_STAT(STAT_Canvas_AddTriangleRenderTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1359338"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 49 · prototype

```
DEFINE_STAT(STAT_Canvas_NumBatchesCreated)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1359339"></a>

## DisplayDebugManagerCvars::__anon099a92930102

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 68 · function

```
DisplayDebugManagerCvars::__anon099a92930102(const TArray<FString>& InParams, UWorld* World)
```

Лямбда AST · строки 68–74

```
67 Захват лямбды — []
69 Операция — DisplayDebugManagerCvars::ColumnOffsetIndex++
70 Если (DisplayDebugManagerCvars::ColumnOffsetIndex > DisplayDebugManagerCvars::MaxColumnsCreated)
72   Записывает в DisplayDebugManagerCvars::ColumnOffsetIndex значение DisplayDebugManagerCvars::MaxColumnsCreated
```

<a id="sym-1359340"></a>

## DisplayDebugManagerCvars::__anon099a92930202

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 81 · function

```
DisplayDebugManagerCvars::__anon099a92930202(const TArray<FString>& InParams, UWorld* World)
```

Лямбда AST · строки 81–87

```
80 Захват лямбды — []
82 Операция — DisplayDebugManagerCvars::ColumnOffsetIndex--
83 Если (DisplayDebugManagerCvars::ColumnOffsetIndex < 0)
85   Записывает в DisplayDebugManagerCvars::ColumnOffsetIndex значение 0
```

<a id="sym-1359341"></a>

## FRDGCanvasRenderTarget::FRDGCanvasRenderTarget

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 94 · function

```
FRDGCanvasRenderTarget::FRDGCanvasRenderTarget(FRDGTextureRef InRDGTexture)
```

AST · строки 94–96

```
95 Инициализирует — : RDGTexture(InRDGTexture)
96 Пустое тело функции.
```

<a id="sym-1359342"></a>

## FRDGCanvasRenderTarget::GetSizeXY

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 98 · function

```
FIntPoint FRDGCanvasRenderTarget::GetSizeXY() const
```

AST · строки 98–101

```
100 Возвращает RDGTexture->Desc.Extent
```

<a id="sym-1359343"></a>

## FRDGCanvasRenderTarget::GetRenderTargetTexture

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 103 · function

```
const FTextureRHIRef & FRDGCanvasRenderTarget::GetRenderTargetTexture() const
```

Границы Ctags · строки 103–107

```
105 Объявляет — static FTextureRHIRef NullRef;
106 Возвращает NullRef
```

<a id="sym-1359344"></a>

## FRDGCanvasRenderTarget::GetRenderTargetTexture

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 109 · function

```
FRDGTextureRef FRDGCanvasRenderTarget::GetRenderTargetTexture(FRDGBuilder &) const
```

AST · строки 109–112

```
111 Возвращает RDGTexture
```

<a id="sym-1359345"></a>

## FCanvasWordWrapper::FCanvasWordWrapper

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 117 · function

```
FCanvasWordWrapper::FCanvasWordWrapper()
```

AST · строки 117–121

```
118 Инициализирует — : GraphemeBreakIterator(FBreakIterator::CreateCharacterBoundaryIterator()) , LineBreakIterator(FBreakIterator::CreateLineBreakIterator())
120 Пустое тело функции.
```

<a id="sym-1359346"></a>

## GetTextureForCanvasItem

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 123 · function

```
FTexture * GetTextureForCanvasItem(UTexture * RenderTexture)
```

AST · строки 123–136

```
128 Если (RenderTexture && RenderTexture->GetResource() && !RenderTexture->GetResource()->IsProxy())
130   Возвращает RenderTexture->GetResource()
132 Иначе
134   Возвращает GWhiteTexture
```

<a id="sym-1359347"></a>

## FCanvasWordWrapper::Execute

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 138 · function

```
void FCanvasWordWrapper::Execute(FStringView InString,const FTextSizingParameters & InParameters,TArray<FWrappedStringElement> & OutStrings,FWrappedLineData * const OutWrappedLineData)
```

AST · строки 138–161

```
140 Вызывает SCOPE_CYCLE_COUNTER(STAT_Canvas_WordWrappingTime)
142 Объявляет — FWrappingState WrappingState(InString, InParameters, OutStrings, OutWrappedLineData);
143 Если (WrappingState.WrappedLineData)
145   Вызывает WrappingState.WrappedLineData->Empty()
148 Если (!WrappingState.String.IsEmpty())
150   Вызывает GraphemeBreakIterator->SetStringRef(WrappingState.String)
151   Вызывает LineBreakIterator->SetStringRef(WrappingState.String)
153   Цикл — for(int32 i = 0; i < WrappingState.String.Len(); ++i) // Sanity check: Doesn't seem valid to have more lines than code units.
155     Если ( !ProcessLine(WrappingState) )
157       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1359348"></a>

## FCanvasWordWrapper::ProcessLine

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 163 · function

```
bool FCanvasWordWrapper::ProcessLine(FWrappingState & WrappingState)
```

AST · строки 163–234

```
165 Объявляет — bool bHasAddedLine = false;
166 Объявляет — const int32 StringLength = WrappingState.String.Len();
167 Если (WrappingState.StartIndex < StringLength)
169   Объявляет — int32 BreakIndex = FindFirstMandatoryBreakBetween(WrappingState, StringLength);
171   Объявляет — int32 NextStartIndex;
172   Если (BreakIndex == INDEX_NONE || !DoesSubstringFit(WrappingState, BreakIndex))
174     Записывает в BreakIndex значение INDEX_NONE
175     Объявляет — int32 WrapIndex = FindIndexAtOrAfterWrapWidth(WrappingState);
177     Если (WrapIndex == StringLength)
179       Записывает в BreakIndex значение WrapIndex
182     Если (BreakIndex <= WrappingState.StartIndex)
184       Записывает в BreakIndex значение FindLastBreakCandidateBetween(WrappingState.StartIndex, WrapIndex)
187     Если (BreakIndex <= WrappingState.StartIndex)
190       Записывает в BreakIndex значение FindEndOfLastWholeGraphemeCluster(WrappingState.StartIndex, WrapIndex)
193     Если (BreakIndex <= WrappingState.StartIndex)
195       Записывает в BreakIndex значение WrapIndex
199     Записывает в NextStartIndex значение BreakIndex
201   Иначе
204     Записывает в NextStartIndex значение BreakIndex
206     Операция — --BreakIndex
209   Цикл с условием — while (BreakIndex > 0 && FTextChar::IsWhitespace(WrappingState.String[BreakIndex - 1]))
211     Операция — --BreakIndex
214   Если (WrappingState.StartIndex <= BreakIndex)
216     Вызывает AddLine(WrappingState, BreakIndex)
218     Записывает в bHasAddedLine значение true
221   Цикл с условием — while (NextStartIndex < StringLength && FTextChar::IsWhitespace(WrappingState.String[NextStartIndex]))
223     Операция — ++NextStartIndex
226   Если (WrappingState.WrappedLineData)
228     Вызывает WrappingState.WrappedLineData->Emplace(WrappingState.StartIndex, BreakIndex)
231   Записывает в WrappingState.StartIndex значение NextStartIndex
233 Возвращает bHasAddedLine
```

<a id="sym-1359349"></a>

## FCanvasWordWrapper::DoesSubstringFit

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 236 · function

```
bool FCanvasWordWrapper::DoesSubstringFit(FWrappingState & WrappingState,const int32 EndIndex)
```

AST · строки 236–242

```
238 Объявляет — FTextSizingParameters MeasureParameters(WrappingState.Parameters);
239 Объявляет — int32 Unused;
240 Вызывает UCanvas::MeasureStringInternal( MeasureParameters, WrappingState.String.Mid(WrappingState.StartIndex, EndIndex - WrappingState.StartIndex), 0, UCanvas::ELastCharacterIndexFormat::Unused, Unused )
241 Возвращает MeasureParameters.DrawXL <= WrappingState.Parameters.DrawXL
```

<a id="sym-1359350"></a>

## FCanvasWordWrapper::FindIndexAtOrAfterWrapWidth

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 244 · function

```
int32 FCanvasWordWrapper::FindIndexAtOrAfterWrapWidth(FWrappingState & WrappingState)
```

AST · строки 244–250

```
246 Объявляет — FTextSizingParameters MeasureParameters(WrappingState.Parameters);
247 Объявляет — int32 Return = INDEX_NONE;
248 Вызывает UCanvas::MeasureStringInternal(MeasureParameters, WrappingState.String.RightChop(WrappingState.StartIndex), WrappingState.Parameters.DrawXL, UCanvas::ELastCharacterIndexFormat::CharacterAtOffset, Return)
249 Возвращает WrappingState.StartIndex + Return
```

<a id="sym-1359351"></a>

## FCanvasWordWrapper::AddLine

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 252 · function

```
void FCanvasWordWrapper::AddLine(FWrappingState & WrappingState,const int32 EndIndex)
```

AST · строки 252–261

```
254 Объявляет — FTextSizingParameters MeasureParameters(WrappingState.Parameters);
255 Объявляет — const FStringView Substring(WrappingState.String.Mid(WrappingState.StartIndex, EndIndex - WrappingState.StartIndex));
256 Вызывает UCanvas::CanvasStringSize(MeasureParameters, Substring)
257 Объявляет — FWrappedStringElement Element(FString(Substring), 0.0f, 0.0f);
258 Записывает в Element.LineExtent.X значение MeasureParameters.DrawXL
259 Записывает в Element.LineExtent.Y значение MeasureParameters.DrawYL
260 Вызывает WrappingState.Results.Add(Element)
```

<a id="sym-1359352"></a>

## FCanvasWordWrapper::FindFirstMandatoryBreakBetween

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 263 · function

```
int32 FCanvasWordWrapper::FindFirstMandatoryBreakBetween(FWrappingState & WrappingState,const int32 WrapIndex)
```

AST · строки 263–289

```
265 Объявляет — int32 BreakIndex = INDEX_NONE;
266 Цикл — for(int32 i = WrappingState.StartIndex + 1; i < WrapIndex; ++i)
268   Объявляет — const TCHAR Previous = WrappingState.String[i - 1];
269   Если ( FChar::IsLinebreak(Previous) )
271     Объявляет — const TCHAR* const Current = i < WrapIndex ? &WrappingState.String[i] : nullptr;
272     Если ( Previous != FChar::CarriageReturn || !(Current && *Current == FChar::LineFeed) )
274       Записывает в BreakIndex значение i
275       Выходит из ближайшего цикла или switch — break;
280 Если ( BreakIndex == INDEX_NONE )
282   Объявляет — const TCHAR Previous = WrappingState.String[WrapIndex - 1];
283   Если ( FChar::IsLinebreak(Previous) )
285     Записывает в BreakIndex значение WrapIndex
288 Возвращает BreakIndex
```

<a id="sym-1359353"></a>

## FCanvasWordWrapper::FindLastBreakCandidateBetween

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 291 · function

```
int32 FCanvasWordWrapper::FindLastBreakCandidateBetween(const int32 InStartIndex,const int32 WrapIndex)
```

AST · строки 291–299

```
293 Объявляет — int32 BreakIndex = LineBreakIterator->MoveToCandidateBefore(WrapIndex + 1);
294 Если (BreakIndex < InStartIndex)
296   Записывает в BreakIndex значение INDEX_NONE
298 Возвращает BreakIndex
```

<a id="sym-1359354"></a>

## FCanvasWordWrapper::FindEndOfLastWholeGraphemeCluster

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 301 · function

```
int32 FCanvasWordWrapper::FindEndOfLastWholeGraphemeCluster(const int32 InStartIndex,const int32 WrapIndex)
```

AST · строки 301–309

```
303 Объявляет — int32 BreakIndex = GraphemeBreakIterator->MoveToCandidateBefore(WrapIndex + 1);
304 Если (BreakIndex < InStartIndex)
306   Записывает в BreakIndex значение INDEX_NONE
308 Возвращает BreakIndex
```

<a id="sym-1359355"></a>

## FCanvas::Create

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 311 · function

```
FCanvas * FCanvas::Create(FRDGBuilder & GraphBuilder,FRDGTextureRef InRenderTarget,FHitProxyConsumer * InHitProxyConsumer,const FGameTime & Time,ERHIFeatureLevel::Type InFeatureLevel,float InDPIScale)
```

AST · строки 311–316

```
313 Возвращает GraphBuilder.AllocObject<FCanvas>( GraphBuilder.AllocObject<FRDGCanvasRenderTarget>(InRenderTarget), InHitProxyConsumer, Time, InFeatureLevel, InDPIScale)
```

<a id="sym-1359356"></a>

## FCanvas::FCanvas

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 318 · function

```
FCanvas::FCanvas(FRenderTarget * InRenderTarget,FHitProxyConsumer * InHitProxyConsumer,UWorld * InWorld,ERHIFeatureLevel::Type InFeatureLevel,ECanvasDrawMode InDrawMode,float InDPIScale)
```

AST · строки 318–338

```
319 Инициализирует — : ViewRect(0,0,0,0) , ScissorRect(0,0,0,0) , RenderTarget(InRenderTarget) , HitProxyConsumer(InHitProxyConsumer) , Scene(InWorld ? InWorld->Scene : NULL) , AllowedModes(0xFFFFFFFF) , bRenderTargetDirty(false) , FeatureLevel(InFeatureLevel) , bUseInternalTexture(false) , bWriteDestinationAlpha(false) , DrawMode(InDrawMode) , DPIScale(InDPIScale)
332 Вызывает Construct()
334 Если (InWorld)
336   Записывает в Time значение InWorld->GetTime()
```

<a id="sym-1359357"></a>

## FCanvas::FCanvas

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 340 · function

```
FCanvas::FCanvas(FRenderTarget * InRenderTarget,FHitProxyConsumer * InHitProxyConsumer,const FGameTime & InTime,ERHIFeatureLevel::Type InFeatureLevel,float InDPIScale)
```

AST · строки 340–356

```
341 Инициализирует — : ViewRect(0,0,0,0) , ScissorRect(0,0,0,0) , RenderTarget(InRenderTarget) , HitProxyConsumer(InHitProxyConsumer) , Scene(NULL) , AllowedModes(0xFFFFFFFF) , bRenderTargetDirty(false) , Time(InTime) , FeatureLevel(InFeatureLevel) , bUseInternalTexture(false) , bWriteDestinationAlpha(false) , DrawMode(CDM_DeferDrawing) , DPIScale(InDPIScale)
355 Вызывает Construct()
```

<a id="sym-1359358"></a>

## FCanvas::Construct

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 358 · function

```
void FCanvas::Construct()
```

AST · строки 358–377

```
360 Записывает в bStereoRendering значение false
361 Записывает в bScaledToRenderTarget значение false
363 Объявляет — const FIntPoint RenderTargetSizeXY = RenderTarget ? RenderTarget->GetSizeXY() : FIntPoint(1, 1);
365 Вызывает TransformStack.Emplace( FMatrix( FScaleMatrix(GetDPIScale()) * CalcBaseTransform2D(RenderTargetSizeXY.X, RenderTargetSizeXY.Y) ) )
370 Записывает в AlphaModulate значение 1.0
373 Записывает в LastElementIndex значение INDEX_NONE
376 Вызывает PushDepthSortKey(0)
```

<a id="sym-1359359"></a>

## FCanvas::SetBaseTransform

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 379 · function

```
void FCanvas::SetBaseTransform(const FMatrix & Transform)
```

AST · строки 379–390

```
382 Если ( TransformStack.Num() > 0 )
384   Вызывает TransformStack[0].SetMatrix(Transform)
386 Иначе
388   Вызывает TransformStack.Emplace(Transform)
```

<a id="sym-1359360"></a>

## FCanvas::CalcBaseTransform2D

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 392 · function

```
FMatrix FCanvas::CalcBaseTransform2D(uint32 ViewSizeX,uint32 ViewSizeY)
```

AST · строки 392–407

```
395 Записывает в ViewSizeX значение FMath::Max<uint32>(ViewSizeX, 1.f)
396 Записывает в ViewSizeY значение FMath::Max<uint32>(ViewSizeY, 1.f)
398 Возвращает AdjustProjectionMatrixForRHI( FTranslationMatrix(FVector(0, 0, 0)) * FMatrix( FPlane( 1.0f / (ViewSizeX / 2.0f), 0.0, 0.0f, 0.0f ), FPlane( 0.0f, -1.0f / (ViewSizeY / 2.0f), 0.0f, 0.0f ), FPlane( 0.0f, 0.0f, 1.0f, 0.0f ), FPlane( -1.0f, 1.0f, 0.0f, 1.0f ) ) )
```

<a id="sym-1359361"></a>

## FCanvas::CalcBaseTransform3D

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 410 · function

```
FMatrix FCanvas::CalcBaseTransform3D(uint32 ViewSizeX,uint32 ViewSizeY,float fFOV,float NearPlane)
```

AST · строки 410–415

```
412 Объявляет — FMatrix ViewMat(CalcViewMatrix(ViewSizeX,ViewSizeY,fFOV));
413 Объявляет — FMatrix ProjMat(CalcProjectionMatrix(ViewSizeX,ViewSizeY,fFOV,NearPlane));
414 Возвращает ViewMat * ProjMat
```

<a id="sym-1359362"></a>

## FCanvas::CalcViewMatrix

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 418 · function

```
FMatrix FCanvas::CalcViewMatrix(uint32 ViewSizeX,uint32 ViewSizeY,float fFOV)
```

AST · строки 418–437

```
421 Объявляет — float FOVRad = fFOV * (float)UE_PI / 360.0f;
423 Объявляет — FTranslationMatrix CamOffsetMat(-FVector(0,0,-FMath::Tan(FOVRad)*ViewSizeX/2));
426 Объявляет — FMatrix OrientCanvasMat( FPlane( 1.0f, 0.0f, 0.0f, 0.0f ), FPlane( 0.0f, -1.0f, 0.0f, 0.0f ), FPlane( 0.0f, 0.0f, 1.0f, 0.0f ), FPlane( ViewSizeX * -0.5f, ViewSizeY * 0.5f, 0.0f, 1.0f ) );
432 Возвращает // also apply screen offset to align to pixel centers FTranslationMatrix(FVector(0, 0, 0)) * OrientCanvasMat * CamOffsetMat
```

<a id="sym-1359363"></a>

## FCanvas::CalcProjectionMatrix

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 440 · function

```
FMatrix FCanvas::CalcProjectionMatrix(uint32 ViewSizeX,uint32 ViewSizeY,float fFOV,float NearPlane)
```

AST · строки 440–453

```
443 Объявляет — float FOVRad = fFOV * (float)UE_PI / 360.0f;
445 Возвращает AdjustProjectionMatrixForRHI( FReversedZPerspectiveMatrix( FOVRad, ViewSizeX, ViewSizeY, NearPlane ) )
```

<a id="sym-1359364"></a>

## FCanvasBatchedElementRenderItem::Render_RenderThread

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 455 · function

```
bool FCanvasBatchedElementRenderItem::Render_RenderThread(FCanvasRenderContext & RenderContext,FMeshPassProcessorRenderState & DrawRenderState,const FCanvas * Canvas)
```

AST · строки 455–492

```
457 Вызывает checkSlow(Data)
458 Объявляет — bool bDirty = false;
460 Если (Data->BatchedElements.HasPrimsToDraw())
462   Записывает в bDirty значение true
464   Вызывает RenderContext.AddPass( RDG_EVENT_NAME("CanvasBatchedElements"), [LocalData = Data, DrawRenderState, Canvas](FRHICommandList& RHICmdList) { // current render target set for the canvas const FRenderTarget* CanvasRenderTarget = Canvas->GetRenderTarget(); float Gamma = 1.0f / CanvasRenderTarget->GetDisplayGamma(); // draw batched items LocalData->BatchedElements.Draw( RHICmdList, DrawRenderState, Canvas->GetFeatureLevel(), FBatchedElements::CreateProxySceneView(LocalData->Transform.GetMatrix(), FIntRect(0, 0, CanvasRenderTarget->GetSizeXY().X, CanvasRenderTarget->GetSizeXY().Y)), Canvas->IsHitTesting(), Gamma ); })
484 Если (Canvas->GetAllowedModes() & FCanvas::Allow_DeleteOnRender)
487   Вызывает RenderContext.DeferredDelete(Data)
488   Записывает в Data значение nullptr
491 Возвращает bDirty
```

<a id="sym-1359365"></a>

## FCanvasBatchedElementRenderItem::Render_RenderThread::__anon099a92930302

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 467 · function

```
FCanvasBatchedElementRenderItem::Render_RenderThread::__anon099a92930302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 467–481

```
466 Захват лямбды — [LocalData = Data, DrawRenderState, Canvas]
469 Объявляет — const FRenderTarget* CanvasRenderTarget = Canvas->GetRenderTarget();
470 Объявляет — float Gamma = 1.0f / CanvasRenderTarget->GetDisplayGamma();
473 Вызывает LocalData->BatchedElements.Draw( RHICmdList, DrawRenderState, Canvas->GetFeatureLevel(), FBatchedElements::CreateProxySceneView(LocalData->Transform.GetMatrix(), FIntRect(0, 0, CanvasRenderTarget->GetSizeXY().X, CanvasRenderTarget->GetSizeXY().Y)), Canvas->IsHitTesting(), Gamma )
```

<a id="sym-1359366"></a>

## FCanvasBatchedElementRenderItem::Render_GameThread

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 494 · function

```
bool FCanvasBatchedElementRenderItem::Render_GameThread(const FCanvas * Canvas,FCanvasRenderThreadScope & RenderScope)
```

AST · строки 494–564

```
496 Вызывает checkSlow(Data)
497 Объявляет — bool bDirty=false;
498 Если ( Data->BatchedElements.HasPrimsToDraw() )
500   Записывает в bDirty значение true
503   Объявляет — const FRenderTarget* CanvasRenderTarget = Canvas->GetRenderTarget();
504   Объявляет — const float Gamma = 1.0f / CanvasRenderTarget->GetDisplayGamma();
505   Объявляет — const bool bAllowDeleteOnRender = Canvas->GetAllowedModes() & FCanvas::Allow_DeleteOnRender;
508   Операция — struct FBatchedDrawParameters { FRenderData* RenderData; uint32 bHitTesting : 1; uint32 ViewportSizeX; uint32 ViewportSizeY; float DisplayGamma; bool bAllowDeleteOnRender; ERHIFeatureLevel::Type FeatureLevel; EShaderPlatform ShaderPlatform; }
520   Объявляет — FBatchedDrawParameters DrawParameters = { Data, (uint32)(Canvas->IsHitTesting() ? 1 : 0), (uint32)CanvasRenderTarget->GetSizeXY().X, (uint32)CanvasRenderTarget->GetSizeXY().Y, Gamma, bAllowDeleteOnRender, Canvas->GetFeatureLevel(), Canvas->GetShaderPlatform() };
531   Вызывает RenderScope.AddPass( TEXT("CanvasBatchedElements"), [DrawParameters](FRHICommandList& RHICmdList) { FSceneView SceneView = FBatchedElements::CreateProxySceneView(DrawParameters.RenderData->Transform.GetMatrix(), FIntRect(0, 0, DrawParameters.ViewportSizeX, DrawParameters.ViewportSizeY)); FMeshPassProcessorRenderState DrawRenderState; // disable depth test & writes DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_Always>::GetRHI()); DrawRenderState.SetBlendState(TStaticBlendState<>::GetRHI()); // draw batched items DrawParameters.RenderData->BatchedElements.Draw( RHICmdList, DrawRenderState, DrawParameters.FeatureLevel, SceneView, DrawParameters.bHitTesting, DrawParameters.DisplayGamma); if (DrawParameters.bAllowDeleteOnRender) { delete DrawParameters.RenderData; } })
558   Если (bAllowDeleteOnRender)
560     Записывает в Data значение nullptr
563 Возвращает bDirty
```

<a id="sym-1359367"></a>

## FCanvasBatchedElementRenderItem::Render_GameThread::__anon099a92930402

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 534 · function

```
FCanvasBatchedElementRenderItem::Render_GameThread::__anon099a92930402(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 534–556

```
533 Захват лямбды — [DrawParameters]
535 Объявляет — FSceneView SceneView = FBatchedElements::CreateProxySceneView(DrawParameters.RenderData->Transform.GetMatrix(), FIntRect(0, 0, DrawParameters.ViewportSizeX, DrawParameters.ViewportSizeY));
537 Объявляет — FMeshPassProcessorRenderState DrawRenderState;
540 Вызывает DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_Always>::GetRHI())
541 Вызывает DrawRenderState.SetBlendState(TStaticBlendState<>::GetRHI())
544 Вызывает DrawParameters.RenderData->BatchedElements.Draw( RHICmdList, DrawRenderState, DrawParameters.FeatureLevel, SceneView, DrawParameters.bHitTesting, DrawParameters.DisplayGamma)
552 Если (DrawParameters.bAllowDeleteOnRender)
554   Операция — delete DrawParameters.RenderData
```

<a id="sym-1359368"></a>

## FCanvasRenderContext::FCanvasRenderContext

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 566 · function

```
FCanvasRenderContext::FCanvasRenderContext(FRDGBuilder & InGraphBuilder,const FRenderTarget * InRenderTarget,FIntRect InViewportRect,FIntRect InScissorRect,bool bScaledToRenderTarget,int16 InSliceIndex)
```

AST · строки 566–577

```
567 Инициализирует — : GraphBuilder(InGraphBuilder) , RenderTarget(InRenderTarget->GetRenderTargetTexture(InGraphBuilder)) , ViewportRect(InViewportRect) , ScissorRect(InScissorRect) , SliceIndex(InSliceIndex)
573 Если (ViewportRect.Area() <= 0 || bScaledToRenderTarget)
575   Записывает в ViewportRect значение FIntRect(FIntPoint::ZeroValue, RenderTarget->Desc.Extent)
```

<a id="sym-1359369"></a>

## FCanvasRenderThreadScope::FCanvasRenderThreadScope

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 579 · function

```
FCanvasRenderThreadScope::FCanvasRenderThreadScope(const FCanvas & InCanvas)
```

AST · строки 579–583

```
580 Инициализирует — : Canvas(InCanvas)
582 Записывает в RenderCommands значение new RenderCommandFunctionArray
```

<a id="sym-1359370"></a>

## FCanvasRenderThreadScope::~FCanvasRenderThreadScope

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 585 · function

```
FCanvasRenderThreadScope::~FCanvasRenderThreadScope()
```

AST · строки 585–620

```
587 Объявляет — RenderCommandFunctionArray* RenderCommandArray = RenderCommands;
589 Вызывает ENQUEUE_RENDER_COMMAND(DispatchCanvasRenderCommands)( [RenderCommandArray, RenderTarget = Canvas.RenderTarget, ViewRect = Canvas.ViewRect, ScissorRect = Canvas.ScissorRect, bScaledToRenderTarget = Canvas.bScaledToRenderTarget, SliceIndex = Canvas.SliceIndex](FRHICommandListImmediate& RHICmdList) mutable { GetRendererModule().InitializeSystemTextures(RHICmdList); FRDGBuilder GraphBuilder(RHICmdList, RDG_EVENT_NAME("CanvasRenderThreadScope")); FCanvasRenderContext RenderContext(GraphBuilder, RenderTarget, ViewRect, ScissorRect, bScaledToRenderTarget, SliceIndex); for (uint32 Index = 0, Count = RenderCommandArray->Num(); Index < Count; ++Index) { (*RenderCommandArray)[Index](RenderContext); } // MSAA resolve as the last optional render pass if (RenderTarget->GetRenderTargetTexture()->GetDesc().IsMultisample()) { FRenderTargetParameters* PassParameters = GraphBuilder.AllocParameters<FRenderTargetParameters>(); FRDGTextureRef ResolveTexture = RegisterExternalTexture(GraphBuilder, RenderTarget->GetShaderResourceTexture(), TEXT("MSAAResolveCanvasTexture")); PassParameters->RenderTargets[0] = FRenderTargetBinding( RenderTarget->GetRenderTargetTexture(GraphBuilder), ResolveTexture, ERenderTargetLoadAction::ELoad, /*MipIndex*/0, SliceIndex ); GraphBuilder.AddPass(RDG_EVENT_NAME("MSAAResolveCanvas"), PassParameters, ERDGPassFlags::Raster, [](FRDGAsyncTask, FRHICommandList&) {}); } GraphBuilder.Execute(); delete RenderCommandArray; })
```

<a id="sym-1359371"></a>

## FCanvasRenderThreadScope::~FCanvasRenderThreadScope::__anon099a92930502

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 591 · function

```
FCanvasRenderThreadScope::~FCanvasRenderThreadScope::__anon099a92930502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 591–619

```
590 Захват лямбды — [RenderCommandArray, RenderTarget = Canvas.RenderTarget, ViewRect = Canvas.ViewRect, ScissorRect = Canvas.ScissorRect, bScaledToRenderTarget = Canvas.bScaledToRenderTarget, SliceIndex = Canvas.SliceIndex]
592 Вызывает GetRendererModule().InitializeSystemTextures(RHICmdList)
593 Объявляет — FRDGBuilder GraphBuilder(RHICmdList, RDG_EVENT_NAME("CanvasRenderThreadScope"));
594 Объявляет — FCanvasRenderContext RenderContext(GraphBuilder, RenderTarget, ViewRect, ScissorRect, bScaledToRenderTarget, SliceIndex);
596 Цикл — for (uint32 Index = 0, Count = RenderCommandArray->Num(); Index < Count; ++Index)
598   Вызывает (*RenderCommandArray)[Index](RenderContext)
602 Если (RenderTarget->GetRenderTargetTexture()->GetDesc().IsMultisample())
604   Объявляет — FRenderTargetParameters* PassParameters = GraphBuilder.AllocParameters<FRenderTargetParameters>();
605   Объявляет — FRDGTextureRef ResolveTexture = RegisterExternalTexture(GraphBuilder, RenderTarget->GetShaderResourceTexture(), TEXT("MSAAResolveCanvasTexture"));
606   Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding( RenderTarget->GetRenderTargetTexture(GraphBuilder), ResolveTexture, ERenderTargetLoadAction::ELoad, /*MipIndex*/0, SliceIndex )
614   Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("MSAAResolveCanvas"), PassParameters, ERDGPassFlags::Raster, [](FRDGAsyncTask, FRHICommandList&) {})
617 Вызывает GraphBuilder.Execute()
618 Операция — delete RenderCommandArray
```

<a id="sym-1359372"></a>

## FCanvasRenderThreadScope::~FCanvasRenderThreadScope::__anon099a92930502::__anon099a92930602

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 614 · function

```
FCanvasRenderThreadScope::~FCanvasRenderThreadScope::__anon099a92930502::__anon099a92930602(FRDGAsyncTask, FRHICommandList&)
```

Лямбда AST · строки 614–614

```
614 Захват лямбды — []
614 Пустое тело функции.
```

<a id="sym-1359373"></a>

## FCanvas::GetSortElement

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 622 · function

```
FCanvas::FCanvasSortElement & FCanvas::GetSortElement(int32 DepthSortKey)
```

Границы Ctags · строки 622–653

```
626 Если (SortedElements.IsValidIndex(LastElementIndex))
628   Объявляет — FCanvasSortElement & LastElement = SortedElements[LastElementIndex];
629   Если (LastElement.DepthSortKey == DepthSortKey)
631     Возвращает LastElement
636 Объявляет — int32 ElementIdx = INDEX_NONE;
637 Объявляет — int32* ElementIdxFromMap = SortedElementLookupMap.Find(DepthSortKey);
638 Если ( ElementIdxFromMap )
640   Записывает в ElementIdx значение *ElementIdxFromMap
641   Вызывает checkSlow( SortedElements.IsValidIndex(ElementIdx) )
644 Иначе
646   Вызывает SortedElements.Emplace(DepthSortKey)
647   Записывает в ElementIdx значение SortedElements.Num()-1
649   Вызывает SortedElementLookupMap.Add( DepthSortKey, ElementIdx )
651 Записывает в LastElementIndex значение ElementIdx
652 Возвращает SortedElements[ElementIdx]
```

<a id="sym-1359374"></a>

## FCanvas::GetBatchedElements

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 656 · function

```
FBatchedElements * FCanvas::GetBatchedElements(EElementType InElementType,FBatchedElementParameters * InBatchedElementParameters,const FTexture * InTexture,ESimpleElementBlendMode InBlendMode,const FDepthFieldGlowInfo & GlowInfo,bool bApplyDPIScale)
```

AST · строки 656–689

```
658 Вызывает SCOPE_CYCLE_COUNTER(STAT_Canvas_GetBatchElementsTime)
661 Объявляет — FCanvasSortElement& SortElement = FCanvas::GetSortElement(TopDepthSortKey());
663 Объявляет — FCanvasBatchedElementRenderItem* RenderBatch = NULL;
665 Объявляет — FTransformEntry FinalTransform = TransformStack.Top();
667 Если (!bApplyDPIScale && GetDPIScale() != 1.0f)
669   Записывает в FinalTransform значение FTransformEntry(FScaleMatrix(1/GetDPIScale()) * FinalTransform.GetMatrix())
673 Если ( SortElement.RenderBatchArray.Num() > 0 )
675   Вызывает checkSlow( SortElement.RenderBatchArray.Last() )
676   Записывает в RenderBatch значение SortElement.RenderBatchArray.Last()->GetCanvasBatchedElementRenderItem()
680 Если ( RenderBatch == NULL || !RenderBatch->IsMatch(InBatchedElementParameters, InTexture, InBlendMode, InElementType, FinalTransform, GlowInfo) )
683   Вызывает INC_DWORD_STAT(STAT_Canvas_NumBatchesCreated)
685   Записывает в RenderBatch значение new FCanvasBatchedElementRenderItem( InBatchedElementParameters, InTexture, InBlendMode, InElementType, FinalTransform, GlowInfo)
686   Вызывает SortElement.RenderBatchArray.Add(RenderBatch)
688 Возвращает RenderBatch->GetBatchedElements()
```

<a id="sym-1359375"></a>

## FCanvas::AddTileRenderItem

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 692 · function

```
void FCanvas::AddTileRenderItem(float X,float Y,float SizeX,float SizeY,float U,float V,float SizeU,float SizeV,const FMaterialRenderProxy * MaterialRenderProxy,FHitProxyId HitProxyId,bool bFreezeTime,FColor InColor)
```

AST · строки 692–720

```
694 Вызывает SCOPE_CYCLE_COUNTER(STAT_Canvas_AddTileRenderTime)
697 Объявляет — FCanvasSortElement& SortElement = FCanvas::GetSortElement(TopDepthSortKey());
699 Объявляет — FCanvasTileRendererItem* RenderBatch = NULL;
701 Объявляет — const FTransformEntry& TopTransformEntry = TransformStack.Top();
704 Если ( SortElement.RenderBatchArray.Num() > 0 )
706   Вызывает checkSlow( SortElement.RenderBatchArray.Last() )
707   Записывает в RenderBatch значение SortElement.RenderBatchArray.Last()->GetCanvasTileRendererItem()
710 Если ( RenderBatch == NULL || !RenderBatch->IsMatch(MaterialRenderProxy,TopTransformEntry) )
713   Вызывает INC_DWORD_STAT(STAT_Canvas_NumBatchesCreated)
715   Записывает в RenderBatch значение new FCanvasTileRendererItem(FeatureLevel, MaterialRenderProxy,TopTransformEntry,bFreezeTime )
716   Вызывает SortElement.RenderBatchArray.Add(RenderBatch)
719 Вызывает RenderBatch->AddTile( X,Y,SizeX,SizeY,U,V,SizeU,SizeV,HitProxyId,InColor)
```

<a id="sym-1359376"></a>

## FCanvas::AddTriangleRenderItem

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 722 · function

```
void FCanvas::AddTriangleRenderItem(const FCanvasUVTri & Tri,const FMaterialRenderProxy * MaterialRenderProxy,FHitProxyId HitProxyId,bool bFreezeTime)
```

AST · строки 722–750

```
724 Вызывает SCOPE_CYCLE_COUNTER(STAT_Canvas_AddTriangleRenderTime)
727 Объявляет — FCanvasSortElement& SortElement = FCanvas::GetSortElement(TopDepthSortKey());
729 Объявляет — FCanvasTriangleRendererItem* RenderBatch = NULL;
732 Объявляет — const FTransformEntry& TopTransformEntry = TransformStack.Top();
735 Если (SortElement.RenderBatchArray.Num() > 0)
737   Вызывает checkSlow(SortElement.RenderBatchArray.Last())
738   Записывает в RenderBatch значение SortElement.RenderBatchArray.Last()->GetCanvasTriangleRendererItem()
741 Если (RenderBatch == nullptr || !RenderBatch->IsMatch(MaterialRenderProxy, TopTransformEntry))
743   Вызывает INC_DWORD_STAT(STAT_Canvas_NumBatchesCreated)
745   Записывает в RenderBatch значение new FCanvasTriangleRendererItem(FeatureLevel, MaterialRenderProxy, TopTransformEntry, bFreezeTime)
746   Вызывает SortElement.RenderBatchArray.Add(RenderBatch)
749 Вызывает RenderBatch->AddTriangle(Tri, HitProxyId)
```

<a id="sym-1359377"></a>

## FCanvas::~FCanvas

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 752 · function

```
FCanvas::~FCanvas()
```

Передаёт управление ClearBatchesToRender без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 752–755

```
754 Вызывает ClearBatchesToRender()
```

<a id="sym-1359378"></a>

## FCanvas::Flush_RenderThread

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 758 · function

```
void FCanvas::Flush_RenderThread(FRHICommandListImmediate & RHICmdList,bool bForce)
```

AST · строки 758–774

```
760 Если (!(AllowedModes & Allow_Flush) && !bForce)
762   Завершает вызов без значения
766 Если (SortedElements.Num() == 0)
768   Завершает вызов без значения
771 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
772 Вызывает Flush_RenderThread(GraphBuilder, bForce)
773 Вызывает GraphBuilder.Execute()
```

<a id="sym-1359379"></a>

## FCanvas::Flush_RenderThread

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 776 · function

```
void FCanvas::Flush_RenderThread(FRDGBuilder & GraphBuilder,bool bForce)
```

AST с фрагментами · строки 776–864

```
778 Вызывает SCOPE_CYCLE_COUNTER(STAT_Canvas_FlushTime)
780 Если (!(AllowedModes&Allow_Flush) && !bForce)
782   Завершает вызов без значения
786 Вызывает check(RenderTarget)
789 Если (SortedElements.Num() == 0)
791   Завершает вызов без значения
795 Вызывает FEngineFontServices::Get().UpdateCache()
798 Операция — struct FCompareFCanvasSortElement { FORCEINLINE bool operator()(const FCanvasSortElement& A, const FCanvasSortElement& B) const { return B.DepthSortKey < A.DepthSortKey; } }
806 Вызывает SortedElements.Sort(FCompareFCanvasSortElement())
808 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "CanvasFlush")
810 Вызывает GetRendererModule().InitializeSystemTextures(GraphBuilder.RHICmdList)
812 Объявляет — FCanvasRenderContext RenderContext(GraphBuilder, RenderTarget, ViewRect, ScissorRect, bScaledToRenderTarget, SliceIndex);
815 Если (IsUsingInternalTexture())
817   Объявляет — FRDGTextureClearInfo ClearInfo;
818   Если (RenderContext.GetSliceIndex() != -1)
820     Записывает в ClearInfo.FirstSliceIndex значение RenderContext.GetSliceIndex()
821     Записывает в ClearInfo.NumSlices значение 1
823   Вызывает AddClearRenderTargetPass(GraphBuilder, RenderContext.GetRenderTarget(), ClearInfo)
827 Объявляет — FMeshPassProcessorRenderState DrawRenderState;
828 Вызывает DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_Always>::GetRHI())
830 Если (ViewRect.Area() <= 0)
832   Записывает в ViewRect значение FIntRect(FIntPoint::ZeroValue, RenderTarget->GetSizeXY())
836 Цикл — for (int32 Idx = 0; Idx < SortedElements.Num(); Idx++)
838   Объявляет — FCanvasSortElement& SortElement = SortedElements[Idx];
839   Цикл — for (int32 BatchIdx = 0; BatchIdx < SortElement.RenderBatchArray.Num(); BatchIdx++)
841     Объявляет — FCanvasBaseRenderItem* RenderItem = SortElement.RenderBatchArray[BatchIdx];
842     Если (RenderItem)
845       Обновляет bRenderTargetDirty операцией |= с RenderItem->Render_RenderThread(RenderContext, DrawRenderState, this)
846       Если (AllowedModes & Allow_DeleteOnRender)
848         Вызывает RenderContext.DeferredDelete(RenderItem)
852   Если (AllowedModes & Allow_DeleteOnRender)
854     Вызывает SortElement.RenderBatchArray.Empty()
857 Если (AllowedModes & Allow_DeleteOnRender)
860   Вызывает SortedElements.Empty()
861   Вызывает SortedElementLookupMap.Empty()
862   Записывает в LastElementIndex значение INDEX_NONE
```

<a id="sym-1359380"></a>

## FCanvas::Flush_RenderThread::FCompareFCanvasSortElement::operator ()

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 800 · function

```
bool FCanvas::Flush_RenderThread::FCompareFCanvasSortElement::operator ()(const FCanvasSortElement & A,const FCanvasSortElement & B) const
```

Результат определяет оператор < для левого операнда B.DepthSortKey и правого операнда A.DepthSortKey.

AST · строки 800–803

```
802 Возвращает B.DepthSortKey < A.DepthSortKey
```

<a id="sym-1359381"></a>

## FCanvas::Flush_GameThread

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 866 · function

```
void FCanvas::Flush_GameThread(bool bForce)
```

AST с фрагментами · строки 866–951

```
868 Вызывает SCOPE_CYCLE_COUNTER(STAT_Canvas_FlushTime)
870 Если ( !(AllowedModes&Allow_Flush) && !bForce )
872   Завершает вызов без значения
876 Вызывает check(RenderTarget)
878 Если (!(AllowedModes & Allow_DeleteOnRender))
880   Вызывает ensureMsgf(false, TEXT("Flush_GameThread requires Allow_DeleteOnRender flag to be set."))
884 Если (SortedElements.Num() == 0)
886   Завершает вызов без значения
890 Если (FEngineFontServices::IsInitialized())
892   Вызывает FEngineFontServices::Get().UpdateCache()
896 Операция — struct FCompareFCanvasSortElement { FORCEINLINE bool operator()( const FCanvasSortElement& A, const FCanvasSortElement& B ) const { return B.DepthSortKey < A.DepthSortKey; } }
904 Вызывает SortedElements.Sort(FCompareFCanvasSortElement())
907 Если (SortedElements.Num() > 0 && !GUsingNullRHI)
909   Объявляет — FCanvasRenderThreadScope RenderThreadScope(*this);
912   Цикл — for( int32 Idx=0; Idx < SortedElements.Num(); Idx++ )
914     Объявляет — FCanvasSortElement& SortElement = SortedElements[Idx];
915     Цикл — for( int32 BatchIdx=0; BatchIdx < SortElement.RenderBatchArray.Num(); BatchIdx++ )
917       Объявляет — FCanvasBaseRenderItem* RenderItem = SortElement.RenderBatchArray[BatchIdx];
918       Если ( RenderItem )
921         Обновляет bRenderTargetDirty операцией |= с RenderItem->Render_GameThread(this, RenderThreadScope)
923         Вызывает RenderThreadScope.DeferredDelete(RenderItem)
926     Вызывает SortElement.RenderBatchArray.Empty()
929 Иначе
932   Цикл — for (int32 Idx = 0; Idx < SortedElements.Num(); Idx++)
934     Объявляет — FCanvasSortElement& SortElement = SortedElements[Idx];
935     Цикл — for (int32 BatchIdx = 0; BatchIdx < SortElement.RenderBatchArray.Num(); BatchIdx++)
937       Объявляет — FCanvasBaseRenderItem* RenderItem = SortElement.RenderBatchArray[BatchIdx];
938       Если (RenderItem)
940         Операция — delete RenderItem
943     Вызывает SortElement.RenderBatchArray.Empty()
948 Вызывает SortedElements.Empty()
949 Вызывает SortedElementLookupMap.Empty()
950 Записывает в LastElementIndex значение INDEX_NONE
```

<a id="sym-1359382"></a>

## FCanvas::Flush_GameThread::FCompareFCanvasSortElement::operator ()

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 898 · function

```
bool FCanvas::Flush_GameThread::FCompareFCanvasSortElement::operator ()(const FCanvasSortElement & A,const FCanvasSortElement & B) const
```

Результат определяет оператор < для левого операнда B.DepthSortKey и правого операнда A.DepthSortKey.

AST · строки 898–901

```
900 Возвращает B.DepthSortKey < A.DepthSortKey
```

<a id="sym-1359383"></a>

## FCanvas::PushRelativeTransform

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 953 · function

```
void FCanvas::PushRelativeTransform(const FMatrix & Transform)
```

AST с фрагментами · строки 953–969

```
955 Объявляет — int32 PreviousTopIndex = TransformStack.Num() - 1;
956 Ветка препроцессора — #if 0
957   Объявляет — static bool DEBUG_NoRotation=1;
958   Если ( DEBUG_NoRotation )
960     Объявляет — FMatrix TransformNoRotation(FMatrix::Identity);
961     Вызывает TransformNoRotation.SetOrigin(Transform.GetOrigin())
962     Вызывает TransformStack.AddItem( FTransformEntry(TransformNoRotation * TransformStack(PreviousTopIndex).GetMatrix()) )
964   Фрагмент с неоднозначным синтаксисом — else
967 Вызывает TransformStack.Add( FTransformEntry(Transform * TransformStack[PreviousTopIndex].GetMatrix()) )
```

<a id="sym-1359384"></a>

## FCanvas::PushAbsoluteTransform

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 971 · function

```
void FCanvas::PushAbsoluteTransform(const FMatrix & Transform)
```

AST · строки 971–981

```
973 Если (TransformStack.Num()>0)
975   Вызывает TransformStack.Add(FTransformEntry(Transform * TransformStack[0].GetMatrix()))
977 Иначе
979   Вызывает TransformStack.Add(FTransformEntry(Transform))
```

<a id="sym-1359385"></a>

## FCanvas::PopTransform

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 983 · function

```
void FCanvas::PopTransform()
```

Передаёт управление TransformStack.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 983–986

```
985 Вызывает TransformStack.Pop()
```

<a id="sym-1359386"></a>

## FCanvas::SetHitProxy

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 988 · function

```
void FCanvas::SetHitProxy(HHitProxy * HitProxy)
```

AST · строки 988–998

```
991 Записывает в CurrentHitProxy значение HitProxy
993 Если (HitProxyConsumer && HitProxy)
996   Вызывает HitProxyConsumer->AddHitProxy(HitProxy)
```

<a id="sym-1359387"></a>

## FCanvas::HasBatchesToRender

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1000 · function

```
bool FCanvas::HasBatchesToRender() const
```

AST · строки 1000–1014

```
1002 Цикл — for( int32 Idx=0; Idx < SortedElements.Num(); Idx++ )
1004   Объявляет — const FCanvasSortElement& SortElement = SortedElements[Idx];
1005   Цикл — for( int32 BatchIdx=0; BatchIdx < SortElement.RenderBatchArray.Num(); BatchIdx++ )
1007     Если ( SortElement.RenderBatchArray[BatchIdx] )
1009       Возвращает true
1013 Возвращает false
```

<a id="sym-1359388"></a>

## FCanvas::ClearBatchesToRender

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1016 · function

```
void FCanvas::ClearBatchesToRender()
```

AST · строки 1016–1031

```
1019 Перебор — for (FCanvasSortElement& SortElement : SortedElements)
1021   Перебор — for (FCanvasBaseRenderItem* RenderItem : SortElement.RenderBatchArray)
1023     Операция — delete RenderItem
1028 Вызывает SortedElements.Empty()
1029 Вызывает SortedElementLookupMap.Empty()
1030 Записывает в LastElementIndex значение INDEX_NONE
```

<a id="sym-1359389"></a>

## FCanvas::CopyTransformStack

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1033 · function

```
void FCanvas::CopyTransformStack(const FCanvas & Copy)
```

Выполняет присваивание TransformStack из Copy.TransformStack. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1033–1036

```
1035 Записывает в TransformStack значение Copy.TransformStack
```

<a id="sym-1359390"></a>

## FCanvas::SetRenderTarget_GameThread

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1038 · function

```
void FCanvas::SetRenderTarget_GameThread(FRenderTarget * NewRenderTarget)
```

AST · строки 1038–1050

```
1040 Если ( RenderTarget != NewRenderTarget )
1043   Если ( RenderTarget )
1045     Вызывает Flush_GameThread()
1048   Записывает в RenderTarget значение NewRenderTarget
```

<a id="sym-1359391"></a>

## FCanvas::SetRenderTargetRect

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1052 · function

```
void FCanvas::SetRenderTargetRect(const FIntRect & InViewRect)
```

Выполняет присваивание ViewRect из InViewRect. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1052–1055

```
1054 Записывает в ViewRect значение InViewRect
```

<a id="sym-1359392"></a>

## FCanvas::SetRenderTargetScissorRect

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1057 · function

```
void FCanvas::SetRenderTargetScissorRect(const FIntRect & InScissorRect)
```

Выполняет присваивание ScissorRect из InScissorRect. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1057–1060

```
1059 Записывает в ScissorRect значение InScissorRect
```

<a id="sym-1359393"></a>

## FCanvas::Clear

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1062 · function

```
void FCanvas::Clear(const FLinearColor & ClearColor)
```

AST · строки 1062–1096

```
1064 Объявляет — FRenderTarget* CanvasRenderTarget = GetRenderTarget();
1065 Вызывает ENQUEUE_RENDER_COMMAND(ClearCommand)( [ClearColor, CanvasRenderTarget, SliceIndex=SliceIndex](FRHICommandList& RHICmdList) { SCOPED_DRAW_EVENT(RHICmdList, CanvasClear); if (CanvasRenderTarget) { // possibility for the RTT to be null for nullrhi. In that case we do nothing. if (CanvasRenderTarget->GetRenderTargetTexture() && CanvasRenderTarget->GetRenderTargetTexture()->GetClearBinding() == FClearValueBinding(ClearColor)) { // do fast clear FRHIRenderPassInfo RPInfo(CanvasRenderTarget->GetRenderTargetTexture(), ERenderTargetActions::Clear_Store, nullptr, /*MipIndex*/0, SliceIndex); RHICmdList.Transition(FRHITransitionInfo(CanvasRenderTarget->GetRenderTargetTexture(), ERHIAccess::Unknown, ERHIAccess::RTV)); RHICmdList.BeginRenderPass(RPInfo, TEXT("ClearCanvas")); RHICmdList.EndRenderPass(); } else if(CanvasRenderTarget->GetRenderTargetTexture()) { FRHIRenderPassInfo RPInfo(CanvasRenderTarget->GetRenderTargetTexture(), ERenderTargetActions::DontLoad_Store, nullptr, /*MipIndex*/0, SliceIndex); RHICmdList.Transition(FRHITransitionInfo(CanvasRenderTarget->GetRenderTargetTexture(), ERHIAccess::Unknown, ERHIAccess::RTV)); RHICmdList.BeginRenderPass(RPInfo, TEXT("ClearCanvas")); RHICmdList.SetViewport(0, 0, 0.0f, CanvasRenderTarget->GetSizeXY().X, CanvasRenderTarget->GetSizeXY().Y, 1.0f); DrawClearQuad(RHICmdList, ClearColor); RHICmdList.EndRenderPass(); } } else { ensureMsgf(0, TEXT("What is the current render target here?")); //RHICmdList.ClearColorTexture(CanvasRenderTarget->GetRenderTargetTexture(), ClearColor, FIntRect()); } })
```

<a id="sym-1359394"></a>

## FCanvas::Clear::__anon099a92930702

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1067 · function

```
FCanvas::Clear::__anon099a92930702(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1067–1095

```
1066 Захват лямбды — [ClearColor, CanvasRenderTarget, SliceIndex=SliceIndex]
1068 Вызывает SCOPED_DRAW_EVENT(RHICmdList, CanvasClear)
1069 Если (CanvasRenderTarget)
1072   Если (CanvasRenderTarget->GetRenderTargetTexture() && CanvasRenderTarget->GetRenderTargetTexture()->GetClearBinding() == FClearValueBinding(ClearColor))
1075     Объявляет — FRHIRenderPassInfo RPInfo(CanvasRenderTarget->GetRenderTargetTexture(), ERenderTargetActions::Clear_Store, nullptr, /*MipIndex*/0, SliceIndex);
1076     Вызывает RHICmdList.Transition(FRHITransitionInfo(CanvasRenderTarget->GetRenderTargetTexture(), ERHIAccess::Unknown, ERHIAccess::RTV))
1077     Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("ClearCanvas"))
1078     Вызывает RHICmdList.EndRenderPass()
1080   Иначе
1080     Если (CanvasRenderTarget->GetRenderTargetTexture())
1082       Объявляет — FRHIRenderPassInfo RPInfo(CanvasRenderTarget->GetRenderTargetTexture(), ERenderTargetActions::DontLoad_Store, nullptr, /*MipIndex*/0, SliceIndex);
1083       Вызывает RHICmdList.Transition(FRHITransitionInfo(CanvasRenderTarget->GetRenderTargetTexture(), ERHIAccess::Unknown, ERHIAccess::RTV))
1084       Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("ClearCanvas"))
1085       Вызывает RHICmdList.SetViewport(0, 0, 0.0f, CanvasRenderTarget->GetSizeXY().X, CanvasRenderTarget->GetSizeXY().Y, 1.0f)
1086       Вызывает DrawClearQuad(RHICmdList, ClearColor)
1087       Вызывает RHICmdList.EndRenderPass()
1090 Иначе
1092   Вызывает ensureMsgf(0, TEXT("What is the current render target here?"))
```

<a id="sym-1359395"></a>

## FCanvas::DrawTile

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1098 · function

```
void FCanvas::DrawTile(double X,double Y,double SizeX,double SizeY,float U,float V,float SizeU,float SizeV,const FLinearColor & Color,const FTexture * Texture,bool AlphaBlend)
```

AST · строки 1098–1115

```
1100 Объявляет — ESimpleElementBlendMode BlendMode = SE_BLEND_Opaque;
1101 Если (AlphaBlend)
1103   Если (bUseInternalTexture)
1105     Записывает в BlendMode значение SE_BLEND_TranslucentAlphaOnlyWriteAlpha
1107   Иначе
1110     Записывает в BlendMode значение (bWriteDestinationAlpha ? SE_BLEND_AlphaBlend : SE_BLEND_Translucent)
1114 Вызывает DrawTile(X, Y, SizeX, SizeY, U, V, SizeU, SizeV, Color, Texture, BlendMode)
```

<a id="sym-1359396"></a>

## FCanvas::DrawTile

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1117 · function

```
void FCanvas::DrawTile(double X,double Y,double SizeX,double SizeY,float U,float V,float SizeU,float SizeV,const FLinearColor & Color,const FTexture * Texture,ESimpleElementBlendMode BlendMode)
```

AST · строки 1117–1124

```
1119 Вызывает SCOPE_CYCLE_COUNTER(STAT_Canvas_DrawTextureTileTime)
1121 Объявляет — FCanvasTileItem TileItem(FVector2D(X, Y), Texture ? Texture : GWhiteTexture, FVector2D(SizeX, SizeY), FVector2D(U, V), FVector2D(SizeU, SizeV), Color);
1122 Записывает в TileItem.BlendMode значение BlendMode
1123 Вызывает DrawItem(TileItem)
```

<a id="sym-1359397"></a>

## FCanvas::DrawShadowedString

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1126 · function

```
int32 FCanvas::DrawShadowedString(double StartX,double StartY,FStringView Text,const UFont * Font,const FLinearColor & Color,const FLinearColor & ShadowColor)
```

AST · строки 1126–1142

```
1128 Объявляет — const float Z = 1.0f;
1129 Объявляет — FCanvasTextStringViewItem TextItem( FVector2D( StartX, StartY ), Text, Font, Color);
1131 Если (Font && Font->ImportOptions.bUseDistanceFieldAlpha)
1133   Записывает в TextItem.BlendMode значение SE_BLEND_MaskedDistanceFieldShadowed
1135 Иначе
1137   Вызывает TextItem.EnableShadow( ShadowColor )
1140 Вызывает DrawItem( TextItem )
1141 Возвращает TextItem.DrawnSize.Y
```

<a id="sym-1359398"></a>

## FCanvas::DrawNGon

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1144 · function

```
void FCanvas::DrawNGon(const FVector2D & Center,const FColor & Color,int32 NumSides,float Radius)
```

AST · строки 1144–1148

```
1146 Объявляет — FCanvasNGonItem NGonItem(Center, FVector2D(Radius, Radius), FMath::Clamp(NumSides, 3, 255), Color);
1147 Вызывает DrawItem(NGonItem)
```

<a id="sym-1359399"></a>

## FCanvas::DrawShadowedText

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1150 · function

```
int32 FCanvas::DrawShadowedText(double StartX,double StartY,const FText & Text,const UFont * Font,const FLinearColor & Color,const FLinearColor & ShadowColor)
```

AST · строки 1150–1166

```
1152 Объявляет — const float Z = 1.0f;
1153 Объявляет — FCanvasTextItem TextItem( FVector2D( StartX, StartY ), Text, Font, Color );
1155 Если (Font && Font->ImportOptions.bUseDistanceFieldAlpha)
1157   Записывает в TextItem.BlendMode значение SE_BLEND_MaskedDistanceFieldShadowed
1159 Иначе
1161   Вызывает TextItem.EnableShadow( ShadowColor )
1164 Вызывает DrawItem( TextItem )
1165 Возвращает TextItem.DrawnSize.Y
```

<a id="sym-1359400"></a>

## FCanvas::WrapString

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1168 · function

```
void FCanvas::WrapString(FTextSizingParameters & Parameters,const float InCurX,FStringView Text,TArray<FWrappedStringElement> & out_Lines,FCanvasWordWrapper::FWrappedLineData * const OutWrappedLineData)
```

AST · строки 1168–1175

```
1170 Если (!WordWrapper.IsValid())
1172   Записывает в WordWrapper значение MakeShareable(new FCanvasWordWrapper())
1174 Вызывает UCanvas::WrapString( *WordWrapper, Parameters, InCurX, Text, out_Lines, OutWrappedLineData)
```

<a id="sym-1359401"></a>

## StringSize

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1177 · function

```
void StringSize(const UFont * Font,int32 & XL,int32 & YL,FStringView Text)
```

AST · строки 1177–1184

```
1180 Объявляет — FTextSizingParameters Parameters(Font,1.f,1.f);
1181 Вызывает UCanvas::CanvasStringSize(Parameters, Text)
1182 Записывает в XL значение FMath::TruncToInt(Parameters.DrawXL)
1183 Записывает в YL значение FMath::TruncToInt(Parameters.DrawYL)
```

<a id="sym-1359402"></a>

## UCanvas::MeasureStringInternal

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1186 · function

```
void UCanvas::MeasureStringInternal(FTextSizingParameters & Parameters,FStringView Text,const int32 StopAfterHorizontalOffset,const ELastCharacterIndexFormat CharIndexFormat,int32 & OutLastCharacterIndex)
```

AST · строки 1186–1290

```
1189 Записывает в OutLastCharacterIndex значение INDEX_NONE
1191 Записывает в Parameters.DrawXL значение 0.f
1192 Записывает в Parameters.DrawYL значение 0.f
1194 Если (Parameters.DrawFont)
1198   Объявляет — const float ScaleX = Parameters.Scaling.X;
1199   Объявляет — const float ScaleY = Parameters.Scaling.Y;
1201   Объявляет — const float UserCharSpacingX = Parameters.SpacingAdjust.X * ScaleX;
1202   Объявляет — const float UserCharSpacingY = Parameters.SpacingAdjust.Y * ScaleY;
1204   Объявляет — const float MaxCharHeight = Parameters.DrawFont->GetMaxCharHeight() * ScaleY;
1206   Объявляет — const float AdvanceHeight = MaxCharHeight + UserCharSpacingY;
1208   Объявляет — FVector2f MaxSize(ForceInitToZero);
1209   Объявляет — FVector2f CurrentSize(ForceInitToZero);
1211   Объявляет — const TCHAR* const BeginPos = Text.GetData();
1212   Объявляет — const TCHAR* const EndPos = BeginPos + Text.Len();
1213   Объявляет — const TCHAR* CurrentPos = BeginPos;
1214   Объявляет — const TCHAR* PrevPos = nullptr;
1215   Цикл — for (; CurrentPos < EndPos && *CurrentPos; ++CurrentPos)
1217     Объявляет — const TCHAR Ch = *CurrentPos;
1219     Если (FChar::IsLinebreak(Ch))
1221       Записывает в CurrentSize.X значение 0.f
1222       Обновляет CurrentSize.Y операцией += с AdvanceHeight
1223       Записывает в PrevPos значение nullptr
1224       Переходит к следующей итерации — continue;
1227     Объявляет — float CharWidth, CharHeight;
1228     Вызывает Parameters.DrawFont->GetCharSize(Ch, CharWidth, CharHeight)
1229     Обновляет CharWidth операцией *= с ScaleX
1230     Обновляет CharHeight операцией *= с ScaleY
1232     Объявляет — float CharKerning = 0.f;
1233     Если (PrevPos)
1235       Записывает в CharKerning значение Parameters.DrawFont->GetCharKerning(*PrevPos, Ch) * ScaleX
1238     Объявляет — const float AdvanceWidth = CharWidth + CharKerning + UserCharSpacingX;
1240     Обновляет CurrentSize.X операцией += с AdvanceWidth
1241     Записывает в MaxSize.X значение FMath::Max(MaxSize.X, CurrentSize.X)
1242     Записывает в MaxSize.Y значение FMath::Max(MaxSize.Y, CurrentSize.Y + CharHeight + UserCharSpacingY)
1245     Если (StopAfterHorizontalOffset != INDEX_NONE)
1247       Если (CharIndexFormat == ELastCharacterIndexFormat::CharacterAtOffset)
1250         Объявляет — const float CharHorizontalOffset = Parameters.DrawFont->GetCharHorizontalOffset(Ch) * ScaleX;
1251         Объявляет — const float TotalCharWidth = AdvanceWidth + CharHorizontalOffset;
1252         Если (StopAfterHorizontalOffset < CurrentSize.X - TotalCharWidth / 2)
1255           Выходит из ближайшего цикла или switch — break;
1258       Иначе
1258         Если (CharIndexFormat == ELastCharacterIndexFormat::LastWholeCharacterBeforeOffset)
1260           Если (StopAfterHorizontalOffset < CurrentSize.X)
1262             Операция — --CurrentPos
1264             Выходит из ближайшего цикла или switch — break;
1269     Записывает в PrevPos значение CurrentPos
1272   Записывает в Parameters.DrawXL значение MaxSize.X
1273   Записывает в Parameters.DrawYL значение MaxSize.Y
1275   Если (CharIndexFormat == ELastCharacterIndexFormat::LastWholeCharacterBeforeOffset)
1278     Если (CurrentPos < BeginPos)
1280       Записывает в CurrentPos значение BeginPos
1282     Иначе
1282       Если (CurrentPos >= EndPos)
1284         Записывает в CurrentPos значение EndPos - 1
1288   Записывает в OutLastCharacterIndex значение CurrentPos - BeginPos
```

<a id="sym-1359403"></a>

## UCanvas::MeasureStringInternal

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1292 · function

```
void UCanvas::MeasureStringInternal(FTextSizingParameters & Parameters,const TCHAR * const Text,const int32 TextLength,const int32 StopAfterHorizontalOffset,const ELastCharacterIndexFormat CharIndexFormat,int32 & OutLastCharacterIndex)
```

AST · строки 1292–1295

```
1294 Вызывает MeasureStringInternal(Parameters, MakeStringView(Text, TextLength), StopAfterHorizontalOffset, CharIndexFormat, OutLastCharacterIndex)
```

<a id="sym-1359404"></a>

## UCanvas::CanvasStringSize

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1297 · function

```
void UCanvas::CanvasStringSize(FTextSizingParameters & Parameters,FStringView Text)
```

AST · строки 1297–1301

```
1299 Объявляет — int32 Unused;
1300 Вызывает MeasureStringInternal(Parameters, Text, 0, ELastCharacterIndexFormat::Unused, Unused)
```

<a id="sym-1359405"></a>

## UCanvas::WrapString

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1303 · function

```
void UCanvas::WrapString(FCanvasWordWrapper & Wrapper,FTextSizingParameters & Parameters,const float InCurX,FStringView Text,TArray<FWrappedStringElement> & out_Lines,FCanvasWordWrapper::FWrappedLineData * const OutWrappedLineData)
```

AST · строки 1303–1313

```
1305 Если (Parameters.DrawFont)
1307   Вызывает Wrapper.Execute(Text, Parameters, out_Lines, OutWrappedLineData)
1309 Иначе
1311   Вызывает UE_LOGF(LogCanvas, Warning, "UCanvas::WrapString() called with a NULL Font!")
```

<a id="sym-1359406"></a>

## UCanvas::WrapString

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1315 · function

```
void UCanvas::WrapString(FTextSizingParameters & Parameters,const float InCurX,FStringView Text,TArray<FWrappedStringElement> & out_Lines,FCanvasWordWrapper::FWrappedLineData * const OutWrappedLineData)
```

Передаёт управление Canvas->WrapString с аргументами Parameters, InCurX, Text, out_Lines, OutWrappedLineData. Сам вызов записан как отдельная инструкция.

AST · строки 1315–1318

```
1317 Вызывает Canvas->WrapString(Parameters, InCurX, Text, out_Lines, OutWrappedLineData)
```

<a id="sym-1359407"></a>

## UCanvas::UCanvas

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1324 · function

```
UCanvas::UCanvas(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1324–1369

```
1325 Инициализирует — : Super(ObjectInitializer)
1328 Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinder<UTexture2D> WhiteSquareTexture; ConstructorHelpers::FObjectFinder<UPackage> WhiteSquareTextureP; ConstructorHelpers::FObjectFinder<UTexture2D> GradientTexture0; ConstructorHelpers::FObjectFinder<UPackage> GradientTexture0P; FConstructorStatics() : WhiteSquareTexture(TEXT("/Engine/EngineResources/WhiteSquareTexture")) , WhiteSquareTextureP(TEXT("/Engine/EngineResources/WhiteSquareTexture.")) , GradientTexture0(TEXT("/Engine/EngineResources/GradientTexture0")) , GradientTexture0P(TEXT("/Engine/EngineResources/GradientTexture0.")) { } }
1342 Объявляет — static FConstructorStatics ConstructorStatics;
1344 Записывает в DrawColor значение FColor(127, 127, 127, 255)
1345 Записывает в ColorModulate значение FPlane(1.0f, 1.0f, 1.0f, 1.0f)
1347 Записывает в DefaultTexture значение ConstructorStatics.WhiteSquareTexture.Object
1348 Записывает в GradientTexture0 значение ConstructorStatics.GradientTexture0.Object
1349 Записывает в HmdOrientation значение FQuat::Identity
1350 Записывает в ViewProjectionMatrix значение FMatrix::Identity
1352 Записывает в UnsafeSizeX значение 0
1353 Записывает в UnsafeSizeY значение 0
1354 Записывает в SafeZonePadX значение 0
1355 Записывает в SafeZonePadY значение 0
1356 Записывает в SafeZonePadEX значение 0
1357 Записывает в SafeZonePadEY значение 0
1358 Записывает в CachedDisplayWidth значение 0
1359 Записывает в CachedDisplayHeight значение 0
1361 Записывает в SceneView значение nullptr
1362 Записывает в Canvas значение nullptr
1366 Вызывает UpdateSafeZoneData()
1368 Вызывает FCoreDelegates::OnSafeFrameChangedEvent.AddUObject(this, &UCanvas::UpdateSafeZoneData)
```

<a id="sym-1359408"></a>

## UCanvas::UCanvas::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1334 · function

```
UCanvas::UCanvas::FConstructorStatics::FConstructorStatics()
```

AST · строки 1334–1340

```
1335 Инициализирует — : WhiteSquareTexture(TEXT("/Engine/EngineResources/WhiteSquareTexture")) , WhiteSquareTextureP(TEXT("/Engine/EngineResources/WhiteSquareTexture.")) , GradientTexture0(TEXT("/Engine/EngineResources/GradientTexture0")) , GradientTexture0P(TEXT("/Engine/EngineResources/GradientTexture0."))
1339 Пустое тело функции.
```

<a id="sym-1359409"></a>

## UCanvas::Init

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1371 · function

```
void UCanvas::Init(int32 InSizeX,int32 InSizeY,FSceneView * InSceneView,FCanvas * InCanvas)
```

AST · строки 1371–1382

```
1373 Записывает в HmdOrientation значение FQuat::Identity
1374 Записывает в SizeX значение InSizeX
1375 Записывает в SizeY значение InSizeY
1376 Записывает в UnsafeSizeX значение SizeX
1377 Записывает в UnsafeSizeY значение SizeY
1378 Записывает в SceneView значение InSceneView
1379 Записывает в Canvas значение InCanvas
1381 Вызывает Update()
```

<a id="sym-1359410"></a>

## UCanvas::BeginDestroy

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1385 · function

```
void UCanvas::BeginDestroy()
```

AST · строки 1385–1389

```
1387 Вызывает Super::BeginDestroy()
1388 Вызывает FCoreDelegates::OnSafeFrameChangedEvent.RemoveAll(this)
```

<a id="sym-1359411"></a>

## UCanvas::ApplySafeZoneTransform

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1392 · function

```
void UCanvas::ApplySafeZoneTransform()
```

AST · строки 1392–1463

```
1397 Если (SafeZonePadX == 0 && SafeZonePadY == 0 && SafeZonePadEX == 0 && SafeZonePadEY == 0)
1399   Завершает вызов без значения
1409 Объявляет — int32 ViewOrigX = 0;
1410 Объявляет — int32 ViewOrigY = 0;
1412 Объявляет — int32 ViewMaxX = SizeX;
1413 Объявляет — int32 ViewMaxY = SizeY;
1416 Если (SceneView)
1418   Записывает в ViewOrigX значение SceneView->UnscaledViewRect.Min.X
1419   Записывает в ViewOrigY значение SceneView->UnscaledViewRect.Min.Y
1421   Записывает в ViewMaxX значение SceneView->UnscaledViewRect.Max.X
1422   Записывает в ViewMaxY значение SceneView->UnscaledViewRect.Max.Y
1426 Объявляет — int32 AbsOrgX = OrgX + ViewOrigX;
1427 Объявляет — int32 AbsOrgY = OrgY + ViewOrigY;
1430 Объявляет — int32 OrgXPad = AbsOrgX >= SafeZonePadX ? 0 : SafeZonePadX - AbsOrgX;
1431 Объявляет — int32 OrgYPad = AbsOrgY >= SafeZonePadY ? 0 : SafeZonePadY - AbsOrgY;
1434 Объявляет — int32 AbsMaxX = AbsOrgX + SizeX;
1435 Объявляет — int32 AbsMaxY = AbsOrgY + SizeY;
1438 Объявляет — int32 DistToXBorder = CachedDisplayWidth - AbsMaxX;
1439 Объявляет — int32 DistToYBorder = CachedDisplayHeight - AbsMaxY;
1442 Объявляет — int32 SizeXPad = AbsMaxX <= CachedDisplayWidth - SafeZonePadEX ? 0 : SafeZonePadEX - DistToXBorder;
1443 Объявляет — int32 SizeYPad = AbsMaxY <= CachedDisplayHeight - SafeZonePadEY ? 0 : SafeZonePadEY - DistToYBorder;
1445 Объявляет — int32 OrigClipOffsetX = SizeX - ClipX;
1446 Объявляет — int32 OrigClipOffsetY = SizeY - ClipY;
1449 Записывает в UnsafeSizeX значение SizeX
1450 Записывает в UnsafeSizeY значение SizeY
1453 Записывает в SizeX значение SizeX - SizeXPad - OrgXPad
1454 Записывает в SizeY значение SizeY - SizeYPad - OrgYPad
1457 Записывает в ClipX значение SizeX - OrigClipOffsetX
1458 Записывает в ClipY значение SizeY - OrigClipOffsetY
1462 Вызывает Canvas->PushRelativeTransform(FTranslationMatrix(FVector(OrgXPad, OrgYPad, 0)))
```

<a id="sym-1359412"></a>

## UCanvas::PopSafeZoneTransform

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1465 · function

```
void UCanvas::PopSafeZoneTransform()
```

AST · строки 1465–1486

```
1470 Если (SafeZonePadX == 0 && SafeZonePadY == 0)
1472   Завершает вызов без значения
1475 Вызывает Canvas->PopTransform()
1478 Объявляет — int32 OrigClipOffsetX = SizeX - ClipX;
1479 Объявляет — int32 OrigClipOffsetY = SizeY - ClipY;
1481 Записывает в SizeX значение UnsafeSizeX
1482 Записывает в SizeY значение UnsafeSizeY
1484 Записывает в ClipX значение SizeX - OrigClipOffsetX
1485 Записывает в ClipY значение SizeY - OrigClipOffsetY
```

<a id="sym-1359413"></a>

## UCanvas::UpdateSafeZoneData

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1488 · function

```
void UCanvas::UpdateSafeZoneData()
```

AST · строки 1488–1534

```
1490 Если (GEngine && GEngine->IsStereoscopic3D())
1492   Объявляет — FVector2D SafeRegionPercentage = GEngine->StereoRenderingDevice->GetTextSafeRegionBounds();
1494   Записывает в CachedDisplayWidth значение UnsafeSizeX
1495   Записывает в CachedDisplayHeight значение UnsafeSizeY
1497   Записывает в SafeZonePadX значение (CachedDisplayWidth - (CachedDisplayWidth * SafeRegionPercentage.X))/2.f
1498   Записывает в SafeZonePadY значение (CachedDisplayHeight - (CachedDisplayHeight * SafeRegionPercentage.Y))/2.f
1499   Записывает в SafeZonePadEX значение SafeZonePadX
1500   Записывает в SafeZonePadEY значение SafeZonePadY
1502 Иначе
1502   Если (FSlateApplication::IsInitialized())
1504     Объявляет — FDisplayMetrics DisplayMetrics;
1505     Вызывает FSlateApplication::Get().GetDisplayMetrics(DisplayMetrics)
1506     Записывает в CachedDisplayWidth значение DisplayMetrics.PrimaryDisplayWidth
1507     Записывает в CachedDisplayHeight значение DisplayMetrics.PrimaryDisplayHeight
1509     Ветка препроцессора — #if PLATFORM_DESKTOP
1510       Объявляет — TSharedPtr<SWindow> Window = FSlateApplication::Get().GetActiveTopLevelWindow();
1511       Если (Window.IsValid())
1513         Объявляет — FVector2D WindowSize = Window->GetClientSizeInScreen();
1514         Если (ISlateViewport* SlateViewport = Window->GetViewport().Get())
1516           Записывает в WindowSize значение SlateViewport->GetSize()
1519         Записывает в CachedDisplayWidth значение WindowSize.X
1520         Записывает в CachedDisplayHeight значение WindowSize.Y
1524     Объявляет — const FVector2D EffectiveScreenSize = FVector2D(CachedDisplayWidth, CachedDisplayHeight);
1525     Объявляет — FMargin SafeZone;
1526     Вызывает FSlateApplication::Get().GetSafeZoneSize(/*out*/ SafeZone, EffectiveScreenSize)
1528     Записывает в SafeZonePadX значение FMath::CeilToInt(SafeZone.Left)
1529     Записывает в SafeZonePadY значение FMath::CeilToInt(SafeZone.Top)
1530     Записывает в SafeZonePadEX значение FMath::CeilToInt(SafeZone.Right)
1531     Записывает в SafeZonePadEY значение FMath::CeilToInt(SafeZone.Bottom)
```

<a id="sym-1359414"></a>

## UCanvas::UpdateAllCanvasSafeZoneData

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1536 · function

```
void UCanvas::UpdateAllCanvasSafeZoneData()
```

AST · строки 1536–1542

```
1538 Цикл — for (TObjectIterator<UCanvas> It; It; ++It)
1540   Вызывает It->UpdateSafeZoneData()
```

<a id="sym-1359415"></a>

## UCanvas::Update

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1544 · function

```
void UCanvas::Update()
```

AST · строки 1544–1560

```
1547 Вызывает Reset()
1550 Записывает в ClipX значение SizeX
1551 Записывает в ClipY значение SizeY
1553 Если (Canvas)
1555   Обновляет ClipX операцией /= с Canvas->GetDPIScale()
1556   Обновляет ClipY операцией /= с Canvas->GetDPIScale()
1558   Вызывает Canvas->SetParentCanvasSize(FIntPoint(SizeX, SizeY))
```

<a id="sym-1359416"></a>

## UCanvas::SetLinearDrawColor

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1567 · function

```
void UCanvas::SetLinearDrawColor(FLinearColor InColor,float OpacityOverride)
```

AST · строки 1567–1575

```
1569 Записывает в DrawColor значение InColor.ToFColor(true)
1571 Если ( OpacityOverride != -1 )
1573   Записывает в DrawColor.A значение FMath::Clamp(FMath::TruncToInt(OpacityOverride * 255.0f),0,255)
```

<a id="sym-1359417"></a>

## UCanvas::SetDrawColor

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1577 · function

```
void UCanvas::SetDrawColor(uint8 R,uint8 G,uint8 B,uint8 A)
```

AST · строки 1577–1583

```
1579 Записывает в DrawColor.R значение R
1580 Записывает в DrawColor.G значение G
1581 Записывает в DrawColor.B значение B
1582 Записывает в DrawColor.A значение A
```

<a id="sym-1359418"></a>

## UCanvas::SetDrawColor

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1585 · function

```
void UCanvas::SetDrawColor(FColor const & C)
```

Выполняет присваивание DrawColor из C. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1585–1588

```
1587 Записывает в DrawColor значение C
```

<a id="sym-1359419"></a>

## FCanvas::BlendToSimpleElementBlend

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1597 · function

```
ESimpleElementBlendMode FCanvas::BlendToSimpleElementBlend(EBlendMode BlendMode)
```

AST · строки 1597–1617

```
1599 Выбор ветви — switch (BlendMode)
1601   Ветка BLEND_Opaque
1602     Возвращает SE_BLEND_Opaque
1603   Ветка BLEND_Masked
1604     Возвращает SE_BLEND_Masked
1605   Ветка BLEND_Additive
1606     Возвращает SE_BLEND_Additive
1607   Ветка BLEND_Modulate
1608     Возвращает SE_BLEND_Modulate
1609   Ветка BLEND_AlphaComposite
1610     Возвращает SE_BLEND_AlphaComposite
1611   Ветка BLEND_AlphaHoldout
1612     Возвращает SE_BLEND_AlphaHoldout
1613   Ветка BLEND_Translucent
1614   Ветка default
1615     Возвращает SE_BLEND_AlphaBlend
1616 Операция — ;
```

<a id="sym-1359420"></a>

## UCanvas::DrawTile

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1620 · function

```
void UCanvas::DrawTile(UTexture * Tex,float X,float Y,float XL,float YL,float U,float V,float UL,float VL,EBlendMode BlendMode)
```

AST · строки 1620–1648

```
1622 Если ( !Tex )
1624   Завершает вызов без значения
1626 Объявляет — float MyClipX = OrgX + ClipX;
1627 Объявляет — float MyClipY = OrgY + ClipY;
1628 Объявляет — float w = X + XL > MyClipX ? MyClipX - X : XL;
1629 Объявляет — float h = Y + YL > MyClipY ? MyClipY - Y : YL;
1630 Если (XL > 0.f && YL > 0.f)
1638   Объявляет — float TexSurfaceWidth= Tex->GetSurfaceWidth();
1639   Объявляет — float TexSurfaceHeight = Tex->GetSurfaceHeight();
1641   Объявляет — FCanvasTileItem TileItem( FVector2D( X, Y ), GetTextureForCanvasItem(Tex), FVector2D( w, h ), FVector2D(U / TexSurfaceWidth, V / TexSurfaceHeight), FVector2D(U / TexSurfaceWidth + UL / TexSurfaceWidth * w / XL, V / TexSurfaceHeight + VL / TexSurfaceHeight * h / YL), DrawColor );
1645   Записывает в TileItem.BlendMode значение FCanvas::BlendToSimpleElementBlend( BlendMode )
1646   Вызывает Canvas->DrawItem( TileItem )
```

<a id="sym-1359421"></a>

## UCanvas::ClippedStrLen

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1651 · function

```
void UCanvas::ClippedStrLen(const UFont * Font,float ScaleX,float ScaleY,int32 & XL,int32 & YL,FStringView Text)
```

AST · строки 1651–1663

```
1653 Записывает в XL значение 0
1654 Записывает в YL значение 0
1655 Если (Font != NULL)
1657   Объявляет — FTextSizingParameters Parameters(Font,ScaleX,ScaleY);
1658   Вызывает CanvasStringSize(Parameters, Text)
1660   Записывает в XL значение FMath::TruncToInt(Parameters.DrawXL)
1661   Записывает в YL значение FMath::TruncToInt(Parameters.DrawYL)
```

<a id="sym-1359422"></a>

## UCanvas::WrappedStrLenf

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1665 · function

```
void VARARGS UCanvas::WrappedStrLenf(const UFont * Font,float ScaleX,float ScaleY,int32 & XL,int32 & YL,const TCHAR * Fmt,...)
```

AST · строки 1665–1672

```
1667 Объявляет — TCHAR Text[4096];
1668 Вызывает GET_TYPED_VARARGS( TCHAR, Text, UE_ARRAY_COUNT(Text), UE_ARRAY_COUNT(Text)-1, Fmt, Fmt )
1670 Объявляет — FFontRenderInfo Info;
1671 Вызывает WrappedPrint( false, 0.0f, 0.0f, XL, YL, Font, ScaleX, ScaleY, false, false, Text, Info )
```

<a id="sym-1359423"></a>

## UCanvas::DrawText

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1674 · function

```
float UCanvas::DrawText(const UFont * InFont,const FText & InText,float X,float Y,float XScale,float YScale,const FFontRenderInfo & RenderInfo)
```

AST · строки 1674–1677

```
1676 Возвращает DrawText(InFont, InText.ToString(), X, Y, XScale, YScale, RenderInfo)
```

<a id="sym-1359424"></a>

## UCanvas::DrawText

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1679 · function

```
float UCanvas::DrawText(const UFont * InFont,FStringView InText,float X,float Y,float XScale,float YScale,const FFontRenderInfo & RenderInfo)
```

AST · строки 1679–1697

```
1681 Вызывает ensure(InFont)
1682 Объявляет — int32 XL = 0;
1683 Объявляет — int32 YL = 0;
1685 Вызывает WrappedPrint(RenderInfo.bClipText == false, X, Y, XL, YL, InFont, XScale, YScale, bCenterX, bCenterY, InText, RenderInfo)
1687 Если (RenderInfo.bClipText)
1689   Объявляет — FCanvasTextStringViewItem TextItem(FVector2D(FMath::TruncToFloat(OrgX + X), FMath::TruncToFloat(OrgY + Y)), InText, InFont, DrawColor);
1690   Операция — TextItem.Scale = FVector2D( XScale, YScale ), TextItem.BlendMode = SE_BLEND_Translucent
1692   Записывает в TextItem.FontRenderInfo значение RenderInfo
1693   Вызывает Canvas->DrawItem( TextItem )
1696 Возвращает (float)YL
```

<a id="sym-1359425"></a>

## UCanvas::DrawText

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1701 · function

```
float UCanvas::DrawText(const UFont * InFont,FAnsiStringView InText,float X,float Y,float XScale,float YScale,const FFontRenderInfo & RenderInfo)
```

AST · строки 1701–1704

```
1703 Возвращает DrawText(InFont, StringCast<TCHAR>(InText.GetData(), InText.Len()), X, Y, XScale, YScale, RenderInfo)
```

<a id="sym-1359426"></a>

## UCanvas::WrappedPrint

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1708 · function

```
int32 UCanvas::WrappedPrint(bool Draw,float X,float Y,int32 & out_XL,int32 & out_YL,const UFont * Font,float ScaleX,float ScaleY,bool bCenterTextX,bool bCenterTextY,FStringView Text,const FFontRenderInfo & RenderInfo)
```

AST · строки 1708–1778

```
1710 Если (ClipX < 0 || ClipY < 0)
1712   Возвращает 0
1714 Если (Font == NULL)
1716   Вызывает UE_LOGF(LogCanvas, Warning, "UCanvas::WrappedPrint() called with a NULL Font!")
1717   Возвращает 0
1720 Объявляет — FTextSizingParameters RenderParms(0.f, 0.f, ClipX - (OrgX + X), 0.f, Font );
1721 Записывает в RenderParms.Scaling.X значение ScaleX
1722 Записывает в RenderParms.Scaling.Y значение ScaleY
1723 Объявляет — TArray<FWrappedStringElement> WrappedStrings;
1724 Вызывает WrapString(RenderParms, 0, Text, WrappedStrings)
1726 Объявляет — float DrawX = OrgX + X;
1727 Объявляет — float DrawY = OrgY + Y;
1728 Если (bCenterTextY)
1731   Объявляет — float MeasuredHeight = 0.f;
1732   Перебор — for (const FWrappedStringElement& WrappedString : WrappedStrings)
1734     Обновляет MeasuredHeight операцией += с WrappedString.LineExtent.Y
1736   Обновляет DrawY операцией -= с (MeasuredHeight * 0.5f)
1739 Объявляет — float XL = 0.f;
1740 Объявляет — float YL = 0.f;
1741 Объявляет — FCanvasTextItem TextItem( FVector2D::ZeroVector, FText::GetEmpty(), Font, DrawColor );
1742 Записывает в TextItem.Scale значение FVector2D( ScaleX, ScaleY )
1743 Записывает в TextItem.BlendMode значение SE_BLEND_Translucent
1744 Записывает в TextItem.FontRenderInfo значение RenderInfo
1745 Перебор — for (const FWrappedStringElement& WrappedString : WrappedStrings)
1747   Объявляет — float LineDrawX = DrawX;
1748   Объявляет — float LineDrawY = DrawY;
1750   Если (bCenterTextX)
1753     Обновляет LineDrawX операцией -= с (WrappedString.LineExtent.X * 0.5f)
1756   Объявляет — float LineXL = 0.0f;
1757   Если ( Draw )
1759     Записывает в TextItem.Text значение FText::FromString(WrappedString.Value)
1760     Вызывает Canvas->DrawItem( TextItem, LineDrawX, LineDrawY )
1761     Записывает в LineXL значение TextItem.DrawnSize.X
1763   Иначе
1765     Объявляет — int32 TempX;
1766     Объявляет — int32 TempY;
1767     Вызывает ClippedStrLen(Font, ScaleX, ScaleY, TempX, TempY, WrappedString.Value)
1768     Записывает в LineXL значение TempX
1770   Записывает в XL значение FMath::Max<float>(XL, LineXL)
1771   Обновляет DrawY операцией += с Font->GetMaxCharHeight() * ScaleY
1772   Обновляет YL операцией += с Font->GetMaxCharHeight() * ScaleY
1775 Записывает в out_XL значение FMath::TruncToInt(XL)
1776 Записывает в out_YL значение FMath::TruncToInt(YL)
1777 Возвращает WrappedStrings.Num()
```

<a id="sym-1359427"></a>

## UCanvas::StrLen

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1780 · function

```
void UCanvas::StrLen(const UFont * InFont,FStringView InText,float & XL,float & YL,bool bDPIAware)
```

Передаёт управление UCanvas::StrLen с аргументами InFont, InText, XL, YL, bDPIAware, Canvas. Сам вызов записан как отдельная инструкция.

AST · строки 1780–1783

```
1782 Вызывает UCanvas::StrLen(InFont, InText, XL, YL, bDPIAware, Canvas)
```

<a id="sym-1359428"></a>

## UCanvas::StrLen

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1784 · function

```
void UCanvas::StrLen(const UFont * InFont,FStringView InText,double & XL,double & YL,bool bDPIAware)
```

Передаёт управление UCanvas::StrLen с аргументами InFont, InText, XL, YL, bDPIAware, Canvas. Сам вызов записан как отдельная инструкция.

AST · строки 1784–1787

```
1786 Вызывает UCanvas::StrLen(InFont, InText, XL, YL, bDPIAware, Canvas)
```

<a id="sym-1359429"></a>

## UCanvas::StrLen

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1791 · function

```
void UCanvas::StrLen(const UFont * InFont,FAnsiStringView InText,float & XL,float & YL,bool bDPIAware)
```

AST · строки 1791–1794

```
1793 Возвращает StrLen(InFont, StringCast<TCHAR>(InText.GetData(), InText.Len()), XL, YL, bDPIAware)
```

<a id="sym-1359430"></a>

## UCanvas::StrLen

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1796 · function

```
void UCanvas::StrLen(const UFont * InFont,FAnsiStringView InText,double & XL,double & YL,bool bDPIAware)
```

AST · строки 1796–1799

```
1798 Возвращает StrLen(InFont, StringCast<TCHAR>(InText.GetData(), InText.Len()), XL, YL, bDPIAware)
```

<a id="sym-1359431"></a>

## UCanvas::StrLen

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1803 · function

```
void UCanvas::StrLen(const UFont * InFont,FStringView InText,float & XL,float & YL,bool bDPIAware,FCanvas * InCanvas)
```

AST · строки 1803–1827

```
1805 Если (InFont == NULL)
1807   Вызывает UE_LOGF(LogScript, Warning, "No Font")
1809 Иначе
1811   Если (InFont->FontCacheType == EFontCacheType::Offline || bDPIAware == false)
1813     Объявляет — FTextSizingParameters Parameters(InFont, 1.0f, 1.0f);
1814     Вызывает UCanvas::CanvasStringSize(Parameters, InText)
1815     Записывает в XL значение Parameters.DrawXL
1816     Записывает в YL значение Parameters.DrawYL
1818   Иначе
1820     Объявляет — const FSlateFontInfo LegacyFontInfo = InFont->GetLegacySlateFontInfo();
1821     Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
1822     Объявляет — const FVector2D MeasuredTextSize = FontMeasure->Measure(InText, LegacyFontInfo, InCanvas->GetDPIScale());
1823     Записывает в XL значение MeasuredTextSize.X
1824     Записывает в YL значение MeasuredTextSize.Y
```

<a id="sym-1359432"></a>

## UCanvas::StrLen

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1829 · function

```
void UCanvas::StrLen(const UFont * InFont,FStringView InText,double & XL,double & YL,bool bDPIAware,FCanvas * InCanvas)
```

AST · строки 1829–1836

```
1831 Объявляет — float XLF = static_cast<float>(XL);
1832 Объявляет — float YLF = static_cast<float>(YL);
1833 Вызывает StrLen(InFont, InText, XLF, YLF, bDPIAware, InCanvas)
1834 Записывает в XL значение XLF
1835 Записывает в YL значение YLF
```

<a id="sym-1359433"></a>

## UCanvas::StrLen

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1840 · function

```
void UCanvas::StrLen(const UFont * InFont,FAnsiStringView InText,float & XL,float & YL,bool bDPIAware,FCanvas * InCanvas)
```

AST · строки 1840–1843

```
1842 Возвращает StrLen(InFont, StringCast<TCHAR>(InText.GetData(), InText.Len()), XL, YL, bDPIAware, InCanvas)
```

<a id="sym-1359434"></a>

## UCanvas::StrLen

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1845 · function

```
void UCanvas::StrLen(const UFont * InFont,FAnsiStringView InText,double & XL,double & YL,bool bDPIAware,FCanvas * InCanvas)
```

AST · строки 1845–1848

```
1847 Возвращает StrLen(InFont, StringCast<TCHAR>(InText.GetData(), InText.Len()), XL, YL, bDPIAware, InCanvas)
```

<a id="sym-1359435"></a>

## UCanvas::TextSize

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1852 · function

```
void UCanvas::TextSize(const UFont * InFont,FStringView InText,float & XL,float & YL,float ScaleX,float ScaleY)
```

AST · строки 1852–1866

```
1854 Объявляет — int32 XLi, YLi;
1856 Если (!InFont)
1858   Вызывает UE_LOGF(LogCanvas, Log, "TextSize: No font" )
1859   Завершает вызов без значения
1862 Вызывает ClippedStrLen(InFont, ScaleX, ScaleY, XLi, YLi, InText)
1864 Записывает в XL значение XLi
1865 Записывает в YL значение YLi
```

<a id="sym-1359436"></a>

## UCanvas::TextSize

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1867 · function

```
void UCanvas::TextSize(const UFont * InFont,FStringView InText,double & XL,double & YL,double ScaleX,double ScaleY)
```

AST · строки 1867–1874

```
1869 Объявляет — float XLF = static_cast<float>(XL);
1870 Объявляет — float YLF = static_cast<float>(YL);
1871 Вызывает TextSize(InFont, InText, XLF, YLF, (float)ScaleX, (float)ScaleY)
1872 Записывает в XL значение XLF
1873 Записывает в YL значение YLF
```

<a id="sym-1359437"></a>

## UCanvas::TextSize

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1878 · function

```
void UCanvas::TextSize(const UFont * InFont,FAnsiStringView InText,float & XL,float & YL,float ScaleX,float ScaleY)
```

AST · строки 1878–1881

```
1880 Возвращает TextSize(InFont, StringCast<TCHAR>(InText.GetData(), InText.Len()), XL, YL, ScaleX, ScaleY)
```

<a id="sym-1359438"></a>

## UCanvas::TextSize

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1883 · function

```
void UCanvas::TextSize(const UFont * InFont,FAnsiStringView InText,double & XL,double & YL,double ScaleX,double ScaleY)
```

AST · строки 1883–1886

```
1885 Возвращает TextSize(InFont, StringCast<TCHAR>(InText.GetData(), InText.Len()), XL, YL, ScaleX, ScaleY)
```

<a id="sym-1359439"></a>

## UCanvas::Project

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1890 · function

```
FVector UCanvas::Project(FVector Location,bool bClampToZeroPlane) const
```

AST · строки 1890–1911

```
1892 Объявляет — FPlane V(0,0,0,0);
1894 Если (SceneView != NULL)
1896   Вызывает Location.DiagnosticCheckNaN()
1897   Записывает в V значение SceneView->Project(Location)
1900 Объявляет — FVector resultVec(V);
1901 Записывает в resultVec.X значение (ClipX/2.f) + (resultVec.X*(ClipX/2.f))
1902 Обновляет resultVec.Y операцией *= с -1.f * GProjectionSignY
1903 Записывает в resultVec.Y значение (ClipY/2.f) + (resultVec.Y*(ClipY/2.f))
1906 Если (bClampToZeroPlane && V.W <= 0.0f)
1908   Записывает в resultVec.Z значение 0.0f
1910 Возвращает resultVec
```

<a id="sym-1359440"></a>

## UCanvas::Deproject

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1913 · function

```
void UCanvas::Deproject(FVector2D ScreenPos,FVector & WorldOrigin,FVector & WorldDirection) const
```

AST · строки 1913–1919

```
1915 Если (SceneView != NULL)
1917   Вызывает SceneView->DeprojectFVector2D(ScreenPos, /*out*/ WorldOrigin, /*out*/ WorldDirection)
```

<a id="sym-1359441"></a>

## UCanvas::CreateFontRenderInfo

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1922 · function

```
FFontRenderInfo UCanvas::CreateFontRenderInfo(bool bClipText,bool bEnableShadow,FLinearColor GlowColor,FVector2D GlowOuterRadius,FVector2D GlowInnerRadius)
```

AST · строки 1922–1935

```
1924 Объявляет — FFontRenderInfo Result;
1926 Записывает в Result.bClipText значение bClipText
1927 Записывает в Result.bEnableShadow значение bEnableShadow
1928 Записывает в Result.GlowInfo.bEnableGlow значение (GlowColor.A != 0.0)
1929 Если (Result.GlowInfo.bEnableGlow)
1931   Записывает в Result.GlowInfo.GlowOuterRadius значение GlowOuterRadius
1932   Записывает в Result.GlowInfo.GlowInnerRadius значение GlowInnerRadius
1934 Возвращает Result
```

<a id="sym-1359442"></a>

## UCanvas::Reset

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1937 · function

```
void UCanvas::Reset(bool bKeepOrigin)
```

AST · строки 1937–1948

```
1939 Если ( !bKeepOrigin )
1941   Записывает в OrgX значение GetDefault<UCanvas>(GetClass())->OrgX
1942   Записывает в OrgY значение GetDefault<UCanvas>(GetClass())->OrgY
1944 Записывает в DrawColor значение GetDefault<UCanvas>(GetClass())->DrawColor
1945 Записывает в bCenterX значение false
1946 Записывает в bCenterY значение false
1947 Записывает в bNoSmooth значение false
```

<a id="sym-1359443"></a>

## UCanvas::SetClip

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1950 · function

```
void UCanvas::SetClip(float X,float Y)
```

AST · строки 1950–1954

```
1952 Записывает в ClipX значение X
1953 Записывает в ClipY значение Y
```

<a id="sym-1359444"></a>

## UCanvas::MakeIcon

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1956 · function

```
FCanvasIcon UCanvas::MakeIcon(UTexture * Texture,float U,float V,float UL,float VL)
```

AST · строки 1956–1968

```
1958 Объявляет — FCanvasIcon Icon;
1959 Если (Texture != NULL)
1961   Записывает в Icon.Texture значение Texture
1962   Записывает в Icon.U значение U
1963   Записывает в Icon.V значение V
1964   Записывает в Icon.UL значение (UL != 0.f ? UL : Texture->GetSurfaceWidth())
1965   Записывает в Icon.VL значение (VL != 0.f ? VL : Texture->GetSurfaceHeight())
1967 Возвращает Icon
```

<a id="sym-1359445"></a>

## UCanvas::DrawScaledIcon

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1971 · function

```
void UCanvas::DrawScaledIcon(FCanvasIcon Icon,float X,float Y,FVector Scale)
```

AST · строки 1971–1993

```
1973 Если (Icon.Texture != NULL)
1976   Если (Scale.Size() <= 0.f)
1978     Записывает в Scale.X значение 1.f
1979     Записывает в Scale.Y значение 1.f
1981   Если (Icon.UL == 0.f)
1983     Записывает в Icon.UL значение Icon.Texture->GetSurfaceWidth()
1985   Если (Icon.VL == 0.f)
1987     Записывает в Icon.VL значение Icon.Texture->GetSurfaceHeight()
1991   Вызывает DrawTile(Icon.Texture, X, Y, FMath::Abs(Icon.UL) * Scale.X, FMath::Abs(Icon.VL) * Scale.Y, Icon.U, Icon.V, Icon.UL, Icon.VL)
```

<a id="sym-1359446"></a>

## UCanvas::DrawIcon

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 1996 · function

```
void UCanvas::DrawIcon(FCanvasIcon Icon,float X,float Y,float Scale)
```

AST · строки 1996–2017

```
1998 Если (Icon.Texture != NULL)
2001   Если (Scale <= 0.f)
2003     Записывает в Scale значение 1.f
2005   Если (Icon.UL == 0.f)
2007     Записывает в Icon.UL значение Icon.Texture->GetSurfaceWidth()
2009   Если (Icon.VL == 0.f)
2011     Записывает в Icon.VL значение Icon.Texture->GetSurfaceHeight()
2015   Вызывает DrawTile(Icon.Texture, X, Y, FMath::Abs(Icon.UL) * Scale, FMath::Abs(Icon.VL) * Scale, Icon.U, Icon.V, Icon.UL, Icon.VL )
```

<a id="sym-1359447"></a>

## UCanvas::DrawDebugGraph

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2020 · function

```
void UCanvas::DrawDebugGraph(const FString & Title,float ValueX,float ValueY,float UL_X,float UL_Y,float W,float H,FVector2D RangeX,FVector2D RangeY)
```

AST · строки 2020–2054

```
2022 Объявляет — static const int32 GRAPH_ICONSIZE = 8;
2024 Объявляет — const int32 X = UL_X + ((RangeX.Y == RangeX.X) ? RangeX.X : (ValueX - RangeX.X) / (RangeX.Y - RangeX.X)) * W - GRAPH_ICONSIZE/2;
2025 Объявляет — const int32 Y = UL_Y + ((RangeY.Y == RangeY.X) ? RangeY.X : (ValueY - RangeY.X) / (RangeY.Y - RangeY.X)) * H - GRAPH_ICONSIZE/2;
2026 Объявляет — FCanvasBoxItem Box( FVector2D( UL_X, UL_Y ), FVector2D( W, H ) );
2027 Вызывает DrawItem( Box )
2029 Объявляет — FCanvasTileItem Tile( FVector2D( X, Y ), GWhiteTexture, FVector2D( GRAPH_ICONSIZE, GRAPH_ICONSIZE ), FLinearColor::Yellow );
2030 Вызывает DrawItem( Tile )
2032 Объявляет — FCanvasLineItem Line( FVector2D( UL_X, Y ), FVector2D( UL_X+W, Y ) );
2033 Вызывает Line.SetColor( FLinearColor( 0.5f, 0.5f, 0, 0.5f ) )
2034 Вызывает DrawItem( Line )
2035 Записывает в Line.Origin значение FVector( X, UL_Y, 0.0f )
2036 Вызывает Line.SetEndPos( FVector2D( X, UL_Y+H ) )
2037 Вызывает DrawItem( Line )
2039 Объявляет — FString ValText;
2040 Записывает в ValText значение FString::Printf(TEXT("%f"), ValueX)
2041 Объявляет — FCanvasTextItem Text( FVector2D( X, UL_Y+H+16.0f ), FText::FromString( ValText ), GEngine->GetSmallFont(), FLinearColor::Yellow );
2042 Вызывает DrawItem( Text )
2044 Записывает в ValText значение FString::Printf(TEXT("%f"), ValueY)
2045 Записывает в Text.Text значение FText::FromString( ValText )
2046 Вызывает DrawItem( Text, FVector2D( UL_X+W+8.0f, Y ) )
2049 Если (!Title.IsEmpty())
2051   Записывает в Text.Text значение FText::FromString( Title )
2052   Вызывает DrawItem( Text, FVector2D( UL_X, UL_Y-16.0f) )
```

<a id="sym-1359448"></a>

## UCanvas::GetCenter

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2056 · function

```
void UCanvas::GetCenter(float & outX,float & outY) const
```

AST · строки 2056–2060

```
2058 Записывает в outX значение OrgX + ClipX/2
2059 Записывает в outY значение OrgY + ClipY/2
```

<a id="sym-1359449"></a>

## UCanvas::GetCenter

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2061 · function

```
void UCanvas::GetCenter(double & outX,double & outY) const
```

AST · строки 2061–2067

```
2063 Объявляет — float X, Y;
2064 Вызывает GetCenter(X, Y)
2065 Записывает в outX значение X
2066 Записывает в outY значение Y
```

<a id="sym-1359450"></a>

## UCanvas::DrawItem

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2069 · function

```
void UCanvas::DrawItem(class FCanvasItem & Item)
```

Передаёт управление Canvas->DrawItem с аргументами  Item . Сам вызов записан как отдельная инструкция.

AST · строки 2069–2072

```
2071 Вызывает Canvas->DrawItem( Item )
```

<a id="sym-1359451"></a>

## UCanvas::DrawItem

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2074 · function

```
void UCanvas::DrawItem(class FCanvasItem & Item,const FVector2D & InPosition)
```

Передаёт управление Canvas->DrawItem с аргументами  Item, InPosition . Сам вызов записан как отдельная инструкция.

AST · строки 2074–2077

```
2076 Вызывает Canvas->DrawItem( Item, InPosition )
```

<a id="sym-1359452"></a>

## UCanvas::DrawItem

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2079 · function

```
void UCanvas::DrawItem(class FCanvasItem & Item,float X,float Y)
```

Передаёт управление Canvas->DrawItem с аргументами  Item, X, Y . Сам вызов записан как отдельная инструкция.

AST · строки 2079–2082

```
2081 Вызывает Canvas->DrawItem( Item, X, Y )
```

<a id="sym-1359453"></a>

## FCanvas::DrawItem

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2084 · function

```
void FCanvas::DrawItem(FCanvasItem & Item)
```

AST · строки 2084–2093

```
2087 Вызывает Item.Draw(this)
2089 Если (DrawMode == CDM_ImmediateDrawing)
2091   Вызывает Flush_GameThread()
```

<a id="sym-1359454"></a>

## FCanvas::DrawItem

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2095 · function

```
void FCanvas::DrawItem(FCanvasItem & Item,const FVector2D & InPosition)
```

AST · строки 2095–2103

```
2097 Вызывает Item.Draw(this , InPosition)
2099 Если (DrawMode == CDM_ImmediateDrawing)
2101   Вызывает Flush_GameThread()
```

<a id="sym-1359455"></a>

## FCanvas::DrawItem

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2105 · function

```
void FCanvas::DrawItem(FCanvasItem & Item,float X,float Y)
```

AST · строки 2105–2113

```
2107 Вызывает Item.Draw(this, X, Y)
2109 Если (DrawMode == CDM_ImmediateDrawing)
2111   Вызывает Flush_GameThread()
```

<a id="sym-1359456"></a>

## FCanvas::GetShaderPlatform

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2115 · function

```
EShaderPlatform FCanvas::GetShaderPlatform() const
```

Возвращает результат индексирования GShaderPlatformForFeatureLevel значением FeatureLevel. Проверка допустимости индекса внутри оператора [] зависит от типа GShaderPlatformForFeatureLevel.

AST · строки 2115–2118

```
2117 Возвращает GShaderPlatformForFeatureLevel[FeatureLevel]
```

<a id="sym-1359457"></a>

## FCanvas::SetSliceIndex

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2120 · function

```
void FCanvas::SetSliceIndex(int16 InSliceIndex)
```

Выполняет присваивание SliceIndex из InSliceIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2120–2123

```
2122 Записывает в SliceIndex значение InSliceIndex
```

<a id="sym-1359458"></a>

## FScreenMessageWriter::DrawLine

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2125 · function

```
void FScreenMessageWriter::DrawLine(const FText & Message,int32 X,const FLinearColor & Color)
```

AST · строки 2125–2129

```
2127 Вызывает Canvas.DrawShadowedText((float)X, (float)Y, Message, GetStatsFont(), Color)
2128 Вызывает EmptyLine()
```

<a id="sym-1359459"></a>

## UCanvas::SetView

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2131 · function

```
void UCanvas::SetView(FSceneView * InView)
```

AST · строки 2131–2151

```
2133 Записывает в SceneView значение InView
2134 Если (InView)
2136   Если (GEngine->StereoRenderingDevice.IsValid() && IStereoRendering::IsStereoEyeView(*InView))
2142   Иначе
2144     Записывает в ViewProjectionMatrix значение InView->ViewMatrices.GetWorldToClip()
2147 Иначе
2149   Вызывает ViewProjectionMatrix.SetIdentity()
```

<a id="sym-1359460"></a>

## UCanvas::GetReporterGraph

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2153 · function

```
TWeakObjectPtr<class UReporterGraph> UCanvas::GetReporterGraph()
```

AST · строки 2153–2161

```
2155 Если (!ReporterGraph)
2157   Записывает в ReporterGraph значение NewObject<UReporterGraph>(this)
2160 Возвращает ReporterGraph
```

<a id="sym-1359461"></a>

## UCanvas::K2_DrawLine

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2163 · function

```
void UCanvas::K2_DrawLine(FVector2D ScreenPositionA,FVector2D ScreenPositionB,float Thickness,FLinearColor RenderColor)
```

AST · строки 2163–2172

```
2165 Если (FMath::Square(ScreenPositionB.X - ScreenPositionA.X) + FMath::Square(ScreenPositionB.Y - ScreenPositionA.Y) > 0 && Canvas)
2167   Объявляет — FCanvasLineItem LineItem(ScreenPositionA, ScreenPositionB);
2168   Записывает в LineItem.LineThickness значение Thickness
2169   Вызывает LineItem.SetColor(RenderColor)
2170   Вызывает DrawItem(LineItem)
```

<a id="sym-1359462"></a>

## UCanvas::K2_DrawTexture

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2174 · function

```
void UCanvas::K2_DrawTexture(UTexture * RenderTexture,FVector2D ScreenPosition,FVector2D ScreenSize,FVector2D CoordinatePosition,FVector2D CoordinateSize,FLinearColor RenderColor,EBlendMode BlendMode,float Rotation,FVector2D PivotPoint)
```

AST · строки 2174–2184

```
2176 Если (ScreenSize.X > 0.0f && ScreenSize.Y > 0.0f && Canvas)
2178   Объявляет — FCanvasTileItem TileItem(ScreenPosition, GetTextureForCanvasItem(RenderTexture), ScreenSize, CoordinatePosition, CoordinatePosition + CoordinateSize, RenderColor);
2179   Записывает в TileItem.Rotation значение FRotator(0, Rotation, 0)
2180   Записывает в TileItem.PivotPoint значение PivotPoint
2181   Записывает в TileItem.BlendMode значение FCanvas::BlendToSimpleElementBlend(BlendMode)
2182   Вызывает DrawItem(TileItem)
```

<a id="sym-1359463"></a>

## UCanvas::K2_DrawMaterial

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2186 · function

```
void UCanvas::K2_DrawMaterial(UMaterialInterface * RenderMaterial,FVector2D ScreenPosition,FVector2D ScreenSize,FVector2D CoordinatePosition,FVector2D CoordinateSize,float Rotation,FVector2D PivotPoint)
```

AST · строки 2186–2213

```
2188 Если (RenderMaterial && ScreenSize.X > 0.0f && ScreenSize.Y > 0.0f // Canvas can be NULL if the user tried to draw after EndDrawCanvasToRenderTarget && Canvas)
2195   Вызывает RenderMaterial->EnsureIsComplete()
2198   Если (RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
2201     Объявляет — FPSOPrecacheParams PSOPrecacheParams;
2202     Записывает в PSOPrecacheParams.bCanvasMaterial значение true
2203     Записывает в PSOPrecacheParams.BasePassPixelFormat значение (Canvas->GetRenderTarget() && Canvas->GetRenderTarget()->GetRenderTargetTexture()) ? Canvas->GetRenderTarget()->GetRenderTargetTexture()->GetDesc().Format : PF_Unknown
2204     Вызывает RenderMaterial->PrecachePSOs(&FLocalVertexFactory::StaticType, PSOPrecacheParams)
2207   Объявляет — FCanvasTileItem TileItem(ScreenPosition, RenderMaterial->GetRenderProxy(), ScreenSize, CoordinatePosition, CoordinatePosition + CoordinateSize);
2208   Записывает в TileItem.Rotation значение FRotator(0, Rotation, 0)
2209   Записывает в TileItem.PivotPoint значение PivotPoint
2210   Вызывает TileItem.SetColor(DrawColor)
2211   Вызывает DrawItem(TileItem)
```

<a id="sym-1359464"></a>

## UCanvas::K2_DrawText

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2216 · function

```
void UCanvas::K2_DrawText(UFont * RenderFont,const FString & RenderText,FVector2D ScreenPosition,FVector2D Scale,FLinearColor RenderColor,float Kerning,FLinearColor ShadowColor,FVector2D ShadowOffset,bool bCentreX,bool bCentreY,bool bOutlined,FLinearColor OutlineColor)
```

AST · строки 2216–2231

```
2218 Если (!RenderText.IsEmpty() && Canvas)
2220   Объявляет — FCanvasTextItem TextItem(ScreenPosition, FText::FromString(RenderText), RenderFont, RenderColor);
2221   Записывает в TextItem.HorizSpacingAdjust значение Kerning
2222   Записывает в TextItem.ShadowColor значение ShadowColor
2223   Записывает в TextItem.ShadowOffset значение ShadowOffset
2224   Записывает в TextItem.bCentreX значение bCentreX
2225   Записывает в TextItem.bCentreY значение bCentreY
2226   Записывает в TextItem.Scale значение Scale
2227   Записывает в TextItem.bOutlined значение bOutlined
2228   Записывает в TextItem.OutlineColor значение OutlineColor
2229   Вызывает DrawItem(TextItem)
```

<a id="sym-1359465"></a>

## UCanvas::K2_DrawBorder

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2233 · function

```
void UCanvas::K2_DrawBorder(UTexture * BorderTexture,UTexture * BackgroundTexture,UTexture * LeftBorderTexture,UTexture * RightBorderTexture,UTexture * TopBorderTexture,UTexture * BottomBorderTexture,FVector2D ScreenPosition,FVector2D ScreenSize,FVector2D CoordinatePosition,FVector2D CoordinateSize,FLinearColor RenderColor,FVector2D BorderScale,FVector2D BackgroundScale,float Rotation,FVector2D PivotPoint,FVector2D CornerSize)
```

AST · строки 2233–2247

```
2235 Если (ScreenSize.X > 0.0f && ScreenSize.Y > 0.0f && BorderTexture && BackgroundTexture && LeftBorderTexture && RightBorderTexture && TopBorderTexture && BottomBorderTexture && Canvas)
2237   Объявляет — FCanvasBorderItem BorderItem(ScreenPosition, BorderTexture->GetResource(), BackgroundTexture->GetResource(), LeftBorderTexture->GetResource(), RightBorderTexture->GetResource(), TopBorderTexture->GetResource(), BottomBorderTexture->GetResource(), ScreenSize, RenderColor);
2238   Записывает в BorderItem.BorderScale значение BorderScale
2239   Записывает в BorderItem.BackgroundScale значение BackgroundScale
2240   Записывает в BorderItem.BorderUV0 значение CoordinatePosition
2241   Записывает в BorderItem.BorderUV1 значение CoordinatePosition + CoordinateSize
2242   Записывает в BorderItem.Rotation значение FRotator(0, Rotation, 0)
2243   Записывает в BorderItem.PivotPoint значение PivotPoint
2244   Записывает в BorderItem.CornerSize значение CornerSize
2245   Вызывает DrawItem(BorderItem)
```

<a id="sym-1359466"></a>

## UCanvas::K2_DrawBox

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2249 · function

```
void UCanvas::K2_DrawBox(FVector2D ScreenPosition,FVector2D ScreenSize,float Thickness,FLinearColor RenderColor)
```

AST · строки 2249–2258

```
2251 Если (ScreenSize.X > 0.0f && ScreenSize.Y > 0.0f && Canvas)
2253   Объявляет — FCanvasBoxItem BoxItem(ScreenPosition, ScreenSize);
2254   Записывает в BoxItem.LineThickness значение Thickness
2255   Вызывает BoxItem.SetColor(RenderColor)
2256   Вызывает DrawItem(BoxItem)
```

<a id="sym-1359467"></a>

## UCanvas::K2_DrawTriangle

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2260 · function

```
void UCanvas::K2_DrawTriangle(UTexture * RenderTexture,TArray<FCanvasUVTri> Triangles)
```

AST · строки 2260–2268

```
2262 Если (Triangles.Num() > 0 && Canvas)
2264   Объявляет — FCanvasTriangleItem TriangleItem(FVector2D::ZeroVector, FVector2D::ZeroVector, FVector2D::ZeroVector, GetTextureForCanvasItem(RenderTexture));
2265   Записывает в TriangleItem.TriangleList значение MoveTemp(Triangles)
2266   Вызывает DrawItem(TriangleItem)
```

<a id="sym-1359468"></a>

## UCanvas::K2_DrawMaterialTriangle

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2270 · function

```
void UCanvas::K2_DrawMaterialTriangle(UMaterialInterface * RenderMaterial,TArray<FCanvasUVTri> Triangles)
```

AST · строки 2270–2282

```
2272 Если (RenderMaterial && Triangles.Num() > 0 && Canvas)
2275   Вызывает RenderMaterial->EnsureIsComplete()
2277   Объявляет — FCanvasTriangleItem TriangleItem(FVector2D::ZeroVector, FVector2D::ZeroVector, FVector2D::ZeroVector, NULL);
2278   Записывает в TriangleItem.MaterialRenderProxy значение RenderMaterial->GetRenderProxy()
2279   Записывает в TriangleItem.TriangleList значение MoveTemp(Triangles)
2280   Вызывает DrawItem(TriangleItem)
```

<a id="sym-1359469"></a>

## UCanvas::K2_DrawPolygon

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2284 · function

```
void UCanvas::K2_DrawPolygon(UTexture * RenderTexture,FVector2D ScreenPosition,FVector2D Radius,int32 NumberOfSides,FLinearColor RenderColor)
```

AST · строки 2284–2291

```
2286 Если (Radius.X > 0.0f && Radius.Y > 0.0f && NumberOfSides >= 3 && Canvas)
2288   Объявляет — FCanvasNGonItem NGonItem(ScreenPosition, Radius, NumberOfSides, GetTextureForCanvasItem(RenderTexture), RenderColor);
2289   Вызывает DrawItem(NGonItem)
```

<a id="sym-1359470"></a>

## UCanvas::K2_Project

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2293 · function

```
FVector UCanvas::K2_Project(FVector WorldLocation)
```

Возвращает результат Project с аргументами WorldLocation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2293–2296

```
2295 Возвращает Project(WorldLocation)
```

<a id="sym-1359471"></a>

## UCanvas::K2_Deproject

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2298 · function

```
void UCanvas::K2_Deproject(FVector2D ScreenPosition,FVector & WorldOrigin,FVector & WorldDirection)
```

Передаёт управление Deproject с аргументами ScreenPosition, WorldOrigin, WorldDirection. Сам вызов записан как отдельная инструкция.

AST · строки 2298–2301

```
2300 Вызывает Deproject(ScreenPosition, WorldOrigin, WorldDirection)
```

<a id="sym-1359472"></a>

## UCanvas::K2_StrLen

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2303 · function

```
FVector2D UCanvas::K2_StrLen(UFont * RenderFont,const FString & RenderText)
```

AST · строки 2303–2313

```
2305 Если (!RenderText.IsEmpty())
2307   Объявляет — FVector2f OutTextSize;
2308   Вызывает StrLen(RenderFont, RenderText, OutTextSize.X, OutTextSize.Y)
2309   Возвращает (FVector2D)OutTextSize
2312 Возвращает FVector2D::ZeroVector
```

<a id="sym-1359473"></a>

## UCanvas::K2_TextSize

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2315 · function

```
FVector2D UCanvas::K2_TextSize(UFont * RenderFont,const FString & RenderText,FVector2D Scale)
```

AST · строки 2315–2325

```
2317 Если (!RenderText.IsEmpty())
2319   Объявляет — FVector2D OutTextSize;
2320   Вызывает TextSize(RenderFont, RenderText, OutTextSize.X, OutTextSize.Y, Scale.X, Scale.Y)
2321   Возвращает OutTextSize
2324 Возвращает FVector2D::ZeroVector
```

<a id="sym-1359474"></a>

## FDisplayDebugManager::DrawString

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2327 · function

```
void FDisplayDebugManager::DrawString(const FString & InDebugString,const float & OptionalXOffset)
```

AST · строки 2327–2343

```
2329 Если (Canvas)
2331   Объявляет — const float TextScale = GetTextScale();
2332   Записывает в DebugTextItem.Scale значение FVector2D(TextScale, TextScale)
2334   Записывает в DebugTextItem.Text значение FText::FromString(InDebugString)
2335   Вызывает Canvas->DrawItem(DebugTextItem, FVector2D((CurrentPos.X + OptionalXOffset) - DisplayDebugManagerCvars::StoredDebugMenuOffset, CurrentPos.Y))
2337   Объявляет — const float EndOfStringPosX = CurrentPos.X + OptionalXOffset + (DebugTextItem.DrawnSize.X / Canvas->GetDPIScale());
2339   Записывает в NextColumXPos значение FMath::Max(NextColumXPos, EndOfStringPosX)
2340   Обновляет CurrentPos.Y операцией += с FMath::Max(GetYStep(), (DebugTextItem.DrawnSize.Y / Canvas->GetDPIScale()))
2341   Вызывает AddColumnIfNeeded()
```

<a id="sym-1359475"></a>

## FDisplayDebugManager::GetTextScale

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2345 · function

```
float FDisplayDebugManager::GetTextScale() const
```

AST · строки 2345–2348

```
2347 Возвращает Canvas ? FMath::Max(Canvas->SizeX / (1920.f * Canvas->GetDPIScale()), 1.f) : 1.f
```

<a id="sym-1359476"></a>

## FDisplayDebugManager::AddColumnIfNeeded

Source/Runtime/Engine/Private/UserInterface/Canvas.cpp, строка 2350 · function

```
void FDisplayDebugManager::AddColumnIfNeeded()
```

AST · строки 2350–2383

```
2352 Если (Canvas)
2354   Объявляет — const float YStep = GetYStep();
2355   Если ((CurrentPos.Y + YStep) > Canvas->ClipY)
2357     Записывает в CurrentPos.Y значение InitialPos.Y
2358     Записывает в CurrentPos.X значение NextColumXPos + YStep * 2.f
2361     Если (ColumnCount == 0)
2363       Записывает в DisplayDebugManagerCvars::MaxColumnsCreated значение DisplayDebugManagerCvars::LastKnownColumnCount
2365     Операция — ColumnCount++
2366     Записывает в DisplayDebugManagerCvars::LastKnownColumnCount значение ColumnCount
2370     Если (DisplayDebugManagerCvars::ColumnOffsetIndex > 0)
2372       Если (ColumnCount == DisplayDebugManagerCvars::ColumnOffsetIndex)
2374         Записывает в DisplayDebugManagerCvars::StoredDebugMenuOffset значение CurrentPos.X
2377     Иначе
2379       Записывает в DisplayDebugManagerCvars::StoredDebugMenuOffset значение 0
```

<a id="sym-1359477"></a>

## FCanvasItemTestbed::FCanvasItemTestbed

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 51 · function

```
FCanvasItemTestbed::FCanvasItemTestbed()
```

Выполняет присваивание TestMaterial из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в TestMaterial значение nullptr
```

<a id="sym-1359478"></a>

## FCanvasItemTestbed::Draw

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 56 · function

```
void FCanvasItemTestbed::Draw(class FViewport * Viewport,class FCanvas * Canvas)
```

AST · строки 56–303

```
58 Записывает в bTestState значение !bTestState
60 Если ( !bShowTestbed )
62   Завершает вызов без значения
65 Если (TestMaterial == nullptr)
67   Записывает в TestMaterial значение LoadObject<UMaterial>(nullptr, TEXT("/Game/NewMaterial.NewMaterial"))
71 Если ( TestLine.bTestSet == false )
73   Записывает в TestLine.bTestSet значение true
74   Записывает в TestLine.LineStart.X значение FMath::FRandRange( 0.0f, Viewport->GetSizeXY().X )
75   Записывает в TestLine.LineStart.Y значение FMath::FRandRange( 0.0f, Viewport->GetSizeXY().Y )
76   Записывает в TestLine.LineEnd.X значение FMath::FRandRange( 0.0f, Viewport->GetSizeXY().X )
77   Записывает в TestLine.LineEnd.Y значение FMath::FRandRange( 0.0f, Viewport->GetSizeXY().Y )
78   Записывает в TestLine.LineMove.X значение FMath::FRandRange( 0.0f, 32.0f )
79   Записывает в TestLine.LineMove.Y значение FMath::FRandRange( 0.0f, 32.0f )
80   Записывает в TestLine.LineMove2.X значение FMath::FRandRange( 0.0f, 32.0f )
81   Записывает в TestLine.LineMove2.Y значение FMath::FRandRange( 0.0f, 32.0f )
83 Иначе
85   Обновляет TestLine.LineStart операцией += с TestLine.LineMove
86   Обновляет TestLine.LineEnd операцией += с TestLine.LineMove2
87   Если ( TestLine.LineStart.X < 0 )
89     Записывает в TestLine.LineMove.X значение -TestLine.LineMove.X
91   Если ( TestLine.LineStart.Y < 0 )
93     Записывает в TestLine.LineMove.Y значение -TestLine.LineMove.Y
95   Если ( TestLine.LineEnd.X < 0 )
97     Записывает в TestLine.LineMove2.X значение -TestLine.LineMove2.X
99   Если ( TestLine.LineEnd.Y < 0 )
101     Записывает в TestLine.LineMove2.Y значение -TestLine.LineMove2.Y
103   Если ( TestLine.LineStart.X > Viewport->GetSizeXY().X )
105     Записывает в TestLine.LineMove.X значение -TestLine.LineMove.X
107   Если ( TestLine.LineStart.Y > Viewport->GetSizeXY().Y )
109     Записывает в TestLine.LineMove.Y значение -TestLine.LineMove.Y
111   Если ( TestLine.LineEnd.X > Viewport->GetSizeXY().X )
113     Записывает в TestLine.LineMove2.X значение -TestLine.LineMove2.X
115   Если ( TestLine.LineEnd.Y > Viewport->GetSizeXY().Y )
117     Записывает в TestLine.LineMove2.Y значение -TestLine.LineMove2.Y
122 Если ( bShowText == true )
124   Объявляет — float CenterX = Canvas->GetViewRect().Width() / 2.0f;
125   Объявляет — float YTest = 16.0f;
126   Объявляет — FCanvasTextItem TextItem(FVector2D(CenterX, YTest), FText::FromString(TEXT("String Here")), GEngine->GetSmallFont(), FLinearColor::Red);
127   Вызывает TextItem.Draw(Canvas)
130   Обновляет TextItem.Position.Y операцией += с TextItem.DrawnSize.Y
131   Записывает в TextItem.Scale.X значение 2.0f
132   Вызывает TextItem.EnableShadow(FLinearColor::Green, FVector2D(2.0f, 2.0f))
133   Записывает в TextItem.Text значение FText::FromString(TEXT("Scaled String here"))
134   Вызывает TextItem.Draw(Canvas)
135   Вызывает TextItem.DisableShadow()
137   Обновляет TextItem.Position.Y операцией += с TextItem.DrawnSize.Y
137   Операция — ;
138   Записывает в TextItem.Text значение FText::FromString(TEXT("Centered String Here"))
139   Записывает в TextItem.Scale.X значение 1.0f
140   Записывает в TextItem.bCentreX значение true
141   Вызывает TextItem.Draw(Canvas)
144   Обновляет TextItem.Position.Y операцией += с TextItem.DrawnSize.Y
145   Записывает в TextItem.Text значение FText::FromString(TEXT("Scaled Centred String here"))
146   Записывает в TextItem.OutlineColor значение FLinearColor::Black
147   Записывает в TextItem.bOutlined значение true
148   Записывает в TextItem.Scale значение FVector2D(2.0f, 2.0f)
149   Вызывает TextItem.SetColor(FLinearColor::Green)
150   Записывает в TextItem.Text значение FText::FromString(TEXT("Scaled Centred Outlined String here"))
151   Вызывает TextItem.Draw(Canvas)
155 Если ( bShowLines == true )
157   Объявляет — FCanvasLineItem LineItem(TestLine.LineStart, TestLine.LineEnd);
158   Вызывает LineItem.Draw(Canvas)
162 Если ( bShowBoxes == true )
164   Объявляет — FCanvasBoxItem BoxItem(FVector2D(88.0f, 88.0f), FVector2D(188.0f, 188.0f));
165   Вызывает BoxItem.SetColor(FLinearColor::Yellow)
166   Вызывает BoxItem.Draw(Canvas)
168   Вызывает BoxItem.SetColor(FLinearColor::Red)
169   Записывает в BoxItem.Position значение FVector2D(256.0f, 256.0f)
170   Вызывает BoxItem.Draw(Canvas)
172   Вызывает BoxItem.SetColor(FLinearColor::Blue)
173   Записывает в BoxItem.Position значение FVector2D(6.0f, 6.0f)
174   Записывает в BoxItem.Size значение FVector2D(48.0f, 96.0f)
175   Вызывает BoxItem.Draw(Canvas)
179 Если (bShowTris == true)
186   Объявляет — TArray< FCanvasUVTri > TriangleList;
187   Объявляет — FCanvasUVTri SingleTri;
188   Записывает в SingleTri.V0_Pos значение FVector2D(128.0f, 128.0f)
189   Записывает в SingleTri.V1_Pos значение FVector2D(248.0f, 108.0f)
190   Записывает в SingleTri.V2_Pos значение FVector2D(100.0f, 348.0f)
191   Вызывает TriangleList.Add(SingleTri)
192   Записывает в SingleTri.V0_Pos значение FVector2D(348.0f, 128.0f)
193   Записывает в SingleTri.V1_Pos значение FVector2D(448.0f, 148.0f)
194   Записывает в SingleTri.V2_Pos значение FVector2D(438.0f, 308.0f)
195   Вызывает TriangleList.Add(SingleTri)
201   Если (TestMaterial)
203     Объявляет — FCanvasTileItem TileItemMat(FVector2D(256.0f, 256.0f), TestMaterial->GetRenderProxy(), FVector2D(128.0f, 128.0f));
206     Объявляет — FCanvasTriangleItem TriItem(FVector2D(512.0f, 256.0f), FVector2D(512.0f, 256.0f), FVector2D(640.0f, 384.0f), FVector2D::ZeroVector, FVector2D(1.0f, 0.0f), FVector2D(1.0f, 1.0f), nullptr);
207     Записывает в TriItem.MaterialRenderProxy значение TestMaterial->GetRenderProxy()
210     Записывает в SingleTri.V0_Pos значение FVector2D(228.0f, 228.0f)
211     Записывает в SingleTri.V1_Pos значение FVector2D(348.0f, 208.0f)
212     Записывает в SingleTri.V2_Pos значение FVector2D(200.0f, 448.0f)
213     Записывает в SingleTri.V0_UV значение FVector2D(0.0f, 0.0f)
214     Записывает в SingleTri.V1_UV значение FVector2D(1.0f, 0.0f)
215     Записывает в SingleTri.V2_UV значение FVector2D(1.0f, 1.0f)
216     Вызывает TriangleList.Add(SingleTri)
217     Записывает в SingleTri.V0_Pos значение FVector2D(448.0f, 228.0f)
218     Записывает в SingleTri.V1_Pos значение FVector2D(548.0f, 248.0f)
219     Записывает в SingleTri.V2_Pos значение FVector2D(538.0f, 408.0f)
220     Записывает в SingleTri.V0_UV значение FVector2D(0.0f, 1.0f)
221     Записывает в SingleTri.V1_UV значение FVector2D(0.0f, 0.0f)
222     Записывает в SingleTri.V2_UV значение FVector2D(1.0f, 0.0f)
223     Вызывает TriangleList.Add(SingleTri)
224     Объявляет — FCanvasTriangleItem TriItemList(TriangleList, nullptr);
225     Записывает в TriItemList.MaterialRenderProxy значение TestMaterial->GetRenderProxy()
226     Вызывает TriItemList.Draw(Canvas)
237 Объявляет — UTexture* SelectedTexture = GEditor->GetSelectedObjects()->GetTop<UTexture>();
238 Если ( ( SelectedTexture ) && ( bShowTiles == true ))
241   Объявляет — FCanvasTileItem TileItem( FVector2D( 128.0f,128.0f ), SelectedTexture->GetResource(), FLinearColor::White );
242   Вызывает TileItem.Draw( Canvas )
243   Записывает в TileItem.Size значение FVector2D( 32.0f,32.0f )
244   Записывает в TileItem.Position значение FVector2D( 16.0f,16.0f )
245   Вызывает TileItem.Draw( Canvas )
248   Записывает в TileItem.Size значение FVector2D( 64.0f,64.0f )
249   Записывает в TileItem.UV0 значение FVector2D( 0.0f, 0.0f )
250   Записывает в TileItem.UV1 значение FVector2D( 1.0f, 1.0f )
251   Записывает в TileItem.Position значение FVector2D( 256.0f,16.0f )
252   Вызывает TileItem.Draw( Canvas )
255   Записывает в TileItem.Size значение FVector2D( 64.0f,64.0f )
256   Записывает в TileItem.UV0 значение FVector2D( 0.0f, 0.0f )
257   Записывает в TileItem.UV1 значение FVector2D( 1.0f, -1.0f )
258   Записывает в TileItem.Position значение FVector2D( 356.0f,16.0f )
259   Вызывает TileItem.Draw( Canvas )
262   Записывает в TileItem.Size значение FVector2D( 64.0f,64.0f )
263   Записывает в TileItem.UV0 значение FVector2D( 0.0f, 0.0f )
264   Записывает в TileItem.UV1 значение FVector2D( -1.0f, 1.0f )
265   Записывает в TileItem.Position значение FVector2D( 456.0f,16.0f )
266   Вызывает TileItem.Draw( Canvas )
269   Записывает в TileItem.Size значение FVector2D( 64.0f,64.0f )
270   Записывает в TileItem.UV0 значение FVector2D( 0.0f, 0.0f )
271   Записывает в TileItem.UV1 значение FVector2D( -1.0f, -1.0f )
272   Записывает в TileItem.Position значение FVector2D( 556.0f,16.0f )
273   Вызывает TileItem.Draw( Canvas )
276   Записывает в TileItem.Size значение FVector2D( 96.0f,96.0f )
277   Записывает в TileItem.UV0 значение FVector2D( 0.0f, 0.0f )
278   Записывает в TileItem.UV1 значение FVector2D( 1.0f, 1.0f )
279   Записывает в TileItem.Position значение FVector2D( 400.0f,264.0f )
280   Записывает в TileItem.Rotation.Yaw значение TestLine.Testangle
281   Вызывает TileItem.Draw( Canvas )
284   Записывает в TileItem.Size значение FVector2D( 128.0f, 128.0f )
285   Записывает в TileItem.UV0 значение FVector2D( 0.0f, 0.0f )
286   Записывает в TileItem.UV1 значение FVector2D( 1.0f, 1.0f )
287   Записывает в TileItem.Position значение FVector2D( 600.0f,264.0f )
288   Записывает в TileItem.Rotation.Yaw значение 360.0f - TestLine.Testangle
289   Записывает в TileItem.PivotPoint значение FVector2D( 0.5f, 0.5f )
290   Вызывает TileItem.Draw( Canvas )
292   Записывает в TestLine.Testangle значение FMath::Fmod( TestLine.Testangle + 2.0f, 360.0f )
```

<a id="sym-1359479"></a>

## FCanvasTileItem::FCanvasTileItem

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 308 · function

```
FCanvasTileItem::FCanvasTileItem(const FVector2D & InPosition,const FTexture * InTexture,const FLinearColor & InColor)
```

AST · строки 308–323

```
309 Инициализирует — : FCanvasItem(InPosition) , Z(1.0f) , UV0(0.0f, 0.0f) , UV1(1.0f, 1.0f) , Texture(InTexture) , MaterialRenderProxy(nullptr) , Rotation(ForceInitToZero) , PivotPoint(FVector2D::ZeroVector)
318 Вызывает SetColor(InColor)
320 Вызывает check(InTexture)
321 Записывает в Size.X значение InTexture->GetSizeX()
322 Записывает в Size.Y значение InTexture->GetSizeY()
```

<a id="sym-1359480"></a>

## FCanvasTileItem::FCanvasTileItem

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 325 · function

```
FCanvasTileItem::FCanvasTileItem(const FVector2D & InPosition,const FTexture * InTexture,const FVector2D & InSize,const FLinearColor & InColor)
```

AST · строки 325–339

```
326 Инициализирует — : FCanvasItem(InPosition) , Size(InSize) , Z(1.0f) , UV0(0.0f, 0.0f) , UV1(1.0f, 1.0f) , Texture(InTexture) , MaterialRenderProxy(nullptr) , Rotation(ForceInitToZero) , PivotPoint(FVector2D::ZeroVector)
336 Вызывает SetColor(InColor)
338 Вызывает check(InTexture)
```

<a id="sym-1359481"></a>

## FCanvasTileItem::FCanvasTileItem

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 341 · function

```
FCanvasTileItem::FCanvasTileItem(const FVector2D & InPosition,const FVector2D & InSize,const FLinearColor & InColor)
```

AST · строки 341–353

```
342 Инициализирует — : FCanvasItem( InPosition ) , Size( InSize ) , Z( 1.0f ) , UV0( 0.0f, 0.0f ) , UV1( 1.0f, 1.0f ) , Texture( GWhiteTexture ) , MaterialRenderProxy( nullptr ) , Rotation( ForceInitToZero ) , PivotPoint( FVector2D::ZeroVector )
352 Вызывает SetColor( InColor )
```

<a id="sym-1359482"></a>

## FCanvasTileItem::FCanvasTileItem

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 355 · function

```
FCanvasTileItem::FCanvasTileItem(const FVector2D & InPosition,const FTexture * InTexture,const FVector2D & InUV0,const FVector2D & InUV1,const FLinearColor & InColor)
```

AST · строки 355–371

```
356 Инициализирует — : FCanvasItem(InPosition) , Z(1.0f) , UV0(InUV0) , UV1(InUV1) , Texture(InTexture) , MaterialRenderProxy(nullptr) , Rotation(ForceInitToZero) , PivotPoint(FVector2D::ZeroVector)
365 Вызывает SetColor(InColor)
367 Вызывает check(InTexture)
369 Записывает в Size.X значение InTexture->GetSizeX()
370 Записывает в Size.Y значение InTexture->GetSizeY()
```

<a id="sym-1359483"></a>

## FCanvasTileItem::FCanvasTileItem

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 373 · function

```
FCanvasTileItem::FCanvasTileItem(const FVector2D & InPosition,const FTexture * InTexture,const FVector2D & InSize,const FVector2D & InUV0,const FVector2D & InUV1,const FLinearColor & InColor)
```

AST · строки 373–387

```
374 Инициализирует — : FCanvasItem(InPosition) , Size(InSize) , Z(1.0f) , UV0(InUV0) , UV1(InUV1) , Texture(InTexture) , MaterialRenderProxy(nullptr) , Rotation(ForceInitToZero) , PivotPoint(FVector2D::ZeroVector)
384 Вызывает SetColor(InColor)
386 Вызывает check(InTexture != nullptr)
```

<a id="sym-1359484"></a>

## FCanvasTileItem::FCanvasTileItem

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 389 · function

```
FCanvasTileItem::FCanvasTileItem(const FVector2D & InPosition,const FMaterialRenderProxy * InMaterialRenderProxy,const FVector2D & InSize)
```

AST · строки 389–402

```
390 Инициализирует — : FCanvasItem(InPosition) , Size(InSize) , Z(1.0f) , UV0(0.0f, 0.0f) , UV1(1.0f, 1.0f) , Texture(nullptr) , MaterialRenderProxy(InMaterialRenderProxy) , Rotation(ForceInitToZero) , PivotPoint(FVector2D::ZeroVector)
401 Вызывает check(InMaterialRenderProxy)
```

<a id="sym-1359485"></a>

## FCanvasTileItem::FCanvasTileItem

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 404 · function

```
FCanvasTileItem::FCanvasTileItem(const FVector2D & InPosition,const FMaterialRenderProxy * InMaterialRenderProxy,const FVector2D & InSize,const FVector2D & InUV0,const FVector2D & InUV1)
```

AST · строки 404–417

```
405 Инициализирует — : FCanvasItem(InPosition) , Size(InSize) , Z(1.0f) , UV0(InUV0) , UV1(InUV1) , Texture(nullptr) , MaterialRenderProxy(InMaterialRenderProxy) , Rotation(ForceInitToZero) , PivotPoint(FVector2D::ZeroVector)
416 Вызывает check(InMaterialRenderProxy)
```

<a id="sym-1359486"></a>

## FCanvasTileItem::Draw

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 419 · function

```
void FCanvasTileItem::Draw(class FCanvas * InCanvas)
```

AST · строки 419–491

```
422 Если ( Rotation.IsZero() == false )
424   Объявляет — FVector AnchorPos( Size.X * PivotPoint.X, Size.Y * PivotPoint.Y, 0.0f );
425   Объявляет — FRotationMatrix RotMatrix( Rotation );
426   Объявляет — FMatrix TransformMatrix;
427   Записывает в TransformMatrix значение FTranslationMatrix(-AnchorPos) * RotMatrix * FTranslationMatrix(AnchorPos)
429   Объявляет — FVector TestPos( Position.X, Position.Y, 0.0f );
431   Объявляет — FMatrix FinalTransform = FTranslationMatrix(-TestPos) * TransformMatrix * FTranslationMatrix( TestPos );
433   Вызывает InCanvas->PushRelativeTransform(FinalTransform)
437 Если ( Texture )
439   Вызывает SCOPE_CYCLE_COUNTER(STAT_Canvas_TileTextureItemTime)
441   Объявляет — FLinearColor ActualColor = Color;
442   Обновляет ActualColor.A операцией *= с InCanvas->AlphaModulate
443   Объявляет — const FTexture* FinalTexture = Texture;
444   Объявляет — FBatchedElements* BatchedElements = InCanvas->GetBatchedElements(FCanvas::ET_Triangle, BatchedElementParameters, FinalTexture, BlendMode);
445   Объявляет — FHitProxyId HitProxyId = InCanvas->GetHitProxyId();
448   Объявляет — float Left, Top, Right, Bottom;
449   Записывает в Left значение Position.X * Z
450   Записывает в Top значение Position.Y * Z
451   Записывает в Right значение ( Position.X + Size.X ) * Z
452   Записывает в Bottom значение ( Position.Y + Size.Y ) * Z
454   Объявляет — int32 V00 = BatchedElements->AddVertexf( FVector4f( Left, Top, 0.0f, Z ), FVector2f( UV0.X, UV0.Y ), ActualColor, HitProxyId );
459   Объявляет — int32 V10 = BatchedElements->AddVertexf( FVector4f( Right, Top, 0.0f, Z ), FVector2f( UV1.X, UV0.Y ), ActualColor, HitProxyId );
464   Объявляет — int32 V01 = BatchedElements->AddVertexf( FVector4f( Left, Bottom, 0.0f, Z ), FVector2f( UV0.X, UV1.Y ), ActualColor, HitProxyId );
469   Объявляет — int32 V11 = BatchedElements->AddVertexf( FVector4f(Right, Bottom, 0.0f, Z ), FVector2f( UV1.X, UV1.Y ), ActualColor, HitProxyId);
475   Вызывает BatchedElements->AddTriangleExtensive( V00, V10, V11, BatchedElementParameters, FinalTexture, BlendMode )
476   Вызывает BatchedElements->AddTriangleExtensive( V00, V11, V01, BatchedElementParameters, FinalTexture, BlendMode )
478 Иначе
480   Вызывает SCOPE_CYCLE_COUNTER(STAT_Canvas_TileMaterialItemTime)
481   Вызывает RenderMaterialTile( InCanvas, Position )
485 Если ( Rotation.IsZero() == false )
487   Вызывает InCanvas->PopTransform()
```

<a id="sym-1359487"></a>

## FCanvasTileItem::RenderMaterialTile

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 494 · function

```
void FCanvasTileItem::RenderMaterialTile(class FCanvas * InCanvas,const FVector2D & InPosition)
```

AST · строки 494–521

```
497 Объявляет — FCanvas::FCanvasSortElement& SortElement = InCanvas->GetSortElement(InCanvas->TopDepthSortKey());
499 Объявляет — FCanvasTileRendererItem* RenderBatch = nullptr;
501 Объявляет — const FCanvas::FTransformEntry& TopTransformEntry = InCanvas->GetTransformStack().Top();
504 Если ( SortElement.RenderBatchArray.Num() > 0 )
506   Вызывает checkSlow( SortElement.RenderBatchArray.Last() )
507   Записывает в RenderBatch значение SortElement.RenderBatchArray.Last()->GetCanvasTileRendererItem()
510 Если ( RenderBatch == nullptr || !RenderBatch->IsMatch(MaterialRenderProxy,TopTransformEntry) )
513   Вызывает INC_DWORD_STAT(STAT_Canvas_NumBatchesCreated)
515   Записывает в RenderBatch значение new FCanvasTileRendererItem(InCanvas->GetFeatureLevel(), MaterialRenderProxy,TopTransformEntry,bFreezeTime )
516   Вызывает SortElement.RenderBatchArray.Add(RenderBatch)
518 Объявляет — FHitProxyId HitProxyId = InCanvas->GetHitProxyId();
520 Вызывает RenderBatch->AddTile( InPosition.X, InPosition.Y ,Size.X, Size.Y, UV0.X, UV0.Y, UV1.X-UV0.X, UV1.Y-UV0.Y, HitProxyId, Color.ToFColor(true))
```

<a id="sym-1359488"></a>

## FCanvasBorderItem::Draw

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 524 · function

```
void FCanvasBorderItem::Draw(class FCanvas * InCanvas)
```

AST · строки 524–833

```
527 Если ( Rotation.IsZero() == false )
529   Объявляет — FVector AnchorPos( Size.X * PivotPoint.X, Size.Y * PivotPoint.Y, 0.0f );
530   Объявляет — FRotationMatrix RotMatrix( Rotation );
531   Объявляет — FMatrix TransformMatrix;
532   Записывает в TransformMatrix значение FTranslationMatrix(-AnchorPos) * RotMatrix * FTranslationMatrix(AnchorPos)
534   Объявляет — FVector TestPos( Position.X, Position.Y, 0.0f );
536   Объявляет — FMatrix FinalTransform = FTranslationMatrix(-TestPos) * TransformMatrix * FTranslationMatrix( TestPos );
538   Вызывает InCanvas->PushRelativeTransform(FinalTransform)
542 Если ( BorderTexture )
544   Вызывает SCOPE_CYCLE_COUNTER(STAT_Canvas_BorderItemTime)
546   Объявляет — FLinearColor ActualColor = Color;
547   Обновляет ActualColor.A операцией *= с InCanvas->AlphaModulate
548   Объявляет — const FTexture* const CornersTexture = BorderTexture;
549   Объявляет — const FTexture* const BackTexture = BackgroundTexture ? BackgroundTexture : GWhiteTexture;
550   Объявляет — const FTexture* const LeftTexture = BorderLeftTexture ? BorderLeftTexture : GWhiteTexture;
551   Объявляет — const FTexture* const RightTexture = BorderRightTexture ? BorderRightTexture : GWhiteTexture;
552   Объявляет — const FTexture* const TopTexture = BorderTopTexture ? BorderTopTexture : GWhiteTexture;
553   Объявляет — const FTexture* const BottomTexture = BorderBottomTexture ? BorderBottomTexture : GWhiteTexture;
554   Объявляет — FBatchedElements* BatchedElements = InCanvas->GetBatchedElements(FCanvas::ET_Triangle, BatchedElementParameters, CornersTexture, BlendMode);
555   Объявляет — FHitProxyId HitProxyId = InCanvas->GetHitProxyId();
558   Объявляет — float Left, Top, Right, Bottom;
559   Записывает в Left значение Position.X * Z
560   Записывает в Top значение Position.Y * Z
561   Записывает в Right значение ( Position.X + Size.X ) * Z
562   Записывает в Bottom значение ( Position.Y + Size.Y ) * Z
564   Объявляет — const float BorderLeftDrawSizeX = LeftTexture->GetSizeX()*BorderScale.X;
565   Объявляет — const float BorderLeftDrawSizeY = LeftTexture->GetSizeY()*BorderScale.Y;
566   Объявляет — const float BorderTopDrawSizeX = TopTexture->GetSizeX()*BorderScale.X;
567   Объявляет — const float BorderTopDrawSizeY = TopTexture->GetSizeY()*BorderScale.Y;
568   Объявляет — const float BorderRightDrawSizeX = RightTexture->GetSizeX()*BorderScale.X;
569   Объявляет — const float BorderRightDrawSizeY = RightTexture->GetSizeY()*BorderScale.Y;
570   Объявляет — const float BorderBottomDrawSizeX = BottomTexture->GetSizeX()*BorderScale.X;
571   Объявляет — const float BorderBottomDrawSizeY = BottomTexture->GetSizeY()*BorderScale.Y;
573   Объявляет — const float BackgroundTilingX = (Right-Left)/(BackTexture->GetSizeX()*BackgroundScale.X);
574   Объявляет — const float BackgroundTilingY = (Bottom-Top)/(BackTexture->GetSizeY()*BackgroundScale.Y);
576   Объявляет — const int32 NumElements = 9;
577   Вызывает BatchedElements->ReserveVertices(4 * NumElements)
580   Объявляет — int32 V00 = BatchedElements->AddVertexf( FVector4f( Left + BorderLeftDrawSizeX, Top + BorderTopDrawSizeY, 0.0f, Z ), FVector2f( 0, 0 ), ActualColor, HitProxyId );
585   Объявляет — int32 V10 = BatchedElements->AddVertexf( FVector4f( Right - BorderRightDrawSizeX, Top + BorderTopDrawSizeY, 0.0f, Z ), FVector2f( BackgroundTilingX, 0 ), ActualColor, HitProxyId );
590   Объявляет — int32 V01 = BatchedElements->AddVertexf( FVector4f( Left + BorderLeftDrawSizeX, Bottom - BorderBottomDrawSizeY, 0.0f, Z ), FVector2f( 0, BackgroundTilingY ), ActualColor, HitProxyId );
595   Объявляет — int32 V11 = BatchedElements->AddVertexf( FVector4f(Right - BorderRightDrawSizeX, Bottom - BorderBottomDrawSizeY, 0.0f, Z ), FVector2f( BackgroundTilingX, BackgroundTilingY ), ActualColor, HitProxyId);
601   Вызывает BatchedElements->AddTriangleExtensive( V00, V10, V11, BatchedElementParameters, BackTexture, BlendMode )
602   Вызывает BatchedElements->AddTriangleExtensive( V00, V11, V01, BatchedElementParameters, BackTexture, BlendMode )
605   Объявляет — const float BorderTextureWidth = BorderTexture->GetSizeX() * (BorderUV1.X - BorderUV0.X);
606   Объявляет — const float BorderTextureHeight = BorderTexture->GetSizeY() * (BorderUV1.Y - BorderUV0.Y);
607   Объявляет — const float CornerDrawWidth = BorderTextureWidth * CornerSize.X * BorderScale.X;
608   Объявляет — const float CornerDrawHeight = BorderTextureHeight * CornerSize.Y * BorderScale.Y;
611   Записывает в V00 значение BatchedElements->AddVertexf( FVector4f( Left, Top, 0.0f, Z ), FVector2f( BorderUV0.X, BorderUV0.Y ), ActualColor, HitProxyId )
616   Записывает в V10 значение BatchedElements->AddVertexf( FVector4f( Left + CornerDrawWidth, Top, 0.0f, Z ), FVector2f( BorderUV1.X*CornerSize.X, BorderUV0.Y ), ActualColor, HitProxyId )
621   Записывает в V01 значение BatchedElements->AddVertexf( FVector4f( Left, Top + CornerDrawHeight, 0.0f, Z ), FVector2f( BorderUV0.X, BorderUV1.Y*CornerSize.Y ), ActualColor, HitProxyId )
626   Записывает в V11 значение BatchedElements->AddVertexf( FVector4f( Left + CornerDrawWidth, Top + CornerDrawHeight, 0.0f, Z ), FVector2f( BorderUV1.X*CornerSize.X, BorderUV1.Y*CornerSize.Y ), ActualColor, HitProxyId)
632   Вызывает BatchedElements->AddTriangleExtensive( V00, V10, V11, BatchedElementParameters, CornersTexture, BlendMode )
633   Вызывает BatchedElements->AddTriangleExtensive( V00, V11, V01, BatchedElementParameters, CornersTexture, BlendMode )
636   Записывает в V00 значение BatchedElements->AddVertexf( FVector4f( Right - CornerDrawWidth, Top, 0.0f, Z ), FVector2f( BorderUV1.X - (BorderUV1.X - BorderUV0.X)*CornerSize.X, BorderUV0.Y ), ActualColor, HitProxyId )
641   Записывает в V10 значение BatchedElements->AddVertexf( FVector4f( Right, Top, 0.0f, Z ), FVector2f( BorderUV1.X, BorderUV0.Y ), ActualColor, HitProxyId )
646   Записывает в V01 значение BatchedElements->AddVertexf( FVector4f( Right - CornerDrawWidth, Top + CornerDrawHeight, 0.0f, Z ), FVector2f( BorderUV1.X - (BorderUV1.X - BorderUV0.X)*CornerSize.X, BorderUV1.Y*CornerSize.Y ), ActualColor, HitProxyId )
651   Записывает в V11 значение BatchedElements->AddVertexf( FVector4f( Right, Top + CornerDrawHeight, 0.0f, Z ), FVector2f( BorderUV1.X, BorderUV1.Y*CornerSize.Y ), ActualColor, HitProxyId)
657   Вызывает BatchedElements->AddTriangleExtensive( V00, V10, V11, BatchedElementParameters, CornersTexture, BlendMode )
658   Вызывает BatchedElements->AddTriangleExtensive( V00, V11, V01, BatchedElementParameters, CornersTexture, BlendMode )
661   Записывает в V00 значение BatchedElements->AddVertexf( FVector4f( Left, Bottom - CornerDrawHeight, 0.0f, Z ), FVector2f( BorderUV0.X, BorderUV1.Y - (BorderUV1.Y - BorderUV0.Y)*CornerSize.Y), ActualColor, HitProxyId )
666   Записывает в V10 значение BatchedElements->AddVertexf( FVector4f( Left + CornerDrawWidth, Bottom - CornerDrawHeight, 0.0f, Z ), FVector2f( BorderUV1.X*CornerSize.X, BorderUV1.Y - (BorderUV1.Y - BorderUV0.Y)*CornerSize.Y ), ActualColor, HitProxyId )
671   Записывает в V01 значение BatchedElements->AddVertexf( FVector4f( Left, Bottom, 0.0f, Z ), FVector2f( BorderUV0.X, BorderUV1.Y ), ActualColor, HitProxyId )
676   Записывает в V11 значение BatchedElements->AddVertexf( FVector4f( Left + CornerDrawWidth, Bottom, 0.0f, Z ), FVector2f( BorderUV1.X*CornerSize.X, BorderUV1.Y), ActualColor, HitProxyId)
682   Вызывает BatchedElements->AddTriangleExtensive( V00, V10, V11, BatchedElementParameters, CornersTexture, BlendMode )
683   Вызывает BatchedElements->AddTriangleExtensive( V00, V11, V01, BatchedElementParameters, CornersTexture, BlendMode )
686   Записывает в V00 значение BatchedElements->AddVertexf( FVector4f( Right - CornerDrawWidth, Bottom - CornerDrawHeight, 0.0f, Z ), FVector2f( BorderUV1.X - (BorderUV1.X - BorderUV0.X)*CornerSize.X, BorderUV1.Y - (BorderUV1.Y - BorderUV0.Y)*CornerSize.Y ), ActualColor, HitProxyId )
691   Записывает в V10 значение BatchedElements->AddVertexf( FVector4f( Right, Bottom - CornerDrawHeight, 0.0f, Z ), FVector2f( BorderUV1.X, BorderUV1.Y - (BorderUV1.Y - BorderUV0.Y)*CornerSize.Y ), ActualColor, HitProxyId )
696   Записывает в V01 значение BatchedElements->AddVertexf( FVector4f( Right - CornerDrawWidth, Bottom, 0.0f, Z ), FVector2f( BorderUV1.X - (BorderUV1.X - BorderUV0.X)*CornerSize.X, BorderUV1.Y ), ActualColor, HitProxyId )
701   Записывает в V11 значение BatchedElements->AddVertexf( FVector4f( Right, Bottom, 0.0f, Z ), FVector2f( BorderUV1.X, BorderUV1.Y ), ActualColor, HitProxyId)
707   Вызывает BatchedElements->AddTriangleExtensive( V00, V10, V11, BatchedElementParameters, CornersTexture, BlendMode )
708   Вызывает BatchedElements->AddTriangleExtensive( V00, V11, V01, BatchedElementParameters, CornersTexture, BlendMode )
710   Объявляет — const float BorderLeft = Left + CornerDrawWidth;
711   Объявляет — const float BorderRight = Right - CornerDrawWidth;
712   Объявляет — const float BorderTop = Top + CornerDrawHeight;
713   Объявляет — const float BorderBottom = Bottom - CornerDrawHeight;
716   Объявляет — const float TopFrameTilingX = (BorderRight-BorderLeft)/BorderTopDrawSizeX;
718   Записывает в V00 значение BatchedElements->AddVertexf( FVector4f( BorderLeft, Top, 0.0f, Z ), FVector2f( 0, 0 ), ActualColor, HitProxyId )
723   Записывает в V10 значение BatchedElements->AddVertexf( FVector4f( BorderRight, Top, 0.0f, Z ), FVector2f( TopFrameTilingX , 0 ), ActualColor, HitProxyId )
728   Записывает в V01 значение BatchedElements->AddVertexf( FVector4f( BorderLeft, Top + BorderTopDrawSizeY, 0.0f, Z ), FVector2f( 0, 1.0f ), ActualColor, HitProxyId )
733   Записывает в V11 значение BatchedElements->AddVertexf( FVector4f( BorderRight, Top + BorderTopDrawSizeY, 0.0f, Z ), FVector2f( TopFrameTilingX, 1.0f ), ActualColor, HitProxyId)
739   Вызывает BatchedElements->AddTriangleExtensive( V00, V10, V11, BatchedElementParameters, TopTexture, BlendMode )
740   Вызывает BatchedElements->AddTriangleExtensive( V00, V11, V01, BatchedElementParameters, TopTexture, BlendMode )
743   Объявляет — const float BottomFrameTilingX = (BorderRight-BorderLeft)/BorderBottomDrawSizeX;
745   Записывает в V00 значение BatchedElements->AddVertexf( FVector4f( BorderLeft, Bottom - BorderBottomDrawSizeY, 0.0f, Z ), FVector2f( 0, 0 ), ActualColor, HitProxyId )
750   Записывает в V10 значение BatchedElements->AddVertexf( FVector4f( BorderRight, Bottom - BorderBottomDrawSizeY, 0.0f, Z ), FVector2f( BottomFrameTilingX, 0 ), ActualColor, HitProxyId )
755   Записывает в V01 значение BatchedElements->AddVertexf( FVector4f( BorderLeft, Bottom, 0.0f, Z ), FVector2f( 0, 1.0f ), ActualColor, HitProxyId )
760   Записывает в V11 значение BatchedElements->AddVertexf( FVector4f( BorderRight, Bottom, 0.0f, Z ), FVector2f( BottomFrameTilingX, 1.0f ), ActualColor, HitProxyId)
766   Вызывает BatchedElements->AddTriangleExtensive( V00, V10, V11, BatchedElementParameters, BottomTexture, BlendMode )
767   Вызывает BatchedElements->AddTriangleExtensive( V00, V11, V01, BatchedElementParameters, BottomTexture, BlendMode )
771   Объявляет — const float LeftFrameTilingY = (BorderBottom-BorderTop) / BorderLeftDrawSizeY;
773   Записывает в V00 значение BatchedElements->AddVertexf( FVector4f( Left, BorderTop, 0.0f, Z ), FVector2f( 0, 0 ), ActualColor, HitProxyId )
778   Записывает в V10 значение BatchedElements->AddVertexf( FVector4f( Left + BorderLeftDrawSizeX , BorderTop, 0.0f, Z ), FVector2f( 1.0f, 0 ), ActualColor, HitProxyId )
783   Записывает в V01 значение BatchedElements->AddVertexf( FVector4f( Left, BorderBottom, 0.0f, Z ), FVector2f( 0, LeftFrameTilingY ), ActualColor, HitProxyId )
788   Записывает в V11 значение BatchedElements->AddVertexf( FVector4f( Left + BorderLeftDrawSizeX, BorderBottom, 0.0f, Z ), FVector2f( 1.0f, LeftFrameTilingY ), ActualColor, HitProxyId)
794   Вызывает BatchedElements->AddTriangleExtensive( V00, V10, V11, BatchedElementParameters, LeftTexture, BlendMode )
795   Вызывает BatchedElements->AddTriangleExtensive( V00, V11, V01, BatchedElementParameters, LeftTexture, BlendMode )
799   Объявляет — const float RightFrameTilingY = (BorderBottom-BorderTop)/BorderRightDrawSizeY;
801   Записывает в V00 значение BatchedElements->AddVertexf( FVector4f( Right - BorderRightDrawSizeX, BorderTop, 0.0f, Z ), FVector2f( 0, 0 ), ActualColor, HitProxyId )
806   Записывает в V10 значение BatchedElements->AddVertexf( FVector4f( Right, BorderTop, 0.0f, Z ), FVector2f( 1.0f , 0 ), ActualColor, HitProxyId )
811   Записывает в V01 значение BatchedElements->AddVertexf( FVector4f( Right - BorderRightDrawSizeX, BorderBottom, 0.0f, Z ), FVector2f( 0, RightFrameTilingY ), ActualColor, HitProxyId )
816   Записывает в V11 значение BatchedElements->AddVertexf( FVector4f( Right, BorderBottom, 0.0f, Z ), FVector2f( 1.0f, RightFrameTilingY ), ActualColor, HitProxyId)
822   Вызывает BatchedElements->AddTriangleExtensive( V00, V10, V11, BatchedElementParameters, RightTexture, BlendMode )
823   Вызывает BatchedElements->AddTriangleExtensive( V00, V11, V01, BatchedElementParameters, RightTexture, BlendMode )
828 Если ( Rotation.IsZero() == false )
830   Вызывает InCanvas->PopTransform()
```

<a id="sym-1359489"></a>

## FCanvasTextItemBase::FCanvasTextItemBase

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 835 · function

```
FCanvasTextItemBase::FCanvasTextItemBase(const FVector2D & InPosition,const FLinearColor & InColor)
```

AST · строки 835–852

```
836 Инициализирует — : FCanvasItem( InPosition ) , HorizSpacingAdjust( 0.0f ) , Depth( 1.0f ) , ShadowColor( FLinearColor::Black ) , ShadowOffset( FVector2D::ZeroVector ) , DrawnSize( FVector2D::ZeroVector ) , bCentreX( false ) , bCentreY( false ) , bOutlined( false ) , OutlineColor( FLinearColor::Black ) , bDontCorrectStereoscopic( true ) , TileItem( InPosition, FVector2D::ZeroVector, InColor )
849 Вызывает SetColor( InColor )
850 Вызывает Scale.Set( 1.0f, 1.0f )
851 Записывает в BlendMode значение SE_BLEND_Translucent
```

<a id="sym-1359490"></a>

## FCanvasTextItemBase::~FCanvasTextItemBase

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 854 · prototype

```
FCanvasTextItemBase::~FCanvasTextItemBase()
```

Явное объявление · строки 854–854

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1359491"></a>

## FCanvasTextItemBase::Draw

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 856 · function

```
void FCanvasTextItemBase::Draw(class FCanvas * InCanvas)
```

AST · строки 856–943

```
858 Вызывает SCOPE_CYCLE_COUNTER(STAT_Canvas_TextItemTime)
860 Если (InCanvas == nullptr || !HasValidText())
862   Завершает вызов без значения
865 Объявляет — bool bHasShadow = FontRenderInfo.bEnableShadow;
866 Если ( bHasShadow && ShadowOffset.SizeSquared() == 0.0f )
869   Вызывает EnableShadow( FLinearColor::Black )
872 Объявляет — const bool bWriteAlpha = InCanvas->IsWriteDestinationAlphaSet();
873 Записывает в BlendMode значение GetTextBlendMode( bHasShadow )
874 Если (InCanvas->IsUsingInternalTexture() || bWriteAlpha)
876   Записывает в BlendMode значение SE_BLEND_TranslucentAlphaOnlyWriteAlpha
879 Объявляет — const float DPIScale = InCanvas->GetDPIScale();
881 Объявляет — FVector2D DrawPos( Position.X * DPIScale, Position.Y * DPIScale);
884 Если ( ( bCentreX || bCentreY ) || ( !bDontCorrectStereoscopic ) )
886   Объявляет — const FVector2D MeasuredTextSize = GetTextSize(DPIScale);
889   Если ( bCentreX || bCentreY )
892     Если ( bCentreX )
894       Обновляет DrawPos.X операцией -= с (int)( MeasuredTextSize.X / 2 )
896     Если ( bCentreY )
898       Обновляет DrawPos.Y операцией -= с (int)( MeasuredTextSize.Y / 2 )
903   Объявляет — const bool CorrectStereo = !bDontCorrectStereoscopic && GEngine->IsStereoscopic3D();
904   Если ( CorrectStereo )
906     Объявляет — const FVector2D StereoOutlineBoxSize( 2.0f, 2.0f );
907     Записывает в TileItem.MaterialRenderProxy значение GEngine->RemoveSurfaceMaterial->GetRenderProxy()
908     Записывает в TileItem.Position значение DrawPos - StereoOutlineBoxSize
909     Объявляет — const FVector2D CorrectionSize = MeasuredTextSize + StereoOutlineBoxSize + StereoOutlineBoxSize;
910     Записывает в TileItem.Size значение CorrectionSize
911     Записывает в TileItem.bFreezeTime значение true
912     Вызывает TileItem.Draw( InCanvas )
916 Объявляет — TArray<FTextEffect, TFixedAllocator<6>> TextEffects;
918 Объявляет — const auto ModulateColor = [InCanvas, this](FLinearColor InColor) { InColor.A = Color.A; // Copy the Alpha from the shadow otherwise if we fade the text the shadow wont fade - which is almost certainly not what we will want. InColor.A *= InCanvas->AlphaModulate; return InColor; };
927 Если (bHasShadow)
929   Вызывает TextEffects.Add({ FVector2f{ShadowOffset * DPIScale}, ModulateColor(ShadowColor) })
932 Если ( bOutlined )
934   Объявляет — const FLinearColor DrawColor = ModulateColor(OutlineColor);
935   Вызывает TextEffects.Add({ FVector2f(-1.0f, -1.0f), OutlineColor })
936   Вызывает TextEffects.Add({ FVector2f(-1.0f, 1.0f), OutlineColor })
937   Вызывает TextEffects.Add({ FVector2f(1.0f, 1.0f), OutlineColor })
938   Вызывает TextEffects.Add({ FVector2f(1.0f, -1.0f), OutlineColor })
941 Объявляет — const FLinearColor DrawColor = ModulateColor(Color);
942 Вызывает DrawStringInternal( InCanvas, DrawPos, DrawColor, TextEffects)
```

<a id="sym-1359492"></a>

## FCanvasTextItemBase::Draw::__anon90c305a20102

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 919 · function

```
FCanvasTextItemBase::Draw::__anon90c305a20102(FLinearColor InColor)
```

Лямбда AST · строки 919–924

```
918 Захват лямбды — [InCanvas, this]
920 Записывает в InColor.A значение Color.A
922 Обновляет InColor.A операцией *= с InCanvas->AlphaModulate
923 Возвращает InColor
```

<a id="sym-1359493"></a>

## FCanvasSimpleTextItem::GetFontCacheType

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 945 · function

```
EFontCacheType FCanvasSimpleTextItem::GetFontCacheType() const
```

AST · строки 945–948

```
947 Возвращает Font->FontCacheType
```

<a id="sym-1359494"></a>

## FCanvasSimpleTextItem::HasValidText

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 951 · function

```
bool FCanvasSimpleTextItem::HasValidText() const
```

Результат определяет оператор != для левого операнда Font и правого операнда nullptr.

AST · строки 951–954

```
953 Возвращает Font != nullptr
```

<a id="sym-1359495"></a>

## FCanvasSimpleTextItem::GetTextBlendMode

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 956 · function

```
ESimpleElementBlendMode FCanvasSimpleTextItem::GetTextBlendMode(const bool bHasShadow) const
```

AST · строки 956–979

```
958 Объявляет — ESimpleElementBlendMode BlendModeToUse = BlendMode;
959 Если (Font->ImportOptions.bUseDistanceFieldAlpha)
962   Выбор ветви — switch(BlendMode)
964     Ветка SE_BLEND_Translucent
965       Записывает в BlendModeToUse значение (bHasShadow) ? SE_BLEND_TranslucentDistanceFieldShadowed : SE_BLEND_TranslucentDistanceField
966       Выходит из ближайшего цикла или switch — break;
967     Ветка SE_BLEND_Masked
968       Записывает в BlendModeToUse значение (bHasShadow) ? SE_BLEND_MaskedDistanceFieldShadowed : SE_BLEND_MaskedDistanceField
969       Выходит из ближайшего цикла или switch — break;
972 Если (GetFontCacheType() == EFontCacheType::Runtime)
975   Вызывает check(BlendModeToUse == SE_BLEND_Translucent || BlendModeToUse == SE_BLEND_TranslucentAlphaOnly || BlendModeToUse == SE_BLEND_TranslucentAlphaOnlyWriteAlpha)
976   Записывает в BlendModeToUse значение SE_BLEND_TranslucentAlphaOnly
978 Возвращает BlendModeToUse
```

<a id="sym-1359496"></a>

## FCanvasSimpleTextItem::GetTextSizeInternal

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 981 · function

```
FVector2D FCanvasSimpleTextItem::GetTextSizeInternal(FStringView Text,float DPIScale) const
```

AST · строки 981–1007

```
983 Объявляет — FVector2D MeasuredTextSize = FVector2D::ZeroVector;
984 Выбор ветви — switch( GetFontCacheType() )
986   Ветка EFontCacheType::Offline
988     Объявляет — FTextSizingParameters Parameters( Font, Scale.X ,Scale.Y );
989     Вызывает UCanvas::CanvasStringSize( Parameters, Text)
990     Записывает в MeasuredTextSize.X значение Parameters.DrawXL
991     Записывает в MeasuredTextSize.Y значение Parameters.DrawYL
993     Выходит из ближайшего цикла или switch — break;
995   Ветка EFontCacheType::Runtime
997     Объявляет — const FSlateFontInfo LegacyFontInfo = (SlateFontInfo.IsSet()) ? SlateFontInfo.GetValue() : Font->GetLegacySlateFontInfo();
998     Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
999     Записывает в MeasuredTextSize значение FontMeasure->Measure(Text, LegacyFontInfo, DPIScale) * Scale
1001     Выходит из ближайшего цикла или switch — break;
1003   Ветка default
1004     Выходит из ближайшего цикла или switch — break;
1006 Возвращает MeasuredTextSize
```

<a id="sym-1359497"></a>

## FCanvasSimpleTextItem::DrawStringInternal

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1009 · function

```
void FCanvasSimpleTextItem::DrawStringInternal(FCanvas * InCanvas,FStringView Text,const FVector2D & DrawPos,const FLinearColor & InColor,TArrayView<FTextEffect> TextEffects)
```

AST · строки 1009–1024

```
1011 Выбор ветви — switch(GetFontCacheType())
1013   Ветка EFontCacheType::Offline
1014     Вызывает DrawStringInternal_OfflineCache(InCanvas, Text, DrawPos, InColor, TextEffects)
1015     Выходит из ближайшего цикла или switch — break;
1017   Ветка EFontCacheType::Runtime
1018     Вызывает DrawStringInternal_RuntimeCache(InCanvas, Text, DrawPos, InColor, TextEffects)
1019     Выходит из ближайшего цикла или switch — break;
1021   Ветка default
1022     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1359498"></a>

## FCanvasSimpleTextItem::DrawStringInternal_OfflineCache

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1026 · function

```
void FCanvasSimpleTextItem::DrawStringInternal_OfflineCache(FCanvas * InCanvas,FStringView Text,const FVector2D & DrawPos,const FLinearColor & InColor,TArrayView<FTextEffect> TextEffects)
```

AST с фрагментами · строки 1026–1171

```
1028 Вызывает QUICK_SCOPE_CYCLE_COUNTER(DrawStringInternal_OfflineCache)
1030 Записывает в DrawnSize значение FVector2D::ZeroVector
1033 Если (Text.IsEmpty())
1035   Завершает вызов без значения
1038 Объявляет — FVector2D CurrentPos = FVector2D(ForceInitToZero);
1039 Объявляет — FHitProxyId HitProxyId = InCanvas->GetHitProxyId();
1040 Объявляет — FTexture* LastTexture = nullptr;
1041 Объявляет — UTexture* Texture = nullptr;
1042 Объявляет — FVector2D InvTextureSize(1.0f,1.0f);
1044 Объявляет — const float CharIncrement = ( (float)Font->Kerning + HorizSpacingAdjust ) * Scale.X;
1047 Объявляет — const int32 TextLen = Text.Len();
1048 Цикл — for( int32 i=0; i < TextLen; i++ )
1050   Объявляет — int32 Ch = (int32)Font->RemapChar(Text[i]);
1053   Если (!Font->Characters.IsValidIndex(Ch))
1055     Переходит к следующей итерации — continue;
1058   Объявляет — const FFontCharacter& Char = Font->Characters[Ch];
1060   Если (DrawnSize.Y == 0)
1063     Записывает в DrawnSize.Y значение Font->GetMaxCharHeight() * Scale.Y
1066   Если (FChar::IsLinebreak(Text[i]))
1069     Записывает в CurrentPos.X значение 0.0f
1070     Обновляет CurrentPos.Y операцией += с Font->GetMaxCharHeight() * Scale.Y
1073     Обновляет DrawnSize.Y операцией += с Font->GetMaxCharHeight() * Scale.Y
1076     Переходит к следующей итерации — continue;
1079   Если ( Font->Textures.IsValidIndex(Char.TextureIndex) && (Texture=Font->Textures[Char.TextureIndex])!=nullptr && Texture->GetResource() != nullptr #if WITH_EDITOR && !Texture->IsCompiling() #endif )
1087     Если ( LastTexture != Texture->GetResource() || BatchedElements == nullptr )
1089       Объявляет — FBatchedElementParameters* BatchedElementParams = nullptr;
1090       Записывает в BatchedElements значение InCanvas->GetBatchedElements(FCanvas::ET_Triangle, BatchedElementParams, Texture->GetResource(), BlendMode, FontRenderInfo.GlowInfo, false)
1091       Вызывает check(BatchedElements != nullptr)
1096       Вызывает BatchedElements->ReserveTriangles(TextLen*2,Texture->GetResource(),BlendMode)
1097       Вызывает BatchedElements->ReserveVertices(TextLen*4)
1099       Записывает в InvTextureSize.X значение 1.0f / Texture->GetSurfaceWidth()
1100       Записывает в InvTextureSize.Y значение 1.0f / Texture->GetSurfaceHeight()
1102     Записывает в LastTexture значение Texture->GetResource()
1104     Объявляет — float SizeX = Char.USize * Scale.X;
1105     Объявляет — const float SizeY = Char.VSize * Scale.Y;
1106     Объявляет — const float U = Char.StartU * InvTextureSize.X;
1107     Объявляет — const float V = Char.StartV * InvTextureSize.Y;
1108     Объявляет — const float SizeU = Char.USize * InvTextureSize.X;
1109     Объявляет — const float SizeV = Char.VSize * InvTextureSize.Y;
1111     Объявляет — const auto AddTriangles = [&](const FVector2f& Offset, const FLinearColor& InColor) { const float X = CurrentPos.X + (DrawPos.X + Offset.X); const float Y = CurrentPos.Y + (DrawPos.Y + Offset.Y) + Char.VerticalOffset * Scale.Y; const float Left = X * Depth; const float Top = Y * Depth; const float Right = (X + SizeX) * Depth; const float Bottom = (Y + SizeY) * Depth; int32 V00 = BatchedElements->AddVertexf( FVector4f(Left, Top, 0.f, Depth), FVector2f(U, V), InColor, HitProxyId); int32 V10 = BatchedElements->AddVertexf( FVector4f(Right, Top, 0.0f, Depth), FVector2f(U + SizeU, V), InColor, HitProxyId); int32 V01 = BatchedElements->AddVertexf( FVector4f(Left, Bottom, 0.0f, Depth), FVector2f(U, V + SizeV), InColor, HitProxyId); int32 V11 = BatchedElements->AddVertexf( FVector4f(Right, Bottom, 0.0f, Depth), FVector2f(U + SizeU, V + SizeV), InColor, HitProxyId); BatchedElements->AddTriangle(V00, V10, V11, Texture->GetResource(), BlendMode, FontRenderInfo.GlowInfo); BatchedElements->AddTriangle(V00, V11, V01, Texture->GetResource(), BlendMode, FontRenderInfo.GlowInfo); };
1147     Перебор — for (const FTextEffect& TextEffect : TextEffects)
1149       Вызывает AddTriangles(TextEffect.Offset, TextEffect.Color)
1153     Вызывает AddTriangles(FVector2f::ZeroVector, InColor)
1156     Если (Text.IsValidIndex(i+1) && !FChar::IsWhitespace(Text[i+1]) )
1158       Обновляет SizeX операцией += с CharIncrement
1162     Обновляет CurrentPos.X операцией += с SizeX
1165     Если (CurrentPos.X > DrawnSize.X)
1167       Записывает в DrawnSize.X значение CurrentPos.X
```

<a id="sym-1359499"></a>

## FCanvasSimpleTextItem::DrawStringInternal_OfflineCache::__anon90c305a20202

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1112 · function

```
FCanvasSimpleTextItem::DrawStringInternal_OfflineCache::__anon90c305a20202(const FVector2f& Offset, const FLinearColor& InColor)
```

Лямбда AST · строки 1112–1144

```
1111 Захват лямбды — [&]
1113 Объявляет — const float X = CurrentPos.X + (DrawPos.X + Offset.X);
1114 Объявляет — const float Y = CurrentPos.Y + (DrawPos.Y + Offset.Y) + Char.VerticalOffset * Scale.Y;
1116 Объявляет — const float Left = X * Depth;
1117 Объявляет — const float Top = Y * Depth;
1118 Объявляет — const float Right = (X + SizeX) * Depth;
1119 Объявляет — const float Bottom = (Y + SizeY) * Depth;
1121 Объявляет — int32 V00 = BatchedElements->AddVertexf( FVector4f(Left, Top, 0.f, Depth), FVector2f(U, V), InColor, HitProxyId);
1126 Объявляет — int32 V10 = BatchedElements->AddVertexf( FVector4f(Right, Top, 0.0f, Depth), FVector2f(U + SizeU, V), InColor, HitProxyId);
1131 Объявляет — int32 V01 = BatchedElements->AddVertexf( FVector4f(Left, Bottom, 0.0f, Depth), FVector2f(U, V + SizeV), InColor, HitProxyId);
1136 Объявляет — int32 V11 = BatchedElements->AddVertexf( FVector4f(Right, Bottom, 0.0f, Depth), FVector2f(U + SizeU, V + SizeV), InColor, HitProxyId);
1142 Вызывает BatchedElements->AddTriangle(V00, V10, V11, Texture->GetResource(), BlendMode, FontRenderInfo.GlowInfo)
1143 Вызывает BatchedElements->AddTriangle(V00, V11, V01, Texture->GetResource(), BlendMode, FontRenderInfo.GlowInfo)
```

<a id="sym-1359500"></a>

## FCanvasSimpleTextItem::DrawStringInternal_RuntimeCache

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1173 · function

```
void FCanvasSimpleTextItem::DrawStringInternal_RuntimeCache(FCanvas * InCanvas,FStringView Text,const FVector2D & DrawPos,const FLinearColor & InColor,TArrayView<FTextEffect> TextEffects)
```

AST · строки 1173–1362

```
1175 Вызывает QUICK_SCOPE_CYCLE_COUNTER(DrawStringInternal_RuntimeCache)
1177 Объявляет — const float DPIScale = InCanvas->GetDPIScale();
1179 Записывает в DrawnSize значение FVector2D::ZeroVector
1182 Если (Text.IsEmpty())
1184   Завершает вызов без значения
1187 Объявляет — TSharedPtr<FSlateFontCache> FontCache = FEngineFontServices::Get().GetFontCache();
1188 Если ( !FontCache.IsValid() )
1190   Завершает вызов без значения
1193 Объявляет — const float FontScale = DPIScale;
1194 Объявляет — const FSlateFontInfo LegacyFontInfo = (SlateFontInfo.IsSet()) ? SlateFontInfo.GetValue() : Font->GetLegacySlateFontInfo();
1195 Объявляет — FCharacterList& CharacterList = FontCache->GetCharacterList( LegacyFontInfo, FontScale );
1197 Объявляет — const FHitProxyId HitProxyId = InCanvas->GetHitProxyId();
1199 Объявляет — uint32 FontTextureIndex = 0;
1200 Объявляет — FTextureResource* FontTexture = nullptr;
1201 Объявляет — ESimpleElementBlendMode FontTextureBlendMode = BlendMode;
1202 Объявляет — FLinearColor FontColor = InColor;
1204 Объявляет — float InvTextureSizeX = 0;
1205 Объявляет — float InvTextureSizeY = 0;
1207 Объявляет — FVector2D TopLeft(0,0);
1209 Объявляет — const float PosX = TopLeft.X * DPIScale;
1210 Объявляет — float PosY = TopLeft.Y * DPIScale;
1212 Объявляет — const float ScaledHorizSpacingAdjust = HorizSpacingAdjust * Scale.X;
1213 Объявляет — const float ScaledMaxHeight = CharacterList.GetMaxHeight() * Scale.Y;
1215 Объявляет — float LineX = PosX;
1217 Объявляет — TCHAR PreviousChar = 0;
1218 Объявляет — const int32 TextLen = Text.Len();
1219 Цикл — for (int32 CharIndex = 0; CharIndex < TextLen; ++CharIndex)
1221   Объявляет — const TCHAR CurrentChar = Text[CharIndex];
1223   Если (DrawnSize.Y == 0)
1226     Записывает в DrawnSize.Y значение ScaledMaxHeight
1229   Объявляет — const bool IsNewline = (CurrentChar == '\n');
1231   Если (IsNewline)
1234     Обновляет PosY операцией += с ScaledMaxHeight
1236     Записывает в LineX значение PosX
1238     Обновляет DrawnSize.Y операцией += с ScaledMaxHeight
1240   Иначе
1242     Объявляет — const FCharacterEntry& Entry = CharacterList.GetCharacter(CurrentChar, LegacyFontInfo.FontFallback);
1244     Если (Entry.Valid && (FontTexture == nullptr || Entry.TextureIndex != FontTextureIndex))
1247       Записывает в FontTextureIndex значение Entry.TextureIndex
1249       Объявляет — ISlateFontTexture* SlateFontTexture = FontCache->GetFontTexture(FontTextureIndex);
1250       Вызывает check(SlateFontTexture)
1252       Записывает в FontTexture значение SlateFontTexture->GetEngineTexture()
1253       Вызывает check(FontTexture)
1255       Объявляет — const ESlateFontAtlasContentType ContentType = SlateFontTexture->GetContentType();
1256       Записывает в FontTextureBlendMode значение ContentType == ESlateFontAtlasContentType::Color ? SE_BLEND_Translucent : BlendMode
1257       Записывает в FontColor значение ContentType == ESlateFontAtlasContentType::Color ? FLinearColor::White : InColor
1259       Объявляет — FBatchedElementParameters* BatchedElementParams = nullptr;
1260       Записывает в BatchedElements значение InCanvas->GetBatchedElements(FCanvas::ET_Triangle, BatchedElementParams, FontTexture, FontTextureBlendMode, FontRenderInfo.GlowInfo, false)
1261       Вызывает check(BatchedElements)
1268       Объявляет — const int32 NumTris = 2 * (TextEffects.Num() + 1);
1269       Объявляет — const int32 NumVerts = 4 * (TextEffects.Num() + 1);
1270       Вызывает BatchedElements->ReserveTriangles(TextLen * NumTris, FontTexture, FontTextureBlendMode)
1271       Вызывает BatchedElements->ReserveVertices(TextLen * NumVerts)
1274       Записывает в InvTextureSizeX значение 1.0f / FontTexture->GetSizeX()
1275       Записывает в InvTextureSizeY значение 1.0f / FontTexture->GetSizeY()
1278     Объявляет — const bool bIsWhitespace = !Entry.Valid || FChar::IsWhitespace(CurrentChar);
1280     Объявляет — int32 Kerning = 0;
1281     Если (!bIsWhitespace)
1283       Если (CharIndex > 0)
1286         Объявляет — const FCharacterEntry& PreviousEntry = CharacterList.GetCharacter(PreviousChar, LegacyFontInfo.FontFallback);
1287         Записывает в Kerning значение CharacterList.GetKerning(PreviousEntry, Entry) * Scale.X
1291     Обновляет LineX операцией += с Kerning
1293     Если (!bIsWhitespace)
1295       Объявляет — const float InvBitmapRenderScale = 1.0f / Entry.BitmapRenderScale;
1297       Объявляет — const float U = Entry.StartU * InvTextureSizeX;
1298       Объявляет — const float V = Entry.StartV * InvTextureSizeY;
1299       Объявляет — const float SizeX = Entry.USize * Scale.X * Entry.BitmapRenderScale;
1300       Объявляет — const float SizeY = Entry.VSize * Scale.Y * Entry.BitmapRenderScale;
1301       Объявляет — const float SizeU = Entry.USize * InvTextureSizeX;
1302       Объявляет — const float SizeV = Entry.VSize * InvTextureSizeY;
1304       Объявляет — const auto AddTriangles = [&](const FVector2f& Offset, const FLinearColor& InColor) { // Note PosX,PosY is the upper left corner of the bounding box representing the string. This computes the Y position of the baseline where text will sit const float X = (DrawPos.X + Offset.X) + LineX + (Entry.HorizontalOffset * Scale.X); const float Y = (DrawPos.Y + Offset.Y) + PosY - (Entry.VerticalOffset * Scale.Y) + (((Entry.GlobalDescender * Scale.Y) + ScaledMaxHeight) * InvBitmapRenderScale); const float Left = X * Depth; const float Top = Y * Depth; const float Right = (X + SizeX) * Depth; const float Bottom = (Y + SizeY) * Depth; int32 V00 = BatchedElements->AddVertexf( FVector4f(Left, Top, 0.f, Depth), FVector2f(U, V), InColor, HitProxyId); int32 V10 = BatchedElements->AddVertexf( FVector4f(Right, Top, 0.0f, Depth), FVector2f(U + SizeU, V), InColor, HitProxyId); int32 V01 = BatchedElements->AddVertexf( FVector4f(Left, Bottom, 0.0f, Depth), FVector2f(U, V + SizeV), InColor, HitProxyId); int32 V11 = BatchedElements->AddVertexf( FVector4f(Right, Bottom, 0.0f, Depth), FVector2f(U + SizeU, V + SizeV), InColor, HitProxyId); BatchedElements->AddTriangle(V00, V10, V11, FontTexture, FontTextureBlendMode, FontRenderInfo.GlowInfo); BatchedElements->AddTriangle(V00, V11, V01, FontTexture, FontTextureBlendMode, FontRenderInfo.GlowInfo); };
1341       Перебор — for (const FTextEffect& TextEffect : TextEffects)
1343         Вызывает AddTriangles(TextEffect.Offset, TextEffect.Color)
1347       Вызывает AddTriangles(FVector2f::ZeroVector, FontColor)
1350     Обновляет LineX операцией += с Entry.XAdvance * Scale.X
1351     Обновляет LineX операцией += с ScaledHorizSpacingAdjust
1354     Если (LineX > DrawnSize.X)
1356       Записывает в DrawnSize.X значение LineX
1359     Записывает в PreviousChar значение CurrentChar
```

<a id="sym-1359501"></a>

## FCanvasSimpleTextItem::DrawStringInternal_RuntimeCache::__anon90c305a20302

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1305 · function

```
FCanvasSimpleTextItem::DrawStringInternal_RuntimeCache::__anon90c305a20302(const FVector2f& Offset, const FLinearColor& InColor)
```

Лямбда AST · строки 1305–1338

```
1304 Захват лямбды — [&]
1307 Объявляет — const float X = (DrawPos.X + Offset.X) + LineX + (Entry.HorizontalOffset * Scale.X);
1308 Объявляет — const float Y = (DrawPos.Y + Offset.Y) + PosY - (Entry.VerticalOffset * Scale.Y) + (((Entry.GlobalDescender * Scale.Y) + ScaledMaxHeight) * InvBitmapRenderScale);
1310 Объявляет — const float Left = X * Depth;
1311 Объявляет — const float Top = Y * Depth;
1312 Объявляет — const float Right = (X + SizeX) * Depth;
1313 Объявляет — const float Bottom = (Y + SizeY) * Depth;
1315 Объявляет — int32 V00 = BatchedElements->AddVertexf( FVector4f(Left, Top, 0.f, Depth), FVector2f(U, V), InColor, HitProxyId);
1320 Объявляет — int32 V10 = BatchedElements->AddVertexf( FVector4f(Right, Top, 0.0f, Depth), FVector2f(U + SizeU, V), InColor, HitProxyId);
1325 Объявляет — int32 V01 = BatchedElements->AddVertexf( FVector4f(Left, Bottom, 0.0f, Depth), FVector2f(U, V + SizeV), InColor, HitProxyId);
1330 Объявляет — int32 V11 = BatchedElements->AddVertexf( FVector4f(Right, Bottom, 0.0f, Depth), FVector2f(U + SizeU, V + SizeV), InColor, HitProxyId);
1336 Вызывает BatchedElements->AddTriangle(V00, V10, V11, FontTexture, FontTextureBlendMode, FontRenderInfo.GlowInfo)
1337 Вызывает BatchedElements->AddTriangle(V00, V11, V01, FontTexture, FontTextureBlendMode, FontRenderInfo.GlowInfo)
```

<a id="sym-1359502"></a>

## FCanvasTextItem::FCanvasTextItem

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1364 · function

```
FCanvasTextItem::FCanvasTextItem(const FVector2D & InPosition,const FText & InText,const UFont * InFont,const FLinearColor & InColor)
```

AST · строки 1364–1368

```
1365 Инициализирует — : FCanvasSimpleTextItem(InPosition, InFont, InColor) , Text(InText)
1367 Пустое тело функции.
```

<a id="sym-1359503"></a>

## FCanvasTextItem::FCanvasTextItem

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1370 · function

```
FCanvasTextItem::FCanvasTextItem(const FVector2D & InPosition,const FText & InText,const FSlateFontInfo & InFontInfo,const FLinearColor & InColor)
```

AST · строки 1370–1374

```
1371 Инициализирует — : FCanvasSimpleTextItem(InPosition, InFontInfo, InColor) , Text(InText)
1373 Пустое тело функции.
```

<a id="sym-1359504"></a>

## FCanvasTextItem::~FCanvasTextItem

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1376 · prototype

```
FCanvasTextItem::~FCanvasTextItem()
```

Явное объявление · строки 1376–1376

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1359505"></a>

## FCanvasTextItem::HasValidText

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1378 · function

```
bool FCanvasTextItem::HasValidText() const
```

AST · строки 1378–1381

```
1380 Возвращает FCanvasSimpleTextItem::HasValidText() && !Text.IsEmpty()
```

<a id="sym-1359506"></a>

## FCanvasTextItem::GetTextSize

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1383 · function

```
FVector2D FCanvasTextItem::GetTextSize(float DPIScale) const
```

AST · строки 1383–1386

```
1385 Возвращает GetTextSizeInternal(Text.ToString(), DPIScale)
```

<a id="sym-1359507"></a>

## FCanvasTextItem::DrawStringInternal

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1388 · function

```
void FCanvasTextItem::DrawStringInternal(FCanvas * InCanvas,const FVector2D & DrawPos,const FLinearColor & DrawColor,TArrayView<FTextEffect> TextEffects)
```

AST · строки 1388–1391

```
1390 Вызывает FCanvasSimpleTextItem::DrawStringInternal(InCanvas, Text.ToString(), DrawPos, DrawColor, TextEffects)
```

<a id="sym-1359508"></a>

## FCanvasTextItem::DrawStringInternal_OfflineCache

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1393 · function

```
void FCanvasTextItem::DrawStringInternal_OfflineCache(FCanvas * InCanvas,const FVector2D & DrawPos,const FLinearColor & DrawColor,TArrayView<FTextEffect> TextEffects)
```

AST · строки 1393–1396

```
1395 Вызывает FCanvasSimpleTextItem::DrawStringInternal_OfflineCache(InCanvas, Text.ToString(), DrawPos, DrawColor, TextEffects)
```

<a id="sym-1359509"></a>

## FCanvasTextItem::DrawStringInternal_RuntimeCache

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1398 · function

```
void FCanvasTextItem::DrawStringInternal_RuntimeCache(FCanvas * InCanvas,const FVector2D & DrawPos,const FLinearColor & DrawColor,TArrayView<FTextEffect> TextEffects)
```

AST · строки 1398–1401

```
1400 Вызывает FCanvasSimpleTextItem::DrawStringInternal_RuntimeCache(InCanvas, Text.ToString(), DrawPos, DrawColor, TextEffects)
```

<a id="sym-1359510"></a>

## FCanvasTextStringViewItem::HasValidText

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1403 · function

```
bool FCanvasTextStringViewItem::HasValidText() const
```

AST · строки 1403–1406

```
1405 Возвращает FCanvasSimpleTextItem::HasValidText() && !Text.IsEmpty()
```

<a id="sym-1359511"></a>

## FCanvasTextStringViewItem::GetTextSize

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1408 · function

```
FVector2D FCanvasTextStringViewItem::GetTextSize(float DPIScale) const
```

Возвращает результат GetTextSizeInternal с аргументами Text, DPIScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1408–1411

```
1410 Возвращает GetTextSizeInternal(Text, DPIScale)
```

<a id="sym-1359512"></a>

## FCanvasTextStringViewItem::DrawStringInternal

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1413 · function

```
void FCanvasTextStringViewItem::DrawStringInternal(FCanvas * InCanvas,const FVector2D & DrawPos,const FLinearColor & DrawColor,TArrayView<FTextEffect> TextEffects)
```

Возвращает результат FCanvasSimpleTextItem::DrawStringInternal с аргументами InCanvas, Text, DrawPos, DrawColor, TextEffects. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1413–1416

```
1415 Возвращает FCanvasSimpleTextItem::DrawStringInternal(InCanvas, Text, DrawPos, DrawColor, TextEffects)
```

<a id="sym-1359513"></a>

## FCanvasShapedTextItem::HasValidText

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1418 · function

```
bool FCanvasShapedTextItem::HasValidText() const
```

AST · строки 1418–1421

```
1420 Возвращает ShapedGlyphSequence.IsValid() && ShapedGlyphSequence->GetGlyphsToRender().Num()
```

<a id="sym-1359514"></a>

## FCanvasShapedTextItem::GetTextBlendMode

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1423 · function

```
ESimpleElementBlendMode FCanvasShapedTextItem::GetTextBlendMode(const bool bHasShadow) const
```

AST · строки 1423–1432

```
1425 Объявляет — ESimpleElementBlendMode BlendModeToUse = BlendMode;
1428 Вызывает check(BlendModeToUse == SE_BLEND_Translucent || BlendModeToUse == SE_BLEND_TranslucentAlphaOnly || BlendModeToUse == SE_BLEND_TranslucentAlphaOnlyWriteAlpha)
1429 Записывает в BlendModeToUse значение SE_BLEND_TranslucentAlphaOnly
1431 Возвращает BlendModeToUse
```

<a id="sym-1359515"></a>

## FCanvasShapedTextItem::GetTextSize

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1434 · function

```
FVector2D FCanvasShapedTextItem::GetTextSize(float DPIScale) const
```

AST · строки 1434–1437

```
1436 Возвращает FVector2D(ShapedGlyphSequence->GetMeasuredWidth(), ShapedGlyphSequence->GetMaxTextHeight())
```

<a id="sym-1359516"></a>

## FCanvasShapedTextItem::DrawStringInternal

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1439 · function

```
void FCanvasShapedTextItem::DrawStringInternal(FCanvas * InCanvas,const FVector2D & DrawPos,const FLinearColor & InColor,TArrayView<FTextEffect> TextEffects)
```

AST · строки 1439–1577

```
1441 Записывает в DrawnSize значение FVector2D::ZeroVector
1443 Объявляет — TSharedPtr<FSlateFontCache> FontCache = FEngineFontServices::Get().GetFontCache();
1444 Если ( !FontCache.IsValid() )
1446   Завершает вызов без значения
1449 Объявляет — FHitProxyId HitProxyId = InCanvas->GetHitProxyId();
1451 Объявляет — uint32 FontTextureIndex = 0;
1452 Объявляет — FTextureResource* FontTexture = nullptr;
1453 Объявляет — ESimpleElementBlendMode FontTextureBlendMode = BlendMode;
1454 Объявляет — FLinearColor FontColor = InColor;
1456 Объявляет — float InvTextureSizeX = 0;
1457 Объявляет — float InvTextureSizeY = 0;
1459 Объявляет — FVector2D TopLeft(0,0);
1461 Объявляет — const float PosX = TopLeft.X;
1462 Объявляет — float PosY = TopLeft.Y;
1464 Объявляет — const float ScaledHorizSpacingAdjust = HorizSpacingAdjust * Scale.X;
1465 Объявляет — const float ScaledMaxHeight = ShapedGlyphSequence->GetMaxTextHeight() * Scale.Y;
1466 Объявляет — const float ScaledBaseline = ShapedGlyphSequence->GetTextBaseline() * Scale.Y;
1468 Объявляет — float LineX = PosX;
1470 Перебор — for( const auto& GlyphToRender : ShapedGlyphSequence->GetGlyphsToRender() )
1472   Если (DrawnSize.Y == 0)
1475     Записывает в DrawnSize.Y значение ScaledMaxHeight
1478   Если ( GlyphToRender.bIsVisible )
1480     Объявляет — const FShapedGlyphFontAtlasData GlyphAtlasData = FontCache->GetShapedGlyphFontAtlasData(GlyphToRender,FFontOutlineSettings::NoOutline);
1482     Если (GlyphAtlasData.Valid)
1484       Если ( FontTexture == nullptr || GlyphAtlasData.TextureIndex != FontTextureIndex )
1487         Записывает в FontTextureIndex значение GlyphAtlasData.TextureIndex
1489         Объявляет — ISlateFontTexture* SlateFontTexture = FontCache->GetFontTexture(FontTextureIndex);
1490         Вызывает check(SlateFontTexture)
1492         Записывает в FontTexture значение SlateFontTexture->GetEngineTexture()
1493         Вызывает check(FontTexture)
1495         Объявляет — const ESlateFontAtlasContentType ContentType = SlateFontTexture->GetContentType();
1496         Записывает в FontTextureBlendMode значение ContentType == ESlateFontAtlasContentType::Color ? SE_BLEND_Translucent : BlendMode
1497         Записывает в FontColor значение ContentType == ESlateFontAtlasContentType::Color ? FLinearColor::White : InColor
1499         Объявляет — FBatchedElementParameters* BatchedElementParams = nullptr;
1500         Записывает в BatchedElements значение InCanvas->GetBatchedElements(FCanvas::ET_Triangle, BatchedElementParams, FontTexture, FontTextureBlendMode, FontRenderInfo.GlowInfo)
1501         Вызывает check(BatchedElements)
1503         Объявляет — const int32 NumGlyphs = ShapedGlyphSequence->GetGlyphsToRender().Num();
1504         Вызывает BatchedElements->ReserveVertices(4 * NumGlyphs)
1505         Вызывает BatchedElements->ReserveTriangles(2 * NumGlyphs, FontTexture, FontTextureBlendMode)
1507         Записывает в InvTextureSizeX значение 1.0f/FontTexture->GetSizeX()
1508         Записывает в InvTextureSizeY значение 1.0f/FontTexture->GetSizeY()
1511       Объявляет — const float BitmapRenderScale = GlyphToRender.GetBitmapRenderScale();
1512       Объявляет — const float InvBitmapRenderScale = 1.0f / BitmapRenderScale;
1514       Объявляет — const float U = GlyphAtlasData.StartU * InvTextureSizeX;
1515       Объявляет — const float V = GlyphAtlasData.StartV * InvTextureSizeY;
1516       Объявляет — const float SizeX = GlyphAtlasData.USize * Scale.X * BitmapRenderScale;
1517       Объявляет — const float SizeY = GlyphAtlasData.VSize * Scale.Y * BitmapRenderScale;
1518       Объявляет — const float SizeU = GlyphAtlasData.USize * InvTextureSizeX;
1519       Объявляет — const float SizeV = GlyphAtlasData.VSize * InvTextureSizeY;
1521       Объявляет — const auto AddTriangles = [&](const FVector2f& Offset, const FLinearColor& InColor) { // Note PosX,PosY is the upper left corner of the bounding box representing the string. This computes the Y position of the baseline where text will sit const float X = (DrawPos.X + Offset.X) + LineX + (GlyphAtlasData.HorizontalOffset * Scale.X) + (GlyphToRender.XOffset * Scale.X); const float Y = (DrawPos.Y + Offset.Y) + PosY - (GlyphAtlasData.VerticalOffset * Scale.Y) + (GlyphToRender.YOffset * Scale.Y) + ((ScaledBaseline + ScaledMaxHeight) * InvBitmapRenderScale); const float Left = X * Depth; const float Top = Y * Depth; const float Right = (X + SizeX) * Depth; const float Bottom = (Y + SizeY) * Depth; int32 V00 = BatchedElements->AddVertexf( FVector4f(Left, Top, 0.f, Depth), FVector2f(U, V), InColor, HitProxyId); int32 V10 = BatchedElements->AddVertexf( FVector4f(Right, Top, 0.0f, Depth), FVector2f(U + SizeU, V), InColor, HitProxyId); int32 V01 = BatchedElements->AddVertexf( FVector4f(Left, Bottom, 0.0f, Depth), FVector2f(U, V + SizeV), InColor, HitProxyId); int32 V11 = BatchedElements->AddVertexf( FVector4f(Right, Bottom, 0.0f, Depth), FVector2f(U + SizeU, V + SizeV), InColor, HitProxyId); BatchedElements->AddTriangle(V00, V10, V11, FontTexture, FontTextureBlendMode, FontRenderInfo.GlowInfo); BatchedElements->AddTriangle(V00, V11, V01, FontTexture, FontTextureBlendMode, FontRenderInfo.GlowInfo); };
1558       Перебор — for (const FTextEffect& TextEffect : TextEffects)
1560         Вызывает AddTriangles(TextEffect.Offset, TextEffect.Color)
1564       Вызывает AddTriangles(FVector2f::ZeroVector, FontColor)
1568   Обновляет LineX операцией += с GlyphToRender.XAdvance * Scale.X
1569   Обновляет LineX операцией += с ScaledHorizSpacingAdjust
1572   Если (LineX > DrawnSize.X)
1574     Записывает в DrawnSize.X значение LineX
```

<a id="sym-1359517"></a>

## FCanvasShapedTextItem::DrawStringInternal::__anon90c305a20402

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1522 · function

```
FCanvasShapedTextItem::DrawStringInternal::__anon90c305a20402(const FVector2f& Offset, const FLinearColor& InColor)
```

Лямбда AST · строки 1522–1555

```
1521 Захват лямбды — [&]
1524 Объявляет — const float X = (DrawPos.X + Offset.X) + LineX + (GlyphAtlasData.HorizontalOffset * Scale.X) + (GlyphToRender.XOffset * Scale.X);
1525 Объявляет — const float Y = (DrawPos.Y + Offset.Y) + PosY - (GlyphAtlasData.VerticalOffset * Scale.Y) + (GlyphToRender.YOffset * Scale.Y) + ((ScaledBaseline + ScaledMaxHeight) * InvBitmapRenderScale);
1527 Объявляет — const float Left = X * Depth;
1528 Объявляет — const float Top = Y * Depth;
1529 Объявляет — const float Right = (X + SizeX) * Depth;
1530 Объявляет — const float Bottom = (Y + SizeY) * Depth;
1532 Объявляет — int32 V00 = BatchedElements->AddVertexf( FVector4f(Left, Top, 0.f, Depth), FVector2f(U, V), InColor, HitProxyId);
1537 Объявляет — int32 V10 = BatchedElements->AddVertexf( FVector4f(Right, Top, 0.0f, Depth), FVector2f(U + SizeU, V), InColor, HitProxyId);
1542 Объявляет — int32 V01 = BatchedElements->AddVertexf( FVector4f(Left, Bottom, 0.0f, Depth), FVector2f(U, V + SizeV), InColor, HitProxyId);
1547 Объявляет — int32 V11 = BatchedElements->AddVertexf( FVector4f(Right, Bottom, 0.0f, Depth), FVector2f(U + SizeU, V + SizeV), InColor, HitProxyId);
1553 Вызывает BatchedElements->AddTriangle(V00, V10, V11, FontTexture, FontTextureBlendMode, FontRenderInfo.GlowInfo)
1554 Вызывает BatchedElements->AddTriangle(V00, V11, V01, FontTexture, FontTextureBlendMode, FontRenderInfo.GlowInfo)
```

<a id="sym-1359518"></a>

## FCanvasLineItem::Draw

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1580 · function

```
void FCanvasLineItem::Draw(class FCanvas * InCanvas)
```

AST · строки 1580–1587

```
1582 Вызывает SCOPE_CYCLE_COUNTER(STAT_Canvas_LineItemTime)
1584 Объявляет — FBatchedElements* BatchedElements = InCanvas->GetBatchedElements( FCanvas::ET_Line );
1585 Объявляет — FHitProxyId HitProxyId = InCanvas->GetHitProxyId();
1586 Вызывает BatchedElements->AddLine( Origin, EndPos, Color, HitProxyId, LineThickness )
```

<a id="sym-1359519"></a>

## FCanvasBoxItem::Draw

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1590 · function

```
void FCanvasBoxItem::Draw(class FCanvas * InCanvas)
```

AST · строки 1590–1605

```
1592 Вызывает SCOPE_CYCLE_COUNTER(STAT_Canvas_BoxItemTime)
1594 Вызывает SetupBox()
1596 Объявляет — FBatchedElements* BatchedElements = InCanvas->GetBatchedElements( FCanvas::ET_Line );
1597 Объявляет — FHitProxyId HitProxyId = InCanvas->GetHitProxyId();
1600 Цикл — for (int32 iEdge = 0; iEdge < Corners.Num() ; iEdge++)
1602   Объявляет — int32 NextCorner = ( ( iEdge + 1 ) % Corners.Num() );
1603   Вызывает BatchedElements->AddLine( Corners[ iEdge ], Corners[ NextCorner ] , Color, HitProxyId, LineThickness )
```

<a id="sym-1359520"></a>

## FCanvasBoxItem::SetupBox

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1607 · function

```
void FCanvasBoxItem::SetupBox()
```

AST · строки 1607–1618

```
1609 Вызывает Corners.Empty()
1611 Вызывает Corners.AddUnique( FVector( Position.X , Position.Y, 0.0f ) )
1613 Вызывает Corners.AddUnique( FVector( Position.X + Size.X , Position.Y, 0.0f ) )
1615 Вызывает Corners.AddUnique( FVector( Position.X + Size.X , Position.Y + Size.Y, 0.0f ) )
1617 Вызывает Corners.AddUnique( FVector( Position.X, Position.Y + Size.Y, 0.0f ) )
```

<a id="sym-1359521"></a>

## FCanvasDashedBoxItem::Draw

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1620 · function

```
void FCanvasDashedBoxItem::Draw(class FCanvas * InCanvas)
```

AST · строки 1620–1690

```
1622 Вызывает SCOPE_CYCLE_COUNTER(STAT_Canvas_DashedBoxItemTime)
1624 Если (DashLength <= 0.0f || DashGap <= 0.0f)
1626   Завершает вызов без значения
1629 Объявляет — FBatchedElements* BatchedElements = InCanvas->GetBatchedElements( FCanvas::ET_Line );
1630 Объявляет — FHitProxyId HitProxyId = InCanvas->GetHitProxyId();
1632 Объявляет — TArray<FVector, TInlineAllocator<4>> Corners;
1634 Вызывает Corners.AddUnique( FVector( Position.X , Position.Y, 0.0f ) )
1636 Вызывает Corners.AddUnique( FVector( Position.X + Size.X , Position.Y, 0.0f ) )
1638 Вызывает Corners.AddUnique( FVector( Position.X + Size.X , Position.Y + Size.Y, 0.0f ) )
1640 Вызывает Corners.AddUnique( FVector( Position.X, Position.Y + Size.Y, 0.0f ) )
1642 Если (Corners.Num() < 2)
1644   Завершает вызов без значения
1647 Объявляет — FVector CurrentPosition = Corners[0];
1648 Объявляет — bool bIsDash = true;
1649 Объявляет — float NextDistance = DashLength;
1652 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < Corners.Num() ; EdgeIndex++)
1654   Объявляет — int32 NextCornerIndex = ( ( EdgeIndex + 1 ) % Corners.Num() );
1656   Объявляет — bool bMoveNext = false;
1658   Цикл с условием — while (!bMoveNext)
1660     Объявляет — FVector ToCornerDelta = Corners[NextCornerIndex] - CurrentPosition;
1661     Объявляет — bool bFlipDash = false;
1663     Объявляет — FVector NextPosition;
1664     Если (ToCornerDelta.SquaredLength() < NextDistance * NextDistance)
1666       Записывает в NextPosition значение Corners[NextCornerIndex]
1667       Записывает в NextDistance значение NextDistance - ToCornerDelta.Length()
1668       Записывает в bMoveNext значение true
1670     Иначе
1672       Записывает в NextPosition значение CurrentPosition + ToCornerDelta.GetSafeNormal() * NextDistance
1673       Записывает в bFlipDash значение true
1674       Записывает в NextDistance значение bIsDash ? DashGap : DashLength
1677     Если (bIsDash)
1679       Вызывает BatchedElements->AddLine( CurrentPosition, NextPosition, Color, HitProxyId, DashThickness )
1682     Записывает в CurrentPosition значение NextPosition
1684     Если (bFlipDash)
1686       Записывает в bIsDash значение !bIsDash
```

<a id="sym-1359522"></a>

## FCanvasTriangleItem::Draw

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1692 · function

```
void FCanvasTriangleItem::Draw(class FCanvas * InCanvas)
```

AST · строки 1692–1765

```
1694 Если (MaterialRenderProxy == nullptr)
1696   Вызывает SCOPE_CYCLE_COUNTER(STAT_Canvas_TriTextureItemTime)
1697   Объявляет — FBatchedElements* BatchedElements = InCanvas->GetBatchedElements(FCanvas::ET_Triangle, BatchedElementParameters, Texture, BlendMode);
1699   Объявляет — FHitProxyId HitProxyId = InCanvas->GetHitProxyId();
1701   Объявляет — const int32 NumTriangles = TriangleList.Num();
1702   Вызывает BatchedElements->ReserveVertices(3 * NumTriangles)
1703   Если (BatchedElementParameters == nullptr)
1705     Вызывает BatchedElements->ReserveTriangles(NumTriangles, Texture, BlendMode)
1708   Цикл — for (int32 i = 0; i < NumTriangles; i++)
1710     Объявляет — const FCanvasUVTri& Tri = TriangleList[i];
1711     Объявляет — int32 V0 = BatchedElements->AddVertexf(FVector4f(Tri.V0_Pos.X, Tri.V0_Pos.Y, 0, 1), FVector2f{Tri.V0_UV}, Tri.V0_Color, HitProxyId);
1712     Объявляет — int32 V1 = BatchedElements->AddVertexf(FVector4f(Tri.V1_Pos.X, Tri.V1_Pos.Y, 0, 1), FVector2f{Tri.V1_UV}, Tri.V1_Color, HitProxyId);
1713     Объявляет — int32 V2 = BatchedElements->AddVertexf(FVector4f(Tri.V2_Pos.X, Tri.V2_Pos.Y, 0, 1), FVector2f{Tri.V2_UV}, Tri.V2_Color, HitProxyId);
1715     Если (BatchedElementParameters)
1717       Вызывает BatchedElements->AddTriangle(V0, V1, V2, BatchedElementParameters, BlendMode)
1719     Иначе
1721       Вызывает check(Texture)
1722       Вызывает BatchedElements->AddTriangle(V0, V1, V2, Texture, BlendMode)
1726 Иначе
1728   Вызывает SCOPE_CYCLE_COUNTER(STAT_Canvas_TriMaterialItemTime)
1731   Объявляет — FCanvas::FCanvasSortElement& SortElement = InCanvas->GetSortElement(InCanvas->TopDepthSortKey());
1734   Объявляет — FCanvasTriangleRendererItem* RenderBatch = nullptr;
1737   Объявляет — const FCanvas::FTransformEntry& TopTransformEntry = InCanvas->GetTransformStack().Top();
1740   Если (SortElement.RenderBatchArray.Num() > 0)
1742     Вызывает checkSlow(SortElement.RenderBatchArray.Last())
1743     Записывает в RenderBatch значение SortElement.RenderBatchArray.Last()->GetCanvasTriangleRendererItem()
1747   Если (RenderBatch == nullptr || !RenderBatch->IsMatch(MaterialRenderProxy, TopTransformEntry))
1749     Вызывает INC_DWORD_STAT(STAT_Canvas_NumBatchesCreated)
1751     Записывает в RenderBatch значение new FCanvasTriangleRendererItem(InCanvas->GetFeatureLevel(), MaterialRenderProxy, TopTransformEntry, bFreezeTime)
1752     Вызывает SortElement.RenderBatchArray.Add(RenderBatch)
1755   Объявляет — FHitProxyId HitProxyId = InCanvas->GetHitProxyId();
1758   Объявляет — const int32 NumTriangles = TriangleList.Num();
1759   Вызывает RenderBatch->ReserveTriangles(NumTriangles)
1760   Цикл — for (int32 i = 0; i < NumTriangles; i++)
1762     Вызывает RenderBatch->AddTriangle(TriangleList[i], HitProxyId)
```

<a id="sym-1359523"></a>

## FCanvasTriangleItem::SetColor

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1767 · function

```
void FCanvasTriangleItem::SetColor(const FLinearColor & InColor)
```

AST · строки 1767–1775

```
1769 Цикл — for(int32 i=0; i<TriangleList.Num(); i++)
1771   Записывает в TriangleList[i].V0_Color значение InColor
1772   Записывает в TriangleList[i].V1_Color значение InColor
1773   Записывает в TriangleList[i].V2_Color значение InColor
```

<a id="sym-1359524"></a>

## FCanvasNGonItem::Draw

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1778 · function

```
void FCanvasNGonItem::Draw(class FCanvas * InCanvas)
```

AST · строки 1778–1782

```
1780 Записывает в TriListItem->BlendMode значение BlendMode
1781 Вызывает TriListItem->Draw( InCanvas )
```

<a id="sym-1359525"></a>

## FCanvasNGonItem::SetColor

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1784 · function

```
void FCanvasNGonItem::SetColor(const FLinearColor & InColor)
```

Передаёт управление TriListItem->SetColor с аргументами  InColor . Сам вызов записан как отдельная инструкция.

AST · строки 1784–1787

```
1786 Вызывает TriListItem->SetColor( InColor )
```

<a id="sym-1359526"></a>

## FCanvasNGonItem::FCanvasNGonItem

Source/Runtime/Engine/Private/UserInterface/CanvasItem.cpp, строка 1791 · function

```
FCanvasNGonItem::FCanvasNGonItem(const FVector2D & InPosition,const FVector2D & InRadius,int32 InNumSides,const FLinearColor & InColor)
```

AST · строки 1791–1800

```
1792 Инициализирует — : FCanvasItem( InPosition ) , TriListItem( nullptr ) , Texture( GWhiteTexture )
1796 Записывает в Color значение InColor
1797 Вызывает check( InNumSides >= 3 )
1798 Вызывает TriangleList.SetNum( InNumSides )
1799 Вызывает SetupPosition( InPosition, InRadius )
```

<a id="sym-1359527"></a>

## FConsoleVariableAutoCompleteVisitor::OnConsoleVariable

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 86 · function

```
void FConsoleVariableAutoCompleteVisitor::OnConsoleVariable(const TCHAR * Name,IConsoleObject * CVar,TArray<struct FAutoCompleteCommand> * Sink)
```

AST · строки 86–126

```
88 Если (!CVar->IsEnabled())
90   Завершает вызов без значения
93 Объявляет — const UConsoleSettings* ConsoleSettings = GetDefault<UConsoleSettings>();
96 Объявляет — int32 NewIdx = Sink->AddDefaulted();
97 Объявляет — FAutoCompleteCommand& Cmd = (*Sink)[NewIdx];
98 Записывает в Cmd.Command значение Name
100 Если (ConsoleSettings->bDisplayHelpInAutoComplete)
102   Объявляет — TArray<FString> Lines;
103   Вызывает FString(CVar->GetHelp()).ParseIntoArrayLines(Lines, true)
104   Если (Lines.Num())
106     Записывает в Cmd.Desc значение Lines[0]
110 Объявляет — IConsoleVariable* CVariable = CVar->AsVariable();
111 Если (CVariable)
113   Если (CVar->TestFlags(ECVF_ReadOnly))
115     Записывает в Cmd.Color значение ConsoleSettings->AutoCompleteFadedColor
117   Иначе
119     Записывает в Cmd.Color значение ConsoleSettings->AutoCompleteCVarColor
122 Иначе
124   Записывает в Cmd.Color значение ConsoleSettings->AutoCompleteCommandColor
```

<a id="sym-1359528"></a>

## UConsole::UConsole

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 129 · function

```
UConsole::UConsole(const FObjectInitializer & ObjectInitializer)
```

AST · строки 129–148

```
130 Инициализирует — : Super(ObjectInitializer) , ConsoleSettings(GetDefault<UConsoleSettings>())
134 Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinder<UTexture2D> BlackTexture; ConstructorHelpers::FObjectFinder<UTexture2D> WhiteSquareTexture; FConstructorStatics() : BlackTexture(TEXT("/Engine/EngineResources/Black")) , WhiteSquareTexture(TEXT("/Engine/EngineResources/WhiteSquareTexture")) { } }
144 Объявляет — static FConstructorStatics ConstructorStatics;
146 Записывает в DefaultTexture_Black значение ConstructorStatics.BlackTexture.Object
147 Записывает в DefaultTexture_White значение ConstructorStatics.WhiteSquareTexture.Object
```

<a id="sym-1359529"></a>

## UConsole::UConsole::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 138 · function

```
UConsole::UConsole::FConstructorStatics::FConstructorStatics()
```

AST · строки 138–142

```
139 Инициализирует — : BlackTexture(TEXT("/Engine/EngineResources/Black")) , WhiteSquareTexture(TEXT("/Engine/EngineResources/WhiteSquareTexture"))
141 Пустое тело функции.
```

<a id="sym-1359530"></a>

## UConsole::~UConsole

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 150 · function

```
UConsole::~UConsole()
```

AST · строки 150–159

```
153 Если (GLog != nullptr)
155   Вызывает GLog->RemoveOutputDevice(this)
158 Вызывает FEngineShowFlags::OnCustomShowFlagRegistered.RemoveAll(this)
```

<a id="sym-1359531"></a>

## UConsole::PostInitProperties

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 161 · function

```
void UConsole::PostInitProperties()
```

AST · строки 161–175

```
163 Ветка препроцессора — #if WITH_EDITOR
167   Если (GIsEditor && !HasAnyFlags(RF_ClassDefaultObject))
169     Вызывает LoadConfig()
172 Вызывает Super::PostInitProperties()
174 Вызывает FEngineShowFlags::OnCustomShowFlagRegistered.AddUObject(this, &UConsole::InvalidateAutocomplete)
```

<a id="sym-1359532"></a>

## UConsole::InvalidateAutocomplete

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 177 · function

```
void UConsole::InvalidateAutocomplete()
```

Выполняет присваивание bIsRuntimeAutoCompleteUpToDate из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–180

```
179 Записывает в bIsRuntimeAutoCompleteUpToDate значение false
```

<a id="sym-1359533"></a>

## UConsole::BuildRuntimeAutoCompleteList

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 182 · function

```
void UConsole::BuildRuntimeAutoCompleteList(bool bForce)
```

AST · строки 182–465

```
184 Вызывает LLM_SCOPE(ELLMTag::EngineMisc)
186 Ветка препроцессора — #if ALLOW_CONSOLE
187   Если (!bForce)
190     Записывает в bIsRuntimeAutoCompleteUpToDate значение false
191     Завершает вызов без значения
196   Цикл — for (int32 Idx = 0; Idx < AutoCompleteTree.ChildNodes.Num(); Idx++)
198     Объявляет — FAutoCompleteNode* Node = AutoCompleteTree.ChildNodes[Idx];
199     Операция — delete Node
202   Вызывает AutoCompleteTree.ChildNodes.Reset()
205   Вызывает AutoCompleteList.Reset()
206   Вызывает AutoCompleteList.AddDefaulted(ConsoleSettings->ManualAutoCompleteList.Num())
207   Цикл — for (int32 Idx = 0; Idx < ConsoleSettings->ManualAutoCompleteList.Num(); Idx++)
209     Записывает в AutoCompleteList[Idx] значение ConsoleSettings->ManualAutoCompleteList[Idx]
210     Записывает в AutoCompleteList[Idx].Color значение ConsoleSettings->AutoCompleteCommandColor
214   Вызывает RegisterConsoleAutoCompleteEntries.Broadcast(AutoCompleteList)
218   Вызывает IConsoleManager::Get().ForEachConsoleObjectThatStartsWith( FConsoleObjectVisitor::CreateStatic( &FConsoleVariableAutoCompleteVisitor::OnConsoleVariable, &AutoCompleteList))
225   Цикл — for (TObjectIterator<UFunction> It; It; ++It)
227     Объявляет — UFunction* Func = *It;
230     Объявляет — const UClass* FuncOuter = Cast<UClass>(Func->GetOuter());
231     Объявляет — const bool bIsLevelScriptFunction = FuncOuter && (FuncOuter->IsChildOf(ALevelScriptActor::StaticClass())) && (FuncOuter != ALevelScriptActor::StaticClass()) && (Func->ReturnValueOffset == MAX_uint16) && (Func->GetSuperFunction() == nullptr);
238     Если ((Func->HasAnyFunctionFlags(FUNC_Exec) && (Func->GetSuperFunction() == nullptr || FuncOuter)) || bIsLevelScriptFunction)
241       Объявляет — FString FuncName = Func->GetName();
242       Если (FDefaultValueHelper::HasWhitespaces(FuncName))
244         Записывает в FuncName значение FString::Printf(TEXT("\"%s\""), *FuncName)
246       Если (bIsLevelScriptFunction)
248         Записывает в FuncName значение FString("ce ") + FuncName
251       Объявляет — int32 Idx = 0;
252       Цикл — for (; Idx < AutoCompleteList.Num(); ++Idx)
254         Если (AutoCompleteList[Idx].Command == FuncName)
256           Выходит из ближайшего цикла или switch — break;
260       Объявляет — const int32 NewIdx = (Idx < AutoCompleteList.Num()) ? Idx : AutoCompleteList.AddDefaulted();
261       Записывает в AutoCompleteList[NewIdx].Command значение FuncName
262       Записывает в AutoCompleteList[NewIdx].Color значение ConsoleSettings->AutoCompleteCommandColor
264       Объявляет — FString Desc;
268       Цикл — for (TFieldIterator<FProperty> PropIt(Func); PropIt && (PropIt->PropertyFlags & CPF_Parm); ++PropIt)
270         Объявляет — FProperty* Prop = *PropIt;
271         Обновляет Desc операцией += с FString::Printf(TEXT("%s[%s] "), *Prop->GetName(), *Prop->GetCPPType())
273       Записывает в AutoCompleteList[NewIdx].Desc значение Desc + AutoCompleteList[NewIdx].Desc
279   Объявляет — auto FindPackagesInDirectory = [](TArray<FString>& OutPackages, const FString& InPath) { FString PackagePath; if (FPackageName::TryConvertFilenameToLongPackageName(InPath, PackagePath)) { if (FAssetRegistryModule* AssetRegistryModule = FModuleManager::LoadModulePtr<FAssetRegistryModule>(TEXT("AssetRegistry"))) { TArray<FAssetData> Assets; AssetRegistryModule->Get().GetAssetsByPath(FName(*PackagePath), Assets, true); for (const FAssetData& Asset : Assets) { if (!!(Asset.PackageFlags & PKG_ContainsMap) && Asset.IsUAsset()) { OutPackages.AddUnique(Asset.AssetName.ToString()); } } } } TArray<FString> Filenames; FPackageName::FindPackagesInDirectory(Filenames, InPath); for (const FString& Filename : Filenames) { const int32 NameStartIdx = Filename.Find(TEXT("/"), ESearchCase::IgnoreCase, ESearchDir::FromEnd); const int32 ExtIdx = Filename.Find(*FPackageName::GetMapPackageExtension(), ESearchCase::IgnoreCase, ESearchDir::FromEnd); if (NameStartIdx != INDEX_NONE && ExtIdx != INDEX_NONE) { OutPackages.AddUnique(Filename.Mid(NameStartIdx + 1, ExtIdx - NameStartIdx - 1)); } } };
313   Объявляет — TArray<FString> Packages;
314   Перебор — for (const FString& MapPath : ConsoleSettings->AutoCompleteMapPaths)
316     Вызывает FindPackagesInDirectory(Packages, FString::Printf(TEXT("%s%s"), *FPaths::ProjectDir(), *MapPath))
319   Вызывает FindPackagesInDirectory(Packages, FPaths::GameUserDeveloperDir())
321   Перебор — for (const FString& MapName : Packages)
323     Объявляет — int32 NewIdx = 0;
325     Если (MapName.EndsWith(TEXT("_P")))
327       Вызывает AutoCompleteList.InsertDefaulted(0, 3)
329     Иначе
331       Записывает в NewIdx значение AutoCompleteList.AddDefaulted(3)
334     Записывает в AutoCompleteList[NewIdx].Command значение FString::Printf(TEXT("open %s"), *MapName)
335     Записывает в AutoCompleteList[NewIdx].Color значение ConsoleSettings->AutoCompleteCommandColor
336     Записывает в AutoCompleteList[NewIdx + 1].Command значение FString::Printf(TEXT("travel %s"), *MapName)
337     Записывает в AutoCompleteList[NewIdx + 1].Color значение ConsoleSettings->AutoCompleteCommandColor
338     Записывает в AutoCompleteList[NewIdx + 2].Command значение FString::Printf(TEXT("servertravel %s"), *MapName)
339     Записывает в AutoCompleteList[NewIdx + 2].Color значение ConsoleSettings->AutoCompleteCommandColor
345   Объявляет — const int32 NewIdx = AutoCompleteList.AddDefaulted();
346   Записывает в AutoCompleteList[NewIdx].Command значение FString("open 127.0.0.1")
347   Записывает в AutoCompleteList[NewIdx].Desc значение FString("(opens connection to localhost)")
348   Записывает в AutoCompleteList[NewIdx].Color значение ConsoleSettings->AutoCompleteCommandColor
351   Ветка препроцессора — #if STATS
354     Объявляет — const TSet<FName>& StatGroupNames = FStatGroupGameThreadNotifier::Get().StatGroupNames;
355     Перебор — for (const FName& StatGroupName : StatGroupNames)
357       Объявляет — FString Command = FString("Stat ");
358       Обновляет Command операцией += с StatGroupName.ToString().RightChop(sizeof("STATGROUP_") - 1)
360       Объявляет — int32 Idx = 0;
361       Цикл — for (; Idx < AutoCompleteList.Num(); ++Idx)
363         Если (AutoCompleteList[Idx].Command == Command)
365           Выходит из ближайшего цикла или switch — break;
369       Записывает в Idx значение (Idx < AutoCompleteList.Num()) ? Idx : AutoCompleteList.AddDefaulted()
370       Записывает в AutoCompleteList[Idx].Command значение Command
371       Записывает в AutoCompleteList[Idx].Color значение ConsoleSettings->AutoCompleteCommandColor
378   Операция — struct FIterSink { FIterSink(TArray<FAutoCompleteCommand>& InAutoCompleteList) : AutoCompleteList(InAutoCompleteList) { } bool HandleShowFlag(uint32 InIndex, const FString& InName) { // Get localized name. FText LocName; FEngineShowFlags::FindShowFlagDisplayName(InName, LocName); int32 NewIdx = AutoCompleteList.AddDefaulted(); AutoCompleteList[NewIdx].Command = TEXT("show ") + InName; AutoCompleteList[NewIdx].Desc = FString::Printf(TEXT("(toggles the %s showflag)"), *LocName.ToString()); AutoCompleteList[NewIdx].Color = GetDefault<UConsoleSettings>()->AutoCompleteCommandColor; return true; } bool OnEngineShowFlag(uint32 InIndex, const FString& InName) { return HandleShowFlag(InIndex, InName); } bool OnCustomShowFlag(uint32 InIndex, const FString& InName) { return HandleShowFlag(InIndex, InName); } TArray<FAutoCompleteCommand>& AutoCompleteList; }
412   Объявляет — FIterSink Sink(AutoCompleteList);
413   Вызывает FEngineShowFlags::IterateAllFlags(Sink)
417   Вызывает AugmentRuntimeAutoCompleteList(AutoCompleteList)
419   Вызывает AutoCompleteList.Shrink()
422   Цикл — for (int32 ListIdx = 0; ListIdx < AutoCompleteList.Num(); ListIdx++)
424     Объявляет — FString Command = AutoCompleteList[ListIdx].Command.ToLower();
425     Объявляет — FAutoCompleteNode* Node = &AutoCompleteTree;
426     Цикл — for (int32 Depth = 0; Depth < Command.Len(); Depth++)
428       Объявляет — int32 Char = Command[Depth];
429       Объявляет — int32 FoundNodeIdx = INDEX_NONE;
430       Объявляет — TArray<FAutoCompleteNode*>& NodeList = Node->ChildNodes;
431       Цикл — for (int32 NodeIdx = 0; NodeIdx < NodeList.Num(); NodeIdx++)
433         Если (NodeList[NodeIdx]->IndexChar == Char)
435           Записывает в FoundNodeIdx значение NodeIdx
436           Записывает в Node значение NodeList[FoundNodeIdx]
437           Вызывает NodeList[FoundNodeIdx]->AutoCompleteListIndices.Add(ListIdx)
438           Ветка препроцессора — #if UE_ENABLE_ARRAY_SLACK_TRACKING
444             Вызывает NodeList[FoundNodeIdx]->AutoCompleteListIndices.GetAllocatorInstance().DisableSlackTracking()
446           Выходит из ближайшего цикла или switch — break;
449       Если (FoundNodeIdx == INDEX_NONE)
451         Объявляет — FAutoCompleteNode* NewNode = new FAutoCompleteNode(Char);
452         Вызывает NewNode->AutoCompleteListIndices.Add(ListIdx)
453         Вызывает Node->ChildNodes.Add(NewNode)
454         Ветка препроцессора — #if UE_ENABLE_ARRAY_SLACK_TRACKING
455           Вызывает NewNode->AutoCompleteListIndices.GetAllocatorInstance().DisableSlackTracking()
456           Вызывает Node->ChildNodes.GetAllocatorInstance().DisableSlackTracking()
458         Записывает в Node значение NewNode
462   Записывает в bIsRuntimeAutoCompleteUpToDate значение true
```

<a id="sym-1359534"></a>

## UConsole::BuildRuntimeAutoCompleteList::__anond9dc890a0102

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 280 · function

```
UConsole::BuildRuntimeAutoCompleteList::__anond9dc890a0102(TArray<FString>& OutPackages, const FString& InPath)
```

Лямбда AST · строки 280–311

```
279 Захват лямбды — []
281 Объявляет — FString PackagePath;
282 Если (FPackageName::TryConvertFilenameToLongPackageName(InPath, PackagePath))
284   Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::LoadModulePtr<FAssetRegistryModule>(TEXT("AssetRegistry")))
286     Объявляет — TArray<FAssetData> Assets;
287     Вызывает AssetRegistryModule->Get().GetAssetsByPath(FName(*PackagePath), Assets, true)
289     Перебор — for (const FAssetData& Asset : Assets)
291       Если (!!(Asset.PackageFlags & PKG_ContainsMap) && Asset.IsUAsset())
293         Вызывает OutPackages.AddUnique(Asset.AssetName.ToString())
298 Объявляет — TArray<FString> Filenames;
299 Вызывает FPackageName::FindPackagesInDirectory(Filenames, InPath)
301 Перебор — for (const FString& Filename : Filenames)
303   Объявляет — const int32 NameStartIdx = Filename.Find(TEXT("/"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
304   Объявляет — const int32 ExtIdx = Filename.Find(*FPackageName::GetMapPackageExtension(), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
306   Если (NameStartIdx != INDEX_NONE && ExtIdx != INDEX_NONE)
308     Вызывает OutPackages.AddUnique(Filename.Mid(NameStartIdx + 1, ExtIdx - NameStartIdx - 1))
```

<a id="sym-1359535"></a>

## UConsole::BuildRuntimeAutoCompleteList::FIterSink::FIterSink

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 380 · function

```
UConsole::BuildRuntimeAutoCompleteList::FIterSink::FIterSink(TArray<FAutoCompleteCommand> & InAutoCompleteList)
```

AST · строки 380–383

```
381 Инициализирует — : AutoCompleteList(InAutoCompleteList)
382 Пустое тело функции.
```

<a id="sym-1359536"></a>

## UConsole::BuildRuntimeAutoCompleteList::FIterSink::HandleShowFlag

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 385 · function

```
bool UConsole::BuildRuntimeAutoCompleteList::FIterSink::HandleShowFlag(uint32 InIndex,const FString & InName)
```

AST · строки 385–397

```
388 Объявляет — FText LocName;
389 Вызывает FEngineShowFlags::FindShowFlagDisplayName(InName, LocName)
391 Объявляет — int32 NewIdx = AutoCompleteList.AddDefaulted();
392 Записывает в AutoCompleteList[NewIdx].Command значение TEXT("show ") + InName
393 Записывает в AutoCompleteList[NewIdx].Desc значение FString::Printf(TEXT("(toggles the %s showflag)"), *LocName.ToString())
394 Записывает в AutoCompleteList[NewIdx].Color значение GetDefault<UConsoleSettings>()->AutoCompleteCommandColor
396 Возвращает true
```

<a id="sym-1359537"></a>

## UConsole::BuildRuntimeAutoCompleteList::FIterSink::OnEngineShowFlag

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 399 · function

```
bool UConsole::BuildRuntimeAutoCompleteList::FIterSink::OnEngineShowFlag(uint32 InIndex,const FString & InName)
```

Возвращает результат HandleShowFlag с аргументами InIndex, InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает HandleShowFlag(InIndex, InName)
```

<a id="sym-1359538"></a>

## UConsole::BuildRuntimeAutoCompleteList::FIterSink::OnCustomShowFlag

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 404 · function

```
bool UConsole::BuildRuntimeAutoCompleteList::FIterSink::OnCustomShowFlag(uint32 InIndex,const FString & InName)
```

Возвращает результат HandleShowFlag с аргументами InIndex, InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–407

```
406 Возвращает HandleShowFlag(InIndex, InName)
```

<a id="sym-1359539"></a>

## UConsole::AugmentRuntimeAutoCompleteList

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 467 · function

```
void UConsole::AugmentRuntimeAutoCompleteList(TArray<FAutoCompleteCommand> & List)
```

AST · строки 467–470

```
468 Пустое тело функции.
```

<a id="sym-1359540"></a>

## CommandToStringArray

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 474 · function

```
void CommandToStringArray(const FAutoCompleteCommand & Command,OUT TArray<FString> & StringArray)
```

Передаёт управление StringArray.Add с аргументами Command.Command. Сам вызов записан как отдельная инструкция.

AST · строки 474–477

```
476 Вызывает StringArray.Add(Command.Command)
```

<a id="sym-1359541"></a>

## UConsole::UpdateCompleteIndices

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 479 · function

```
void UConsole::UpdateCompleteIndices(bool bIsSearchNarrowing)
```

AST · строки 479–597

```
481 Если (!bIsRuntimeAutoCompleteUpToDate)
483   Вызывает BuildRuntimeAutoCompleteList(true)
489 Если (bIsSearchNarrowing && AutoComplete.IsEmpty())
491   Завершает вызов без значения
494 Вызывает AutoComplete.Empty()
495 Записывает в AutoCompleteIndex значение 0
496 Записывает в AutoCompleteCursor значение 0
498 Если (CVarConsoleLegacySearch.GetValueOnAnyThread())
501   Объявляет — FAutoCompleteNode* Node = &AutoCompleteTree;
502   Объявляет — FString LowerTypedStr = TypedStr.ToLower();
503   Объявляет — int32 EndIdx = -1;
504   Цикл — for (int32 Idx = 0; Idx < TypedStr.Len(); Idx++)
506     Объявляет — int32 Char = LowerTypedStr[Idx];
507     Объявляет — bool bFoundMatch = false;
508     Объявляет — int32 BranchCnt = 0;
509     Цикл — for (int32 CharIdx = 0; CharIdx < Node->ChildNodes.Num(); CharIdx++)
511       Обновляет BranchCnt операцией += с Node->ChildNodes[CharIdx]->ChildNodes.Num()
512       Если (Node->ChildNodes[CharIdx]->IndexChar == Char)
514         Записывает в bFoundMatch значение true
515         Записывает в Node значение Node->ChildNodes[CharIdx]
516         Выходит из ближайшего цикла или switch — break;
519     Если (!bFoundMatch)
521       Если (!bAutoCompleteLocked && BranchCnt > 0)
524         Завершает вызов без значения
526       Иначе
528         Если (Idx < TypedStr.Len())
531           Если (TypedStr[Idx] == TCHAR(' '))
533             Записывает в EndIdx значение Idx
534             Выходит из ближайшего цикла или switch — break;
537           Завершает вызов без значения
539         Иначе
541           Выходит из ближайшего цикла или switch — break;
546   Если (Node != &AutoCompleteTree)
548     Объявляет — const TArray<int32>& Leaf = Node->AutoCompleteListIndices;
550     Цикл — for (uint32 i = 0, Num = (uint32)Leaf.Num(); i < Num; ++i)
554       Если (EndIdx < 0 || AutoCompleteList[Leaf[i]].Command.Len() == EndIdx)
556         Вызывает AutoComplete.Add(AutoCompleteList[Leaf[i]])
559     Вызывает AutoComplete.Sort()
562 Иначе
562   Если (!TypedStr.IsEmpty())
565     Объявляет — static FCheatTextFilter Filter(FCheatTextFilter::FItemToStringArray::CreateStatic(&CommandToStringArray));
566     Вызывает Filter.SetRawFilterText(FText::FromString(TypedStr))
568     Перебор — for (const FAutoCompleteCommand& Command : AutoCompleteList)
570       Если (Filter.PassesFilter(Command))
572         Вызывает AutoComplete.Add(Command)
576     Вызывает AutoComplete.Sort([this](const FAutoCompleteCommand& A, const FAutoCompleteCommand& B) { // Give preference to commands that actually begin with what the user's typed so far if (A.Command.StartsWith(TypedStr)) { if (!B.Command.StartsWith(TypedStr)) { return true; } } else { if (B.Command.StartsWith(TypedStr)) { return false; } } return A < B; })
```

<a id="sym-1359542"></a>

## UConsole::UpdateCompleteIndices::__anond9dc890a0202

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 577 · function

```
UConsole::UpdateCompleteIndices::__anond9dc890a0202(const FAutoCompleteCommand& A, const FAutoCompleteCommand& B)
```

Лямбда AST · строки 577–595

```
576 Захват лямбды — [this]
579 Если (A.Command.StartsWith(TypedStr))
581   Если (!B.Command.StartsWith(TypedStr))
583     Возвращает true
586 Иначе
588   Если (B.Command.StartsWith(TypedStr))
590     Возвращает false
594 Возвращает A < B
```

<a id="sym-1359543"></a>

## UConsole::SetAutoCompleteFromHistory

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 599 · function

```
void UConsole::SetAutoCompleteFromHistory()
```

AST · строки 599–615

```
601 Записывает в AutoCompleteIndex значение 0
602 Записывает в AutoCompleteCursor значение 0
603 Вызывает AutoComplete.Empty()
605 Цикл — for (int32 i = HistoryBuffer.Num() - 1; i >= 0; --i)
607   Объявляет — FAutoCompleteCommand Cmd;
609   Записывает в Cmd.Command значение HistoryBuffer[i]
610   Записывает в Cmd.Color значение ConsoleSettings->HistoryColor
611   Вызывает Cmd.SetHistory()
613   Вызывает AutoComplete.Add(Cmd)
```

<a id="sym-1359544"></a>

## UConsole::SetInputText

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 617 · function

```
void UConsole::SetInputText(const FString & Text)
```

Выполняет присваивание TypedStr из Text. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 617–620

```
619 Записывает в TypedStr значение Text
```

<a id="sym-1359545"></a>

## UConsole::SetCursorPos

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 622 · function

```
void UConsole::SetCursorPos(int32 Position)
```

Выполняет присваивание TypedStrPos из Position. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 622–625

```
624 Записывает в TypedStrPos значение Position
```

<a id="sym-1359546"></a>

## UConsole::ConsoleCommand

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 627 · function

```
void UConsole::ConsoleCommand(const FString & Command)
```

AST · строки 627–659

```
631 Вызывает HistoryBuffer.Remove(Command)
632 Вызывает HistoryBuffer.Add(Command)
634 Вызывает NormalizeHistoryBuffer()
638 Вызывает SaveConfig()
640 Вызывает OutputText(FString::Printf(TEXT("\n>>> %s <<<"), *Command))
642 Объявляет — UGameInstance* GameInstance = GetOuterUGameViewportClient()->GetGameInstance();
643 Если (ConsoleTargetPlayer != nullptr)
646   Вызывает ConsoleTargetPlayer->PlayerController->ConsoleCommand(Command)
648 Иначе
648   Если (GameInstance && GameInstance->GetFirstLocalPlayerController())
651     Объявляет — APlayerController* PC = GameInstance->GetFirstLocalPlayerController();
652     Вызывает PC->ConsoleCommand(Command)
654   Иначе
657     Вызывает GetOuterUGameViewportClient()->ConsoleCommand(Command)
```

<a id="sym-1359547"></a>

## UConsole::ClearOutput

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 662 · function

```
void UConsole::ClearOutput()
```

AST · строки 662–666

```
664 Записывает в SBHead значение 0
665 Вызывает Scrollback.Empty()
```

<a id="sym-1359548"></a>

## UConsole::OutputTextLine

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 669 · function

```
void UConsole::OutputTextLine(const FString & Text)
```

AST · строки 669–689

```
672 Если (Scrollback.Num() >= ConsoleSettings->MaxScrollbackSize)
674   Вызывает Scrollback.RemoveAt(0, Scrollback.Num() - ConsoleSettings->MaxScrollbackSize + 1)
675   Записывает в SBHead значение ConsoleSettings->MaxScrollbackSize
677 Иначе
679   Операция — SBHead++
683 Вызывает Scrollback.Add(Text)
685 Если (Selection.bActive)
687   Обновляет Selection.Offset операцией += с TextH
```

<a id="sym-1359549"></a>

## UConsole::OutputText

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 692 · function

```
void UConsole::OutputText(const FString & Text)
```

AST · строки 692–713

```
694 Объявляет — FString RemainingText = Text;
695 Объявляет — int32 StringLength = Text.Len();
696 Цикл с условием — while (StringLength > 0)
699   Объявляет — int32 LineLength = RemainingText.Find(TEXT("\n"), ESearchCase::CaseSensitive);
700   Если (LineLength == -1)
703     Записывает в LineLength значение StringLength
707   Вызывает OutputTextLine(RemainingText.Left(LineLength))
710   Записывает в RemainingText значение (RemainingText).Mid(LineLength + 1, MAX_int32)
711   Обновляет StringLength операцией -= с LineLength + 1
```

<a id="sym-1359550"></a>

## UConsole::StartTyping

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 716 · function

```
void UConsole::StartTyping(const FString & Text)
```

AST · строки 716–722

```
718 Объявляет — static const FName TypingName = FName("Typing");
719 Вызывает FakeGotoState(TypingName)
720 Вызывает SetInputText(Text)
721 Вызывает SetCursorPos(Text.Len())
```

<a id="sym-1359551"></a>

## UConsole::FlushPlayerInput

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 725 · function

```
void UConsole::FlushPlayerInput()
```

AST · строки 725–745

```
727 Объявляет — APlayerController* PC = nullptr;
728 Если (ConsoleTargetPlayer)
730   Записывает в PC значение ConsoleTargetPlayer->PlayerController
732 Иначе
734   Объявляет — UWorld* World = GetOuterUGameViewportClient()->GetWorld();
735   Если (ULocalPlayer * LocalPlayer = GEngine->GetFirstGamePlayer(World))
737     Записывает в PC значение LocalPlayer->PlayerController
741 Если (PC && PC->PlayerInput)
743   Вызывает PC->PlayerInput->FlushPressedKeys()
```

<a id="sym-1359552"></a>

## UConsole::ProcessControlKey

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 747 · function

```
bool UConsole::ProcessControlKey(FKey Key,EInputEvent Event)
```

AST с фрагментами · строки 747–796

```
749 Ветка препроцессора — #if PLATFORM_MAC
750   Если (Key == EKeys::LeftCommand || Key == EKeys::RightCommand)
752     Если (Key == EKeys::LeftControl || Key == EKeys::RightControl)
755       Если (Event == IE_Released)
757         Записывает в bCtrl значение false
759       Иначе
759         Если (Event == IE_Pressed)
761           Записывает в bCtrl значение true
764       Возвращает true
766     Иначе
766       Если (bCtrl && Event == IE_Pressed)
768         Если (Key == EKeys::V)
771           Объявляет — FString ClipboardContent;
772           Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
773           Вызывает AppendInputText(ClipboardContent)
774           Возвращает true
776         Иначе
776           Если (Key == EKeys::C)
779             Вызывает FPlatformApplicationMisc::ClipboardCopy(*TypedStr)
780             Возвращает true
782           Иначе
782             Если (Key == EKeys::X)
785               Если (!TypedStr.IsEmpty())
787                 Вызывает FPlatformApplicationMisc::ClipboardCopy(*TypedStr)
788                 Вызывает SetInputText(TEXT(""))
789                 Вызывает SetCursorPos(0)
791               Возвращает true
795   Возвращает false
```

<a id="sym-1359553"></a>

## UConsole::ProcessShiftKey

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 798 · function

```
bool UConsole::ProcessShiftKey(FKey Key,EInputEvent Event)
```

AST · строки 798–815

```
800 Если (Key == EKeys::LeftShift || Key == EKeys::RightShift)
802   Если (Event == IE_Released)
804     Записывает в bShift значение false
806   Иначе
806     Если (Event == IE_Pressed)
808       Записывает в bShift значение true
811   Возвращает true
814 Возвращает false
```

<a id="sym-1359554"></a>

## UConsole::AppendInputText

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 818 · function

```
void UConsole::AppendInputText(const FString & Text)
```

AST · строки 818–849

```
822 Объявляет — const bool bIsAppending = (TypedStrPos > 0 && TypedStrPos == TypedStr.Len());
824 Объявляет — FString TextMod = Text;
825 Объявляет — int32 CurrentPos = 0;
827 Цикл с условием — while (CurrentPos < TextMod.Len())
829   Объявляет — const int32 Character = static_cast<int32>(TextMod[CurrentPos]);
832   Если (Character < 0x20)
834     Вызывает TextMod.RemoveAt(CurrentPos, EAllowShrinking::No)
836   Иначе
838     Операция — ++CurrentPos
842 Вызывает SetInputText( FString::Format(TEXT("{0}{1}{2}"), { FStringView(TypedStr).Left(TypedStrPos), TextMod, FStringView(TypedStr).Right(TypedStr.Len() - TypedStrPos) }))
845 Вызывает SetCursorPos(TypedStrPos + TextMod.Len())
847 Вызывает UpdateCompleteIndices(bIsAppending)
848 Вызывает UpdatePrecompletedInputLine()
```

<a id="sym-1359555"></a>

## UConsole::InputChar_Typing

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 851 · function

```
bool UConsole::InputChar_Typing(FInputDeviceId DeviceId,const FString & Unicode)
```

AST · строки 851–861

```
853 Если (bCaptureKeyInput)
855   Возвращает true
858 Вызывает AppendInputText(Unicode)
860 Возвращает true
```

<a id="sym-1359556"></a>

## UConsole::InputKey_InputLine

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 863 · function

```
bool UConsole::InputKey_InputLine(FInputDeviceId DeviceId,FKey Key,EInputEvent Event,float AmountDepressed,bool bGamepad)
```

AST · строки 863–1211

```
865 Если (Event == IE_Pressed)
867   Записывает в bCaptureKeyInput значение false
871 Объявляет — bool bModifierDown = bCtrl;
872 Объявляет — FModifierKeysState KeyState = FSlateApplication::Get().GetModifierKeys();
873 Обновляет bModifierDown операцией |= с KeyState.IsAltDown() || KeyState.IsCommandDown() || KeyState.IsShiftDown() || KeyState.IsControlDown()
874 Если (GetDefault<UInputSettings>()->ConsoleKeys.Contains(Key) && Event == IE_Pressed && !bModifierDown)
876   Если (ConsoleState == NAME_Typing)
878     Вызывает FakeGotoState(NAME_Open)
879     Записывает в bCaptureKeyInput значение true
881   Иначе
881     Если (ConsoleState == NAME_Open)
883       Вызывает FakeGotoState(NAME_None)
884       Записывает в bCaptureKeyInput значение true
886     Иначе
886       Если (ConsoleState == NAME_None)
888         Вызывает FakeGotoState(NAME_Typing)
889         Записывает в bCaptureKeyInput значение true
891   Возвращает true
894 Объявляет — auto DecrementCursor = [this]() { if (AutoCompleteCursor > 0) { // move cursor within displayed region --AutoCompleteCursor; } else { // can we scroll? if (AutoCompleteIndex > 0) { --AutoCompleteIndex; } else { // wrap around AutoCompleteIndex = FMath::Max(0, AutoComplete.Num() - (int32)MAX_AUTOCOMPLETION_LINES - 1); if (AutoComplete.Num() <= MAX_AUTOCOMPLETION_LINES) { AutoCompleteCursor = AutoComplete.Num() + AutoCompleteCursor - 1; } else { // skip the "x more matches" line when wrapping AutoCompleteIndex++; AutoCompleteCursor = MAX_AUTOCOMPLETION_LINES + AutoCompleteCursor - 1; } } bAutoCompleteLocked = false; } };
927 Объявляет — auto IncrementCursor = [this]() { if (AutoCompleteCursor + 1 < FMath::Min((int32)MAX_AUTOCOMPLETION_LINES, AutoComplete.Num())) { // move cursor within displayed region ++AutoCompleteCursor; } else { // can be negative int32 ScrollRegionSize = AutoComplete.Num() - (int32)MAX_AUTOCOMPLETION_LINES; // can we scroll? if (AutoCompleteIndex < ScrollRegionSize) { ++AutoCompleteIndex; } else { // wrap around AutoCompleteIndex = AutoCompleteCursor = 0; } } };
952 Объявляет — auto FindWordBreak = [](const FString& Str, uint32 StartPos, ESearchDir::Type Direction) { // find the nearest '.' or ' ' int32 SpacePos = Str.Find(TEXT(" "), ESearchCase::CaseSensitive, Direction, StartPos); int32 PeriodPos = Str.Find(TEXT("."), ESearchCase::CaseSensitive, Direction, StartPos); if (Direction == ESearchDir::FromEnd) { return FMath::Max(SpacePos, PeriodPos); } else { int32 Result = SpacePos < 0 ? PeriodPos : (PeriodPos < 0 ? SpacePos : FMath::Min(SpacePos, PeriodPos)); Result = Result == INDEX_NONE ? Str.Len() : Result; return Result; } };
970 Если (ConsoleState != NAME_None)
972   Если (ProcessControlKey(Key, Event))
974     Возвращает true
976   Иначе
976     Если (ProcessShiftKey(Key, Event))
978       Возвращает true
980     Иначе
980       Если (bGamepad)
982         Возвращает false
984       Иначе
984         Если (Key == EKeys::Escape && Event == IE_Released)
986           Если (!TypedStr.IsEmpty())
988             Вызывает SetInputText("")
989             Вызывает SetCursorPos(0)
991             Записывает в AutoCompleteIndex значение 0
992             Записывает в AutoCompleteCursor значение 0
993             Записывает в PrecompletedInputLine значение FString()
994             Записывает в LastAutoCompletedCommand значение nullptr
995             Вызывает AutoComplete.Empty()
996             Записывает в bAutoCompleteLocked значение false
998             Возвращает true
1000           Иначе
1002             Вызывает FakeGotoState(NAME_None)
1005           Возвращает true
1007         Иначе
1007           Если (Key == EKeys::Enter && Event == IE_Released)
1009             Если (!TypedStr.IsEmpty())
1012               Объявляет — FString Temp = TypedStr;
1014               Вызывает SetInputText(TEXT(""))
1015               Вызывает SetCursorPos(0)
1017               Вызывает ConsoleCommand(Temp)
1021               Вызывает OutputText(TEXT(""))
1023               Если (ConsoleState == NAME_Typing)
1026                 Вызывает FakeGotoState(NAME_None)
1029               Вызывает UpdateCompleteIndices()
1031             Иначе
1033               Вызывает FakeGotoState(NAME_None)
1037             Записывает в PrecompletedInputLine значение FString()
1038             Записывает в LastAutoCompletedCommand значение nullptr
1040             Возвращает true
1042           Иначе
1042             Если (Event != IE_Pressed && Event != IE_Repeat)
1044               Если (!bGamepad)
1046                 Возвращает Key != EKeys::LeftMouseButton && Key != EKeys::MiddleMouseButton && Key != EKeys::RightMouseButton
1050               Возвращает false
1052             Иначе
1052               Если (Key == EKeys::Up || (Key == EKeys::Tab && bShift))
1054                 Если (!bCtrl)
1056                   Если (AutoComplete.Num())
1059                     Если (Key == EKeys::Tab)
1061                       Записывает в bCaptureKeyInput значение true
1064                     Если (ConsoleSettings->bOrderTopToBottom)
1066                       Вызывает DecrementCursor()
1068                     Иначе
1070                       Вызывает IncrementCursor()
1073                   Иначе
1075                     Вызывает SetAutoCompleteFromHistory()
1077                   Вызывает SetInputLineFromAutoComplete()
1080               Иначе
1080                 Если (Key == EKeys::Down || (Key == EKeys::Tab && !bShift))
1082                   Если (!bCtrl)
1084                     Если (AutoComplete.Num())
1086                       Объявляет — bool bScroll = AutoComplete.Num() > 1;
1088                       Если (Key == EKeys::Tab)
1090                         Записывает в bCaptureKeyInput значение true
1093                         Записывает в bScroll значение bScroll && LastAutoCompletedCommand == TypedStr
1096                       Если (bScroll)
1098                         Если (ConsoleSettings->bOrderTopToBottom)
1100                           Вызывает IncrementCursor()
1102                         Иначе
1104                           Вызывает DecrementCursor()
1108                     Иначе
1110                       Вызывает SetAutoCompleteFromHistory()
1113                     Вызывает SetInputLineFromAutoComplete()
1115                   Возвращает true
1117                 Иначе
1117                   Если (Key == EKeys::BackSpace)
1119                     Если (TypedStrPos > 0)
1121                       Объявляет — int32 NewPos;
1122                       Если (bCtrl)
1124                         Записывает в NewPos значение FMath::Max(0, FindWordBreak(TypedStr, TypedStrPos, ESearchDir::FromEnd))
1126                       Иначе
1128                         Записывает в NewPos значение TypedStrPos - 1
1131                       Вызывает SetInputText( FString::Format(TEXT("{0}{1}"), { FStringView(TypedStr).Left(NewPos), FStringView(TypedStr).Right(TypedStr.Len() - TypedStrPos) }))
1134                       Вызывает SetCursorPos(NewPos)
1137                       Вызывает UpdateCompleteIndices()
1138                       Вызывает UpdatePrecompletedInputLine()
1141                       Записывает в bAutoCompleteLocked значение false
1143                     Записывает в bCaptureKeyInput значение true
1145                     Возвращает true
1147                   Иначе
1147                     Если (Key == EKeys::Delete)
1149                       Если (TypedStrPos < TypedStr.Len())
1151                         Объявляет — int32 RightStart;
1152                         Если (bCtrl)
1154                           Записывает в RightStart значение FindWordBreak(TypedStr, TypedStrPos + 1, ESearchDir::FromStart)
1156                         Иначе
1158                           Записывает в RightStart значение TypedStrPos + 1
1161                         Вызывает SetInputText( FString::Format(TEXT("{0}{1}"), { FStringView(TypedStr).Left(TypedStrPos), FStringView(TypedStr).Right(TypedStr.Len() - RightStart) }))
1165                         Вызывает UpdateCompleteIndices()
1166                         Вызывает UpdatePrecompletedInputLine()
1168                       Возвращает true
1170                     Иначе
1170                       Если (Key == EKeys::Left)
1172                         Объявляет — int32 NewPos;
1173                         Если (bCtrl)
1175                           Записывает в NewPos значение FMath::Min(FindWordBreak(TypedStr, FMath::Max(0, TypedStrPos - 1), ESearchDir::FromEnd) + 1, TypedStr.Len())
1177                         Иначе
1179                           Записывает в NewPos значение FMath::Max(0, TypedStrPos - 1)
1181                         Вызывает SetCursorPos(NewPos)
1182                         Возвращает true
1184                       Иначе
1184                         Если (Key == EKeys::Right)
1186                           Объявляет — int32 NewPos;
1187                           Если (bCtrl)
1189                             Записывает в NewPos значение FindWordBreak(TypedStr, FMath::Min(TypedStrPos + 1, TypedStr.Len()), ESearchDir::FromStart)
1191                           Иначе
1193                             Записывает в NewPos значение FMath::Min(TypedStr.Len(), TypedStrPos + 1)
1195                           Вызывает SetCursorPos(NewPos)
1196                           Возвращает true
1198                         Иначе
1198                           Если (Key == EKeys::Home)
1200                             Вызывает SetCursorPos(0)
1201                             Возвращает true
1203                           Иначе
1203                             Если (Key == EKeys::End)
1205                               Вызывает SetCursorPos(TypedStr.Len())
1206                               Возвращает true
1210 Возвращает false
```

<a id="sym-1359557"></a>

## UConsole::InputKey_InputLine::__anond9dc890a0302

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 895 · function

```
UConsole::InputKey_InputLine::__anond9dc890a0302()
```

Лямбда AST · строки 895–925

```
894 Захват лямбды — [this]
896 Если (AutoCompleteCursor > 0)
899   Операция — --AutoCompleteCursor
901 Иначе
904   Если (AutoCompleteIndex > 0)
906     Операция — --AutoCompleteIndex
908   Иначе
911     Записывает в AutoCompleteIndex значение FMath::Max(0, AutoComplete.Num() - (int32)MAX_AUTOCOMPLETION_LINES - 1)
912     Если (AutoComplete.Num() <= MAX_AUTOCOMPLETION_LINES)
914       Записывает в AutoCompleteCursor значение AutoComplete.Num() + AutoCompleteCursor - 1
916     Иначе
919       Операция — AutoCompleteIndex++
920       Записывает в AutoCompleteCursor значение MAX_AUTOCOMPLETION_LINES + AutoCompleteCursor - 1
923   Записывает в bAutoCompleteLocked значение false
```

<a id="sym-1359558"></a>

## UConsole::InputKey_InputLine::__anond9dc890a0402

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 928 · function

```
UConsole::InputKey_InputLine::__anond9dc890a0402()
```

Лямбда AST · строки 928–950

```
927 Захват лямбды — [this]
929 Если (AutoCompleteCursor + 1 < FMath::Min((int32)MAX_AUTOCOMPLETION_LINES, AutoComplete.Num()))
932   Операция — ++AutoCompleteCursor
934 Иначе
937   Объявляет — int32 ScrollRegionSize = AutoComplete.Num() - (int32)MAX_AUTOCOMPLETION_LINES;
940   Если (AutoCompleteIndex < ScrollRegionSize)
942     Операция — ++AutoCompleteIndex
944   Иначе
947     Записывает в AutoCompleteIndex значение AutoCompleteCursor = 0
```

<a id="sym-1359559"></a>

## UConsole::InputKey_InputLine::__anond9dc890a0502

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 953 · function

```
UConsole::InputKey_InputLine::__anond9dc890a0502(const FString& Str, uint32 StartPos, ESearchDir::Type Direction)
```

Лямбда AST · строки 953–967

```
952 Захват лямбды — []
955 Объявляет — int32 SpacePos = Str.Find(TEXT(" "), ESearchCase::CaseSensitive, Direction, StartPos);
956 Объявляет — int32 PeriodPos = Str.Find(TEXT("."), ESearchCase::CaseSensitive, Direction, StartPos);
957 Если (Direction == ESearchDir::FromEnd)
959   Возвращает FMath::Max(SpacePos, PeriodPos)
961 Иначе
963   Объявляет — int32 Result = SpacePos < 0 ? PeriodPos : (PeriodPos < 0 ? SpacePos : FMath::Min(SpacePos, PeriodPos));
964   Записывает в Result значение Result == INDEX_NONE ? Str.Len() : Result
965   Возвращает Result
```

<a id="sym-1359560"></a>

## UConsole::SetInputLineFromAutoComplete

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1213 · function

```
void UConsole::SetInputLineFromAutoComplete()
```

AST · строки 1213–1227

```
1215 Если (AutoComplete.Num() > 0)
1217   Объявляет — const int32 Index = AutoCompleteIndex + (AutoCompleteCursor >= 0 ? AutoCompleteCursor : 0);
1218   Объявляет — const FAutoCompleteCommand& Cmd = AutoComplete[Index];
1220   Записывает в TypedStr значение Cmd.Command
1221   Вызывает SetCursorPos(TypedStr.Len())
1222   Записывает в bAutoCompleteLocked значение true
1224   Записывает в PrecompletedInputLine значение Cmd.Command
1225   Записывает в LastAutoCompletedCommand значение Cmd.Command
```

<a id="sym-1359561"></a>

## UConsole::UpdatePrecompletedInputLine

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1229 · function

```
void UConsole::UpdatePrecompletedInputLine()
```

AST · строки 1229–1243

```
1232 Если (AutoComplete.Num() > 0)
1234   Объявляет — const int32 Index = AutoCompleteIndex + (AutoCompleteCursor >= 0 ? AutoCompleteCursor : 0);
1235   Объявляет — const FAutoCompleteCommand& Cmd = AutoComplete[Index];
1236   Записывает в PrecompletedInputLine значение Cmd.Command
1238 Иначе
1241   Записывает в PrecompletedInputLine значение FString()
```

<a id="sym-1359562"></a>

## UConsole::NormalizeHistoryBuffer

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1245 · function

```
void UConsole::NormalizeHistoryBuffer()
```

AST · строки 1245–1256

```
1247 Объявляет — const uint32 Count = MAX_HISTORY_ENTRIES;
1249 Вызывает check(Count > 0)
1251 Если ((uint32)HistoryBuffer.Num() > Count)
1253   Объявляет — uint32 ShrinkCount = (uint32)(HistoryBuffer.Num() - Count);
1254   Вызывает HistoryBuffer.RemoveAt(0, ShrinkCount)
```

<a id="sym-1359563"></a>

## UConsole::PostRender_Console_Typing

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1258 · function

```
void UConsole::PostRender_Console_Typing(UCanvas * Canvas)
```

AST · строки 1258–1272

```
1260 Объявляет — float ClipX = Canvas->ClipX;
1261 Объявляет — float ClipY = Canvas->ClipY;
1262 Объявляет — float PosLeft = 0;
1264 Если (CVarCustomConsolePosEnabled.GetValueOnAnyThread())
1266   Записывает в PosLeft значение (float)CVarConsoleXPos.GetValueOnAnyThread()
1267   Объявляет — float BottomOffset = (float)CVarConsoleYPos.GetValueOnAnyThread();
1268   Записывает в ClipY значение ClipY - BottomOffset
1271 Вызывает PostRender_InputLine(Canvas, FIntPoint(PosLeft, ClipY))
```

<a id="sym-1359564"></a>

## UConsole::BeginState_Typing

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1274 · function

```
void UConsole::BeginState_Typing(FName PreviousStateName)
```

AST · строки 1274–1281

```
1276 Если (PreviousStateName == NAME_None)
1278   Вызывает FlushPlayerInput()
1280 Записывает в bCaptureKeyInput значение true
```

<a id="sym-1359565"></a>

## UConsole::EndState_Typing

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1283 · function

```
void UConsole::EndState_Typing(FName NextStateName)
```

Выполняет присваивание bAutoCompleteLocked из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1283–1286

```
1285 Записывает в bAutoCompleteLocked значение false
```

<a id="sym-1359566"></a>

## UConsole::InputChar_Open

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1288 · function

```
bool UConsole::InputChar_Open(FInputDeviceId DeviceId,const FString & Unicode)
```

AST · строки 1288–1298

```
1290 Если (bCaptureKeyInput)
1292   Возвращает true
1295 Вызывает AppendInputText(Unicode)
1297 Возвращает true
```

<a id="sym-1359567"></a>

## UConsole::InputKey_Open

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1300 · function

```
bool UConsole::InputKey_Open(FInputDeviceId DeviceId,FKey Key,EInputEvent Event,float AmountDepressed,bool bGamepad)
```

AST · строки 1300–1353

```
1302 Если (Key == EKeys::LeftMouseButton)
1304   Если (Event == IE_Pressed)
1306     Записывает в Selection.MousePosDown значение Selection.MousePos
1307     Записывает в Selection.bActive значение true
1308     Записывает в Selection.bMade значение false
1309     Записывает в Selection.Offset значение 0.0f
1310     Возвращает true
1312   Иначе
1312     Если (Event == IE_Released)
1314       Записывает в Selection.MousePosUp значение Selection.MousePos
1315       Записывает в Selection.bCapture значение true
1316       Записывает в Selection.bMade значение true
1317       Возвращает true
1321 Если (Key == EKeys::PageUp || Key == EKeys::MouseScrollUp)
1323   Если (SBPos < Scrollback.Num() - 1)
1325     Если (bCtrl)
1326       Обновляет SBPos операцией += с 5
1327     Иначе
1328       Операция — SBPos++
1330     Если (SBPos >= Scrollback.Num())
1331       Записывает в SBPos значение Scrollback.Num() - 1
1334   Возвращает true
1336 Иначе
1336   Если (Key == EKeys::PageDown || Key == EKeys::MouseScrollDown)
1338     Если (SBPos > 0)
1340       Если (bCtrl)
1341         Обновляет SBPos операцией -= с 5
1342       Иначе
1343         Операция — SBPos--
1345       Если (SBPos < 0)
1346         Записывает в SBPos значение 0
1349     Возвращает true
1352 Возвращает false
```

<a id="sym-1359568"></a>

## UConsole::PostRender_Console_Open

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1355 · function

```
void UConsole::PostRender_Console_Open(UCanvas * Canvas)
```

AST · строки 1355–1458

```
1358 Объявляет — float Height = FMath::FloorToFloat(Canvas->ClipY * 0.75f);
1361 Объявляет — float ClipX = Canvas->ClipX;
1362 Объявляет — float PosTop = 0;
1363 Объявляет — float PosLeft = 0;
1365 Если (CVarCustomConsolePosEnabled.GetValueOnAnyThread())
1367   Записывает в PosLeft значение (float)CVarConsoleXPos.GetValueOnAnyThread()
1368   Объявляет — float BottomOffset = (float)CVarConsoleYPos.GetValueOnAnyThread();
1369   Записывает в Height значение Canvas->ClipY - BottomOffset
1372 Объявляет — UFont* Font = GEngine->GetSmallFont();
1374 Объявляет — const float DPIScale = Canvas->GetDPIScale();
1377 Вызывает Canvas->StrLen(Font, TEXT("M"), TextW, TextH, bDPIAwareStringMeasurement)
1378 Обновляет TextW операцией /= с DPIScale
1379 Обновляет TextH операцией /= с DPIScale
1381 Объявляет — float y = Height - TextH;
1383 Если (Scrollback.Num())
1385   Объявляет — FLinearColor BackgroundColorBlack = ConsoleDefs::AutocompleteBackgroundColor.ReinterpretAsLinear();
1386   Объявляет — FLinearColor BackgroundColorWhite = FLinearColor::White;
1387   Записывает в BackgroundColorBlack.A значение ConsoleSettings->BackgroundOpacityPercentage / 100.0f
1388   Записывает в BackgroundColorWhite.A значение ConsoleSettings->BackgroundOpacityPercentage / 100.0f
1390   Объявляет — FCanvasTextItem ConsoleText(FVector2D(PosLeft, PosTop + Height - 5 - TextH), FText::FromString(TEXT("")), Font, ConsoleSettings->InputColor);
1392   Объявляет — FCanvasTileItem ConsoleTileBlack(FVector2D(PosLeft, 0.0f), DefaultTexture_Black->GetResource(), FVector2D(ClipX, Height + PosTop - TextH), BackgroundColorBlack);
1393   Объявляет — FCanvasTileItem ConsoleTileWhite(FVector2D(PosLeft, 0.0f), DefaultTexture_White->GetResource(), FVector2D(ClipX, Height + PosTop - TextH), BackgroundColorWhite);
1394   Записывает в ConsoleTileBlack.BlendMode значение SE_BLEND_AlphaBlend
1395   Записывает в ConsoleTileWhite.BlendMode значение SE_BLEND_AlphaBlend
1398   Объявляет — int32 idx = SBHead - SBPos - 1;
1400   Объявляет — TArray<FString> SelectedLines;
1403   Цикл с условием — while (y > -TextH && idx >= 0)
1405     Объявляет — float PenX;
1406     Объявляет — float PenY;
1407     Объявляет — float PenZ = 0.1f;
1408     Записывает в PenX значение PosLeft
1409     Записывает в PenY значение PosTop + y
1412     Если (idx < Scrollback.Num())
1414       Объявляет — float ScrollLineXL, ScrollLineYL;
1415       Вызывает Canvas->StrLen(Font, Scrollback[idx], ScrollLineXL, ScrollLineYL, bDPIAwareStringMeasurement)
1416       Обновляет ScrollLineXL операцией /= с DPIScale
1417       Обновляет ScrollLineYL операцией /= с DPIScale
1418       Если (ScrollLineYL > TextH)
1420         Обновляет y операцией -= с (ScrollLineYL - TextH)
1421         Записывает в PenX значение PosLeft
1422         Записывает в PenY значение PosTop + y
1425       Вызывает DrawLine(Canvas, Font, ConsoleTileBlack, ConsoleTileWhite, ConsoleText, Scrollback[idx], PenX, PenY, PosLeft, SelectedLines)
1427     Операция — idx--
1428     Обновляет y операцией -= с TextH
1431   Если (Selection.bCapture && !SelectedLines.IsEmpty())
1433     Вызывает Algo::Reverse(SelectedLines)
1434     Объявляет — const FString SelectedText = FString::Join(SelectedLines, LINE_TERMINATOR);
1436     Если (SelectedText.Len())
1438       Вызывает FPlatformApplicationMisc::ClipboardCopy(*SelectedText)
1441     Записывает в Selection.bCapture значение false
1448 Объявляет — FLinearColor BackgroundColor = ConsoleDefs::AutocompleteBackgroundColor.ReinterpretAsLinear();
1449 Записывает в BackgroundColor.A значение ConsoleSettings->BackgroundOpacityPercentage / 100.0f
1451 Объявляет — FCanvasTileItem ConsoleTile(FVector2D(PosLeft, 0.0f), DefaultTexture_Black->GetResource(), FVector2D(ClipX, y + TextH), BackgroundColor);
1452 Записывает в ConsoleTile.BlendMode значение SE_BLEND_AlphaBlend
1454 Вызывает Canvas->DrawItem(ConsoleTile)
1457 Вызывает PostRender_InputLine(Canvas, FIntPoint(PosLeft, PosTop + Height + 6 + TextH))
```

<a id="sym-1359569"></a>

## UConsole::DrawLine

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1460 · function

```
void UConsole::DrawLine(UCanvas * Canvas,UFont * Font,FCanvasTileItem & TileBlack,FCanvasTileItem & TileWhite,FCanvasTextItem ConsoleText,const FString & Line,float PenX,float PenY,float PosLeft,TArray<FString> & SelectedLines)
```

AST · строки 1460–1727

```
1465 Объявляет — float ClipX = Canvas->ClipX;
1466 Объявляет — bool bLineSelected = false;
1467 Объявляет — bool bLineSelectedWhole = false;
1468 Объявляет — bool bLineUnselectedWhole = false;
1469 Объявляет — bool bLineSelectedDown = false;
1470 Объявляет — bool bLineSelectedUp = false;
1471 Объявляет — bool bLineSelectTopToBottom = true;
1472 Объявляет — float PosInLineDown = 0.0f;
1473 Объявляет — float PosInLineUp = 0.0f;
1474 Объявляет — int32 PosInStringDown = 0;
1475 Объявляет — int32 PosInStringUp = 0;
1477 Если (Selection.bActive)
1480   Объявляет — float PenY0 = PenY;
1481   Объявляет — float PenY1 = PenY + TextH;
1482   Объявляет — float PosDownY0 = Selection.MousePosDown.Y;
1483   Объявляет — float PosUpY1 = Selection.bMade ? Selection.MousePosUp.Y : Selection.MousePos.Y;
1486   Обновляет PosDownY0 операцией -= с Selection.Offset
1487   Обновляет PosUpY1 операцией -= с Selection.Offset
1489   Записывает в bLineSelectedDown значение (PosDownY0 >= PenY0) && (PosDownY0 <= PenY1)
1490   Если (bLineSelectedDown)
1493     Вызывает GetPosInTextLine(Canvas, Font, Line, Selection.MousePosDown.X, PosInLineDown, PosInStringDown)
1496   Записывает в bLineSelectedUp значение (PosUpY1 >= PenY0) && (PosUpY1 <= PenY1)
1497   Если (bLineSelectedUp)
1500     Объявляет — float MousePosUpX = Selection.bMade ? Selection.MousePosUp.X : Selection.MousePos.X;
1501     Вызывает GetPosInTextLine(Canvas, Font, Line, MousePosUpX, PosInLineUp, PosInStringUp)
1504   Если (PosDownY0 > PosUpY1)
1507     Вызывает Swap(PosDownY0, PosUpY1)
1509     Записывает в bLineSelectTopToBottom значение false
1510     Записывает в bLineSelectedDown значение !bLineSelectedDown
1511     Записывает в bLineSelectedUp значение !bLineSelectedUp
1514   Объявляет — auto Overlaps = [](float PenY0, float PenY1, float PosDownY0, float PosUpY1) { return (PosUpY1 >= PenY0) && (PosDownY0 <= PenY1); };
1519   Записывает в bLineSelected значение Overlaps(PenY0, PenY1, PosDownY0, PosUpY1)
1520   Записывает в bLineSelectedWhole значение (PosUpY1 > PenY1) && (PosDownY0 < PenY0)
1521   Записывает в bLineUnselectedWhole значение bLineSelectedUp && (PosInLineUp <= 0.0f)
1524 Если (!bLineUnselectedWhole && !bLineSelectedWhole && bLineSelectedDown && bLineSelectedUp)
1528   Если (PosInLineDown > PosInLineUp)
1530     Вызывает Swap(PosInLineDown, PosInLineUp)
1531     Вызывает Swap(PosInStringDown, PosInStringUp)
1536   Записывает в TileBlack.Position значение FVector2D(PosLeft, PenY)
1537   Записывает в TileBlack.Size значение FVector2D(PosInLineDown, TextH)
1538   Вызывает Canvas->DrawItem(TileBlack)
1540   Вызывает ConsoleText.SetColor(FLinearColor::White)
1541   Объявляет — FString Segment = Line.Mid(0, PosInStringDown + 1);
1543   Записывает в ConsoleText.Text значение FText::FromString(Segment)
1544   Вызывает Canvas->DrawItem(ConsoleText, PenX, PenY)
1548   Записывает в TileWhite.Position значение FVector2D(PosInLineDown, PenY)
1549   Записывает в TileWhite.Size значение FVector2D(PosInLineUp - PosInLineDown, TextH)
1550   Вызывает Canvas->DrawItem(TileWhite)
1552   Вызывает ConsoleText.SetColor(FLinearColor::Black)
1553   Объявляет — int32 PosCharDown = (PosInStringDown > 0) ? PosInStringDown + 1 : 0;
1554   Объявляет — FString Segment = Line.Mid(PosCharDown, PosInStringUp - PosCharDown + 1);
1556   Записывает в ConsoleText.Text значение FText::FromString(Segment)
1557   Вызывает Canvas->DrawItem(ConsoleText, PenX + PosInLineDown, PenY)
1561   Записывает в TileBlack.Position значение FVector2D(PosInLineUp, PenY)
1562   Записывает в TileBlack.Size значение FVector2D(ClipX - PosInLineUp, TextH)
1563   Вызывает Canvas->DrawItem(TileBlack)
1565   Вызывает ConsoleText.SetColor(FLinearColor::White)
1566   Объявляет — int32 PosCharUp = (PosInLineUp > 0) ? PosInStringUp + 1 : 0;
1567   Объявляет — FString Segment = Line.Mid(PosCharUp, Line.Len());
1569   Записывает в ConsoleText.Text значение FText::FromString(Segment)
1570   Вызывает Canvas->DrawItem(ConsoleText, PenX + PosInLineUp, PenY)
1572   Если (Selection.bCapture)
1574     Объявляет — int32 PosCharDown = PosInStringDown + 1;
1575     Объявляет — FString Segment = Line.Mid(PosCharDown, PosInStringUp - PosCharDown + 1);
1576     Вызывает SelectedLines.Add(Segment)
1579 Иначе
1579   Если (!bLineUnselectedWhole && !bLineSelectedWhole && bLineSelectedDown)
1583     Объявляет — float LineWidth = GetPosTextLineEnd(Canvas, Font, Line);
1585     Если (!bLineSelectTopToBottom)
1587       Вызывает Swap(PosInLineDown, PosInLineUp)
1588       Вызывает Swap(PosInStringDown, PosInStringUp)
1593     Записывает в TileBlack.Position значение FVector2D(PosLeft, PenY)
1594     Записывает в TileBlack.Size значение FVector2D(PosInLineDown, TextH)
1595     Вызывает Canvas->DrawItem(TileBlack)
1597     Вызывает ConsoleText.SetColor(FLinearColor::White)
1598     Объявляет — FString Segment = Line.Mid(0, PosInStringDown + 1);
1600     Записывает в ConsoleText.Text значение FText::FromString(Segment)
1601     Вызывает Canvas->DrawItem(ConsoleText, PenX, PenY)
1605     Записывает в TileWhite.Position значение FVector2D(PosInLineDown, PenY)
1606     Записывает в TileWhite.Size значение FVector2D(LineWidth - PosInLineDown, TextH)
1607     Вызывает Canvas->DrawItem(TileWhite)
1609     Вызывает ConsoleText.SetColor(FLinearColor::Black)
1610     Объявляет — int32 PosCharDown = (PosInStringDown > 0) ? PosInStringDown + 1 : 0;
1611     Объявляет — FString Segment = Line.Mid(PosCharDown, Line.Len());
1613     Записывает в ConsoleText.Text значение FText::FromString(Segment)
1614     Вызывает Canvas->DrawItem(ConsoleText, PenX + PosInLineDown, PenY)
1618     Записывает в TileBlack.Position значение FVector2D(LineWidth, PenY)
1619     Записывает в TileBlack.Size значение FVector2D(ClipX - LineWidth, TextH)
1620     Вызывает Canvas->DrawItem(TileBlack)
1622     Если (Selection.bCapture)
1624       Объявляет — int32 PosCharDown = (PosInStringDown > 0) ? PosInStringDown + 1 : 0;
1625       Объявляет — FString Segment = Line.Mid(PosCharDown, Line.Len());
1626       Вызывает SelectedLines.Add(Segment)
1629   Иначе
1629     Если (!bLineSelectedWhole && bLineSelectedUp)
1633       Если (!bLineSelectTopToBottom)
1635         Вызывает Swap(PosInLineDown, PosInLineUp)
1636         Вызывает Swap(PosInStringDown, PosInStringUp)
1641       Записывает в TileWhite.Position значение FVector2D(PosLeft, PenY)
1642       Записывает в TileWhite.Size значение FVector2D(PosInLineUp, TextH)
1643       Вызывает Canvas->DrawItem(TileWhite)
1645       Вызывает ConsoleText.SetColor(FLinearColor::Black)
1646       Объявляет — int32 PosCharUp = (PosInLineUp > 0.0f) ? PosInStringUp + 1 : 0;
1647       Объявляет — FString Segment = Line.Mid(0, PosCharUp);
1648       Записывает в ConsoleText.Text значение FText::FromString(Segment)
1649       Вызывает Canvas->DrawItem(ConsoleText, PenX, PenY)
1653       Записывает в TileBlack.Position значение FVector2D(PosInLineUp, PenY)
1654       Записывает в TileBlack.Size значение FVector2D(ClipX - PosInLineUp, TextH)
1655       Вызывает Canvas->DrawItem(TileBlack)
1657       Вызывает ConsoleText.SetColor(FLinearColor::White)
1658       Объявляет — int32 PosCharUp = (PosInLineUp > 0.0f) ? PosInStringUp + 1 : 0;
1659       Объявляет — FString Segment = Line.Mid(PosCharUp, Line.Len());
1661       Записывает в ConsoleText.Text значение FText::FromString(Segment)
1662       Вызывает Canvas->DrawItem(ConsoleText, PenX + PosInLineUp, PenY)
1664       Если (Selection.bCapture)
1666         Объявляет — int32 PosCharUp = (PosInLineUp > 0.0f) ? PosInStringUp + 1 : 0;
1667         Объявляет — FString Segment = Line.Mid(0, PosCharUp);
1668         Если (!Segment.IsEmpty())
1670           Вызывает SelectedLines.Add(Segment)
1674     Иначе
1674       Если (bLineSelected)
1678         Объявляет — float LineWidth = GetPosTextLineEnd(Canvas, Font, Line);
1682         Записывает в TileWhite.Position значение FVector2D(PosLeft, PenY)
1683         Записывает в TileWhite.Size значение FVector2D(LineWidth, TextH)
1684         Вызывает Canvas->DrawItem(TileWhite)
1686         Вызывает ConsoleText.SetColor(FLinearColor::Black)
1687         Объявляет — FString Segment = Line.Mid(0, Line.Len());
1689         Записывает в ConsoleText.Text значение FText::FromString(Segment)
1690         Вызывает Canvas->DrawItem(ConsoleText, PenX, PenY)
1694         Записывает в TileBlack.Position значение FVector2D(LineWidth, PenY)
1695         Записывает в TileBlack.Size значение FVector2D(ClipX - LineWidth, TextH)
1696         Вызывает Canvas->DrawItem(TileBlack)
1698         Если (Selection.bCapture)
1700           Вызывает SelectedLines.Add(Line)
1703       Иначе
1707         Объявляет — float LineWidth = GetPosTextLineEnd(Canvas, Font, Line);
1710         Записывает в TileBlack.Position значение FVector2D(PosLeft, PenY)
1711         Записывает в TileBlack.Size значение FVector2D(LineWidth, TextH)
1712         Вызывает Canvas->DrawItem(TileBlack)
1714         Вызывает ConsoleText.SetColor(FLinearColor::White)
1715         Объявляет — FString Segment = Line.Mid(0, Line.Len());
1717         Записывает в ConsoleText.Text значение FText::FromString(Segment)
1718         Вызывает Canvas->DrawItem(ConsoleText, PenX, PenY)
1722         Записывает в TileBlack.Position значение FVector2D(LineWidth, PenY)
1723         Записывает в TileBlack.Size значение FVector2D(ClipX - LineWidth, TextH)
1724         Вызывает Canvas->DrawItem(TileBlack)
```

<a id="sym-1359570"></a>

## UConsole::DrawLine::__anond9dc890a0602

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1515 · function

```
UConsole::DrawLine::__anond9dc890a0602(float PenY0, float PenY1, float PosDownY0, float PosUpY1)
```

Лямбда AST · строки 1515–1517

```
1514 Захват лямбды — []
1516 Возвращает (PosUpY1 >= PenY0) && (PosDownY0 <= PenY1)
```

<a id="sym-1359571"></a>

## UConsole::GetPosInTextLine

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1729 · function

```
void UConsole::GetPosInTextLine(UCanvas * Canvas,UFont * Font,const FString & Line,float MousePosX,float & PosInLine,int32 & PosInString)
```

AST · строки 1729–1747

```
1732 Объявляет — float CharPos = 0.0f;
1733 Цикл — for (int32 i = 0; i < Line.Len(); ++i)
1735   Объявляет — FString LineChar1 = FString::Printf(TEXT("%c"), Line[i]);
1736   Объявляет — float CharW1, CharH1;
1737   Вызывает Canvas->StrLen(Font, LineChar1, CharW1, CharH1, bDPIAwareStringMeasurement)
1738   Обновляет CharPos операцией += с CharW1
1740   Если (CharPos > MousePosX)
1742     Выходит из ближайшего цикла или switch — break;
1744   Записывает в PosInLine значение CharPos
1745   Записывает в PosInString значение i
```

<a id="sym-1359572"></a>

## UConsole::GetPosTextLineEnd

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1749 · function

```
float UConsole::GetPosTextLineEnd(UCanvas * Canvas,UFont * Font,const FString & Line)
```

AST · строки 1749–1763

```
1752 Объявляет — float CharPos = 0.0f;
1753 Цикл — for (int32 i = 0; i < Line.Len(); ++i)
1755   Объявляет — FString LineChar1 = FString::Printf(TEXT("%c"), Line[i]);
1756   Объявляет — float CharW1, CharH1;
1757   Вызывает Canvas->StrLen(Font, LineChar1, CharW1, CharH1, bDPIAwareStringMeasurement)
1759   Обновляет CharPos операцией += с CharW1
1762 Возвращает CharPos
```

<a id="sym-1359573"></a>

## UConsole::BeginState_Open

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1765 · function

```
void UConsole::BeginState_Open(FName PreviousStateName)
```

AST · строки 1765–1786

```
1767 Записывает в bCaptureKeyInput значение true
1770 Записывает в SBPos значение 0
1771 Записывает в bCtrl значение false
1772 Записывает в bShift значение false
1774 Если (PreviousStateName == NAME_None)
1776   Вызывает FlushPlayerInput()
1780 Записывает в PreviousMouseCaptureMode значение GetOuterUGameViewportClient()->GetMouseCaptureMode()
1781 Вызывает GetOuterUGameViewportClient()->SetMouseCaptureMode(EMouseCaptureMode::CaptureDuringMouseDown)
1782 Записывает в Selection.bActive значение false
1783 Записывает в Selection.bCapture значение false
1784 Записывает в Selection.bMade значение false
1785 Записывает в Selection.Offset значение 0.0f
```

<a id="sym-1359574"></a>

## UConsole::EndState_Open

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1788 · function

```
void UConsole::EndState_Open(FName NextStateName)
```

AST · строки 1788–1795

```
1791 Если (GetOuterUGameViewportClient()->GetMouseCaptureMode() == EMouseCaptureMode::CaptureDuringMouseDown)
1793   Вызывает GetOuterUGameViewportClient()->SetMouseCaptureMode(PreviousMouseCaptureMode)
```

<a id="sym-1359575"></a>

## UConsole::InputChar

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1797 · function

```
bool UConsole::InputChar(FInputDeviceId DeviceId,const FString & Unicode)
```

AST · строки 1797–1808

```
1799 Если (ConsoleState == NAME_Typing)
1801   Возвращает InputChar_Typing(DeviceId, Unicode)
1803 Если (ConsoleState == NAME_Open)
1805   Возвращает InputChar_Open(DeviceId, Unicode)
1807 Возвращает bCaptureKeyInput
```

<a id="sym-1359576"></a>

## UConsole::InputKey

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1810 · function

```
bool UConsole::InputKey(FInputDeviceId DeviceId,FKey Key,EInputEvent Event,float AmountDepressed,bool bGamepad)
```

AST · строки 1810–1830

```
1812 Объявляет — bool bWasConsumed = InputKey_InputLine(DeviceId, Key, Event, AmountDepressed, bGamepad);
1814 Если (!bWasConsumed)
1816   Если (ConsoleState == NAME_Typing)
1819     Возвращает true
1821   Если (ConsoleState == NAME_Open)
1823     Записывает в bWasConsumed значение InputKey_Open(DeviceId, Key, Event, AmountDepressed, bGamepad)
1825     Возвращает true
1829 Возвращает bWasConsumed
```

<a id="sym-1359577"></a>

## UConsole::MouseMove

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1832 · function

```
void UConsole::MouseMove(FViewport * Viewport,int32 X,int32 Y)
```

AST · строки 1832–1835

```
1834 Записывает в Selection.MousePos значение FVector2f(X, Y)
```

<a id="sym-1359578"></a>

## UConsole::CapturedMouseMove

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1837 · function

```
void UConsole::CapturedMouseMove(FViewport * InViewport,int32 X,int32 Y)
```

AST · строки 1837–1840

```
1839 Записывает в Selection.MousePos значение FVector2f(X, Y)
```

<a id="sym-1359579"></a>

## UConsole::PostRender_Console

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1842 · function

```
void UConsole::PostRender_Console(UCanvas * Canvas)
```

AST · строки 1842–1861

```
1844 Если (ConsoleState == NAME_None)
1846   Завершает вызов без значения
1849 Вызывает Canvas->ApplySafeZoneTransform()
1851 Если (ConsoleState == NAME_Typing)
1853   Вызывает PostRender_Console_Typing(Canvas)
1855 Иначе
1855   Если (ConsoleState == NAME_Open)
1857     Вызывает PostRender_Console_Open(Canvas)
1860 Вызывает Canvas->PopSafeZoneTransform()
```

<a id="sym-1359580"></a>

## UConsole::PostRender_InputLine

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1863 · function

```
void UConsole::PostRender_InputLine(UCanvas * Canvas,FIntPoint UserInputLinePos)
```

AST · строки 1863–2082

```
1865 Объявляет — float xl, yl;
1867 Объявляет — const FString TypedInputText = FString::Printf(TEXT("%s%s"), *ConsoleDefs::LeadingInputText, *TypedStr);
1868 Объявляет — const FString PrecompletedInputText = !PrecompletedInputLine.IsEmpty() ? PrecompletedInputLine.RightChop(TypedStr.Len()) : FString();
1870 Объявляет — const float DPIScale = Canvas->GetDPIScale();
1873 Объявляет — UFont* Font = GEngine->GetSmallFont();
1875 Вызывает Canvas->StrLen(Font, TypedInputText, xl, yl, bDPIAwareStringMeasurement)
1876 Обновляет xl операцией /= с DPIScale
1877 Обновляет yl операцией /= с DPIScale
1879 Объявляет — float ClipX = Canvas->ClipX;
1880 Объявляет — float ClipY = Canvas->ClipY;
1883 Объявляет — FLinearColor BackgroundColor = ConsoleDefs::AutocompleteBackgroundColor.ReinterpretAsLinear();
1884 Записывает в BackgroundColor.A значение ConsoleSettings->BackgroundOpacityPercentage / 100.0f
1885 Объявляет — FCanvasTileItem ConsoleTile(FVector2D(UserInputLinePos.X, UserInputLinePos.Y - 6 - yl), DefaultTexture_Black->GetResource(), FVector2D(ClipX, yl + 6), FVector2D(0.0f, 0.0f), FVector2D(1.0f, 1.0f), BackgroundColor);
1888 Записывает в ConsoleTile.BlendMode значение SE_BLEND_AlphaBlend
1890 Вызывает Canvas->DrawItem(ConsoleTile)
1893 Вызывает ConsoleTile.SetColor(ConsoleDefs::BorderColor)
1894 Записывает в ConsoleTile.Texture значение DefaultTexture_White->GetResource()
1895 Записывает в ConsoleTile.Size значение FVector2D(ClipX, 2.0f)
1896 Вызывает Canvas->DrawItem(ConsoleTile)
1899 Объявляет — FText Str = FText::FromString(TypedInputText);
1900 Объявляет — FCanvasTextItem ConsoleText(FVector2D(UserInputLinePos.X, UserInputLinePos.Y - 3 - yl), Str, Font, ConsoleSettings->InputColor);
1901 Вызывает ConsoleText.EnableShadow(FLinearColor::Black)
1902 Вызывает Canvas->DrawItem(ConsoleText)
1905 Если (!PrecompletedInputText.IsEmpty())
1907   Вызывает ConsoleText.SetColor(ConsoleSettings->AutoCompleteFadedColor)
1908   Записывает в ConsoleText.Text значение FText::FromString(PrecompletedInputText)
1909   Вызывает Canvas->DrawItem(ConsoleText, UserInputLinePos.X + xl, UserInputLinePos.Y - 3 - yl)
1913 Если (AutoComplete.Num() > 0)
1915   Объявляет — int32 StartIdx = AutoCompleteIndex;
1916   Если (StartIdx < 0)
1918     Записывает в StartIdx значение FMath::Max(0, AutoComplete.Num() + StartIdx)
1921   Вызывает Canvas->StrLen(Font, *ConsoleDefs::LeadingInputText, xl, yl, bDPIAwareStringMeasurement)
1922   Обновляет xl операцией /= с DPIScale
1923   Обновляет yl операцией /= с DPIScale
1925   Объявляет — float y = UserInputLinePos.Y - 6.0f - (yl * 2.0f);
1928   Объявляет — FLinearColor AutoCompleteBackgroundColor = ConsoleDefs::AutocompleteBackgroundColor;
1929   Записывает в AutoCompleteBackgroundColor.A значение ConsoleSettings->BackgroundOpacityPercentage / 100.0f
1930   Вызывает ConsoleTile.SetColor(AutoCompleteBackgroundColor)
1931   Записывает в ConsoleTile.Texture значение DefaultTexture_White->GetResource()
1934   Объявляет — TArray<const FAutoCompleteCommand*> AutoCompleteElements;
1936   Вызывает AutoCompleteElements.Empty(MAX_AUTOCOMPLETION_LINES + 1)
1938   Объявляет — float MaxLeftWidth = 0;
1939   Объявляет — float MaxRightWidth = 0;
1940   Цикл — for (int32 MatchIdx = 0; MatchIdx < MAX_AUTOCOMPLETION_LINES && MatchIdx < AutoComplete.Num(); MatchIdx++)
1942     Объявляет — const FAutoCompleteCommand& Cmd = AutoComplete[StartIdx + MatchIdx];
1943     Вызывает AutoCompleteElements.Add(&Cmd)
1946     Объявляет — float CmdLenX, CmdLenY;
1947     Вызывает Canvas->StrLen(Font, Cmd.GetLeft(), CmdLenX, CmdLenY, bDPIAwareStringMeasurement)
1948     Обновляет CmdLenX операцией /= с DPIScale
1949     Обновляет CmdLenY операцией /= с DPIScale
1950     Записывает в MaxLeftWidth значение FMath::Max(MaxLeftWidth, CmdLenX)
1951     Если (!Cmd.Desc.IsEmpty())
1953       Объявляет — float DescLenX, DescLenY;
1954       Вызывает Canvas->StrLen(Font, Cmd.GetRight(), DescLenX, DescLenY, bDPIAwareStringMeasurement)
1955       Обновляет DescLenX операцией /= с DPIScale
1956       Обновляет DescLenY операцией /= с DPIScale
1957       Записывает в MaxRightWidth значение FMath::Max(MaxRightWidth, ConsoleDefs::AutocompleteGap + DescLenX)
1962   Если (AutoComplete.Num() > MAX_AUTOCOMPLETION_LINES)
1964     Объявляет — static FAutoCompleteCommand MoreMatchesLine;
1966     Записывает в MoreMatchesLine.Command значение FString::Printf(TEXT("[%i more matches]"), (AutoComplete.Num() - MAX_AUTOCOMPLETION_LINES))
1967     Записывает в MoreMatchesLine.Color значение ConsoleSettings->AutoCompleteFadedColor
1968     Вызывает AutoCompleteElements.Add(&MoreMatchesLine)
1972   Объявляет — float MaxWidth = (MaxLeftWidth + MaxRightWidth);
1973   Объявляет — float Height = AutoCompleteElements.Num() * yl;
1974   Объявляет — int32 Border = 4;
1977   Записывает в ConsoleTile.Size значение FVector2D(MaxWidth + 2 * Border, Height + 2 * Border)
1978   Вызывает ConsoleTile.SetColor(AutoCompleteBackgroundColor)
1981   Записывает в ConsoleTile.BlendMode значение SE_BLEND_AlphaBlend
1983   Вызывает Canvas->DrawItem(ConsoleTile, UserInputLinePos.X + xl - Border, y + yl - Height - Border)
1986   Объявляет — FCanvasBoxItem ConsoleOutline(ConsoleTile.Position, FVector2D(MaxWidth + 2 * Border, Height + 2 * Border));
1987   Вызывает ConsoleOutline.SetColor(ConsoleDefs::BorderColor)
1988   Записывает в ConsoleOutline.BlendMode значение SE_BLEND_Opaque
1989   Вызывает Canvas->DrawItem(ConsoleOutline, UserInputLinePos.X + xl - Border, y + yl - Height - Border)
1992   Объявляет — auto DrawElement = [&](const FAutoCompleteCommand& AutoCompleteElement, int32 i, int32 Num) { const bool bCursorLineColor = (i == AutoCompleteCursor); const bool bMoreMatches = (Num > MAX_AUTOCOMPLETION_LINES && i == Num - 1); const bool bHistory = AutoCompleteElement.IsHistory(); int CmdXOffset = 0; FColor LeftC = AutoCompleteElement.Color; FColor RightC = ConsoleSettings->AutoCompleteFadedColor; if (bCursorLineColor) { ConsoleTile.Size = FVector2D(MaxWidth, yl); ConsoleTile.SetColor(ConsoleDefs::CursorLineColor); ConsoleTile.BlendMode = SE_BLEND_Opaque; Canvas->DrawItem(ConsoleTile, UserInputLinePos.X + xl, y); LeftC = ConsoleDefs::CursorColor; } if (bHistory) { // > HistoryElement has the strings swapped so we need to swap the colors Swap(LeftC, RightC); } float CommandWidth, CommandHeight; Canvas->StrLen(Font, AutoCompleteElement.Command, CommandWidth, CommandHeight, bDPIAwareStringMeasurement); CommandWidth /= DPIScale; CommandHeight /= DPIScale; if (bMoreMatches) { // Center the "x more matches" line, unless that would put it further right than the descriptions CmdXOffset = FMath::Min((MaxWidth / 2) - (CommandWidth / 2), MaxLeftWidth + ConsoleDefs::AutocompleteGap); } ConsoleText.SetColor(LeftC); ConsoleText.Text = FText::FromString(AutoCompleteElement.GetLeft()); Canvas->DrawItem(ConsoleText, UserInputLinePos.X + CmdXOffset + xl, y); float DescriptionWidth, DescriptionHeight; Canvas->StrLen(Font, AutoCompleteElement.GetRight(), DescriptionWidth, DescriptionHeight, bDPIAwareStringMeasurement); DescriptionWidth /= DPIScale; DescriptionHeight /= DPIScale; float DescriptionX = UserInputLinePos.X + xl + ConsoleDefs::AutocompleteGap; float DescriptionOverflow = DescriptionX + MaxLeftWidth + DescriptionWidth - Canvas->SizeX; if (DescriptionOverflow > 0) { // Horizontal overflow due to low resolution or an overly long description; forgo justification DescriptionX = FMath::Max(DescriptionX + CommandWidth, DescriptionX + MaxLeftWidth - DescriptionOverflow); } else { DescriptionX += MaxLeftWidth; } ConsoleText.SetColor(RightC); ConsoleText.Text = FText::FromString(AutoCompleteElement.GetRight()); Canvas->DrawItem(ConsoleText, DescriptionX, y); y -= yl; };
2056   Если (ConsoleSettings->bOrderTopToBottom)
2058     Цикл — for (int32 Num = AutoCompleteElements.Num(), i = Num - 1; i >= 0; --i)
2060       Вызывает DrawElement(*AutoCompleteElements[i], i, Num)
2063   Иначе
2065     Цикл — for (int32 Num = AutoCompleteElements.Num(), i = 0; i < Num; ++i)
2067       Вызывает DrawElement(*AutoCompleteElements[i], i, Num)
2073 Объявляет — const FString TypedInputTextUpToCursor = FString::Printf(TEXT("%s%s"), *ConsoleDefs::LeadingInputText, *TypedStr.Left(TypedStrPos));
2074 Вызывает Canvas->StrLen(Font, TypedInputTextUpToCursor, xl, yl, bDPIAwareStringMeasurement)
2075 Обновляет xl операцией /= с DPIScale
2076 Обновляет yl операцией /= с DPIScale
2078 Вызывает ConsoleText.SetColor(ConsoleDefs::CursorColor)
2079 Записывает в ConsoleText.Text значение FText::FromString(FString("_"))
2080 Вызывает Canvas->DrawItem(ConsoleText, UserInputLinePos.X + xl, UserInputLinePos.Y - 1.0f - yl)
```

<a id="sym-1359581"></a>

## UConsole::PostRender_InputLine::__anond9dc890a0702

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 1993 · function

```
UConsole::PostRender_InputLine::__anond9dc890a0702(const FAutoCompleteCommand& AutoCompleteElement, int32 i, int32 Num)
```

Лямбда AST · строки 1993–2054

```
1992 Захват лямбды — [&]
1994 Объявляет — const bool bCursorLineColor = (i == AutoCompleteCursor);
1995 Объявляет — const bool bMoreMatches = (Num > MAX_AUTOCOMPLETION_LINES && i == Num - 1);
1996 Объявляет — const bool bHistory = AutoCompleteElement.IsHistory();
1997 Объявляет — int CmdXOffset = 0;
1999 Объявляет — FColor LeftC = AutoCompleteElement.Color;
2000 Объявляет — FColor RightC = ConsoleSettings->AutoCompleteFadedColor;
2002 Если (bCursorLineColor)
2004   Записывает в ConsoleTile.Size значение FVector2D(MaxWidth, yl)
2005   Вызывает ConsoleTile.SetColor(ConsoleDefs::CursorLineColor)
2006   Записывает в ConsoleTile.BlendMode значение SE_BLEND_Opaque
2007   Вызывает Canvas->DrawItem(ConsoleTile, UserInputLinePos.X + xl, y)
2008   Записывает в LeftC значение ConsoleDefs::CursorColor
2011 Если (bHistory)
2014   Вызывает Swap(LeftC, RightC)
2017 Объявляет — float CommandWidth, CommandHeight;
2018 Вызывает Canvas->StrLen(Font, AutoCompleteElement.Command, CommandWidth, CommandHeight, bDPIAwareStringMeasurement)
2019 Обновляет CommandWidth операцией /= с DPIScale
2020 Обновляет CommandHeight операцией /= с DPIScale
2022 Если (bMoreMatches)
2025   Записывает в CmdXOffset значение FMath::Min((MaxWidth / 2) - (CommandWidth / 2), MaxLeftWidth + ConsoleDefs::AutocompleteGap)
2028 Вызывает ConsoleText.SetColor(LeftC)
2029 Записывает в ConsoleText.Text значение FText::FromString(AutoCompleteElement.GetLeft())
2030 Вызывает Canvas->DrawItem(ConsoleText, UserInputLinePos.X + CmdXOffset + xl, y)
2032 Объявляет — float DescriptionWidth, DescriptionHeight;
2033 Вызывает Canvas->StrLen(Font, AutoCompleteElement.GetRight(), DescriptionWidth, DescriptionHeight, bDPIAwareStringMeasurement)
2034 Обновляет DescriptionWidth операцией /= с DPIScale
2035 Обновляет DescriptionHeight операцией /= с DPIScale
2037 Объявляет — float DescriptionX = UserInputLinePos.X + xl + ConsoleDefs::AutocompleteGap;
2038 Объявляет — float DescriptionOverflow = DescriptionX + MaxLeftWidth + DescriptionWidth - Canvas->SizeX;
2040 Если (DescriptionOverflow > 0)
2043   Записывает в DescriptionX значение FMath::Max(DescriptionX + CommandWidth, DescriptionX + MaxLeftWidth - DescriptionOverflow)
2045 Иначе
2047   Обновляет DescriptionX операцией += с MaxLeftWidth
2050 Вызывает ConsoleText.SetColor(RightC)
2051 Записывает в ConsoleText.Text значение FText::FromString(AutoCompleteElement.GetRight())
2052 Вызывает Canvas->DrawItem(ConsoleText, DescriptionX, y)
2053 Обновляет y операцией -= с yl
```

<a id="sym-1359582"></a>

## UConsole::ConsoleActive

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 2084 · function

```
bool UConsole::ConsoleActive() const
```

AST · строки 2084–2087

```
2086 Возвращает (ConsoleState != NAME_None)
```

<a id="sym-1359583"></a>

## UConsole::FakeGotoState

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 2089 · function

```
void UConsole::FakeGotoState(FName NextStateName)
```

AST · строки 2089–2151

```
2091 Если (ConsoleState == NAME_Typing)
2093   Вызывает EndState_Typing(NextStateName)
2095 Иначе
2095   Если (ConsoleState == NAME_Open)
2097     Вызывает EndState_Open(NextStateName)
2099 Если (NextStateName == NAME_Typing)
2101   Вызывает BeginState_Typing(ConsoleState)
2104   Вызывает OnConsoleActivationStateChanged.Broadcast(true)
2107   Записывает в PreviousFocusedWidget значение FSlateApplication::Get().GetKeyboardFocusedWidget()
2109   Вызывает FSlateApplication::Get().ResetToDefaultPointerInputSettings()
2110   Вызывает FSlateApplication::Get().SetKeyboardFocus(GetOuterUGameViewportClient()->GetGameViewportWidget())
2112 Иначе
2112   Если (NextStateName == NAME_Open)
2114     Вызывает BeginState_Open(ConsoleState)
2115     Вызывает FSlateApplication::Get().ResetToDefaultPointerInputSettings()
2118     Вызывает OnConsoleActivationStateChanged.Broadcast(true)
2120   Иначе
2120     Если (NextStateName == NAME_None)
2124       Записывает в ConsoleState значение NAME_None
2125       Записывает в bCtrl значение false
2126       Записывает в bShift значение false
2128       Объявляет — TSharedPtr<SWidget> WidgetToFocus;
2129       Если (PreviousFocusedWidget.IsValid())
2132         Записывает в WidgetToFocus значение PreviousFocusedWidget.Pin()
2134       Иначе
2138         Записывает в WidgetToFocus значение FSlateApplication::Get().GetKeyboardFocusedWidget()
2141       Если (WidgetToFocus.IsValid())
2143         Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::SetDirectly)
2144         Вызывает FSlateApplication::Get().SetKeyboardFocus(WidgetToFocus, EFocusCause::Mouse)
2148       Вызывает OnConsoleActivationStateChanged.Broadcast(false)
2150 Записывает в ConsoleState значение NextStateName
```

<a id="sym-1359584"></a>

## UConsole::Serialize

Source/Runtime/Engine/Private/UserInterface/Console.cpp, строка 2153 · function

```
void UConsole::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 2153–2178

```
2156 Объявляет — static const FName ConsoleResponseLog = FName("LogConsoleResponse");
2158 Если (Category == ConsoleResponseLog)
2161   Вызывает OutputText(V)
2163 Иначе
2165   Объявляет — static const TConsoleVariableData<int32>* CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("con.MinLogVerbosity"));
2167   Если (CVar)
2169     Объявляет — int MinVerbosity = CVar->GetValueOnAnyThread();
2171     Если ((int)Verbosity <= MinVerbosity)
2174       Вызывает OutputText(V)
```

<a id="sym-1359585"></a>

## FEngineFontServices::FEngineFontServices

Source/Runtime/Engine/Private/UserInterface/EngineFontServices.cpp, строка 9 · function

```
FEngineFontServices::FEngineFontServices()
```

AST · строки 9–20

```
11 Вызывает check(IsInGameThread())
13 Если (FSlateApplication::IsInitialized())
15   Если (const FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer())
17     Записывает в SlateFontServices значение Renderer->GetFontServices()
```

<a id="sym-1359586"></a>

## FEngineFontServices::~FEngineFontServices

Source/Runtime/Engine/Private/UserInterface/EngineFontServices.cpp, строка 22 · function

```
FEngineFontServices::~FEngineFontServices()
```

AST · строки 22–27

```
24 Вызывает check(IsInGameThread())
26 Вызывает SlateFontServices.Reset()
```

<a id="sym-1359587"></a>

## FEngineFontServices::Create

Source/Runtime/Engine/Private/UserInterface/EngineFontServices.cpp, строка 29 · function

```
void FEngineFontServices::Create()
```

AST · строки 29–33

```
31 Вызывает check(!Instance)
32 Записывает в Instance значение new FEngineFontServices()
```

<a id="sym-1359588"></a>

## FEngineFontServices::Destroy

Source/Runtime/Engine/Private/UserInterface/EngineFontServices.cpp, строка 35 · function

```
void FEngineFontServices::Destroy()
```

AST · строки 35–40

```
37 Вызывает check(Instance)
38 Операция — delete Instance
39 Записывает в Instance значение nullptr
```

<a id="sym-1359589"></a>

## FEngineFontServices::IsInitialized

Source/Runtime/Engine/Private/UserInterface/EngineFontServices.cpp, строка 42 · function

```
bool FEngineFontServices::IsInitialized()
```

Результат определяет оператор != для левого операнда Instance и правого операнда nullptr.

AST · строки 42–45

```
44 Возвращает Instance != nullptr
```

<a id="sym-1359590"></a>

## FEngineFontServices::Get

Source/Runtime/Engine/Private/UserInterface/EngineFontServices.cpp, строка 47 · function

```
FEngineFontServices & FEngineFontServices::Get()
```

Границы Ctags · строки 47–51

```
49 Вызывает check(Instance)
50 Возвращает *Instance
```

<a id="sym-1359591"></a>

## FEngineFontServices::GetFontCache

Source/Runtime/Engine/Private/UserInterface/EngineFontServices.cpp, строка 53 · function

```
TSharedPtr<FSlateFontCache> FEngineFontServices::GetFontCache()
```

AST · строки 53–61

```
55 Если (SlateFontServices.IsValid())
57   Возвращает SlateFontServices->GetFontCache()
60 Возвращает nullptr
```

<a id="sym-1359592"></a>

## FEngineFontServices::GetFontMeasure

Source/Runtime/Engine/Private/UserInterface/EngineFontServices.cpp, строка 63 · function

```
TSharedPtr<FSlateFontMeasure> FEngineFontServices::GetFontMeasure()
```

AST · строки 63–71

```
65 Если (SlateFontServices.IsValid())
67   Возвращает SlateFontServices->GetFontMeasureService()
70 Возвращает nullptr
```

<a id="sym-1359593"></a>

## FEngineFontServices::UpdateCache

Source/Runtime/Engine/Private/UserInterface/EngineFontServices.cpp, строка 73 · function

```
void FEngineFontServices::UpdateCache()
```

AST · строки 73–80

```
75 Если (SlateFontServices.IsValid())
77   Объявляет — TSharedRef<FSlateFontCache> FontCache = SlateFontServices->GetFontCache();
78   Вызывает FontCache->UpdateCache()
```

<a id="sym-1359594"></a>

## FEngineFontServices::OnReleaseResources

Source/Runtime/Engine/Private/UserInterface/EngineFontServices.cpp, строка 82 · function

```
FOnReleaseFontResources & FEngineFontServices::OnReleaseResources()
```

Границы Ctags · строки 82–91

```
84 Если (SlateFontServices.IsValid())
86   Возвращает SlateFontServices->OnReleaseResources()
89 Объявляет — static FOnReleaseFontResources DummyDelegate;
90 Возвращает DummyDelegate
```

<a id="sym-1359595"></a>

## UInputSettings::UInputSettings

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 38 · function

```
UInputSettings::UInputSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 38–56

```
39 Инициализирует — : Super(ObjectInitializer) , bCaptureMouseOnLaunch(true) , bEnableLegacyInputScales(true) , bEnableMotionControls(true) , bFilterInputByPlatformUser(false) , bShouldFlushPressedKeysOnViewportFocusLost(true) PRAGMA_DISABLE_DEPRECATION_WARNINGS , bEnableDynamicComponentInputBinding(true) PRAGMA_ENABLE_DEPRECATION_WARNINGS , bEnabledLegacyMappingDeprecationWarnings(true) , bEnablePreferredInputAPIPreferences(false) , DefaultViewportMouseCaptureMode(EMouseCaptureMode::CapturePermanently_IncludingInitialMouseDown) , DefaultViewportMouseLockMode(EMouseLockMode::LockOnCapture) , DefaultPlayerInputClass(UPlayerInput::StaticClass()) , DefaultInputComponentClass(UInputComponent::StaticClass())
55 Вызывает PlatformSettings.Initialize(UInputPlatformSettings::StaticClass())
```

<a id="sym-1359596"></a>

## UInputSettings::RemoveInvalidKeys

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 58 · function

```
void UInputSettings::RemoveInvalidKeys()
```

AST · строки 58–92

```
60 Объявляет — TArray<int32> InvalidIndices;
61 Объявляет — int32 CurrentIndex = 0;
63 Перебор — for (const FInputActionKeyMapping& KeyMapping : ActionMappings)
65   Если (!(KeyMapping.Key.IsValid() || (KeyMapping.Key.GetFName() == TEXT("None"))))
67     Вызывает UE_LOGF(LogInput, Warning, "Action %ls uses invalid key %ls.", *KeyMapping.ActionName.ToString(), *KeyMapping.Key.ToString())
68     Вызывает InvalidIndices.Add(CurrentIndex)
70   Операция — CurrentIndex++
73 Если (InvalidIndices.Num())
75   Если (FParse::Param(FCommandLine::Get(), TEXT("RemoveInvalidKeys")))
78     Цикл — for (int32 i = InvalidIndices.Num() - 1; i >= 0; --i)
80       Объявляет — int32 IndexToRemove = InvalidIndices[i];
81       Записывает в ActionMappings[IndexToRemove].Key значение FName()
84     Вызывает SaveConfig()
85     Вызывает TryUpdateDefaultConfigFile()
87   Иначе
89     Вызывает UE_LOGF(LogInput, Warning, "Use -RemoveInvalidKeys to remove instances of these keys from the action mapping.")
```

<a id="sym-1359597"></a>

## UInputSettings::PostInitProperties

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 95 · function

```
void UInputSettings::PostInitProperties()
```

AST · строки 95–119

```
97 Вызывает Super::PostInitProperties()
99 Вызывает PopulateAxisConfigs()
100 Вызывает AddInternationalConsoleKey()
102 Перебор — for (const FInputActionKeyMapping& KeyMapping : ActionMappings)
104   Если (KeyMapping.Key.IsDeprecated())
106     Вызывает UE_LOGF(LogInput, Warning, "Action %ls uses deprecated key %ls.", *KeyMapping.ActionName.ToString(), *KeyMapping.Key.ToString())
110 Перебор — for (const FInputAxisKeyMapping& KeyMapping : AxisMappings)
112   Если (KeyMapping.Key.IsDeprecated())
114     Вызывает UE_LOGF(LogInput, Warning, "Axis %ls uses deprecated key %ls.", *KeyMapping.AxisName.ToString(), *KeyMapping.Key.ToString())
118 Вызывает FPlatformApplicationMisc::EnableMotionData(bEnableMotionControls)
```

<a id="sym-1359598"></a>

## UInputSettings::PopulateAxisConfigs

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 121 · function

```
void UInputSettings::PopulateAxisConfigs()
```

AST · строки 121–152

```
123 Объявляет — TMap<FName, int32> UniqueAxisConfigNames;
124 Цикл — for (int32 Index = 0; Index < AxisConfig.Num(); ++Index)
126   Вызывает UniqueAxisConfigNames.Add(AxisConfig[Index].AxisKeyName, Index)
129 Цикл — for (int32 Index = AxisConfig.Num() - 1; Index >= 0; --Index)
131   Объявляет — const int32 UniqueAxisIndex = UniqueAxisConfigNames.FindChecked(AxisConfig[Index].AxisKeyName);
132   Если (UniqueAxisIndex != Index)
134     Вызывает AxisConfig.RemoveAtSwap(Index)
138 Ветка препроцессора — #if WITH_EDITOR
139   Объявляет — TArray<FKey> AllKeys;
140   Вызывает EKeys::GetAllKeys(AllKeys)
141   Перебор — for (const FKey& Key : AllKeys)
143     Если (Key.IsAxis1D() && !UniqueAxisConfigNames.Contains(Key.GetFName()))
145       Объявляет — FInputAxisConfigEntry NewAxisConfigEntry;
146       Записывает в NewAxisConfigEntry.AxisKeyName значение Key.GetFName()
147       Записывает в NewAxisConfigEntry.AxisProperties.DeadZone значение 0.f
148       Вызывает AxisConfig.Add(NewAxisConfigEntry)
```

<a id="sym-1359599"></a>

## UInputSettings::AddInternationalConsoleKey

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 154 · function

```
void UInputSettings::AddInternationalConsoleKey()
```

AST · строки 154–206

```
156 Ветка препроцессора — #if PLATFORM_WINDOWS
158   Если (ConsoleKeys.Num() >= 1 && ConsoleKeys[0] == EKeys::Tilde)
160     Объявляет — CHAR KeyboardLayoutName[KL_NAMELENGTH];
163     Если (GetKeyboardLayoutNameA(KeyboardLayoutName))
165       Объявляет — FKey DefaultConsoleKey = EKeys::Tilde;
167       Объявляет — const int32 KeyboardLayoutId = strtol(KeyboardLayoutName, nullptr, 16);
169       Выбор ветви — switch (PRIMARYLANGID(LOWORD(KeyboardLayoutId)))
171         Ветка LANG_FRENCH
172         Ветка LANG_HUNGARIAN
173           Записывает в DefaultConsoleKey значение FInputKeyManager::Get().GetKeyFromCodes(VK_OEM_7, 0)
174           Выходит из ближайшего цикла или switch — break;
176         Ветка LANG_GERMAN
177           Записывает в DefaultConsoleKey значение FInputKeyManager::Get().GetKeyFromCodes(VK_OEM_5, 0)
178           Выходит из ближайшего цикла или switch — break;
180         Ветка LANG_ITALIAN
181           Записывает в DefaultConsoleKey значение EKeys::Backslash
182           Выходит из ближайшего цикла или switch — break;
184         Ветка LANG_SPANISH
185           Записывает в DefaultConsoleKey значение FInputKeyManager::Get().GetKeyFromCodes(VK_OEM_5, 0)
186           Выходит из ближайшего цикла или switch — break;
188         Ветка LANG_SLOVAK
189         Ветка LANG_SWEDISH
190           Записывает в DefaultConsoleKey значение EKeys::Section
191           Выходит из ближайшего цикла или switch — break;
193         Ветка LANG_JAPANESE
194         Ветка LANG_RUSSIAN
195           Записывает в DefaultConsoleKey значение FInputKeyManager::Get().GetKeyFromCodes(VK_OEM_3, 0)
196           Выходит из ближайшего цикла или switch — break;
199       Если (DefaultConsoleKey != EKeys::Tilde && DefaultConsoleKey.IsValid())
201         Вызывает ConsoleKeys.AddUnique(DefaultConsoleKey)
```

<a id="sym-1359600"></a>

## UInputSettings::PostReloadConfig

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 208 · function

```
void UInputSettings::PostReloadConfig(FProperty * PropertyThatWasLoaded)
```

AST · строки 208–215

```
210 Вызывает Super::PostReloadConfig(PropertyThatWasLoaded)
211 Ветка препроцессора — #if WITH_EDITOR
212   Вызывает PopulateAxisConfigs()
214 Вызывает AddInternationalConsoleKey()
```

<a id="sym-1359601"></a>

## UInputSettings::PostEditChangeChainProperty

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 219 · function

```
void UInputSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST с фрагментами · строки 219–241

```
221 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
223 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()->GetFName();
225 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UInputSettings, ActionMappings) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UInputSettings, AxisMappings) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UInputSettings, AxisConfig) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UInputSettings, SpeechMappings))
229 Вызывает ForceRebuildKeymaps()
230 Вызывает FEditorDelegates::OnActionAxisMappingsChanged.Broadcast()
232 Объявляет — else if (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UInputSettings, bEnableGestureRecognizer))
234 Вызывает FEditorDelegates::OnEnableGestureRecognizerChanged.Broadcast()
236 Объявляет — else if (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UInputSettings, bEnableMotionControls))
238 Вызывает FPlatformApplicationMisc::EnableMotionData(bEnableMotionControls)
240 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1359602"></a>

## UInputSettings::SaveKeyMappings

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 245 · function

```
void UInputSettings::SaveKeyMappings()
```

AST · строки 245–250

```
247 Вызывает ActionMappings.Sort()
248 Вызывает AxisMappings.Sort()
249 Вызывает SaveConfig()
```

<a id="sym-1359603"></a>

## UInputSettings::GetInputSettings

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 252 · function

```
UInputSettings * UInputSettings::GetInputSettings()
```

AST · строки 252–255

```
254 Возвращает GetMutableDefault<UInputSettings>()
```

<a id="sym-1359604"></a>

## UInputSettings::AddActionMapping

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 257 · function

```
void UInputSettings::AddActionMapping(const FInputActionKeyMapping & KeyMapping,const bool bForceRebuildKeymaps)
```

AST · строки 257–264

```
259 Вызывает ActionMappings.AddUnique(KeyMapping)
260 Если (bForceRebuildKeymaps)
262   Вызывает ForceRebuildKeymaps()
```

<a id="sym-1359605"></a>

## UInputSettings::GetActionMappingByName

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 266 · function

```
void UInputSettings::GetActionMappingByName(const FName InActionName,TArray<FInputActionKeyMapping> & OutMappings) const
```

AST · строки 266–279

```
268 Если (InActionName.IsValid())
270   Цикл — for (int32 ActionIndex = ActionMappings.Num() - 1; ActionIndex >= 0; --ActionIndex)
272     Если (ActionMappings[ActionIndex].ActionName == InActionName)
274       Вызывает OutMappings.Add(ActionMappings[ActionIndex])
```

<a id="sym-1359606"></a>

## UInputSettings::RemoveActionMapping

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 281 · function

```
void UInputSettings::RemoveActionMapping(const FInputActionKeyMapping & KeyMapping,const bool bForceRebuildKeymaps)
```

AST · строки 281–295

```
283 Цикл — for (int32 ActionIndex = ActionMappings.Num() - 1; ActionIndex >= 0; --ActionIndex)
285   Если (ActionMappings[ActionIndex] == KeyMapping)
287     Вызывает ActionMappings.RemoveAt(ActionIndex)
291 Если (bForceRebuildKeymaps)
293   Вызывает ForceRebuildKeymaps()
```

<a id="sym-1359607"></a>

## UInputSettings::AddAxisMapping

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 297 · function

```
void UInputSettings::AddAxisMapping(const FInputAxisKeyMapping & KeyMapping,const bool bForceRebuildKeymaps)
```

AST · строки 297–304

```
299 Вызывает AxisMappings.AddUnique(KeyMapping)
300 Если (bForceRebuildKeymaps)
302   Вызывает ForceRebuildKeymaps()
```

<a id="sym-1359608"></a>

## UInputSettings::GetAxisMappingByName

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 306 · function

```
void UInputSettings::GetAxisMappingByName(const FName InAxisName,TArray<FInputAxisKeyMapping> & OutMappings) const
```

AST · строки 306–319

```
308 Если (InAxisName.IsValid())
310   Цикл — for (int32 AxisIndex = AxisMappings.Num() - 1; AxisIndex >= 0; --AxisIndex)
312     Если (AxisMappings[AxisIndex].AxisName == InAxisName)
314       Вызывает OutMappings.Add(AxisMappings[AxisIndex])
```

<a id="sym-1359609"></a>

## UInputSettings::RemoveAxisMapping

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 321 · function

```
void UInputSettings::RemoveAxisMapping(const FInputAxisKeyMapping & InKeyMapping,const bool bForceRebuildKeymaps)
```

AST · строки 321–337

```
323 Цикл — for (int32 AxisIndex = AxisMappings.Num() - 1; AxisIndex >= 0; --AxisIndex)
325   Объявляет — const FInputAxisKeyMapping& KeyMapping = AxisMappings[AxisIndex];
326   Если (KeyMapping.AxisName == InKeyMapping.AxisName && KeyMapping.Key == InKeyMapping.Key)
329     Вызывает AxisMappings.RemoveAt(AxisIndex)
333 Если (bForceRebuildKeymaps)
335   Вызывает ForceRebuildKeymaps()
```

<a id="sym-1359610"></a>

## UInputSettings::GetActionNames

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 339 · function

```
void UInputSettings::GetActionNames(TArray<FName> & ActionNames) const
```

AST с фрагментами · строки 339–354

```
341 Вызывает ActionNames.Reset()
343 Перебор — for (const FInputActionKeyMapping& ActionMapping : ActionMappings)
345   Вызывает ActionNames.AddUnique(ActionMapping.ActionName)
348 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
353 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1359611"></a>

## UInputSettings::IsActionMappingDeprecated

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 356 · function

```
bool UInputSettings::IsActionMappingDeprecated(const FName ActionName) const
```

Возвращает результат DeprecatedActionAndAxisNames.Contains с аргументами ActionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает DeprecatedActionAndAxisNames.Contains(ActionName)
```

<a id="sym-1359612"></a>

## UInputSettings::SetActionMappingDeprecated

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 361 · function

```
void UInputSettings::SetActionMappingDeprecated(const FName ActionName,const bool bIsDeprecated)
```

AST · строки 361–371

```
363 Если (bIsDeprecated)
365   Вызывает DeprecatedActionAndAxisNames.Add(ActionName)
367 Иначе
369   Вызывает DeprecatedActionAndAxisNames.Remove(ActionName)
```

<a id="sym-1359613"></a>

## UInputSettings::GetAxisNames

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 373 · function

```
void UInputSettings::GetAxisNames(TArray<FName> & AxisNames) const
```

AST · строки 373–381

```
375 Вызывает AxisNames.Reset()
377 Перебор — for (const FInputAxisKeyMapping& AxisMapping : AxisMappings)
379   Вызывает AxisNames.AddUnique(AxisMapping.AxisName)
```

<a id="sym-1359614"></a>

## UInputSettings::GetAllActionAndAxisNames

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 384 · function

```
const TArray<FName> & UInputSettings::GetAllActionAndAxisNames()
```

Границы Ctags · строки 384–400

```
386 Объявляет — static TArray<FName> OutNames;
387 Вызывает OutNames.Reset()
389 Объявляет — const UInputSettings* InputSettings = GetDefault<UInputSettings>();
390 Вызывает check(InputSettings)
392 Объявляет — TArray<FName> ActionNames;
393 Вызывает InputSettings->GetActionNames(ActionNames)
394 Вызывает OutNames.Append(ActionNames)
396 Вызывает InputSettings->GetAxisNames(ActionNames)
397 Вызывает OutNames.Append(ActionNames)
399 Возвращает OutNames
```

<a id="sym-1359615"></a>

## UInputSettings::ForceRebuildKeymaps

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 403 · function

```
void UInputSettings::ForceRebuildKeymaps()
```

AST · строки 403–409

```
405 Цикл — for (TObjectIterator<UPlayerInput> It; It; ++It)
407   Вызывает It->ForceRebuildingKeyMaps(true)
```

<a id="sym-1359616"></a>

## UInputSettings::GetUniqueActionName

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 412 · function

```
FName UInputSettings::GetUniqueActionName(const FName BaseActionMappingName)
```

AST с фрагментами · строки 412–430

```
414 Объявляет — static int32 NewMappingCount = 0;
415 Объявляет — FName NewActionMappingName;
416 Объявляет — bool bFoundUniqueName;
418 Тело цикла — do
421   Записывает в NewActionMappingName значение FName(BaseActionMappingName, ++NewMappingCount)
422   Записывает в bFoundUniqueName значение true
424   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bFoundUniqueName = !(DoesActionExist(NewActionMappingName) || DoesSpeechExist(NewActionMappingName));
426   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
418 Условие продолжения — (!bFoundUniqueName)
429 Возвращает NewActionMappingName
```

<a id="sym-1359617"></a>

## UInputSettings::GetUniqueAxisName

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 432 · function

```
FName UInputSettings::GetUniqueAxisName(const FName BaseAxisMappingName)
```

AST · строки 432–454

```
434 Объявляет — static int32 NewMappingCount = 0;
435 Объявляет — FName NewAxisMappingName;
436 Объявляет — bool bFoundUniqueName;
438 Тело цикла — do
441   Записывает в NewAxisMappingName значение FName(BaseAxisMappingName, ++NewMappingCount)
442   Записывает в bFoundUniqueName значение true
443   Цикл — for (int32 Index = 0; Index < AxisMappings.Num(); ++Index)
445     Если (AxisMappings[Index].AxisName == NewAxisMappingName)
447       Записывает в bFoundUniqueName значение false
448       Выходит из ближайшего цикла или switch — break;
438 Условие продолжения — (!bFoundUniqueName)
453 Возвращает NewAxisMappingName
```

<a id="sym-1359618"></a>

## UInputSettings::AddActionMapping

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 456 · function

```
void UInputSettings::AddActionMapping(FInputActionKeyMapping & NewMapping)
```

Передаёт управление ActionMappings.Add с аргументами NewMapping. Сам вызов записан как отдельная инструкция.

AST · строки 456–459

```
458 Вызывает ActionMappings.Add(NewMapping)
```

<a id="sym-1359619"></a>

## UInputSettings::AddAxisMapping

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 461 · function

```
void UInputSettings::AddAxisMapping(FInputAxisKeyMapping & NewMapping)
```

Передаёт управление AxisMappings.Add с аргументами NewMapping. Сам вызов записан как отдельная инструкция.

AST · строки 461–464

```
463 Вызывает AxisMappings.Add(NewMapping)
```

<a id="sym-1359620"></a>

## UInputSettings::GetActionMappings

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 467 · function

```
const TArray<FInputActionKeyMapping> & UInputSettings::GetActionMappings() const
```

Границы Ctags · строки 467–470

```
469 Возвращает ActionMappings
```

<a id="sym-1359621"></a>

## UInputSettings::GetAxisMappings

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 473 · function

```
const TArray<FInputAxisKeyMapping> & UInputSettings::GetAxisMappings() const
```

Границы Ctags · строки 473–476

```
475 Возвращает AxisMappings
```

<a id="sym-1359622"></a>

## UInputSettings::GetSpeechMappings

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 479 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const TArray<FInputActionSpeechMapping> & UInputSettings::GetSpeechMappings() const
```

Границы Ctags · строки 479–482

```
481 Возвращает SpeechMappings
```

<a id="sym-1359623"></a>

## FMatchMappingByName::FMatchMappingByName

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 488 · function

```
FMatchMappingByName::FMatchMappingByName(const FName InName)
```

AST · строки 488–491

```
489 Инициализирует — : Name(InName)
490 Пустое тело функции.
```

<a id="sym-1359624"></a>

## FMatchMappingByName::operator () 

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 493 · function

```
bool FMatchMappingByName::operator () (const FInputActionKeyMapping & ActionMapping)
```

Результат определяет оператор == для левого операнда ActionMapping.ActionName и правого операнда Name.

AST · строки 493–496

```
495 Возвращает ActionMapping.ActionName == Name
```

<a id="sym-1359625"></a>

## FMatchMappingByName::operator () 

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 498 · function

```
bool FMatchMappingByName::operator () (const FInputAxisKeyMapping & AxisMapping)
```

Результат определяет оператор == для левого операнда AxisMapping.AxisName и правого операнда Name.

AST · строки 498–501

```
500 Возвращает AxisMapping.AxisName == Name
```

<a id="sym-1359626"></a>

## FMatchMappingByName::operator () 

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 503 · function

```
bool FMatchMappingByName::operator () (const FInputActionSpeechMapping & SpeechMapping)
```

AST · строки 503–506

```
505 Возвращает SpeechMapping.GetActionName() == Name
```

<a id="sym-1359627"></a>

## UInputSettings::DoesActionExist

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 513 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UInputSettings::DoesActionExist(const FName InActionName)
```

AST · строки 513–516

```
515 Возвращает (ActionMappings.FindByPredicate(FMatchMappingByName(InActionName)) != nullptr)
```

<a id="sym-1359628"></a>

## UInputSettings::DoesAxisExist

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 519 · function

```
bool UInputSettings::DoesAxisExist(const FName InAxisName)
```

AST · строки 519–522

```
521 Возвращает (AxisMappings.FindByPredicate(FMatchMappingByName(InAxisName)) != nullptr)
```

<a id="sym-1359629"></a>

## UInputSettings::DoesSpeechExist

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 526 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UInputSettings::DoesSpeechExist(const FName InSpeechName)
```

AST · строки 526–529

```
528 Возвращает (SpeechMappings.FindByPredicate(FMatchMappingByName(InSpeechName)) != nullptr)
```

<a id="sym-1359630"></a>

## UInputSettings::GetActionMappingsPropertyName

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 533 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FName UInputSettings::GetActionMappingsPropertyName()
```

AST · строки 533–537

```
535 Объявляет — static const FName ActionMappingsName = GET_MEMBER_NAME_CHECKED(UInputSettings, ActionMappings);
536 Возвращает ActionMappingsName
```

<a id="sym-1359631"></a>

## UInputSettings::GetAxisMappingsPropertyName

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 540 · function

```
const FName UInputSettings::GetAxisMappingsPropertyName()
```

AST · строки 540–544

```
542 Объявляет — static const FName AxisMappingsName = GET_MEMBER_NAME_CHECKED(UInputSettings, AxisMappings);
543 Возвращает AxisMappingsName
```

<a id="sym-1359632"></a>

## UInputSettings::GetDefaultPlayerInputClass

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 546 · function

```
UClass * UInputSettings::GetDefaultPlayerInputClass()
```

AST · строки 546–551

```
548 Объявляет — TSoftClassPtr<UPlayerInput> Class = UInputSettings::GetInputSettings()->DefaultPlayerInputClass;
549 Вызывает ensureMsgf(Class.IsValid(), TEXT("Invalid PlayerInput class in Input Settings. Manual reset required."))
550 Возвращает Class.IsValid() ? Class.Get() : UPlayerInput::StaticClass()
```

<a id="sym-1359633"></a>

## UInputSettings::GetDefaultInputComponentClass

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 553 · function

```
UClass * UInputSettings::GetDefaultInputComponentClass()
```

AST · строки 553–558

```
555 Объявляет — TSoftClassPtr<UInputComponent> Class = UInputSettings::GetInputSettings()->DefaultInputComponentClass;
556 Вызывает ensureMsgf(Class.IsValid(), TEXT("Invalid InputComponent class in Input Settings. Manual reset required."))
557 Возвращает Class.IsValid() ? Class.Get() : UInputComponent::StaticClass()
```

<a id="sym-1359634"></a>

## UInputSettings::SetDefaultPlayerInputClass

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 560 · function

```
void UInputSettings::SetDefaultPlayerInputClass(TSubclassOf<UPlayerInput> NewDefaultPlayerInputClass)
```

AST · строки 560–567

```
562 Если (ensure(NewDefaultPlayerInputClass))
564   Объявляет — UInputSettings* InputSettings = Cast<UInputSettings>(UInputSettings::StaticClass()->GetDefaultObject());
565   Записывает в InputSettings->DefaultPlayerInputClass значение NewDefaultPlayerInputClass
```

<a id="sym-1359635"></a>

## UInputSettings::SetDefaultInputComponentClass

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 569 · function

```
void UInputSettings::SetDefaultInputComponentClass(TSubclassOf<UInputComponent> NewDefaultInputComponentClass)
```

AST · строки 569–576

```
571 Если (ensure(NewDefaultInputComponentClass))
573   Объявляет — UInputSettings* InputSettings = Cast<UInputSettings>(UInputSettings::StaticClass()->GetDefaultObject());
574   Записывает в InputSettings->DefaultInputComponentClass значение NewDefaultInputComponentClass
```

<a id="sym-1359636"></a>

## FHardwareDeviceIdentifier::FHardwareDeviceIdentifier

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 614 · function

```
FHardwareDeviceIdentifier::FHardwareDeviceIdentifier()
```

AST · строки 614–621

```
615 Инициализирует — : InputClassName(Invalid.InputClassName) , HardwareDeviceIdentifier(Invalid.HardwareDeviceIdentifier) , PrimaryDeviceType(EHardwareDevicePrimaryType::Unspecified) , SupportedFeaturesMask(EHardwareDeviceSupportedFeatures::Type::Unspecified)
619 Пустое тело функции.
```

<a id="sym-1359637"></a>

## FHardwareDeviceIdentifier::FHardwareDeviceIdentifier

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 623 · function

```
FHardwareDeviceIdentifier::FHardwareDeviceIdentifier(const FName InClassName,const FName InHardwareDeviceIdentifier,EHardwareDevicePrimaryType InPrimaryType,EHardwareDeviceSupportedFeatures::Type Flags)
```

AST · строки 623–630

```
624 Инициализирует — : InputClassName(InClassName) , HardwareDeviceIdentifier(InHardwareDeviceIdentifier) , PrimaryDeviceType(InPrimaryType) , SupportedFeaturesMask(Flags)
628 Пустое тело функции.
```

<a id="sym-1359638"></a>

## GetTypeHash

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 632 · function

```
uint32 GetTypeHash(const FHardwareDeviceIdentifier & InDevice)
```

AST · строки 632–635

```
634 Возвращает HashCombine(GetTypeHash(InDevice.InputClassName), GetTypeHash(InDevice.HardwareDeviceIdentifier))
```

<a id="sym-1359639"></a>

## operator <<

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 637 · function

```
FArchive & operator <<(FArchive & Ar,FHardwareDeviceIdentifier & InDevice)
```

Границы Ctags · строки 637–645

```
639 Операция — Ar << InDevice.InputClassName
640 Операция — Ar << InDevice.HardwareDeviceIdentifier
641 Операция — Ar << InDevice.PrimaryDeviceType
642 Операция — Ar << InDevice.SupportedFeaturesMask
644 Возвращает Ar
```

<a id="sym-1359640"></a>

## FHardwareDeviceIdentifier::HasAnySupportedFeatures

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 647 · function

```
bool FHardwareDeviceIdentifier::HasAnySupportedFeatures(const EHardwareDeviceSupportedFeatures::Type FlagsToCheck) const
```

AST · строки 647–650

```
649 Возвращает (SupportedFeaturesMask & static_cast<int32>(FlagsToCheck)) != 0
```

<a id="sym-1359641"></a>

## FHardwareDeviceIdentifier::HasAllSupportedFeatures

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 652 · function

```
bool FHardwareDeviceIdentifier::HasAllSupportedFeatures(const EHardwareDeviceSupportedFeatures::Type FlagsToCheck) const
```

AST · строки 652–655

```
654 Возвращает ((SupportedFeaturesMask & FlagsToCheck) == FlagsToCheck)
```

<a id="sym-1359642"></a>

## FHardwareDeviceIdentifier::IsValid

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 657 · function

```
bool FHardwareDeviceIdentifier::IsValid() const
```

AST · строки 657–660

```
659 Возвращает InputClassName.IsValid() && HardwareDeviceIdentifier.IsValid()
```

<a id="sym-1359643"></a>

## FHardwareDeviceIdentifier::ToString

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 662 · function

```
FString FHardwareDeviceIdentifier::ToString() const
```

AST · строки 662–665

```
664 Возвращает FString::Printf(TEXT("%s::%s"), *InputClassName.ToString(), *HardwareDeviceIdentifier.ToString())
```

<a id="sym-1359644"></a>

## FHardwareDeviceIdentifier::operator ==

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 667 · function

```
bool FHardwareDeviceIdentifier::operator ==(const FHardwareDeviceIdentifier & Other) const
```

AST · строки 667–674

```
669 Возвращает Other.InputClassName == InputClassName && Other.HardwareDeviceIdentifier == HardwareDeviceIdentifier && Other.SupportedFeaturesMask == SupportedFeaturesMask && Other.PrimaryDeviceType == PrimaryDeviceType
```

<a id="sym-1359645"></a>

## FHardwareDeviceIdentifier::operator !=

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 676 · function

```
bool FHardwareDeviceIdentifier::operator !=(const FHardwareDeviceIdentifier & Other) const
```

AST · строки 676–679

```
678 Возвращает !(Other == *this)
```

<a id="sym-1359646"></a>

## UInputPlatformSettings::UInputPlatformSettings

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 684 · function

```
UInputPlatformSettings::UInputPlatformSettings()
```

AST · строки 684–699

```
685 Инициализирует — : MaxPlatformUserCount(8) , DeviceMappingPolicy(EInputDeviceMappingPolicy::PrimaryUserSharesKeyboardAndFirstGamepad) , MaxTriggerFeedbackPosition(8) , MaxTriggerFeedbackStrength(8) , MaxTriggerVibrationTriggerPosition(9) , MaxTriggerVibrationFrequency(255) , MaxTriggerVibrationAmplitude(8)
695 Вызывает HardwareDevices.AddUnique(FHardwareDeviceIdentifier::Invalid)
696 Вызывает HardwareDevices.AddUnique(FHardwareDeviceIdentifier::DefaultKeyboardAndMouse)
697 Вызывает HardwareDevices.AddUnique(FHardwareDeviceIdentifier::DefaultGamepad)
698 Вызывает HardwareDevices.AddUnique(FHardwareDeviceIdentifier::DefaultMobileTouch)
```

<a id="sym-1359647"></a>

## UInputPlatformSettings::Get

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 701 · function

```
UInputPlatformSettings * UInputPlatformSettings::Get()
```

AST · строки 701–704

```
703 Возвращает UPlatformSettingsManager::Get().GetSettingsForPlatform<UInputPlatformSettings>()
```

<a id="sym-1359648"></a>

## UInputPlatformSettings::GetHardwareDeviceForClassName

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 706 · function

```
const FHardwareDeviceIdentifier * UInputPlatformSettings::GetHardwareDeviceForClassName(const FName InHardwareDeviceIdentifier) const
```

AST · строки 706–713

```
708 Возвращает HardwareDevices.FindByPredicate( [InHardwareDeviceIdentifier](const FHardwareDeviceIdentifier& Hardware) { return Hardware.HardwareDeviceIdentifier == InHardwareDeviceIdentifier; })
```

<a id="sym-1359649"></a>

## UInputPlatformSettings::GetHardwareDeviceForClassName::__anon62175b180102

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 710 · function

```
UInputPlatformSettings::GetHardwareDeviceForClassName::__anon62175b180102(const FHardwareDeviceIdentifier& Hardware)
```

Лямбда AST · строки 710–712

```
709 Захват лямбды — [InHardwareDeviceIdentifier]
711 Возвращает Hardware.HardwareDeviceIdentifier == InHardwareDeviceIdentifier
```

<a id="sym-1359650"></a>

## UInputPlatformSettings::AddHardwareDeviceIdentifier

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 715 · function

```
void UInputPlatformSettings::AddHardwareDeviceIdentifier(const FHardwareDeviceIdentifier & InHardwareDevice)
```

AST · строки 715–721

```
717 Если (ensure(InHardwareDevice.IsValid()))
719   Вызывает HardwareDevices.AddUnique(InHardwareDevice)
```

<a id="sym-1359651"></a>

## UInputPlatformSettings::GetHardwareDevices

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 723 · function

```
const TArray<FHardwareDeviceIdentifier> & UInputPlatformSettings::GetHardwareDevices() const
```

Границы Ctags · строки 723–726

```
725 Возвращает HardwareDevices
```

<a id="sym-1359652"></a>

## UInputPlatformSettings::PostEditChangeChainProperty

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 729 · function

```
void UInputPlatformSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 729–739

```
731 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
733 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()->GetFName();
735 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UInputPlatformSettings, DeviceMappingPolicy))
737   Вызывает IPlatformInputDeviceMapper::Get().HandleInputDevicePolicyChanged(DeviceMappingPolicy)
```

<a id="sym-1359653"></a>

## UInputPlatformSettings::GetAllHardwareDeviceNames

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 741 · function

```
const TArray<FName> & UInputPlatformSettings::GetAllHardwareDeviceNames()
```

Границы Ctags · строки 741–764

```
743 Объявляет — static TArray<FName> HardwareDevices;
744 Вызывает HardwareDevices.Reset()
747 Вызывает HardwareDevices.Add(FHardwareDeviceIdentifier::DefaultKeyboardAndMouse.HardwareDeviceIdentifier)
750 Объявляет — TArray<TObjectPtr<UPlatformSettings>> AllInputSettings = UPlatformSettingsManager::Get().GetAllPlatformSettings<UInputPlatformSettings>();
752 Перебор — for (const TObjectPtr<UPlatformSettings>& Setting : AllInputSettings)
754   Если (const UInputPlatformSettings* InputSetting = Cast<UInputPlatformSettings>(Setting))
756     Перебор — for (const FHardwareDeviceIdentifier& Device : InputSetting->HardwareDevices)
758       Вызывает HardwareDevices.AddUnique(Device.HardwareDeviceIdentifier)
763 Возвращает HardwareDevices
```

<a id="sym-1359654"></a>

## UInputPlatformSettings::GetAllHardwareDeviceIdentifiers

Source/Runtime/Engine/Private/UserInterface/InputSettings.cpp, строка 766 · function

```
TArray<FHardwareDeviceIdentifier> UInputPlatformSettings::GetAllHardwareDeviceIdentifiers()
```

AST · строки 766–789

```
768 Объявляет — TArray<FHardwareDeviceIdentifier> Result;
771 Вызывает Result.AddUnique(FHardwareDeviceIdentifier::DefaultKeyboardAndMouse)
772 Вызывает Result.AddUnique(FHardwareDeviceIdentifier::DefaultGamepad)
773 Вызывает Result.AddUnique(FHardwareDeviceIdentifier::DefaultMobileTouch)
775 Объявляет — TArray<TObjectPtr<UPlatformSettings>> AllInputSettings = UPlatformSettingsManager::Get().GetAllPlatformSettings<UInputPlatformSettings>();
777 Перебор — for (const TObjectPtr<UPlatformSettings>& Setting : AllInputSettings)
779   Если (const UInputPlatformSettings* InputSetting = Cast<UInputPlatformSettings>(Setting))
781     Перебор — for (const FHardwareDeviceIdentifier& Device : InputSetting->HardwareDevices)
783       Вызывает Result.AddUnique(Device)
788 Возвращает Result
```

<a id="sym-1359655"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY(LogPlayerInput)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1359656"></a>

## UE::Input::LexToString

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 68 · function

```
const TCHAR * UE::Input::LexToString(const EInputEvent Event)
```

AST · строки 68–80

```
70 Выбор ветви — switch (Event)
72   Ветка IE_Pressed
72     Возвращает TEXT("IE_Pressed")
73   Ветка IE_Released
73     Возвращает TEXT("IE_Released")
74   Ветка IE_Repeat
74     Возвращает TEXT("IE_Repeat")
75   Ветка IE_DoubleClick
75     Возвращает TEXT("IE_DoubleClick")
76   Ветка IE_Axis
76     Возвращает TEXT("IE_Axis")
77   Ветка IE_MAX
77     Возвращает TEXT("IE_MAX")
78   Ветка default
78     Возвращает TEXT("Unknown")
```

<a id="sym-1359657"></a>

## FDelegateDispatchDetails::FDelegateDispatchDetails

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 102 · function

```
FDelegateDispatchDetails::FDelegateDispatchDetails(const uint32 InEventIndex,const uint32 InFoundIndex,const FInputChord & InChord,FInputActionUnifiedDelegate InDelegate,const EInputEvent InKeyEvent,const FInputActionBinding * InSourceAction=NULL)
```

AST · строки 102–109

```
103 Инициализирует — : EventIndex(InEventIndex) , FoundIndex(InFoundIndex) , ActionDelegate(MoveTemp(InDelegate)) , SourceAction(InSourceAction) , Chord(InChord) , KeyEvent(InKeyEvent)
109 Пустое тело функции.
```

<a id="sym-1359658"></a>

## FDelegateDispatchDetails::FDelegateDispatchDetails

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 111 · function

```
FDelegateDispatchDetails::FDelegateDispatchDetails(const uint32 InEventIndex,const uint32 InFoundIndex,FInputTouchUnifiedDelegate InDelegate,const FVector InLocation,const ETouchIndex::Type InFingerIndex)
```

AST · строки 111–118

```
112 Инициализирует — : EventIndex(InEventIndex) , FoundIndex(InFoundIndex) , SourceAction(nullptr) , TouchDelegate(MoveTemp(InDelegate)) , TouchLocation(InLocation) , FingerIndex(InFingerIndex)
118 Пустое тело функции.
```

<a id="sym-1359659"></a>

## FDelegateDispatchDetails::FDelegateDispatchDetails

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 120 · function

```
FDelegateDispatchDetails::FDelegateDispatchDetails(const uint32 InEventIndex,const uint32 InFoundIndex,FInputGestureUnifiedDelegate InDelegate,const float InValue)
```

AST · строки 120–126

```
121 Инициализирует — : EventIndex(InEventIndex) , FoundIndex(InFoundIndex) , SourceAction(nullptr) , GestureDelegate(MoveTemp(InDelegate)) , GestureValue(InValue)
126 Пустое тело функции.
```

<a id="sym-1359660"></a>

## UPlayerInput::UPlayerInput

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 129 · function

```
UPlayerInput::UPlayerInput()
```

AST · строки 129–135

```
130 Инициализирует — : Super()
132 Вызывает SetFlags(RF_Transactional)
133 Записывает в MouseSamplingTotal значение +0.0083f
134 Записывает в MouseSamples значение 1
```

<a id="sym-1359661"></a>

## UPlayerInput::PostInitProperties

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 137 · function

```
void UPlayerInput::PostInitProperties()
```

AST · строки 137–141

```
139 Вызывает Super::PostInitProperties()
140 Вызывает ForceRebuildingKeyMaps(true)
```

<a id="sym-1359662"></a>

## UPlayerInput::FlushPressedKeys

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 143 · function

```
void UPlayerInput::FlushPressedKeys()
```

AST · строки 143–198

```
145 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPlayerInput::FlushPressedKeys)
147 Вызывает UE_LOGF(LogPlayerInput, Verbose, "[%s] Flush pressed keys on player input object %ls", __func__, *GetNameSafe(this))
149 Объявляет — APlayerController* PlayerController = GetOuterAPlayerController();
150 Объявляет — ULocalPlayer* LocalPlayer = PlayerController ? Cast<ULocalPlayer>(PlayerController->Player) : nullptr;
151 Если (LocalPlayer != nullptr)
153   Объявляет — TArray<FKey> PressedKeys;
155   Цикл — for (TMap<FKey,FKeyState>::TIterator It(KeyStateMap); It; ++It)
157     Объявляет — const FKeyState& KeyState = It.Value();
158     Если (KeyState.bDown)
160       Вызывает PressedKeys.Add(It.Key())
166   Если (PressedKeys.Num() > 0)
168     Записывает в bExecutingBindCommand значение false
170     Цикл — for (int32 KeyIndex = 0; KeyIndex < PressedKeys.Num(); KeyIndex++)
172       Объявляет — FKey& Key = PressedKeys[KeyIndex];
174       Объявляет — FInputKeyEventArgs Params = FInputKeyEventArgs::CreateSimulated(Key, IE_Released, 0.0f, 1);
176       Вызывает InputKey(Params)
181 Объявляет — UWorld* World = GetWorld();
182 Вызывает check(World)
183 Объявляет — float TimeSeconds = World->GetRealTimeSeconds();
184 Цикл — for (TMap<FKey,FKeyState>::TIterator It(KeyStateMap); It; ++It)
186   Объявляет — FKeyState& KeyState = It.Value();
187   Записывает в KeyState.RawValue значение FVector(0.f, 0.f, 0.f)
188   Записывает в KeyState.bDown значение false
189   Записывает в KeyState.bDownPrevious значение false
190   Записывает в KeyState.LastUpDownTransitionTime значение TimeSeconds
192   Записывает в KeyState.bWasJustFlushed значение true
195 Ветка препроцессора — #if UE_PLAYER_INPUT_INCLUDE_DEBUG
196   Вызывает UE::Input::FPlayerInputDebugging::BroadcastPlayerInputFlushed(this)
```

<a id="sym-1359663"></a>

## UPlayerInput::FlushPressedActionBindingKeys

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 200 · function

```
void UPlayerInput::FlushPressedActionBindingKeys(FName ActionName)
```

AST · строки 200–261

```
203 Объявляет — APlayerController* PlayerController = (ActionName != NAME_None) ? GetOuterAPlayerController() : nullptr;
204 Объявляет — ULocalPlayer* LocalPlayer = PlayerController ? Cast<ULocalPlayer>(PlayerController->Player) : nullptr;
205 Если (!LocalPlayer)
207   Завершает вызов без значения
211 Объявляет — TArray<FKey, TInlineAllocator<32>> AssociatedPressedKeys;
214 Если (const FActionKeyDetails* KeyDetails = ActionKeyMap.Find(ActionName))
217   Перебор — for (const FInputActionKeyMapping& KeyMapping : KeyDetails->Actions)
220     Если (const FKeyState* KeyState = KeyStateMap.Find(KeyMapping.Key))
223       Если (KeyState->bDown)
225         Вызывает AssociatedPressedKeys.AddUnique(KeyMapping.Key)
232 Если (AssociatedPressedKeys.Num() > 0)
236   Записывает в bExecutingBindCommand значение false
239   Перебор — for (const FKey& Key : AssociatedPressedKeys)
241     Вызывает InputKey(FInputKeyEventArgs::CreateSimulated(Key, IE_Released, 0.0f))
244   Объявляет — UWorld* World = GetWorld();
245   Вызывает check(World)
246   Объявляет — float TimeSeconds = World->GetRealTimeSeconds();
249   Перебор — for (const FKey& Key : AssociatedPressedKeys)
252     Если (FKeyState* KeyState = KeyStateMap.Find(Key))
254       Записывает в KeyState->RawValue значение FVector(0.f, 0.f, 0.f)
255       Записывает в KeyState->bDown значение false
256       Записывает в KeyState->bDownPrevious значение false
257       Записывает в KeyState->LastUpDownTransitionTime значение TimeSeconds
```

<a id="sym-1359664"></a>

## UPlayerInput::InputKey

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 264 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UPlayerInput::InputKey(const FInputKeyParams & Params)
```

AST · строки 264–283

```
266 Если (Params.Delta.Y != 0.0 || Params.Delta.Z != 0.0)
268   Вызывает UE_LOGF(LogPlayerInput, Warning, "Call to the deprecated version of UPlayerInput::InputKey will no longer consider the YZ components of the input delta. Use paired key axis instead.")
271 Объявляет — FInputKeyEventArgs NewArgs( /*Viewport*/ nullptr, Params.InputDevice, Params.Key, /*Delta*/Params.Delta.X, Params.DeltaTime, Params.NumSamples, /*timestamp*/0u);
280 Записывает в NewArgs.Event значение Params.Event
282 Возвращает InputKey(NewArgs)
```

<a id="sym-1359665"></a>

## UPlayerInput::InputKey

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 286 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UPlayerInput::InputKey(const FInputKeyEventArgs & Params)
```

AST · строки 286–489

```
288 Вызывает UE_LOGF(LogPlayerInput, VeryVerbose, "[%s] Frame: %llu %ls (outer: %ls) received input : Key: %ls Value: %.4f Event:  %ls", __func__, GFrameCounter, *GetNameSafe(this), *GetNameSafe(GetOuter()), *Params.Key.GetFName().ToString(), Params.AmountDepressed, UE::Input::LexToString(Params.Event))
299 Объявляет — const bool bTreatAsAnalog = Params.Key.IsAnalog() && ((Params.Key != EKeys::MouseX && Params.Key != EKeys::MouseY) || Params.NumSamples > 0);
303 Если (bTreatAsAnalog)
305   Вызывает ensure((Params.Key != EKeys::MouseX && Params.Key != EKeys::MouseY) || Params.NumSamples > 0)
307   Объявляет — auto TestEventEdges = [this, &Params](FKeyState& TestKeyState, float EdgeValue) { // look for event edges if (EdgeValue == 0.f && Params.AmountDepressed != 0.0f) { TestKeyState.EventAccumulator[IE_Pressed].Add(++EventCount); } else if (EdgeValue != 0.f && Params.AmountDepressed == 0.0f) { TestKeyState.EventAccumulator[IE_Released].Add(++EventCount); } else { TestKeyState.EventAccumulator[IE_Repeat].Add(++EventCount); } };
326   Объявляет — FKeyState& KeyState = KeyStateMap.FindOrAdd(Params.Key);
328   Вызывает TestEventEdges(KeyState, KeyState.Value.X)
331   Обновляет KeyState.SampleCountAccumulator операцией += с Params.NumSamples
332   Обновляет KeyState.RawValueAccumulator.X операцией += с Params.AmountDepressed
336   Объявляет — FKey PairedKey = Params.Key.GetPairedAxisKey();
337   Если (PairedKey.IsValid())
341     Объявляет — EPairedAxis PairedAxis = Params.Key.GetPairedAxis();
342     Объявляет — FKeyState& PairedKeyState = KeyStateMap.FindOrAdd(PairedKey);
345     Объявляет — FKeyState& KeyState = KeyStateMap.FindChecked(Params.Key);
348     Если (PairedAxis == EPairedAxis::X)
350       Записывает в PairedKeyState.RawValueAccumulator.X значение KeyState.RawValueAccumulator.X
351       Обновляет PairedKeyState.PairSampledAxes операцией |= с 0b001
353     Иначе
353       Если (PairedAxis == EPairedAxis::Y)
355         Записывает в PairedKeyState.RawValueAccumulator.Y значение KeyState.RawValueAccumulator.X
356         Обновляет PairedKeyState.PairSampledAxes операцией |= с 0b010
358       Иначе
358         Если (PairedAxis == EPairedAxis::Z)
360           Записывает в PairedKeyState.RawValueAccumulator.Z значение KeyState.RawValueAccumulator.X
361           Обновляет PairedKeyState.PairSampledAxes операцией |= с 0b100
363         Иначе
365           Вызывает checkf(false, TEXT("Key %s has paired axis key %s but no valid paired axis!"), *Params.Key.GetFName().ToString(), *Params.Key.GetPairedAxisKey().GetFName().ToString())
368     Записывает в PairedKeyState.SampleCountAccumulator значение FMath::Max(PairedKeyState.SampleCountAccumulator, KeyState.SampleCountAccumulator)
371     Вызывает TestEventEdges(PairedKeyState, PairedKeyState.Value.Size())
373     Записывает в PairedKeyState.bWasJustFlushed значение false
379   Объявляет — FKeyState& KeyState = KeyStateMap.FindChecked(Params.Key);
380   Записывает в KeyState.bWasJustFlushed значение false
383   Ветка препроцессора — #if !UE_BUILD_SHIPPING
384     Записывает в CurrentEvent значение IE_Axis
386     Если (Params.Event == IE_Pressed)
388       Объявляет — const FString Command = GetBind(Params.Key);
389       Если (Command.Len())
391         Объявляет — UWorld* World = GetWorld();
392         Вызывает check(World)
393         Вызывает ExecInputCommands( World, *Command,*GLog)
394         Возвращает true
399   Возвращает false
402 Иначе
404   Объявляет — FKeyState* ExistingKeyState = KeyStateMap.Find(Params.Key);
407   Объявляет — FKeyState& KeyState = !ExistingKeyState ? KeyStateMap.Add(Params.Key) : *ExistingKeyState;
409   Объявляет — UWorld* World = GetWorld();
410   Вызывает check(World)
412   Объявляет — const bool bIsFirstEventForKey = (ExistingKeyState == nullptr) || KeyState.bWasJustFlushed;
414   Объявляет — const float WorldRealTimeSeconds = World->GetRealTimeSeconds();
421   Если (UE::Input::bAutoReconcilePressedEventsOnFirstRepeat && bIsFirstEventForKey && Params.Event == IE_Repeat && KeyState.EventAccumulator[IE_Pressed].IsEmpty())
428     Записывает в KeyState.RawValueAccumulator.X значение Params.AmountDepressed
429     Вызывает KeyState.EventAccumulator[IE_Pressed].Add(++EventCount)
430     Записывает в KeyState.LastUpDownTransitionTime значение WorldRealTimeSeconds
431     Операция — KeyState.SampleCountAccumulator++
434     Записывает в KeyState.bDown значение true
435     Записывает в KeyState.bDownPrevious значение true
438   Выбор ветви — switch(Params.Event)
440     Ветка IE_Pressed
441     Ветка IE_Repeat
442       Записывает в KeyState.RawValueAccumulator.X значение Params.AmountDepressed
443       Вызывает KeyState.EventAccumulator[Params.Event].Add(++EventCount)
444       Если (KeyState.bDownPrevious == false)
448         Если ((WorldRealTimeSeconds - KeyState.LastUpDownTransitionTime) < GetDefault<UInputSettings>()->DoubleClickTime)
450           Вызывает KeyState.EventAccumulator[IE_DoubleClick].Add(++EventCount)
454         Записывает в KeyState.LastUpDownTransitionTime значение WorldRealTimeSeconds
456       Выходит из ближайшего цикла или switch — break;
457     Ветка IE_Released
458       Записывает в KeyState.RawValueAccumulator.X значение 0.f
459       Вызывает KeyState.EventAccumulator[IE_Released].Add(++EventCount)
460       Выходит из ближайшего цикла или switch — break;
461     Ветка IE_DoubleClick
462       Записывает в KeyState.RawValueAccumulator.X значение Params.AmountDepressed
463       Вызывает KeyState.EventAccumulator[IE_Pressed].Add(++EventCount)
464       Вызывает KeyState.EventAccumulator[IE_DoubleClick].Add(++EventCount)
465       Выходит из ближайшего цикла или switch — break;
467   Операция — KeyState.SampleCountAccumulator++
470   Записывает в KeyState.bWasJustFlushed значение false
472   Ветка препроцессора — #if !UE_BUILD_SHIPPING
473     Записывает в CurrentEvent значение Params.Event
475     Объявляет — const FString Command = GetBind(Params.Key);
476     Если (Command.Len())
478       Возвращает ExecInputCommands(World, *Command,*GLog)
482   Если (Params.Event == IE_Pressed)
484     Возвращает IsKeyHandledByAction( Params.Key)
487   Возвращает true
```

<a id="sym-1359666"></a>

## UPlayerInput::InputKey::__anonf8a9f7740102

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 308 · function

```
UPlayerInput::InputKey::__anonf8a9f7740102(FKeyState& TestKeyState, float EdgeValue)
```

Лямбда AST · строки 308–322

```
307 Захват лямбды — [this, &Params]
310 Если (EdgeValue == 0.f && Params.AmountDepressed != 0.0f)
312   Вызывает TestKeyState.EventAccumulator[IE_Pressed].Add(++EventCount)
314 Иначе
314   Если (EdgeValue != 0.f && Params.AmountDepressed == 0.0f)
316     Вызывает TestKeyState.EventAccumulator[IE_Released].Add(++EventCount)
318   Иначе
320     Вызывает TestKeyState.EventAccumulator[IE_Repeat].Add(++EventCount)
```

<a id="sym-1359667"></a>

## UPlayerInput::InputTouch

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 491 · function

```
bool UPlayerInput::InputTouch(const FInputDeviceId DeviceId,const uint32 Handle,const ETouchType::Type Type,const FVector2D & TouchLocation,const float Force,const uint32 TouchpadIndex,const uint64 Timestamp)
```

AST · строки 491–503

```
500 Вызывает checkf(TouchpadIndex == 0, TEXT("We currently assume one touchpad in UPlayerInput::InputTouch. If this triggers, add support for multiple pads"))
502 Возвращает InputTouch(FTouchId(DeviceId, static_cast<ETouchIndex::Type>(Handle)), Type, TouchLocation, Force, Timestamp)
```

<a id="sym-1359668"></a>

## UPlayerInput::InputTouch

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 505 · function

```
bool UPlayerInput::InputTouch(const FTouchId TouchId,const ETouchType::Type Type,const FVector2D & TouchLocation,const float Force,const uint64 Timestamp)
```

AST с фрагментами · строки 505–593

```
508 Объявляет — using namespace UE;
511 Объявляет — static bool bTouchDisabled = FParse::Param(FCommandLine::Get(), TEXT("DisableTouch"));
512 Если (bTouchDisabled)
514   Возвращает true
519 Объявляет — const ETouchIndex::Type TouchIndex = TouchId.GetIndex();
520 Если (TouchIndex >= EKeys::NUM_TOUCH_KEYS)
522   Возвращает false
525 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // update position Touches[TouchIndex].X = TouchLocation.X;
528 Записывает в Touches[TouchIndex].Y значение TouchLocation.Y
532 Записывает в Touches[TouchIndex].Z значение (Type == ETouchType::Ended) ? 0.0f : Force
533 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS TouchStates[TouchIndex].DeviceId = TouchId.GetDeviceId();
536 Записывает в TouchStates[TouchIndex].ViewportRelativeLocation значение FVector2f(TouchLocation)
537 Записывает в TouchStates[TouchIndex].Pressure значение (Type == ETouchType::Ended) ? 0.0f : Force
540 Объявляет — FKeyState& KeyState = KeyStateMap.FindOrAdd(EKeys::TouchKeys[TouchIndex]);
541 Объявляет — FTouchState& TouchState = TouchStates[TouchIndex];
542 Выбор ветви — switch(Type)
544   Ветка ETouchType::Began
545     Вызывает KeyState.EventAccumulator[IE_Pressed].Add(++EventCount)
547     Вызывает TouchEventLocations.Add(EventCount, FVector(FVector2D(TouchState.ViewportRelativeLocation), TouchState.Pressure))
548     Если (KeyState.bDownPrevious == false)
550       Объявляет — UWorld* World = GetWorld();
551       Вызывает check(World)
555       Объявляет — const float WorldRealTimeSeconds = World->GetRealTimeSeconds();
556       Если ((WorldRealTimeSeconds - KeyState.LastUpDownTransitionTime) < GetDefault<UInputSettings>()->DoubleClickTime)
558         Вызывает KeyState.EventAccumulator[IE_DoubleClick].Add(++EventCount)
560         Вызывает TouchEventLocations.Add(EventCount, FVector(FVector2D(TouchState.ViewportRelativeLocation), TouchState.Pressure))
564       Записывает в KeyState.LastUpDownTransitionTime значение WorldRealTimeSeconds
566     Выходит из ближайшего цикла или switch — break;
568   Ветка ETouchType::Ended
569     Вызывает KeyState.EventAccumulator[IE_Released].Add(++EventCount)
571     Вызывает TouchEventLocations.Add(EventCount, FVector(FVector2D(TouchState.ViewportRelativeLocation), TouchState.Pressure))
572     Выходит из ближайшего цикла или switch — break;
574   Ветка default
575     Вызывает KeyState.EventAccumulator[IE_Repeat].Add(++EventCount)
577     Вызывает TouchEventLocations.Add(EventCount, FVector(FVector2D(TouchState.ViewportRelativeLocation), TouchState.Pressure))
578     Выходит из ближайшего цикла или switch — break;
582 Операция — KeyState.SampleCountAccumulator++
583 Записывает в KeyState.RawValueAccumulator значение KeyState.Value = KeyState.RawValue = FVector(TouchLocation.X, TouchLocation.Y, 0)
588 Записывает в KeyState.bWasJustFlushed значение false
592 Возвращает true
```

<a id="sym-1359669"></a>

## UPlayerInput::InputMotion

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 596 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UPlayerInput::InputMotion(const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration)
```

AST · строки 596–605

```
599 Объявляет — const FInputDeviceId DeviceId = INPUTDEVICEID_NONE;
602 Объявляет — constexpr uint64 Timestamp = 0u;
604 Возвращает InputMotion(DeviceId, Tilt, RotationRate, Gravity, Acceleration, Timestamp)
```

<a id="sym-1359670"></a>

## UPlayerInput::InputMotion

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 608 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UPlayerInput::InputMotion(const FInputDeviceId DeviceId,const FVector & InTilt,const FVector & InRotationRate,const FVector & InGravity,const FVector & InAcceleration,const uint64 Timestamp)
```

AST · строки 608–639

```
616 Объявляет — FKeyState& KeyStateTilt = KeyStateMap.FindOrAdd(EKeys::Tilt);
617 Обновляет KeyStateTilt.RawValueAccumulator операцией += с InTilt
618 Вызывает KeyStateTilt.EventAccumulator[IE_Repeat].Add(++EventCount)
619 Операция — KeyStateTilt.SampleCountAccumulator++
621 Объявляет — FKeyState& KeyStateRotationRate = KeyStateMap.FindOrAdd(EKeys::RotationRate);
622 Обновляет KeyStateRotationRate.RawValueAccumulator операцией += с InRotationRate
623 Вызывает KeyStateRotationRate.EventAccumulator[IE_Repeat].Add(++EventCount)
624 Операция — KeyStateRotationRate.SampleCountAccumulator++
626 Объявляет — FKeyState& KeyStateGravity = KeyStateMap.FindOrAdd(EKeys::Gravity);
627 Обновляет KeyStateGravity.RawValueAccumulator операцией += с InGravity
628 Вызывает KeyStateGravity.EventAccumulator[IE_Repeat].Add(++EventCount)
629 Операция — KeyStateGravity.SampleCountAccumulator++
631 Объявляет — FKeyState& KeyStateAcceleration = KeyStateMap.FindOrAdd(EKeys::Acceleration);
632 Обновляет KeyStateAcceleration.RawValueAccumulator операцией += с InAcceleration
633 Вызывает KeyStateAcceleration.EventAccumulator[IE_Repeat].Add(++EventCount)
634 Операция — KeyStateAcceleration.SampleCountAccumulator++
638 Возвращает true
```

<a id="sym-1359671"></a>

## UPlayerInput::InputGesture

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 642 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UPlayerInput::InputGesture(const FKey Gesture,const EInputEvent Event,const float Value)
```

AST · строки 642–651

```
645 Объявляет — const FInputDeviceId DeviceId = INPUTDEVICEID_NONE;
648 Объявляет — constexpr uint64 Timestamp = 0u;
650 Возвращает InputGesture(DeviceId, Gesture, Event, Value, Timestamp)
```

<a id="sym-1359672"></a>

## UPlayerInput::InputGesture

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 654 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UPlayerInput::InputGesture(const FInputDeviceId DeviceId,const FKey Gesture,const EInputEvent Event,const float Value,const uint64 Timestamp)
```

AST · строки 654–667

```
661 Объявляет — FKeyState& KeyState = KeyStateMap.FindOrAdd(Gesture);
663 Записывает в KeyState.Value.X значение KeyState.RawValue.X = KeyState.RawValueAccumulator.X = Value
664 Вызывает KeyState.EventAccumulator[Event].Add(++EventCount)
666 Возвращает true
```

<a id="sym-1359673"></a>

## UPlayerInput::InputGesture

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 669 · function

```
bool UPlayerInput::InputGesture(const FInputKeyEventArgs & Params)
```

AST · строки 669–687

```
671 Объявляет — FKeyState& KeyState = KeyStateMap.FindOrAdd(Params.Key);
673 Записывает в KeyState.Value.X значение KeyState.RawValue.X = KeyState.RawValueAccumulator.X = Params.AmountDepressed2D.X
674 Записывает в KeyState.Value.Y значение KeyState.RawValue.Y = KeyState.RawValueAccumulator.Y = Params.AmountDepressed2D.Y
675 Вызывает KeyState.EventAccumulator[Params.Event].Add(++EventCount)
677 Вызывает UE_LOGF(LogPlayerInput, VeryVerbose, "[%s] Frame: %llu %ls (outer: %ls) received gesture: Key: %ls Value: %ls Event:  %ls", __func__, GFrameCounter, *GetNameSafe(this), *GetNameSafe(GetOuter()), *Params.Key.GetFName().ToString(), *Params.AmountDepressed2D.ToString(), UE::Input::LexToString(Params.Event))
686 Возвращает true
```

<a id="sym-1359674"></a>

## UPlayerInput::UpdatePinchStartDistance

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 689 · function

```
void UPlayerInput::UpdatePinchStartDistance()
```

AST · строки 689–693

```
691 Вызывает GestureRecognizer.SetAnchorDistanceSquared(FVector2D(TouchStates[ETouchIndex::Touch1].ViewportRelativeLocation), FVector2D(TouchStates[ETouchIndex::Touch2].ViewportRelativeLocation))
```

<a id="sym-1359675"></a>

## UPlayerInput::GetAxisProperties

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 695 · function

```
bool UPlayerInput::GetAxisProperties(const FKey AxisKey,FInputAxisProperties & OutAxisProperties)
```

AST · строки 695–707

```
697 Вызывает ConditionalInitAxisProperties()
699 Объявляет — const FInputAxisProperties* const AxisProps = AxisProperties.Find(AxisKey);
700 Если (AxisProps)
702   Записывает в OutAxisProperties значение *AxisProps
703   Возвращает true
706 Возвращает false
```

<a id="sym-1359676"></a>

## UPlayerInput::SetAxisProperties

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 709 · function

```
void UPlayerInput::SetAxisProperties(const FKey AxisKey,const FInputAxisProperties & InAxisProperties)
```

AST · строки 709–720

```
711 Перебор — for (FInputAxisConfigEntry& AxisConfigEntry : AxisConfig)
713   Если (AxisConfigEntry.AxisKeyName == AxisKey)
715     Записывает в AxisConfigEntry.AxisProperties значение InAxisProperties
719 Вызывает AxisProperties.Reset()
```

<a id="sym-1359677"></a>

## UPlayerInput::GetMouseSensitivityX

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 722 · function

```
float UPlayerInput::GetMouseSensitivityX()
```

AST · строки 722–731

```
724 Объявляет — FInputAxisProperties MouseAxisProps;
725 Если (GetAxisProperties(EKeys::MouseX, MouseAxisProps))
727   Возвращает MouseAxisProps.Sensitivity
730 Возвращает 1.f
```

<a id="sym-1359678"></a>

## UPlayerInput::GetMouseSensitivityY

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 733 · function

```
float UPlayerInput::GetMouseSensitivityY()
```

AST · строки 733–742

```
735 Объявляет — FInputAxisProperties MouseAxisProps;
736 Если (GetAxisProperties(EKeys::MouseY, MouseAxisProps))
738   Возвращает MouseAxisProps.Sensitivity
741 Возвращает 1.f
```

<a id="sym-1359679"></a>

## UPlayerInput::SetMouseSensitivity

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 744 · function

```
void UPlayerInput::SetMouseSensitivity(const float SensitivityX,const float SensitivityY)
```

AST · строки 744–757

```
746 Объявляет — FInputAxisProperties MouseAxisProps;
747 Если (GetAxisProperties(EKeys::MouseX, MouseAxisProps))
749   Записывает в MouseAxisProps.Sensitivity значение SensitivityX
750   Вызывает SetAxisProperties(EKeys::MouseX, MouseAxisProps)
752 Если (GetAxisProperties(EKeys::MouseY, MouseAxisProps))
754   Записывает в MouseAxisProps.Sensitivity значение SensitivityY
755   Вызывает SetAxisProperties(EKeys::MouseY, MouseAxisProps)
```

<a id="sym-1359680"></a>

## UPlayerInput::GetInvertAxis

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 759 · function

```
bool UPlayerInput::GetInvertAxis(const FName AxisName)
```

AST · строки 759–771

```
761 Вызывает ConditionalBuildKeyMappings()
763 Объявляет — bool bAxisInverted = false;
765 Объявляет — FAxisKeyDetails* KeyDetails = AxisKeyMap.Find(AxisName);
766 Если (KeyDetails)
768   Записывает в bAxisInverted значение KeyDetails->bInverted
770 Возвращает bAxisInverted
```

<a id="sym-1359681"></a>

## UPlayerInput::InvertAxis

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 773 · function

```
void UPlayerInput::InvertAxis(const FName AxisName)
```

AST · строки 773–816

```
775 Объявляет — bool bInverted = true;
777 Если (AxisKeyMap.Num() > 0)
779   Объявляет — FAxisKeyDetails* KeyDetails = AxisKeyMap.Find(AxisName);
780   Если (KeyDetails)
782     Записывает в bInverted значение (KeyDetails->bInverted = !KeyDetails->bInverted)
784   Если (bInverted)
786     Вызывает InvertedAxis.AddUnique(AxisName)
788   Иначе
790     Цикл — for (int32 InvertIndex = InvertedAxis.Num() - 1; InvertIndex >= 0; --InvertIndex)
792       Если (InvertedAxis[InvertIndex] == AxisName)
794         Вызывает InvertedAxis.RemoveAtSwap(InvertIndex, EAllowShrinking::No)
799 Иначе
801   Объявляет — bool bFound = false;
802   Цикл — for (int32 InvertIndex = InvertedAxis.Num() - 1; InvertIndex >= 0; --InvertIndex)
804     Если (InvertedAxis[InvertIndex] == AxisName)
806       Записывает в bFound значение true
807       Вызывает InvertedAxis.RemoveAtSwap(InvertIndex, EAllowShrinking::No)
810   Если (!bFound)
812     Вызывает InvertedAxis.Add(AxisName)
815 Вызывает SaveConfig()
```

<a id="sym-1359682"></a>

## UPlayerInput::GetInvertAxisKey

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 818 · function

```
bool UPlayerInput::GetInvertAxisKey(const FKey AxisKey)
```

AST · строки 818–828

```
820 Объявляет — bool bAxisInverted = false;
821 Объявляет — FInputAxisProperties AxisKeyProperties;
822 Если (GetAxisProperties(AxisKey, AxisKeyProperties))
824   Записывает в bAxisInverted значение AxisKeyProperties.bInvert
827 Возвращает bAxisInverted
```

<a id="sym-1359683"></a>

## UPlayerInput::InvertAxisKey

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 830 · function

```
void UPlayerInput::InvertAxisKey(const FKey AxisKey)
```

AST · строки 830–840

```
832 Вызывает ConditionalInitAxisProperties()
834 Объявляет — FInputAxisProperties AxisKeyProperties;
835 Если (GetAxisProperties(AxisKey, AxisKeyProperties))
837   Записывает в AxisKeyProperties.bInvert значение !AxisKeyProperties.bInvert
838   Вызывает SetAxisProperties(AxisKey, AxisKeyProperties)
```

<a id="sym-1359684"></a>

## FAxisDelegate::operator ==

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 847 · function

```
bool FAxisDelegate::operator ==(FAxisDelegate const & Other) const
```

AST · строки 847–850

```
849 Возвращает (Obj == Other.Obj) && (Func == Other.Func)
```

<a id="sym-1359685"></a>

## GetTypeHash

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 852 · function

```
uint32 GetTypeHash(FAxisDelegate const & D)
```

AST · строки 852–855

```
854 Возвращает uint32((PTRINT)D.Obj + (PTRINT)D.Func)
```

<a id="sym-1359686"></a>

## UPlayerInput::AddActionMapping

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 858 · function

```
void UPlayerInput::AddActionMapping(const FInputActionKeyMapping & KeyMapping)
```

AST · строки 858–863

```
860 Вызывает ActionMappings.AddUnique(KeyMapping)
861 Вызывает ActionKeyMap.Reset()
862 Записывает в bKeyMapsBuilt значение false
```

<a id="sym-1359687"></a>

## UPlayerInput::RemoveActionMapping

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 865 · function

```
void UPlayerInput::RemoveActionMapping(const FInputActionKeyMapping & KeyMapping)
```

AST · строки 865–877

```
867 Цикл — for (int32 ActionIndex = ActionMappings.Num() - 1; ActionIndex >= 0; --ActionIndex)
869   Если (ActionMappings[ActionIndex] == KeyMapping)
871     Вызывает ActionMappings.RemoveAtSwap(ActionIndex, EAllowShrinking::No)
872     Вызывает ActionKeyMap.Reset()
873     Записывает в bKeyMapsBuilt значение false
```

<a id="sym-1359688"></a>

## UPlayerInput::AddAxisMapping

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 879 · function

```
void UPlayerInput::AddAxisMapping(const FInputAxisKeyMapping & KeyMapping)
```

AST · строки 879–884

```
881 Вызывает AxisMappings.AddUnique(KeyMapping)
882 Вызывает AxisKeyMap.Reset()
883 Записывает в bKeyMapsBuilt значение false
```

<a id="sym-1359689"></a>

## UPlayerInput::RemoveAxisMapping

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 886 · function

```
void UPlayerInput::RemoveAxisMapping(const FInputAxisKeyMapping & InKeyMapping)
```

AST · строки 886–900

```
888 Цикл — for (int32 AxisIndex = AxisMappings.Num() - 1; AxisIndex >= 0; --AxisIndex)
890   Объявляет — const FInputAxisKeyMapping& KeyMapping = AxisMappings[AxisIndex];
891   Если (KeyMapping.AxisName == InKeyMapping.AxisName && KeyMapping.Key == InKeyMapping.Key)
894     Вызывает AxisMappings.RemoveAtSwap(AxisIndex, EAllowShrinking::No)
895     Вызывает AxisKeyMap.Reset()
896     Записывает в bKeyMapsBuilt значение false
```

<a id="sym-1359690"></a>

## UPlayerInput::AddEngineDefinedActionMapping

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 902 · function

```
void UPlayerInput::AddEngineDefinedActionMapping(const FInputActionKeyMapping & ActionMapping)
```

AST · строки 902–910

```
904 Вызывает EngineDefinedActionMappings.AddUnique(ActionMapping)
905 Цикл — for (TObjectIterator<UPlayerInput> It; It; ++It)
907   Вызывает It->ActionKeyMap.Reset()
908   Записывает в It->bKeyMapsBuilt значение false
```

<a id="sym-1359691"></a>

## UPlayerInput::AddEngineDefinedAxisMapping

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 912 · function

```
void UPlayerInput::AddEngineDefinedAxisMapping(const FInputAxisKeyMapping & AxisMapping)
```

AST · строки 912–920

```
914 Вызывает EngineDefinedAxisMappings.AddUnique(AxisMapping)
915 Цикл — for (TObjectIterator<UPlayerInput> It; It; ++It)
917   Вызывает It->AxisKeyMap.Reset()
918   Записывает в It->bKeyMapsBuilt значение false
```

<a id="sym-1359692"></a>

## UPlayerInput::ForceRebuildingKeyMaps

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 922 · function

```
void UPlayerInput::ForceRebuildingKeyMaps(const bool bRestoreDefaults)
```

AST с фрагментами · строки 922–951

```
924 Если (bRestoreDefaults)
926   Объявляет — const UInputSettings* InputSettings = GetDefault<UInputSettings>();
927   Если (InputSettings)
929     Записывает в AxisConfig значение InputSettings->AxisConfig
930     Записывает в AxisMappings значение InputSettings->GetAxisMappings()
931     Записывает в ActionMappings значение InputSettings->GetActionMappings()
934     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS //append on speech action mappings const TArray<FInputActionSpeechMapping>& SpeechMappings = InputSettings->GetSpeechMappings();
937     Перебор — for (const FInputActionSpeechMapping& SpeechMapping : SpeechMappings)
939       Объявляет — FInputActionKeyMapping& ConvertedSpeechToActionMap = ActionMappings.AddDefaulted_GetRef();
940       Записывает в ConvertedSpeechToActionMap.ActionName значение SpeechMapping.GetActionName()
941       Записывает в ConvertedSpeechToActionMap.Key значение SpeechMapping.GetKeyName()
943     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
947 Вызывает ActionKeyMap.Reset()
948 Вызывает AxisKeyMap.Reset()
949 Вызывает AxisProperties.Reset()
950 Записывает в bKeyMapsBuilt значение false
```

<a id="sym-1359693"></a>

## UPlayerInput::GetOuterAPlayerController

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 953 · function

```
APlayerController * UPlayerInput::GetOuterAPlayerController() const
```

AST · строки 953–956

```
955 Возвращает Cast<APlayerController>(GetOuter())
```

<a id="sym-1359694"></a>

## UPlayerInput::GetOwningLocalPlayer

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 958 · function

```
ULocalPlayer * UPlayerInput::GetOwningLocalPlayer() const
```

AST · строки 958–966

```
960 Если (const APlayerController* PC = GetOuterAPlayerController())
962   Возвращает PC->GetLocalPlayer()
965 Возвращает nullptr
```

<a id="sym-1359695"></a>

## UPlayerInput::ConditionalBuildKeyMappings_Internal

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 968 · function

```
void UPlayerInput::ConditionalBuildKeyMappings_Internal() const
```

AST · строки 968–1032

```
970 Если (ActionKeyMap.Num() == 0)
972   Объявляет — struct { void Build(const TArray<FInputActionKeyMapping>& Mappings, TMap<FName, FActionKeyDetails>& KeyMap) { for (const FInputActionKeyMapping& ActionMapping : Mappings) { TArray<FInputActionKeyMapping>& KeyMappings = KeyMap.FindOrAdd(ActionMapping.ActionName).Actions; KeyMappings.AddUnique(ActionMapping); } } } ActionMappingsUtility;
984   Вызывает ActionMappingsUtility.Build(ActionMappings, ActionKeyMap)
985   Вызывает ActionMappingsUtility.Build(EngineDefinedActionMappings, ActionKeyMap)
987   Операция — KeyMapBuildIndex++
990 Если (AxisKeyMap.Num() == 0)
992   Объявляет — struct { void Build(const TArray<FInputAxisKeyMapping>& Mappings, TMap<FName, FAxisKeyDetails>& AxisMap) { for (const FInputAxisKeyMapping& AxisMapping : Mappings) { bool bAdd = true; FAxisKeyDetails& KeyDetails = AxisMap.FindOrAdd(AxisMapping.AxisName); for (const FInputAxisKeyMapping& KeyMapping : KeyDetails.KeyMappings) { if (KeyMapping.Key == AxisMapping.Key) { UE_LOGF(LogInput, Error, "Duplicate mapping of key %ls for axis %ls", *KeyMapping.Key.ToString(), *AxisMapping.AxisName.ToString()); bAdd = false; break; } } if (bAdd) { KeyDetails.KeyMappings.Add(AxisMapping); } } } } AxisMappingsUtility;
1017   Вызывает AxisMappingsUtility.Build(AxisMappings, AxisKeyMap)
1018   Вызывает AxisMappingsUtility.Build(EngineDefinedAxisMappings, AxisKeyMap)
1021   Цикл — for (int32 InvertedAxisIndex = 0; InvertedAxisIndex < InvertedAxis.Num(); ++InvertedAxisIndex)
1023     Объявляет — FAxisKeyDetails* KeyDetails = AxisKeyMap.Find(InvertedAxis[InvertedAxisIndex]);
1024     Если (KeyDetails)
1026       Записывает в KeyDetails->bInverted значение true
1031 Записывает в bKeyMapsBuilt значение true
```

<a id="sym-1359696"></a>

## UPlayerInput::ConditionalBuildKeyMappings_Internal::__anonf8a9f7740208::Build

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 974 · function

```
void UPlayerInput::ConditionalBuildKeyMappings_Internal::__anonf8a9f7740208::Build(const TArray<FInputActionKeyMapping> & Mappings,TMap<FName,FActionKeyDetails> & KeyMap)
```

AST · строки 974–981

```
976 Перебор — for (const FInputActionKeyMapping& ActionMapping : Mappings)
978   Объявляет — TArray<FInputActionKeyMapping>& KeyMappings = KeyMap.FindOrAdd(ActionMapping.ActionName).Actions;
979   Вызывает KeyMappings.AddUnique(ActionMapping)
```

<a id="sym-1359697"></a>

## UPlayerInput::ConditionalBuildKeyMappings_Internal::__anonf8a9f7740308::Build

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 994 · function

```
void UPlayerInput::ConditionalBuildKeyMappings_Internal::__anonf8a9f7740308::Build(const TArray<FInputAxisKeyMapping> & Mappings,TMap<FName,FAxisKeyDetails> & AxisMap)
```

AST · строки 994–1014

```
996 Перебор — for (const FInputAxisKeyMapping& AxisMapping : Mappings)
998   Объявляет — bool bAdd = true;
999   Объявляет — FAxisKeyDetails& KeyDetails = AxisMap.FindOrAdd(AxisMapping.AxisName);
1000   Перебор — for (const FInputAxisKeyMapping& KeyMapping : KeyDetails.KeyMappings)
1002     Если (KeyMapping.Key == AxisMapping.Key)
1004       Вызывает UE_LOGF(LogInput, Error, "Duplicate mapping of key %ls for axis %ls", *KeyMapping.Key.ToString(), *AxisMapping.AxisName.ToString())
1005       Записывает в bAdd значение false
1006       Выходит из ближайшего цикла или switch — break;
1009   Если (bAdd)
1011     Вызывает KeyDetails.KeyMappings.Add(AxisMapping)
```

<a id="sym-1359698"></a>

## UPlayerInput::GetChordsForKeyMapping

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 1034 · function

```
void UPlayerInput::GetChordsForKeyMapping(const FInputActionKeyMapping & KeyMapping,const FInputActionBinding & ActionBinding,const bool bGamePaused,TArray<FDelegateDispatchDetails> & FoundChords,TArray<FKey> & KeysToConsume,const FKeyState * KeyState)
```

AST · строки 1034–1097

```
1036 Объявляет — bool bConsumeInput = false;
1038 Вызывает checkSlow(!EventIndices.Num())
1041 Если ( (KeyMapping.bAlt == false || IsAltPressed()) && (KeyMapping.bCtrl == false || IsCtrlPressed()) && (KeyMapping.bShift == false || IsShiftPressed()) && (KeyMapping.bCmd == false || IsCmdPressed()) && KeyEventOccurred(KeyMapping.Key, ActionBinding.KeyEvent, EventIndices, KeyState))
1047   Объявляет — bool bAddDelegate = true;
1050   Объявляет — const FInputChord Chord(KeyMapping.Key, KeyMapping.bShift, KeyMapping.bCtrl, KeyMapping.bAlt, KeyMapping.bCmd);
1051   Цикл — for (int32 ChordIndex = FoundChords.Num() - 1; ChordIndex >= 0; --ChordIndex)
1053     Объявляет — FInputChord::ERelationshipType ChordRelationship = Chord.GetRelationship(FoundChords[ChordIndex].Chord);
1055     Если (ChordRelationship == FInputChord::ERelationshipType::Masks)
1058       Вызывает FoundChords.RemoveAtSwap(ChordIndex, EAllowShrinking::No)
1060     Иначе
1060       Если (ChordRelationship == FInputChord::ERelationshipType::Masked)
1062         Записывает в bAddDelegate значение false
1063         Выходит из ближайшего цикла или switch — break;
1067   Если (bAddDelegate)
1069     Вызывает check(EventIndices.Num() > 0)
1070     Объявляет — FDelegateDispatchDetails FoundChord( EventIndices[0] , FoundChords.Num() , Chord , ((!bGamePaused || ActionBinding.bExecuteWhenPaused) ? ActionBinding.ActionDelegate : FInputActionUnifiedDelegate()) , ActionBinding.KeyEvent , &ActionBinding);
1078     Объявляет — const int32 LastEventIndex = EventIndices.Num() - 1;
1079     Цикл — for (int32 EventsIndex = 0; EventsIndex < LastEventIndex; ++EventsIndex)
1081       Записывает в FoundChord.EventIndex значение EventIndices[EventsIndex]
1082       Вызывает FoundChords.Emplace(FoundChord)
1085     Записывает в FoundChord.EventIndex значение EventIndices[LastEventIndex]
1086     Вызывает FoundChords.Emplace(MoveTemp(FoundChord))
1088     Записывает в bConsumeInput значение true
1091 Если (ActionBinding.bConsumeInput && (bConsumeInput || !(KeyMapping.bAlt || KeyMapping.bCtrl || KeyMapping.bShift || KeyMapping.bCmd || ActionBinding.KeyEvent == EInputEvent::IE_DoubleClick)))
1093   Вызывает KeysToConsume.AddUnique(KeyMapping.Key)
1096 Вызывает EventIndices.Reset()
```

<a id="sym-1359699"></a>

## UPlayerInput::GetChordsForAction

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 1099 · function

```
void UPlayerInput::GetChordsForAction(const FInputActionBinding & ActionBinding,const bool bGamePaused,TArray<FDelegateDispatchDetails> & FoundChords,TArray<FKey> & KeysToConsume)
```

AST · строки 1099–1131

```
1101 Вызывает ConditionalBuildKeyMappings()
1103 Объявляет — FActionKeyDetails* KeyDetails = ActionKeyMap.Find(ActionBinding.GetActionName());
1104 Если (KeyDetails)
1106   Перебор — for (const FInputActionKeyMapping& KeyMapping : KeyDetails->Actions)
1108     Если (KeyMapping.Key == EKeys::AnyKey)
1110       Перебор — for (TPair<FKey, FKeyState>& KeyStatePair : KeyStateMap)
1112         Объявляет — const FKey& Key = KeyStatePair.Key;
1113         Если (!Key.IsAnalog() && !KeyStatePair.Value.bConsumed)
1115           Объявляет — FInputActionKeyMapping SubKeyMapping(KeyMapping);
1116           Записывает в SubKeyMapping.Key значение Key
1117           Вызывает GetChordsForKeyMapping(SubKeyMapping, ActionBinding, bGamePaused, FoundChords, KeysToConsume, &KeyStatePair.Value)
1121     Иначе
1123       Объявляет — FKeyState* KeyState = KeyStateMap.Find(KeyMapping.Key);
1124       Если (!IsKeyConsumed(KeyMapping.Key, KeyState))
1126         Вызывает GetChordsForKeyMapping(KeyMapping, ActionBinding, bGamePaused, FoundChords, KeysToConsume, KeyState)
```

<a id="sym-1359700"></a>

## UPlayerInput::GetChordForKey

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 1133 · function

```
void UPlayerInput::GetChordForKey(const FInputKeyBinding & KeyBinding,const bool bGamePaused,TArray<FDelegateDispatchDetails> & FoundChords,TArray<FKey> & KeysToConsume,const FKeyState * KeyState)
```

AST · строки 1133–1217

```
1135 Объявляет — bool bConsumeInput = false;
1137 Если (KeyBinding.Chord.Key == EKeys::AnyKey)
1139   Перебор — for (TPair<FKey, FKeyState>& KeyStatePair : KeyStateMap)
1141     Объявляет — const FKey& Key = KeyStatePair.Key;
1142     Если (!Key.IsAnalog() && !KeyStatePair.Value.bConsumed)
1144       Объявляет — FInputKeyBinding SubKeyBinding(KeyBinding);
1145       Записывает в SubKeyBinding.Chord.Key значение Key
1146       Вызывает GetChordForKey(SubKeyBinding, bGamePaused, FoundChords, KeysToConsume, &KeyStatePair.Value)
1150 Иначе
1152   Если (KeyState == nullptr)
1154     Записывает в KeyState значение KeyStateMap.Find(KeyBinding.Chord.Key)
1156   Если ( !IsKeyConsumed(KeyBinding.Chord.Key, KeyState) )
1158     Вызывает checkSlow(!EventIndices.Num())
1161     Если ( (KeyBinding.Chord.bAlt == false || IsAltPressed()) && (KeyBinding.Chord.bCtrl == false || IsCtrlPressed()) && (KeyBinding.Chord.bShift == false || IsShiftPressed()) && (KeyBinding.Chord.bCmd == false || IsCmdPressed()) && KeyEventOccurred(KeyBinding.Chord.Key, KeyBinding.KeyEvent, EventIndices, KeyState))
1167       Объявляет — bool bAddDelegate = true;
1170       Цикл — for (int32 ChordIndex = FoundChords.Num() - 1; ChordIndex >= 0; --ChordIndex)
1172         Объявляет — FInputChord::ERelationshipType ChordRelationship = KeyBinding.Chord.GetRelationship(FoundChords[ChordIndex].Chord);
1174         Если (ChordRelationship == FInputChord::ERelationshipType::Masks)
1177           Вызывает FoundChords.RemoveAtSwap(ChordIndex, EAllowShrinking::No)
1179         Иначе
1179           Если (ChordRelationship == FInputChord::ERelationshipType::Masked)
1181             Записывает в bAddDelegate значение false
1182             Выходит из ближайшего цикла или switch — break;
1186       Если (bAddDelegate)
1188         Вызывает check(EventIndices.Num() > 0)
1189         Объявляет — FDelegateDispatchDetails FoundChord( EventIndices[0] , FoundChords.Num() , KeyBinding.Chord , ((!bGamePaused || KeyBinding.bExecuteWhenPaused) ? KeyBinding.KeyDelegate : FInputActionUnifiedDelegate()) , KeyBinding.KeyEvent);
1196         Объявляет — const int32 LastEventIndex = EventIndices.Num() - 1;
1197         Цикл — for (int32 EventsIndex = 0; EventsIndex < LastEventIndex; ++EventsIndex)
1199           Записывает в FoundChord.EventIndex значение EventIndices[EventsIndex]
1200           Вызывает FoundChords.Emplace(FoundChord)
1203         Записывает в FoundChord.EventIndex значение EventIndices[LastEventIndex]
1204         Вызывает FoundChords.Emplace(MoveTemp(FoundChord))
1206         Записывает в bConsumeInput значение true
1209       Вызывает EventIndices.Reset()
1213 Если (KeyBinding.bConsumeInput && (bConsumeInput || !(KeyBinding.Chord.bAlt || KeyBinding.Chord.bCtrl || KeyBinding.Chord.bShift || KeyBinding.Chord.bCmd || KeyBinding.KeyEvent == EInputEvent::IE_DoubleClick)))
1215   Вызывает KeysToConsume.AddUnique(KeyBinding.Chord.Key)
```

<a id="sym-1359701"></a>

## UPlayerInput::DetermineAxisValue

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 1219 · function

```
float UPlayerInput::DetermineAxisValue(const FInputAxisBinding & AxisBinding,const bool bGamePaused,TArray<FKey> & KeysToConsume,OUT bool & bHadAnyNonConsumedKeys) const
```

AST · строки 1219–1254

```
1221 Вызывает ConditionalBuildKeyMappings()
1223 Объявляет — float AxisValue = 0.0f;
1224 Записывает в bHadAnyNonConsumedKeys значение false
1226 Объявляет — FAxisKeyDetails* KeyDetails = AxisKeyMap.Find(AxisBinding.AxisName);
1227 Если (KeyDetails)
1229   Цикл — for (int32 AxisIndex = 0; AxisIndex < KeyDetails->KeyMappings.Num(); ++AxisIndex)
1231     Объявляет — const FInputAxisKeyMapping& KeyMapping = (KeyDetails->KeyMappings)[AxisIndex];
1232     Если ( !IsKeyConsumed(KeyMapping.Key) )
1234       Если (!bGamePaused || AxisBinding.bExecuteWhenPaused)
1236         Обновляет AxisValue операцией += с GetKeyValue(KeyMapping.Key) * KeyMapping.Scale
1239       Если (AxisBinding.bConsumeInput)
1241         Вызывает KeysToConsume.AddUnique(KeyMapping.Key)
1243       Записывает в bHadAnyNonConsumedKeys значение true
1247   Если (KeyDetails->bInverted)
1249     Обновляет AxisValue операцией *= с -1.f
1253 Возвращает AxisValue
```

<a id="sym-1359702"></a>

## UPlayerInput::ProcessNonAxesKeys

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 1256 · function

```
void UPlayerInput::ProcessNonAxesKeys(FKey InKey,FKeyState * KeyState)
```

AST · строки 1256–1283

```
1258 Если (InKey.IsAxis2D() || InKey.IsAxis3D())
1260   Записывает в KeyState->Value значение MassageVectorAxisInput(InKey, KeyState->RawValue)
1262 Иначе
1264   Записывает в KeyState->Value.X значение MassageAxisInput(InKey, KeyState->RawValue.X)
1267 Объявляет — int32 const PressDelta = KeyState->EventCounts[IE_Pressed].Num() - KeyState->EventCounts[IE_Released].Num();
1268 Если (PressDelta < 0)
1271   Записывает в KeyState->bDown значение false
1273 Иначе
1273   Если (PressDelta > 0)
1276     Записывает в KeyState->bDown значение true
1278   Иначе
1281     Записывает в KeyState->bDown значение KeyState->bDownPrevious
```

<a id="sym-1359703"></a>

## UPlayerInput::ProcessInputStack

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 1285 · function

```
void UPlayerInput::ProcessInputStack(const TArray<UInputComponent * > & InputComponentStack,const float DeltaTime,const bool bGamePaused)
```

AST с фрагментами · строки 1285–1317

```
1287 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPlayerInput::ProcessInputStack)
1289 Вызывает ConditionalBuildKeyMappings()
1291 Объявляет — static TArray<TPair<FKey, FKeyState*>> KeysWithEvents;
1296 Объявляет — APlayerController* PlayerController = GetOuterAPlayerController();
1297 Если (PlayerController)
1299   Вызывает PlayerController->PreProcessInput(DeltaTime, bGamePaused)
1303 Фрагмент с неоднозначным синтаксисом — EvaluateKeyMapState(DeltaTime, bGamePaused, OUT KeysWithEvents)
1303 Операция — ;
1306 Вызывает EvaluateInputDelegates(InputComponentStack, DeltaTime, bGamePaused, KeysWithEvents)
1308 Если (PlayerController)
1310   Вызывает PlayerController->PostProcessInput(DeltaTime, bGamePaused)
1313 Вызывает FinishProcessingPlayerInput()
1315 Вызывает TouchEventLocations.Reset()
1316 Вызывает KeysWithEvents.Reset()
```

<a id="sym-1359704"></a>

## UPlayerInput::EvaluateKeyMapState

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 1319 · function

```
void UPlayerInput::EvaluateKeyMapState(const float DeltaTime,const bool bGamePaused,OUT TArray<TPair<FKey,FKeyState * >> & KeysWithEvents)
```

AST · строки 1319–1399

```
1321 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPlayerInput::EvaluateKeyMapState)
1324 Вызывает check(IsInGameThread() && !KeysWithEvents.Num())
1327 Цикл — for (TMap<FKey,FKeyState>::TIterator It(KeyStateMap); It; ++It)
1329   Объявляет — bool bKeyHasEvents = false;
1330   Объявляет — FKeyState* const KeyState = &It.Value();
1331   Объявляет — const FKey& Key = It.Key();
1333   Цикл — for (uint8 EventIndex = 0; EventIndex < IE_MAX; ++EventIndex)
1335     Вызывает KeyState->EventCounts[EventIndex].Reset()
1336     Вызывает Exchange(KeyState->EventCounts[EventIndex], KeyState->EventAccumulator[EventIndex])
1338     Если (!bKeyHasEvents && KeyState->EventCounts[EventIndex].Num() > 0)
1340       Вызывает KeysWithEvents.Emplace(Key, KeyState)
1341       Записывает в bKeyHasEvents значение true
1345   Если ( (KeyState->SampleCountAccumulator > 0) || Key.ShouldUpdateAxisWithoutSamples() )
1347     Если (KeyState->PairSampledAxes)
1350       Цикл — for (int32 Axis = 0; Axis < 3; ++Axis)
1352         Если (KeyState->PairSampledAxes & (1 << Axis))
1354           Записывает в KeyState->RawValue[Axis] значение KeyState->RawValueAccumulator[Axis]
1358     Иначе
1361       Записывает в KeyState->RawValue значение KeyState->RawValueAccumulator
1366     Если (KeyState->SampleCountAccumulator == 0)
1368       Вызывает KeyState->EventCounts[IE_Released].Add(++EventCount)
1369       Если (!bKeyHasEvents)
1371         Вызывает KeysWithEvents.Emplace(Key, KeyState)
1372         Записывает в bKeyHasEvents значение true
1378   Если ( ( Key == EKeys::MouseX ) && KeyState->RawValue.X != 0.f )
1382     Если ( SmoothedMouse[0] != 0 )
1385       Обновляет MouseSamplingTotal операцией += с UE_REAL_TO_FLOAT(FApp::GetDeltaTime())
1386       Обновляет MouseSamples операцией += с KeyState->SampleCountAccumulator
1391   Вызывает ProcessNonAxesKeys(Key, KeyState)
1394   Записывает в KeyState->RawValueAccumulator значение FVector(0.f, 0.f, 0.f)
1395   Записывает в KeyState->SampleCountAccumulator значение 0
1396   Записывает в KeyState->PairSampledAxes значение 0
1398 Записывает в EventCount значение 0
```

<a id="sym-1359705"></a>

## UE::Input::FAxisDelegateDetails::FAxisDelegateDetails

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 1411 · function

```
UE::Input::FAxisDelegateDetails::FAxisDelegateDetails(FInputAxisUnifiedDelegate InDelegate,const float InValue)
```

AST · строки 1411–1415

```
1412 Инициализирует — : Delegate(MoveTemp(InDelegate)) , Value(InValue)
1414 Пустое тело функции.
```

<a id="sym-1359706"></a>

## UE::Input::FVectorAxisDelegateDetails::FVectorAxisDelegateDetails

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 1423 · function

```
UE::Input::FVectorAxisDelegateDetails::FVectorAxisDelegateDetails(FInputVectorAxisUnifiedDelegate InDelegate,const FVector InValue)
```

AST · строки 1423–1427

```
1424 Инициализирует — : Delegate(MoveTemp(InDelegate)) , Value(InValue)
1426 Пустое тело функции.
```

<a id="sym-1359707"></a>

## UE::Input::FDelegateDispatchDetailsSorter::operator ()

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 1432 · function

```
bool UE::Input::FDelegateDispatchDetailsSorter::operator ()(const FDelegateDispatchDetails & A,const FDelegateDispatchDetails & B) const
```

AST · строки 1432–1435

```
1434 Возвращает (A.EventIndex == B.EventIndex ? A.FoundIndex < B.FoundIndex : A.EventIndex < B.EventIndex)
```

<a id="sym-1359708"></a>

## UE::Input::SortAndExecuteDelegates

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 1446 · function

```
void UE::Input::SortAndExecuteDelegates()
```

AST · строки 1446–1484

```
1449 Вызывает NonAxisDelegates.Sort(FDelegateDispatchDetailsSorter())
1450 Перебор — for (const FDelegateDispatchDetails& Details : NonAxisDelegates)
1452   Если (Details.ActionDelegate.IsBound())
1454     Вызывает Details.ActionDelegate.Execute(Details.Chord.Key)
1456   Иначе
1456     Если (Details.TouchDelegate.IsBound())
1458       Вызывает Details.TouchDelegate.Execute(Details.FingerIndex, Details.TouchLocation)
1460     Иначе
1460       Если (Details.GestureDelegate.IsBound())
1462         Вызывает Details.GestureDelegate.Execute(Details.GestureValue)
1466 Перебор — for (const FAxisDelegateDetails& Details : AxisDelegates)
1468   Если (Details.Delegate.IsBound())
1470     Вызывает Details.Delegate.Execute(Details.Value)
1473 Перебор — for (const FVectorAxisDelegateDetails& Details : VectorAxisDelegates)
1475   Если (Details.Delegate.IsBound())
1477     Вызывает Details.Delegate.Execute(Details.Value)
1481 Вызывает AxisDelegates.Reset()
1482 Вызывает VectorAxisDelegates.Reset()
1483 Вызывает NonAxisDelegates.Reset()
```

<a id="sym-1359709"></a>

## UPlayerInput::EvaluateInputDelegates

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 1489 · function

```
void UPlayerInput::EvaluateInputDelegates(const TArray<UInputComponent * > & InputComponentStack,const float DeltaTime,const bool bGamePaused,const TArray<TPair<FKey,FKeyState * >> & KeysWithEvents)
```

AST · строки 1489–1530

```
1491 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPlayerInput::EvaluateInputDelegates)
1493 Объявляет — using namespace UE::Input;
1495 Вызывает PrepareInputDelegatesForEvaluation(InputComponentStack, DeltaTime, bGamePaused, KeysWithEvents)
1498 Вызывает check(IsInGameThread() && !AxisDelegates.Num() && !VectorAxisDelegates.Num() && !NonAxisDelegates.Num() && !EventIndices.Num())
1500 Объявляет — int32 StackIndex = InputComponentStack.Num() - 1;
1503 Цикл — for ( ; StackIndex >= 0; --StackIndex)
1505   Объявляет — UInputComponent* const IC = InputComponentStack[StackIndex];
1506   Если (IsValid(IC))
1508     Объявляет — const bool bDoesComponentBlockFurtherInput = EvaluateInputComponentDelegates(IC, KeysWithEvents, DeltaTime, bGamePaused);
1509     Если (bDoesComponentBlockFurtherInput)
1512       Операция — --StackIndex
1513       Выходит из ближайшего цикла или switch — break;
1521 Цикл — for ( ; StackIndex >= 0; --StackIndex)
1523   Если (UInputComponent* IC = InputComponentStack[StackIndex])
1525     Вызывает EvaluateBlockedInputComponent(IC)
1529 Вызывает SortAndExecuteDelegates()
```

<a id="sym-1359710"></a>

## UPlayerInput::EvaluateInputComponentDelegates

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 1532 · function

```
bool UPlayerInput::EvaluateInputComponentDelegates(UInputComponent * const IC,const TArray<TPair<FKey,FKeyState * >> & KeysWithEvents,const float DeltaTime,const bool bGamePaused)
```

AST · строки 1532–1826

```
1534 Если (!IsValid(IC))
1536   Возвращает false
1539 Объявляет — using namespace UE::Input;
1541 Объявляет — static TArray<FKey> KeysToConsume;
1542 Объявляет — static TArray<FDelegateDispatchDetails> FoundChords;
1543 Объявляет — static TArray<TSharedPtr<FInputActionBinding>> PotentialActions;
1545 Вызывает check(!KeysToConsume.Num() && !FoundChords.Num() && !EventIndices.Num() && !PotentialActions.Num())
1547 Вызывает IC->ConditionalBuildKeyMap(this)
1549 Перебор — for (const TPair<FKey,FKeyState*>& KeyWithEvent : KeysWithEvents)
1551   Если (!KeyWithEvent.Value->bConsumed)
1553     Вызывает FGetActionsBoundToKey::Get(IC, this, KeyWithEvent.Key, PotentialActions)
1557 Перебор — for (const TSharedPtr<FInputActionBinding>& ActionBinding : PotentialActions)
1559   Вызывает GetChordsForAction(*ActionBinding.Get(), bGamePaused, FoundChords, KeysToConsume)
1562 Вызывает PotentialActions.Reset()
1564 Перебор — for (const FInputKeyBinding& KeyBinding : IC->KeyBindings)
1566   Вызывает GetChordForKey(KeyBinding, bGamePaused, FoundChords, KeysToConsume)
1569 Вызывает FoundChords.Sort(FDelegateDispatchDetailsSorter())
1571 Цикл — for (int32 ChordIndex=0; ChordIndex < FoundChords.Num(); ++ChordIndex)
1573   Объявляет — const FDelegateDispatchDetails& FoundChord = FoundChords[ChordIndex];
1574   Объявляет — bool bFireDelegate = true;
1577   Если (FoundChord.SourceAction && FoundChord.SourceAction->IsPaired())
1579     Объявляет — FActionKeyDetails& KeyDetails = ActionKeyMap.FindChecked(FoundChord.SourceAction->GetActionName());
1580     Если (!KeyDetails.CapturingChord.Key.IsValid() || KeyDetails.CapturingChord == FoundChord.Chord || !IsPressed(KeyDetails.CapturingChord.Key))
1582       Если (FoundChord.SourceAction->KeyEvent == IE_Pressed)
1584         Записывает в KeyDetails.CapturingChord значение FoundChord.Chord
1586       Иначе
1588         Записывает в KeyDetails.CapturingChord.Key значение EKeys::Invalid
1591     Иначе
1593       Записывает в bFireDelegate значение false
1597   Если (bFireDelegate && FoundChords[ChordIndex].ActionDelegate.IsBound())
1599     Записывает в FoundChords[ChordIndex].FoundIndex значение NonAxisDelegates.Num()
1600     Вызывает NonAxisDelegates.Add(FoundChords[ChordIndex])
1602     Ветка препроцессора — #if UE_PLAYER_INPUT_INCLUDE_DEBUG
1603       Вызывает UE::Input::FPlayerInputDebugging::BroadcastPlayerInputDelegateExecuted( this, { .InputComponent = IC, .ListeningObject = FoundChords[ChordIndex].ActionDelegate.GetUObject(), .ActionName = FoundChords[ChordIndex].SourceAction ? FoundChords[ChordIndex].SourceAction->GetActionName().ToString() : TEXT("Unknown"), .InputValue = FoundChords[ChordIndex].KeyEvent == IE_Pressed ? FVector(1.0,0.0,0.0) : FVector(0.0,1.0,0.0), })
1615 Цикл — for (int32 TouchBindingIndex=0; TouchBindingIndex<IC->TouchBindings.Num(); ++TouchBindingIndex)
1617   Объявляет — FInputTouchBinding& TB = IC->TouchBindings[TouchBindingIndex];
1619   Цикл — for (int32 TouchIndex = 0; TouchIndex < EKeys::NUM_TOUCH_KEYS; TouchIndex++)
1621     Объявляет — const FKey& TouchKey = EKeys::TouchKeys[TouchIndex];
1622     Объявляет — FKeyState* KeyState = KeyStateMap.Find(TouchKey);
1623     Если (KeyEventOccurred(TouchKey, TB.KeyEvent, EventIndices, KeyState) && !IsKeyConsumed(TouchKey, KeyState))
1625       Если (TB.bExecuteWhenPaused || !bGamePaused)
1627         Вызывает check(EventIndices.Num() > 0)
1628         Объявляет — FVector* TouchedLocation = TouchEventLocations.Find(EventIndices[0]);
1629         Объявляет — FDelegateDispatchDetails TouchInfo(EventIndices[0], NonAxisDelegates.Num(), TB.TouchDelegate, TouchedLocation != nullptr ? *TouchedLocation : FVector(-1.0f, -1.0f, 0.0f), (ETouchIndex::Type)TouchIndex);
1630         Вызывает NonAxisDelegates.Add(TouchInfo)
1631         Ветка препроцессора — #if UE_PLAYER_INPUT_INCLUDE_DEBUG
1632           Вызывает UE::Input::FPlayerInputDebugging::BroadcastPlayerInputDelegateExecuted( this, { .InputComponent = IC, .ListeningObject = TB.TouchDelegate.GetUObject(), .ActionName = TouchInfo.SourceAction ? TouchInfo.SourceAction->GetActionName().ToString() : TEXT("Unknown"), .InputValue = TouchInfo.TouchLocation, })
1642         Цикл — for (int32 EventsIndex = 1; EventsIndex < EventIndices.Num(); ++EventsIndex)
1644           Записывает в TouchInfo.EventIndex значение EventIndices[EventsIndex]
1645           Записывает в TouchedLocation значение TouchEventLocations.Find(TouchInfo.EventIndex)
1646           Записывает в TouchInfo.TouchLocation значение TouchedLocation != nullptr ? *TouchedLocation : FVector(-1.0f, -1.0f, 0.0f)
1647           Вызывает NonAxisDelegates.Add(TouchInfo)
1649           Ветка препроцессора — #if UE_PLAYER_INPUT_INCLUDE_DEBUG
1650             Вызывает UE::Input::FPlayerInputDebugging::BroadcastPlayerInputDelegateExecuted( this, { .InputComponent = IC, .ListeningObject = TB.TouchDelegate.GetUObject(), .ActionName = TouchInfo.SourceAction ? TouchInfo.SourceAction->GetActionName().ToString() : TEXT("Unknown"), .InputValue = TouchInfo.TouchLocation, })
1661       Если (TB.bConsumeInput)
1663         Вызывает KeysToConsume.AddUnique(TouchKey)
1668   Вызывает EventIndices.Reset()
1672 Перебор — for (FInputGestureBinding& GB : IC->GestureBindings)
1674   Объявляет — FKeyState* KeyState = KeyStateMap.Find(GB.GestureKey);
1676   Если (KeyEventOccurred(GB.GestureKey, IE_Pressed, EventIndices, KeyState) && !IsKeyConsumed(GB.GestureKey, KeyState))
1678     Если (KeyState)
1680       Вызывает check(EventIndices.Num() > 0)
1681       Объявляет — FDelegateDispatchDetails GestureInfo(EventIndices[0], NonAxisDelegates.Num(), GB.GestureDelegate, KeyState->Value.X);
1682       Вызывает NonAxisDelegates.Emplace(MoveTemp(GestureInfo))
1684       Ветка препроцессора — #if UE_PLAYER_INPUT_INCLUDE_DEBUG
1685         Вызывает UE::Input::FPlayerInputDebugging::BroadcastPlayerInputDelegateExecuted( this, { .InputComponent = IC, .ListeningObject = GB.GestureDelegate.GetUObject(), .ActionName = GestureInfo.SourceAction ? GestureInfo.SourceAction->GetActionName().ToString() : TEXT("Unknown"), .InputValue = GestureInfo.TouchLocation, })
1695       Если (GB.bConsumeInput)
1697         Вызывает KeysToConsume.AddUnique(GB.GestureKey)
1702   Вызывает EventIndices.Reset()
1706 Объявляет — bool bHadAnyKeys = false;
1709 Перебор — for (FInputAxisBinding& AB : IC->AxisBindings)
1711   Записывает в AB.AxisValue значение DetermineAxisValue(AB, bGamePaused, KeysToConsume, bHadAnyKeys)
1713   Если ((bHadAnyKeys || !UE::Input::AxisEventsCanBeConsumed) && AB.AxisDelegate.IsBound())
1715     Вызывает AxisDelegates.Emplace(FAxisDelegateDetails(AB.AxisDelegate, AB.AxisValue))
1716     Ветка препроцессора — #if UE_PLAYER_INPUT_INCLUDE_DEBUG
1717       Вызывает UE::Input::FPlayerInputDebugging::BroadcastPlayerInputDelegateExecuted( this, { .InputComponent = IC, .ActionName = AB.AxisName.ToString(), .InputValue = FVector(AB.AxisValue, 0.0, 0.0), })
1727 Перебор — for (FInputAxisKeyBinding& AxisKeyBinding : IC->AxisKeyBindings)
1729   Если (!IsKeyConsumed(AxisKeyBinding.AxisKey))
1731     Если (!bGamePaused || AxisKeyBinding.bExecuteWhenPaused)
1733       Записывает в AxisKeyBinding.AxisValue значение GetKeyValue(AxisKeyBinding.AxisKey)
1735     Иначе
1737       Записывает в AxisKeyBinding.AxisValue значение 0.f
1740     Если (AxisKeyBinding.bConsumeInput)
1742       Вызывает KeysToConsume.AddUnique(AxisKeyBinding.AxisKey)
1745   Иначе
1745     Если (UE::Input::bClearAxisValueIfConsumed)
1747       Записывает в AxisKeyBinding.AxisValue значение 0.f
1750   Если (AxisKeyBinding.AxisDelegate.IsBound())
1752     Вызывает AxisDelegates.Emplace(FAxisDelegateDetails(AxisKeyBinding.AxisDelegate, AxisKeyBinding.AxisValue))
1753     Ветка препроцессора — #if UE_PLAYER_INPUT_INCLUDE_DEBUG
1754       Вызывает UE::Input::FPlayerInputDebugging::BroadcastPlayerInputDelegateExecuted( this, { .InputComponent = IC, .ListeningObject = AxisKeyBinding.AxisDelegate.GetUObject(), .ActionName = AxisKeyBinding.AxisKey.GetFName().ToString(), .InputValue = FVector(AxisKeyBinding.AxisValue, 0.0, 0.0), })
1765 Перебор — for (FInputVectorAxisBinding& VectorAxisBinding : IC->VectorAxisBindings)
1767   Если (!IsKeyConsumed(VectorAxisBinding.AxisKey))
1769     Если (!bGamePaused || VectorAxisBinding.bExecuteWhenPaused)
1771       Записывает в VectorAxisBinding.AxisValue значение GetProcessedVectorKeyValue(VectorAxisBinding.AxisKey)
1773     Иначе
1775       Записывает в VectorAxisBinding.AxisValue значение FVector::ZeroVector
1778     Если (VectorAxisBinding.bConsumeInput)
1780       Вызывает KeysToConsume.AddUnique(VectorAxisBinding.AxisKey)
1784   Если (VectorAxisBinding.AxisDelegate.IsBound())
1786     Вызывает VectorAxisDelegates.Emplace(FVectorAxisDelegateDetails(VectorAxisBinding.AxisDelegate, VectorAxisBinding.AxisValue))
1787     Ветка препроцессора — #if UE_PLAYER_INPUT_INCLUDE_DEBUG
1788       Вызывает UE::Input::FPlayerInputDebugging::BroadcastPlayerInputDelegateExecuted( this, { .InputComponent = IC, .ListeningObject = VectorAxisBinding.AxisDelegate.GetUObject(), .ActionName = VectorAxisBinding.AxisKey.GetFName().ToString(), .InputValue = VectorAxisBinding.AxisValue, })
1800 Объявляет — const bool bComponentBlocksInput = IC->bBlockInput;
1802 Если (!bComponentBlocksInput)
1805   Цикл — for (int32 KeyIndex = 0; KeyIndex < KeysToConsume.Num(); ++KeyIndex)
1807     Если (FKeyState* KeyState = KeyStateMap.Find(KeysToConsume[KeyIndex]))
1809       Записывает в KeyState->bConsumed значение true
1814 Вызывает KeysToConsume.Reset()
1815 Вызывает FoundChords.Reset()
1819 Если (!UE::Input::bMaintainLegacyDelegateExecutionOrder)
1822   Вызывает SortAndExecuteDelegates()
1825 Возвращает bComponentBlocksInput
```

<a id="sym-1359711"></a>

## UPlayerInput::EvaluateBlockedInputComponent

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 1828 · function

```
void UPlayerInput::EvaluateBlockedInputComponent(UInputComponent * InputComponent)
```

AST · строки 1828–1847

```
1830 Если (!InputComponent)
1832   Завершает вызов без значения
1835 Перебор — for (FInputAxisBinding& AxisBinding : InputComponent->AxisBindings)
1837   Записывает в AxisBinding.AxisValue значение 0.f
1839 Перебор — for (FInputAxisKeyBinding& AxisKeyBinding : InputComponent->AxisKeyBindings)
1841   Записывает в AxisKeyBinding.AxisValue значение 0.f
1843 Перебор — for (FInputVectorAxisBinding& VectorAxisBinding : InputComponent->VectorAxisBindings)
1845   Записывает в VectorAxisBinding.AxisValue значение FVector::ZeroVector
```

<a id="sym-1359712"></a>

## UPlayerInput::DiscardPlayerInput

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 1849 · function

```
void UPlayerInput::DiscardPlayerInput()
```

AST · строки 1849–1864

```
1852 Цикл — for (TMap<FKey, FKeyState>::TIterator It(KeyStateMap); It; ++It)
1854   Объявляет — FKeyState& KeyState = It.Value();
1855   Записывает в KeyState.RawValueAccumulator значение FVector(0.f,0.f,0.f)
1856   Записывает в KeyState.SampleCountAccumulator значение 0
1857   Записывает в KeyState.PairSampledAxes значение 0
1858   Цикл — for (uint8 EventIndex = 0; EventIndex < IE_MAX; ++EventIndex)
1860     Вызывает KeyState.EventAccumulator[EventIndex].Reset()
1863 Записывает в EventCount значение 0
```

<a id="sym-1359713"></a>

## UPlayerInput::FinishProcessingPlayerInput

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 1866 · function

```
void UPlayerInput::FinishProcessingPlayerInput()
```

AST · строки 1866–1875

```
1869 Цикл — for (TMap<FKey,FKeyState>::TIterator It(KeyStateMap); It; ++It)
1871   Объявляет — FKeyState& KeyState = It.Value();
1872   Записывает в KeyState.bDownPrevious значение KeyState.bDown
1873   Записывает в KeyState.bConsumed значение false
```

<a id="sym-1359714"></a>

## UPlayerInput::ClearSmoothing

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 1877 · function

```
void UPlayerInput::ClearSmoothing()
```

AST · строки 1877–1889

```
1879 Цикл — for ( int32 i=0; i<2; i++ )
1881   Записывает в ZeroTime[i] значение 0.f
1882   Записывает в SmoothedMouse[i] значение 0.f
1885 Объявляет — const UPlayerInput* DefaultPlayerInput = GetDefault<UPlayerInput>();
1887 Записывает в MouseSamplingTotal значение DefaultPlayerInput->MouseSamplingTotal
1888 Записывает в MouseSamples значение DefaultPlayerInput->MouseSamples
```

<a id="sym-1359715"></a>

## UPlayerInput::SmoothMouse

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 1892 · function

```
float UPlayerInput::SmoothMouse(float aMouse,uint8 & SampleCount,int32 Index)
```

AST · строки 1892–1979

```
1894 Вызывает check(Index >= 0)
1895 Вызывает check(Index < UE_ARRAY_COUNT(ZeroTime))
1897 Объявляет — UWorld* World = GetWorld();
1898 Если (World)
1900   Вызывает check(World->GetWorldSettings())
1901   Объявляет — const float EffectiveTimeDilation = World->GetWorldSettings()->GetEffectiveTimeDilation();
1902   Если (EffectiveTimeDilation != LastTimeDilation)
1904     Записывает в LastTimeDilation значение EffectiveTimeDilation
1905     Вызывает ClearSmoothing()
1909 Объявляет — const float DeltaTime = UE_REAL_TO_FLOAT(FApp::GetDeltaTime());
1911 Если (DeltaTime < 0.25f)
1913   Вызывает check(MouseSamples > 0)
1916   Объявляет — const float MouseSamplingTime = MouseSamplingTotal / MouseSamples;
1917   Вызывает check(MouseSamplingTime > 0.0f)
1919   Если (aMouse == 0)
1922     Обновляет ZeroTime[Index] операцией += с DeltaTime
1923     Если ( ZeroTime[Index] < MouseSamplingTime )
1926       Записывает в aMouse значение SmoothedMouse[Index] * DeltaTime/MouseSamplingTime
1928     Иначе
1930       Записывает в SmoothedMouse[Index] значение 0
1933   Иначе
1935     Записывает в ZeroTime[Index] значение 0
1936     Если (SmoothedMouse[Index] != 0)
1943       Объявляет — const uint8 NonZeroSampleCount = FMath::Max<uint8>(1, SampleCount);
1944       Вызывает ensureMsgf(SampleCount > 0, TEXT("The sample count was zero when smoothing the mouse. A value of 1 will be used in its place"))
1947       Если ( DeltaTime < MouseSamplingTime * (SampleCount + 1) )
1950         Записывает в aMouse значение aMouse * DeltaTime / (MouseSamplingTime * NonZeroSampleCount)
1952       Иначе
1956         Записывает в SampleCount значение (uint8)(DeltaTime / MouseSamplingTime)
1960     Если (SampleCount == 0)
1962       Записывает в SmoothedMouse[Index] значение 0
1964     Иначе
1966       Записывает в SmoothedMouse[Index] значение aMouse / SampleCount
1970 Иначе
1973   Вызывает ClearSmoothing()
1976 Записывает в SampleCount значение 0
1978 Возвращает aMouse
```

<a id="sym-1359716"></a>

## UPlayerInput::DisplayDebug

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 1981 · function

```
void UPlayerInput::DisplayDebug(class UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

AST · строки 1981–2109

```
1983 Если (Canvas)
1985   Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
1987   Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
1991     Если (const APlayerController* PlayerController = GetOuterAPlayerController())
1993       Вызывает DisplayDebugManager.SetDrawColor(FColor::Orange)
1994       Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("\t Player Controller Input Settings:  %s"), *GetNameSafe(PlayerController)))
1997       Объявляет — const bool bIsInputEnabled = PlayerController->InputEnabled();
1998       Вызывает DisplayDebugManager.SetDrawColor(bIsInputEnabled ? FColor::White : FColor::Red)
1999       Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("\t PlayerController bIsInputEnabled: %s"), bIsInputEnabled ? TEXT("True") : TEXT("False")))
2001       Вызывает DisplayDebugManager.SetDrawColor(FColor::White)
2002       Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("\t PlayerController Input Mode: %s"), *PlayerController->GetCurrentInputModeDebugString()))
2004       Объявляет — const ULocalPlayer* LP = GetOwningLocalPlayer();
2007       Если (LP && LP->ViewportClient)
2010         Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("\t ViewportClient MouseCaptureMode: %s"), *UEnum::GetValueAsString(TEXT("Engine.EMouseCaptureMode"), LP->ViewportClient->GetMouseCaptureMode())))
2011         Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("\t ViewportClient MouseLockMode: %s"), *UEnum::GetValueAsString(TEXT("Engine.EMouseLockMode"), LP->ViewportClient->GetMouseLockMode())))
2013         Объявляет — const bool bIsIgnoringInput = LP->ViewportClient->IgnoreInput();
2014         Вызывает DisplayDebugManager.SetDrawColor(bIsIgnoringInput ? FColor::Red : FColor::White)
2015         Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("\t ViewportClient bIsIgnoringInput: %s"), bIsIgnoringInput ? TEXT("True") : TEXT("False")))
2017         Объявляет — const bool bIsUsingMouseForTouch = LP->ViewportClient->GetUseMouseForTouch();
2018         Вызывает DisplayDebugManager.SetDrawColor(bIsUsingMouseForTouch ? FColor::Green : FColor::White)
2019         Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("\t ViewportClient bIsUsingMouseForTouch: %s"), bIsUsingMouseForTouch ? TEXT("True") : TEXT("False")))
2024   Вызывает DisplayDebugManager.SetDrawColor(FColor::Red)
2025   Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("INPUT %s"), *GetName()))
2027   Объявляет — UWorld* World = GetWorld();
2028   Вызывает check(World)
2029   Объявляет — const float WorldRealTimeSeconds = World->GetRealTimeSeconds();
2030   Цикл — for (TMap<FKey,FKeyState>::TIterator It(KeyStateMap); It; ++It)
2032     Объявляет — FKeyState const* const KeyState = &It.Value();
2033     Объявляет — FKey const Key = It.Key();
2035     Объявляет — auto GetKeyStateString = [Key, KeyState]() -> FString { if (Key.IsAxis3D()) { return FString::Printf(TEXT(" %s: X: %.2f Y: %.2f Z: %.2f (raw X: %.2f Y: %.2f Z: %.2f)"), *(Key.GetDisplayName().ToString()), KeyState->Value.X, KeyState->Value.Y, KeyState->Value.Z, KeyState->RawValue.X, KeyState->RawValue.Y, KeyState->RawValue.Z); } else if (Key.IsAxis2D()) { return FString::Printf(TEXT(" %s: X: %.2f Y: %.2f (raw X: %.2f Y: %.2f)"), *(Key.GetDisplayName().ToString()), KeyState->Value.X, KeyState->Value.Y, KeyState->RawValue.X, KeyState->RawValue.Y); } return FString::Printf(TEXT(" %s: %.2f (raw %.2f)"), *(Key.GetDisplayName().ToString()), KeyState->Value.X, KeyState->RawValue.X); };
2054     Объявляет — FString Str = GetKeyStateString();
2056     Если ( KeyState->bDown || (KeyState->Value.X != 0.f) )
2058       Если (!Key.IsAxis1D())
2060         Обновляет Str операцией += с FString::Printf(TEXT(" time: %.2f"), WorldRealTimeSeconds - KeyState->LastUpDownTransitionTime)
2062       Вызывает DisplayDebugManager.SetDrawColor(FColor(180, 255, 180))
2063       Вызывает DisplayDebugManager.DrawString(Str)
2065     Иначе
2067       Вызывает DisplayDebugManager.SetDrawColor(FColor(180, 180, 180))
2068       Вызывает DisplayDebugManager.DrawString(Str)
2072   Объявляет — float const DetectedMouseSampleHz = MouseSamples / MouseSamplingTotal;
2074   Вызывает DisplayDebugManager.SetDrawColor(FColor::White)
2075   Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("MouseSampleRate: %.2f"), DetectedMouseSampleHz))
2076   Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("MouseX ZeroTime: %.2f, Smoothed: %.2f"), ZeroTime[0], SmoothedMouse[0]))
2077   Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("MouseY ZeroTime: %.2f, Smoothed: %.2f"), ZeroTime[1], SmoothedMouse[1]))
2079   Если ( (ZeroTime[0] > 2.f && ZeroTime[1] > 2.f) && GetDefault<UInputSettings>()->bEnableMouseSmoothing )
2082     Записывает в DebugSmoothedMouseX значение DebugUnSmoothedMouseX = Canvas->SizeX * 0.5f
2083     Записывает в DebugSmoothedMouseY значение DebugUnSmoothedMouseY = Canvas->SizeY * 0.5f
2085   Иначе
2087     Объявляет — float const CenterX = Canvas->SizeX * 0.5f;
2088     Объявляет — float const CenterY = Canvas->SizeY * 0.5f;
2090     Объявляет — static const float DEBUGSMOOTHMOUSE_REGIONSIZE = 700;
2093     Записывает в DebugSmoothedMouseX значение FMath::Clamp(DebugSmoothedMouseX, CenterX-DEBUGSMOOTHMOUSE_REGIONSIZE, CenterX+DEBUGSMOOTHMOUSE_REGIONSIZE)
2094     Записывает в DebugSmoothedMouseY значение FMath::Clamp(DebugSmoothedMouseY, CenterY-DEBUGSMOOTHMOUSE_REGIONSIZE, CenterY+DEBUGSMOOTHMOUSE_REGIONSIZE)
2095     Записывает в DebugUnSmoothedMouseX значение FMath::Clamp(DebugUnSmoothedMouseX, CenterX-DEBUGSMOOTHMOUSE_REGIONSIZE, CenterX+DEBUGSMOOTHMOUSE_REGIONSIZE)
2096     Записывает в DebugUnSmoothedMouseY значение FMath::Clamp(DebugUnSmoothedMouseY, CenterY-DEBUGSMOOTHMOUSE_REGIONSIZE, CenterY+DEBUGSMOOTHMOUSE_REGIONSIZE)
2100   Объявляет — FCanvasTileItem TileItem( FVector2D(DebugSmoothedMouseX, DebugSmoothedMouseY), GWhiteTexture, FVector2D(8.0f,8.0f), FLinearColor::Yellow );
2101   Вызывает Canvas->DrawItem( TileItem )
2104   Вызывает TileItem.SetColor( FLinearColor::White )
2105   Записывает в TileItem.Size значение FVector2D( 5.0f, 5.0f )
2106   Записывает в TileItem.Position значение FVector2D(DebugUnSmoothedMouseX, DebugUnSmoothedMouseY)
2107   Вызывает Canvas->DrawItem( TileItem )
```

<a id="sym-1359717"></a>

## UPlayerInput::DisplayDebug::__anonf8a9f7740402

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2036 · function

```
FString UPlayerInput::DisplayDebug::__anonf8a9f7740402()
```

Лямбда AST · строки 2036–2050

```
2035 Захват лямбды — [Key, KeyState]
2037 Если (Key.IsAxis3D())
2039   Возвращает FString::Printf(TEXT(" %s: X: %.2f Y: %.2f Z: %.2f (raw X: %.2f Y: %.2f Z: %.2f)"), *(Key.GetDisplayName().ToString()), KeyState->Value.X, KeyState->Value.Y, KeyState->Value.Z, KeyState->RawValue.X, KeyState->RawValue.Y, KeyState->RawValue.Z)
2043 Иначе
2043   Если (Key.IsAxis2D())
2045     Возвращает FString::Printf(TEXT(" %s: X: %.2f Y: %.2f (raw X: %.2f Y: %.2f)"), *(Key.GetDisplayName().ToString()), KeyState->Value.X, KeyState->Value.Y, KeyState->RawValue.X, KeyState->RawValue.Y)
2049 Возвращает FString::Printf(TEXT(" %s: %.2f (raw %.2f)"), *(Key.GetDisplayName().ToString()), KeyState->Value.X, KeyState->RawValue.X)
```

<a id="sym-1359718"></a>

## UPlayerInput::WasJustPressed

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2111 · function

```
bool UPlayerInput::WasJustPressed(FKey InKey) const
```

AST · строки 2111–2130

```
2113 Если (InKey == EKeys::AnyKey)
2116   Перебор — for (const TPair<FKey, FKeyState>& KeyStatePair : KeyStateMap)
2118     Если (!KeyStatePair.Key.IsAnalog() && KeyStatePair.Value.EventCounts[IE_Pressed].Num() > 0)
2120       Возвращает true
2124 Иначе
2124   Если (FKeyState const* const KeyState = KeyStateMap.Find(InKey))
2126     Возвращает (KeyState->EventCounts[IE_Pressed].Num() > 0)
2129 Возвращает false
```

<a id="sym-1359719"></a>

## UPlayerInput::WasJustReleased

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2133 · function

```
bool UPlayerInput::WasJustReleased(FKey InKey) const
```

AST · строки 2133–2152

```
2135 Если (InKey == EKeys::AnyKey)
2138   Перебор — for (const TPair<FKey, FKeyState>& KeyStatePair : KeyStateMap)
2140     Если (!KeyStatePair.Key.IsAnalog() && KeyStatePair.Value.EventCounts[IE_Released].Num() > 0)
2142       Возвращает true
2146 Иначе
2146   Если (FKeyState const* const KeyState = KeyStateMap.Find(InKey))
2148     Возвращает (KeyState->EventCounts[IE_Released].Num() > 0)
2151 Возвращает false
```

<a id="sym-1359720"></a>

## UPlayerInput::GetTimeDown

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2154 · function

```
float UPlayerInput::GetTimeDown(FKey InKey) const
```

AST · строки 2154–2169

```
2156 Вызывает UE_CLOGF(InKey == EKeys::AnyKey, LogInput, Warning, "GetTimeDown cannot return a meaningful result for AnyKey")
2157 Объявляет — UWorld* World = GetWorld();
2158 Объявляет — float DownTime = 0.f;
2159 Если ( World )
2161   Объявляет — FKeyState const* const KeyState = KeyStateMap.Find(InKey);
2162   Если (KeyState && KeyState->bDown)
2164     Записывает в DownTime значение (World->GetRealTimeSeconds() - KeyState->LastUpDownTransitionTime)
2168 Возвращает DownTime
```

<a id="sym-1359721"></a>

## UPlayerInput::IsKeyConsumed

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2171 · function

```
bool UPlayerInput::IsKeyConsumed(FKey InKey,const FKeyState * KeyState) const
```

AST · строки 2171–2197

```
2173 Если (InKey == EKeys::AnyKey)
2176   Перебор — for (const TPair<FKey, FKeyState>& KeyStatePair : KeyStateMap)
2178     Если (KeyStatePair.Value.bConsumed)
2180       Возвращает true
2184 Иначе
2186   Если (KeyState == nullptr)
2188     Записывает в KeyState значение KeyStateMap.Find(InKey)
2190   Если (KeyState)
2192     Возвращает KeyState->bConsumed
2196 Возвращает false
```

<a id="sym-1359722"></a>

## UPlayerInput::GetKeyValue

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2199 · function

```
float UPlayerInput::GetKeyValue(FKey InKey) const
```

AST · строки 2199–2204

```
2201 Вызывает UE_CLOGF(InKey == EKeys::AnyKey, LogInput, Warning, "GetKeyValue cannot return a meaningful result for AnyKey")
2202 Объявляет — FKeyState const* const KeyState = KeyStateMap.Find(InKey);
2203 Возвращает KeyState ? KeyState->Value.X : 0.f
```

<a id="sym-1359723"></a>

## UPlayerInput::GetRawKeyValue

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2206 · function

```
float UPlayerInput::GetRawKeyValue(FKey InKey) const
```

AST · строки 2206–2211

```
2208 Вызывает UE_CLOGF(InKey == EKeys::AnyKey, LogInput, Warning, "GetRawKeyValue cannot return a meaningful result for AnyKey")
2209 Объявляет — FKeyState const* const KeyState = KeyStateMap.Find(InKey);
2210 Возвращает KeyState ? KeyState->RawValue.X : 0.f
```

<a id="sym-1359724"></a>

## UPlayerInput::GetProcessedVectorKeyValue

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2213 · function

```
FVector UPlayerInput::GetProcessedVectorKeyValue(FKey InKey) const
```

AST · строки 2213–2218

```
2215 Вызывает UE_CLOGF(InKey == EKeys::AnyKey, LogInput, Warning, "GetProcessedVectorKeyValue cannot return a meaningful result for AnyKey")
2216 Объявляет — FKeyState const* const KeyState = KeyStateMap.Find(InKey);
2217 Возвращает KeyState ? KeyState->Value : FVector(0, 0, 0)
```

<a id="sym-1359725"></a>

## UPlayerInput::GetRawVectorKeyValue

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2220 · function

```
FVector UPlayerInput::GetRawVectorKeyValue(FKey InKey) const
```

AST · строки 2220–2225

```
2222 Вызывает UE_CLOGF(InKey == EKeys::AnyKey, LogInput, Warning, "GetRawVectorKeyValue cannot return a meaningful result for AnyKey")
2223 Объявляет — FKeyState const* const KeyState = KeyStateMap.Find(InKey);
2224 Возвращает KeyState ? KeyState->RawValue : FVector(0, 0, 0)
```

<a id="sym-1359726"></a>

## UPlayerInput::IsPressed

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2227 · function

```
bool UPlayerInput::IsPressed(FKey InKey) const
```

AST · строки 2227–2246

```
2229 Если (InKey == EKeys::AnyKey)
2232   Перебор — for (const TPair<FKey, FKeyState>& KeyStatePair : KeyStateMap)
2234     Если (KeyStatePair.Key.IsDigital() && KeyStatePair.Value.bDown)
2236       Возвращает true
2240 Иначе
2240   Если (FKeyState const* const KeyState = KeyStateMap.Find(InKey))
2242     Возвращает KeyState->bDown
2245 Возвращает false
```

<a id="sym-1359727"></a>

## UPlayerInput::MassageVectorAxisInput

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2248 · function

```
FVector UPlayerInput::MassageVectorAxisInput(FKey Key,FVector RawValue)
```

AST · строки 2248–2303

```
2250 Объявляет — FVector NewVal = RawValue;
2252 Вызывает ConditionalInitAxisProperties()
2256 Объявляет — FInputAxisProperties const* const AxisProps = AxisProperties.Find(Key);
2257 Если (AxisProps)
2260   Если (AxisProps->DeadZone > 0.f)
2262     Объявляет — auto DeadZoneLambda = [AxisProps](const float AxisVal) { // We need to translate and scale the input to the +/- 1 range after removing the dead zone. if (AxisVal > 0) { return FMath::Max(0.f, AxisVal - AxisProps->DeadZone) / (1.f - AxisProps->DeadZone); } else { return -FMath::Max(0.f, -AxisVal - AxisProps->DeadZone) / (1.f - AxisProps->DeadZone); } };
2275     Записывает в NewVal.X значение DeadZoneLambda(NewVal.X)
2276     Записывает в NewVal.Y значение DeadZoneLambda(NewVal.Y)
2277     Записывает в NewVal.Z значение DeadZoneLambda(NewVal.Z)
2281   Если (AxisProps->Exponent != 1.f)
2283     Объявляет — auto ExponentLambda = [AxisProps](const float AxisVal) { return FMath::Sign(AxisVal) * FMath::Pow(FMath::Abs(AxisVal), AxisProps->Exponent); };
2288     Записывает в NewVal.X значение ExponentLambda(NewVal.X)
2289     Записывает в NewVal.Y значение ExponentLambda(NewVal.Y)
2290     Записывает в NewVal.Z значение ExponentLambda(NewVal.Z)
2294   Обновляет NewVal операцией *= с AxisProps->Sensitivity
2296   Если (AxisProps->bInvert)
2298     Обновляет NewVal операцией *= с -1.f
2302 Возвращает NewVal
```

<a id="sym-1359728"></a>

## UPlayerInput::MassageVectorAxisInput::__anonf8a9f7740502

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2263 · function

```
UPlayerInput::MassageVectorAxisInput::__anonf8a9f7740502(const float AxisVal)
```

Лямбда AST · строки 2263–2273

```
2262 Захват лямбды — [AxisProps]
2265 Если (AxisVal > 0)
2267   Возвращает FMath::Max(0.f, AxisVal - AxisProps->DeadZone) / (1.f - AxisProps->DeadZone)
2269 Иначе
2271   Возвращает -FMath::Max(0.f, -AxisVal - AxisProps->DeadZone) / (1.f - AxisProps->DeadZone)
```

<a id="sym-1359729"></a>

## UPlayerInput::MassageVectorAxisInput::__anonf8a9f7740602

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2284 · function

```
UPlayerInput::MassageVectorAxisInput::__anonf8a9f7740602(const float AxisVal)
```

Лямбда AST · строки 2284–2286

```
2283 Захват лямбды — [AxisProps]
2285 Возвращает FMath::Sign(AxisVal) * FMath::Pow(FMath::Abs(AxisVal), AxisProps->Exponent)
```

<a id="sym-1359730"></a>

## UPlayerInput::MassageAxisInput

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2305 · function

```
float UPlayerInput::MassageAxisInput(FKey Key,float RawValue)
```

AST · строки 2305–2387

```
2307 Объявляет — float NewVal = RawValue;
2309 Вызывает ConditionalInitAxisProperties()
2313 Объявляет — FInputAxisProperties const* const AxisProps = AxisProperties.Find(Key);
2314 Если (AxisProps)
2317   Если (AxisProps->DeadZone > 0.f)
2320     Если ( NewVal > 0 )
2322       Записывает в NewVal значение FMath::Max( 0.f, NewVal - AxisProps->DeadZone ) / (1.f - AxisProps->DeadZone)
2324     Иначе
2326       Записывает в NewVal значение -FMath::Max( 0.f, -NewVal - AxisProps->DeadZone ) / (1.f - AxisProps->DeadZone)
2331   Если (AxisProps->Exponent != 1.f)
2333     Записывает в NewVal значение FMath::Sign(NewVal) * FMath::Pow(FMath::Abs(NewVal), AxisProps->Exponent)
2337   Обновляет NewVal операцией *= с AxisProps->Sensitivity
2339   Если (AxisProps->bInvert)
2341     Обновляет NewVal операцией *= с -1.f
2346 Если ( (Key == EKeys::MouseX) || (Key == EKeys::MouseY) )
2348   Объявляет — const UInputSettings* DefaultInputSettings = GetDefault<UInputSettings>();
2351   Объявляет — APlayerController const* const PlayerController = GetOuterAPlayerController();
2352   Объявляет — float const FOVScale = (DefaultInputSettings->bEnableFOVScaling && PlayerController && PlayerController->PlayerCameraManager) ? (DefaultInputSettings->FOVScale*PlayerController->PlayerCameraManager->GetFOVAngle()) : 1.0f;
2353   Обновляет NewVal операцией *= с FOVScale
2356   Если (Key == EKeys::MouseX)
2358     Обновляет DebugUnSmoothedMouseX операцией += с NewVal * DebugSmoothedMouseSensitivity
2360   Иначе
2362     Обновляет DebugUnSmoothedMouseY операцией += с -NewVal * DebugSmoothedMouseSensitivity
2366   Если (DefaultInputSettings->bEnableMouseSmoothing)
2368     Объявляет — FKeyState* const KeyState = KeyStateMap.Find(Key);
2369     Если (KeyState)
2371       Записывает в NewVal значение SmoothMouse( NewVal, KeyState->SampleCountAccumulator, (Key == EKeys::MouseX ? 0 : 1) )
2376   Если (Key == EKeys::MouseX)
2378     Обновляет DebugSmoothedMouseX операцией += с NewVal * DebugSmoothedMouseSensitivity
2380   Иначе
2382     Обновляет DebugSmoothedMouseY операцией += с -NewVal * DebugSmoothedMouseSensitivity
2386 Возвращает NewVal
```

<a id="sym-1359731"></a>

## UPlayerInput::Tick

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2389 · function

```
void UPlayerInput::Tick(float DeltaTime)
```

AST · строки 2389–2402

```
2391 Вызывает ConditionalInitAxisProperties()
2393 Если (GetDefault<UInputSettings>()->bEnableGestureRecognizer)
2396   Если (!FGenericPlatformApplicationMisc::AreNativeGesturesEnabled())
2398     Вызывает SCOPE_CYCLE_COUNTER(STAT_PC_GestureRecognition)
2399     Вызывает GestureRecognizer.DetectGestures(TouchStates, this, DeltaTime)
```

<a id="sym-1359732"></a>

## UPlayerInput::ConsumeKey

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2404 · function

```
void UPlayerInput::ConsumeKey(FKey Key)
```

AST · строки 2404–2408

```
2406 Объявляет — FKeyState& KeyState = KeyStateMap.FindOrAdd(Key);
2407 Записывает в KeyState.bConsumed значение true
```

<a id="sym-1359733"></a>

## UPlayerInput::KeyEventOccurred

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2410 · function

```
bool UPlayerInput::KeyEventOccurred(FKey Key,EInputEvent Event,TArray<uint32> & InEventIndices,const FKeyState * KeyState) const
```

AST · строки 2410–2423

```
2412 Если (KeyState == nullptr)
2414   Записывает в KeyState значение KeyStateMap.Find(Key)
2416 Если (KeyState && KeyState->EventCounts[Event].Num() > 0)
2418   Записывает в InEventIndices значение KeyState->EventCounts[Event]
2419   Возвращает true
2422 Возвращает false
```

<a id="sym-1359734"></a>

## UPlayerInput::IsAltPressed

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2425 · function

```
bool UPlayerInput::IsAltPressed() const
```

AST · строки 2425–2428

```
2427 Возвращает IsPressed(EKeys::LeftAlt) || IsPressed(EKeys::RightAlt)
```

<a id="sym-1359735"></a>

## UPlayerInput::IsCtrlPressed

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2430 · function

```
bool UPlayerInput::IsCtrlPressed() const
```

AST · строки 2430–2437

```
2432 Ветка препроцессора — #if PLATFORM_MAC
2433   Возвращает IsPressed(EKeys::LeftCommand) || IsPressed(EKeys::RightCommand)
2434   Ветка препроцессора — #else
2435     Возвращает IsPressed(EKeys::LeftControl) || IsPressed(EKeys::RightControl)
```

<a id="sym-1359736"></a>

## UPlayerInput::IsShiftPressed

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2439 · function

```
bool UPlayerInput::IsShiftPressed() const
```

AST · строки 2439–2442

```
2441 Возвращает IsPressed(EKeys::LeftShift) || IsPressed(EKeys::RightShift)
```

<a id="sym-1359737"></a>

## UPlayerInput::IsCmdPressed

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2444 · function

```
bool UPlayerInput::IsCmdPressed() const
```

AST · строки 2444–2451

```
2446 Ветка препроцессора — #if PLATFORM_MAC
2447   Возвращает IsPressed(EKeys::LeftControl) || IsPressed(EKeys::RightControl)
2448   Ветка препроцессора — #else
2449     Возвращает IsPressed(EKeys::LeftCommand) || IsPressed(EKeys::RightCommand)
```

<a id="sym-1359738"></a>

## UPlayerInput::ConditionalInitAxisProperties

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2453 · function

```
void UPlayerInput::ConditionalInitAxisProperties()
```

AST · строки 2453–2468

```
2456 Если ( AxisProperties.Num() == 0 )
2459   Перебор — for (const FInputAxisConfigEntry& AxisConfigEntry : AxisConfig)
2461     Объявляет — const FKey AxisKey = AxisConfigEntry.AxisKeyName;
2462     Если (AxisKey.IsValid())
2464       Вызывает AxisProperties.Add(AxisKey, AxisConfigEntry.AxisProperties)
```

<a id="sym-1359739"></a>

## UPlayerInput::IsKeyHandledByAction

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2470 · function

```
bool UPlayerInput::IsKeyHandledByAction(FKey Key) const
```

AST · строки 2470–2485

```
2472 Перебор — for (const FInputActionKeyMapping& Mapping : ActionMappings)
2474   Если ( (Mapping.Key == Key || Mapping.Key == EKeys::AnyKey) && (Mapping.bAlt == false || IsAltPressed()) && (Mapping.bCtrl == false || IsCtrlPressed()) && (Mapping.bShift == false || IsShiftPressed()) && (Mapping.bCmd == false || IsCmdPressed()) )
2480     Возвращает true
2484 Возвращает false
```

<a id="sym-1359740"></a>

## UPlayerInput::GetActionsBoundToKey

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2487 · function

```
void UPlayerInput::GetActionsBoundToKey(UInputComponent * InputComponent,FKey Key,TArray<TSharedPtr<FInputActionBinding>> & Actions)
```

AST · строки 2487–2491

```
2489 Вызывает InputComponent->ConditionalBuildKeyMap(this)
2490 Вызывает FGetActionsBoundToKey::Get(InputComponent, this, Key, Actions)
```

<a id="sym-1359741"></a>

## UPlayerInput::GetKeysForAction

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2493 · function

```
const TArray<FInputActionKeyMapping> & UPlayerInput::GetKeysForAction(const FName ActionName) const
```

Границы Ctags · строки 2493–2504

```
2495 Вызывает ConditionalBuildKeyMappings()
2497 Объявляет — const FActionKeyDetails* KeyDetails = ActionKeyMap.Find(ActionName);
2498 Если (KeyDetails)
2500   Возвращает KeyDetails->Actions
2503 Возвращает UPlayerInput::NoKeyMappings
```

<a id="sym-1359742"></a>

## UPlayerInput::GetKeysForAxis

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2506 · function

```
const TArray<FInputAxisKeyMapping> & UPlayerInput::GetKeysForAxis(const FName AxisName) const
```

Границы Ctags · строки 2506–2517

```
2508 Вызывает ConditionalBuildKeyMappings()
2510 Объявляет — const FAxisKeyDetails* KeyDetails = AxisKeyMap.Find(AxisName);
2511 Если (KeyDetails)
2513   Возвращает KeyDetails->KeyMappings
2516 Возвращает UPlayerInput::NoAxisMappings
```

<a id="sym-1359743"></a>

## UPlayerInput::ExecInputCommands

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2520 · function

```
bool UPlayerInput::ExecInputCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2520–2559

```
2522 Объявляет — bool bResult = false;
2524 Объявляет — int32 CmdLen = FCString::Strlen(Cmd);
2525 Объявляет — TCHAR* Line = (TCHAR*)FMemory::Malloc(sizeof(TCHAR)*(CmdLen+1));
2527 Цикл с условием — while( FParse::Line( &Cmd, Line, CmdLen+1) ) // The FParse::Line function expects the full array size, including the NULL character.
2529   Объявляет — const TCHAR* Str = Line;
2530   Если (CurrentEvent == IE_Pressed || (CurrentEvent == IE_Released && FParse::Command(&Str,TEXT("OnRelease"))))
2532     Объявляет — APlayerController* Actor = Cast<APlayerController>(GetOuter());
2533     Объявляет — UPlayer* Player = Actor ? ToRawPtr(Actor->Player) : NULL;
2534     Если (ProcessConsoleExec(Str,Ar,this))
2536       Записывает в bResult значение true
2537       Переходит к следующей итерации — continue;
2539     Иначе
2539       Если (Actor && Exec(Actor->GetWorld(), Str,Ar))
2541         Записывает в bResult значение true
2542         Переходит к следующей итерации — continue;
2544       Иначе
2544         Если (Player && Player->Exec( Actor->GetWorld(), Str,Ar))
2546           Записывает в bResult значение true
2547           Переходит к следующей итерации — continue;
2550   Иначе
2552     Обновляет bResult операцией |= с Exec(InWorld, Str,Ar)
2556 Вызывает FMemory::Free(Line)
2558 Возвращает bResult
```

<a id="sym-1359744"></a>

## UPlayerInput::Exec

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2561 · function

```
bool UPlayerInput::Exec(UWorld * InWorld,const TCHAR * Str,FOutputDevice & Ar)
```

AST · строки 2561–2601

```
2563 Объявляет — TCHAR Temp[256];
2565 Если ( FParse::Command( &Str, TEXT("KEYBINDING") ) && FParse::Token( Str, Temp, UE_ARRAY_COUNT(Temp), 0 ) )
2567   Объявляет — FKey const Key(Temp);
2568   Если (Key.IsValid())
2570     Цикл — for(uint32 BindIndex = 0;BindIndex < (uint32)DebugExecBindings.Num();BindIndex++)
2572       Если (DebugExecBindings[BindIndex].Key == Key)
2574         Вызывает Ar.Logf(TEXT("%s"),*DebugExecBindings[BindIndex].Command)
2575         Выходит из ближайшего цикла или switch — break;
2580   Возвращает 1
2582 Иначе
2582   Если ( !bExecutingBindCommand && FParse::Token( Str, Temp, UE_ARRAY_COUNT(Temp), 0 ) )
2584     Объявляет — FKey const Key(Temp);
2585     Если (Key.IsValid())
2587       Цикл — for(int32 BindIndex = DebugExecBindings.Num() - 1; BindIndex >= 0; BindIndex--)
2589         Если (DebugExecBindings[BindIndex].Key == Key)
2591           Записывает в bExecutingBindCommand значение true
2592           Объявляет — bool bResult = ExecInputCommands(GetWorld(), *DebugExecBindings[BindIndex].Command,Ar);
2593           Записывает в bExecutingBindCommand значение false
2594           Возвращает bResult
2600 Возвращает 0
```

<a id="sym-1359745"></a>

## UPlayerInput::GetBind

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2603 · function

```
FString UPlayerInput::GetBind(FKey Key)
```

AST · строки 2603–2631

```
2605 Объявляет — static bool bDebugExecBindingsAllowed = !FParse::Param( FCommandLine::Get(), TEXT("NoDebugExecBindings") );
2607 Если ( bDebugExecBindingsAllowed )
2609   Объявляет — const bool bControlPressed = IsCtrlPressed();
2610   Объявляет — const bool bShiftPressed = IsShiftPressed();
2611   Объявляет — const bool bAltPressed = IsAltPressed();
2612   Объявляет — const bool bCmdPressed = IsCmdPressed();
2614   Цикл — for ( int32 BindIndex = DebugExecBindings.Num() - 1; BindIndex >= 0; BindIndex-- )
2616     Объявляет — const FKeyBind& Bind = DebugExecBindings[BindIndex];
2617     Если ( Bind.Key == Key && !Bind.bDisabled )
2621       Если ((!Bind.Control || bControlPressed) && (!Bind.Shift || bShiftPressed) && (!Bind.Alt || bAltPressed) && (!Bind.Cmd || bCmdPressed) && (!Bind.bIgnoreCtrl || !bControlPressed) && (!Bind.bIgnoreShift || !bShiftPressed) && (!Bind.bIgnoreAlt || !bAltPressed) && (!Bind.bIgnoreCmd || !bCmdPressed))
2624         Возвращает DebugExecBindings[BindIndex].Command
2630 Возвращает TEXT("")
```

<a id="sym-1359746"></a>

## UPlayerInput::GetExecBind

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2633 · function

```
FKeyBind UPlayerInput::GetExecBind(FString const & ExecCommand)
```

AST · строки 2633–2645

```
2635 Объявляет — FKeyBind Binding;
2636 Цикл — for( auto InputBindingIt = DebugExecBindings.CreateConstIterator(); InputBindingIt; ++InputBindingIt )
2638   Если (InputBindingIt->Command == ExecCommand)
2640     Записывает в Binding значение *InputBindingIt
2641     Выходит из ближайшего цикла или switch — break;
2644 Возвращает Binding
```

<a id="sym-1359747"></a>

## UPlayerInput::SetBind

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2648 · function

```
void UPlayerInput::SetBind(FName BindName,const FString & Command)
```

AST · строки 2648–2712

```
2650 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2653   Объявляет — TArray<FString> Tokens;
2654   Вызывает BindName.ToString().ParseIntoArray(Tokens, TEXT("+"), true)
2656   Объявляет — FKey BindKey;
2657   Объявляет — FKeyBind NewBind;
2658   Перебор — for (const FString& Token : Tokens)
2660     Если (Token.Equals(TEXT("ctrl"), ESearchCase::IgnoreCase) || Token.Equals(TEXT("control"), ESearchCase::IgnoreCase))
2663       Записывает в NewBind.Control значение true
2665     Иначе
2665       Если (Token.Equals(TEXT("alt"), ESearchCase::IgnoreCase))
2667         Записывает в NewBind.Alt значение true
2669       Иначе
2669         Если (Token.Equals(TEXT("shift"), ESearchCase::IgnoreCase))
2671           Записывает в NewBind.Shift значение true
2673         Иначе
2673           Если (Token.Equals(TEXT("cmd"), ESearchCase::IgnoreCase))
2675             Записывает в NewBind.Cmd значение true
2677           Иначе
2677             Если (Token.Len() > 0)
2679               Записывает в BindKey значение FKey(FName(Token))
2682   Если (BindKey.IsValid())
2684     Объявляет — FString CommandMod = Command;
2685     Если ( CommandMod.Left(1) == TEXT("\"") && CommandMod.Right(1) == ("\"") )
2687       Вызывает CommandMod.MidInline(1, CommandMod.Len() - 2, EAllowShrinking::No)
2690     Цикл — for(int32 BindIndex = DebugExecBindings.Num()-1;BindIndex >= 0;BindIndex--)
2693       Объявляет — const FKeyBind& ExistingBinding = DebugExecBindings[BindIndex];
2694       Если (ExistingBinding.Key == BindKey && ExistingBinding.Alt == NewBind.Alt && ExistingBinding.Cmd == NewBind.Cmd && ExistingBinding.Shift == NewBind.Shift && ExistingBinding.Control == NewBind.Control)
2700         Записывает в DebugExecBindings[BindIndex].Command значение CommandMod
2701         Вызывает SaveConfig()
2702         Завершает вызов без значения
2706     Записывает в NewBind.Key значение BindKey
2707     Записывает в NewBind.Command значение CommandMod
2708     Вызывает DebugExecBindings.Add(NewBind)
2709     Вызывает SaveConfig()
```

<a id="sym-1359748"></a>

## UPlayerInput::GetWorld

Source/Runtime/Engine/Private/UserInterface/PlayerInput.cpp, строка 2714 · function

```
class:UWorld * UPlayerInput::GetWorld() const
```

AST · строки 2714–2722

```
2716 Если (APlayerController* PC = GetOuterAPlayerController())
2718   Возвращает PC->GetWorld()
2721 Возвращает Super::GetWorld()
```

<a id="sym-1359749"></a>

## UE::Input::FPlayerInputDebugging::BroadcastPlayerInputDelegateExecuted

Source/Runtime/Engine/Private/UserInterface/PlayerInputDebugging.cpp, строка 15 · function

```
void UE::Input::FPlayerInputDebugging::BroadcastPlayerInputDelegateExecuted(const UPlayerInput * PlayerInput,const FPlayerInputDebuggingArgs & EventData)
```

AST · строки 15–21

```
17 Если (OnPlayerInputEventExecuted.IsBound())
19   Вызывает OnPlayerInputEventExecuted.Broadcast(PlayerInput, EventData)
```

<a id="sym-1359750"></a>

## UE::Input::FPlayerInputDebugging::BroadcastPlayerInputFlushed

Source/Runtime/Engine/Private/UserInterface/PlayerInputDebugging.cpp, строка 23 · function

```
void UE::Input::FPlayerInputDebugging::BroadcastPlayerInputFlushed(const UPlayerInput * PlayerInput)
```

AST · строки 23–29

```
25 Если (OnPlayerInputFlushed.IsBound())
27   Вызывает OnPlayerInputFlushed.Broadcast(PlayerInput)
```

<a id="sym-1359751"></a>

## FRTInfo::Parse

Source/Runtime/Engine/Private/UserInterface/VisualizeRT.cpp, строка 41 · function

```
bool FRTInfo::Parse(const FString & In)
```

AST · строки 41–107

```
43 Объявляет — FString Text = In;
44 Записывает в Depth значение TEXT("-")
45 Записывает в Type значение TEXT("-")
48 Если ( !Text.IsEmpty() && Text.Split(TEXT(" "), &Dimensions, &Text, ESearchCase::CaseSensitive))
50   Вызывает Dimensions.MidInline(1, MAX_int32, EAllowShrinking::No)
51   Если (Dimensions.StartsWith(TEXT("Cube")))
53     Если (!Text.Split(TEXT(" "), &Width, &Text, ESearchCase::CaseSensitive))
55       Возвращает false
58     Записывает в Height значение Width
60   Иначе
62     Если (Text.Split(TEXT("x"), &Width, &Text))
64       Если (Dimensions.Find(TEXT("3")) == 0)
66         Если (!Text.Split(TEXT("x"), &Height, &Text))
68           Возвращает false
71         Если (!Text.Split(TEXT(" "), &Depth, &Text, ESearchCase::CaseSensitive))
73           Возвращает false
76       Иначе
78         Если (!Text.Split(TEXT(" "), &Height, &Text, ESearchCase::CaseSensitive))
80           Возвращает false
87   Если (Text.Split(TEXT(") "), &Format, &Text, ESearchCase::CaseSensitive))
89     Если (Text.Split(TEXT(" "), &Number, &Text, ESearchCase::CaseSensitive))
91       Если (Text.Split(TEXT(" "), &Name, &Size, ESearchCase::CaseSensitive))
94         Объявляет — int32 Found = Format.Find(TEXT(" "), ESearchCase::CaseSensitive);
95         Если (Found > 0)
97           Записывает в Type значение Format.Mid(Found + 1)
98           Вызывает Format.MidInline(0, Found, EAllowShrinking::No)
100         Возвращает true
106 Возвращает false
```

<a id="sym-1359752"></a>

## FReferenceToRenderer::FReferenceToRenderer

Source/Runtime/Engine/Private/UserInterface/VisualizeRT.cpp, строка 113 · function

```
FReferenceToRenderer::FReferenceToRenderer()
```

AST · строки 113–115

```
113 Инициализирует — : RendererModule(FModuleManager::LoadModuleChecked<IRendererModule>(TEXT("Renderer")))
114 Пустое тело функции.
```

<a id="sym-1359753"></a>

## SVisualizeRTWidget::SLATE_BEGIN_ARGS

Source/Runtime/Engine/Private/UserInterface/VisualizeRT.cpp, строка 121 · function

```
SVisualizeRTWidget::SLATE_BEGIN_ARGS(SVisualizeRTWidget)
```

AST · строки 121–123

```
122 Пустое тело функции.
```

<a id="sym-1359754"></a>

## SVisualizeRTWidget::SLATE_END_ARGS

Source/Runtime/Engine/Private/UserInterface/VisualizeRT.cpp, строка 125 · prototype

```
SVisualizeRTWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1359755"></a>

## SVisualizeRTWidget::Construct

Source/Runtime/Engine/Private/UserInterface/VisualizeRT.cpp, строка 130 · function

```
void SVisualizeRTWidget::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 130–240

```
132 Фрагмент с неоднозначным синтаксисом — ChildSlot [
134 Ветка препроцессора — #if ENABLE_IMAGES
135   Операция — SNew(SSplitter) + SSplitter::Slot() [ #endif // Info table (left) SNew( SListView< TSharedPtr<FRTInfo> > ) //.ItemHeight(24) .ListItemsSource( &ListItems ) .OnGenerateRow( this, &SVisualizeRTWidget::OnGenerateWidgetForList ) .OnSelectionChanged(this, &SVisualizeRTWidget::OnSelectionChanged) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(ColumnNumber).DefaultLabel(NSLOCTEXT("VisualizeRT", "NumberColumnHeader", "-")).FillWidth(1) + SHeaderRow::Column(ColumnName).DefaultLabel(NSLOCTEXT("VisualizeRT", "NameColumnHeader", "Name")).FillWidth(12) + SHeaderRow::Column(ColumnWidth).DefaultLabel(NSLOCTEXT("VisualizeRT", "WidthColumnHeader", "Width")).HAlignCell(HAlign_Right).FillWidth(2) + SHeaderRow::Column(ColumnHeight).DefaultLabel(NSLOCTEXT("VisualizeRT", "HeightColumnHeader", "Height")).HAlignCell(HAlign_Right).FillWidth(2) + SHeaderRow::Column(ColumnDepth).DefaultLabel(NSLOCTEXT("VisualizeRT", "DepthColumnHeader", "Depth")).HAlignCell(HAlign_Right).FillWidth(2) + SHeaderRow::Column(ColumnFormat).DefaultLabel(NSLOCTEXT("VisualizeRT", "FormatColumnHeader", "Format")).FillWidth(6) + SHeaderRow::Column(ColumnType).DefaultLabel(NSLOCTEXT("VisualizeRT", "TypeColumnHeader", "Type")).FillWidth(5) + SHeaderRow::Column(ColumnDimensions).DefaultLabel(NSLOCTEXT("VisualizeRT", "DimensionsColumnHeader", "Dimensions")).FillWidth(3) + SHeaderRow::Column(ColumnSize).DefaultLabel(NSLOCTEXT("VisualizeRT", "SizeColumnHeader", "Size (kb)")).HAlignCell(HAlign_Right).FillWidth(3) ) #if ENABLE_IMAGES ] + SSplitter::Slot() [ // Image (right) SNew(SSplitter).Orientation(Orient_Vertical) + SSplitter::Slot().Value(1) [ // Control checkboxes (top) SNew( SVerticalBox ) +SVerticalBox::Slot() [ SNew(STextBlock).Text(FText::FromString(TEXT("TODO: R G B A"))) ] +SVerticalBox::Slot() [ SNew(STextBlock).Text(FText::FromString(TEXT("TODO: Mip"))) ] +SVerticalBox::Slot() [ SNew(STextBlock).Text(FText::FromString(TEXT("TODO: Face"))) ] +SVerticalBox::Slot() [ SNew(STextBlock).Text(FText::FromString(TEXT("TODO: Luminance"))) ] +SVerticalBox::Slot() [ SNew(STextBlock).Text(FText::FromString(TEXT("TODO: Color Multiplier"))) ] +SVerticalBox::Slot() [ SNew(STextBlock).Text(FText::FromString(TEXT("TODO: Alpha Multiplier"))) ] ] + SSplitter::Slot().Value(4) [ // Actual image (bottom) SNew( SHorizontalBox ) +SHorizontalBox::Slot().Padding(24) [ SNew(SImage).Image(this, &SVisualizeRTWidget::GetRTImage) ] ] ]
207   Объявляет — TArray<FString> VisTextureEntries;
208   Вызывает GVisualizeTexture.GetTextureInfos_GameThread(VisTextureEntries)
210   Объявляет — uint32 TotalSize = 0;
211   Цикл — for (int32 Index = 0; Index < VisTextureEntries.Num(); ++Index)
213     Объявляет — TSharedPtr<FRTInfo> RTInfo = MakeShareable(new FRTInfo);
214     Если (RTInfo->Parse(VisTextureEntries[Index]))
216       Ветка препроцессора — #if ENABLE_IMAGES
217         Объявляет — FColor Color(0x80808080 + (Index << 9) + ((Index&3) << 2));
218         Записывает в Color.A значение 255
219         Записывает в RTInfo->Image значение MakeShareable(new FSlateColorBrush(Color))
221       Обновляет TotalSize операцией += с FCString::Atoi(*RTInfo->Size)
222       Вызывает ListItems.Add(RTInfo)
226   Объявляет — TSharedPtr<FRTInfo> RTTotal = MakeShareable(new FRTInfo);
227   Записывает в RTTotal->Depth значение TEXT("-")
228   Записывает в RTTotal->Dimensions значение TEXT("-")
229   Записывает в RTTotal->Format значение TEXT("-")
230   Записывает в RTTotal->Height значение TEXT("-")
231   Записывает в RTTotal->Name значение TEXT("TOTAL")
232   Записывает в RTTotal->Number значение TEXT("-")
233   Записывает в RTTotal->Type значение TEXT("-")
234   Записывает в RTTotal->Width значение TEXT("-")
235   Записывает в RTTotal->Size значение FString::Printf(TEXT("%d"), TotalSize)
236   Вызывает ListItems.Add(RTTotal)
238   Записывает в Selected значение nullptr
239   Вызывает OnSelectionChanged(ListItems[0], ESelectInfo::Direct)
```

<a id="sym-1359756"></a>

## SVisualizeRTWidget::OnSelectionChanged

Source/Runtime/Engine/Private/UserInterface/VisualizeRT.cpp, строка 242 · function

```
void SVisualizeRTWidget::OnSelectionChanged(TSharedPtr<FRTInfo> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 242–253

```
244 Если ( Selection.IsValid() )
246   Записывает в Selected значение Selection.Get()
247   Если (Selection->Number != TEXT("-"))
249     Объявляет — FString Cmd = Selected->Number;
250     Вызывает RendererModule.ExecVisualizeTextureCmd(Cmd)
```

<a id="sym-1359757"></a>

## SVisualizeRTWidget::GetRTImage

Source/Runtime/Engine/Private/UserInterface/VisualizeRT.cpp, строка 256 · function

```
const FSlateBrush * SVisualizeRTWidget::GetRTImage()
```

Возвращает результат Selected->Image.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает Selected->Image.Get()
```

<a id="sym-1359758"></a>

## SVisualizeRTWidget::FRow::SLATE_BEGIN_ARGS

Source/Runtime/Engine/Private/UserInterface/VisualizeRT.cpp, строка 264 · function

```
SVisualizeRTWidget::FRow::SLATE_BEGIN_ARGS(FRow)
```

AST · строки 264–264

```
264 Пустое тело функции.
```

<a id="sym-1359759"></a>

## SVisualizeRTWidget::FRow::SLATE_END_ARGS

Source/Runtime/Engine/Private/UserInterface/VisualizeRT.cpp, строка 265 · prototype

```
SVisualizeRTWidget::FRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1359760"></a>

## SVisualizeRTWidget::FRow::Construct

Source/Runtime/Engine/Private/UserInterface/VisualizeRT.cpp, строка 269 · function

```
void SVisualizeRTWidget::FRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,TSharedPtr<FRTInfo> InItem)
```

AST · строки 269–273

```
271 Записывает в Info значение InItem
272 Вызывает SMultiColumnTableRow< TSharedPtr<FRTInfo> >::Construct( FSuperRowType::FArguments(), InOwnerTable )
```

<a id="sym-1359761"></a>

## SVisualizeRTWidget::FRow::GenerateWidgetForColumn

Source/Runtime/Engine/Private/UserInterface/VisualizeRT.cpp, строка 275 · function

```
TSharedRef<SWidget> SVisualizeRTWidget::FRow::GenerateWidgetForColumn(const FName & Column)
```

AST · строки 275–327

```
277 Объявляет — FText Label;
278 Если ( Column == ColumnName )
280   Записывает в Label значение FText::FromString(Info->Name)
282 Иначе
282   Если ( Column == ColumnWidth )
284     Записывает в Label значение FText::FromString(Info->Width)
286   Иначе
286     Если ( Column == ColumnDepth )
288       Записывает в Label значение FText::FromString(Info->Depth)
290     Иначе
290       Если ( Column == ColumnHeight )
292         Записывает в Label значение FText::FromString(Info->Height)
294       Иначе
294         Если ( Column == ColumnFormat )
296           Записывает в Label значение FText::FromString(Info->Format)
298         Иначе
298           Если ( Column == ColumnDimensions )
300             Записывает в Label значение FText::FromString(Info->Dimensions)
302           Иначе
302             Если ( Column == ColumnSize )
304               Записывает в Label значение FText::FromString(Info->Size)
306             Иначе
306               Если ( Column == ColumnType )
308                 Записывает в Label значение FText::FromString(Info->Type)
310               Иначе
310                 Если ( Column == ColumnNumber )
312                   Записывает в Label значение FText::FromString(Info->Number)
315 Если (!Label.IsEmpty())
317   Возвращает SNew( SHorizontalBox ) +SHorizontalBox::Slot().Padding(2) [ SNew( STextBlock ).Text( Label ) ]
323 Иначе
325   Возвращает SNew( STextBlock ).Text( NSLOCTEXT("VisualizeRenderTargets", "UnknownColumnName", "N/A") )
```

<a id="sym-1359762"></a>

## SVisualizeRTWidget::OnGenerateWidgetForList

Source/Runtime/Engine/Private/UserInterface/VisualizeRT.cpp, строка 330 · function

```
TSharedRef<ITableRow> SVisualizeRTWidget::OnGenerateWidgetForList(TSharedPtr<FRTInfo> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами  FRow, OwnerTable, Item . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает SNew( FRow, OwnerTable, Item )
```

<a id="sym-1359763"></a>

## HandleVisualizeRT

Source/Runtime/Engine/Private/UserInterface/VisualizeRT.cpp, строка 336 · function

```
bool HandleVisualizeRT()
```

AST · строки 336–349

```
338 Объявляет — TSharedPtr<SWindow> Window = SNew(SWindow) .Title( NSLOCTEXT("VisualizeRT", "Title", "Visualize Render Targets") ) .ClientSize( FVector2D(1024, 640) ) .AutoCenter(EAutoCenter::None) .SupportsMaximize(true) .SupportsMinimize(false) .SizingRule(ESizingRule::UserSized);
345 Записывает в Window значение FSlateApplication::Get().AddWindow( Window.ToSharedRef() )
346 Вызывает Window->SetContent(SNew(SVisualizeRTWidget))
348 Возвращает true
```

<a id="sym-1359764"></a>

## UUserInterfaceSettings::UUserInterfaceSettings

Source/Runtime/Engine/Private/UserInterfaceSettings.cpp, строка 14 · function

```
UUserInterfaceSettings::UUserInterfaceSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–28

```
15 Инициализирует — : Super(ObjectInitializer) , RenderFocusRule(ERenderFocusRule::NavigationOnly) , ApplicationScale(1) , bLoadWidgetsOnDedicatedServer(true) , bAuthorizeAutomaticWidgetVariableCreation(true) #if WITH_EDITORONLY_DATA , CustomFontDPI(FontConstants::RenderDPI) , FontDPIPreset(ConvertToEFontDPI(CustomFontDPI)) , bUseCustomFontDPI(false) #endif , bEnableDistanceFieldFontRasterization(false)
27 Записывает в SectionName значение TEXT("UI")
```

<a id="sym-1359765"></a>

## UUserInterfaceSettings::PostInitProperties

Source/Runtime/Engine/Private/UserInterfaceSettings.cpp, строка 30 · function

```
void UUserInterfaceSettings::PostInitProperties()
```

AST · строки 30–85

```
32 Вызывает Super::PostInitProperties()
34 Если ( !DefaultCursor_DEPRECATED.IsNull() )
36   Вызывает SoftwareCursors.Add(EMouseCursor::Default, DefaultCursor_DEPRECATED)
37   Вызывает DefaultCursor_DEPRECATED.Reset()
40 Если ( !TextEditBeamCursor_DEPRECATED.IsNull() )
42   Вызывает SoftwareCursors.Add(EMouseCursor::TextEditBeam, TextEditBeamCursor_DEPRECATED)
43   Вызывает TextEditBeamCursor_DEPRECATED.Reset()
46 Если ( !CrosshairsCursor_DEPRECATED.IsNull() )
48   Вызывает SoftwareCursors.Add(EMouseCursor::Crosshairs, CrosshairsCursor_DEPRECATED)
49   Вызывает CrosshairsCursor_DEPRECATED.Reset()
52 Если ( !HandCursor_DEPRECATED.IsNull() )
54   Вызывает SoftwareCursors.Add(EMouseCursor::Hand, HandCursor_DEPRECATED)
55   Вызывает HandCursor_DEPRECATED.Reset()
58 Если ( !GrabHandCursor_DEPRECATED.IsNull() )
60   Вызывает SoftwareCursors.Add(EMouseCursor::GrabHand, GrabHandCursor_DEPRECATED)
61   Вызывает GrabHandCursor_DEPRECATED.Reset()
64 Если ( !GrabHandClosedCursor_DEPRECATED.IsNull() )
66   Вызывает SoftwareCursors.Add(EMouseCursor::GrabHandClosed, GrabHandClosedCursor_DEPRECATED)
67   Вызывает GrabHandClosedCursor_DEPRECATED.Reset()
70 Если ( !SlashedCircleCursor_DEPRECATED.IsNull() )
72   Вызывает SoftwareCursors.Add(EMouseCursor::SlashedCircle, SlashedCircleCursor_DEPRECATED)
73   Вызывает SlashedCircleCursor_DEPRECATED.Reset()
77 Ветка препроцессора — #if WITH_EDITOR
78   Если ( IsTemplate() == false )
80     Вызывает ForceLoadResources()
82   Ветка препроцессора — #else
83     Вызывает ForceLoadResources()
```

<a id="sym-1359766"></a>

## UUserInterfaceSettings::GetDPIScaleBasedOnSize

Source/Runtime/Engine/Private/UserInterfaceSettings.cpp, строка 87 · function

```
float UUserInterfaceSettings::GetDPIScaleBasedOnSize(FIntPoint Size) const
```

AST · строки 87–110

```
89 Объявляет — float Scale = 1.0f;
91 Если (LastViewportSize.IsSet() && Size == LastViewportSize.GetValue())
93   Записывает в Scale значение CalculatedScale
95 Иначе
97   Объявляет — bool bOutError;
98   Записывает в Scale значение CalculateScale(Size, bOutError)
99   Если (!bOutError)
101     Записывает в CalculatedScale значение Scale
102     Ветка препроцессора — #if !WITH_EDITOR
104       Записывает в LastViewportSize значение Size
109 Возвращает FMath::Max(Scale * ApplicationScale, 0.01f)
```

<a id="sym-1359767"></a>

## UUserInterfaceSettings::CalculateScale

Source/Runtime/Engine/Private/UserInterfaceSettings.cpp, строка 112 · function

```
float UUserInterfaceSettings::CalculateScale(FIntPoint Size,bool & bError) const
```

AST · строки 112–162

```
114 Записывает в bError значение false
116 Если (UIScaleRule == EUIScalingRule::Custom)
118   Если (CustomScalingRuleClassInstance == nullptr)
120     Записывает в CustomScalingRuleClassInstance значение CustomScalingRuleClass.TryLoadClass<UDPICustomScalingRule>()
122     Если (CustomScalingRuleClassInstance == nullptr)
124       Вызывает FMessageLog("MapCheck").Error() ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("CustomScalingRule_NotFound", "Project Settings - User Interface Custom Scaling Rule '{0}' could not be found."), FText::FromString(CustomScalingRuleClass.ToString()))))
126       Записывает в bError значение true
127       Возвращает 1
131   Если (CustomScalingRule == nullptr)
133     Записывает в CustomScalingRule значение CustomScalingRuleClassInstance->GetDefaultObject<UDPICustomScalingRule>()
136   Возвращает CustomScalingRule->GetDPIScaleBasedOnSize(Size)
138 Иначе
140   Объявляет — int32 EvalPoint = 0;
141   Выбор ветви — switch (UIScaleRule)
143     Ветка EUIScalingRule::ShortestSide
144       Записывает в EvalPoint значение FMath::Min(Size.X, Size.Y)
145       Выходит из ближайшего цикла или switch — break;
146     Ветка EUIScalingRule::LongestSide
147       Записывает в EvalPoint значение FMath::Max(Size.X, Size.Y)
148       Выходит из ближайшего цикла или switch — break;
149     Ветка EUIScalingRule::Horizontal
150       Записывает в EvalPoint значение Size.X
151       Выходит из ближайшего цикла или switch — break;
152     Ветка EUIScalingRule::Vertical
153       Записывает в EvalPoint значение Size.Y
154       Выходит из ближайшего цикла или switch — break;
155     Ветка EUIScalingRule::ScaleToFit
156       Возвращает DesignScreenSize.X > 0 && DesignScreenSize.Y > 0 ? FMath::Min((float)(Size.X) / DesignScreenSize.X, (float)(Size.Y) / DesignScreenSize.Y) : 1.f
159   Объявляет — const FRichCurve* DPICurve = UIScaleCurve.GetRichCurveConst();
160   Возвращает DPICurve->Eval((float)EvalPoint, 1.0f)
```

<a id="sym-1359768"></a>

## UUserInterfaceSettings::GetFontDisplayDPI

Source/Runtime/Engine/Private/UserInterfaceSettings.cpp, строка 164 · function

```
uint32 UUserInterfaceSettings::GetFontDisplayDPI() const
```

AST · строки 164–171

```
166 Если (bUseCustomFontDPI)
168   Возвращает CustomFontDPI
170 Возвращает ConvertToFontDPI(FontDPIPreset)
```

<a id="sym-1359769"></a>

## UUserInterfaceSettings::ConvertToFontDPI

Source/Runtime/Engine/Private/UserInterfaceSettings.cpp, строка 173 · function

```
uint32 UUserInterfaceSettings::ConvertToFontDPI(EFontDPI inFontDPIEntry)
```

AST · строки 173–184

```
175 Выбор ветви — switch (inFontDPIEntry)
177   Ветка EFontDPI::Unreal
178     Возвращает 96
179   Ветка EFontDPI::Standard
180   Ветка EFontDPI::Custom
181   Ветка default
182     Возвращает 72
```

<a id="sym-1359770"></a>

## UUserInterfaceSettings::ConvertFontSizeFromNativeToDisplay

Source/Runtime/Engine/Private/UserInterfaceSettings.cpp, строка 186 · function

```
float UUserInterfaceSettings::ConvertFontSizeFromNativeToDisplay(float NativeFontSize) const
```

AST · строки 186–191

```
188 Объявляет — const float FontDisplayDPI = static_cast<float>(GetFontDisplayDPI());
189 Объявляет — const float DisplayedSize = NativeFontSize * static_cast<float>(FontConstants::RenderDPI) / FontDisplayDPI;
190 Возвращает DisplayedSize
```

<a id="sym-1359771"></a>

## UUserInterfaceSettings::ConvertFontSizeFromDisplayToNative

Source/Runtime/Engine/Private/UserInterfaceSettings.cpp, строка 193 · function

```
float UUserInterfaceSettings::ConvertFontSizeFromDisplayToNative(float DisplayFontSize) const
```

AST · строки 193–199

```
195 Объявляет — const float FontDisplayDPI = static_cast<float>(GetFontDisplayDPI());
196 Объявляет — const float NativeSize = DisplayFontSize * FontDisplayDPI / static_cast<float>(FontConstants::RenderDPI);
197 Объявляет — const float RoundedSize = FMath::GridSnap(NativeSize, 0.01f);
198 Возвращает RoundedSize
```

<a id="sym-1359772"></a>

## UUserInterfaceSettings::GetFontDPIDisplayString

Source/Runtime/Engine/Private/UserInterfaceSettings.cpp, строка 202 · function

```
FText UUserInterfaceSettings::GetFontDPIDisplayString() const
```

AST · строки 202–218

```
204 Объявляет — const uint32 DisplayDPI = GetFontDisplayDPI();
207 Объявляет — const EFontDPI Preset = ConvertToEFontDPI(GetFontDisplayDPI());
208 Если (Preset != EFontDPI::Custom)
210   Объявляет — const UEnum* Enum = StaticEnum<EFontDPI>();
211   Возвращает Enum->GetDisplayNameTextByValue(static_cast<int64>(Preset))
215 Объявляет — FFormatNamedArguments Args;
216 Вызывает Args.Add(TEXT("DPI"), FText::AsNumber(DisplayDPI))
217 Возвращает FText::Format(LOCTEXT("DPI","{DPI} DPI"), Args)
```

<a id="sym-1359773"></a>

## UUserInterfaceSettings::ConvertToEFontDPI

Source/Runtime/Engine/Private/UserInterfaceSettings.cpp, строка 220 · function

```
EFontDPI UUserInterfaceSettings::ConvertToEFontDPI(uint32 inFontDPI)
```

AST · строки 220–228

```
222 Выбор ветви — switch (inFontDPI)
224   Ветка 72
224     Возвращает EFontDPI::Standard
225   Ветка 96
225     Возвращает EFontDPI::Unreal
226   Ветка default
226     Возвращает EFontDPI::Custom
```

<a id="sym-1359774"></a>

## UUserInterfaceSettings::PostEditChangeProperty

Source/Runtime/Engine/Private/UserInterfaceSettings.cpp, строка 230 · function

```
void UUserInterfaceSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 230–244

```
232 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
235 Объявляет — const FName MemberPropertyName = (PropertyChangedEvent.MemberProperty != nullptr) ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
237 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UUserInterfaceSettings, CustomScalingRuleClass))
239   Записывает в CustomScalingRuleClassInstance значение nullptr
240   Записывает в CustomScalingRule значение nullptr
243 Вызывает LastViewportSize.Reset()
```

<a id="sym-1359775"></a>

## UUserInterfaceSettings::ForceLoadResources

Source/Runtime/Engine/Private/UserInterfaceSettings.cpp, строка 248 · function

```
void UUserInterfaceSettings::ForceLoadResources(bool bForceLoadEverything) const
```

AST · строки 248–290

```
250 Объявляет — bool bShouldLoadCursors = true;
252 Если (IsRunningCommandlet())
254   Записывает в bShouldLoadCursors значение false
256 Иначе
256   Если (IsRunningDedicatedServer())
258     Записывает в bShouldLoadCursors значение bLoadWidgetsOnDedicatedServer
261 Если (bShouldLoadCursors || bForceLoadEverything)
263   Вызывает SCOPED_BOOT_TIMING("UUserInterfaceSettings::ForceLoadResources")
265   Объявляет — TArray<UObject*> LoadedClasses;
266   Перебор — for ( auto& Entry : SoftwareCursors )
268     Вызывает LoadedClasses.Add(Entry.Value.TryLoad())
271   Цикл — for (int32 i = 0; i < LoadedClasses.Num(); ++i)
273     Объявляет — UObject* Cursor = LoadedClasses[i];
274     Если (Cursor)
276       Ветка препроцессора — #if !WITH_EDITOR
278         Вызывает Cursor->AddToRoot()
280       Вызывает CursorClasses.Add(Cursor)
282     Иначе
284       Вызывает UE_LOGF(LogLoad, Warning, "UUserInterfaceSettings::ForceLoadResources: Failed to load cursor resource %d.", i)
288   Записывает в CustomScalingRuleClassInstance значение CustomScalingRuleClass.TryLoadClass<UDPICustomScalingRule>()
```

<a id="sym-1359776"></a>

## UUserInterfaceSettings::ShouldDisplayDistanceFieldFontSettings

Source/Runtime/Engine/Private/UserInterfaceSettings.cpp, строка 292 · function

```
bool UUserInterfaceSettings::ShouldDisplayDistanceFieldFontSettings()
```

Возвращает результат IsSlateSdfTextFeatureEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает IsSlateSdfTextFeatureEnabled()
```

<a id="sym-1359777"></a>

## MakeDXT1

Source/Runtime/Engine/Private/VT/BlockCodingHelpers.cpp, строка 83 · function

```
DXT1Block MakeDXT1(const uint8 * Rgb)
```

AST · строки 83–90

```
85 Объявляет — DXT1Block Result;
86 Записывает в Result.color0 значение MAKE_565(Rgb[0], Rgb[1], Rgb[2])
87 Записывает в Result.color1 значение 0xFFFF
88 Записывает в Result.bits значение 0
89 Возвращает Result
```

<a id="sym-1359778"></a>

## MakeBC4

Source/Runtime/Engine/Private/VT/BlockCodingHelpers.cpp, строка 92 · function

```
BC4Block MakeBC4(const uint8 * R)
```

AST · строки 92–100

```
94 Объявляет — BC4Block Result;
95 Записывает в Result.gray.alpha0 значение R[0]
96 Записывает в Result.gray.alpha1 значение R[0]
97 Записывает в Result.gray.bits0 значение 0
98 Записывает в Result.gray.bits1 значение 0
99 Возвращает Result
```

<a id="sym-1359779"></a>

## MakeDXT5

Source/Runtime/Engine/Private/VT/BlockCodingHelpers.cpp, строка 102 · function

```
DXT5Block MakeDXT5(const uint8 * Rgba)
```

AST · строки 102–108

```
104 Объявляет — DXT5Block Result;
105 Записывает в Result.color значение MakeDXT1(Rgba)
106 Записывает в Result.alpha значение MakeBC4(Rgba + 3)
107 Возвращает Result
```

<a id="sym-1359780"></a>

## MakeBC5

Source/Runtime/Engine/Private/VT/BlockCodingHelpers.cpp, строка 110 · function

```
BC5Block MakeBC5(const uint8 * Rg)
```

AST · строки 110–122

```
112 Объявляет — BC5Block res;
113 Записывает в res.x.alpha0 значение Rg[0]
114 Записывает в res.x.alpha1 значение Rg[0]
115 Записывает в res.x.bits0 значение 0
116 Записывает в res.x.bits1 значение 0
117 Записывает в res.y.alpha0 значение Rg[1]
118 Записывает в res.y.alpha1 значение Rg[1]
119 Записывает в res.y.bits0 значение 0
120 Записывает в res.y.bits1 значение 0
121 Возвращает res
```

<a id="sym-1359781"></a>

## MakeBC7

Source/Runtime/Engine/Private/VT/BlockCodingHelpers.cpp, строка 124 · function

```
BC7Block MakeBC7(const uint8 * rgb)
```

AST · строки 124–141

```
126 Объявляет — BC7Block res;
127 Записывает в res.bits[0] значение (1 << 6)
128 Обновляет res.bits[0] операцией |= с (rgb[0] >> 1) << 7
129 Обновляет res.bits[0] операцией |= с (rgb[0] >> 1) << 14
130 Обновляет res.bits[0] операцией |= с (rgb[1] >> 1) << 21
131 Обновляет res.bits[0] операцией |= с ((rgb[1] >> 1) & 15) << 28
132 Записывает в res.bits[1] значение rgb[1] >> 5
133 Обновляет res.bits[1] операцией |= с (rgb[2] >> 1) << 3
134 Обновляет res.bits[1] операцией |= с (rgb[2] >> 1) << 10
135 Обновляет res.bits[1] операцией |= с (255 >> 1) << 17
136 Обновляет res.bits[1] операцией |= с (255 >> 1) << 24
137 Обновляет res.bits[1] операцией |= с 1 << 31
138 Записывает в res.bits[2] значение 0
139 Записывает в res.bits[3] значение 0
140 Возвращает res
```

<a id="sym-1359782"></a>

## MakeASTC

Source/Runtime/Engine/Private/VT/BlockCodingHelpers.cpp, строка 143 · function

```
ASTCBlock MakeASTC(const uint8 * rgb,bool sRGB)
```

AST · строки 143–163

```
147 Операция — #define UNORM16(x) (x << 8) | x
148 Операция — #define UNORM16_SRGB(x) (x << 8) | 0x80
150 Объявляет — ASTCBlock res;
151 Записывает в res.voidExtentConfig[0] значение 0xFFFFFDFC
152 Записывает в res.voidExtentConfig[1] значение 0xFFFFFFFF
154 Записывает в res.colors[0] значение sRGB ? UNORM16_SRGB(rgb[0]) : UNORM16(rgb[0])
155 Записывает в res.colors[1] значение sRGB ? UNORM16_SRGB(rgb[1]) : UNORM16(rgb[1])
156 Записывает в res.colors[2] значение sRGB ? UNORM16_SRGB(rgb[2]) : UNORM16(rgb[2])
157 Записывает в res.colors[3] значение sRGB ? UNORM16_SRGB(0xFF) : UNORM16(0xFF)
159 Операция — #undef UNORM16
160 Операция — #undef UNORM16_SRGB
162 Возвращает res
```

<a id="sym-1359783"></a>

## Float32ToFloat16

Source/Runtime/Engine/Private/VT/BlockCodingHelpers.cpp, строка 165 · function

```
uint16_t Float32ToFloat16(float value)
```

AST · строки 165–178

```
168 Объявляет — union FloatInt { float f; unsigned int i; } fi;
169 Записывает в fi.f значение value
170 Объявляет — unsigned int float32 = fi.i;
172 Объявляет — uint16_t float16 = (float32 >> 31) << 5;
173 Объявляет — unsigned short tmp = (float32 >> 23) & 0xff;
174 Записывает в tmp значение (tmp - 0x70) & ((unsigned int)((int)(0x70 - tmp) >> 4) >> 27)
175 Записывает в float16 значение (float16 | tmp) << 10
176 Обновляет float16 операцией |= с (float32 >> 13) & 0x3ff
177 Возвращает float16
```

<a id="sym-1359784"></a>

## MakeFloat16

Source/Runtime/Engine/Private/VT/BlockCodingHelpers.cpp, строка 180 · function

```
Float16Pixel MakeFloat16(const uint8 * rgb)
```

AST · строки 180–188

```
182 Объявляет — Float16Pixel res;
183 Записывает в res.r значение Float32ToFloat16(rgb[0] / 255.0f)
184 Записывает в res.g значение Float32ToFloat16(rgb[1] / 255.0f)
185 Записывает в res.b значение Float32ToFloat16(rgb[2] / 255.0f)
186 Записывает в res.a значение Float32ToFloat16(1.0f)
187 Возвращает res
```

<a id="sym-1359785"></a>

## MakeBC6

Source/Runtime/Engine/Private/VT/BlockCodingHelpers.cpp, строка 191 · function

```
BC6Block MakeBC6(const uint8 * rgb)
```

AST · строки 191–220

```
193 Объявляет — Float16Pixel half = MakeFloat16(rgb);
194 Объявляет — BC6Block res;
197 Записывает в half.r значение (unsigned int)half.r * 64 / 31
198 Записывает в half.g значение (unsigned int)half.g * 64 / 31
199 Записывает в half.b значение (unsigned int)half.b * 64 / 31
200 Записывает в half.a значение (unsigned int)half.a * 64 / 31
204 Записывает в res.bits[0] значение (half.b >> 7)
205 Обновляет res.bits[0] операцией <<= с 10
206 Обновляет res.bits[0] операцией |= с (half.g >> 6)
207 Обновляет res.bits[0] операцией <<= с 10
208 Обновляет res.bits[0] операцией |= с (half.r >> 6)
209 Обновляет res.bits[0] операцией <<= с 10
210 Обновляет res.bits[0] операцией |= с (half.b >> 6)
211 Обновляет res.bits[0] операцией <<= с 10
212 Обновляет res.bits[0] операцией |= с (half.g >> 6)
213 Обновляет res.bits[0] операцией <<= с 10
214 Обновляет res.bits[0] операцией |= с (half.r >> 6)
215 Обновляет res.bits[0] операцией <<= с 5
216 Обновляет res.bits[0] операцией |= с 3
218 Записывает в res.bits[1] значение (half.b >> 9) & 1
219 Возвращает res
```

<a id="sym-1359786"></a>

## MakeFloat

Source/Runtime/Engine/Private/VT/BlockCodingHelpers.cpp, строка 222 · function

```
FloatPixel MakeFloat(const uint8 * rgb)
```

AST · строки 222–230

```
224 Объявляет — FloatPixel res;
225 Записывает в res.r значение rgb[0] / 255.0f
226 Записывает в res.g значение rgb[1] / 255.0f
227 Записывает в res.b значение rgb[2] / 255.0f
228 Записывает в res.a значение 1.0f
229 Возвращает res
```

<a id="sym-1359787"></a>

## MakeRGBA

Source/Runtime/Engine/Private/VT/BlockCodingHelpers.cpp, строка 233 · function

```
uint32 MakeRGBA(const uint8 * Rgba)
```

AST · строки 233–238

```
235 Объявляет — uint32 Res;
236 Записывает в Res значение MAKE_8888(Rgba[0], Rgba[1], Rgba[2], Rgba[3])
237 Возвращает Res
```

<a id="sym-1359788"></a>

## MakeBGRA

Source/Runtime/Engine/Private/VT/BlockCodingHelpers.cpp, строка 240 · function

```
uint32 MakeBGRA(const uint8 * Rgba)
```

AST · строки 240–245

```
242 Объявляет — uint32 Res;
243 Записывает в Res значение MAKE_8888(Rgba[2], Rgba[1], Rgba[0], Rgba[3])
244 Возвращает Res
```

<a id="sym-1359789"></a>

## PatchLine

Source/Runtime/Engine/Private/VT/BlockCodingHelpers.cpp, строка 247 · function

```
void PatchLine(PixelType * data,const PixelType & value,int items)
```

AST · строки 247–253

```
249 Цикл — for (int i = 0; i < items; i++)
251   Записывает в data[i] значение value
```

<a id="sym-1359790"></a>

## PatchBlock

Source/Runtime/Engine/Private/VT/BlockCodingHelpers.cpp, строка 255 · function

```
void PatchBlock(PixelType * data,const PixelType & value,int Width,int Height,int Stride)
```

AST · строки 255–261

```
257 Цикл — for (int y = 0; y < Height; ++y)
259   Вызывает PatchLine((PixelType*)((uint8*)data + Stride * y), value, Width)
```

<a id="sym-1359791"></a>

## Patch

Source/Runtime/Engine/Private/VT/BlockCodingHelpers.cpp, строка 266 · function

```
void Patch(PixelType * data,PixelType value,int width,int height,int borderWidth,int Stride)
```

AST · строки 266–282

```
268 Цикл — for (int i = 0; i < borderWidth; i++)
271   Вызывает PatchLine((PixelType*)((uint8*)data + i * Stride), value, width)
272   Вызывает PatchLine((PixelType*)((uint8*)data + (height - 1 - i) * Stride), value, width)
275 Цикл — for (int i = borderWidth; i < (height - borderWidth); i++)
277   Объявляет — PixelType *scanline = (PixelType*)((uint8*)data + i * Stride);
279   Вызывает PatchLine(scanline, value, borderWidth)
280   Вызывает PatchLine(scanline + (width - borderWidth), value, borderWidth)
```

<a id="sym-1359792"></a>

## BakeDebugInfo

Source/Runtime/Engine/Private/VT/BlockCodingHelpers.cpp, строка 322 · function

```
void BakeDebugInfo(const FVTUploadTileBuffer & TileBuffer,int32 Width,int32 Height,int32 Border,EPixelFormat Format,int32 MipLevel)
```

AST · строки 322–415

```
324 Объявляет — unsigned char *Color = MipColors[MipLevel];
325 Объявляет — unsigned char *Grey = MipGreys[MipLevel];
327 Выбор ветви — switch (Format)
329   Ветка PF_B8G8R8A8
331     Объявляет — uint32_t Pixel = MakeBGRA(Color);
332     Вызывает Patch((uint32_t *)TileBuffer.Memory, Pixel, Width, Height, Border, TileBuffer.Stride)
333     Выходит из ближайшего цикла или switch — break;
335   Ветка PF_R8G8B8A8
336   Ветка PF_R8G8B8A8_SNORM
337   Ветка PF_R8G8B8A8_UINT
339     Объявляет — uint32_t Pixel = MakeRGBA(Color);
340     Вызывает Patch((uint32_t *)TileBuffer.Memory, Pixel, Width, Height, Border, TileBuffer.Stride)
341     Выходит из ближайшего цикла или switch — break;
343   Ветка PF_G8
345     Объявляет — const uint8_t Pixel = *Grey;
346     Вызывает Patch((uint8*)TileBuffer.Memory, Pixel, Width, Height, Border, TileBuffer.Stride)
347     Выходит из ближайшего цикла или switch — break;
349   Ветка PF_A32B32G32R32F
351     Объявляет — FloatPixel Fpixel = MakeFloat(Color);
352     Вызывает Patch((FloatPixel *)TileBuffer.Memory, Fpixel, Width, Height, Border, TileBuffer.Stride)
353     Выходит из ближайшего цикла или switch — break;
355   Ветка PF_A16B16G16R16
357     Объявляет — Float16Pixel Fpixel = MakeFloat16(Color);
358     Вызывает Patch((Float16Pixel *)TileBuffer.Memory, Fpixel, Width, Height, Border, TileBuffer.Stride)
359     Выходит из ближайшего цикла или switch — break;
361   Ветка PF_DXT1
363     Объявляет — DXT1Block DXT1pixel = MakeDXT1(Color);
364     Вызывает Patch((DXT1Block *)TileBuffer.Memory, DXT1pixel, FMath::DivideAndRoundUp(Width, 4), FMath::DivideAndRoundUp(Height, 4), FMath::DivideAndRoundUp(Border, 4), TileBuffer.Stride)
365     Выходит из ближайшего цикла или switch — break;
367   Ветка PF_DXT5
369     Объявляет — DXT5Block DXT5pixel = MakeDXT5(Color);
370     Вызывает Patch((DXT5Block *)TileBuffer.Memory, DXT5pixel, FMath::DivideAndRoundUp(Width, 4), FMath::DivideAndRoundUp(Height, 4), FMath::DivideAndRoundUp(Border, 4), TileBuffer.Stride)
371     Выходит из ближайшего цикла или switch — break;
373   Ветка PF_BC4
375     Объявляет — BC4Block BC4pixel = MakeBC4(Grey);
376     Вызывает Patch((BC4Block *)TileBuffer.Memory, BC4pixel, FMath::DivideAndRoundUp(Width, 4), FMath::DivideAndRoundUp(Height, 4), FMath::DivideAndRoundUp(Border, 4), TileBuffer.Stride)
377     Выходит из ближайшего цикла или switch — break;
379   Ветка PF_BC5
382     Объявляет — BC5Block BC5pixel = MakeBC5(Color);
384     Вызывает Patch((BC5Block *)TileBuffer.Memory, BC5pixel, FMath::DivideAndRoundUp(Width, 4), FMath::DivideAndRoundUp(Height, 4), FMath::DivideAndRoundUp(Border, 4), TileBuffer.Stride)
385     Выходит из ближайшего цикла или switch — break;
387   Ветка PF_BC6H
389     Объявляет — BC6Block BC6pixel = MakeBC6(Color);
390     Вызывает Patch((BC6Block *)TileBuffer.Memory, BC6pixel, FMath::DivideAndRoundUp(Width, 4), FMath::DivideAndRoundUp(Height, 4), FMath::DivideAndRoundUp(Border, 4), TileBuffer.Stride)
391     Выходит из ближайшего цикла или switch — break;
393   Ветка PF_BC7
395     Объявляет — BC7Block BC7pixel = MakeBC7(Color);
396     Вызывает Patch((BC7Block *)TileBuffer.Memory, BC7pixel, FMath::DivideAndRoundUp(Width, 4), FMath::DivideAndRoundUp(Height, 4), FMath::DivideAndRoundUp(Border, 4), TileBuffer.Stride)
397     Выходит из ближайшего цикла или switch — break;
399   Ветка PF_ASTC_4x4
401     Объявляет — ASTCBlock AstcPixel = MakeASTC(Color, false);
402     Вызывает Patch((ASTCBlock *)TileBuffer.Memory, AstcPixel, FMath::DivideAndRoundUp(Width, 4), FMath::DivideAndRoundUp(Height, 4), FMath::DivideAndRoundUp(Border, 4), TileBuffer.Stride)
403     Выходит из ближайшего цикла или switch — break;
405   Ветка PF_ASTC_8x8
407     Объявляет — ASTCBlock AstcPixel = MakeASTC(Color, false);
408     Вызывает Patch((ASTCBlock *)TileBuffer.Memory, AstcPixel, FMath::DivideAndRoundUp(Width, 8), FMath::DivideAndRoundUp(Height, 8), FMath::DivideAndRoundUp(Border, 8), TileBuffer.Stride)
409     Выходит из ближайшего цикла или switch — break;
411   Ветка default
413     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1359793"></a>

## UniformColorPixels

Source/Runtime/Engine/Private/VT/BlockCodingHelpers.cpp, строка 417 · function

```
bool UniformColorPixels(const FVTUploadTileBuffer & TileBuffer,int32 Width,int32 Height,EPixelFormat Format,const uint8 * Color)
```

AST · строки 417–500

```
419 Выбор ветви — switch (Format)
421   Ветка PF_B8G8R8A8
423     Объявляет — uint32_t Pixel = MakeBGRA(Color);
424     Вызывает PatchBlock((uint32_t *)TileBuffer.Memory, Pixel, Width, Height, TileBuffer.Stride)
425     Выходит из ближайшего цикла или switch — break;
427   Ветка PF_R8G8B8A8
428   Ветка PF_R8G8B8A8_SNORM
429   Ветка PF_R8G8B8A8_UINT
431     Объявляет — uint32_t Pixel = MakeRGBA(Color);
432     Вызывает PatchBlock((uint32_t *)TileBuffer.Memory, Pixel, Width, Height, TileBuffer.Stride)
433     Выходит из ближайшего цикла или switch — break;
435   Ветка PF_A32B32G32R32F
437     Объявляет — FloatPixel Fpixel = MakeFloat(Color);
438     Вызывает PatchBlock((FloatPixel *)TileBuffer.Memory, Fpixel, Width, Height, TileBuffer.Stride)
439     Выходит из ближайшего цикла или switch — break;
441   Ветка PF_A16B16G16R16
443     Объявляет — Float16Pixel Fpixel = MakeFloat16(Color);
444     Вызывает PatchBlock((Float16Pixel *)TileBuffer.Memory, Fpixel, Width, Height, TileBuffer.Stride)
445     Выходит из ближайшего цикла или switch — break;
447   Ветка PF_DXT1
449     Объявляет — DXT1Block DXT1pixel = MakeDXT1(Color);
450     Вызывает PatchBlock((DXT1Block *)TileBuffer.Memory, DXT1pixel, FMath::DivideAndRoundUp(Width, 4), FMath::DivideAndRoundUp(Height, 4), TileBuffer.Stride)
451     Выходит из ближайшего цикла или switch — break;
453   Ветка PF_DXT5
455     Объявляет — DXT5Block DXT5pixel = MakeDXT5(Color);
456     Вызывает PatchBlock((DXT5Block *)TileBuffer.Memory, DXT5pixel, FMath::DivideAndRoundUp(Width, 4), FMath::DivideAndRoundUp(Height, 4), TileBuffer.Stride)
457     Выходит из ближайшего цикла или switch — break;
459   Ветка PF_BC4
461     Объявляет — BC4Block BC4pixel = MakeBC4(Color);
462     Вызывает PatchBlock((BC4Block *)TileBuffer.Memory, BC4pixel, FMath::DivideAndRoundUp(Width, 4), FMath::DivideAndRoundUp(Height, 4), TileBuffer.Stride)
463     Выходит из ближайшего цикла или switch — break;
465   Ветка PF_BC5
467     Объявляет — BC5Block BC5pixel = MakeBC5(Color);
468     Вызывает PatchBlock((BC5Block *)TileBuffer.Memory, BC5pixel, FMath::DivideAndRoundUp(Width, 4), FMath::DivideAndRoundUp(Height, 4), TileBuffer.Stride)
469     Выходит из ближайшего цикла или switch — break;
471   Ветка PF_BC6H
473     Объявляет — BC6Block BC6pixel = MakeBC6(Color);
474     Вызывает PatchBlock((BC6Block *)TileBuffer.Memory, BC6pixel, FMath::DivideAndRoundUp(Width, 4), FMath::DivideAndRoundUp(Height, 4), TileBuffer.Stride)
475     Выходит из ближайшего цикла или switch — break;
477   Ветка PF_BC7
479     Объявляет — BC7Block BC7pixel = MakeBC7(Color);
480     Вызывает PatchBlock((BC7Block *)TileBuffer.Memory, BC7pixel, FMath::DivideAndRoundUp(Width, 4), FMath::DivideAndRoundUp(Height, 4), TileBuffer.Stride)
481     Выходит из ближайшего цикла или switch — break;
483   Ветка PF_ASTC_4x4
485     Объявляет — ASTCBlock AstcPixel = MakeASTC(Color, false);
486     Вызывает PatchBlock((ASTCBlock *)TileBuffer.Memory, AstcPixel, FMath::DivideAndRoundUp(Width, 4), FMath::DivideAndRoundUp(Height, 4), TileBuffer.Stride)
487     Выходит из ближайшего цикла или switch — break;
489   Ветка PF_ASTC_8x8
491     Объявляет — ASTCBlock AstcPixel = MakeASTC(Color, false);
492     Вызывает PatchBlock((ASTCBlock *)TileBuffer.Memory, AstcPixel, FMath::DivideAndRoundUp(Width, 8), FMath::DivideAndRoundUp(Height, 8), TileBuffer.Stride)
493     Выходит из ближайшего цикла или switch — break;
495   Ветка default
496     Возвращает false
499 Возвращает true
```

<a id="sym-1359794"></a>

## BakeDebugInfo

Source/Runtime/Engine/Private/VT/BlockCodingHelpers.h, строка 16 · prototype

```
void BakeDebugInfo(const FVTUploadTileBuffer & TileBuffer,int32 Width,int32 Height,int32 Border,EPixelFormat Format,int32 MipLevel)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359792)

Комментарий исходника

```
Bake a colored border of width pixels around the specified image.
If the pixel format is block compressed the width, height and borders will be rounded up to the nearest block size

If baking borders is not supported for this pixel format no borders will be baked.
```

<a id="sym-1359795"></a>

## UniformColorPixels

Source/Runtime/Engine/Private/VT/BlockCodingHelpers.h, строка 25 · prototype

```
bool UniformColorPixels(const FVTUploadTileBuffer & TileBuffer,int32 Width,int32 Height,EPixelFormat Format,const uint8 * Color)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359793)

Комментарий исходника

```
Fill a block with uniformely colored data. 
If the pixel format is block compressed the width, height will be rounded up to the nearest block size
- If the pixel format is compressed some loss may occur if the color can't be exactly represented
- If the pixel format is floating point the color will be scaled by 1/255
Not all formats may be supported we will return false in this case and fill the block with zeros
```

<a id="sym-1359796"></a>

## ULightMapVirtualTexture2D::ULightMapVirtualTexture2D

Source/Runtime/Engine/Private/VT/LightmapVirtualTexture.cpp, строка 8 · function

```
ULightMapVirtualTexture2D::ULightMapVirtualTexture2D(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–14

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в VirtualTextureStreaming значение true
12 Вызывает SetLayerForType(ELightMapVirtualTextureType::LightmapLayer0, 0u)
13 Вызывает SetLayerForType(ELightMapVirtualTextureType::LightmapLayer1, 1u)
```

<a id="sym-1359797"></a>

## ULightMapVirtualTexture2D::SetLayerForType

Source/Runtime/Engine/Private/VT/LightmapVirtualTexture.cpp, строка 16 · function

```
void ULightMapVirtualTexture2D::SetLayerForType(ELightMapVirtualTextureType InType,uint8 InLayer)
```

AST · строки 16–24

```
18 Объявляет — const int TypeIndex = (int)InType;
19 Цикл с условием — while (TypeIndex >= TypeToLayer.Num())
21   Вызывает TypeToLayer.Add(-1)
23 Записывает в TypeToLayer[TypeIndex] значение InLayer
```

<a id="sym-1359798"></a>

## ULightMapVirtualTexture2D::GetLayerForType

Source/Runtime/Engine/Private/VT/LightmapVirtualTexture.cpp, строка 26 · function

```
uint32 ULightMapVirtualTexture2D::GetLayerForType(ELightMapVirtualTextureType InType) const
```

AST · строки 26–30

```
28 Объявляет — const int TypeIndex = (int)InType;
29 Возвращает (TypeIndex >= TypeToLayer.Num()) ? ~0u : (uint32)TypeToLayer[TypeIndex]
```

<a id="sym-1359799"></a>

## __anond3431fd20102

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 29 · function

```
__anond3431fd20102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 29–31

```
28 Захват лямбды — []
30 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1359800"></a>

## MeshPaintVirtualTexture::IsSupported

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 66 · function

```
bool MeshPaintVirtualTexture::IsSupported(EShaderPlatform InShaderPlatform)
```

AST · строки 66–70

```
68 Объявляет — static FShaderPlatformCachedIniValue<bool> CPlatformVarMeshPaintVirtualTextureSupport(CVarMeshPaintVirtualTextureSupport.AsVariable());
69 Возвращает CPlatformVarMeshPaintVirtualTextureSupport.Get(InShaderPlatform) && UseVirtualTexturing(InShaderPlatform)
```

<a id="sym-1359801"></a>

## MeshPaintVirtualTexture::IsSupported

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 72 · function

```
bool MeshPaintVirtualTexture::IsSupported(ITargetPlatform const * InTargetPlatform)
```

AST · строки 72–88

```
74 Если (InTargetPlatform != nullptr)
76   Объявляет — TArray<FName> DesiredShaderFormats;
77   Вызывает InTargetPlatform->GetAllTargetedShaderFormats(DesiredShaderFormats)
78   Цикл — for (int32 FormatIndex = 0; FormatIndex < DesiredShaderFormats.Num(); FormatIndex++)
80     Объявляет — const EShaderPlatform ShaderPlatform = ShaderFormatToLegacyShaderPlatform(DesiredShaderFormats[FormatIndex]);
81     Если (IsSupported(ShaderPlatform))
83       Возвращает true
87 Возвращает false
```

<a id="sym-1359802"></a>

## MeshPaintVirtualTexture::IsEnabled

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 90 · function

```
bool MeshPaintVirtualTexture::IsEnabled()
```

Возвращает результат CVarMeshPaintVirtualTextureEnable.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает CVarMeshPaintVirtualTextureEnable.GetValueOnAnyThread()
```

<a id="sym-1359803"></a>

## MeshPaintVirtualTexture::UseCompressedTextureFormat

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 95 · function

```
bool MeshPaintVirtualTexture::UseCompressedTextureFormat()
```

Возвращает результат CVarMeshPaintVirtualTextureUseCompression.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает CVarMeshPaintVirtualTextureUseCompression.GetValueOnAnyThread()
```

<a id="sym-1359804"></a>

## MeshPaintVirtualTexture::GetTileSize

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 100 · function

```
uint32 MeshPaintVirtualTexture::GetTileSize()
```

AST · строки 100–103

```
102 Возвращает FVirtualTextureBuildSettings::ClampAndAlignTileSize(CVarMeshPaintVirtualTextureTileSize.GetValueOnAnyThread())
```

<a id="sym-1359805"></a>

## MeshPaintVirtualTexture::GetTileBorderSize

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 105 · function

```
uint32 MeshPaintVirtualTexture::GetTileBorderSize()
```

AST · строки 105–108

```
107 Возвращает FVirtualTextureBuildSettings::ClampAndAlignTileBorderSize(CVarMeshPaintVirtualTextureTileBorderSize.GetValueOnAnyThread())
```

<a id="sym-1359806"></a>

## MeshPaintVirtualTexture::GetMaximumTextureSize

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 110 · function

```
uint32 MeshPaintVirtualTexture::GetMaximumTextureSize()
```

AST · строки 110–114

```
113 Возвращает FMath::RoundUpToPowerOfTwo(FMath::Max((int32)GetTileSize(), CVarMeshPaintVirtualTextureMaxTextureSize.GetValueOnGameThread()))
```

<a id="sym-1359807"></a>

## MeshPaintVirtualTexture::GetAlignedTextureSize

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 116 · function

```
uint32 MeshPaintVirtualTexture::GetAlignedTextureSize(int32 InSize)
```

AST · строки 116–122

```
119 Объявляет — const uint32 SizePow2Aligned = FMath::RoundUpToPowerOfTwo((uint32)FMath::Max(InSize, 0));
121 Возвращает FMath::Clamp(SizePow2Aligned, GetTileSize(), GetMaximumTextureSize())
```

<a id="sym-1359808"></a>

## MeshPaintVirtualTexture::GetDefaultTextureSize

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 124 · function

```
uint32 MeshPaintVirtualTexture::GetDefaultTextureSize(int32 InNumVertices)
```

AST · строки 124–129

```
126 Объявляет — const int32 NumTexels = FMath::Max(InNumVertices * CVarMeshPaintVirtualTextureTexelsPerVertex.GetValueOnGameThread(), 0);
127 Объявляет — const int32 TextureSize = FMath::CeilToInt(FMath::Sqrt((float)NumTexels));
128 Возвращает GetAlignedTextureSize(TextureSize)
```

<a id="sym-1359809"></a>

## MeshPaintVirtualTexture::GetSceneUniformParams

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 137 · function

```
void MeshPaintVirtualTexture::GetSceneUniformParams(IAllocatedVirtualTexture * InAllocatedVT,FUniformParams & OutParams)
```

AST · строки 137–155

```
139 Записывает в OutParams.PageTableTexture значение InAllocatedVT->GetPageTableTexture(0)
140 Записывает в OutParams.PhysicalTexture значение InAllocatedVT->GetPhysicalTexture(0)
145 Объявляет — const uint32 vPageSize = InAllocatedVT->GetVirtualTileSize();
146 Объявляет — const uint32 PageBorderSize = InAllocatedVT->GetTileBorderSize();
147 Объявляет — const float RcpPhysicalTextureSize = 1.0f / float(InAllocatedVT->GetPhysicalTextureSize(0));
148 Объявляет — const uint32 pPageSize = vPageSize + PageBorderSize * 2u;
150 Записывает в OutParams.PackedUniform.X значение GetDefaultFallbackColor()
151 Записывает в OutParams.PackedUniform.Y значение FMath::AsUInt((float)vPageSize * RcpPhysicalTextureSize)
152 Записывает в OutParams.PackedUniform.Z значение FMath::AsUInt((float)PageBorderSize * RcpPhysicalTextureSize)
154 Записывает в OutParams.PackedUniform.W значение FMath::AsUInt((float)pPageSize * RcpPhysicalTextureSize)
```

<a id="sym-1359810"></a>

## MeshPaintVirtualTexture::AddAllocatedVT

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 165 · function

```
void MeshPaintVirtualTexture::AddAllocatedVT(IAllocatedVirtualTexture * InAllocatedVT)
```

AST · строки 165–177

```
167 Объявляет — UE::TScopeLock Lock(Mutex);
169 Объявляет — bool bAlreadyInSet = false;
170 Вызывает AllocatedVTs.Add(InAllocatedVT, &bAlreadyInSet)
173 Вызывает ensure(!bAlreadyInSet)
176 Вызывает GetSceneUniformParams(InAllocatedVT, Params)
```

<a id="sym-1359811"></a>

## MeshPaintVirtualTexture::RemoveAllocatedVT

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 180 · function

```
void MeshPaintVirtualTexture::RemoveAllocatedVT(const FVirtualTextureProducerHandle & InHandle,void * InBaton)
```

AST · строки 180–192

```
182 Объявляет — UE::TScopeLock Lock(Mutex);
184 Объявляет — const int32 Removed = AllocatedVTs.Remove((IAllocatedVirtualTexture*)InBaton);
185 Вызывает ensure(Removed == 1)
188 Если (AllocatedVTs.Num() == 0)
190   Записывает в Params значение {}
```

<a id="sym-1359812"></a>

## MeshPaintVirtualTexture::AcquireAllocatedVT_RenderThread

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 198 · function

```
IAllocatedVirtualTexture * MeshPaintVirtualTexture::AcquireAllocatedVT_RenderThread(FVirtualTexture2DResource * VTResource)
```

AST · строки 198–214

```
200 Объявляет — IAllocatedVirtualTexture* AllocatedVT = VTResource->GetAllocatedVT();
201 Если (AllocatedVT == nullptr)
203   Записывает в AllocatedVT значение VTResource->AcquireAllocatedVT()
204   Если (ensure(AllocatedVT))
207     Вызывает AddAllocatedVT(AllocatedVT)
209     Вызывает GetRendererModule().AddVirtualTextureProducerDestroyedCallback(AllocatedVT->GetProducerHandle(0), &RemoveAllocatedVT, AllocatedVT)
213 Возвращает AllocatedVT
```

<a id="sym-1359813"></a>

## MeshPaintVirtualTexture::AcquireAllocatedVT

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 216 · function

```
void MeshPaintVirtualTexture::AcquireAllocatedVT(FTextureResource * Resource)
```

AST · строки 216–226

```
218 Объявляет — FVirtualTexture2DResource* VTResource = Resource != nullptr ? Resource->GetVirtualTexture2DResource() : nullptr;
219 Если (VTResource)
221   Вызывает ENQUEUE_RENDER_COMMAND(AcquireVT)([VTResource](FRHICommandListImmediate& RHICmdList) { AcquireAllocatedVT_RenderThread(VTResource); })
```

<a id="sym-1359814"></a>

## MeshPaintVirtualTexture::AcquireAllocatedVT::__anond3431fd20202

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 222 · function

```
MeshPaintVirtualTexture::AcquireAllocatedVT::__anond3431fd20202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — [VTResource]
223 Вызывает AcquireAllocatedVT_RenderThread(VTResource)
```

<a id="sym-1359815"></a>

## MeshPaintVirtualTexture::GetUniformParams

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 228 · function

```
FUniformParams MeshPaintVirtualTexture::GetUniformParams()
```

AST · строки 228–236

```
230 Если (MeshPaintVirtualTexture::IsEnabled())
232   Объявляет — UE::TScopeLock Lock(Mutex);
233   Возвращает Params
235 Возвращает {}
```

<a id="sym-1359816"></a>

## MeshPaintVirtualTexture::GetTextureDescriptor

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 238 · function

```
FUintVector2 MeshPaintVirtualTexture::GetTextureDescriptor(FTextureResource * InTextureResource,uint32 InOptionalCoordinateIndex)
```

AST · строки 238–279

```
240 Объявляет — FUintVector2 Descriptor(0, 0);
242 Если (InTextureResource == nullptr)
244   Возвращает Descriptor
247 Если (!MeshPaintVirtualTexture::IsEnabled())
249   Возвращает Descriptor
252 Объявляет — FVirtualTexture2DResource* VTTextureResource = InTextureResource->GetVirtualTexture2DResource();
253 Если (VTTextureResource == nullptr)
255   Возвращает Descriptor
258 Объявляет — IAllocatedVirtualTexture* AllocatedVT = AcquireAllocatedVT_RenderThread(VTTextureResource);
259 Если (AllocatedVT == nullptr)
261   Возвращает Descriptor
264 Объявляет — const uint32 vPageX = AllocatedVT->GetVirtualPageX();
265 Объявляет — const uint32 vPageY = AllocatedVT->GetVirtualPageY();
266 Объявляет — const uint32 WidthInPages = AllocatedVT->GetWidthInTiles();
267 Объявляет — const uint32 HeightInPages = AllocatedVT->GetHeightInTiles();
268 Объявляет — const uint32 vPageTableMipBias = FMath::FloorLog2(AllocatedVT->GetVirtualTileSize());
269 Объявляет — const uint32 SpaceID = AllocatedVT->GetSpaceID();
270 Объявляет — const uint32 MaxLevel = AllocatedVT->GetMaxLevel();
271 Объявляет — const uint32 PageTable32Bit = AllocatedVT->GetPageTableFormat() == EVTPageTableFormat::UInt32 ? 1 : 0;
275 Записывает в Descriptor.X значение vPageX | (vPageY << 12) | (vPageTableMipBias << 24) | (SpaceID << 28)
276 Записывает в Descriptor.Y значение WidthInPages | (HeightInPages << 12) | (MaxLevel << 24) | PageTable32Bit << 28 | (InOptionalCoordinateIndex << 30)
278 Возвращает Descriptor
```

<a id="sym-1359817"></a>

## UMeshPaintVirtualTexture::UMeshPaintVirtualTexture

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 283 · function

```
UMeshPaintVirtualTexture::UMeshPaintVirtualTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 283–298

```
284 Инициализирует — : UTexture2D(ObjectInitializer)
286 Записывает в VirtualTextureStreaming значение true
289 Записывает в AddressX значение TA_Clamp
290 Записывает в AddressY значение TA_Clamp
292 Ветка препроцессора — #if WITH_EDITORONLY_DATA
293   Записывает в CompressionNone значение !MeshPaintVirtualTexture::UseCompressedTextureFormat()
296   Записывает в CompressionForceAlpha значение true
```

<a id="sym-1359818"></a>

## UMeshPaintVirtualTexture::GetVirtualTextureBuildSettings

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 300 · function

```
void UMeshPaintVirtualTexture::GetVirtualTextureBuildSettings(FVirtualTextureBuildSettings & OutSettings) const
```

AST · строки 300–307

```
305 Записывает в OutSettings.TileSize значение MeshPaintVirtualTexture::GetTileSize()
306 Записывает в OutSettings.TileBorderSize значение MeshPaintVirtualTexture::GetTileBorderSize()
```

<a id="sym-1359819"></a>

## UMeshPaintVirtualTexture::UpdateResourceWithParams

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 309 · function

```
void UMeshPaintVirtualTexture::UpdateResourceWithParams(EUpdateResourceFlags InFlags)
```

AST · строки 309–326

```
311 Вызывает Super::UpdateResourceWithParams(InFlags)
315 Вызывает MeshPaintVirtualTexture::AcquireAllocatedVT(GetResource())
319 Если (UPrimitiveComponent* PrimitiveComponent = OwningComponent.Get())
321   Вызывает PrimitiveComponent->MarkRenderStateDirty()
325 Вызывает OnResourceUpdated.Broadcast()
```

<a id="sym-1359820"></a>

## UMeshPaintVirtualTexture::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 330 · function

```
void UMeshPaintVirtualTexture::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 330–341

```
335 Если (!UseVirtualTexturing(TargetPlatform))
337   Завершает вызов без значения
340 Вызывает Super::BeginCacheForCookedPlatformData(TargetPlatform)
```

<a id="sym-1359821"></a>

## UMeshPaintVirtualTexture::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 343 · function

```
bool UMeshPaintVirtualTexture::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

AST · строки 343–351

```
345 Если (!UseVirtualTexturing(TargetPlatform))
347   Возвращает true
350 Возвращает Super::IsCachedCookedPlatformDataLoaded(TargetPlatform)
```

<a id="sym-1359822"></a>

## UMeshPaintVirtualTexture::ClearCachedCookedPlatformData

Source/Runtime/Engine/Private/VT/MeshPaintVirtualTexture.cpp, строка 353 · function

```
void UMeshPaintVirtualTexture::ClearCachedCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 353–361

```
355 Если (!UseVirtualTexturing(TargetPlatform))
357   Завершает вызов без значения
360 Вызывает Super::ClearCachedCookedPlatformData(TargetPlatform)
```

<a id="sym-1359823"></a>

## __anon2be2a3ed0111::FNullVirtualTextureProducer::GetNullProducerDescription

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 36 · function

```
void __anon2be2a3ed0111::FNullVirtualTextureProducer::GetNullProducerDescription(FVTProducerDescription & OutDesc)
```

AST · строки 36–49

```
38 Записывает в OutDesc.Dimensions значение 2
39 Записывает в OutDesc.TileSize значение 4
40 Записывает в OutDesc.TileBorderSize значение 0
41 Записывает в OutDesc.BlockWidthInTiles значение 1
42 Записывает в OutDesc.BlockHeightInTiles значение 1
43 Записывает в OutDesc.MaxLevel значение 1
44 Записывает в OutDesc.DepthInTiles значение 1
45 Записывает в OutDesc.WidthInBlocks значение 1
46 Записывает в OutDesc.HeightInBlocks значение 1
47 Записывает в OutDesc.NumTextureLayers значение 0
48 Записывает в OutDesc.NumPhysicalGroups значение 0
```

<a id="sym-1359824"></a>

## __anon2be2a3ed0111::FNullVirtualTextureProducer::IsPageStreamed

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 52 · function

```
bool __anon2be2a3ed0111::FNullVirtualTextureProducer::IsPageStreamed(uint8 vLevel,uint32 vAddress) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–55

```
54 Возвращает false
```

<a id="sym-1359825"></a>

## __anon2be2a3ed0111::FNullVirtualTextureProducer::RequestPageData

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 57 · function

```
FVTRequestPageResult __anon2be2a3ed0111::FNullVirtualTextureProducer::RequestPageData(FRHICommandListBase & RHICmdList,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,EVTRequestPagePriority Priority)
```

Возвращает результат FVTRequestPageResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–67

```
66 Возвращает FVTRequestPageResult()
```

<a id="sym-1359826"></a>

## __anon2be2a3ed0111::FNullVirtualTextureProducer::ProducePageData

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 69 · function

```
IVirtualTextureFinalizer * __anon2be2a3ed0111::FNullVirtualTextureProducer::ProducePageData(FRHICommandListBase & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,EVTProducePageFlags Flags,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,uint64 RequestHandle,const FVTProduceTargetLayer * TargetLayers)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 69–82

```
81 Возвращает nullptr
```

<a id="sym-1359827"></a>

## __anon2be2a3ed0211::GetPageTableTileCountLog2

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 100 · function

```
int32 __anon2be2a3ed0211::GetPageTableTileCountLog2(int32 TileCountLog2)
```

AST · строки 100–108

```
102 Вызывает check(TileCountLog2 <= GMaxAdaptiveSize)
103 Если (TileCountLog2 < GMinAdaptiveSize)
103   Возвращает TileCountLog2
105 Если (TileCountLog2 <= 14)
105   Возвращает 10
106 Если (TileCountLog2 <= 17)
106   Возвращает 11
107 Возвращает 12
```

<a id="sym-1359828"></a>

## __anon2be2a3ed0211::GetAdaptiveGridSizeLog2

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 111 · function

```
int32 __anon2be2a3ed0211::GetAdaptiveGridSizeLog2(int32 TileCountLog2)
```

AST · строки 111–116

```
113 Объявляет — const int32 AdaptiveLevels = TileCountLog2 - GetPageTableTileCountLog2(TileCountLog2);
114 Объявляет — const int32 BaseAdaptiveLevels = 2;
115 Возвращает AdaptiveLevels + BaseAdaptiveLevels
```

<a id="sym-1359829"></a>

## FRuntimeVirtualTextureRenderResource::FRuntimeVirtualTextureRenderResource

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 127 · function

```
FRuntimeVirtualTextureRenderResource::FRuntimeVirtualTextureRenderResource()
```

AST · строки 127–131

```
128 Инициализирует — : AllocatedVirtualTexture(nullptr) , AdaptiveVirtualTexture(nullptr)
130 Пустое тело функции.
```

<a id="sym-1359830"></a>

## FRuntimeVirtualTextureRenderResource::GetProducerHandle

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 134 · function

```
FVirtualTextureProducerHandle FRuntimeVirtualTextureRenderResource::GetProducerHandle() const
```

AST · строки 134–137

```
136 Возвращает ProducerHandle
```

<a id="sym-1359831"></a>

## FRuntimeVirtualTextureRenderResource::GetAllocatedVirtualTexture

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 140 · function

```
IAllocatedVirtualTexture * FRuntimeVirtualTextureRenderResource::GetAllocatedVirtualTexture() const
```

AST · строки 140–144

```
142 Вызывает checkSlow(IsInParallelRenderingThread())
143 Возвращает AdaptiveVirtualTexture != nullptr ? AdaptiveVirtualTexture->GetAllocatedVirtualTexture() : AllocatedVirtualTexture
```

<a id="sym-1359832"></a>

## FRuntimeVirtualTextureRenderResource::Init

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 155 · function

```
void FRuntimeVirtualTextureRenderResource::Init(IVirtualTexture * InProducer,FVTProducerDescription const & InProducerDesc,FResourceInitDesc const & InInitDesc)
```

AST · строки 155–178

```
157 Объявляет — FRuntimeVirtualTextureRenderResource* Resource = this;
159 Вызывает ENQUEUE_RENDER_COMMAND(FRuntimeVirtualTextureRenderResource_Init)( [Resource, InProducer, InProducerDesc, InInitDesc](FRHICommandList& RHICmdList) { FVirtualTextureProducerHandle OldProducerHandle = Resource->ProducerHandle; ReleaseVirtualTexture(Resource->AllocatedVirtualTexture); ReleaseVirtualTexture(Resource->AdaptiveVirtualTexture); Resource->ProducerHandle = GetRendererModule().RegisterVirtualTextureProducer(InProducerDesc, InProducer); FAllocatedVTDescription AllocatedVTDesc; FAdaptiveVTDescription AdaptiveVTDesc; const bool bAdaptive = FillVTDescriptions(Resource->ProducerHandle, InProducerDesc, InInitDesc, AllocatedVTDesc, AdaptiveVTDesc); // Only one or none of these should be allocated... Resource->AllocatedVirtualTexture = !bAdaptive ? AllocateVirtualTexture(RHICmdList, AllocatedVTDesc) : nullptr; Resource->AdaptiveVirtualTexture = bAdaptive ? AllocateAdaptiveVirtualTexture(RHICmdList, AllocatedVTDesc, AdaptiveVTDesc) : nullptr; // Release old producer after new one is created so that any destroy callbacks can access the new producer GetRendererModule().ReleaseVirtualTextureProducer(OldProducerHandle); })
```

<a id="sym-1359833"></a>

## FRuntimeVirtualTextureRenderResource::Init::__anon2be2a3ed0302

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 161 · function

```
FRuntimeVirtualTextureRenderResource::Init::__anon2be2a3ed0302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 161–177

```
160 Захват лямбды — [Resource, InProducer, InProducerDesc, InInitDesc]
162 Объявляет — FVirtualTextureProducerHandle OldProducerHandle = Resource->ProducerHandle;
163 Вызывает ReleaseVirtualTexture(Resource->AllocatedVirtualTexture)
164 Вызывает ReleaseVirtualTexture(Resource->AdaptiveVirtualTexture)
165 Записывает в Resource->ProducerHandle значение GetRendererModule().RegisterVirtualTextureProducer(InProducerDesc, InProducer)
167 Объявляет — FAllocatedVTDescription AllocatedVTDesc;
168 Объявляет — FAdaptiveVTDescription AdaptiveVTDesc;
169 Объявляет — const bool bAdaptive = FillVTDescriptions(Resource->ProducerHandle, InProducerDesc, InInitDesc, AllocatedVTDesc, AdaptiveVTDesc);
172 Записывает в Resource->AllocatedVirtualTexture значение !bAdaptive ? AllocateVirtualTexture(RHICmdList, AllocatedVTDesc) : nullptr
173 Записывает в Resource->AdaptiveVirtualTexture значение bAdaptive ? AllocateAdaptiveVirtualTexture(RHICmdList, AllocatedVTDesc, AdaptiveVTDesc) : nullptr
176 Вызывает GetRendererModule().ReleaseVirtualTextureProducer(OldProducerHandle)
```

<a id="sym-1359834"></a>

## FRuntimeVirtualTextureRenderResource::Release

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 181 · function

```
void FRuntimeVirtualTextureRenderResource::Release()
```

AST · строки 181–197

```
183 Объявляет — FVirtualTextureProducerHandle ProducerHandleToRelease = ProducerHandle;
184 Записывает в ProducerHandle значение FVirtualTextureProducerHandle()
185 Объявляет — IAdaptiveVirtualTexture* AdaptiveVirtualTextureToRelease = AdaptiveVirtualTexture;
186 Записывает в AdaptiveVirtualTexture значение nullptr
187 Объявляет — IAllocatedVirtualTexture* AllocatedVirtualTextureToRelease = AllocatedVirtualTexture;
188 Записывает в AllocatedVirtualTexture значение nullptr
190 Вызывает ENQUEUE_RENDER_COMMAND(FRuntimeVirtualTextureRenderResource_Release)( [ProducerHandleToRelease, AdaptiveVirtualTextureToRelease, AllocatedVirtualTextureToRelease](FRHICommandList& RHICmdList) { ReleaseVirtualTexture(AllocatedVirtualTextureToRelease); ReleaseVirtualTexture(AdaptiveVirtualTextureToRelease); GetRendererModule().ReleaseVirtualTextureProducer(ProducerHandleToRelease); })
```

<a id="sym-1359835"></a>

## FRuntimeVirtualTextureRenderResource::Release::__anon2be2a3ed0402

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 192 · function

```
FRuntimeVirtualTextureRenderResource::Release::__anon2be2a3ed0402(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 192–196

```
191 Захват лямбды — [ProducerHandleToRelease, AdaptiveVirtualTextureToRelease, AllocatedVirtualTextureToRelease]
193 Вызывает ReleaseVirtualTexture(AllocatedVirtualTextureToRelease)
194 Вызывает ReleaseVirtualTexture(AdaptiveVirtualTextureToRelease)
195 Вызывает GetRendererModule().ReleaseVirtualTextureProducer(ProducerHandleToRelease)
```

<a id="sym-1359836"></a>

## FRuntimeVirtualTextureRenderResource::FillVTDescriptions

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 201 · function

```
bool FRuntimeVirtualTextureRenderResource::FillVTDescriptions(FVirtualTextureProducerHandle const & InProducerHandle,FVTProducerDescription const & InProducerDesc,FResourceInitDesc const & InInitDesc,FAllocatedVTDescription & OutAllocatedVTDesc,FAdaptiveVTDescription & OutAdaptiveVTDesc)
```

AST · строки 201–232

```
205 Объявляет — const int32 MinTileCountLog2 = FMath::CeilLogTwo(FMath::Min(InProducerDesc.BlockWidthInTiles, InProducerDesc.BlockHeightInTiles));
206 Объявляет — const int32 MaxTileCountLog2 = FMath::CeilLogTwo(FMath::Max(InProducerDesc.BlockWidthInTiles, InProducerDesc.BlockHeightInTiles));
207 Объявляет — const bool bAdaptive = InInitDesc.bAdaptive && MaxTileCountLog2 >= GMinAdaptiveSize;
208 Объявляет — const int32 PageTableSizeLog2 = bAdaptive ? GetPageTableTileCountLog2(MaxTileCountLog2) : MaxTileCountLog2;
209 Объявляет — const int32 AdaptiveGridSizeLog2 = bAdaptive ? GetAdaptiveGridSizeLog2(MaxTileCountLog2) : 0;
210 Объявляет — const int32 MaxPrivateSpaceSize = FMath::Clamp<int32>(1 << PageTableSizeLog2, VIRTUALTEXTURE_MIN_PAGETABLE_SIZE, VIRTUALTEXTURE_MAX_PAGETABLE_SIZE);
211 Объявляет — const bool bPrivateSpace = bAdaptive || InInitDesc.bPrivateSpace;
213 Записывает в OutAllocatedVTDesc.Dimensions значение InProducerDesc.Dimensions
214 Записывает в OutAllocatedVTDesc.TileSize значение InProducerDesc.TileSize
215 Записывает в OutAllocatedVTDesc.TileBorderSize значение InProducerDesc.TileBorderSize
216 Записывает в OutAllocatedVTDesc.NumTextureLayers значение InProducerDesc.NumTextureLayers
217 Записывает в OutAllocatedVTDesc.bPrivateSpace значение bPrivateSpace
218 Записывает в OutAllocatedVTDesc.bShareDuplicateLayers значение InInitDesc.bSinglePhysicalSpace
219 Записывает в OutAllocatedVTDesc.MaxSpaceSize значение bPrivateSpace ? MaxPrivateSpaceSize : 0
221 Цикл — for (uint32 LayerIndex = 0u; LayerIndex < InProducerDesc.NumTextureLayers; ++LayerIndex)
223   Записывает в OutAllocatedVTDesc.ProducerHandle[LayerIndex] значение InProducerHandle
224   Записывает в OutAllocatedVTDesc.ProducerLayerIndex[LayerIndex] значение LayerIndex
227 Записывает в OutAdaptiveVTDesc.TileCountX значение InProducerDesc.BlockWidthInTiles
228 Записывает в OutAdaptiveVTDesc.TileCountY значение InProducerDesc.BlockHeightInTiles
229 Записывает в OutAdaptiveVTDesc.MaxAdaptiveLevel значение FMath::Max(MaxTileCountLog2 - AdaptiveGridSizeLog2, 0)
231 Возвращает bAdaptive
```

<a id="sym-1359837"></a>

## FRuntimeVirtualTextureRenderResource::AllocateVirtualTexture

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 235 · function

```
IAllocatedVirtualTexture * FRuntimeVirtualTextureRenderResource::AllocateVirtualTexture(FRHICommandListBase & RHICmdList,FAllocatedVTDescription const & InAllocatedVTDesc)
```

AST · строки 235–244

```
238 Объявляет — IAllocatedVirtualTexture* OutAllocatedVirtualTexture = nullptr;
239 Если (InAllocatedVTDesc.NumTextureLayers > 0)
241   Записывает в OutAllocatedVirtualTexture значение GetRendererModule().AllocateVirtualTexture(RHICmdList, InAllocatedVTDesc)
243 Возвращает OutAllocatedVirtualTexture
```

<a id="sym-1359838"></a>

## FRuntimeVirtualTextureRenderResource::ReleaseVirtualTexture

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 247 · function

```
void FRuntimeVirtualTextureRenderResource::ReleaseVirtualTexture(IAllocatedVirtualTexture * InAllocatedVirtualTexture)
```

AST · строки 247–253

```
249 Если (InAllocatedVirtualTexture != nullptr)
251   Вызывает GetRendererModule().DestroyVirtualTexture(InAllocatedVirtualTexture)
```

<a id="sym-1359839"></a>

## FRuntimeVirtualTextureRenderResource::AllocateAdaptiveVirtualTexture

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 256 · function

```
IAdaptiveVirtualTexture * FRuntimeVirtualTextureRenderResource::AllocateAdaptiveVirtualTexture(FRHICommandListBase & RHICmdList,FAllocatedVTDescription const & InAllocatedVTDesc,FAdaptiveVTDescription const & InAdaptiveVTDesc)
```

AST · строки 256–265

```
259 Объявляет — IAdaptiveVirtualTexture* OutAdaptiveVirtualTexture = nullptr;
260 Если (InAllocatedVTDesc.NumTextureLayers > 0)
262   Записывает в OutAdaptiveVirtualTexture значение GetRendererModule().AllocateAdaptiveVirtualTexture(RHICmdList, InAdaptiveVTDesc, InAllocatedVTDesc)
264 Возвращает OutAdaptiveVirtualTexture
```

<a id="sym-1359840"></a>

## FRuntimeVirtualTextureRenderResource::ReleaseVirtualTexture

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 268 · function

```
void FRuntimeVirtualTextureRenderResource::ReleaseVirtualTexture(IAdaptiveVirtualTexture * InAdaptiveVirtualTexture)
```

AST · строки 268–274

```
270 Если (InAdaptiveVirtualTexture != nullptr)
272   Вызывает GetRendererModule().DestroyAdaptiveVirtualTexture(InAdaptiveVirtualTexture)
```

<a id="sym-1359841"></a>

## URuntimeVirtualTexture::URuntimeVirtualTexture

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 283 · function

```
URuntimeVirtualTexture::URuntimeVirtualTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 283–293

```
284 Инициализирует — : Super(ObjectInitializer) , CustomMaterialData(FVector4f::Zero())
288 Если (!HasAnyFlags(RF_ClassDefaultObject) && FApp::CanEverRender())
290   Записывает в Resource значение new FRuntimeVirtualTextureRenderResource
291   Вызывает InitNullResource()
```

<a id="sym-1359842"></a>

## URuntimeVirtualTexture::~URuntimeVirtualTexture

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 295 · function

```
URuntimeVirtualTexture::~URuntimeVirtualTexture()
```

AST · строки 295–302

```
297 Если (Resource)
299   Вызывает Resource->Release()
300   Операция — delete Resource
```

<a id="sym-1359843"></a>

## URuntimeVirtualTexture::GetMaxTileCountLog2

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 304 · function

```
int32 URuntimeVirtualTexture::GetMaxTileCountLog2(bool InAdaptive)
```

Выбирает возвращаемое выражение по условию InAdaptive. При истинном условии вычисляется GMaxAdaptiveSize, при ложном — VIRTUALTEXTURE_LOG2_MAX_PAGETABLE_SIZE.

AST · строки 304–307

```
306 Возвращает InAdaptive ? GMaxAdaptiveSize : VIRTUALTEXTURE_LOG2_MAX_PAGETABLE_SIZE
```

<a id="sym-1359844"></a>

## URuntimeVirtualTexture::GetPageTableSize

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 309 · function

```
int32 URuntimeVirtualTexture::GetPageTableSize() const
```

AST · строки 309–314

```
311 Объявляет — const int32 ClampedTileCountLog2 = FMath::Clamp(TileCount, 0, GetMaxTileCountLog2(bAdaptive));
312 Объявляет — const int32 PageTableSizeLog2 = bAdaptive ? GetPageTableTileCountLog2(ClampedTileCountLog2) : ClampedTileCountLog2;
313 Возвращает 1 << PageTableSizeLog2
```

<a id="sym-1359845"></a>

## URuntimeVirtualTexture::GetProducerDescription

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 316 · function

```
void URuntimeVirtualTexture::GetProducerDescription(FVTProducerDescription & OutDesc,FInitSettings const & InitSettings,FTransform const & VolumeToWorld) const
```

AST · строки 316–374

```
318 Записывает в OutDesc.Name значение GetFName()
319 Записывает в OutDesc.FullNameHash значение GetTypeHash(GetName().ToLower())
320 Записывает в OutDesc.Dimensions значение 2
321 Записывает в OutDesc.DepthInTiles значение 1
322 Записывает в OutDesc.WidthInBlocks значение 1
323 Записывает в OutDesc.HeightInBlocks значение 1
326 Объявляет — const int32 TileSizeBias = UDeviceProfileManager::Get().GetActiveProfile()->GetTextureLODSettings()->GetTextureLODGroup(LODGroup).VirtualTextureTileSizeBias;
327 Записывает в OutDesc.TileSize значение GetClampedTileSize(TileSize + TileSizeBias)
329 Записывает в OutDesc.TileBorderSize значение GetTileBorderSize()
332 Объявляет — const int32 TileCountBiasFromLodGroup = UDeviceProfileManager::Get().GetActiveProfile()->GetTextureLODSettings()->GetTextureLODGroup(LODGroup).VirtualTextureTileCountBias;
333 Объявляет — const int32 MaxSizeInTiles = GetClampedTileCount(TileCount + TileCountBiasFromLodGroup + InitSettings.TileCountBias, bAdaptive);
336 Объявляет — const FVector VolumeSize = VolumeToWorld.GetScale3D();
337 Объявляет — const FVector::FReal VolumeSizeX = FMath::Max<FVector::FReal>(FMath::Abs(VolumeSize.X), 0.0001f);
338 Объявляет — const FVector::FReal VolumeSizeY = FMath::Max<FVector::FReal>(FMath::Abs(VolumeSize.Y), 0.0001f);
339 Объявляет — const float AspectRatioLog2 = FMath::Log2(VolumeSizeX / VolumeSizeY);
341 Объявляет — uint32 WidthInTiles, HeightInTiles;
342 Если (AspectRatioLog2 >= 0.f)
344   Записывает в WidthInTiles значение MaxSizeInTiles
345   Записывает в HeightInTiles значение FMath::Max(WidthInTiles >> FMath::RoundToInt(AspectRatioLog2), 1u)
347 Иначе
349   Записывает в HeightInTiles значение MaxSizeInTiles
350   Записывает в WidthInTiles значение FMath::Max(HeightInTiles >> FMath::RoundToInt(-AspectRatioLog2), 1u)
353 Записывает в OutDesc.BlockWidthInTiles значение WidthInTiles
354 Записывает в OutDesc.BlockHeightInTiles значение HeightInTiles
355 Записывает в OutDesc.MaxLevel значение FMath::Max((int32)FMath::CeilLogTwo(FMath::Max(OutDesc.BlockWidthInTiles, OutDesc.BlockHeightInTiles)) - GetRemoveLowMips(), 0)
357 Записывает в OutDesc.bContinuousUpdate значение bContinuousUpdate
361 Записывает в OutDesc.bRequiresSinglePhysicalPool значение true
363 Записывает в OutDesc.NumTextureLayers значение GetLayerCount()
364 Записывает в OutDesc.NumPhysicalGroups значение bSinglePhysicalSpace ? 1 : GetLayerCount()
366 Цикл — for (int32 Layer = 0; Layer < OutDesc.NumTextureLayers; Layer++)
368   Записывает в OutDesc.LayerFormat[Layer] значение GetLayerFormat(Layer)
369   Записывает в OutDesc.PhysicalGroupIndex[Layer] значение bSinglePhysicalSpace ? 0 : Layer
370   Записывает в OutDesc.bIsLayerSRGB[Layer] значение IsLayerSRGB(Layer)
373 Записывает в OutDesc.Priority значение GetPriority()
```

<a id="sym-1359846"></a>

## URuntimeVirtualTexture::GetLayerCount

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 376 · function

```
int32 URuntimeVirtualTexture::GetLayerCount(ERuntimeVirtualTextureMaterialType InMaterialType)
```

AST · строки 376–398

```
378 Выбор ветви — switch (InMaterialType)
380   Ветка ERuntimeVirtualTextureMaterialType::BaseColor
381   Ветка ERuntimeVirtualTextureMaterialType::Mask4
382   Ветка ERuntimeVirtualTextureMaterialType::WorldHeight
383   Ветка ERuntimeVirtualTextureMaterialType::Displacement
384     Возвращает 1
385   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular
386   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness
387     Возвращает 2
388   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg
389   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg
390     Возвращает 3
391   Ветка default
392     Выходит из ближайшего цикла или switch — break;
396 Вызывает check(false)
397 Возвращает 1
```

<a id="sym-1359847"></a>

## URuntimeVirtualTexture::GetLayerCount

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 400 · function

```
int32 URuntimeVirtualTexture::GetLayerCount() const
```

Возвращает результат GetLayerCount с аргументами MaterialType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–403

```
402 Возвращает GetLayerCount(MaterialType)
```

<a id="sym-1359848"></a>

## PlatformCompressedRVTFormat

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 405 · function

```
EPixelFormat PlatformCompressedRVTFormat(EPixelFormat Format)
```

AST · строки 405–433

```
407 Если (GPixelFormats[Format].Supported)
409   Возвращает Format
411 Иначе
411   Если (GPixelFormats[PF_ETC2_RGB].Supported)
413     Выбор ветви — switch(Format)
415       Ветка PF_DXT1
416         Записывает в Format значение PF_ETC2_RGB
417         Выходит из ближайшего цикла или switch — break;
418       Ветка PF_DXT5
419         Записывает в Format значение PF_ETC2_RGBA
420         Выходит из ближайшего цикла или switch — break;
421       Ветка PF_BC4
422         Записывает в Format значение PF_ETC2_R11_EAC
423         Выходит из ближайшего цикла или switch — break;
424       Ветка PF_BC5
425         Записывает в Format значение PF_ETC2_RG11_EAC
426         Выходит из ближайшего цикла или switch — break;
427       Ветка default
428         Вызывает check(false)
429     Операция — ;
432 Возвращает Format
```

<a id="sym-1359849"></a>

## PlatformLQCompressedFormat

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 435 · function

```
EPixelFormat PlatformLQCompressedFormat(bool bRequireAlpha)
```

AST · строки 435–441

```
437 Объявляет — const EPixelFormat LQFormat = bRequireAlpha ? PF_B5G5R5A1_UNORM : PF_R5G6B5_UNORM;
438 Объявляет — const EPixelFormat HQFormat = bRequireAlpha ? PF_DXT5 : PF_DXT1;
439 Объявляет — bool bLQFormatSupported = GPixelFormats[PF_B5G5R5A1_UNORM].Supported && GPixelFormats[PF_R5G6B5_UNORM].Supported;
440 Возвращает bLQFormatSupported? LQFormat : HQFormat
```

<a id="sym-1359850"></a>

## URuntimeVirtualTexture::GetLayerFormat

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 443 · function

```
EPixelFormat URuntimeVirtualTexture::GetLayerFormat(int32 LayerIndex) const
```

AST · строки 443–498

```
445 Если (LayerIndex == 0)
447   Выбор ветви — switch (MaterialType)
449     Ветка ERuntimeVirtualTextureMaterialType::BaseColor
450       Возвращает bCompressTextures ? PlatformCompressedRVTFormat(PF_DXT1) : PF_B8G8R8A8
451     Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness
452       Возвращает bCompressTextures ? (bUseLowQualityCompression? PlatformLQCompressedFormat(false) : PlatformCompressedRVTFormat(PF_DXT1)) : PF_B8G8R8A8
453     Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular
454     Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg
455     Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg
456       Возвращает bCompressTextures ? PlatformCompressedRVTFormat(PF_DXT5) : PF_B8G8R8A8
457     Ветка ERuntimeVirtualTextureMaterialType::Mask4
458       Возвращает bCompressTextures ? PlatformCompressedRVTFormat(PF_DXT5) : PF_B8G8R8A8
459     Ветка ERuntimeVirtualTextureMaterialType::WorldHeight
460       Возвращает PF_G16
461     Ветка ERuntimeVirtualTextureMaterialType::Displacement
462       Возвращает bCompressTextures ? PlatformCompressedRVTFormat(PF_BC4) : PF_G16
463     Ветка default
464       Выходит из ближайшего цикла или switch — break;
467 Иначе
467   Если (LayerIndex == 1)
469     Выбор ветви — switch (MaterialType)
471       Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness
472         Возвращает bCompressTextures ? (bUseLowQualityCompression ? PlatformLQCompressedFormat(false) : PlatformCompressedRVTFormat(PF_DXT5)) : PF_B8G8R8A8
473       Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular
474         Возвращает bCompressTextures ? PlatformCompressedRVTFormat(PF_DXT5) : PF_B8G8R8A8
475       Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg
476       Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg
477         Возвращает bCompressTextures ? PlatformCompressedRVTFormat(PF_BC5) : PF_B8G8R8A8
478       Ветка default
479         Выходит из ближайшего цикла или switch — break;
482   Иначе
482     Если (LayerIndex == 2)
484       Выбор ветви — switch (MaterialType)
486         Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg
487           Возвращает bCompressTextures ? PlatformCompressedRVTFormat(PF_DXT1) : PF_B8G8R8A8
488         Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg
489           Возвращает bCompressTextures ? PlatformCompressedRVTFormat(PF_DXT5) : PF_B8G8R8A8
490         Ветка default
491           Выходит из ближайшего цикла или switch — break;
496 Вызывает check(false)
497 Возвращает PF_B8G8R8A8
```

<a id="sym-1359851"></a>

## URuntimeVirtualTexture::IsLayerSRGB

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 500 · function

```
bool URuntimeVirtualTexture::IsLayerSRGB(int32 LayerIndex) const
```

AST · строки 500–525

```
502 Выбор ветви — switch (MaterialType)
504   Ветка ERuntimeVirtualTextureMaterialType::BaseColor
505   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular
507     Возвращает LayerIndex == 0
508   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness
510   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg
511   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg
513   Ветка ERuntimeVirtualTextureMaterialType::Mask4
514   Ветка ERuntimeVirtualTextureMaterialType::WorldHeight
515   Ветка ERuntimeVirtualTextureMaterialType::Displacement
517     Возвращает false
518   Ветка default
519     Выходит из ближайшего цикла или switch — break;
523 Вызывает check(false)
524 Возвращает false
```

<a id="sym-1359852"></a>

## URuntimeVirtualTexture::IsLayerYCoCg

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 527 · function

```
bool URuntimeVirtualTexture::IsLayerYCoCg(int32 LayerIndex) const
```

AST · строки 527–538

```
529 Выбор ветви — switch (MaterialType)
531   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg
532   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg
533     Возвращает LayerIndex == 0
534   Ветка default
535     Выходит из ближайшего цикла или switch — break;
537 Возвращает false
```

<a id="sym-1359853"></a>

## URuntimeVirtualTexture::GetProducerHandle

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 540 · function

```
FVirtualTextureProducerHandle URuntimeVirtualTexture::GetProducerHandle() const
```

AST · строки 540–543

```
542 Возвращает Resource ? Resource->GetProducerHandle() : FVirtualTextureProducerHandle()
```

<a id="sym-1359854"></a>

## URuntimeVirtualTexture::GetAllocatedVirtualTexture

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 545 · function

```
IAllocatedVirtualTexture * URuntimeVirtualTexture::GetAllocatedVirtualTexture() const
```

AST · строки 545–548

```
547 Возвращает Resource ? Resource->GetAllocatedVirtualTexture() : nullptr
```

<a id="sym-1359855"></a>

## URuntimeVirtualTexture::GetUniformParameter

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 550 · function

```
FVector4 URuntimeVirtualTexture::GetUniformParameter(int32 Index) const
```

AST · строки 550–564

```
552 Выбор ветви — switch (Index)
554   Ветка ERuntimeVirtualTextureShaderUniform_WorldToUVTransform0
554     Возвращает WorldToUVTransformParameters[0]
555   Ветка ERuntimeVirtualTextureShaderUniform_WorldToUVTransform1
555     Возвращает WorldToUVTransformParameters[1]
556   Ветка ERuntimeVirtualTextureShaderUniform_WorldToUVTransform2
556     Возвращает WorldToUVTransformParameters[2]
557   Ветка ERuntimeVirtualTextureShaderUniform_WorldHeightUnpack
557     Возвращает WorldHeightUnpackParameter
558   Ветка default
559     Выходит из ближайшего цикла или switch — break;
562 Вызывает check(0)
563 Возвращает FVector4(ForceInitToZero)
```

<a id="sym-1359856"></a>

## URuntimeVirtualTexture::GetUniformParameterType

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 566 · function

```
UE::Shader::EValueType URuntimeVirtualTexture::GetUniformParameterType(int32 Index)
```

AST · строки 566–580

```
568 Выбор ветви — switch (Index)
570   Ветка ERuntimeVirtualTextureShaderUniform_WorldToUVTransform0
570     Возвращает UE::Shader::EValueType::Double3
571   Ветка ERuntimeVirtualTextureShaderUniform_WorldToUVTransform1
571     Возвращает UE::Shader::EValueType::Float3
572   Ветка ERuntimeVirtualTextureShaderUniform_WorldToUVTransform2
572     Возвращает UE::Shader::EValueType::Float3
573   Ветка ERuntimeVirtualTextureShaderUniform_WorldHeightUnpack
573     Возвращает UE::Shader::EValueType::Float2
574   Ветка default
575     Выходит из ближайшего цикла или switch — break;
578 Вызывает check(0)
579 Возвращает UE::Shader::EValueType::Float4
```

<a id="sym-1359857"></a>

## URuntimeVirtualTexture::GetPriority

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 582 · function

```
EVTProducerPriority URuntimeVirtualTexture::GetPriority() const
```

AST · строки 582–585

```
584 Возвращает bUseCustomPriority ? CustomPriority : GetDefaultPriority()
```

<a id="sym-1359858"></a>

## URuntimeVirtualTexture::GetDefaultPriority

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 587 · function

```
EVTProducerPriority URuntimeVirtualTexture::GetDefaultPriority() const
```

AST · строки 587–608

```
589 Выбор ветви — switch (MaterialType)
591   Ветка ERuntimeVirtualTextureMaterialType::BaseColor
592   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness
593   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular
594   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg
595   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg
596     Возвращает EVTProducerPriority::High
597   Ветка ERuntimeVirtualTextureMaterialType::Mask4
598     Возвращает EVTProducerPriority::BelowNormal
599   Ветка ERuntimeVirtualTextureMaterialType::WorldHeight
600     Возвращает EVTProducerPriority::Low
601   Ветка ERuntimeVirtualTextureMaterialType::Displacement
602     Возвращает EVTProducerPriority::Lower
603   Ветка default
604     Вызывает checkNoEntry()
607 Возвращает EVTProducerPriority::Normal
```

<a id="sym-1359859"></a>

## URuntimeVirtualTexture::Initialize

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 610 · function

```
void URuntimeVirtualTexture::Initialize(IVirtualTexture * InProducer,FVTProducerDescription const & InProducerDesc,FTransform const & InVolumeToWorld,FBox const & InWorldBounds,FOnReInitDelegate InDelegate)
```

AST · строки 610–623

```
612 Вызывает OnReInitDelegate.ExecuteIfBound()
613 Записывает в OnReInitDelegate значение InDelegate
615 Записывает в WorldToUVTransformParameters[0] значение InVolumeToWorld.GetTranslation()
616 Записывает в WorldToUVTransformParameters[1] значение InVolumeToWorld.GetUnitAxis(EAxis::X) * 1.f / InVolumeToWorld.GetScale3D().X
617 Записывает в WorldToUVTransformParameters[2] значение InVolumeToWorld.GetUnitAxis(EAxis::Y) * 1.f / InVolumeToWorld.GetScale3D().Y
619 Объявляет — const FVector::FReal HeightRange = FMath::Max<FVector::FReal>(InWorldBounds.Max.Z - InWorldBounds.Min.Z, 1.f);
620 Записывает в WorldHeightUnpackParameter значение FVector4(HeightRange, InWorldBounds.Min.Z, 0.f, 0.f)
622 Вызывает InitResource(InProducer, InProducerDesc)
```

<a id="sym-1359860"></a>

## URuntimeVirtualTexture::Initialize

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 625 · function

```
void URuntimeVirtualTexture::Initialize(IVirtualTexture * InProducer,FVTProducerDescription const & InProducerDesc,FTransform const & InVolumeToWorld,FBox const & InWorldBounds)
```

Передаёт управление Initialize с аргументами InProducer, InProducerDesc, InVolumeToWorld, InWorldBounds, {}. Сам вызов записан как отдельная инструкция.

AST · строки 625–628

```
627 Вызывает Initialize(InProducer, InProducerDesc, InVolumeToWorld, InWorldBounds, {})
```

<a id="sym-1359861"></a>

## URuntimeVirtualTexture::Release

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 630 · function

```
void URuntimeVirtualTexture::Release()
```

AST · строки 630–635

```
632 Записывает в OnReInitDelegate значение {}
634 Вызывает InitNullResource()
```

<a id="sym-1359862"></a>

## URuntimeVirtualTexture::InitResource

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 637 · function

```
void URuntimeVirtualTexture::InitResource(IVirtualTexture * InProducer,FVTProducerDescription const & InProducerDesc)
```

AST · строки 637–645

```
639 Объявляет — FRuntimeVirtualTextureRenderResource::FResourceInitDesc InitDesc;
640 Записывает в InitDesc.bSinglePhysicalSpace значение bSinglePhysicalSpace
641 Записывает в InitDesc.bPrivateSpace значение bPrivateSpace
642 Записывает в InitDesc.bAdaptive значение bAdaptive
644 Вызывает Resource->Init(InProducer, InProducerDesc, InitDesc)
```

<a id="sym-1359863"></a>

## URuntimeVirtualTexture::InitNullResource

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 647 · function

```
void URuntimeVirtualTexture::InitNullResource()
```

AST · строки 647–657

```
649 Если (FApp::CanEverRender() && !HasAnyFlags(RF_ClassDefaultObject))
651   Объявляет — FNullVirtualTextureProducer* Producer = new FNullVirtualTextureProducer;
652   Объявляет — FVTProducerDescription ProducerDesc;
653   Вызывает FNullVirtualTextureProducer::GetNullProducerDescription(ProducerDesc)
654   Объявляет — FRuntimeVirtualTextureRenderResource::FResourceInitDesc InitDesc;
655   Вызывает Resource->Init(Producer, ProducerDesc, InitDesc)
```

<a id="sym-1359864"></a>

## URuntimeVirtualTexture::GetAssetRegistryTags

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 659 · function

```
void URuntimeVirtualTexture::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 659–664

```
661 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
662 Вызывает Super::GetAssetRegistryTags(OutTags)
663 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1359865"></a>

## URuntimeVirtualTexture::GetAssetRegistryTags

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 666 · function

```
void URuntimeVirtualTexture::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 666–674

```
668 Вызывает Super::GetAssetRegistryTags(Context)
670 Вызывает Context.AddTag(FAssetRegistryTag("Size", FString::FromInt(GetSize()), FAssetRegistryTag::TT_Numerical))
671 Вызывает Context.AddTag(FAssetRegistryTag("TileCount", FString::FromInt(GetTileCount()), FAssetRegistryTag::TT_Numerical))
672 Вызывает Context.AddTag(FAssetRegistryTag("TileSize", FString::FromInt(GetTileSize()), FAssetRegistryTag::TT_Numerical))
673 Вызывает Context.AddTag(FAssetRegistryTag("TileBorderSize", FString::FromInt(GetTileBorderSize()), FAssetRegistryTag::TT_Numerical))
```

<a id="sym-1359866"></a>

## URuntimeVirtualTexture::PostLoad

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 676 · function

```
void URuntimeVirtualTexture::PostLoad()
```

AST · строки 676–691

```
679 Если (Size_DEPRECATED >= 0)
681   Объявляет — int32 OldSize = 1 << FMath::Clamp(Size_DEPRECATED + 10, 10, 18);
682   Объявляет — int32 TileCountFromSize = FMath::Max(OldSize / GetTileSize(), 1);
683   Записывает в TileCount значение FMath::FloorLog2(TileCountFromSize)
684   Записывает в Size_DEPRECATED значение -1
688 Записывает в StreamingTexture_DEPRECATED значение nullptr
690 Вызывает Super::PostLoad()
```

<a id="sym-1359867"></a>

## URuntimeVirtualTexture::PostEditChangeProperty

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 695 · function

```
void URuntimeVirtualTexture::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 695–707

```
697 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
700 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URuntimeVirtualTexture, bAdaptive))
702   Записывает в TileCount значение FMath::Min(TileCount, GetMaxTileCountLog2(bAdaptive))
705 Вызывает RuntimeVirtualTexture::NotifyComponents(this)
706 Вызывает RuntimeVirtualTexture::NotifyPrimitives(this)
```

<a id="sym-1359868"></a>

## RuntimeVirtualTexture::CreateStreamingTextureProducer

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 713 · function

```
IVirtualTexture * RuntimeVirtualTexture::CreateStreamingTextureProducer(UVirtualTexture2D * InStreamingTexture,FVTProducerDescription const & InOwnerProducerDesc,FVTProducerDescription & OutStreamingProducerDesc)
```

AST · строки 713–758

```
718 Записывает в OutStreamingProducerDesc значение InOwnerProducerDesc
720 Если (InStreamingTexture != nullptr)
722   Записывает в OutStreamingProducerDesc.Name значение InStreamingTexture->GetFName()
724   Объявляет — FTexturePlatformData* StreamingTextureData = InStreamingTexture->GetPlatformData();
725   Если (ensure(StreamingTextureData != nullptr))
727     Объявляет — FVirtualTextureBuiltData* VTData = StreamingTextureData->VTData;
728     Если (ensure(VTData != nullptr))
730       Вызывает ensure(InOwnerProducerDesc.TileSize == VTData->TileSize)
731       Вызывает ensure(InOwnerProducerDesc.TileBorderSize == VTData->TileBorderSize)
732       Вызывает ensure(VTData->GetNumMips() > 0)
735       Объявляет — const uint32 BlockWidthInTiles = VTData->GetWidthInTiles();
736       Объявляет — const uint32 BlockHeightInTiles = VTData->GetHeightInTiles();
737       Объявляет — const uint32 NumLevels = FMath::CeilLogTwo(FMath::Max(BlockWidthInTiles, BlockHeightInTiles));
738       Объявляет — const uint32 NumOwnerLevels = FMath::CeilLogTwo(FMath::Max(InOwnerProducerDesc.BlockWidthInTiles, InOwnerProducerDesc.BlockHeightInTiles));
741       Объявляет — const uint32 FirstMipToUse = NumLevels > NumOwnerLevels ? NumLevels - NumOwnerLevels : 0;
743       Записывает в OutStreamingProducerDesc.BlockWidthInTiles значение BlockWidthInTiles >> FirstMipToUse
744       Записывает в OutStreamingProducerDesc.BlockHeightInTiles значение BlockHeightInTiles >> FirstMipToUse
745       Записывает в OutStreamingProducerDesc.MaxLevel значение NumLevels - FirstMipToUse
747       Цикл — for (uint32 LayerIndex = 0u; LayerIndex < VTData->GetNumLayers(); ++LayerIndex)
749         Записывает в OutStreamingProducerDesc.LayerFallbackColor[LayerIndex] значение VTData->LayerFallbackColors[LayerIndex]
752       Возвращает new FUploadingVirtualTexture(InStreamingTexture->GetFName(), VTData, FirstMipToUse)
757 Возвращает nullptr
```

<a id="sym-1359869"></a>

## RuntimeVirtualTexture::BindStreamingTextureProducer

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 760 · function

```
IVirtualTexture * RuntimeVirtualTexture::BindStreamingTextureProducer(IVirtualTexture * InProducer,IVirtualTexture * InStreamingProducer,int32 InTransitionLevel)
```

AST · строки 760–766

```
765 Возвращает (InStreamingProducer == nullptr) ? InProducer : new FVirtualTextureLevelRedirector(InProducer, InStreamingProducer, InTransitionLevel)
```

<a id="sym-1359870"></a>

## RuntimeVirtualTexture::IsMaterialTypeSupported

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 768 · function

```
bool RuntimeVirtualTexture::IsMaterialTypeSupported(ERuntimeVirtualTextureMaterialType InMaterialType,EShaderPlatform InPlatform)
```

AST · строки 768–798

```
770 Объявляет — static FShaderPlatformCachedIniValue<bool> CPlatformVarRVTEnableBaseColor(CVarRVTEnableBaseColor.AsVariable());
771 Объявляет — static FShaderPlatformCachedIniValue<bool> CPlatformVarRVTEnableBaseColorRoughness(CVarRVTEnableBaseColorRoughness.AsVariable());
772 Объявляет — static FShaderPlatformCachedIniValue<bool> CPlatformVarRVTEnableBaseColorSpecular(CVarRVTEnableBaseColorSpecular.AsVariable());
773 Объявляет — static FShaderPlatformCachedIniValue<bool> CPlatformVarRVTEnableMask4(CVarRVTEnableMask4.AsVariable());
774 Объявляет — static FShaderPlatformCachedIniValue<bool> CPlatformVarRVTEnableWorldHeight(CVarRVTEnableWorldHeight.AsVariable());
775 Объявляет — static FShaderPlatformCachedIniValue<bool> CPlatformVarRVTEnableDisplacement(CVarRVTEnableDisplacement.AsVariable());
777 Выбор ветви — switch (InMaterialType)
779   Ветка ERuntimeVirtualTextureMaterialType::BaseColor
780     Возвращает CPlatformVarRVTEnableBaseColor.Get(InPlatform)
781   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness
782     Возвращает CPlatformVarRVTEnableBaseColorRoughness.Get(InPlatform)
783   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular
784   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg
785   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg
786     Возвращает CPlatformVarRVTEnableBaseColorSpecular.Get(InPlatform)
787   Ветка ERuntimeVirtualTextureMaterialType::Mask4
788     Возвращает CPlatformVarRVTEnableMask4.Get(InPlatform)
789   Ветка ERuntimeVirtualTextureMaterialType::WorldHeight
790     Возвращает CPlatformVarRVTEnableWorldHeight.Get(InPlatform)
791   Ветка ERuntimeVirtualTextureMaterialType::Displacement
792     Возвращает CPlatformVarRVTEnableDisplacement.Get(InPlatform)
793   Ветка default
794     Вызывает checkNoEntry()
797 Возвращает false
```

<a id="sym-1359871"></a>

## RuntimeVirtualTexture::IsMaterialTypeSupported

Source/Runtime/Engine/Private/VT/RuntimeVirtualTexture.cpp, строка 800 · function

```
bool RuntimeVirtualTexture::IsMaterialTypeSupported(ERuntimeVirtualTextureMaterialType MaterialType)
```

AST · строки 800–803

```
802 Возвращает IsMaterialTypeSupported(MaterialType, GetFeatureLevelShaderPlatform(GMaxRHIFeatureLevel))
```

<a id="sym-1359872"></a>

## RuntimeVirtualTexture::NotifyComponents

Source/Runtime/Engine/Private/VT/RuntimeVirtualTextureNotify.cpp, строка 13 · function

```
void RuntimeVirtualTexture::NotifyComponents(URuntimeVirtualTexture const * VirtualTexture)
```

AST · строки 13–22

```
15 Цикл — for (TObjectIterator<URuntimeVirtualTextureComponent> It; It; ++It)
17   Если (It->GetVirtualTexture() == VirtualTexture)
19     Вызывает It->MarkRenderStateDirty()
```

<a id="sym-1359873"></a>

## RuntimeVirtualTexture::NotifyPrimitives

Source/Runtime/Engine/Private/VT/RuntimeVirtualTextureNotify.cpp, строка 24 · function

```
void RuntimeVirtualTexture::NotifyPrimitives(URuntimeVirtualTexture const * VirtualTexture)
```

AST · строки 24–37

```
26 Цикл — for (TObjectIterator<UPrimitiveComponent> It; It; ++It)
28   Перебор — for (URuntimeVirtualTexture* ItVirtualTexture : It->GetRuntimeVirtualTextures())
30     Если (ItVirtualTexture == VirtualTexture)
32       Вызывает It->MarkRenderStateDirty()
33       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1359874"></a>

## RuntimeVirtualTexture::NotifyComponents

Source/Runtime/Engine/Private/VT/RuntimeVirtualTextureNotify.h, строка 16 · prototype

```
void RuntimeVirtualTexture::NotifyComponents(URuntimeVirtualTexture const * VirtualTexture)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359872)

Комментарий исходника

```
Find any URuntimeVirtualTextureComponent that reference this virtual texture and mark them dirty.
We need to do this after editing the URuntimeVirtualTexture settings.
```

<a id="sym-1359875"></a>

## RuntimeVirtualTexture::NotifyPrimitives

Source/Runtime/Engine/Private/VT/RuntimeVirtualTextureNotify.h, строка 22 · prototype

```
void RuntimeVirtualTexture::NotifyPrimitives(URuntimeVirtualTexture const * VirtualTexture)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359873)

Комментарий исходника

```
Find any primitive components that render to this virtual texture and mark them dirty.
We need to do this after editing the URuntimeVirtualTexture settings.
```

<a id="sym-1359876"></a>

## ARuntimeVirtualTextureVolume::ARuntimeVirtualTextureVolume

Source/Runtime/Engine/Private/VT/RuntimeVirtualTextureVolume.cpp, строка 12 · function

```
ARuntimeVirtualTextureVolume::ARuntimeVirtualTextureVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–32

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в RootComponent значение VirtualTextureComponent = CreateDefaultSubobject<URuntimeVirtualTextureComponent>(TEXT("VirtualTextureComponent"))
17 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19   Записывает в Box значение CreateDefaultSubobject<UBoxComponent>(TEXT("Bounds"))
20   Вызывает Box->SetBoxExtent(FVector(.5f, .5f, .5f), false)
21   Вызывает Box->SetRelativeTransform(FTransform(FVector(.5f, .5f, .5f)))
22   Записывает в Box->bDrawOnlyIfSelected значение true
23   Вызывает Box->SetIsVisualizationComponent(true)
24   Вызывает Box->SetCollisionEnabled(ECollisionEnabled::NoCollision)
25   Вызывает Box->SetCanEverAffectNavigation(false)
26   Записывает в Box->CanCharacterStepUpOn значение ECanBeCharacterBase::ECB_No
27   Вызывает Box->SetGenerateOverlapEvents(false)
28   Вызывает Box->SetupAttachment(VirtualTextureComponent)
30   Записывает в bIsSpatiallyLoaded значение false
```

<a id="sym-1359877"></a>

## ARuntimeVirtualTextureVolume::Serialize

Source/Runtime/Engine/Private/VT/RuntimeVirtualTextureVolume.cpp, строка 34 · function

```
void ARuntimeVirtualTextureVolume::Serialize(FArchive & Ar)
```

AST · строки 34–45

```
36 Вызывает Super::Serialize(Ar)
38 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
39 Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::FixupRuntimeVirtualTextureVolume)
42   Объявляет — const FTransform TransformFix(FRotator(0, 0, 0), FVector(-.5f, -.5f, -1.f), FVector(1.f, 1.f, 2.f));
43   Вызывает VirtualTextureComponent->SetRelativeTransform(TransformFix * VirtualTextureComponent->GetRelativeTransform())
```

<a id="sym-1359878"></a>

## GetAsyncIOPriority

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.cpp, строка 46 · function

```
EAsyncIOPriorityAndFlags GetAsyncIOPriority(EVTRequestPagePriority Priority)
```

AST · строки 46–54

```
48 Выбор ветви — switch (Priority)
50   Ветка EVTRequestPagePriority::High
50     Возвращает (EAsyncIOPriorityAndFlags)GVirtualTextureIOPriority_HighPagePri | EAsyncIOPriorityAndFlags::AIOP_FLAG_DONTCACHE
51   Ветка EVTRequestPagePriority::Normal
51     Возвращает (EAsyncIOPriorityAndFlags)GVirtualTextureIOPriority_NormalPagePri | EAsyncIOPriorityAndFlags::AIOP_FLAG_DONTCACHE
52   Ветка default
52     Вызывает check(false)
52     Возвращает (EAsyncIOPriorityAndFlags)GVirtualTextureIOPriority_NormalPagePri | EAsyncIOPriorityAndFlags::AIOP_FLAG_DONTCACHE
```

<a id="sym-1359879"></a>

## FUploadingVirtualTexture::FUploadingVirtualTexture

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.cpp, строка 60 · function

```
FUploadingVirtualTexture::FUploadingVirtualTexture(const FName & InName,FVirtualTextureBuiltData * InData,int32 InFirstMipToUse)
```

AST · строки 60–74

```
61 Инициализирует — : Name(InName) , Data(InData) , FirstMipOffset(InFirstMipToUse)
65 Вызывает HandlePerChunk.AddDefaulted(InData->Chunks.Num())
66 Вызывает CodecPerChunk.AddDefaulted(InData->Chunks.Num())
67 Вызывает InvalidChunks.Init(false, InData->Chunks.Num())
69 Записывает в StreamingManager значение &IStreamingManager::Get().GetVirtualTextureStreamingManager()
71 Вызывает INC_MEMORY_STAT_BY(STAT_TotalHeaderSize, InData->GetMemoryFootprint())
72 Вызывает INC_DWORD_STAT_BY(STAT_TotalDiskSize, InData->GetDiskMemoryFootprint() / (1024 * 1024))
73 Вызывает INC_DWORD_STAT_BY(STAT_NumTileHeaders, InData->GetNumTileHeaders())
```

<a id="sym-1359880"></a>

## FUploadingVirtualTexture::~FUploadingVirtualTexture

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.cpp, строка 76 · function

```
FUploadingVirtualTexture::~FUploadingVirtualTexture()
```

AST · строки 76–96

```
78 Вызывает check(Data)
79 Вызывает DEC_MEMORY_STAT_BY(STAT_TotalHeaderSize, Data->GetMemoryFootprint())
80 Вызывает DEC_DWORD_STAT_BY(STAT_TotalDiskSize, Data->GetDiskMemoryFootprint() / (1024 * 1024))
81 Вызывает DEC_DWORD_STAT_BY(STAT_NumTileHeaders, Data->GetNumTileHeaders())
83 Перебор — for (TUniquePtr<FVirtualTextureCodec>& Codec : CodecPerChunk)
85   Если (Codec)
87     Вызывает Codec->Unlink()
88     Вызывает Codec.Reset()
92 Ветка препроцессора — #if WITH_EDITOR
94   Вызывает GetVirtualTextureChunkDDCCache()->WaitFlushRequests_AnyThread()
```

<a id="sym-1359881"></a>

## FUploadingVirtualTexture::GetLocalMipBias

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.cpp, строка 98 · function

```
uint32 FUploadingVirtualTexture::GetLocalMipBias(uint8 vLevel,uint32 vAddress) const
```

AST · строки 98–125

```
100 Обновляет vLevel операцией += с FirstMipOffset
102 Объявляет — const uint32 NumMips = Data->NumMips;
103 Объявляет — uint32 Current_vLevel = vLevel;
104 Объявляет — uint32 Current_vAddress = vAddress;
105 Цикл с условием — while (Current_vLevel < NumMips)
107   Если (!Data->IsValidAddress(Current_vLevel, Current_vAddress))
110     Записывает в Current_vLevel значение NumMips - 1u
111     Выходит из ближайшего цикла или switch — break;
114   Объявляет — const uint32 TileOffset = Data->GetTileOffset(Current_vLevel, Current_vAddress, 0);
115   Если (TileOffset != ~0u)
117     Выходит из ближайшего цикла или switch — break;
120   Операция — Current_vLevel++
121   Обновляет Current_vAddress операцией >>= с 2
124 Возвращает Current_vLevel - vLevel
```

<a id="sym-1359882"></a>

## FUploadingVirtualTexture::RequestPageData

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.cpp, строка 127 · function

```
FVTRequestPageResult FUploadingVirtualTexture::RequestPageData(FRHICommandListBase & RHICmdList,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,EVTRequestPagePriority Priority)
```

AST · строки 127–133

```
129 Обновляет vLevel операцией += с FirstMipOffset
131 Вызывает check(vAddress <= MAX_uint32)
132 Возвращает StreamingManager->RequestTile(RHICmdList, this, ProducerHandle, LayerMask, vLevel, (uint32)vAddress, Priority)
```

<a id="sym-1359883"></a>

## FUploadingVirtualTexture::ProducePageData

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.cpp, строка 135 · function

```
IVirtualTextureFinalizer * FUploadingVirtualTexture::ProducePageData(FRHICommandListBase & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,EVTProducePageFlags Flags,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,uint64 RequestHandle,const FVTProduceTargetLayer * TargetLayers)
```

AST · строки 135–146

```
142 Вызывает INC_DWORD_STAT(STAT_VTP_NumUploads)
144 Объявляет — const uint32 SkipBorderSize = (Flags & EVTProducePageFlags::SkipPageBorders) != EVTProducePageFlags::None ? Data->TileBorderSize : 0;
145 Возвращает StreamingManager->ProduceTile(RHICmdList, SkipBorderSize, Data->GetNumLayers(), LayerMask, RequestHandle, TargetLayers)
```

<a id="sym-1359884"></a>

## FUploadingVirtualTexture::GatherProducePageDataTasks

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.cpp, строка 148 · function

```
void FUploadingVirtualTexture::GatherProducePageDataTasks(FVirtualTextureProducerHandle const & ProducerHandle,FGraphEventArray & InOutTasks) const
```

Передаёт управление StreamingManager->GatherProducePageDataTasks с аргументами ProducerHandle, InOutTasks. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает StreamingManager->GatherProducePageDataTasks(ProducerHandle, InOutTasks)
```

<a id="sym-1359885"></a>

## FUploadingVirtualTexture::GatherProducePageDataTasks

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.cpp, строка 153 · function

```
void FUploadingVirtualTexture::GatherProducePageDataTasks(uint64 RequestHandle,FGraphEventArray & InOutTasks) const
```

Передаёт управление StreamingManager->GatherProducePageDataTasks с аргументами RequestHandle, InOutTasks. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает StreamingManager->GatherProducePageDataTasks(RequestHandle, InOutTasks)
```

<a id="sym-1359886"></a>

## FVirtualTextureCodec::RetireOldCodecs

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.cpp, строка 158 · function

```
void FVirtualTextureCodec::RetireOldCodecs()
```

AST · строки 158–190

```
160 Объявляет — const uint32 AgeThreshold = CVarVTCodecAgeThreshold.GetValueOnRenderThread();
161 Объявляет — const uint32 NumThreshold = CVarVTCodecNumThreshold.GetValueOnRenderThread();
162 Объявляет — const uint32 CurrentFrame = GFrameNumberRenderThread;
164 Объявляет — FVirtualTextureCodec::TIterator It(ListHead);
165 Цикл с условием — while (It && NumCodecs > NumThreshold)
167   Объявляет — FVirtualTextureCodec& Codec = *It;
168   Вызывает It.Next()
170   Объявляет — bool bRetiredCodec = false;
172   Если (Codec.Owner && Codec.IsIdle())
174     Вызывает check(CurrentFrame >= Codec.LastFrameUsed)
175     Объявляет — const uint32 Age = CurrentFrame - Codec.LastFrameUsed;
176     Если (Age > AgeThreshold)
178       Вызывает Codec.Unlink()
179       Вызывает Codec.Owner->CodecPerChunk[Codec.ChunkIndex].Reset()
180       Записывает в bRetiredCodec значение true
184   Если (!bRetiredCodec)
187     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1359887"></a>

## FVirtualTextureCodec::Init

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.cpp, строка 192 · function

```
void FVirtualTextureCodec::Init(IMemoryReadStreamRef & HeaderData)
```

AST · строки 192–220

```
194 Объявляет — const FVirtualTextureBuiltData* VTData = Owner->GetVTData();
195 Объявляет — const FVirtualTextureDataChunk& Chunk = VTData->Chunks[ChunkIndex];
196 Объявляет — const uint32 NumLayers = VTData->GetNumLayers();
198 Объявляет — TArray<uint8, TInlineAllocator<16u * 1024>> TempBuffer;
200 Цикл — for (uint32 LayerIndex = 0; LayerIndex < NumLayers; ++LayerIndex)
202   Объявляет — const uint32 CodecPayloadOffset = Chunk.CodecPayloadOffset[LayerIndex];
203   Объявляет — const uint32 NextOffset = (LayerIndex + 1u) < NumLayers ? Chunk.CodecPayloadOffset[LayerIndex + 1] : Chunk.CodecPayloadSize;
204   Объявляет — const uint32 CodecPayloadSize = NextOffset - CodecPayloadOffset;
206   Объявляет — const uint8* CodecPayload = nullptr;
207   Если (CodecPayloadSize > 0u)
209     Объявляет — int64 PayloadReadSize = 0;
210     Записывает в CodecPayload значение (uint8*)HeaderData->Read(PayloadReadSize, CodecPayloadOffset, CodecPayloadSize)
211     Если (PayloadReadSize < (int64)CodecPayloadSize)
214       Вызывает TempBuffer.SetNumUninitialized(CodecPayloadSize)
215       Вызывает HeaderData->CopyTo(TempBuffer.GetData(), CodecPayloadOffset, CodecPayloadSize)
216       Записывает в CodecPayload значение TempBuffer.GetData()
```

<a id="sym-1359888"></a>

## FVirtualTextureCodec::LinkGlobalHead

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.cpp, строка 222 · function

```
void FVirtualTextureCodec::LinkGlobalHead()
```

AST · строки 222–229

```
224 Если (!ListHead)
226   Вызывает ListTail.LinkHead(ListHead)
228 Вызывает LinkHead(ListHead)
```

<a id="sym-1359889"></a>

## FVirtualTextureCodec::LinkGlobalTail

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.cpp, строка 231 · function

```
void FVirtualTextureCodec::LinkGlobalTail()
```

AST · строки 231–238

```
233 Если (!ListHead)
235   Вызывает ListTail.LinkHead(ListHead)
237 Вызывает LinkBefore(&ListTail)
```

<a id="sym-1359890"></a>

## FVirtualTextureCodec::~FVirtualTextureCodec

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.cpp, строка 240 · function

```
FVirtualTextureCodec::~FVirtualTextureCodec()
```

AST · строки 240–253

```
242 Если (Owner)
244   Вызывает checkf(IsCreationComplete(), TEXT("Codec is being released before its construction task hasn't finished."))
245   Вызывает checkf(AllTranscodeTasksComplete(), TEXT("Codec is being released while there are tasks that still reference it."))
247   Вызывает check(!IsLinked())
249   Вызывает check(NumCodecs > 0u)
250   Операция — --NumCodecs
251   Вызывает DEC_DWORD_STAT(STAT_NumCodecs)
```

<a id="sym-1359891"></a>

## FCreateCodecTask::FCreateCodecTask

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.cpp, строка 260 · function

```
FCreateCodecTask::FCreateCodecTask(const IMemoryReadStreamRef & InHeader,FVirtualTextureCodec * InCodec)
```

AST · строки 260–263

```
261 Инициализирует — : HeaderData(InHeader) , Codec(InCodec)
263 Пустое тело функции.
```

<a id="sym-1359892"></a>

## FCreateCodecTask::DoTask

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.cpp, строка 265 · function

```
void FCreateCodecTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление Codec->Init с аргументами HeaderData. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает Codec->Init(HeaderData)
```

<a id="sym-1359893"></a>

## FCreateCodecTask::GetSubsequentsMode

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.cpp, строка 270 · function

```
ESubsequentsMode::Type FCreateCodecTask::GetSubsequentsMode()
```

AST · строки 270–270

```
270 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1359894"></a>

## FCreateCodecTask::GetDesiredThread

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.cpp, строка 271 · function

```
ENamedThreads::Type FCreateCodecTask::GetDesiredThread()
```

AST · строки 271–271

```
271 Возвращает ENamedThreads::AnyNormalThreadNormalTask
```

<a id="sym-1359895"></a>

## FCreateCodecTask::GetStatId

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.cpp, строка 273 · function

```
TStatId FCreateCodecTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FCreateCodecTask, STATGROUP_VTP. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FCreateCodecTask, STATGROUP_VTP)
```

<a id="sym-1359896"></a>

## FUploadingVirtualTexture::GetCodecForChunk

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.cpp, строка 279 · function

```
FVTCodecAndStatus FUploadingVirtualTexture::GetCodecForChunk(FGraphEventArray & OutCompletionEvents,uint32 ChunkIndex,EVTRequestPagePriority Priority)
```

AST · строки 279–324

```
281 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUploadingVirtualTexture::GetCodecForChunk)
284 Объявляет — const FVirtualTextureDataChunk& Chunk = Data->Chunks[ChunkIndex];
285 Если (Chunk.CodecPayloadSize <= sizeof(FVirtualTextureChunkHeader))
288   Возвращает EVTRequestPageStatus::Available
291 Объявляет — TUniquePtr<FVirtualTextureCodec>& Codec = CodecPerChunk[ChunkIndex];
292 Если (Codec)
294   Объявляет — const bool bIsComplete = !Codec->CompletedEvent || Codec->CompletedEvent->IsComplete();
295   Если (!bIsComplete)
297     Вызывает OutCompletionEvents.Add(Codec->CompletedEvent)
300   Вызывает Codec->Unlink()
301   Вызывает Codec->LinkGlobalTail()
302   Записывает в Codec->LastFrameUsed значение GFrameNumberRenderThread
303   Возвращает FVTCodecAndStatus(bIsComplete ? EVTRequestPageStatus::Available : EVTRequestPageStatus::Pending, Codec.Get())
306 Объявляет — FGraphEventArray ReadDataCompletionEvents;
307 Объявляет — const FVTDataAndStatus HeaderResult = ReadData(ReadDataCompletionEvents, ChunkIndex, 0, Chunk.CodecPayloadSize, Priority);
308 Если (!VTRequestPageStatus_HasData(HeaderResult.Status))
311   Возвращает HeaderResult.Status
314 Вызывает INC_DWORD_STAT(STAT_NumCodecs)
315 Операция — ++FVirtualTextureCodec::NumCodecs
316 Вызывает Codec.Reset(new FVirtualTextureCodec())
317 Вызывает Codec->LinkGlobalTail()
318 Записывает в Codec->Owner значение this
319 Записывает в Codec->ChunkIndex значение ChunkIndex
320 Записывает в Codec->LastFrameUsed значение GFrameNumberRenderThread
321 Записывает в Codec->CompletedEvent значение TGraphTask<FCreateCodecTask>::CreateTask(&ReadDataCompletionEvents).ConstructAndDispatchWhenReady(HeaderResult.Data, Codec.Get())
322 Вызывает OutCompletionEvents.Add(Codec->CompletedEvent)
323 Возвращает FVTCodecAndStatus(EVTRequestPageStatus::Pending, Codec.Get())
```

<a id="sym-1359897"></a>

## FUploadingVirtualTexture::ReadData

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.cpp, строка 326 · function

```
FVTDataAndStatus FUploadingVirtualTexture::ReadData(FGraphEventArray & OutCompletionEvents,uint32 ChunkIndex,size_t Offset,size_t Size,EVTRequestPagePriority Priority)
```

AST · строки 326–439

```
328 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUploadingVirtualTexture::ReadData)
329 Вызывает TRACE_IOSTORE_METADATA_SCOPE_TAG(Name)
331 Объявляет — FVirtualTextureDataChunk& Chunk = Data->Chunks[ChunkIndex];
332 Объявляет — FByteBulkData& BulkData = Chunk.BulkData;
333 Ветка препроцессора — #if WITH_EDITOR
336   Если (BulkData.IsBulkDataLoaded() && BulkData.GetBulkDataSize() > 0)
338     Вызывает ensure(Size <= (size_t)BulkData.GetBulkDataSize())
339     Объявляет — const uint8 *P = (uint8*)BulkData.LockReadOnly() + Offset;
340     Объявляет — IMemoryReadStreamRef Buffer = IMemoryReadStream::CreateFromCopy(P, Size);
341     Вызывает BulkData.Unlock()
342     Возвращает FVTDataAndStatus(EVTRequestPageStatus::Available, Buffer)
346 Объявляет — TUniquePtr<IFileCacheHandle>& Handle = HandlePerChunk[ChunkIndex];
347 Если (!Handle)
349   Операция — enum class EChunkSource { File, BulkData, Invalid }
355   Объявляет — EChunkSource ChunkSource = EChunkSource::Invalid;
356   Объявляет — FString ChunkFileName;
357   Объявляет — int64 ChunkOffsetInFile = 0;
358   Ветка препроцессора — #if WITH_EDITOR
361     Если (BulkData.CanLoadFromDisk())
363       Вызывает ensure(Size <= (size_t)BulkData.GetBulkDataSize())
365       Записывает в ChunkOffsetInFile значение BulkData.GetBulkDataOffsetInFile()
366       Записывает в ChunkSource значение EChunkSource::BulkData
369     Иначе
371       Вызывает SCOPE_CYCLE_COUNTER(STAT_VTP_MakeChunkAvailable)
372       Вызывает check(Chunk.DerivedDataKey.IsEmpty() == false)
373       Объявляет — FString ChunkFileNameDDC;
379       Объявляет — const bool bAsyncDDC = (Priority == EVTRequestPagePriority::Normal);
380       Объявляет — const bool Available = GetVirtualTextureChunkDDCCache()->MakeChunkAvailable(&Data->Chunks[ChunkIndex], bAsyncDDC, ChunkFileNameDDC, ChunkOffsetInFile);
381       Если (!Available)
383         Возвращает EVTRequestPageStatus::Saturated
385       Записывает в ChunkFileName значение ChunkFileNameDDC
386       Записывает в ChunkSource значение EChunkSource::File
388     Ветка препроцессора — #else // WITH_EDITOR
389       Записывает в ChunkOffsetInFile значение BulkData.GetBulkDataOffsetInFile()
390       Если (BulkData.GetBulkDataSize() == 0)
392         Если (!InvalidChunks[ChunkIndex])
394           Вызывает UE_LOGF(LogConsoleResponse, Display, "BulkData for chunk %d in file '%ls' is empty.", ChunkIndex, *BulkData.GetDebugName())
395           Записывает в InvalidChunks[ChunkIndex] значение true
397         Возвращает EVTRequestPageStatus::Invalid
399       Записывает в ChunkSource значение EChunkSource::BulkData
403   Выбор ветви — switch (ChunkSource)
405     Ветка EChunkSource::File
406       Вызывает Handle.Reset(IFileCacheHandle::CreateFileCacheHandle(*ChunkFileName, ChunkOffsetInFile))
407       Выходит из ближайшего цикла или switch — break;
408     Ветка EChunkSource::BulkData
409       Вызывает Handle.Reset(IFileCacheHandle::CreateFileCacheHandle(BulkData.OpenAsyncReadHandle(), ChunkOffsetInFile))
410       Выходит из ближайшего цикла или switch — break;
411     Ветка default
412       Вызывает check(false)
413       Возвращает EVTRequestPageStatus::Invalid
417   Если (!ensure(Handle.IsValid()))
419     Если (!InvalidChunks[ChunkIndex])
421       Вызывает UE_LOGF(LogConsoleResponse, Display, "Could not create a file cache for '%ls'.", *ChunkFileName)
422       Записывает в InvalidChunks[ChunkIndex] значение true
424     Возвращает EVTRequestPageStatus::Invalid
426   Вызывает SET_MEMORY_STAT(STAT_FileCacheSize, IFileCacheHandle::GetFileCacheSize())
429 Объявляет — IMemoryReadStreamRef ReadData = Handle->ReadData(OutCompletionEvents, Offset, Size, GetAsyncIOPriority(Priority));
430 Если (!ReadData)
432   Возвращает EVTRequestPageStatus::Saturated
435 Объявляет — const float SizeMB = (float)Size / (float)(1024 * 1024);
436 Вызывает INC_FLOAT_STAT_BY(STAT_IORequestsComplete, SizeMB)
438 Возвращает FVTDataAndStatus(EVTRequestPageStatus::Pending, ReadData)
```

<a id="sym-1359898"></a>

## FUploadingVirtualTexture::DumpToConsole

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.cpp, строка 441 · function

```
void FUploadingVirtualTexture::DumpToConsole(bool verbose)
```

AST с фрагментами · строки 441–522

```
443 Вызывает UE_LOGF(LogConsoleResponse, Display, "Uploading virtual texture")
444 Вызывает UE_LOGF(LogConsoleResponse, Display, "FirstMipOffset: %i", FirstMipOffset)
445 Вызывает UE_LOGF(LogConsoleResponse, Display, "Current Size: %i x %i", Data->Width >> FirstMipOffset, Data->Height >> FirstMipOffset)
446 Вызывает UE_LOGF(LogConsoleResponse, Display, "Cooked Size: %i x %i", Data->Width, Data->Height)
447 Вызывает UE_LOGF(LogConsoleResponse, Display, "Cooked Tiles: %i x %i", Data->GetWidthInTiles(), Data->GetHeightInTiles())
448 Вызывает UE_LOGF(LogConsoleResponse, Display, "Tile Size: %i", Data->TileSize)
449 Вызывает UE_LOGF(LogConsoleResponse, Display, "Tile Border: %i", Data->TileBorderSize)
450 Вызывает UE_LOGF(LogConsoleResponse, Display, "Chunks: %i", Data->Chunks.Num())
451 Вызывает UE_LOGF(LogConsoleResponse, Display, "Layers: %i", Data->GetNumLayers())
453 Объявляет — TSet<FString> BulkDataFiles;
455 Перебор — for (const auto& Chunk : Data->Chunks)
457   Ветка препроцессора — #if WITH_EDITORONLY_DATA
458     Если (Chunk.DerivedDataKey.IsEmpty() == false)
460       Вызывает BulkDataFiles.Add(Chunk.DerivedDataKey)
462     Фрагмент с неоднозначным синтаксисом — else
464   Вызывает BulkDataFiles.Add(Chunk.BulkData.GetDebugName())
467 Перебор — for (const auto& FileName : BulkDataFiles)
469   Вызывает UE_LOGF(LogConsoleResponse, Display, "Bulk data file / DDC entry: %ls", *FileName)
472 Ветка препроцессора — #if 0
473   Если (verbose)
475     Цикл — for (int32 L = 0; L < Data->Tiles.Num(); L++)
477       Цикл — for (int32 T = 0; T < Data->Tiles[L].Num(); T++)
481         Объявляет — FVirtualTextureTileInfo &Tile = Data->Tiles[L][T];
482         Объявляет — uint32 lX = FMath::ReverseMortonCode2(T);
483         Объявляет — uint32 lY = FMath::ReverseMortonCode2(T >> 1);
485         Объявляет — uint32 SpaceAddress = VirtualAddress + T;
486         Объявляет — uint32 vX = FMath::ReverseMortonCode2(SpaceAddress);
487         Объявляет — uint32 vY = FMath::ReverseMortonCode2(SpaceAddress >> 1);
491         Объявляет — uint32 pAddr = Space->GetPhysicalAddress(L, SpaceAddress);
492         Если (pAddr != ~0u)
494           Объявляет — uint32 pX = FMath::ReverseMortonCode2(pAddr);
495           Объявляет — uint32 pY = FMath::ReverseMortonCode2(pAddr >> 1);
496           Вызывает UE_LOGF(LogConsoleResponse, Display, "Tile: Level %i, lAddr %i (%i,%i), vAddr %i (%i,%i), pAddr %i (%i,%i), Chunk %i, Offset %i, Size %i %i %i %i", L, T, lX, lY, SpaceAddress, vX, vY, pAddr, pX, pY, Tile.Chunk, Tile.Offset, Tile.Size[0], (NumLayers > 1) ? Tile.Size[1] : 0, (NumLayers > 2) ? Tile.Size[2] : 0, (NumLayers > 3) ? Tile.Size[3] : 0)
502         Иначе
504           Если (Tile.Chunk < 0 || Tile.Size.Num() == 0)
506             Вызывает UE_LOGF(LogConsoleResponse, Display, "Tile: Level %i, lAddr %i (%i,%i), vAddr %i (%i,%i) - No Data Associated", L, T, lX, lY, SpaceAddress, vX, vY)
510           Иначе
512             Вызывает UE_LOGF(LogConsoleResponse, Display, "Tile: Level %i, lAddr %i (%i,%i), vAddr %i (%i,%i), Chunk %i, Offset %i, Size %i %i %i %i", L, T, lX, lY, SpaceAddress, vX, vY, Tile.Chunk, Tile.Offset, Tile.Size[0], (NumLayers > 1) ? Tile.Size[1] : 0, (NumLayers > 2) ? Tile.Size[2] : 0, (NumLayers > 3) ? Tile.Size[3] : 0)
```

<a id="sym-1359899"></a>

## FVirtualTextureCodec::RetireOldCodecs

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 23 · prototype

```
void FVirtualTextureCodec::RetireOldCodecs()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359886)

<a id="sym-1359900"></a>

## FVirtualTextureCodec::~FVirtualTextureCodec

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 25 · prototype

```
FVirtualTextureCodec::~FVirtualTextureCodec()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359890)

<a id="sym-1359901"></a>

## FVirtualTextureCodec::Init

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 26 · prototype

```
void FVirtualTextureCodec::Init(IMemoryReadStreamRef & HeaderData)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359887)

<a id="sym-1359902"></a>

## FVirtualTextureCodec::IsCreationComplete

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 29 · function

```
bool FVirtualTextureCodec::IsCreationComplete() const
```

AST · строки 29–29

```
29 Возвращает !CompletedEvent || CompletedEvent->IsComplete()
```

<a id="sym-1359903"></a>

## FVirtualTextureCodec::IsIdle

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 31 · function

```
bool FVirtualTextureCodec::IsIdle() const
```

AST · строки 31–31

```
31 Возвращает IsCreationComplete() && AllTranscodeTasksComplete()
```

<a id="sym-1359904"></a>

## FVirtualTextureCodec::LinkGlobalHead

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 33 · prototype

```
void FVirtualTextureCodec::LinkGlobalHead()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359888)

<a id="sym-1359905"></a>

## FVirtualTextureCodec::LinkGlobalTail

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 34 · prototype

```
void FVirtualTextureCodec::LinkGlobalTail()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359889)

<a id="sym-1359906"></a>

## FVirtualTextureCodec::AllTranscodeTasksComplete

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 51 · function

```
bool FVirtualTextureCodec::AllTranscodeTasksComplete() const
```

AST · строки 51–51

```
51 Возвращает TaskRefs.load() == 0
```

<a id="sym-1359907"></a>

## FVirtualTextureCodec::BeginTranscodeTask

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 52 · function

```
void FVirtualTextureCodec::BeginTranscodeTask() const
```

Передаёт управление TaskRefs.fetch_add с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает TaskRefs.fetch_add(1)
```

<a id="sym-1359908"></a>

## FVirtualTextureCodec::EndTranscodeTask

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 53 · function

```
void FVirtualTextureCodec::EndTranscodeTask() const
```

Передаёт управление TaskRefs.fetch_sub с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 53–53

```
53 Вызывает TaskRefs.fetch_sub(1)
```

<a id="sym-1359909"></a>

## FVTCodecAndStatus::FVTCodecAndStatus

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 60 · function

```
FVTCodecAndStatus::FVTCodecAndStatus(EVTRequestPageStatus InStatus,const FVirtualTextureCodec * InCodec=nullptr)
```

AST · строки 60–60

```
60 Инициализирует — : Codec(InCodec), Status(InStatus)
60 Пустое тело функции.
```

<a id="sym-1359910"></a>

## FVTDataAndStatus::FVTDataAndStatus

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 67 · function

```
FVTDataAndStatus::FVTDataAndStatus(EVTRequestPageStatus InStatus,const IMemoryReadStreamRef & InData=nullptr)
```

AST · строки 67–67

```
67 Инициализирует — : Data(InData), Status(InStatus)
67 Пустое тело функции.
```

<a id="sym-1359911"></a>

## FUploadingVirtualTexture::FUploadingVirtualTexture

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 76 · prototype

```
FUploadingVirtualTexture::FUploadingVirtualTexture(const FName & InName,FVirtualTextureBuiltData * InData,int32 FirstMipToUse)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359879)

<a id="sym-1359912"></a>

## FUploadingVirtualTexture::~FUploadingVirtualTexture

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 77 · prototype

```
FUploadingVirtualTexture::~FUploadingVirtualTexture()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359880)

<a id="sym-1359913"></a>

## FUploadingVirtualTexture::GetLocalMipBias

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 80 · prototype

```
uint32 FUploadingVirtualTexture::GetLocalMipBias(uint8 vLevel,uint32 vAddress) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359881)

Комментарий исходника

```
IVirtualTexture interface
```

<a id="sym-1359914"></a>

## FUploadingVirtualTexture::IsPageStreamed

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 81 · function

```
bool FUploadingVirtualTexture::IsPageStreamed(uint8 vLevel,uint32 vAddress) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–81

```
81 Возвращает true
```

<a id="sym-1359915"></a>

## FUploadingVirtualTexture::RequestPageData

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 82 · prototype

```
FVTRequestPageResult FUploadingVirtualTexture::RequestPageData(FRHICommandListBase & RHICmdList,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,EVTRequestPagePriority Priority)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359882)

<a id="sym-1359916"></a>

## FUploadingVirtualTexture::ProducePageData

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 83 · prototype

```
IVirtualTextureFinalizer * FUploadingVirtualTexture::ProducePageData(FRHICommandListBase & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,EVTProducePageFlags Flags,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,uint64 RequestHandle,const FVTProduceTargetLayer * TargetLayers)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359883)

<a id="sym-1359917"></a>

## FUploadingVirtualTexture::GatherProducePageDataTasks

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 89 · prototype

```
void FUploadingVirtualTexture::GatherProducePageDataTasks(FVirtualTextureProducerHandle const & ProducerHandle,FGraphEventArray & InOutTasks) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359884)

<a id="sym-1359918"></a>

## FUploadingVirtualTexture::GatherProducePageDataTasks

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 90 · prototype

```
void FUploadingVirtualTexture::GatherProducePageDataTasks(uint64 RequestHandle,FGraphEventArray & InOutTasks) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359885)

<a id="sym-1359919"></a>

## FUploadingVirtualTexture::DumpToConsole

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 91 · prototype

```
void FUploadingVirtualTexture::DumpToConsole(bool verbose)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359898)

<a id="sym-1359920"></a>

## FUploadingVirtualTexture::GetName

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 94 · function

```
const FName & FUploadingVirtualTexture::GetName() const
```

Границы Ctags · строки 94–94

```
94 Возвращает Name
```

<a id="sym-1359921"></a>

## FUploadingVirtualTexture::GetVTData

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 95 · function

```
const FVirtualTextureBuiltData * FUploadingVirtualTexture::GetVTData() const
```

AST · строки 95–95

```
95 Возвращает Data
```

<a id="sym-1359922"></a>

## FUploadingVirtualTexture::GetCodecForChunk

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 98 · prototype

```
FVTCodecAndStatus FUploadingVirtualTexture::GetCodecForChunk(FGraphEventArray & OutCompletionEvents,uint32 ChunkIndex,EVTRequestPagePriority Priority)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359896)

Комментарий исходника

```
gets the codec for the given chunk, data is not valid until returned OutCompletionEvents are complete
```

<a id="sym-1359923"></a>

## FUploadingVirtualTexture::ReadData

Source/Runtime/Engine/Private/VT/UploadingVirtualTexture.h, строка 101 · prototype

```
FVTDataAndStatus FUploadingVirtualTexture::ReadData(FGraphEventArray & OutCompletionEvents,uint32 ChunkIndex,size_t Offset,size_t Size,EVTRequestPagePriority Priority)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359897)

Комментарий исходника

```
read a portion of a chunk
```

<a id="sym-1359924"></a>

## __anon98b4eb090102

Source/Runtime/Engine/Private/VT/VirtualTexture.cpp, строка 20 · function

```
__anon98b4eb090102()
```

Лямбда AST · строки 20–23

```
19 Захват лямбды — []
21 Вызывает IFileCacheHandle::EvictAll()
22 Вызывает GetRendererModule().FlushVirtualTextureCache()
```

<a id="sym-1359925"></a>

## __anon98b4eb090211::operator <<

Source/Runtime/Engine/Private/VT/VirtualTexture.cpp, строка 54 · function

```
FArchive & __anon98b4eb090211::operator <<(FArchive & Ar,FLegacyMipTail & A)
```

Границы Ctags · строки 54–61

```
56 Операция — Ar << A.SizeX
57 Операция — Ar << A.SizeY
58 Операция — Ar << A.SizeZ
59 Операция — Ar << A.Data
60 Возвращает Ar
```

<a id="sym-1359926"></a>

## __anon98b4eb090211::operator <<

Source/Runtime/Engine/Private/VT/VirtualTexture.cpp, строка 70 · function

```
FArchive & __anon98b4eb090211::operator <<(FArchive & Ar,FLegacyTileInfo & A)
```

Границы Ctags · строки 70–76

```
72 Операция — Ar << A.Chunk
73 Операция — Ar << A.Offset
74 Операция — Ar << A.Size
75 Возвращает Ar
```

<a id="sym-1359927"></a>

## UVirtualTexture::UVirtualTexture

Source/Runtime/Engine/Private/VT/VirtualTexture.cpp, строка 80 · function

```
UVirtualTexture::UVirtualTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 80–83

```
81 Инициализирует — : Super(ObjectInitializer)
82 Пустое тело функции.
```

<a id="sym-1359928"></a>

## UVirtualTexture::Serialize

Source/Runtime/Engine/Private/VT/VirtualTexture.cpp, строка 85 · function

```
void UVirtualTexture::Serialize(FArchive & Ar)
```

AST · строки 85–172

```
87 Вызывает Ar.UsingCustomVersion(FVirtualTextureBuiltDataCustomVersion::Key)
88 Объявляет — const int32 Version = Ar.CustomVer(FVirtualTextureBuiltDataCustomVersion::Key);
90 Вызывает Super::Serialize(Ar)
94 Объявляет — int32 TileWidth = 0;
95 Объявляет — int32 TileHeight = 0;
96 Операция — Ar << TileWidth
97 Операция — Ar << TileHeight
99 Объявляет — int32 NumTilesX = 0;
100 Объявляет — int32 NumTilesY = 0;
101 Операция — Ar << NumTilesX
102 Операция — Ar << NumTilesY
104 Объявляет — int32 Border = 0;
105 Операция — Ar << Border
107 Объявляет — TArray<TArray<FLegacyTileInfo>, TFixedAllocator<VIRTUALTEXTURE_DATA_MAXMIPS>> Tiles;
108 Операция — Ar << Tiles
111 Если (Version >= FVirtualTextureBuiltDataCustomVersion::ActualSize)
113   Объявляет — int32 Width = 0;
114   Объявляет — int32 Height = 0;
115   Операция — Ar << Width
116   Операция — Ar << Height
119 Объявляет — int32 NumLayers = 0;
120 Операция — Ar << NumLayers
121 Если (Ar.IsLoading())
123   Цикл — for (int32 Layer = 0; Layer < NumLayers; Layer++)
125     Объявляет — FString PixelFormatString;
126     Операция — Ar << PixelFormatString
130 Если (Version >= FVirtualTextureBuiltDataCustomVersion::MipTails && Version < FVirtualTextureBuiltDataCustomVersion::NoMipTails)
132   Объявляет — TArray<TArray<FLegacyMipTail>, TFixedAllocator<4>> DummyMipTails;
133   Операция — Ar << DummyMipTails
136 Объявляет — int32 NumChunks = 0;
137 Операция — Ar << NumChunks
139 Цикл — for (int32 ChunkId = 0; ChunkId < NumChunks; ChunkId++)
142   Объявляет — bool bCooked = Ar.IsCooking();
143   Если (Version >= FVirtualTextureBuiltDataCustomVersion::SplitDDC)
145     Операция — Ar << bCooked
148   Объявляет — FByteBulkData BulkData;
149   Вызывает BulkData.Serialize(Ar, this, ChunkId, false)
151   Ветка препроцессора — #if WITH_EDITORONLY_DATA
152     Если (!bCooked && Version >= FVirtualTextureBuiltDataCustomVersion::SplitDDC)
154       Объявляет — FString DerivedDataKey;
155       Операция — Ar << DerivedDataKey
161 Если (Version >= FVirtualTextureBuiltDataCustomVersion::MacroBlocks)
163   Объявляет — int NumChunkHeaderSizes = 0;
164   Операция — Ar << NumChunkHeaderSizes
166   Цикл — for (int32 ChunkId = 0; ChunkId < NumChunkHeaderSizes; ChunkId++)
168     Объявляет — uint32 ChunkHeaderSize = 0u;
169     Операция — Ar << ChunkHeaderSize
```

<a id="sym-1359929"></a>

## ULightMapVirtualTexture::ULightMapVirtualTexture

Source/Runtime/Engine/Private/VT/VirtualTexture.cpp, строка 174 · function

```
ULightMapVirtualTexture::ULightMapVirtualTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 174–177

```
175 Инициализирует — : Super(ObjectInitializer)
176 Пустое тело функции.
```

<a id="sym-1359930"></a>

## URuntimeVirtualTextureStreamingProxy::URuntimeVirtualTextureStreamingProxy

Source/Runtime/Engine/Private/VT/VirtualTexture.cpp, строка 179 · function

```
URuntimeVirtualTextureStreamingProxy::URuntimeVirtualTextureStreamingProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 179–182

```
180 Инициализирует — : Super(ObjectInitializer)
181 Пустое тело функции.
```

<a id="sym-1359931"></a>

## UVirtualTexture2D::UVirtualTexture2D

Source/Runtime/Engine/Private/VT/VirtualTexture.cpp, строка 185 · function

```
UVirtualTexture2D::UVirtualTexture2D(const FObjectInitializer & ObjectInitializer)
```

AST · строки 185–189

```
186 Инициализирует — : UTexture2D(ObjectInitializer) , bSinglePhysicalSpace(false)
188 Пустое тело функции.
```

<a id="sym-1359932"></a>

## UVirtualTexture2D::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Private/VT/VirtualTexture.cpp, строка 193 · function

```
void UVirtualTexture2D::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 193–204

```
198 Если (!UseVirtualTexturing(TargetPlatform))
200   Завершает вызов без значения
203 Вызывает Super::BeginCacheForCookedPlatformData(TargetPlatform)
```

<a id="sym-1359933"></a>

## UVirtualTexture2D::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Private/VT/VirtualTexture.cpp, строка 206 · function

```
bool UVirtualTexture2D::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

AST · строки 206–214

```
208 Если (!UseVirtualTexturing(TargetPlatform))
210   Возвращает true
213 Возвращает Super::IsCachedCookedPlatformDataLoaded(TargetPlatform)
```

<a id="sym-1359934"></a>

## UVirtualTexture2D::ClearCachedCookedPlatformData

Source/Runtime/Engine/Private/VT/VirtualTexture.cpp, строка 216 · function

```
void UVirtualTexture2D::ClearCachedCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 216–224

```
218 Если (!UseVirtualTexturing(TargetPlatform))
220   Завершает вызов без значения
223 Вызывает Super::ClearCachedCookedPlatformData(TargetPlatform)
```

<a id="sym-1359935"></a>

## VirtualTextureAdapter::RDG_TEXTURE_ACCESS

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 28 · function

```
FCopyToOutputParameters, VirtualTextureAdapter::RDG_TEXTURE_ACCESS(Input,ERHIAccess::CopySrc)
```

Границы Ctags · строки 28–45

```
36 Объявляет — EPixelFormat FinalPixelFormat = InFinalPixelFormat != PF_Unknown ? InFinalPixelFormat : InSourcePixelFormat;
39 Если (IsBlockCompressedFormat(InSourcePixelFormat) || IsInteger(InSourcePixelFormat) || IsInteger(FinalPixelFormat))
41   Возвращает InSourcePixelFormat
44 Возвращает FinalPixelFormat
```

<a id="sym-1359936"></a>

## VirtualTextureAdapter::GetIntermediateFormat

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 48 · function

```
EPixelFormat VirtualTextureAdapter::GetIntermediateFormat(EPixelFormat InSourceFormat,EPixelFormat InDestFormat)
```

AST · строки 48–56

```
50 Если (IsBlockCompressedFormat(InSourceFormat))
52   Возвращает IsHDR(InSourceFormat) ? PF_FloatRGBA : PF_R8G8B8A8
55 Возвращает InSourceFormat
```

<a id="sym-1359937"></a>

## VirtualTextureAdapter::RenderTile

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 59 · function

```
void VirtualTextureAdapter::RenderTile(FRDGBuilder & GraphBuilder,FShaderResourceViewRHIRef & InSourceSRV,IPooledRenderTarget * InDestRenderTarget,EPixelFormat InSourceFormat,EPixelFormat InIntermediateFormat,EPixelFormat InDestFormat,uint32 InLevel,FBox2f const & InUVRange,FIntRect const & InDestRect)
```

AST с фрагментами · строки 59–281

```
70 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
76 Объявляет — const bool bCanUseRHICopyTexture = InSourceFormat == InDestFormat || IsBlockCompressedFormat(InDestFormat);
77 Объявляет — const bool bCopyRequiresClamping = InUVRange.Min.X < 0 || InUVRange.Min.Y < 0 || InUVRange.Max.X > 1 || InUVRange.Max.Y > 1;
78 Объявляет — const bool bUseCopyStep = InLevel == 0 && (!bCanUseRHICopyTexture || bCopyRequiresClamping);
81 Объявляет — const bool bUseDownsampleStep = InLevel > 0 && !bUseCopyStep;
83 Объявляет — const bool bUseCompressionStep = IsBlockCompressedFormat(InDestFormat) && (InSourceFormat != InDestFormat || bUseCopyStep || bUseDownsampleStep);
85 Объявляет — const uint32 FinalTexelCountX = InDestRect.Max.X - InDestRect.Min.X;
86 Объявляет — const uint32 FinalTexelCountY = InDestRect.Max.Y - InDestRect.Min.Y;
88 Объявляет — const bool bSourceSrgb = InSourceSRV->GetDesc().Texture.SRV.GetViewInfo(InSourceSRV->GetTexture()).bSRGB;
89 Объявляет — const bool bDestSrgb = EnumHasAnyFlags(InDestRenderTarget->GetRHI()->GetDesc().Flags, ETextureCreateFlags::SRGB);
90 Объявляет — const ETextureCreateFlags TextureCreateFlagsSrgb = bSourceSrgb ? ETextureCreateFlags::SRGB : ETextureCreateFlags::None;
91 Объявляет — const bool bFinalPassConvertToSrgb = !bSourceSrgb && bDestSrgb;
93 Объявляет — FRDGTextureRef CurrentOutput = nullptr;
94 Объявляет — FBox2f CurrentUVRange(InUVRange);
95 Объявляет — bool bIsDone = false;
97 Если (bUseCopyStep)
99   Объявляет — const bool bIsFinalPass = !bUseCompressionStep;
100   Если (bIsFinalPass)
102     Записывает в CurrentOutput значение GraphBuilder.RegisterExternalTexture(InDestRenderTarget, ERDGTextureFlags::None)
104   Иначе
106     Объявляет — const FRDGTextureDesc Desc(FRDGTextureDesc::Create2D(FIntPoint(FinalTexelCountX, FinalTexelCountY), InIntermediateFormat, FClearValueBinding::None, ETextureCreateFlags::ShaderResource | ETextureCreateFlags::UAV | TextureCreateFlagsSrgb));
107     Записывает в CurrentOutput значение GraphBuilder.CreateTexture(Desc, TEXT("VirtualTextureAdapter.Downsample"))
110   Объявляет — FCopyCompressCS::FPermutationDomain PermutationVector;
111   Вызывает PermutationVector.Set<FCopyCompressCS::FSourceTextureSelector>(true)
112   Вызывает PermutationVector.Set<FCopyCompressCS::FDestSrgb>(bIsFinalPass ? bFinalPassConvertToSrgb : false)
113   Вызывает PermutationVector.Set<FCopyCompressCS::FCompressionFormatDim>(0)
114   Объявляет — TShaderMapRef<FCopyCompressCS> Shader(GlobalShaderMap, PermutationVector);
116   Объявляет — FCopyCompressCS::FParameters* Parameters = GraphBuilder.AllocParameters<FCopyCompressCS::FParameters>();
117   Записывает в Parameters->SourceTextureA значение InSourceSRV
118   Записывает в Parameters->TextureSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
119   Записывает в Parameters->DestTexture значение GraphBuilder.CreateUAV(CurrentOutput)
120   Записывает в Parameters->SourceUV значение CurrentUVRange.Min
121   Записывает в Parameters->TexelSize значение (CurrentUVRange.Max - CurrentUVRange.Min) / FVector2f(FinalTexelCountX, FinalTexelCountY)
122   Записывает в Parameters->TexelOffsets значение FVector2f(1.0f, 0.0f)
123   Записывает в Parameters->DestRect значение bIsFinalPass ? FIntVector4(InDestRect.Min.X, InDestRect.Min.Y, InDestRect.Max.X, InDestRect.Max.Y) : FIntVector4(0, 0, FinalTexelCountX, FinalTexelCountY)
125   Объявляет — const FIntVector GroupCount = FComputeShaderUtils::GetGroupCount(FIntPoint(FinalTexelCountX, FinalTexelCountY), FCopyCompressCS::GroupSize);
127   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("VirtualTextureAdapterDownsample"), Shader, Parameters, GroupCount)
132   Записывает в CurrentUVRange значение FBox2f(FVector2f(0, 0), FVector2f(1, 1))
133   Записывает в bIsDone значение bIsFinalPass
136 Если (bUseDownsampleStep)
138   Цикл — for (uint32 LevelIndex = 0; LevelIndex < InLevel; ++LevelIndex)
140     Объявляет — FRDGTextureRef LastOutput = CurrentOutput;
141     Объявляет — const bool bUseSourceTextureA = LastOutput == nullptr;
143     Объявляет — const uint32 DownsampleInputSizeX = FinalTexelCountX << (InLevel - LevelIndex);
144     Объявляет — const uint32 DownsampleInputSizeY = FinalTexelCountY << (InLevel - LevelIndex);
145     Объявляет — const uint32 DownsampleOutputSizeX = FinalTexelCountX << (InLevel - LevelIndex - 1);
146     Объявляет — const uint32 DownsampleOutputSizeY = FinalTexelCountY << (InLevel - LevelIndex - 1);
148     Объявляет — const bool bIsFinalPass = (LevelIndex == InLevel - 1) && !bUseCompressionStep;
149     Если (bIsFinalPass)
151       Записывает в CurrentOutput значение GraphBuilder.RegisterExternalTexture(InDestRenderTarget, ERDGTextureFlags::None)
153     Иначе
155       Объявляет — const FRDGTextureDesc Desc(FRDGTextureDesc::Create2D(FIntPoint(DownsampleOutputSizeX, DownsampleOutputSizeY), InIntermediateFormat, FClearValueBinding::None, ETextureCreateFlags::ShaderResource | ETextureCreateFlags::UAV | TextureCreateFlagsSrgb));
156       Записывает в CurrentOutput значение GraphBuilder.CreateTexture(Desc, TEXT("VirtualTextureAdapter.Downsample"))
159     Объявляет — FCopyCompressCS::FPermutationDomain PermutationVector;
160     Вызывает PermutationVector.Set<FCopyCompressCS::FSourceTextureSelector>(bUseSourceTextureA)
161     Вызывает PermutationVector.Set<FCopyCompressCS::FDestSrgb>(bIsFinalPass ? bFinalPassConvertToSrgb : false)
162     Вызывает PermutationVector.Set<FCopyCompressCS::FCompressionFormatDim>(0)
163     Объявляет — TShaderMapRef<FCopyCompressCS> Shader(GlobalShaderMap, PermutationVector);
165     Объявляет — FCopyCompressCS::FParameters* Parameters = GraphBuilder.AllocParameters<FCopyCompressCS::FParameters>();
166     Записывает в Parameters->SourceTextureA значение bUseSourceTextureA ? InSourceSRV : nullptr
167     Записывает в Parameters->SourceTextureB значение bUseSourceTextureA ? nullptr : GraphBuilder.CreateSRV(FRDGTextureSRVDesc(LastOutput))
168     Записывает в Parameters->TextureSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
169     Записывает в Parameters->DestTexture значение GraphBuilder.CreateUAV(CurrentOutput)
170     Записывает в Parameters->SourceUV значение CurrentUVRange.Min
171     Записывает в Parameters->TexelSize значение (CurrentUVRange.Max - CurrentUVRange.Min) / FVector2f(DownsampleInputSizeX, DownsampleInputSizeY)
172     Записывает в Parameters->TexelOffsets значение FVector2f(2.0f, 0.5f)
173     Записывает в Parameters->DestRect значение bIsFinalPass ? FIntVector4(InDestRect.Min.X, InDestRect.Min.Y, InDestRect.Max.X, InDestRect.Max.Y) : FIntVector4(0, 0, DownsampleOutputSizeX, DownsampleOutputSizeY)
175     Объявляет — const FIntVector GroupCount = FComputeShaderUtils::GetGroupCount(FIntPoint(DownsampleOutputSizeX, DownsampleOutputSizeY), FCopyCompressCS::GroupSize);
177     Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("VirtualTextureAdapterDownsample"), Shader, Parameters, GroupCount)
182     Записывает в CurrentUVRange значение FBox2f(FVector2f(0, 0), FVector2f(1, 1))
183     Записывает в bIsDone значение bIsFinalPass
187 Если (bUseCompressionStep)
189   Объявляет — const int32 CompressionPermutation = FCopyCompressCS::GetCompressionPermutation(InDestFormat);
190   Вызывает check(CompressionPermutation > 0)
192   Объявляет — FRDGTextureRef LastOutput = CurrentOutput;
193   Объявляет — const bool bUseSourceTextureA = LastOutput == nullptr;
195   Объявляет — FCopyCompressCS::FPermutationDomain PermutationVector;
196   Вызывает PermutationVector.Set<FCopyCompressCS::FSourceTextureSelector>(bUseSourceTextureA)
197   Вызывает PermutationVector.Set<FCopyCompressCS::FDestSrgb>(bFinalPassConvertToSrgb)
198   Вызывает PermutationVector.Set<FCopyCompressCS::FCompressionFormatDim>(CompressionPermutation)
199   Объявляет — TShaderMapRef<FCopyCompressCS> Shader(GlobalShaderMap, PermutationVector);
201   Объявляет — const EPixelFormat AliasFormat64bit = PF_R32G32_UINT;
202   Объявляет — const EPixelFormat AliasFormat128bit = PF_R32G32B32A32_UINT;
203   Объявляет — const bool bAliasTo64bit = InDestFormat == PF_DXT1 || InDestFormat == PF_BC4;
204   Объявляет — const EPixelFormat AliasFormat = bAliasTo64bit ? AliasFormat64bit : AliasFormat128bit;
206   Объявляет — const bool bDirectAliasing = GRHISupportsUAVFormatAliasing;
207   Если (bDirectAliasing)
209     Записывает в CurrentOutput значение GraphBuilder.RegisterExternalTexture(InDestRenderTarget, ERDGTextureFlags::None)
211   Иначе
213     Объявляет — const FRDGTextureDesc Desc(FRDGTextureDesc::Create2D(FIntPoint(FinalTexelCountX, FinalTexelCountY) / 4, AliasFormat, FClearValueBinding::None, ETextureCreateFlags::ShaderResource | ETextureCreateFlags::UAV));
214     Записывает в CurrentOutput значение GraphBuilder.CreateTexture(Desc, TEXT("VirtualTextureAdapter.Compress"))
217   Объявляет — FCopyCompressCS::FParameters* Parameters = GraphBuilder.AllocParameters<FCopyCompressCS::FParameters>();
218   Записывает в Parameters->SourceTextureA значение bUseSourceTextureA ? InSourceSRV : nullptr
219   Записывает в Parameters->SourceTextureB значение bUseSourceTextureA ? nullptr : GraphBuilder.CreateSRV(FRDGTextureSRVDesc(LastOutput))
220   Записывает в Parameters->TextureSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
221   Записывает в Parameters->DestCompressTexture_64bit значение bAliasTo64bit ? GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CurrentOutput, 0, AliasFormat64bit)) : nullptr
222   Записывает в Parameters->DestCompressTexture_128bit значение bAliasTo64bit ? nullptr : GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CurrentOutput, 0, AliasFormat128bit))
223   Записывает в Parameters->SourceUV значение CurrentUVRange.Min
224   Записывает в Parameters->TexelSize значение (CurrentUVRange.Max - CurrentUVRange.Min) / FVector2f(FinalTexelCountX, FinalTexelCountY)
225   Записывает в Parameters->TexelOffsets значение FVector2f(4.0f, 0.5f)
226   Записывает в Parameters->DestRect значение bDirectAliasing ? FIntVector4(InDestRect.Min.X, InDestRect.Min.Y, InDestRect.Max.X, InDestRect.Max.Y) / 4 : FIntVector4(0, 0, FinalTexelCountX, FinalTexelCountY)
228   Объявляет — const FIntVector GroupCount = FComputeShaderUtils::GetGroupCount(FIntPoint(FinalTexelCountX, FinalTexelCountY) / 4, FCopyCompressCS::GroupSize);
230   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("VirtualTextureAdapterCompress"), Shader, Parameters, GroupCount)
235   Записывает в bIsDone значение bDirectAliasing
239 Если (!bIsDone)
241   Объявляет — FRDGTextureRef LastOutput = CurrentOutput;
242   Записывает в CurrentOutput значение GraphBuilder.RegisterExternalTexture(InDestRenderTarget, ERDGTextureFlags::None)
244   Объявляет — FRHICopyTextureInfo CopyInfo;
245   Записывает в CopyInfo.DestPosition значение FIntVector(InDestRect.Min.X, InDestRect.Min.Y, 0)
246   Записывает в CopyInfo.Size значение FIntVector(FinalTexelCountX, FinalTexelCountY, 0)
248   Объявляет — const bool bUseSourceTextureA = LastOutput == nullptr;
249   Если (bUseSourceTextureA)
252     Объявляет — FIntPoint SourceTextureSize = InSourceSRV->GetTexture()->GetDesc().Extent;
253     Объявляет — uint32 SourceTextureMip = InSourceSRV->GetDesc().Texture.SRV.MipRange.First;
254     Объявляет — int32 SourcePositionX = FMath::FloorToInt(InUVRange.Min.X * (float)((uint32)SourceTextureSize.X >> SourceTextureMip));
255     Объявляет — int32 SourcePositionY = FMath::FloorToInt(InUVRange.Min.Y * (float)((uint32)SourceTextureSize.Y >> SourceTextureMip));
256     Записывает в CopyInfo.SourcePosition значение FIntVector(SourcePositionX, SourcePositionY, 0)
257     Записывает в CopyInfo.SourceMipIndex значение SourceTextureMip
260   Если (bUseCompressionStep)
263     Записывает в CopyInfo.SourcePosition значение CopyInfo.SourcePosition / 4
264     Записывает в CopyInfo.Size значение CopyInfo.Size / 4
267   Объявляет — FCopyToOutputParameters* Parameters = GraphBuilder.AllocParameters<FCopyToOutputParameters>();
268   Записывает в Parameters->Input значение LastOutput
269   Записывает в Parameters->Output значение CurrentOutput
271   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("VirtualTextureAdapterCopyToOutput"), Parameters, ERDGPassFlags::Copy | ERDGPassFlags::NeverCull, [bUseSourceTextureA, InputTextureA = InSourceSRV, InputTextureB = LastOutput, OutputTexture = CurrentOutput, CopyInfo](FRDGAsyncTask, FRHICommandList& RHICmdList) { FRHITexture* InputTexture = bUseSourceTextureA ? InputTextureA->GetTexture() : InputTextureB->GetRHI(); RHICmdList.CopyTexture(InputTexture, OutputTexture->GetRHI(), CopyInfo); })
```

<a id="sym-1359938"></a>

## VirtualTextureAdapter::RenderTile::__anoneeb6d2aa0102

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 276 · function

```
VirtualTextureAdapter::RenderTile::__anoneeb6d2aa0102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 276–279

```
275 Захват лямбды — [bUseSourceTextureA, InputTextureA = InSourceSRV, InputTextureB = LastOutput, OutputTexture = CurrentOutput, CopyInfo]
277 Объявляет — FRHITexture* InputTexture = bUseSourceTextureA ? InputTextureA->GetTexture() : InputTextureB->GetRHI();
278 Вызывает RHICmdList.CopyTexture(InputTexture, OutputTexture->GetRHI(), CopyInfo)
```

<a id="sym-1359939"></a>

## FVirtualTextureAdapterFinalizer::FVirtualTextureAdapterFinalizer

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 288 · function

```
FVirtualTextureAdapterFinalizer::FVirtualTextureAdapterFinalizer(FRHICommandListBase & RHICmdList,FRHITexture * InSourceTexture,FVTProducerDescription const & InProducerDesc)
```

AST · строки 288–306

```
289 Инициализирует — : SourceTexture(InSourceTexture) , ProducerDesc(InProducerDesc)
292 Записывает в SourceFormat значение SourceTexture->GetDesc().Format
293 Записывает в DestFormat значение ProducerDesc.LayerFormat[0]
294 Записывает в IntermediateFormat значение VirtualTextureAdapter::GetIntermediateFormat(SourceFormat, DestFormat)
297 Вызывает SourceSRVs.Reserve(SourceTexture->GetNumMips())
298 Цикл — for (uint32 MipIndex = 0; MipIndex < SourceTexture->GetNumMips(); ++MipIndex)
300   Вызывает SourceSRVs.Add(RHICmdList.CreateShaderResourceView( SourceTexture, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(SourceTexture) .SetMipRange(MipIndex, 1)))
```

<a id="sym-1359940"></a>

## FVirtualTextureAdapterFinalizer::~FVirtualTextureAdapterFinalizer

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 308 · prototype

```
FVirtualTextureAdapterFinalizer::~FVirtualTextureAdapterFinalizer()
```

Явное объявление · строки 308–308

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1359941"></a>

## FVirtualTextureAdapterFinalizer::AddTile

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 318 · function

```
void FVirtualTextureAdapterFinalizer::AddTile(FTileEntry const & InEntry)
```

Передаёт управление TilesToRender.Add с аргументами InEntry. Сам вызов записан как отдельная инструкция.

AST · строки 318–321

```
320 Вызывает TilesToRender.Add(InEntry)
```

<a id="sym-1359942"></a>

## FVirtualTextureAdapterFinalizer::Finalize

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 340 · function

```
void FVirtualTextureAdapterFinalizer::Finalize(FRDGBuilder & GraphBuilder)
```

AST · строки 340–368

```
342 Перебор — for (FTileEntry const& Tile : TilesToRender)
344   Объявляет — IPooledRenderTarget* DestRenderTarget = Tile.Target.PooledRenderTarget;
346   Объявляет — const float X = (float)FMath::ReverseMortonCode2_64(Tile.vAddress);
347   Объявляет — const float Y = (float)FMath::ReverseMortonCode2_64(Tile.vAddress >> 1);
348   Объявляет — const float DivisorX = (float)ProducerDesc.BlockWidthInTiles / (float)(1 << Tile.vLevel);
349   Объявляет — const float DivisorY = (float)ProducerDesc.BlockHeightInTiles / (float)(1 << Tile.vLevel);
351   Объявляет — const FVector2f UV(X / DivisorX, Y / DivisorY);
352   Объявляет — const FVector2f UVSize(1.f / DivisorX, 1.f / DivisorY);
353   Объявляет — const FVector2f UVBorder = UVSize * ((float)ProducerDesc.TileBorderSize / (float)ProducerDesc.TileSize);
354   Объявляет — const FBox2f UVRange(UV - UVBorder, UV + UVSize + UVBorder);
356   Объявляет — const int32 TileSize = ProducerDesc.TileSize + 2 * ProducerDesc.TileBorderSize;
357   Объявляет — const FIntPoint DestinationPos(Tile.Target.pPageLocation.X * TileSize, Tile.Target.pPageLocation.Y * TileSize);
358   Объявляет — const FIntRect DestRect(DestinationPos, DestinationPos + FIntPoint(TileSize, TileSize));
360   Объявляет — const bool bHasSRVForLevel = SourceSRVs.IsValidIndex(Tile.vLevel);
361   Объявляет — const int32 SRVIndex = bHasSRVForLevel ? Tile.vLevel : 0;
362   Объявляет — const int32 vLevel = bHasSRVForLevel ? 0 : Tile.vLevel;
364   Вызывает VirtualTextureAdapter::RenderTile(GraphBuilder, SourceSRVs[SRVIndex], DestRenderTarget, SourceFormat, IntermediateFormat, DestFormat, vLevel, UVRange, DestRect)
367 Вызывает TilesToRender.Reset()
```

<a id="sym-1359943"></a>

## FVirtualTextureAdapterProducer::FVirtualTextureAdapterProducer

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 376 · function

```
FVirtualTextureAdapterProducer::FVirtualTextureAdapterProducer(FRHICommandListBase & RHICmdList,FRHITexture * InSourceTexture,int32 InUnstreamedMipCount,FVTProducerDescription const & InProducerDesc)
```

AST · строки 376–379

```
377 Инициализирует — : Finalizer(RHICmdList, InSourceTexture, InProducerDesc) , UnstreamedMipCount(InUnstreamedMipCount)
379 Пустое тело функции.
```

<a id="sym-1359944"></a>

## FVirtualTextureAdapterProducer::~FVirtualTextureAdapterProducer

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 381 · prototype

```
FVirtualTextureAdapterProducer::~FVirtualTextureAdapterProducer()
```

Явное объявление · строки 381–381

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1359945"></a>

## FVirtualTextureAdapterProducer::IsPageStreamed

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 384 · function

```
bool FVirtualTextureAdapterProducer::IsPageStreamed(uint8 vLevel,uint32 vAddress) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 384–387

```
386 Возвращает false
```

<a id="sym-1359946"></a>

## FVirtualTextureAdapterProducer::RequestPageData

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 389 · function

```
FVTRequestPageResult FVirtualTextureAdapterProducer::RequestPageData(FRHICommandListBase & RHICmdList,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,EVTRequestPagePriority Priority)
```

AST · строки 389–400

```
398 Объявляет — EVTRequestPageStatus Status = vLevel < UnstreamedMipCount ? EVTRequestPageStatus::Invalid : EVTRequestPageStatus::Available;
399 Возвращает FVTRequestPageResult(Status, 0u)
```

<a id="sym-1359947"></a>

## FVirtualTextureAdapterProducer::ProducePageData

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 402 · function

```
IVirtualTextureFinalizer * FVirtualTextureAdapterProducer::ProducePageData(FRHICommandListBase & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,EVTProducePageFlags Flags,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,uint64 RequestHandle,const FVTProduceTargetLayer * TargetLayers)
```

AST · строки 402–420

```
414 Объявляет — FVirtualTextureAdapterFinalizer::FTileEntry Tile;
415 Записывает в Tile.Target значение TargetLayers[0]
416 Записывает в Tile.vAddress значение vAddress
417 Записывает в Tile.vLevel значение vLevel
418 Вызывает Finalizer.AddTile(Tile)
419 Возвращает &Finalizer
```

<a id="sym-1359948"></a>

## FVirtualTextureAdapterRenderResource::FVirtualTextureAdapterRenderResource

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 444 · function

```
FVirtualTextureAdapterRenderResource::FVirtualTextureAdapterRenderResource(UVirtualTextureAdapter const * InOwner,UTexture * InTexture,int32 InTileSize,int32 InTileBorderSize,EPixelFormat InFinalPixelFormat,bool bInRequiresSinglePhysicalPool)
```

AST · строки 444–471

```
446 Записывает в TextureName значение InOwner->GetFName()
447 Записывает в PackageName значение InOwner->GetOutermost()->GetFName()
449 Записывает в SourceResource значение InTexture->GetResource()
451 Объявляет — EPixelFormat SourcePixelFormat = PF_Unknown;
452 Если (UTexture2D* Texture2D = Cast<UTexture2D>(InTexture))
454   Записывает в SourcePixelFormat значение Texture2D->GetPixelFormat(0)
455   Записывает в NumSourceMips значение Texture2D->GetNumMips()
456   Записывает в bSRGB значение Texture2D->SRGB
458 Иначе
458   Если (UTextureRenderTarget2D* RenderTarget2D = Cast<UTextureRenderTarget2D>(InTexture))
460     Записывает в SourcePixelFormat значение RenderTarget2D->GetFormat()
461     Записывает в bSRGB значение RenderTarget2D->SRGB
463 Записывает в Format значение VirtualTextureAdapter::GetFinalFormat(SourcePixelFormat, InFinalPixelFormat)
464 Записывает в bRequiresSinglePhysicalPool значение bInRequiresSinglePhysicalPool
466 Записывает в TileSize значение InTileSize
467 Записывает в TileBorderSize значение InTileBorderSize
468 Записывает в NumTilesX значение FMath::DivideAndRoundUp((uint32)InTexture->GetSurfaceWidth(), TileSize)
469 Записывает в NumTilesY значение FMath::DivideAndRoundUp((uint32)InTexture->GetSurfaceHeight(), TileSize)
470 Записывает в MaxLevel значение FMath::CeilLogTwo(FMath::Max(NumTilesX, NumTilesY))
```

<a id="sym-1359949"></a>

## FVirtualTextureAdapterRenderResource::GetNumLayers

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 474 · function

```
uint32 FVirtualTextureAdapterRenderResource::GetNumLayers() const
```

AST · строки 474–474

```
474 Возвращает 1
```

<a id="sym-1359950"></a>

## FVirtualTextureAdapterRenderResource::GetFormat

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 475 · function

```
EPixelFormat FVirtualTextureAdapterRenderResource::GetFormat(uint32 LayerIndex) const
```

AST · строки 475–475

```
475 Возвращает Format
```

<a id="sym-1359951"></a>

## FVirtualTextureAdapterRenderResource::GetTileSize

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 476 · function

```
uint32 FVirtualTextureAdapterRenderResource::GetTileSize() const
```

AST · строки 476–476

```
476 Возвращает TileSize
```

<a id="sym-1359952"></a>

## FVirtualTextureAdapterRenderResource::GetBorderSize

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 477 · function

```
uint32 FVirtualTextureAdapterRenderResource::GetBorderSize() const
```

AST · строки 477–477

```
477 Возвращает TileBorderSize
```

<a id="sym-1359953"></a>

## FVirtualTextureAdapterRenderResource::GetNumTilesX

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 478 · function

```
uint32 FVirtualTextureAdapterRenderResource::GetNumTilesX() const
```

AST · строки 478–478

```
478 Возвращает NumTilesX
```

<a id="sym-1359954"></a>

## FVirtualTextureAdapterRenderResource::GetNumTilesY

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 479 · function

```
uint32 FVirtualTextureAdapterRenderResource::GetNumTilesY() const
```

AST · строки 479–479

```
479 Возвращает NumTilesY
```

<a id="sym-1359955"></a>

## FVirtualTextureAdapterRenderResource::GetNumMips

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 480 · function

```
uint32 FVirtualTextureAdapterRenderResource::GetNumMips() const
```

AST · строки 480–480

```
480 Возвращает MaxLevel + 1
```

<a id="sym-1359956"></a>

## FVirtualTextureAdapterRenderResource::GetSizeInBlocks

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 481 · function

```
FIntPoint FVirtualTextureAdapterRenderResource::GetSizeInBlocks() const
```

AST · строки 481–481

```
481 Возвращает 1
```

<a id="sym-1359957"></a>

## FVirtualTextureAdapterRenderResource::InitRHI

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 485 · function

```
void FVirtualTextureAdapterRenderResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 485–515

```
487 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureAdapterRenderResource::InitRHI)
489 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer;
490 Записывает в SamplerStateInitializer.Filter значение SF_Bilinear
491 Записывает в SamplerStateRHI значение GetOrCreateSamplerState(SamplerStateInitializer)
493 Объявляет — const int32 UnstreamedMipCount = NumSourceMips - SourceResource->GetCurrentMipCount();
495 Объявляет — FVTProducerDescription ProducerDesc;
496 Записывает в ProducerDesc.Name значение TextureName
497 Записывает в ProducerDesc.FullNameHash значение GetTypeHash(TextureName)
498 Записывает в ProducerDesc.bContinuousUpdate значение false
499 Записывает в ProducerDesc.bRequiresSinglePhysicalPool значение bRequiresSinglePhysicalPool
500 Записывает в ProducerDesc.Dimensions значение 2
501 Записывает в ProducerDesc.TileSize значение TileSize
502 Записывает в ProducerDesc.TileBorderSize значение TileBorderSize
503 Записывает в ProducerDesc.BlockWidthInTiles значение NumTilesX
504 Записывает в ProducerDesc.BlockHeightInTiles значение NumTilesY
505 Записывает в ProducerDesc.DepthInTiles значение 1u
506 Записывает в ProducerDesc.MaxLevel значение MaxLevel
507 Записывает в ProducerDesc.NumTextureLayers значение 1
508 Записывает в ProducerDesc.NumPhysicalGroups значение 1
509 Записывает в ProducerDesc.LayerFormat[0] значение Format
511 Записывает в ProducerDesc.Priority значение EVTProducerPriority::Normal
513 Объявляет — FVirtualTextureAdapterProducer* VirtualTexture = new FVirtualTextureAdapterProducer(RHICmdList, SourceResource->GetTexture2DRHI(), UnstreamedMipCount, ProducerDesc);
514 Записывает в ProducerHandle значение GetRendererModule().RegisterVirtualTextureProducer(RHICmdList, ProducerDesc, VirtualTexture)
```

<a id="sym-1359958"></a>

## UVirtualTextureAdapter::UVirtualTextureAdapter

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 519 · function

```
UVirtualTextureAdapter::UVirtualTextureAdapter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 519–522

```
520 Инициализирует — : Super(ObjectInitializer)
521 Пустое тело функции.
```

<a id="sym-1359959"></a>

## UVirtualTextureAdapter::CreateResource

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 524 · function

```
FTextureResource * UVirtualTextureAdapter::CreateResource()
```

AST · строки 524–547

```
527 Если (Cast<UTexture2D>(Texture) == nullptr && Cast<UTextureRenderTarget2D>(Texture) == nullptr)
529   Возвращает nullptr
532 Если (Texture->VirtualTextureStreaming)
534   Возвращает nullptr
537 Объявляет — FVirtualTextureBuildSettings DefaultSettings;
538 Вызывает DefaultSettings.Init()
540 Объявляет — const uint32 FinalTileSize = bUseDefaultTileSizes ? DefaultSettings.TileSize : FVirtualTextureBuildSettings::ClampAndAlignTileSize(TileSize);
541 Объявляет — const uint32 FinalTileBorderSize = bUseDefaultTileSizes ? DefaultSettings.TileBorderSize : FVirtualTextureBuildSettings::ClampAndAlignTileBorderSize(TileBorderSize);
543 Объявляет — const EPixelFormat FinalPixelFormat = OverrideWithTextureFormat ? OverrideWithTextureFormat->GetPixelFormat(0) : PF_Unknown;
544 Объявляет — const bool bRequiresSinglePhysicalPool = OverrideWithTextureFormat ? OverrideWithTextureFormat->IsVirtualTexturedWithSinglePhysicalPool() : false;
546 Возвращает new FVirtualTextureAdapterRenderResource(this, Texture, FinalTileSize, FinalTileBorderSize, FinalPixelFormat, bRequiresSinglePhysicalPool)
```

<a id="sym-1359960"></a>

## UVirtualTextureAdapter::GetTextureClass

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 550 · function

```
ETextureClass UVirtualTextureAdapter::GetTextureClass() const
```

AST · строки 550–553

```
552 Возвращает ETextureClass::TwoD
```

<a id="sym-1359961"></a>

## UVirtualTextureAdapter::GetMaterialType

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 555 · function

```
EMaterialValueType UVirtualTextureAdapter::GetMaterialType() const
```

AST · строки 555–558

```
557 Возвращает MCT_TextureVirtual
```

<a id="sym-1359962"></a>

## UVirtualTextureAdapter::GetSurfaceWidth

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 560 · function

```
float UVirtualTextureAdapter::GetSurfaceWidth() const
```

AST · строки 560–563

```
562 Возвращает Texture ? Texture->GetSurfaceWidth() : 0
```

<a id="sym-1359963"></a>

## UVirtualTextureAdapter::GetSurfaceHeight

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 565 · function

```
float UVirtualTextureAdapter::GetSurfaceHeight() const
```

AST · строки 565–568

```
567 Возвращает Texture ? Texture->GetSurfaceHeight() : 0
```

<a id="sym-1359964"></a>

## UVirtualTextureAdapter::Flush

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 570 · function

```
void UVirtualTextureAdapter::Flush(FBox2f const & UVRect)
```

AST · строки 570–588

```
572 Объявляет — FTextureResource* Resource = GetResource();
573 Если (Resource == nullptr)
575   Завершает вызов без значения
578 Вызывает ENQUEUE_RENDER_COMMAND(VirtualTextureAdapterFlush)([Resource, UVRect](FRHICommandListBase&) { FVirtualTexture2DResource* VTResource = Resource->GetVirtualTexture2DResource(); IAllocatedVirtualTexture* AllocatedVT = VTResource ? VTResource->AcquireAllocatedVT() : nullptr; if (AllocatedVT != nullptr) { GetRendererModule().FlushVirtualTextureCache(AllocatedVT, UVRect.Min, UVRect.Max); } })
```

<a id="sym-1359965"></a>

## UVirtualTextureAdapter::Flush::__anoneeb6d2aa0202

Source/Runtime/Engine/Private/VT/VirtualTextureAdapter.cpp, строка 579 · function

```
UVirtualTextureAdapter::Flush::__anoneeb6d2aa0202(FRHICommandListBase&)
```

Лямбда AST · строки 579–587

```
578 Захват лямбды — [Resource, UVRect]
580 Объявляет — FVirtualTexture2DResource* VTResource = Resource->GetVirtualTexture2DResource();
581 Объявляет — IAllocatedVirtualTexture* AllocatedVT = VTResource ? VTResource->AcquireAllocatedVT() : nullptr;
583 Если (AllocatedVT != nullptr)
585   Вызывает GetRendererModule().FlushVirtualTextureCache(AllocatedVT, UVRect.Min, UVRect.Max)
```

<a id="sym-1359966"></a>

## FVirtualTextureBuildSettings::ClampAndAlignTileSize

Source/Runtime/Engine/Private/VT/VirtualTextureBuildSettings.cpp, строка 21 · function

```
int32 FVirtualTextureBuildSettings::ClampAndAlignTileSize(int32 InTileSize)
```

AST · строки 21–24

```
23 Возвращает FMath::RoundUpToPowerOfTwo(FMath::Clamp<uint32>(InTileSize, 16u, 1024u))
```

<a id="sym-1359967"></a>

## FVirtualTextureBuildSettings::ClampAndAlignTileBorderSize

Source/Runtime/Engine/Private/VT/VirtualTextureBuildSettings.cpp, строка 26 · function

```
int32 FVirtualTextureBuildSettings::ClampAndAlignTileBorderSize(int32 InTileBorderSize)
```

AST · строки 26–30

```
29 Возвращает (FMath::Clamp<uint32>(InTileBorderSize, 0u, 8u) + 1u) & ~1u
```

<a id="sym-1359968"></a>

## FVirtualTextureBuildSettings::Init

Source/Runtime/Engine/Private/VT/VirtualTextureBuildSettings.cpp, строка 32 · function

```
void FVirtualTextureBuildSettings::Init()
```

AST · строки 32–36

```
34 Записывает в TileSize значение ClampAndAlignTileSize(CVarVTTileSize.GetValueOnAnyThread())
35 Записывает в TileBorderSize значение ClampAndAlignTileBorderSize(CVarVTTileBorderSize.GetValueOnAnyThread())
```

<a id="sym-1359969"></a>

## UVirtualTextureBuilder::UVirtualTextureBuilder

Source/Runtime/Engine/Private/VT/VirtualTextureBuilder.cpp, строка 20 · function

```
UVirtualTextureBuilder::UVirtualTextureBuilder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–23

```
21 Инициализирует — : UObject(ObjectInitializer)
22 Пустое тело функции.
```

<a id="sym-1359970"></a>

## UVirtualTextureBuilder::~UVirtualTextureBuilder

Source/Runtime/Engine/Private/VT/VirtualTextureBuilder.cpp, строка 25 · function

```
UVirtualTextureBuilder::~UVirtualTextureBuilder()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-1359971"></a>

## UVirtualTextureBuilder::Serialize

Source/Runtime/Engine/Private/VT/VirtualTextureBuilder.cpp, строка 29 · function

```
void UVirtualTextureBuilder::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 29–79

```
31 Ветка препроцессора — #if WITH_EDITOR
32   Если (Ar.IsCooking() && Ar.IsSaving())
34     Объявляет — UVirtualTexture2D* TextureBackup = Texture;
35     Объявляет — UVirtualTexture2D* TextureMobileBackup = TextureMobile;
38     Если (!UseVirtualTexturing(Ar.CookingTarget()))
40       Записывает в Texture значение nullptr
41       Записывает в TextureMobile значение nullptr
44     Объявляет — int32 OverrideSVTTexture = Ar.CookingTarget()->GetConfigSystem()->GetIntOrDefault(TEXT("/Script/Engine.RendererSettings"), TEXT("OverrideSVTTexture"), -1, GEngineIni);
46     Если (OverrideSVTTexture >= 0)
48       Если (OverrideSVTTexture == 0)
50         Записывает в TextureMobile значение Texture
52       Иначе
54         Записывает в Texture значение TextureMobile
59     Если (!Ar.CookingTarget()->SupportsFeature(ETargetPlatformFeatures::DeferredRendering) && bSeparateTextureForMobile)
61       Записывает в Texture значение nullptr
64     Если (!Ar.CookingTarget()->SupportsFeature(ETargetPlatformFeatures::MobileRendering))
66       Записывает в TextureMobile значение nullptr
69     Вызывает Super::Serialize(Ar)
71     Записывает в Texture значение TextureBackup
72     Записывает в TextureMobile значение TextureMobileBackup
74   Фрагмент с неоднозначным синтаксисом — else
77 Вызывает Super::Serialize(Ar)
```

<a id="sym-1359972"></a>

## UVirtualTextureBuilder::PostLoad

Source/Runtime/Engine/Private/VT/VirtualTextureBuilder.cpp, строка 81 · function

```
void UVirtualTextureBuilder::PostLoad()
```

AST · строки 81–97

```
83 Вызывает Super::PostLoad()
86 Если (FPlatformProperties::RequiresCookedData())
88   Если (GetFeatureLevelShadingPath(GMaxRHIFeatureLevel) == EShadingPath::Mobile && bSeparateTextureForMobile)
90     Записывает в Texture значение nullptr
92   Иначе
94     Записывает в TextureMobile значение nullptr
```

<a id="sym-1359973"></a>

## UVirtualTextureBuilder::GetVirtualTexture

Source/Runtime/Engine/Private/VT/VirtualTextureBuilder.cpp, строка 99 · function

```
UVirtualTexture2D * UVirtualTextureBuilder::GetVirtualTexture(EShadingPath ShadingPath) const
```

AST · строки 99–107

```
101 Если (ShadingPath == EShadingPath::Mobile && bSeparateTextureForMobile)
103   Возвращает TextureMobile
106 Возвращает Texture
```

<a id="sym-1359974"></a>

## BuildVirtualTexture2D

Source/Runtime/Engine/Private/VT/VirtualTextureBuilder.cpp, строка 111 · function

```
void BuildVirtualTexture2D(UVirtualTexture2D * Texture,FVirtualTextureBuildDesc const & BuildDesc,bool bWaitForCompilation)
```

AST · строки 111–135

```
113 Записывает в Texture->VirtualTextureStreaming значение true
114 Записывает в Texture->LODGroup значение BuildDesc.LODGroup
116 Вызывает Texture->Settings.Init()
117 Записывает в Texture->Settings.TileSize значение BuildDesc.TileSize
118 Записывает в Texture->Settings.TileBorderSize значение BuildDesc.TileBorderSize
119 Записывает в Texture->LossyCompressionAmount значение BuildDesc.LossyCompressionAmount
121 Записывает в Texture->bSinglePhysicalSpace значение BuildDesc.bSinglePhysicalSpace
123 Цикл — for (int32 Layer = 0; Layer < BuildDesc.LayerCount; Layer++)
125   Вызывает Texture->SetLayerFormatSettings(Layer, BuildDesc.LayerFormatSettings[Layer])
128 Вызывает Texture->Source.InitLayered(BuildDesc.InSizeX, BuildDesc.InSizeY, 1, BuildDesc.LayerCount, 1, BuildDesc.LayerFormats.GetData(), BuildDesc.InData)
129 Вызывает Texture->PostEditChange()
131 Если (bWaitForCompilation)
133   Вызывает FTextureCompilingManager::Get().FinishCompilation({ Texture })
```

<a id="sym-1359975"></a>

## UVirtualTextureBuilder::BuildTexture

Source/Runtime/Engine/Private/VT/VirtualTextureBuilder.cpp, строка 138 · function

```
void UVirtualTextureBuilder::BuildTexture(EShadingPath ShadingPath,FVirtualTextureBuildDesc const & BuildDesc,bool bWaitForCompilation)
```

AST · строки 138–172

```
140 Если (!bSeparateTextureForMobile)
143   Записывает в TextureMobile значение nullptr
146 Если (ShadingPath == EShadingPath::Mobile)
148   Если (!bSeparateTextureForMobile)
150     Завершает вызов без значения
153   Записывает в BuildHash значение BuildDesc.BuildHash
154   Записывает в TextureMobile значение NewObject<UVirtualTexture2D>(this, TEXT("TextureMobile"))
155   Вызывает BuildVirtualTexture2D(TextureMobile, BuildDesc, bWaitForCompilation)
157 Иначе
159   Записывает в BuildHash значение BuildDesc.BuildHash
160   Записывает в Texture значение NewObject<UVirtualTexture2D>(this, TEXT("Texture"))
161   Вызывает BuildVirtualTexture2D(Texture, BuildDesc, bWaitForCompilation)
165 Цикл — for (TObjectIterator<URuntimeVirtualTextureComponent> It(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage); It; ++It)
167   Если (It->GetStreamingTexture() == this)
169     Вызывает It->MarkRenderStateDirty()
```

<a id="sym-1359976"></a>

## FVirtualTextureTileOffsetData::Init

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.cpp, строка 13 · function

```
void FVirtualTextureTileOffsetData::Init(uint32 InWidth,uint32 InHeight)
```

AST · строки 13–25

```
15 Записывает в Width значение FMath::Max(InWidth, 1u)
16 Записывает в Height значение FMath::Max(InHeight, 1u)
18 Объявляет — const uint32 SizePadded = FMath::RoundUpToPowerOfTwo(FMath::Max(Width, Height));
19 Записывает в MaxAddress значение SizePadded * SizePadded
21 Вызывает Addresses.Empty()
22 Вызывает Offsets.Empty()
23 Вызывает TileStates.Empty(MaxAddress)
24 Вызывает TileStates.Add(false, MaxAddress)
```

<a id="sym-1359977"></a>

## FVirtualTextureTileOffsetData::AddTile

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.cpp, строка 27 · function

```
void FVirtualTextureTileOffsetData::AddTile(uint32 InAddress)
```

AST · строки 27–30

```
29 Записывает в TileStates[InAddress] значение true
```

<a id="sym-1359978"></a>

## FVirtualTextureTileOffsetData::Finalize

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.cpp, строка 32 · function

```
void FVirtualTextureTileOffsetData::Finalize()
```

AST · строки 32–57

```
34 Объявляет — uint32 Offset = 0;
35 Объявляет — uint32 StartAddress = 0;
36 Объявляет — bool bCurrentState = TileStates[0];
38 Вызывает Addresses.Add(StartAddress)
39 Вызывает Offsets.Add(bCurrentState ? Offset : ~0u)
41 Цикл — for (uint32 Address = 1; Address < MaxAddress; ++Address)
43   Объявляет — const bool bState = TileStates[Address];
44   Если (bState != bCurrentState)
46     Обновляет Offset операцией += с bCurrentState ? Address - StartAddress : 0
48     Записывает в StartAddress значение Address
49     Записывает в bCurrentState значение bState
51     Вызывает Addresses.Add(StartAddress)
52     Вызывает Offsets.Add(bCurrentState ? Offset : ~0u)
56 Вызывает TileStates.Empty()
```

<a id="sym-1359979"></a>

## FVirtualTextureTileOffsetData::GetTileOffset

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.cpp, строка 61 · function

```
uint32 FVirtualTextureTileOffsetData::GetTileOffset(uint32 InAddress) const
```

AST · строки 61–73

```
63 Объявляет — const int32 BlockIndex = Algo::UpperBound(Addresses, InAddress) - 1;
64 Объявляет — const uint32 BaseOffset = Offsets[BlockIndex];
65 Если (BaseOffset == ~0u)
68   Возвращает ~0u
70 Объявляет — const uint32 BaseAddress = Addresses[BlockIndex];
71 Объявляет — const uint32 LocalOffset = InAddress - BaseAddress;
72 Возвращает BaseOffset + LocalOffset
```

<a id="sym-1359980"></a>

## FVirtualTextureBuiltData::GetDiskMemoryFootprint

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.cpp, строка 75 · function

```
uint64 FVirtualTextureBuiltData::GetDiskMemoryFootprint() const
```

AST · строки 75–83

```
77 Объявляет — uint64 result = 0;
78 Цикл — for (int32 ChunkId = 0; ChunkId < Chunks.Num(); ChunkId++)
80   Обновляет result операцией += с Chunks[ChunkId].SizeInBytes
82 Возвращает result
```

<a id="sym-1359981"></a>

## FVirtualTextureBuiltData::GetMemoryFootprint

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.cpp, строка 85 · function

```
uint32 FVirtualTextureBuiltData::GetMemoryFootprint() const
```

AST · строки 85–98

```
87 Объявляет — uint32 TotalSize = sizeof(*this);
89 Обновляет TotalSize операцией += с Chunks.GetAllocatedSize()
90 Перебор — for (const FVirtualTextureDataChunk& Chunk : Chunks)
92   Обновляет TotalSize операцией += с Chunk.GetMemoryFootprint()
95 Обновляет TotalSize операцией += с GetTileMemoryFootprint()
97 Возвращает TotalSize
```

<a id="sym-1359982"></a>

## FVirtualTextureBuiltData::GetTileMemoryFootprint

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.cpp, строка 100 · function

```
uint32 FVirtualTextureBuiltData::GetTileMemoryFootprint() const
```

AST · строки 100–119

```
102 Объявляет — uint64 TotalSize = 0;
105 Обновляет TotalSize операцией += с TileOffsetInChunk.GetAllocatedSize()
106 Обновляет TotalSize операцией += с TileIndexPerChunk.GetAllocatedSize()
107 Обновляет TotalSize операцией += с TileIndexPerMip.GetAllocatedSize()
110 Обновляет TotalSize операцией += с ChunkIndexPerMip.GetAllocatedSize()
111 Обновляет TotalSize операцией += с BaseOffsetPerMip.GetAllocatedSize()
112 Перебор — for (FVirtualTextureTileOffsetData const& Data : TileOffsetData)
114   Обновляет TotalSize операцией += с Data.Addresses.GetAllocatedSize()
115   Обновляет TotalSize операцией += с Data.Offsets.GetAllocatedSize()
118 Возвращает IntCastChecked<uint32>( TotalSize )
```

<a id="sym-1359983"></a>

## FVirtualTextureBuiltData::GetNumTileHeaders

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.cpp, строка 121 · function

```
uint32 FVirtualTextureBuiltData::GetNumTileHeaders() const
```

Возвращает результат TileOffsetInChunk.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает TileOffsetInChunk.Num()
```

<a id="sym-1359984"></a>

## FVirtualTextureBuiltData::IsLegacyData

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.cpp, строка 126 · function

```
bool FVirtualTextureBuiltData::IsLegacyData() const
```

AST · строки 126–129

```
128 Возвращает TileOffsetInChunk.Num() > 0
```

<a id="sym-1359985"></a>

## FVirtualTextureBuiltData::GetTileIndex_Legacy

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.cpp, строка 131 · function

```
uint32 FVirtualTextureBuiltData::GetTileIndex_Legacy(uint8 vLevel,uint32 vAddress) const
```

AST · строки 131–141

```
133 Вызывает check(vLevel < NumMips)
134 Объявляет — const uint32 TileIndex = TileIndexPerMip[vLevel] + vAddress * NumLayers;
135 Если (TileIndex >= TileIndexPerMip[vLevel + 1])
138   Возвращает ~0u
140 Возвращает TileIndex
```

<a id="sym-1359986"></a>

## FVirtualTextureBuiltData::GetTileOffset_Legacy

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.cpp, строка 143 · function

```
uint32 FVirtualTextureBuiltData::GetTileOffset_Legacy(uint32 ChunkIndex,uint32 TileIndex) const
```

AST · строки 143–154

```
145 Вызывает check(TileIndex >= TileIndexPerChunk[ChunkIndex])
146 Если (TileIndex < TileIndexPerChunk[ChunkIndex + 1])
148   Возвращает TileOffsetInChunk[TileIndex]
153 Возвращает Chunks[ChunkIndex].SizeInBytes
```

<a id="sym-1359987"></a>

## FVirtualTextureBuiltData::IsValidAddress

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.cpp, строка 156 · function

```
bool FVirtualTextureBuiltData::IsValidAddress(uint32 vLevel,uint32 vAddress)
```

AST · строки 156–175

```
158 Объявляет — bool bIsValid = false;
160 Если (IsLegacyData())
162   Записывает в bIsValid значение GetTileIndex_Legacy(vLevel, vAddress) != ~0u
164 Иначе
166   Если (TileOffsetData.IsValidIndex(vLevel))
168     Объявляет — const uint32 X = FMath::ReverseMortonCode2(vAddress);
169     Объявляет — const uint32 Y = FMath::ReverseMortonCode2(vAddress >> 1);
170     Записывает в bIsValid значение X < TileOffsetData[vLevel].Width && Y < TileOffsetData[vLevel].Height
174 Возвращает bIsValid
```

<a id="sym-1359988"></a>

## FVirtualTextureBuiltData::GetChunkIndex

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.cpp, строка 177 · function

```
int32 FVirtualTextureBuiltData::GetChunkIndex(uint8 vLevel) const
```

AST · строки 177–180

```
179 Возвращает ChunkIndexPerMip.IsValidIndex(vLevel) ? ChunkIndexPerMip[vLevel] : -1
```

<a id="sym-1359989"></a>

## FVirtualTextureBuiltData::GetTileOffset

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.cpp, строка 182 · function

```
uint32 FVirtualTextureBuiltData::GetTileOffset(uint32 vLevel,uint32 vAddress,uint32 LayerIndex) const
```

AST · строки 182–220

```
184 Объявляет — uint32 Offset = ~0u;
186 Если (IsLegacyData())
188   Объявляет — const uint32 TileIndex = GetTileIndex_Legacy(vLevel, vAddress);
189   Если (TileIndex != ~0u)
192     Объявляет — const int32 ChunkIndex = GetChunkIndex(vLevel);
193     Объявляет — const uint32 TileOffset = GetTileOffset_Legacy(ChunkIndex, TileIndex);
194     Объявляет — const uint32 NextTileOffset = GetTileOffset_Legacy(ChunkIndex, TileIndex + GetNumLayers());
195     Если (TileOffset != NextTileOffset)
197       Записывает в Offset значение GetTileOffset_Legacy(ChunkIndex, TileIndex + LayerIndex)
201 Иначе
203   Если (BaseOffsetPerMip.IsValidIndex(vLevel) && TileOffsetData.IsValidIndex(vLevel))
206     Объявляет — const uint32 BaseOffset = BaseOffsetPerMip[vLevel];
207     Объявляет — const uint32 TileOffset = TileOffsetData[vLevel].GetTileOffset(vAddress);
208     Если (BaseOffset != ~0u && TileOffset != ~0u)
210       Объявляет — const uint32 TileDataSize = TileDataOffsetPerLayer.Last();
211       Объявляет — const uint32 LayerDataOffset = LayerIndex == 0 ? 0 : TileDataOffsetPerLayer[LayerIndex - 1];
213       Объявляет — int64 Offset64 = BaseOffset + (int64) TileOffset * TileDataSize + LayerDataOffset;
214       Записывает в Offset значение IntCastChecked<uint32>( Offset64 )
219 Возвращает Offset
```

<a id="sym-1359990"></a>

## FVirtualTextureBuiltData::Serialize

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.cpp, строка 222 · function

```
void FVirtualTextureBuiltData::Serialize(FArchive & Ar,UObject * Owner,int32 FirstMipToSerialize)
```

AST · строки 222–402

```
224 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureDataChunk::Serialize)
226 Вызывает check(FirstMipToSerialize == 0 || Ar.IsSaving())
227 Объявляет — const bool bStripMips = (FirstMipToSerialize > 0);
228 Объявляет — uint32 NumChunksToStrip = 0u;
230 Объявляет — bool bCooked = Ar.IsCooking();
231 Операция — Ar << bCooked
233 Операция — Ar << NumLayers
234 Операция — Ar << WidthInBlocks
235 Операция — Ar << HeightInBlocks
236 Операция — Ar << TileSize
237 Операция — Ar << TileBorderSize
238 Операция — Ar << TileDataOffsetPerLayer
240 Если (!bStripMips)
242   Операция — Ar << NumMips
243   Операция — Ar << Width
244   Операция — Ar << Height
245   Операция — Ar << ChunkIndexPerMip
246   Операция — Ar << BaseOffsetPerMip
247   Операция — Ar << TileOffsetData
248   Операция — Ar << TileIndexPerChunk
249   Операция — Ar << TileIndexPerMip
250   Операция — Ar << TileOffsetInChunk
252 Иначе
254   Вызывает check((uint32)FirstMipToSerialize < NumMips)
255   Записывает в NumChunksToStrip значение ChunkIndexPerMip[FirstMipToSerialize]
257   Объявляет — uint32 NumMipsToSerialize = NumMips - FirstMipToSerialize;
258   Объявляет — uint32 WidthToSerialize = Width >> FirstMipToSerialize;
259   Объявляет — uint32 HeightToSerialize = Height >> FirstMipToSerialize;
261   Объявляет — TArray<uint32> StrippedChunkIndexPerMip;
262   Объявляет — TArray<uint32> StrippedBaseOffsetPerMip;
263   Объявляет — TArray<FVirtualTextureTileOffsetData> StrippedTileOffsetData;
264   Объявляет — TArray<uint32> StrippedTileIndexPerChunk;
265   Объявляет — TArray<uint32> StrippedTileIndexPerMip;
266   Объявляет — TArray<uint32> StrippedTileOffsetInChunk;
268   Вызывает StrippedChunkIndexPerMip.Reserve(ChunkIndexPerMip.Num() - FirstMipToSerialize)
269   Цикл — for (int32 i = FirstMipToSerialize; i < ChunkIndexPerMip.Num(); ++i)
271     Вызывает check(ChunkIndexPerMip[i] >= NumChunksToStrip)
272     Вызывает StrippedChunkIndexPerMip.Add(ChunkIndexPerMip[i] - NumChunksToStrip)
275   Вызывает StrippedBaseOffsetPerMip.Reserve(BaseOffsetPerMip.Num() - FirstMipToSerialize)
276   Цикл — for (int32 i = FirstMipToSerialize; i < BaseOffsetPerMip.Num(); ++i)
278     Вызывает StrippedBaseOffsetPerMip.Add(BaseOffsetPerMip[i])
281   Вызывает StrippedTileOffsetData.Reserve(TileOffsetData.Num() - FirstMipToSerialize)
282   Цикл — for (int32 i = FirstMipToSerialize; i < TileOffsetData.Num(); ++i)
284     Вызывает StrippedTileOffsetData.Add(TileOffsetData[i])
287   Объявляет — const bool bHasLegacyData = TileOffsetInChunk.Num() > 0;
288   Если (bHasLegacyData)
290     Объявляет — const uint32 NumTilesToStrip = TileIndexPerMip[FirstMipToSerialize];
291     Вызывает check(NumTilesToStrip < (uint32)TileOffsetInChunk.Num())
293     Вызывает StrippedTileIndexPerChunk.Reserve(TileIndexPerChunk.Num() - NumChunksToStrip)
294     Цикл — for (int32 i = NumChunksToStrip; i < TileIndexPerChunk.Num(); ++i)
297       Вызывает StrippedTileIndexPerChunk.Add(TileIndexPerChunk[i] - FMath::Min(NumTilesToStrip, TileIndexPerChunk[i]))
300     Вызывает StrippedTileIndexPerMip.Reserve(TileIndexPerMip.Num() - FirstMipToSerialize)
301     Цикл — for (int32 i = FirstMipToSerialize; i < TileIndexPerMip.Num(); ++i)
303       Вызывает check(TileIndexPerMip[i] >= NumTilesToStrip)
304       Вызывает StrippedTileIndexPerMip.Add(TileIndexPerMip[i] - NumTilesToStrip)
307     Вызывает StrippedTileOffsetInChunk.Reserve(TileOffsetInChunk.Num() - NumTilesToStrip)
308     Цикл — for (int32 i = NumTilesToStrip; i < TileOffsetInChunk.Num(); ++i)
311       Вызывает StrippedTileOffsetInChunk.Add(TileOffsetInChunk[i])
315   Операция — Ar << NumMipsToSerialize
316   Операция — Ar << WidthToSerialize
317   Операция — Ar << HeightToSerialize
318   Операция — Ar << StrippedChunkIndexPerMip
319   Операция — Ar << StrippedBaseOffsetPerMip
320   Операция — Ar << StrippedTileOffsetData
321   Операция — Ar << StrippedTileIndexPerChunk
322   Операция — Ar << StrippedTileIndexPerMip
323   Операция — Ar << StrippedTileOffsetInChunk
328 Объявляет — const UEnum* PixelFormatEnum = UTexture::GetPixelFormatEnum();
329 Если (Ar.IsLoading())
331   Вызывает checkf(NumLayers <= VIRTUALTEXTURE_DATA_MAXLAYERS, TEXT("Trying to load FVirtualTextureBuiltData with %d layers, only %d layers supported"), NumLayers, VIRTUALTEXTURE_DATA_MAXLAYERS)
333   Цикл — for (uint32 Layer = 0; Layer < NumLayers; Layer++)
335     Объявляет — FString PixelFormatString;
336     Операция — Ar << PixelFormatString
337     Записывает в LayerTypes[Layer] значение (EPixelFormat)PixelFormatEnum->GetValueByName(*PixelFormatString)
340 Иначе
340   Если (Ar.IsSaving())
342     Цикл — for (uint32 Layer = 0; Layer < NumLayers; Layer++)
344       Объявляет — FString PixelFormatString = PixelFormatEnum->GetNameByValue(LayerTypes[Layer]).GetPlainNameString();
345       Операция — Ar << PixelFormatString
349 Цикл — for (uint32 Layer = 0; Layer < NumLayers; Layer++)
351   Операция — Ar << LayerFallbackColors[Layer]
355 Объявляет — int32 NumChunksToSerialize = Chunks.Num() - NumChunksToStrip;
356 Операция — Ar << NumChunksToSerialize
358 Если (Ar.IsLoading())
360   Вызывает Chunks.Reserve(NumChunksToSerialize)
362   Вызывает Chunks.SetNum(NumChunksToSerialize)
365 Объявляет — int32 SerialzeChunkId = 0;
366 Цикл — for (int32 ChunkId = NumChunksToStrip; ChunkId < Chunks.Num(); ChunkId++)
368   Объявляет — FVirtualTextureDataChunk& Chunk = Chunks[ChunkId];
370   Операция — Ar << Chunk.BulkDataHash
371   Операция — Ar << Chunk.SizeInBytes
372   Операция — Ar << Chunk.CodecPayloadSize
373   Цикл — for (uint32 LayerIndex = 0u; LayerIndex < NumLayers; ++LayerIndex)
375     Операция — Ar << Chunk.CodecType[LayerIndex]
376     Операция — Ar << Chunk.CodecPayloadOffset[LayerIndex]
379   Вызывает Chunk.BulkData.Serialize(Ar, Owner, SerialzeChunkId, false)
381   Ветка препроцессора — #if WITH_EDITORONLY_DATA
382     Если (!bCooked)
384       Операция — Ar << Chunk.DerivedDataKey
385       Если (Ar.IsLoading() && !Ar.IsCooking())
387         Вызывает Chunk.ShortenKey(Chunk.DerivedDataKey, Chunk.ShortDerivedDataKey)
394     Если (Chunk.BulkData.GetBulkDataSize() == 0 && !Chunk.DerivedDataKey.IsEmpty())
396       Вызывает Chunk.BulkData.RemoveBulkData()
400   Операция — SerialzeChunkId++
```

<a id="sym-1359991"></a>

## FBulkDataLockedScope::~FBulkDataLockedScope

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.cpp, строка 406 · function

```
FBulkDataLockedScope::~FBulkDataLockedScope()
```

AST · строки 406–412

```
408 Если (BulkData)
410   Вызывает BulkData->Unlock()
```

<a id="sym-1359992"></a>

## FVirtualTextureBuiltData::ValidateData

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.cpp, строка 417 · function

```
bool FVirtualTextureBuiltData::ValidateData(FStringView const & InDDCDebugContext,bool bValidateCompression) const
```

AST с фрагментами · строки 417–521

```
419 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureBuiltData::ValidateCompression)
421 Объявляет — const uint32 TilePixelSize = GetPhysicalTileSize();
422 Объявляет — TArray<uint8> UncompressedResult;
423 Объявляет — FSharedBuffer ChunkDataDDC;
425 Объявляет — const FString TextureName(InDDCDebugContext);
427 Объявляет — bool bResult = true;
428 Цикл — for (int32 ChunkIndex = 0; bResult && ChunkIndex < Chunks.Num(); ++ChunkIndex)
430   Объявляет — const FVirtualTextureDataChunk& Chunk = Chunks[ChunkIndex];
431   Объявляет — FBulkDataLockedScope BulkDataLockedScope;
433   Объявляет — const void* ChunkData = nullptr;
434   Объявляет — int64 ChunkDataSize = 0;
435   Если (Chunk.BulkData.GetBulkDataSize() > 0)
437     Записывает в ChunkDataSize значение Chunk.BulkData.GetBulkDataSize()
438     Записывает в ChunkData значение Chunk.BulkData.LockReadOnly()
439     Записывает в BulkDataLockedScope.BulkData значение &Chunk.BulkData
441   Ветка препроцессора — #if WITH_EDITORONLY_DATA
442     Операция — else { ChunkDataDDC.Reset()
445     Объявляет — using namespace UE::DerivedData;
446     Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
447     Вызывает GetCache().GetValue({{{InDDCDebugContext}, ConvertLegacyCacheKey(Chunk.DerivedDataKey)}}, BlockingOwner, [&ChunkDataDDC](FCacheGetValueResponse&& Response) { ChunkDataDDC = Response.Value.GetData().Decompress(); })
451     Вызывает BlockingOwner.Wait()
453     Если (ChunkDataDDC.IsNull())
455       Вызывает UE_LOGF(LogTexture, Log, "Virtual Texture %ls failed to retrieve DDC data (%ls) for chunk %d", *TextureName, *Chunk.DerivedDataKey, ChunkIndex)
456       Записывает в bResult значение false
457       Выходит из ближайшего цикла или switch — break;
460     Записывает в ChunkData значение ChunkDataDDC.GetData()
461     Записывает в ChunkDataSize значение ChunkDataDDC.GetSize()
462     Фрагмент с неоднозначным синтаксисом — }
465   Если (!ChunkData || ChunkDataSize < sizeof(FVirtualTextureChunkHeader))
467     Вызывает UE_LOGF(LogTexture, Error, "Virtual Texture %ls has invalid size %lld for chunk %d", *TextureName, ChunkDataSize, ChunkIndex)
468     Записывает в bResult значение false
469     Выходит из ближайшего цикла или switch — break;
472   Объявляет — FSHAHash Hash;
473   Вызывает FSHA1::HashBuffer(ChunkData, ChunkDataSize, Hash.Hash)
474   Если (Hash != Chunk.BulkDataHash)
476     Вызывает UE_LOGF(LogTexture, Error, "Virtual Texture %ls has invalid hash for chunk %d", *TextureName, ChunkIndex)
477     Записывает в bResult значение false
478     Выходит из ближайшего цикла или switch — break;
481   Если (bValidateCompression && IsLegacyData())
483     Объявляет — uint32 TileIndex = TileIndexPerChunk[ChunkIndex];
484     Цикл с условием — while (bResult && TileIndex < TileIndexPerChunk[ChunkIndex + 1])
486       Цикл — for (uint32 LayerIndex = 0u; LayerIndex < GetNumLayers(); ++LayerIndex)
488         Объявляет — const EVirtualTextureCodec VTCodec = Chunk.CodecType[LayerIndex];
489         Объявляет — const EPixelFormat LayerFormat = LayerTypes[LayerIndex];
490         Объявляет — const uint32 TileWidthInBlocks = FMath::DivideAndRoundUp(TilePixelSize, (uint32)GPixelFormats[LayerFormat].BlockSizeX);
491         Объявляет — const uint32 TileHeightInBlocks = FMath::DivideAndRoundUp(TilePixelSize, (uint32)GPixelFormats[LayerFormat].BlockSizeY);
492         Объявляет — const uint32 PackedStride = TileWidthInBlocks * GPixelFormats[LayerFormat].BlockBytes;
493         Объявляет — const size_t PackedOutputSize = PackedStride * TileHeightInBlocks;
495         Если (VTCodec == EVirtualTextureCodec::ZippedGPU_DEPRECATED)
497           Объявляет — const uint32 TileOffset = GetTileOffset_Legacy(ChunkIndex, TileIndex);
498           Объявляет — const uint32 NextTileOffset = GetTileOffset_Legacy(ChunkIndex, TileIndex + 1);
499           Вызывает check(NextTileOffset >= TileOffset)
500           Если (NextTileOffset > TileOffset)
502             Объявляет — const uint32 CompressedTileSize = NextTileOffset - TileOffset;
504             Вызывает UncompressedResult.SetNumUninitialized(PackedOutputSize, EAllowShrinking::No)
505             Объявляет — const bool bUncompressResult = FCompression::UncompressMemory(NAME_Zlib, UncompressedResult.GetData(), PackedOutputSize, static_cast<const uint8*>(ChunkData) + TileOffset, CompressedTileSize);
506             Если (!bUncompressResult)
508               Вызывает UE_LOGF(LogTexture, Error, "Virtual Texture %ls failed to validate compression for chunk %d", *TextureName, ChunkIndex)
509               Записывает в bResult значение false
510               Выходит из ближайшего цикла или switch — break;
514         Операция — ++TileIndex
520 Возвращает bResult
```

<a id="sym-1359993"></a>

## FVirtualTextureBuiltData::ValidateData::__anon33dfdf630102

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.cpp, строка 448 · function

```
FVirtualTextureBuiltData::ValidateData::__anon33dfdf630102(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 448–450

```
447 Захват лямбды — [&ChunkDataDDC]
449 Записывает в ChunkDataDDC значение Response.Value.GetData().Decompress()
```

<a id="sym-1359994"></a>

## FVirtualTextureDataChunk::ShortenKey

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.cpp, строка 525 · function

```
bool FVirtualTextureDataChunk::ShortenKey(const FString & CacheKey,FString & Result)
```

AST · строки 525–555

```
527 Операция — #define MAX_BACKEND_KEY_LENGTH (120)
529 Записывает в Result значение FString(CacheKey)
530 Если (Result.Len() <= MAX_BACKEND_KEY_LENGTH)
532   Возвращает false
535 Объявляет — FSHA1 HashState;
536 Объявляет — int32 Length = Result.Len();
537 Вызывает HashState.Update((const uint8*)&Length, sizeof(int32))
539 Объявляет — auto ResultSrc = StringCast<UCS2CHAR>(*Result);
540 Объявляет — uint32 CRCofPayload(FCrc::MemCrc32(ResultSrc.Get(), Length * sizeof(UCS2CHAR)));
542 Вызывает HashState.Update((const uint8*)&CRCofPayload, sizeof(uint32))
543 Вызывает HashState.Update((const uint8*)ResultSrc.Get(), Length * sizeof(UCS2CHAR))
545 Вызывает HashState.Final()
546 Объявляет — uint8 Hash[FSHA1::DigestSize];
547 Вызывает HashState.GetHash(Hash)
548 Объявляет — FString HashString = BytesToHex(Hash, FSHA1::DigestSize);
550 Объявляет — int32 HashStringSize = HashString.Len();
551 Объявляет — int32 OriginalPart = MAX_BACKEND_KEY_LENGTH - HashStringSize - 2;
552 Записывает в Result значение Result.Left(OriginalPart) + TEXT("__") + HashString
553 Вызывает check(Result.Len() == MAX_BACKEND_KEY_LENGTH && Result.Len() > 0)
554 Возвращает true
```

<a id="sym-1359995"></a>

## FVirtualTextureDataChunk::StoreInDerivedDataCache

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.cpp, строка 557 · function

```
int64 FVirtualTextureDataChunk::StoreInDerivedDataCache(const FStringView InKey,const FStringView InName,const bool bInReplaceExisting)
```

AST · строки 557–585

```
559 Объявляет — using namespace UE;
560 Объявляет — using namespace UE::DerivedData;
562 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureDataChunk::StoreInDerivedDataCache)
564 Объявляет — const int64 BulkDataSizeInBytes = BulkData.GetBulkDataSize();
565 Вызывает check(BulkDataSizeInBytes > 0)
567 Объявляет — const FSharedString Name = InName;
568 Объявляет — const FCacheKey Key = ConvertLegacyCacheKey(InKey);
569 Объявляет — FValue Value = FValue::Compress(FSharedBuffer::MakeView(BulkData.Lock(LOCK_READ_ONLY), BulkDataSizeInBytes));
570 Вызывает BulkData.Unlock()
572 Объявляет — FRequestOwner AsyncOwner(EPriority::Normal);
573 Объявляет — const ECachePolicy Policy = bInReplaceExisting ? ECachePolicy::Store : ECachePolicy::Default;
574 Вызывает GetCache().PutValue({{Name, Key, MoveTemp(Value), Policy}}, AsyncOwner)
575 Вызывает AsyncOwner.KeepAlive()
577 Записывает в DerivedDataKey значение InKey
578 Вызывает ShortenKey(DerivedDataKey, ShortDerivedDataKey)
580 Записывает в DerivedData значение FDerivedData(Name, Key)
583 Вызывает BulkData.RemoveBulkData()
584 Возвращает BulkDataSizeInBytes
```

<a id="sym-1359996"></a>

## FVirtualTextureDataChunk::FVirtualTextureDataChunk

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 49 · function

```
FVirtualTextureDataChunk::FVirtualTextureDataChunk()
```

AST · строки 49–55

```
50 Инициализирует — : SizeInBytes(0u) , CodecPayloadSize(0u)
53 Вызывает FMemory::Memzero(CodecPayloadOffset)
54 Вызывает FMemory::Memzero(CodecType)
```

<a id="sym-1359997"></a>

## FVirtualTextureDataChunk::GetMemoryFootprint

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 57 · function

```
uint32 FVirtualTextureDataChunk::GetMemoryFootprint() const
```

AST · строки 57–62

```
60 Объявляет — static constexpr uint32 MemoryFootprint = uint32(sizeof(BulkData) + sizeof(SizeInBytes) + sizeof(CodecPayloadOffset) + sizeof(CodecPayloadSize) + sizeof(CodecType));
61 Возвращает MemoryFootprint
```

<a id="sym-1359998"></a>

## FVirtualTextureDataChunk::ShortenKey

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 70 · prototype

```
bool FVirtualTextureDataChunk::ShortenKey(const FString & CacheKey,FString & Result)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359994)

<a id="sym-1359999"></a>

## FVirtualTextureDataChunk::StoreInDerivedDataCache

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 73 · prototype

```
int64 FVirtualTextureDataChunk::StoreInDerivedDataCache(FStringView InKey,FStringView InName,bool bReplaceExisting)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359995)

<a id="sym-1360000"></a>

## FVirtualTextureTileOffsetData::Init

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 93 · prototype

```
void FVirtualTextureTileOffsetData::Init(uint32 InWidth,uint32 InHeight)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359976)

Комментарий исходника

```
Call at start of building the data before any calls to AddTile(). The entire area is initialized as empty.
```

