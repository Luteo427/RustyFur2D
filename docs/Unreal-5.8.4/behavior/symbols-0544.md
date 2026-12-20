# Записи 543001–544000

[По модулям](README.md) · [Предыдущий том](symbols-0543.md) · [Следующий том](symbols-0545.md)

<a id="sym-543001"></a>

## USocialManager::GetGameInstance

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 730 · function

```
UGameInstance & USocialManager::GetGameInstance() const
```

Границы Ctags · строки 730–733

```
732 Возвращает *GetTypedOuter<UGameInstance>()
```

<a id="sym-543002"></a>

## USocialManager::CreateSocialToolkit

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 735 · function

```
USocialToolkit & USocialManager::CreateSocialToolkit(ULocalPlayer & OwningLocalPlayer,int32 LocalPlayerIndex)
```

Границы Ctags · строки 735–749

```
737 Перебор — for (USocialToolkit* ExistingToolkit : SocialToolkits)
739   Вызывает check(&OwningLocalPlayer != ExistingToolkit->GetOwningLocalPlayerPtr())
741 Вызывает check(ToolkitClass)
743 Объявляет — USocialToolkit* NewToolkit = NewObject<USocialToolkit>(this, ToolkitClass);
744 Вызывает SocialToolkits.Insert(NewToolkit, LocalPlayerIndex)
745 Вызывает NewToolkit->InitializeToolkit(OwningLocalPlayer)
746 Вызывает OnToolkitCreatedInternal(*NewToolkit)
747 Вызывает NewToolkit->OnToolkitReset().AddUObject(this, &USocialManager::HandleToolkitReset, NewToolkit->GetLocalUserNum())
748 Возвращает *NewToolkit
```

<a id="sym-543003"></a>

## USocialManager::RegisterSecondaryPlayer

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 751 · function

```
void USocialManager::RegisterSecondaryPlayer(int32 LocalPlayerNum,const FOnJoinPartyComplete & JoinDelegate)
```

AST · строки 751–794

```
753 Объявляет — USocialToolkit* SocialToolkit = GetSocialToolkit(LocalPlayerNum);
754 Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
755 Объявляет — USocialParty* PersistentParty = GetPersistentParty();
757 Если (PartyInterface != nullptr && PersistentParty != nullptr)
759   Объявляет — FUniqueNetIdRepl PrimaryUserId = GetFirstLocalUserId(ESocialSubsystem::Primary);
760   Объявляет — FUniqueNetIdRepl SecondaryUserId = SocialToolkit->GetLocalUser().GetUserId(ESocialSubsystem::Primary);
762   Если (PrimaryUserId.IsValid() && SecondaryUserId.IsValid())
765     Если (PersistentParty->GetPartyMember(SecondaryUserId))
767       Вызывает PersistentParty->RemoveLocalMember(SecondaryUserId, USocialParty::FOnLeavePartyAttemptComplete::CreateWeakLambda(this, [this, LocalPlayerNum, JoinDelegate](ELeavePartyCompletionResult LeaveResult) { if (LeaveResult == ELeavePartyCompletionResult::Succeeded) { RegisterSecondaryPlayer(LocalPlayerNum, JoinDelegate); } else { UE_LOGF(LogParty, Warning, "RegisterSecondaryPlayer RemoveLocalMember failed LeaveResult=%ls", ToString(LeaveResult)); USocialToolkit* LambdaSocialToolkit = GetSocialToolkit(LocalPlayerNum); USocialParty* LambdaPersistentParty = GetPersistentParty(); FUniqueNetIdRepl LambdaSecondaryUserId = LambdaSocialToolkit->GetLocalUser().GetUserId(ESocialSubsystem::Primary); JoinDelegate.Execute(*LambdaSecondaryUserId, LambdaPersistentParty->GetPartyId(), EJoinPartyCompletionResult::UnknownClientFailure, 0); } }))
783     Иначе
785       Объявляет — FString JoinInfoStr = PartyInterface->MakeJoinInfoJson(*PrimaryUserId, PersistentParty->GetPartyId());
786       Объявляет — IOnlinePartyJoinInfoConstPtr JoinInfo = PartyInterface->MakeJoinInfoFromJson(JoinInfoStr);
787       Если (JoinInfo && JoinInfo->IsValid())
789         Вызывает PartyInterface->JoinParty(*SecondaryUserId, *JoinInfo, JoinDelegate)
```

<a id="sym-543004"></a>

## USocialManager::RegisterSecondaryPlayer::__anon65a5a91c0202

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 768 · function

```
USocialManager::RegisterSecondaryPlayer::__anon65a5a91c0202(ELeavePartyCompletionResult LeaveResult)
```

Лямбда AST · строки 768–781

```
767 Захват лямбды — [this, LocalPlayerNum, JoinDelegate]
769 Если (LeaveResult == ELeavePartyCompletionResult::Succeeded)
771   Вызывает RegisterSecondaryPlayer(LocalPlayerNum, JoinDelegate)
773 Иначе
775   Вызывает UE_LOGF(LogParty, Warning, "RegisterSecondaryPlayer RemoveLocalMember failed LeaveResult=%ls", ToString(LeaveResult))
776   Объявляет — USocialToolkit* LambdaSocialToolkit = GetSocialToolkit(LocalPlayerNum);
777   Объявляет — USocialParty* LambdaPersistentParty = GetPersistentParty();
778   Объявляет — FUniqueNetIdRepl LambdaSecondaryUserId = LambdaSocialToolkit->GetLocalUser().GetUserId(ESocialSubsystem::Primary);
779   Вызывает JoinDelegate.Execute(*LambdaSecondaryUserId, LambdaPersistentParty->GetPartyId(), EJoinPartyCompletionResult::UnknownClientFailure, 0)
```

<a id="sym-543005"></a>

## USocialManager::QueryPartyJoinabilityInternal

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 796 · function

```
void USocialManager::QueryPartyJoinabilityInternal(FJoinPartyAttempt & JoinAttempt)
```

AST · строки 796–810

```
798 Объявляет — FUniqueNetIdRepl LocalUserId = GetFirstLocalUserId(ESocialSubsystem::Primary);
799 Если (ensure(LocalUserId.IsValid()) && ensure(JoinAttempt.JoinInfo.IsValid()))
801   Вызывает JoinAttempt.ActionTimeTracker.BeginStep(FJoinPartyAttempt::Step_QueryJoinability)
803   Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
804   Вызывает PartyInterface->QueryPartyJoinability(*LocalUserId, *JoinAttempt.JoinInfo, FOnQueryPartyJoinabilityCompleteEx::CreateUObject(this, &USocialManager::HandleQueryJoinabilityComplete, JoinAttempt.JoinInfo->GetPartyTypeId()))
806 Иначе
808   Вызывает FinishJoinPartyAttempt(JoinAttempt, FJoinPartyResult(EJoinPartyCompletionResult::UnknownClientFailure))
```

<a id="sym-543006"></a>

## USocialManager::JoinPartyInternal

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 812 · function

```
void USocialManager::JoinPartyInternal(FJoinPartyAttempt & JoinAttempt)
```

AST · строки 812–826

```
814 Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
815 Объявляет — FUniqueNetIdRepl LocalUserId = GetFirstLocalUserId(ESocialSubsystem::Primary);
816 Если (LocalUserId.IsValid())
818   Вызывает JoinAttempt.ActionTimeTracker.BeginStep(FJoinPartyAttempt::Step_JoinParty)
820   Вызывает PartyInterface->JoinParty(*LocalUserId, *JoinAttempt.JoinInfo, FOnJoinPartyComplete::CreateUObject(this, &USocialManager::HandleJoinPartyComplete, JoinAttempt.JoinInfo->GetPartyTypeId()))
822 Иначе
824   Вызывает UE_LOGF(LogParty, Error, "USocialManager::JoinPartyInternal Invalid LocalUserId=[%ls] on primary subsystem.", *LocalUserId.ToDebugString())
```

<a id="sym-543007"></a>

## USocialManager::FinishJoinPartyAttempt

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 828 · function

```
void USocialManager::FinishJoinPartyAttempt(FJoinPartyAttempt & JoinAttemptToDestroy,const FJoinPartyResult & JoinResult)
```

AST · строки 828–854

```
830 Объявляет — const bool bWasPersistentPartyJoinAttempt = JoinAttemptToDestroy.PartyTypeId == IOnlinePartySystem::GetPrimaryPartyTypeId();
831 Если (UE::OnlineFramework::CVars::bRemoveJoinAttemptInFinishFirst)
833   Объявляет — FJoinPartyAttempt MovedJoinAttempt = MoveTemp(JoinAttemptToDestroy);
834   Вызывает JoinAttemptsByTypeId.Remove(MovedJoinAttempt.PartyTypeId)
835   Вызывает OnJoinPartyAttemptCompleteInternal(MovedJoinAttempt, JoinResult)
836   Вызывает MovedJoinAttempt.OnJoinComplete.ExecuteIfBound(JoinResult)
838 Иначе
840   Вызывает OnJoinPartyAttemptCompleteInternal(JoinAttemptToDestroy, JoinResult)
841   Вызывает JoinAttemptToDestroy.OnJoinComplete.ExecuteIfBound(JoinResult)
845   Вызывает JoinAttemptsByTypeId.Remove(JoinAttemptToDestroy.PartyTypeId)
847 Если (bWasPersistentPartyJoinAttempt && !JoinResult.WasSuccessful() && !GetPersistentParty())
851   Вызывает UE_CLOGF(!GetFirstLocalUserToolkit()->CanAutoRecreatePersistentParty(), LogParty, Warning, "FinishJoinPartyAttempt creating a persistent party when we shouldn't!")
852   Вызывает CreatePersistentParty()
```

<a id="sym-543008"></a>

## USocialManager::GetPersistentPartyInternal

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 856 · function

```
USocialParty * USocialManager::GetPersistentPartyInternal(bool bEvenIfLeaving) const
```

AST · строки 856–864

```
858 Объявляет — auto* PersistentParty = JoinedPartiesByTypeId.Find(IOnlinePartySystem::GetPrimaryPartyTypeId());
859 Если (PersistentParty && ensure(*PersistentParty) && (bEvenIfLeaving || !(*PersistentParty)->IsLeavingParty()))
861   Возвращает *PersistentParty
863 Возвращает nullptr
```

<a id="sym-543009"></a>

## USocialManager::GetJoinAttemptInProgress

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 866 · function

```
const USocialManager::FJoinPartyAttempt * USocialManager::GetJoinAttemptInProgress(const FOnlinePartyTypeId & PartyTypeId) const
```

Возвращает результат JoinAttemptsByTypeId.Find с аргументами PartyTypeId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 866–869

```
868 Возвращает JoinAttemptsByTypeId.Find(PartyTypeId)
```

<a id="sym-543010"></a>

## USocialManager::EstablishNewParty

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 871 · function

```
USocialParty * USocialManager::EstablishNewParty(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FOnlinePartyTypeId & PartyTypeId)
```

AST · строки 871–903

```
873 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SocialManager_EstablishNewParty)
874 Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
876 Объявляет — TSubclassOf<USocialParty> PartyClass = GetPartyClassForType(PartyTypeId);
877 Объявляет — TSharedPtr<const FOnlineParty> OssParty = PartyInterface->GetParty(LocalUserId, PartyTypeId);
878 Если (ensure(OssParty.IsValid()) && ensure(PartyClass) && ensure(*OssParty->PartyId == PartyId))
880   Объявляет — USocialParty* NewParty = NewObject<USocialParty>(this, *PartyClass);
881   Вызывает NewParty->OnPartyLeaveBegin().AddUObject(this, &USocialManager::HandlePartyLeaveBegin, NewParty)
882   Вызывает NewParty->OnPartyLeft().AddUObject(this, &USocialManager::HandlePartyLeft, NewParty)
883   Вызывает NewParty->OnPartyDisconnected().AddUObject(this, &USocialManager::HandlePartyDisconnected, NewParty)
886   Вызывает JoinedPartiesByTypeId.Add(PartyTypeId, NewParty)
889   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SocialManager_EstablishNewParty_InitializeParty)
890   Вызывает NewParty->InitializeParty(OssParty.ToSharedRef())
893   Если (NewParty->IsPersistentParty())
895     Вызывает NewParty->OnPartyStateChanged().AddUObject(this, &USocialManager::HandlePersistentPartyStateChanged, NewParty)
896     Вызывает HandlePersistentPartyStateChanged(NewParty->GetOssPartyState(), NewParty->GetOssPartyPreviousState(), NewParty)
899   Возвращает NewParty
902 Возвращает nullptr
```

<a id="sym-543011"></a>

## USocialManager::GetPartyInternal

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 905 · function

```
USocialParty * USocialManager::GetPartyInternal(const FOnlinePartyTypeId & PartyTypeId,bool bIncludeLeavingParties) const
```

AST · строки 905–913

```
907 Объявляет — auto* Party = JoinedPartiesByTypeId.Find(PartyTypeId);
908 Если (!Party && bIncludeLeavingParties)
910   Записывает в Party значение LeavingPartiesByTypeId.Find(PartyTypeId)
912 Возвращает Party ? *Party : nullptr
```

<a id="sym-543012"></a>

## USocialManager::GetPartyInternal

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 915 · function

```
USocialParty * USocialManager::GetPartyInternal(const FOnlinePartyId & PartyId,bool bIncludeLeavingParties) const
```

AST · строки 915–936

```
917 Перебор — for (auto& TypeIdPartyPair : JoinedPartiesByTypeId)
919   Если (TypeIdPartyPair.Value->GetPartyId() == PartyId)
921     Возвращает TypeIdPartyPair.Value
924 Если (bIncludeLeavingParties)
926   Перебор — for (auto& TypeIdPartyPair : LeavingPartiesByTypeId)
928     Если (TypeIdPartyPair.Value->GetPartyId() == PartyId)
930       Возвращает TypeIdPartyPair.Value
935 Возвращает nullptr
```

<a id="sym-543013"></a>

## USocialManager::GetJoinInfoFromSession

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 942 · function

```
TSharedPtr<const IOnlinePartyJoinInfo> USocialManager::GetJoinInfoFromSession(const FOnlineSessionSearchResult & PlatformSession)
```

AST · строки 942–962

```
944 Объявляет — static const FName JoinInfoSettingName = PARTY_PLATFORM_SESSIONS_XBL ? SETTING_CUSTOM_JOIN_INFO : SETTING_CUSTOM;
946 Объявляет — FString JoinInfoString;
947 Если (PlatformSession.Session.SessionSettings.Get(JoinInfoSettingName, JoinInfoString))
949   Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
950   Ветка препроцессора — #if PARTY_PLATFORM_SESSIONS_XBL
951     Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
953       Возвращает PartyInterface->MakeJoinInfoFromToken(JoinInfoString)
957     Вызывает FBase64::Decode(JoinInfoString, JoinInfoString)
959   Возвращает PartyInterface->MakeJoinInfoFromJson(JoinInfoString)
961 Возвращает nullptr
```

<a id="sym-543014"></a>

## USocialManager::HandleGameViewportInitialized

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 964 · function

```
void USocialManager::HandleGameViewportInitialized()
```

AST · строки 964–985

```
966 Вызывает ABORT_DURING_SHUTDOWN()
968 Вызывает UGameViewportClient::OnViewportCreated().RemoveAll(this)
970 Объявляет — UGameInstance& GameInstance = GetGameInstance();
971 Объявляет — UGameViewportClient* GameViewport = GameInstance.GetGameViewportClient();
972 Вызывает check(GameViewport)
974 Вызывает GameViewport->OnPlayerAdded().AddUObject(this, &USocialManager::HandleLocalPlayerAdded)
975 Вызывает GameViewport->OnPlayerRemoved().AddUObject(this, &USocialManager::HandleLocalPlayerRemoved)
978 Объявляет — const TArray<ULocalPlayer*>& LocalPlayers = GameInstance.GetLocalPlayers();
979 Цикл — for (int32 LocalPlayerIndex = 0; LocalPlayerIndex < LocalPlayers.Num(); ++LocalPlayerIndex)
981   Объявляет — ULocalPlayer* ExistingLocalPlayer = LocalPlayers[LocalPlayerIndex];
983   Вызывает CreateSocialToolkit(*ExistingLocalPlayer, LocalPlayerIndex)
```

<a id="sym-543015"></a>

## USocialManager::HandlePreClientTravel

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 987 · function

```
void USocialManager::HandlePreClientTravel(const FString & PendingURL,ETravelType TravelType,bool bIsSeamlessTravel)
```

AST · строки 987–992

```
989 Вызывает ABORT_DURING_SHUTDOWN()
991 Вызывает RefreshCanCreatePartyObjects()
```

<a id="sym-543016"></a>

## USocialManager::HandleWorldEstablished

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 994 · function

```
void USocialManager::HandleWorldEstablished(UWorld * World)
```

AST · строки 994–1008

```
996 Вызывает ABORT_DURING_SHUTDOWN()
998 Вызывает RefreshCanCreatePartyObjects()
1000 Если (!OnFillJoinRequestInfoHandle.IsValid())
1002   Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterface(World);
1003   Если (PartyInterface.IsValid())
1005     Записывает в OnFillJoinRequestInfoHandle значение PartyInterface->AddOnFillPartyJoinRequestDataDelegate_Handle(FOnFillPartyJoinRequestDataDelegate::CreateUObject(this, &USocialManager::HandleFillPartyJoinRequestData))
```

<a id="sym-543017"></a>

## USocialManager::HandleLocalPlayerAdded

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 1010 · function

```
void USocialManager::HandleLocalPlayerAdded(int32 LocalUserNum)
```

AST · строки 1010–1018

```
1012 Вызывает ABORT_DURING_SHUTDOWN()
1014 Объявляет — ULocalPlayer* NewLocalPlayer = GetGameInstance().GetLocalPlayerByIndex(LocalUserNum);
1015 Вызывает check(NewLocalPlayer)
1017 Вызывает CreateSocialToolkit(*NewLocalPlayer, LocalUserNum)
```

<a id="sym-543018"></a>

## USocialManager::HandleLocalPlayerRemoved

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 1020 · function

```
void USocialManager::HandleLocalPlayerRemoved(int32 LocalUserNum)
```

AST · строки 1020–1034

```
1022 Вызывает ABORT_DURING_SHUTDOWN()
1025 Если (SocialToolkits.IsValidIndex(LocalUserNum))
1027   Если (USocialToolkit* Toolkit = SocialToolkits[LocalUserNum])
1029     Вызывает SocialToolkits.Remove(Toolkit)
1030     Вызывает OnSocialToolkitDestroyed().Broadcast(*Toolkit)
1031     Вызывает Toolkit->MarkAsGarbage()
```

<a id="sym-543019"></a>

## USocialManager::HandleToolkitReset

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 1036 · function

```
void USocialManager::HandleToolkitReset(int32 LocalUserNum)
```

AST · строки 1036–1041

```
1038 Вызывает ABORT_DURING_SHUTDOWN()
1040 Вызывает JoinAttemptsByTypeId.Reset()
```

<a id="sym-543020"></a>

## USocialManager::RestorePartyStateFromPartySystem

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 1043 · function

```
void USocialManager::RestorePartyStateFromPartySystem(const FOnRestorePartyStateFromPartySystemComplete & OnRestoreComplete)
```

AST · строки 1043–1061

```
1045 Вызывает UE_LOGF(LogParty, Log, "RestorePartyStateFromPartySystem")
1046 Объявляет — FUniqueNetIdRepl LocalUserId = GetFirstLocalUserId(ESocialSubsystem::Primary);
1049 Если (LocalUserId.IsValid() && bCanCreatePartyObjects && JoinedPartiesByTypeId.Num() == 0 && JoinAttemptsByTypeId.Num() == 0)
1054   Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
1055   Вызывает PartyInterface->RestoreParties(*LocalUserId, FOnRestorePartiesComplete::CreateUObject(this, &USocialManager::OnRestorePartiesComplete, OnRestoreComplete))
1057 Иначе
1059   Вызывает OnRestoreComplete.ExecuteIfBound(false)
```

<a id="sym-543021"></a>

## USocialManager::OnRestorePartiesComplete

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 1063 · function

```
void USocialManager::OnRestorePartiesComplete(const FUniqueNetId & LocalUserId,const FOnlineError & Result,const FOnRestorePartyStateFromPartySystemComplete OnRestoreComplete)
```

AST · строки 1063–1084

```
1065 Вызывает ABORT_DURING_SHUTDOWN()
1067 Если (Result.WasSuccessful())
1070   Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
1071   Объявляет — TArray<TSharedRef<const FOnlinePartyId>> JoinedParties;
1072   Вызывает PartyInterface->GetJoinedParties(LocalUserId, JoinedParties)
1073   Перебор — for (const TSharedRef<const FOnlinePartyId>& PartyId : JoinedParties)
1075     Объявляет — TSharedPtr<const FOnlineParty> Party = PartyInterface->GetParty(LocalUserId, *PartyId);
1076     Вызывает check(Party.IsValid())
1077     Если (!EstablishNewParty(LocalUserId, *PartyId, Party->PartyTypeId))
1079       Вызывает UE_LOGF(LogParty, Warning, "OnRestorePartiesComplete: User=[%ls] Party=[%ls] Type=%d failed to establish party", *LocalUserId.ToDebugString(), *PartyId->ToDebugString(), Party->PartyTypeId.GetValue())
1083 Вызывает OnRestoreComplete.ExecuteIfBound(Result.WasSuccessful())
```

<a id="sym-543022"></a>

## USocialManager::HandleQueryJoinabilityComplete

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 1086 · function

```
void USocialManager::HandleQueryJoinabilityComplete(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FQueryPartyJoinabilityResult & Result,FOnlinePartyTypeId PartyTypeId)
```

AST · строки 1086–1124

```
1088 Вызывает ABORT_DURING_SHUTDOWN()
1090 Если (FJoinPartyAttempt* JoinAttempt = JoinAttemptsByTypeId.Find(PartyTypeId))
1092   Если (Result.EnumResult == EJoinPartyCompletionResult::Succeeded)
1094     Если (USocialParty* ExistingParty = GetPartyInternal(PartyTypeId, true))
1097       Вызывает JoinAttempt->ActionTimeTracker.BeginStep(FJoinPartyAttempt::Step_LeaveCurrentParty)
1099       Если (!ExistingParty->IsCurrentlyLeaving())
1101         Вызывает ExistingParty->LeaveParty(USocialParty::FOnLeavePartyAttemptComplete::CreateUObject(this, &USocialManager::HandleLeavePartyForJoinComplete, ExistingParty))
1104     Иначе
1106       Если (bCreatingPersistentParty && PartyTypeId == IOnlinePartySystem::GetPrimaryPartyTypeId())
1108         Вызывает UE_LOGF(LogParty, Log, "HandleQueryJoinabilityComplete: User=[%ls] Party=[%ls] Delaying join until persistent party creation has completed.", *LocalUserId.ToDebugString(), *PartyId.ToDebugString())
1111         Вызывает JoinAttempt->ActionTimeTracker.BeginStep(FJoinPartyAttempt::Step_WaitForPersistentPartyCreation)
1113       Иначе
1115         Вызывает JoinPartyInternal(*JoinAttempt)
1119   Иначе
1121     Вызывает FinishJoinPartyAttempt(*JoinAttempt, FJoinPartyResult(Result.EnumResult, Result.SubCode))
```

<a id="sym-543023"></a>

## USocialManager::HandleCreatePartyComplete

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 1126 · function

```
void USocialManager::HandleCreatePartyComplete(const FUniqueNetId & LocalUserId,const TSharedPtr<const FOnlinePartyId> & PartyId,ECreatePartyCompletionResult Result,FOnlinePartyTypeId PartyTypeId,FOnCreatePartyAttemptComplete CompletionDelegate)
```

AST · строки 1126–1154

```
1128 Вызывает ABORT_DURING_SHUTDOWN()
1130 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SocialManager_HandleCreatePartyComplete)
1131 Объявляет — ECreatePartyCompletionResult LocalCreationResult = Result;
1132 Если (Result == ECreatePartyCompletionResult::Succeeded)
1134   Если (USocialParty* NewParty = EstablishNewParty(LocalUserId, *PartyId, PartyTypeId))
1136     Вызывает NewParty->ResetPrivacySettings()
1138     Если (UPartyMember* LocalPartyMember = NewParty->GetPartyMember(LocalUserId.AsShared()))
1140       Вызывает LocalPartyMember->GetMutableRepData().SetJoinMethod(PartyJoinMethod::Creation.ToString())
1143   Иначе
1145     Записывает в LocalCreationResult значение ECreatePartyCompletionResult::UnknownClientFailure
1149 Вызывает UE_LOGF(LogParty, Verbose, "Finished trying to create party [%ls] with result [%ls]", PartyId.IsValid() ? *PartyId->ToDebugString() : TEXT("Invalid"), ToString(LocalCreationResult))
1151 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SocialManager_HandleCreatePartyComplete_Delegate)
1152 Вызывает CompletionDelegate.ExecuteIfBound(LocalCreationResult)
```

<a id="sym-543024"></a>

## USocialManager::HandleJoinPartyComplete

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 1156 · function

```
void USocialManager::HandleJoinPartyComplete(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,EJoinPartyCompletionResult Result,int32 NotApprovedReasonCode,FOnlinePartyTypeId PartyTypeId)
```

AST · строки 1156–1207

```
1158 Вызывает ABORT_DURING_SHUTDOWN()
1160 Вызывает UE_LOGF(LogParty, Log, "Attempt to join party of type [%d] completed with result [%ls] and reason code [%d] by user is [%ls] ", PartyTypeId.GetValue(), ToString(Result), NotApprovedReasonCode, *LocalUserId.ToDebugString())
1162 Объявляет — FJoinPartyResult JoinResult(Result, NotApprovedReasonCode);
1163 Объявляет — FJoinPartyAttempt* JoinAttempt = JoinAttemptsByTypeId.Find(PartyTypeId);
1164 Если (ensure(JoinAttempt))
1166   Вызывает JoinAttempt->ActionTimeTracker.CompleteStep(FJoinPartyAttempt::Step_JoinParty)
1168   Если (JoinResult.WasSuccessful())
1170     Если (bCanCreatePartyObjects)
1172       Объявляет — USocialParty* NewParty = EstablishNewParty(LocalUserId, PartyId, PartyTypeId);
1173       Если (!NewParty)
1175         Вызывает JoinResult.SetResult(EJoinPartyCompletionResult::UnknownClientFailure)
1178       Вызывает FinishJoinPartyAttempt(*JoinAttempt, JoinResult)
1180     Иначе
1183       Вызывает JoinAttempt->ActionTimeTracker.BeginStep(FJoinPartyAttempt::Step_DeferredPartyCreation)
1186   Иначе
1188     Вызывает FinishJoinPartyAttempt(*JoinAttempt, JoinResult)
1191 Иначе
1194   Вызывает UE_LOGF(LogParty, Error, "Attempt to join party of type [%d] completed with result [%ls], but there is no existing FJoinPartyAttempt object.", PartyTypeId.GetValue(), ToString(Result))
1195   Если (!ensure(!JoinResult.WasSuccessful()))
1197     Вызывает UE_LOGF(LogParty, Error, "Auto-bailing on party of type [%d] - cannot finish establishing it without a valid FJoinPartyAttempt.", PartyTypeId.GetValue())
1198     Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
1199     Вызывает PartyInterface->LeaveParty(LocalUserId, PartyId, true, FOnLeavePartyComplete::CreateUObject(this, &USocialManager::HandleLeavePartyForMissingJoinAttempt, PartyTypeId))
1201   Иначе
1204     Вызывает HandleLeavePartyForMissingJoinAttempt(LocalUserId, PartyId, ELeavePartyCompletionResult::Succeeded, PartyTypeId)
```

<a id="sym-543025"></a>

## USocialManager::HandlePersistentPartyStateChanged

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 1209 · function

```
void USocialManager::HandlePersistentPartyStateChanged(EPartyState NewState,EPartyState PreviousState,USocialParty * PersistentParty)
```

AST · строки 1209–1231

```
1211 Вызывает ABORT_DURING_SHUTDOWN()
1213 Вызывает UE_LOGF(LogParty, Log, "Persistent party state changed to %ls", ToString(NewState))
1215 Если (NewState == EPartyState::Disconnected)
1217   Записывает в bIsConnectedToPartyService значение false
1219   Если (PreviousState == EPartyState::Active)
1221     Если (USocialSettings::ShouldLeavePartyOnDisconnect())
1223       Вызывает PersistentParty->LeaveParty()
1227 Иначе
1227   Если (NewState == EPartyState::Active)
1229     Записывает в bIsConnectedToPartyService значение true
```

<a id="sym-543026"></a>

## USocialManager::HandleLeavePartyForJoinComplete

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 1233 · function

```
void USocialManager::HandleLeavePartyForJoinComplete(ELeavePartyCompletionResult LeaveResult,USocialParty * LeftParty)
```

AST · строки 1233–1241

```
1235 Вызывает ABORT_DURING_SHUTDOWN()
1237 Если (LeftParty)
1239   Вызывает UE_LOGF(LogParty, Log, "Attempt to leave party [%ls] for pending join completed with result [%ls]", *LeftParty->ToDebugString(), ToString(LeaveResult))
```

<a id="sym-543027"></a>

## USocialManager::IsConnectedToPartyService

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 1243 · function

```
bool USocialManager::IsConnectedToPartyService() const
```

AST с фрагментами · строки 1243–1250

```
1245 Возвращает bIsConnectedToPartyService #if !UE_BUILD_SHIPPING && !CVarForceDisconnectedToPartyService.GetValueOnAnyThread() #endif
```

<a id="sym-543028"></a>

## USocialManager::HandlePartyDisconnected

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 1252 · function

```
void USocialManager::HandlePartyDisconnected(USocialParty * DisconnectingParty)
```

AST · строки 1252–1262

```
1254 Вызывает ABORT_DURING_SHUTDOWN()
1256 Если (DisconnectingParty)
1258   Объявляет — const FOnlinePartyTypeId& PartyTypeId = DisconnectingParty->GetPartyTypeId();
1259   Вызывает JoinedPartiesByTypeId.Remove(PartyTypeId)
1260   Вызывает DisconnectingParty->MarkAsGarbage()
```

<a id="sym-543029"></a>

## USocialManager::HandlePartyLeaveBegin

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 1264 · function

```
void USocialManager::HandlePartyLeaveBegin(EMemberExitedReason Reason,USocialParty * LeavingParty)
```

AST · строки 1264–1274

```
1266 Вызывает ABORT_DURING_SHUTDOWN()
1268 Если (LeavingParty)
1270   Объявляет — const FOnlinePartyTypeId& PartyTypeId = LeavingParty->GetPartyTypeId();
1271   Вызывает JoinedPartiesByTypeId.Remove(PartyTypeId)
1272   Вызывает LeavingPartiesByTypeId.Add(PartyTypeId, LeavingParty)
```

<a id="sym-543030"></a>

## USocialManager::HandlePartyLeft

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 1276 · function

```
void USocialManager::HandlePartyLeft(EMemberExitedReason Reason,USocialParty * LeftParty)
```

AST · строки 1276–1322

```
1278 Вызывает ABORT_DURING_SHUTDOWN()
1280 Если (LeftParty)
1282   Объявляет — const FOnlinePartyTypeId& PartyTypeId = LeftParty->GetPartyTypeId();
1283   Вызывает LeavingPartiesByTypeId.Remove(PartyTypeId)
1285   Если (!ensure(!JoinedPartiesByTypeId.Contains(PartyTypeId)))
1288     Вызывает JoinedPartiesByTypeId.Remove(PartyTypeId)
1291   Вызывает OnPartyLeftInternal(*LeftParty, Reason)
1292   Вызывает LeftParty->MarkAsGarbage()
1294   Если (FJoinPartyAttempt* JoinAttempt = JoinAttemptsByTypeId.Find(PartyTypeId))
1296     Вызывает JoinAttempt->ActionTimeTracker.CompleteStep(FJoinPartyAttempt::Step_LeaveCurrentParty)
1299     Если (JoinAttempt->JoinInfo.IsValid())
1302       Вызывает JoinPartyInternal(*JoinAttempt)
1303       Завершает вызов без значения
1305     Иначе
1309       Вызывает UE_LOGF(LogParty, Log, "Finished leaving party [%ls] before the current join attempt established join info. Cancelling join attempt.", *LeftParty->ToDebugString())
1310       Вызывает FinishJoinPartyAttempt(*JoinAttempt, FJoinPartyResult(EPartyJoinDenialReason::JoinAttemptAborted))
1314   Если (LeftParty->IsPersistentParty() && GetFirstLocalUserToolkit()->CanAutoRecreatePersistentParty())
1316     Вызывает UE_LOGF(LogParty, Verbose, "Finished leaving persistent party without a join/rejoin target. Creating a new persistent party now.")
1319     Вызывает CreatePersistentParty()
```

<a id="sym-543031"></a>

## USocialManager::HandleLeavePartyForMissingJoinAttempt

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 1324 · function

```
void USocialManager::HandleLeavePartyForMissingJoinAttempt(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,ELeavePartyCompletionResult LeaveResult,FOnlinePartyTypeId PartyTypeId)
```

AST · строки 1324–1333

```
1326 Вызывает ABORT_DURING_SHUTDOWN()
1328 Если (PartyTypeId == IOnlinePartySystem::GetPrimaryPartyTypeId() && GetFirstLocalUserToolkit()->CanAutoRecreatePersistentParty() && !GetPersistentPartyInternal(true))
1331   Вызывает CreatePersistentParty()
```

<a id="sym-543032"></a>

## USocialManager::HandleFillPartyJoinRequestData

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 1335 · function

```
void USocialManager::HandleFillPartyJoinRequestData(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,FOnlinePartyData & PartyData)
```

AST · строки 1335–1340

```
1337 Вызывает ABORT_DURING_SHUTDOWN()
1339 Вызывает FillOutJoinRequestData(PartyId, PartyData)
```

<a id="sym-543033"></a>

## USocialManager::HandleFindSessionForJoinComplete

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 1342 · function

```
void USocialManager::HandleFindSessionForJoinComplete(bool bWasSuccessful,const FOnlineSessionSearchResult & FoundSession,FOnlinePartyTypeId PartyTypeId)
```

AST · строки 1342–1367

```
1344 Вызывает ABORT_DURING_SHUTDOWN()
1346 Если (FJoinPartyAttempt* JoinAttempt = JoinAttemptsByTypeId.Find(PartyTypeId))
1348   Вызывает JoinAttempt->ActionTimeTracker.CompleteStep(FJoinPartyAttempt::Step_FindPlatformSession)
1350   Если (bWasSuccessful)
1352     Записывает в JoinAttempt->JoinInfo значение GetJoinInfoFromSession(FoundSession)
1353     Если (JoinAttempt->JoinInfo.IsValid())
1355       Вызывает QueryPartyJoinabilityInternal(*JoinAttempt)
1357     Иначе
1359       Вызывает FinishJoinPartyAttempt(*JoinAttempt, FJoinPartyResult(EPartyJoinDenialReason::PlatformSessionMissingJoinInfo))
1362   Иначе
1364     Вызывает FinishJoinPartyAttempt(*JoinAttempt, FJoinPartyResult(EPartyJoinDenialReason::TargetUserMissingPlatformSession))
```

<a id="sym-543034"></a>

## USocialManager::Exec

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 1370 · function

```
bool USocialManager::Exec(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Out)
```

AST · строки 1370–1391

```
1372 Если (FParse::Command(&Cmd, TEXT("SOCIAL")))
1374   Если (SocialDebugTools && SocialDebugTools->Exec(InWorld, Cmd, Out))
1377     Возвращает true
1380   Перебор — for (USocialToolkit* Toolkit : SocialToolkits)
1382     Если (Toolkit && Toolkit->Exec(InWorld, Cmd, Out))
1385       Возвращает true
1388   Возвращает true
1390 Возвращает false
```

<a id="sym-543035"></a>

## USocialManager::GetDebugTools

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 1394 · function

```
USocialDebugTools * USocialManager::GetDebugTools() const
```

AST · строки 1394–1397

```
1396 Возвращает SocialDebugTools
```

<a id="sym-543036"></a>

## USocialSettings::USocialSettings

Plugins/Online/OnlineFramework/Source/Party/Private/SocialSettings.cpp, строка 19 · function

```
USocialSettings::USocialSettings()
```

Передаёт управление OssNamesWithEnvironmentIdPrefix.Add с аргументами NINTENDO_SUBSYSTEM. Сам вызов записан как отдельная инструкция.

AST · строки 19–23

```
22 Вызывает OssNamesWithEnvironmentIdPrefix.Add(NINTENDO_SUBSYSTEM)
```

<a id="sym-543037"></a>

## USocialSettings::GetUniqueIdEnvironmentPrefix

Plugins/Online/OnlineFramework/Source/Party/Private/SocialSettings.cpp, строка 25 · function

```
FString USocialSettings::GetUniqueIdEnvironmentPrefix(ESocialSubsystem SubsystemType)
```

AST · строки 25–36

```
27 Объявляет — const USocialSettings& SettingsCDO = *GetDefault<USocialSettings>();
30 Объявляет — IOnlineSubsystem* OSS = USocialManager::GetSocialOss(nullptr, SubsystemType);
31 Если (OSS && SettingsCDO.OssNamesWithEnvironmentIdPrefix.Contains(OSS->GetSubsystemName()))
33   Возвращает OSS->GetOnlineEnvironmentName() + TEXT("_")
35 Возвращает FString()
```

<a id="sym-543038"></a>

## USocialSettings::ShouldPreferPlatformInvites

Plugins/Online/OnlineFramework/Source/Party/Private/SocialSettings.cpp, строка 38 · function

```
bool USocialSettings::ShouldPreferPlatformInvites()
```

AST · строки 38–42

```
40 Объявляет — const USocialSettings& SettingsCDO = *GetDefault<USocialSettings>();
41 Возвращает SettingsCDO.bPreferPlatformInvites
```

<a id="sym-543039"></a>

## USocialSettings::MustSendPrimaryInvites

Plugins/Online/OnlineFramework/Source/Party/Private/SocialSettings.cpp, строка 44 · function

```
bool USocialSettings::MustSendPrimaryInvites()
```

AST · строки 44–48

```
46 Объявляет — const USocialSettings& SettingsCDO = *GetDefault<USocialSettings>();
47 Возвращает SettingsCDO.bMustSendPrimaryInvites
```

<a id="sym-543040"></a>

## USocialSettings::MustAlwaysSendPlatformSessionInvites

Plugins/Online/OnlineFramework/Source/Party/Private/SocialSettings.cpp, строка 50 · function

```
bool USocialSettings::MustAlwaysSendPlatformSessionInvites()
```

AST · строки 50–54

```
52 Объявляет — const USocialSettings& SettingsCDO = *GetDefault<USocialSettings>();
53 Возвращает SettingsCDO.bMustAlwaysSendPlatformInvites
```

<a id="sym-543041"></a>

## USocialSettings::ShouldLeavePartyOnDisconnect

Plugins/Online/OnlineFramework/Source/Party/Private/SocialSettings.cpp, строка 56 · function

```
bool USocialSettings::ShouldLeavePartyOnDisconnect()
```

AST · строки 56–60

```
58 Объявляет — const USocialSettings& SettingsCDO = *GetDefault<USocialSettings>();
59 Возвращает SettingsCDO.bLeavePartyOnDisconnect
```

<a id="sym-543042"></a>

## USocialSettings::ShouldSetDesiredPrivacyOnLocalPlayerBecomesLeader

Plugins/Online/OnlineFramework/Source/Party/Private/SocialSettings.cpp, строка 62 · function

```
bool USocialSettings::ShouldSetDesiredPrivacyOnLocalPlayerBecomesLeader()
```

AST · строки 62–66

```
64 Объявляет — const USocialSettings& SettingsCDO = *GetDefault<USocialSettings>();
65 Возвращает SettingsCDO.bSetDesiredPrivacyOnLocalPlayerBecomesLeader
```

<a id="sym-543043"></a>

## USocialSettings::GetDefaultMaxPartySize

Plugins/Online/OnlineFramework/Source/Party/Private/SocialSettings.cpp, строка 68 · function

```
int32 USocialSettings::GetDefaultMaxPartySize()
```

AST · строки 68–85

```
70 Ветка препроцессора — #if !UE_BUILD_SHIPPING
71   Если (MaxPartySizeOverride > 0)
73     Возвращает MaxPartySizeOverride
76   Объявляет — static FString CommandLineOverridePartySize;
77   Если (FParse::Value(FCommandLine::Get(), TEXT("MaxPartySize="), CommandLineOverridePartySize))
79     Возвращает FCString::Atoi(*CommandLineOverridePartySize)
83 Объявляет — const USocialSettings& SettingsCDO = *GetDefault<USocialSettings>();
84 Возвращает SettingsCDO.DefaultMaxPartySize
```

<a id="sym-543044"></a>

## USocialSettings::GetUserListAutoUpdateRate

Plugins/Online/OnlineFramework/Source/Party/Private/SocialSettings.cpp, строка 87 · function

```
float USocialSettings::GetUserListAutoUpdateRate()
```

AST · строки 87–91

```
89 Объявляет — const USocialSettings& SettingsCDO = *GetDefault<USocialSettings>();
90 Возвращает SettingsCDO.UserListAutoUpdateRate
```

<a id="sym-543045"></a>

## USocialSettings::GetMinNicknameLength

Plugins/Online/OnlineFramework/Source/Party/Private/SocialSettings.cpp, строка 93 · function

```
int32 USocialSettings::GetMinNicknameLength()
```

AST · строки 93–97

```
95 Объявляет — const USocialSettings& SettingsCDO = *GetDefault<USocialSettings>();
96 Возвращает SettingsCDO.MinNicknameLength
```

<a id="sym-543046"></a>

## USocialSettings::GetMaxNicknameLength

Plugins/Online/OnlineFramework/Source/Party/Private/SocialSettings.cpp, строка 99 · function

```
int32 USocialSettings::GetMaxNicknameLength()
```

AST · строки 99–103

```
101 Объявляет — const USocialSettings& SettingsCDO = *GetDefault<USocialSettings>();
102 Возвращает SettingsCDO.MaxNicknameLength
```

<a id="sym-543047"></a>

## USocialSettings::GetSocialPlatformDescriptions

Plugins/Online/OnlineFramework/Source/Party/Private/SocialSettings.cpp, строка 105 · function

```
const TArray<FSocialPlatformDescription> & USocialSettings::GetSocialPlatformDescriptions()
```

Границы Ctags · строки 105–109

```
107 Объявляет — const USocialSettings& SettingsCDO = *GetDefault<USocialSettings>();
108 Возвращает SettingsCDO.SocialPlatformDescriptions
```

<a id="sym-543048"></a>

## USocialSettings::GetSocialPlatformDescriptionForOnlineSubsystem

Plugins/Online/OnlineFramework/Source/Party/Private/SocialSettings.cpp, строка 111 · function

```
const FSocialPlatformDescription * USocialSettings::GetSocialPlatformDescriptionForOnlineSubsystem(const FName & OnlineSubsystemName)
```

AST · строки 111–117

```
113 Возвращает GetSocialPlatformDescriptions().FindByPredicate([&OnlineSubsystemName](const FSocialPlatformDescription& Candidate) { return Candidate.OnlineSubsystem == OnlineSubsystemName; })
```

<a id="sym-543049"></a>

## USocialSettings::GetSocialPlatformDescriptionForOnlineSubsystem::__anon8b67fd320102

Plugins/Online/OnlineFramework/Source/Party/Private/SocialSettings.cpp, строка 114 · function

```
USocialSettings::GetSocialPlatformDescriptionForOnlineSubsystem::__anon8b67fd320102(const FSocialPlatformDescription& Candidate)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [&OnlineSubsystemName]
115 Возвращает Candidate.OnlineSubsystem == OnlineSubsystemName
```

<a id="sym-543050"></a>

## USocialSettings::IsSonyOSS

Plugins/Online/OnlineFramework/Source/Party/Private/SocialSettings.cpp, строка 120 · function

```
bool USocialSettings::IsSonyOSS(const FName & OSSName)
```

AST · строки 120–131

```
122 Объявляет — const USocialSettings& SettingsCDO = *GetDefault<USocialSettings>();
123 Перебор — for (const FName& SonyOSS : SettingsCDO.SonyOSSNames)
125   Если (SonyOSS == OSSName)
127     Возвращает true
130 Возвращает false
```

<a id="sym-543051"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 43 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnStartRandomizeUserPresence,uint8,float)
```

Явное объявление · строки 43–43

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStartRandomizeUserPresence,uint8,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-543052"></a>

## __anon1c74eae70102

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 50 · function

```
__anon1c74eae70102(const TArray<FString>&Args, UWorld* World)
```

Лямбда AST · строки 50–63

```
49 Захват лямбды — []
51 Объявляет — uint8 NumRandomUser = 2;
52 Объявляет — float TickerTimer = 5.f;
54 Если (Args.Num() > 0)
56   Записывает в NumRandomUser значение FCString::Atoi(*Args[0])
58 Если (Args.Num() > 1)
60   Записывает в TickerTimer значение FCString::Atof(*Args[1])
62 Вызывает Debug_OnStartRandomizeUserPresenceEvent.Broadcast(NumRandomUser, TickerTimer)
```

<a id="sym-543053"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 66 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnStopRandomizeUserPresence,bool)
```

Явное объявление · строки 66–66

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStopRandomizeUserPresence,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-543054"></a>

## __anon1c74eae70202

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 73 · function

```
__anon1c74eae70202(const TArray<FString>&Args, UWorld* World)
```

Лямбда AST · строки 73–80

```
72 Захват лямбды — []
74 Объявляет — bool bClearGeneratedPresence = false;
75 Если (Args.Num() > 0)
77   Записывает в bClearGeneratedPresence значение Args[0].ToBool()
79 Вызывает Debug_OnStopRandomizeUserPresenceEvent.Broadcast(bClearGeneratedPresence)
```

<a id="sym-543055"></a>

## NameToSocialSubsystem

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 85 · function

```
bool NameToSocialSubsystem(FName SubsystemName,ESocialSubsystem & OutSocialSubsystem)
```

AST · строки 85–96

```
87 Цикл — for (uint8 SocialSubsystemIdx = 0; SocialSubsystemIdx < (uint8)ESocialSubsystem::MAX; ++SocialSubsystemIdx)
89   Если (SubsystemName == USocialManager::GetSocialOssName((ESocialSubsystem)SocialSubsystemIdx))
91     Записывает в OutSocialSubsystem значение (ESocialSubsystem)SocialSubsystemIdx
92     Возвращает true
95 Возвращает false
```

<a id="sym-543056"></a>

## FSocialQuery_MapExternalIds::GetQueryId

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 105 · function

```
FName FSocialQuery_MapExternalIds::GetQueryId()
```

Возвращает результат TEXT с аргументами "MapExternalIds". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает TEXT("MapExternalIds")
```

<a id="sym-543057"></a>

## FSocialQuery_MapExternalIds::AddUserId

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 107 · function

```
void FSocialQuery_MapExternalIds::AddUserId(const FString & UserIdStr,const FOnQueryComplete & QueryCompleteHandler)
```

AST · строки 107–113

```
110 Объявляет — const FString MappableIdStr = USocialSettings::GetUniqueIdEnvironmentPrefix(SubsystemType) + UserIdStr;
112 Вызывает TSocialQuery<FString, const FUniqueNetIdRepl&>::AddUserId(MappableIdStr, QueryCompleteHandler)
```

<a id="sym-543058"></a>

## FSocialQuery_MapExternalIds::ExecuteQuery

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 115 · function

```
void FSocialQuery_MapExternalIds::ExecuteQuery()
```

AST · строки 115–145

```
117 Объявляет — FUniqueNetIdRepl LocalUserPrimaryId = Toolkit.IsValid() ? Toolkit->GetLocalUserNetId(ESocialSubsystem::Primary) : FUniqueNetIdRepl();
118 Если (LocalUserPrimaryId.IsValid())
121   Объявляет — IOnlineSubsystem* OSS = GetOSS();
122   Вызывает check(OSS)
123   Объявляет — const FSocialPlatformDescription* PlatformDescription = OSS ? USocialSettings::GetSocialPlatformDescriptionForOnlineSubsystem(OSS->GetSubsystemName()) : nullptr;
124   Объявляет — IOnlineUserPtr PrimaryUserInterface = Toolkit->GetSocialOss(ESocialSubsystem::Primary)->GetUserInterface();
125   Если (ensure(PlatformDescription && PrimaryUserInterface))
127     Записывает в bHasExecuted значение true
129     Объявляет — TArray<FString> ExternalUserIds;
130     Вызывает CompletionCallbacksByUserId.GenerateKeyArray(ExternalUserIds)
131     Вызывает UE_LOGF(LogParty, Log, "FSocialQuery_MapExternalIds executing for [%d] users on subsystem [%ls]", ExternalUserIds.Num(), ToString(SubsystemType))
133     Объявляет — FExternalIdQueryOptions QueryOptions(PlatformDescription->ExternalAccountType.ToLower(), false);
134     Вызывает PrimaryUserInterface->QueryExternalIdMappings(*LocalUserPrimaryId, QueryOptions, ExternalUserIds, IOnlineUser::FOnQueryExternalIdMappingsComplete::CreateSP(this, &FSocialQuery_MapExternalIds::HandleQueryExternalIdMappingsComplete))
136   Иначе
138     Вызывает UE_LOGF(LogParty, Warning, "%ls - PlatformDescription: %llx (%ls) - PrimaryUserInterface: %llx", ANSI_TO_TCHAR(__FUNCTION__), PlatformDescription, PlatformDescription ? *PlatformDescription->Name : TEXT("N/A"), PrimaryUserInterface.Get())
141 Иначе
143   Вызывает UE_LOGF(LogParty, Warning, "FSocialQuery_MapExternalIds cannot execute query - unable to get a valid primary net ID for the local player.")
```

<a id="sym-543059"></a>

## FSocialQuery_MapExternalIds::HandleQueryExternalIdMappingsComplete

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 147 · function

```
void FSocialQuery_MapExternalIds::HandleQueryExternalIdMappingsComplete(bool bWasSuccessful,const FUniqueNetId &,const FExternalIdQueryOptions & QueryOptions,const TArray<FString> & ExternalIds,const FString & ErrorStr)
```

AST · строки 147–178

```
149 Вызывает UE_LOGF(LogParty, Log, "FSocialQuery_MapExternalIds completed query for [%d] users Subsystem=[%ls] bWasSuccessful=[%ls] Error=[%ls]", ExternalIds.Num(), ToString(SubsystemType), *LexToString(bWasSuccessful), *ErrorStr)
151 Если (bWasSuccessful)
153   Объявляет — IOnlineUserPtr PrimaryUserInterface = Toolkit->GetSocialOss(ESocialSubsystem::Primary)->GetUserInterface();
154   Если (PrimaryUserInterface.IsValid() && bWasSuccessful)
156     Перебор — for (const FString& ExternalId : ExternalIds)
158       Объявляет — FUniqueNetIdPtr PrimaryId = PrimaryUserInterface->GetExternalIdMapping(QueryOptions, ExternalId);
159       Если (!PrimaryId.IsValid())
161         Ветка препроцессора — #if !UE_BUILD_SHIPPING
162           Вызывает UE_LOGF(LogParty, Verbose, "No primary Id exists that corresponds to external Id [%ls]", *ExternalId)
165       Иначе
165         Если (CompletionCallbacksByUserId[ExternalId].IsBound())
167           Вызывает CompletionCallbacksByUserId[ExternalId].Execute(SubsystemType, bWasSuccessful, PrimaryId)
172   Вызывает OnQueryCompleted.ExecuteIfBound(GetQueryId(), AsShared())
174 Иначе
176   Записывает в bHasExecuted значение false
```

<a id="sym-543060"></a>

## USocialToolkit::GetToolkitForPlayerInternal

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 187 · function

```
USocialToolkit * USocialToolkit::GetToolkitForPlayerInternal(const ULocalPlayer * LocalPlayer)
```

AST · строки 187–191

```
189 Объявляет — TWeakObjectPtr<USocialToolkit>* FoundToolkit = AllToolkitsByOwningPlayer.Find(LocalPlayer);
190 Возвращает FoundToolkit ? FoundToolkit->Get() : nullptr
```

<a id="sym-543061"></a>

## USocialToolkit::USocialToolkit

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 193 · function

```
USocialToolkit::USocialToolkit()
```

AST · строки 193–198

```
194 Инициализирует — : SocialUserClass(USocialUser::StaticClass()) , ChatManagerClass(USocialChatManager::StaticClass())
196 Пустое тело функции.
```

<a id="sym-543062"></a>

## USocialToolkit::InitializeToolkit

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 200 · function

```
void USocialToolkit::InitializeToolkit(ULocalPlayer & InOwningLocalPlayer)
```

AST · строки 200–219

```
202 Ветка препроцессора — #if WITH_EDITOR || !UE_BUILD_SHIPPING
203   Вызывает Debug_OnStartRandomizeUserPresenceEvent.AddUObject(this, &USocialToolkit::Debug_OnStartRandomizeUserPresence)
204   Вызывает Debug_OnStopRandomizeUserPresenceEvent.AddUObject(this, &USocialToolkit::Debug_OnStopRandomizeUserPresence)
207 Записывает в LocalPlayerOwner значение &InOwningLocalPlayer
210 Записывает в LocalUser значение NewObject<USocialUser>(this, SocialUserClass)
212 Записывает в SocialChatManager значение USocialChatManager::CreateChatManager(*this)
214 Вызывает check(!AllToolkitsByOwningPlayer.Contains(LocalPlayerOwner))
215 Вызывает AllToolkitsByOwningPlayer.Add(LocalPlayerOwner, this)
217 Вызывает InOwningLocalPlayer.OnControllerIdChanged().AddUObject(this, &USocialToolkit::HandleControllerIdChanged)
218 Вызывает HandleControllerIdChanged(InOwningLocalPlayer.GetControllerId(), INVALID_CONTROLLERID)
```

<a id="sym-543063"></a>

## USocialToolkit::IsOwnerLoggedIn

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 221 · function

```
bool USocialToolkit::IsOwnerLoggedIn() const
```

AST · строки 221–230

```
223 Объявляет — const IOnlineIdentityPtr IdentityInterface = Online::GetIdentityInterface(GetWorld());
224 Если (ensure(IdentityInterface.IsValid()))
226   Объявляет — const ELoginStatus::Type CurrentLoginStatus = IdentityInterface->GetLoginStatus(GetLocalUserNum());
227   Возвращает CurrentLoginStatus == ELoginStatus::LoggedIn
229 Возвращает false
```

<a id="sym-543064"></a>

## USocialToolkit::GetChatManager

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 232 · function

```
USocialChatManager & USocialToolkit::GetChatManager() const
```

Границы Ctags · строки 232–236

```
234 Вызывает check(SocialChatManager)
235 Возвращает *SocialChatManager
```

<a id="sym-543065"></a>

## USocialToolkit::GetSocialOss

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 238 · function

```
IOnlineSubsystem * USocialToolkit::GetSocialOss(ESocialSubsystem SubsystemType) const
```

AST · строки 238–241

```
240 Возвращает Online::GetSubsystem(GetWorld(), USocialManager::GetSocialOssName(SubsystemType))
```

<a id="sym-543066"></a>

## USocialToolkit::CreateUserList

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 243 · function

```
TSharedRef<ISocialUserList> USocialToolkit::CreateUserList(const FSocialUserListConfig & ListConfig) const
```

AST · строки 243–264

```
245 Вызывает CachedSocialUserLists.RemoveAll([](const TWeakPtr<FSocialUserList>& UserList) { return !UserList.IsValid(); })
250 Объявляет — TWeakPtr<FSocialUserList>* FoundUserList = CachedSocialUserLists.FindByPredicate([ListConfig](const TWeakPtr<FSocialUserList>& UserList) { return UserList.IsValid() ? UserList.Pin()->GetListConfig() == ListConfig : false; });
255 Если (FoundUserList && (*FoundUserList).IsValid())
257   Вызывает UE_LOGF(LogParty, Verbose, "%ls Found Userlist %ls while creating Userlist %ls with the same list config.", ANSI_TO_TCHAR(__FUNCTION__), *(*FoundUserList).Pin()->GetListConfig().Name, *ListConfig.Name)
258   Возвращает (*FoundUserList).Pin().ToSharedRef()
261 Объявляет — TSharedRef<FSocialUserList> NewUserList = FSocialUserList::CreateUserList(*this, ListConfig);
262 Вызывает CachedSocialUserLists.Add(NewUserList)
263 Возвращает NewUserList
```

<a id="sym-543067"></a>

## USocialToolkit::CreateUserList::__anon1c74eae70302

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 246 · function

```
USocialToolkit::CreateUserList::__anon1c74eae70302(const TWeakPtr<FSocialUserList>& UserList)
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — []
247 Возвращает !UserList.IsValid()
```

<a id="sym-543068"></a>

## USocialToolkit::CreateUserList::__anon1c74eae70402

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 251 · function

```
USocialToolkit::CreateUserList::__anon1c74eae70402(const TWeakPtr<FSocialUserList>& UserList)
```

Лямбда AST · строки 251–253

```
250 Захват лямбды — [ListConfig]
252 Возвращает UserList.IsValid() ? UserList.Pin()->GetListConfig() == ListConfig : false
```

<a id="sym-543069"></a>

## USocialToolkit::GetLocalUser

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 266 · function

```
USocialUser & USocialToolkit::GetLocalUser() const
```

Границы Ctags · строки 266–269

```
268 Возвращает *LocalUser
```

<a id="sym-543070"></a>

## USocialToolkit::GetLocalUserNetId

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 271 · function

```
FUniqueNetIdRepl USocialToolkit::GetLocalUserNetId(ESocialSubsystem SubsystemType) const
```

Возвращает результат LocalUser->GetUserId с аргументами SubsystemType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает LocalUser->GetUserId(SubsystemType)
```

<a id="sym-543071"></a>

## USocialToolkit::GetLocalUserNum

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 276 · function

```
int32 USocialToolkit::GetLocalUserNum() const
```

AST · строки 276–288

```
278 Если (const ULocalPlayer* LocalPlayer = GetOwningLocalPlayerPtr())
280   Возвращает LocalPlayer->GetControllerId()
282 Иначе
284   Вызывает UE_LOGF(LogParty, Verbose, "%s - OwningLocalPlayer is nullptr. Likely the player has logged out.", __FUNCTION__)
286   Возвращает INVALID_CONTROLLERID
```

<a id="sym-543072"></a>

## USocialToolkit::GetPresenceInfo

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 290 · function

```
const FOnlineUserPresence * USocialToolkit::GetPresenceInfo(ESocialSubsystem SubsystemType) const
```

AST · строки 290–307

```
292 Если (IOnlineSubsystem* Oss = GetSocialOss(SubsystemType))
294   Объявляет — IOnlinePresencePtr PresenceInterface = Oss->GetPresenceInterface();
295   Объявляет — FUniqueNetIdRepl LocalUserId = GetLocalUserNetId(SubsystemType);
296   Если (PresenceInterface.IsValid() && LocalUserId.IsValid())
298     Объявляет — TSharedPtr<FOnlineUserPresence> CurrentPresence;
299     Вызывает PresenceInterface->GetCachedPresence(*LocalUserId, CurrentPresence)
300     Если (CurrentPresence.IsValid())
302       Возвращает CurrentPresence.Get()
306 Возвращает nullptr
```

<a id="sym-543073"></a>

## USocialToolkit::GetPresenceInfoV2

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 309 · function

```
const UE::Online::TOnlineResult<UE::Online::FGetCachedPresence> USocialToolkit::GetPresenceInfoV2(ESocialSubsystem SubsystemType) const
```

AST · строки 309–335

```
311 Объявляет — using namespace UE::Online;
312 Объявляет — using namespace UE::OnlineFramework;
314 Объявляет — TOnlineResult<FGetCachedPresence> Result(Errors::NotFound());
316 Объявляет — FCommonConfig CommonConfig(this);
317 Если (IOnlineServicesPtr OnlineServices = CommonConfig.GetServices(USocialManager::GetPresenceFrameworkInstance()))
319   Объявляет — FUniqueNetIdRepl LocalUserNetId = GetLocalUserNetId(SubsystemType);
320   Если (LocalUserNetId.IsValid())
322     Если (const FCommonAccountPtr LocalUserCommonAccountPtr = GetCommonAccountFromV1(CommonConfig, LocalUserNetId->AsShared(), GetFirstFrameworkInstanceName(LocalUserNetId)))
324       Объявляет — FAccountId LocalUserAccountId = LocalUserCommonAccountPtr->GetId(USocialManager::GetPresenceFrameworkInstance());
326       Если (IPresencePtr Presence = OnlineServices->GetPresenceInterface())
328         Записывает в Result значение Presence->GetCachedPresence({ LocalUserAccountId, LocalUserAccountId })
334 Возвращает Result
```

<a id="sym-543074"></a>

## USocialToolkit::SetLocalUserOnlineState

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 337 · function

```
void USocialToolkit::SetLocalUserOnlineState(EOnlinePresenceState::Type OnlineState)
```

AST · строки 337–350

```
339 Если (IOnlineSubsystem* PrimaryOss = GetSocialOss(ESocialSubsystem::Primary))
341   Объявляет — IOnlinePresencePtr PresenceInterface = PrimaryOss->GetPresenceInterface();
342   Объявляет — FUniqueNetIdRepl LocalUserId = GetLocalUserNetId(ESocialSubsystem::Primary);
343   Если (PresenceInterface.IsValid() && LocalUserId.IsValid())
345     Объявляет — FOnlinePresenceSetPresenceParameters NewStatus;
346     Записывает в NewStatus.State значение OnlineState
347     Вызывает PresenceInterface->SetPresence(*LocalUserId, MoveTemp(NewStatus))
```

<a id="sym-543075"></a>

## USocialToolkit::SetLocalUserOnlineStateV2

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 352 · function

```
void USocialToolkit::SetLocalUserOnlineStateV2(UE::Online::EUserPresenceStatus OnlineState)
```

AST · строки 352–382

```
354 Объявляет — using namespace UE::Online;
355 Объявляет — using namespace UE::OnlineFramework;
357 Объявляет — FCommonConfig CommonConfig(this);
358 Если (IOnlineServicesPtr OnlineServices = CommonConfig.GetServices(USocialManager::GetPresenceFrameworkInstance()))
360   Объявляет — FUniqueNetIdRepl LocalUserNetId = GetLocalUserNetId(ESocialSubsystem::Primary);
361   Если (LocalUserNetId.IsValid())
363     Если (const FCommonAccountPtr LocalUserCommonAccountPtr = GetCommonAccountFromV1(CommonConfig, LocalUserNetId->AsShared(), GetFirstFrameworkInstanceName(LocalUserNetId)))
365       Если (FAccountId LocalUserAccountId = LocalUserCommonAccountPtr->GetId(USocialManager::GetPresenceFrameworkInstance()))
367         Если (IPresencePtr Presence = OnlineServices->GetPresenceInterface())
369           Объявляет — FPartialUpdatePresence::Params::FMutations Mutations;
370           Записывает в Mutations.Status значение OnlineState
372           Объявляет — FPartialUpdatePresence::Params Params = { LocalUserAccountId, Mutations };
374           Вызывает UE_LOGF(LogParty, Verbose, "Updating rich presence with OnlineServices")
376           Вызывает Presence->PartialUpdatePresence(MoveTemp(Params))
```

<a id="sym-543076"></a>

## USocialToolkit::AddLocalUserOnlineProperties

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 384 · function

```
void USocialToolkit::AddLocalUserOnlineProperties(FPresenceProperties OnlineProperties)
```

AST · строки 384–405

```
386 Если (IOnlineSubsystem* PrimaryOss = GetSocialOss(ESocialSubsystem::Primary))
388   Объявляет — IOnlinePresencePtr PresenceInterface = PrimaryOss->GetPresenceInterface();
389   Объявляет — FUniqueNetIdRepl LocalUserId = GetLocalUserNetId(ESocialSubsystem::Primary);
390   Если (PresenceInterface.IsValid() && LocalUserId.IsValid())
392     Объявляет — TSharedPtr<FOnlineUserPresence> CurrentPresence;
393     Вызывает PresenceInterface->GetCachedPresence(*LocalUserId, CurrentPresence)
395     Объявляет — FOnlinePresenceSetPresenceParameters NewStatus;
396     Вызывает NewStatus.Properties.Emplace(CurrentPresence.IsValid() ? CurrentPresence->Status.Properties : FPresenceProperties())
397     Перебор — for (TPair<FPresenceKey, FVariantData>& Pair : OnlineProperties)
399       Вызывает NewStatus.Properties->Emplace(MoveTemp(Pair.Key), MoveTemp(Pair.Value))
402     Вызывает PresenceInterface->SetPresence(*LocalUserId, MoveTemp(NewStatus))
```

<a id="sym-543077"></a>

## USocialToolkit::GetSocialManager

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 407 · function

```
USocialManager & USocialToolkit::GetSocialManager() const
```

Границы Ctags · строки 407–412

```
409 Объявляет — USocialManager* OuterSocialManager = GetTypedOuter<USocialManager>();
410 Вызывает check(OuterSocialManager)
411 Возвращает *OuterSocialManager
```

<a id="sym-543078"></a>

## USocialToolkit::GetOwningLocalPlayerPtr

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 414 · function

```
ULocalPlayer * USocialToolkit::GetOwningLocalPlayerPtr() const
```

Возвращает результат LocalPlayerOwner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–417

```
416 Возвращает LocalPlayerOwner.Get()
```

<a id="sym-543079"></a>

## USocialToolkit::FindUser

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 419 · function

```
USocialUser * USocialToolkit::FindUser(const FUniqueNetIdRepl & UserId) const
```

AST · строки 419–423

```
421 Объявляет — const TWeakObjectPtr<USocialUser>* FoundUser = UsersBySubsystemIds.Find(UserId);
422 Возвращает FoundUser ? FoundUser->Get() : nullptr
```

<a id="sym-543080"></a>

## USocialToolkit::TrySendFriendInvite

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 425 · function

```
void USocialToolkit::TrySendFriendInvite(const FString & DisplayNameOrEmail) const
```

AST · строки 425–438

```
427 Объявляет — IOnlineSubsystem* PrimaryOSS = GetSocialOss(ESocialSubsystem::Primary);
428 Объявляет — IOnlineUserPtr UserInterface = PrimaryOSS ? PrimaryOSS->GetUserInterface() : nullptr;
429 Если (UserInterface.IsValid())
431   Объявляет — IOnlineUser::FOnQueryUserMappingComplete QueryCompleteDelegate = IOnlineUser::FOnQueryUserMappingComplete::CreateUObject(const_cast<USocialToolkit*>(this), &USocialToolkit::HandleQueryPrimaryUserIdMappingComplete);
432   Вызывает UserInterface->QueryUserIdMapping(*GetLocalUserNetId(ESocialSubsystem::Primary), DisplayNameOrEmail, QueryCompleteDelegate)
434 Иначе
436   Вызывает UE_LOGF(LogParty, Log, "SocialToolkit [%d] failed to execute TrySendFriendInvite.", GetLocalUserNum())
```

<a id="sym-543081"></a>

## USocialToolkit::GetAuthAttribute

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 440 · function

```
bool USocialToolkit::GetAuthAttribute(ESocialSubsystem SubsystemType,const FString & AttributeKey,FString & OutValue) const
```

AST · строки 440–452

```
442 Объявляет — IOnlineSubsystem* SocialOSS = GetSocialOss(SubsystemType);
443 Если (IOnlineIdentityPtr IdentityInterface = SocialOSS ? SocialOSS->GetIdentityInterface() : nullptr)
445   Объявляет — FUniqueNetIdRepl LocalUserId = GetLocalUserNetId(SubsystemType);
446   Если (TSharedPtr<FUserOnlineAccount> UserAccount = LocalUserId.IsValid() ? IdentityInterface->GetUserAccount(*LocalUserId) : nullptr)
448     Возвращает UserAccount->GetAuthAttribute(AttributeKey, OutValue)
451 Возвращает false
```

<a id="sym-543082"></a>

## USocialToolkit::NotifyPSNFriendsListRebuilt

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 455 · function

```
void USocialToolkit::NotifyPSNFriendsListRebuilt()
```

AST · строки 455–466

```
457 Вызывает UE_LOGF(LogParty, Log, "SocialToolkit [%d] quietly refreshing PSN FriendInfo on existing users due to an external requery of the friends list.", GetLocalUserNum())
459 Объявляет — TArray<TSharedRef<FOnlineFriend>> PSNFriendsList;
460 Объявляет — IOnlineFriendsPtr FriendsInterfacePSN = Online::GetFriendsInterfaceChecked(GetWorld(), USocialManager::GetSocialOssName(ESocialSubsystem::Platform));
461 Вызывает FriendsInterfacePSN->GetFriendsList(GetLocalUserNum(), FriendListToQuery, PSNFriendsList)
464 Объявляет — static FOnRelationshipEstablished GarbageRelationshipEstablishedFiller;
465 Вызывает ProcessUserList(PSNFriendsList, ESocialSubsystem::Platform, GarbageRelationshipEstablishedFiller)
```

<a id="sym-543083"></a>

## USocialToolkit::NotifyPartyInviteReceived

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 469 · function

```
void USocialToolkit::NotifyPartyInviteReceived(USocialUser & SocialUser,const IOnlinePartyJoinInfo & Invite)
```

AST · строки 469–472

```
471 Вызывает OnPartyInviteReceived().Broadcast(SocialUser)
```

<a id="sym-543084"></a>

## USocialToolkit::NotifyPartyInviteRemoved

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 474 · function

```
void USocialToolkit::NotifyPartyInviteRemoved(USocialUser & SocialUser,const IOnlinePartyJoinInfo & Invite)
```

AST · строки 474–477

```
476 Вызывает OnPartyInviteRemoved().Broadcast(SocialUser)
```

<a id="sym-543085"></a>

## USocialToolkit::QueueUserDependentAction

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 479 · function

```
void USocialToolkit::QueueUserDependentAction(const FUniqueNetIdRepl & UserId,TFunction<void (USocialUser &)> && UserActionFunc,bool bExecutePostInit)
```

AST · строки 479–486

```
481 Объявляет — ESocialSubsystem CompatibleSubsystem = ESocialSubsystem::MAX;
482 Если (UserId.IsValid() && NameToSocialSubsystem(UserId.GetType(), CompatibleSubsystem))
484   Вызывает QueueUserDependentActionInternal(UserId, CompatibleSubsystem, MoveTemp(UserActionFunc), bExecutePostInit)
```

<a id="sym-543086"></a>

## USocialToolkit::QueueUserDependentAction

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 488 · function

```
void USocialToolkit::QueueUserDependentAction(const FUniqueNetIdRepl & SubsystemId,FUserDependentAction UserActionDelegate)
```

AST · строки 488–495

```
491 Если (USocialUser* SocialUser = FindUser(SubsystemId))
493   Вызывает SocialUser->RegisterInitCompleteHandler(UserActionDelegate)
```

<a id="sym-543087"></a>

## USocialToolkit::QueueUserDependentActionInternal

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 497 · function

```
void USocialToolkit::QueueUserDependentActionInternal(const FUniqueNetIdRepl & SubsystemId,ESocialSubsystem SubsystemType,TFunction<void (USocialUser &)> && UserActionFunc,bool bExecutePostInit)
```

AST · строки 497–554

```
499 Если (!ensure(SubsystemId.IsValid()))
501   Завершает вызов без значения
504 Объявляет — USocialUser* User = FindUser(SubsystemId);
506 Если (!User && ensureMsgf(USocialToolkit::IsOwnerLoggedIn(), TEXT("Cannot QueueUserDependentAction while local user is logged out! Toolkit [%d], ID [%s], Subsystem [%s]"), GetLocalUserNum(), *SubsystemId.ToDebugString(), ToString(SubsystemType)))
508   Если (SubsystemType == ESocialSubsystem::Primary)
510     Записывает в User значение NewObject<USocialUser>(this, SocialUserClass)
511     Вызывает AllUsers.Add(User)
512     Вызывает User->Initialize(SubsystemId)
514   Иначе
517     Объявляет — IOnlineUserPtr UserInterface = Online::GetUserInterfaceChecked(GetWorld(), USocialManager::GetSocialOssName(ESocialSubsystem::Primary));
519     Объявляет — IOnlineSubsystem* OSS = GetSocialOss(SubsystemType);
520     Вызывает check(OSS)
521     Объявляет — const FSocialPlatformDescription* PlatformDescription = OSS ? USocialSettings::GetSocialPlatformDescriptionForOnlineSubsystem(OSS->GetSubsystemName()) : nullptr;
523     Объявляет — FExternalIdQueryOptions QueryOptions;
524     Записывает в QueryOptions.AuthType значение PlatformDescription ? PlatformDescription->ExternalAccountType : FString()
525     Объявляет — FUniqueNetIdRepl MappedPrimaryId = UserInterface->GetExternalIdMapping(QueryOptions, SubsystemId.ToString());
526     Если (MappedPrimaryId.IsValid())
528       Вызывает HandleMapExternalIdComplete(SubsystemType, true, MappedPrimaryId, SubsystemId, UserActionFunc, bExecutePostInit)
529       Завершает вызов без значения
531     Иначе
534       Вызывает UE_LOGF(LogParty, VeryVerbose, "Mapping primary Id for unknown, unmapped external Id [%ls] for user action", *SubsystemId.ToDebugString())
536       Объявляет — FUniqueNetIdRepl LocalUserPrimaryNetId = GetLocalUserNetId(ESocialSubsystem::Primary);
537       Объявляет — auto QueryCompleteHandler = FSocialQuery_MapExternalIds::FOnQueryComplete::CreateUObject(this, &USocialToolkit::HandleMapExternalIdComplete, SubsystemId, UserActionFunc, bExecutePostInit);
538       Вызывает FSocialQueryManager::AddUserId<FSocialQuery_MapExternalIds>(*this, SubsystemType, SubsystemId.ToString(), QueryCompleteHandler)
543 Если (User && UserActionFunc)
545   Если (User->IsInitialized() || !bExecutePostInit)
547     Вызывает UserActionFunc(*User)
549   Иначе
551     Вызывает User->RegisterInitCompleteHandler(FOnNewSocialUserInitialized::CreateLambda(UserActionFunc))
```

<a id="sym-543088"></a>

## USocialToolkit::HandleControllerIdChanged

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 556 · function

```
void USocialToolkit::HandleControllerIdChanged(int32 NewId,int32 OldId)
```

AST · строки 556–578

```
558 Объявляет — IOnlineSubsystem* PrimaryOss = GetSocialOss(ESocialSubsystem::Primary);
559 Если (const IOnlineIdentityPtr IdentityInterface = PrimaryOss ? PrimaryOss->GetIdentityInterface() : nullptr)
561   Вызывает IdentityInterface->ClearOnLoginCompleteDelegates(OldId, this)
562   Вызывает IdentityInterface->ClearOnLoginStatusChangedDelegates(OldId, this)
563   Вызывает IdentityInterface->ClearOnLogoutCompleteDelegates(OldId, this)
565   Вызывает IdentityInterface->AddOnLoginStatusChangedDelegate_Handle(NewId, FOnLoginStatusChangedDelegate::CreateUObject(this, &USocialToolkit::HandlePlayerLoginStatusChanged))
567   Если (IdentityInterface->GetLoginStatus(NewId) == ELoginStatus::LoggedIn)
569     Вызывает UE_CLOGF(OldId != INVALID_CONTROLLERID, LogParty, Error, "SocialToolkit updating controller IDs for local player while logged in. That makes no sense! OldId = [%d], NewId = [%d]", OldId, NewId)
571     Объявляет — FUniqueNetIdPtr LocalUserId = IdentityInterface->GetUniquePlayerId(NewId);
572     Если (ensure(LocalUserId))
574       Вызывает HandlePlayerLoginStatusChanged(NewId, ELoginStatus::NotLoggedIn, ELoginStatus::LoggedIn, *LocalUserId)
```

<a id="sym-543089"></a>

## USocialToolkit::NotifySubsystemIdEstablished

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 580 · function

```
void USocialToolkit::NotifySubsystemIdEstablished(USocialUser & SocialUser,ESocialSubsystem SubsystemType,const FUniqueNetIdRepl & SubsystemId)
```

AST · строки 580–599

```
582 Если (ensure(!UsersBySubsystemIds.Contains(SubsystemId)))
584   Вызывает UE_LOGF(LogParty, VeryVerbose, "Toolkit [%d] establishing subsystem Id [%ls] for user [%ls]", GetLocalUserNum(), *SubsystemId.ToDebugString(), *SocialUser.ToDebugString())
585   Вызывает UsersBySubsystemIds.Add(SubsystemId, &SocialUser)
587 Иначе
589   Объявляет — FString LogString = FString::Printf(TEXT("SubsystemId [%s] for user [%s] is already in the UsersBySubsystemIds map.\n"), *SubsystemId.ToDebugString(), *SocialUser.GetName());
591   Обновляет LogString операцией += с TEXT("Currently in the map:\n")
592   Перебор — for (const auto& IdUserPair : UsersBySubsystemIds)
594     Обновляет LogString операцией += с FString::Printf(TEXT("ID: [%s], User: [%s]\n"), *IdUserPair.Key.ToDebugString(), IdUserPair.Value.IsValid() ? *IdUserPair.Value->GetName() : TEXT("ERROR - INVALID USER!"))
597   Вызывает UE_LOGF(LogParty, Error, "%ls", *LogString)
```

<a id="sym-543090"></a>

## USocialToolkit::TrySendFriendInvite

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 601 · function

```
bool USocialToolkit::TrySendFriendInvite(USocialUser & SocialUser,ESocialSubsystem SubsystemType) const
```

AST · строки 601–616

```
603 Если (SocialUser.GetFriendInviteStatus(SubsystemType) == EInviteStatus::PendingOutbound)
605   Вызывает OnFriendInviteSent().Broadcast(SocialUser, SubsystemType)
606   Возвращает true
608 Иначе
608   Если (!SocialUser.IsFriend(SubsystemType) && !IsFriendshipRestricted(SocialUser, SubsystemType))
610     Возвращает SendFriendInviteInternal(SocialUser, SubsystemType)
612   Иначе
614     Возвращает false
```

<a id="sym-543091"></a>

## USocialToolkit::SendFriendInviteInternal

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 619 · function

```
bool USocialToolkit::SendFriendInviteInternal(USocialUser & SocialUser,ESocialSubsystem SubsystemType) const
```

AST · строки 619–641

```
621 Объявляет — IOnlineFriendsPtr FriendsInterface = Online::GetFriendsInterface(GetWorld(), USocialManager::GetSocialOssName(SubsystemType));
622 Объявляет — const FUniqueNetIdRepl SocialUserSubsystemId = SocialUser.GetUserId(SubsystemType);
623 Если (FriendsInterface && SocialUserSubsystemId.IsValid())
625   Возвращает FriendsInterface->SendInvite( GetLocalUserNum(), *SocialUserSubsystemId, FriendListToQuery, FOnSendInviteComplete::CreateUObject( const_cast<USocialToolkit*>(this), &USocialToolkit::HandleSendFriendInviteComplete, SubsystemType, SocialUser.GetDisplayName() ) )
637 Иначе
639   Возвращает false
```

<a id="sym-543092"></a>

## USocialToolkit::AcceptFriendInvite

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 644 · function

```
bool USocialToolkit::AcceptFriendInvite(const USocialUser & SocialUser,ESocialSubsystem SubsystemType) const
```

AST · строки 644–654

```
646 Если (SocialUser.GetFriendInviteStatus(SubsystemType) == EInviteStatus::PendingInbound)
648   Возвращает AcceptFriendInviteInternal(SocialUser, SubsystemType)
650 Иначе
652   Возвращает false
```

<a id="sym-543093"></a>

## USocialToolkit::AcceptFriendInviteInternal

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 656 · function

```
bool USocialToolkit::AcceptFriendInviteInternal(const USocialUser & SocialUser,ESocialSubsystem SubsystemType) const
```

AST · строки 656–669

```
658 Объявляет — IOnlineFriendsPtr FriendsInterface = GetSocialOss(SubsystemType)->GetFriendsInterface();
659 Вызывает check(FriendsInterface.IsValid())
660 Возвращает FriendsInterface->AcceptInvite( GetLocalUserNum(), *SocialUser.GetUserId(SubsystemType), EFriendsLists::ToString(EFriendsLists::Default), FOnAcceptInviteComplete::CreateUObject( const_cast<USocialToolkit*>(this), &USocialToolkit::HandleAcceptFriendInviteComplete ) )
```

<a id="sym-543094"></a>

## USocialToolkit::IsFriendshipRestricted

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 671 · function

```
bool USocialToolkit::IsFriendshipRestricted(const USocialUser & SocialUser,ESocialSubsystem SubsystemType) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 671–674

```
673 Возвращает false
```

<a id="sym-543095"></a>

## USocialToolkit::OnOwnerLoggedIn

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 677 · function

```
void USocialToolkit::OnOwnerLoggedIn()
```

AST · строки 677–756

```
679 Вызывает UE_LOGF(LogParty, Log, "LocalPlayer [%d] has logged in - starting up SocialToolkit.", GetLocalUserNum())
682 Объявляет — const int32 LocalUserNum = GetLocalUserNum();
683 Перебор — for (ESocialSubsystem SubsystemType : USocialManager::GetDefaultSubsystems())
685   Объявляет — FUniqueNetIdRepl LocalUserNetId = LocalUser->GetUserId(SubsystemType);
686   Если (LocalUserNetId.IsValid())
688     Объявляет — IOnlineSubsystem* OSS = GetSocialOss(SubsystemType);
689     Вызывает check(OSS)
690     Если (IOnlineFriendsPtr FriendsInterface = OSS->GetFriendsInterface())
692       Вызывает FriendsInterface->AddOnFriendRemovedDelegate_Handle(FOnFriendRemovedDelegate::CreateUObject(this, &USocialToolkit::HandleFriendRemoved, SubsystemType))
693       Вызывает FriendsInterface->AddOnDeleteFriendCompleteDelegate_Handle(LocalUserNum, FOnDeleteFriendCompleteDelegate::CreateUObject(this, &USocialToolkit::HandleDeleteFriendComplete, SubsystemType))
694       Вызывает FriendsInterface->AddOnFriendsChangeDelegate_Handle(LocalUserNum, FOnFriendsChangeDelegate::CreateUObject(this, &USocialToolkit::HandleFriendsChanged, SubsystemType))
696       Вызывает FriendsInterface->AddOnInviteReceivedDelegate_Handle(FOnInviteReceivedDelegate::CreateUObject(this, &USocialToolkit::HandleFriendInviteReceived, SubsystemType))
697       Вызывает FriendsInterface->AddOnInviteAcceptedDelegate_Handle(FOnInviteAcceptedDelegate::CreateUObject(this, &USocialToolkit::HandleFriendInviteAccepted, SubsystemType))
698       Вызывает FriendsInterface->AddOnInviteRejectedDelegate_Handle(FOnInviteRejectedDelegate::CreateUObject(this, &USocialToolkit::HandleFriendInviteRejected, SubsystemType))
699       Вызывает FriendsInterface->AddOnInviteAbortedDelegate_Handle(FOnInviteAbortedDelegate::CreateUObject(this, &USocialToolkit::HandleFriendInviteRejected, SubsystemType))
701       Вызывает FriendsInterface->AddOnBlockedPlayerCompleteDelegate_Handle(LocalUserNum, FOnBlockedPlayerCompleteDelegate::CreateUObject(this, &USocialToolkit::HandleBlockPlayerComplete, SubsystemType))
702       Вызывает FriendsInterface->AddOnUnblockedPlayerCompleteDelegate_Handle(LocalUserNum, FOnUnblockedPlayerCompleteDelegate::CreateUObject(this, &USocialToolkit::HandleUnblockPlayerComplete, SubsystemType))
703       Вызывает FriendsInterface->AddOnBlockListChangeDelegate_Handle(LocalUserNum, FOnBlockListChangeDelegate::CreateUObject(this, &USocialToolkit::HandleBlockListChanged, SubsystemType))
705       Вызывает FriendsInterface->AddOnRecentPlayersAddedDelegate_Handle(FOnRecentPlayersAddedDelegate::CreateUObject(this, &USocialToolkit::HandleRecentPlayersAdded, SubsystemType))
708     Если (IOnlinePartyPtr PartyInterface = OSS->GetPartyInterface())
710       Вызывает PartyInterface->AddOnPartyInviteReceivedExDelegate_Handle(FOnPartyInviteReceivedExDelegate::CreateUObject(this, &USocialToolkit::HandlePartyInviteReceived))
711       Вызывает PartyInterface->AddOnPartyInviteRemovedExDelegate_Handle(FOnPartyInviteRemovedExDelegate::CreateUObject(this, &USocialToolkit::HandlePartyInviteRemoved))
712       Вызывает PartyInterface->AddOnPartyRequestToJoinReceivedDelegate_Handle(FOnPartyRequestToJoinReceivedDelegate::CreateUObject(this, &USocialToolkit::HandlePartyRequestToJoinReceived))
713       Вызывает PartyInterface->AddOnPartyRequestToJoinRemovedDelegate_Handle(FOnPartyRequestToJoinRemovedDelegate::CreateUObject(this, &USocialToolkit::HandlePartyRequestToJoinRemoved))
714       Вызывает PartyInterface->AddOnPartyDataReceivedDelegate_Handle(FOnPartyDataReceivedDelegate::CreateUObject(this, &USocialToolkit::HandlePartyDataReceived))
717     Если (IOnlinePresencePtr PresenceInterface = OSS->GetPresenceInterface())
719       Вызывает PresenceInterface->AddOnPresenceReceivedDelegate_Handle(FOnPresenceReceivedDelegate::CreateUObject(this, &USocialToolkit::HandlePresenceReceived, SubsystemType))
722     Если (SubsystemType == ESocialSubsystem::Primary)
724       Объявляет — UE::OnlineFramework::FCommonConfig CommonConfig(this);
725       Если (UE::Online::IOnlineServicesPtr OnlineServices = CommonConfig.GetServices(USocialManager::GetPresenceFrameworkInstance()))
727         Если (UE::Online::IPresencePtr Presence = OnlineServices->GetPresenceInterface())
729           Объявляет — UE::Online::FOnlineEventDelegateHandle OnPresenceUpdatedHandle = Presence->OnPresenceUpdated().Add(this, &USocialToolkit::HandleServicesPresenceUpdated, SubsystemType);
730           Вызывает OnPresenceUpdatedHandles.Emplace(SubsystemType, MoveTemp(OnPresenceUpdatedHandle))
734       Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("onlineframework.party.shouldreadpresencefromonlineservices")))
736         Записывает в OnReadPresenceV2CVarChanged значение CVar->OnChangedDelegate().AddUObject(this, &USocialToolkit::HandlePresenceReadCVarChanged)
743 Если (bQueryFriendsOnStartup)
745   Вызывает QueryFriendsLists()
747 Если (bQueryBlockedPlayersOnStartup)
749   Вызывает QueryBlockedPlayers()
751 Если (bQueryRecentPlayersOnStartup)
753   Вызывает QueryRecentPlayers()
755 Вызывает OnLoginChanged().Broadcast(true)
```

<a id="sym-543096"></a>

## USocialToolkit::OnOwnerLoggedOut

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 758 · function

```
void USocialToolkit::OnOwnerLoggedOut()
```

AST · строки 758–830

```
760 Вызывает UE_LOGF(LogParty, Log, "LocalPlayer [%d] has logged out - wiping user roster from SocialToolkit.", GetLocalUserNum())
762 Объявляет — const int32 LocalUserNum = GetLocalUserNum();
763 Перебор — for (ESocialSubsystem SubsystemType : USocialManager::GetDefaultSubsystems())
765   Если (IOnlineSubsystem* OSS = GetSocialOss(SubsystemType))
767     Объявляет — IOnlineFriendsPtr FriendsInterface = OSS->GetFriendsInterface();
768     Если (FriendsInterface.IsValid())
770       Вызывает FriendsInterface->ClearOnFriendRemovedDelegates(this)
771       Вызывает FriendsInterface->ClearOnDeleteFriendCompleteDelegates(LocalUserNum, this)
773       Вызывает FriendsInterface->ClearOnInviteReceivedDelegates(this)
774       Вызывает FriendsInterface->ClearOnInviteAcceptedDelegates(this)
775       Вызывает FriendsInterface->ClearOnInviteRejectedDelegates(this)
776       Вызывает FriendsInterface->ClearOnInviteAbortedDelegates(this)
778       Вызывает FriendsInterface->ClearOnBlockedPlayerCompleteDelegates(LocalUserNum, this)
779       Вызывает FriendsInterface->ClearOnUnblockedPlayerCompleteDelegates(LocalUserNum, this)
780       Вызывает FriendsInterface->ClearOnBlockListChangeDelegates(LocalUserNum, this)
782       Вызывает FriendsInterface->ClearOnRecentPlayersAddedDelegates(this)
784       Вызывает FriendsInterface->ClearOnQueryBlockedPlayersCompleteDelegates(this)
785       Вызывает FriendsInterface->ClearOnQueryRecentPlayersCompleteDelegates(this)
788     Объявляет — IOnlinePartyPtr PartyInterface = OSS->GetPartyInterface();
789     Если (PartyInterface.IsValid())
791       Вызывает PartyInterface->ClearOnPartyInviteReceivedExDelegates(this)
792       Вызывает PartyInterface->ClearOnPartyInviteRemovedExDelegates(this)
793       Вызывает PartyInterface->ClearOnPartyRequestToJoinReceivedDelegates(this)
794       Вызывает PartyInterface->ClearOnPartyRequestToJoinRemovedDelegates(this)
795       Вызывает PartyInterface->ClearOnPartyDataReceivedDelegates(this)
798     Объявляет — IOnlinePresencePtr PresenceInterface = OSS->GetPresenceInterface();
799     Если (PresenceInterface.IsValid())
801       Вызывает PresenceInterface->ClearOnPresenceReceivedDelegates(this)
804     Если (OnReadPresenceV2CVarChanged.IsValid())
806       Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("onlineframework.party.shouldreadpresencefromonlineservices")))
808         Вызывает CVar->OnChangedDelegate().Remove(OnReadPresenceV2CVarChanged)
811       Вызывает OnReadPresenceV2CVarChanged.Reset()
814     Если (UE::Online::FOnlineEventDelegateHandle* Handle = OnPresenceUpdatedHandles.Find(SubsystemType))
816       Вызывает Handle->Unbind()
821 Вызывает OnPresenceUpdatedHandles.Reset()
822 Вызывает UsersBySubsystemIds.Reset()
823 Вызывает AllUsers.Reset()
826 Записывает в LocalUser значение NewObject<USocialUser>(this, SocialUserClass)
828 Вызывает OnToolkitReset().Broadcast()
829 Вызывает OnLoginChanged().Broadcast(false)
```

<a id="sym-543097"></a>

## USocialToolkit::QueryFriendsLists

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 832 · function

```
void USocialToolkit::QueryFriendsLists()
```

AST · строки 832–848

```
834 Перебор — for (ESocialSubsystem SubsystemType : USocialManager::GetDefaultSubsystems())
836   Объявляет — const FUniqueNetIdRepl LocalUserNetId = LocalUser->GetUserId(SubsystemType);
837   Если (LocalUserNetId.IsValid())
839     Объявляет — IOnlineSubsystem* OSS = GetSocialOss(SubsystemType);
840     Вызывает check(OSS)
842     Если (IOnlineFriendsPtr FriendsInterface = OSS->GetFriendsInterface())
844       Вызывает FriendsInterface->ReadFriendsList(GetLocalUserNum(), FriendListToQuery, FOnReadFriendsListComplete::CreateUObject(this, &USocialToolkit::HandleReadFriendsListComplete, SubsystemType))
```

<a id="sym-543098"></a>

## USocialToolkit::QueryBlockedPlayers

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 850 · function

```
void USocialToolkit::QueryBlockedPlayers()
```

AST · строки 850–873

```
852 Перебор — for (ESocialSubsystem SubsystemType : USocialManager::GetDefaultSubsystems())
854   Объявляет — const FUniqueNetIdRepl LocalUserSubsystemId = LocalUser->GetUserId(SubsystemType);
855   Если (LocalUserSubsystemId.IsValid())
857     Объявляет — IOnlineSubsystem* OSS = GetSocialOss(SubsystemType);
858     Вызывает check(OSS)
860     Если (IOnlineFriendsPtr FriendsInterface = OSS->GetFriendsInterface())
865       Вызывает FriendsInterface->AddOnQueryBlockedPlayersCompleteDelegate_Handle(FOnQueryBlockedPlayersCompleteDelegate::CreateUObject(this, &USocialToolkit::HandleQueryBlockedPlayersComplete, SubsystemType))
866       Если (!FriendsInterface->QueryBlockedPlayers(*LocalUserSubsystemId))
868         Вызывает FriendsInterface->ClearOnQueryBlockedPlayersCompleteDelegates(this)
```

<a id="sym-543099"></a>

## USocialToolkit::QueryRecentPlayers

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 875 · function

```
void USocialToolkit::QueryRecentPlayers()
```

AST · строки 875–895

```
877 Перебор — for (ESocialSubsystem SubsystemType : USocialManager::GetDefaultSubsystems())
879   Объявляет — const FUniqueNetIdRepl LocalUserSubsystemId = LocalUser->GetUserId(SubsystemType);
880   Если (LocalUserSubsystemId.IsValid())
882     Объявляет — IOnlineSubsystem* OSS = GetSocialOss(SubsystemType);
883     Вызывает check(OSS)
885     Если (IOnlineFriendsPtr FriendsInterface = OSS->GetFriendsInterface())
887       Вызывает FriendsInterface->AddOnQueryRecentPlayersCompleteDelegate_Handle(FOnQueryRecentPlayersCompleteDelegate::CreateUObject(this, &USocialToolkit::HandleQueryRecentPlayersComplete, SubsystemType))
888       Если (RecentPlayerNamespaceToQuery.IsEmpty() || !FriendsInterface->QueryRecentPlayers(*LocalUserSubsystemId, RecentPlayerNamespaceToQuery))
890         Вызывает FriendsInterface->ClearOnQueryRecentPlayersCompleteDelegates(this)
```

<a id="sym-543100"></a>

## USocialToolkit::HandlePlayerLoginStatusChanged

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 897 · function

```
void USocialToolkit::HandlePlayerLoginStatusChanged(int32 LocalUserNum,ELoginStatus::Type OldStatus,ELoginStatus::Type NewStatus,const FUniqueNetId & NewId)
```

AST · строки 897–924

```
899 Если (LocalUserNum == GetLocalUserNum())
901   Если (NewStatus == ELoginStatus::LoggedIn)
903     Если (AllUsers.Num() != 0)
905       Вызывает UE_LOGF(LogParty, Error, "HandlePlayerLoginStatusChanged: Changed login status but we were not informed their status had changed previously")
908       Вызывает OnOwnerLoggedOut()
911     Вызывает AllUsers.Add(LocalUser)
912     Вызывает LocalUser->InitLocalUser()
914     Если (IsOwnerLoggedIn())
916       Вызывает OnOwnerLoggedIn()
919   Иначе
919     Если (NewStatus == ELoginStatus::NotLoggedIn)
921       Вызывает OnOwnerLoggedOut()
```

<a id="sym-543101"></a>

## USocialToolkit::HandleReadFriendsListComplete

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 926 · function

```
void USocialToolkit::HandleReadFriendsListComplete(int32 LocalUserNum,bool bWasSuccessful,const FString & ListName,const FString & ErrorStr,ESocialSubsystem SubsystemType)
```

AST · строки 926–948

```
928 Вызывает UE_LOGF(LogParty, Log, "SocialToolkit [%d] finished querying friends list ListName=[%ls] Subsystem=[%ls] bWasSuccessful=[%ls] Error=[%ls].", GetLocalUserNum(), *ListName, ToString(SubsystemType), *LexToString(bWasSuccessful), *ErrorStr)
929 Если (bWasSuccessful)
931   Объявляет — TArray<TSharedRef<FOnlineFriend>> FriendsList;
932   Объявляет — IOnlineFriendsPtr FriendsInterface = Online::GetFriendsInterfaceChecked(GetWorld(), USocialManager::GetSocialOssName(SubsystemType));
933   Вызывает FriendsInterface->GetFriendsList(LocalUserNum, ListName, FriendsList)
936   Вызывает ProcessUserList(FriendsList, SubsystemType, OnFriendshipEstablished())
937   Вызывает OnQueryFriendsListSuccess(SubsystemType, FriendsList)
939 Иначе
945 Вызывает HandleExistingPartyInvites(SubsystemType)
947 Вызывает OnReadFriendsListComplete(LocalUserNum, bWasSuccessful, ListName, ErrorStr, SubsystemType)
```

<a id="sym-543102"></a>

## USocialToolkit::HandleQueryBlockedPlayersComplete

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 950 · function

```
void USocialToolkit::HandleQueryBlockedPlayersComplete(const FUniqueNetId & UserId,bool bWasSuccessful,const FString & ErrorStr,ESocialSubsystem SubsystemType)
```

AST · строки 950–975

```
952 Если (UserId == *GetLocalUserNetId(SubsystemType))
954   Вызывает UE_LOGF(LogParty, Log, "SocialToolkit [%d] finished querying blocked players Subsystem=[%ls] bWasSuccessful=[%ls] Error=[%ls].", GetLocalUserNum(), ToString(SubsystemType), *LexToString(bWasSuccessful), *ErrorStr)
956   Если (bWasSuccessful)
958     Объявляет — IOnlineFriendsPtr FriendsInterface = Online::GetFriendsInterfaceChecked(GetWorld(), USocialManager::GetSocialOssName(SubsystemType));
959     Вызывает FriendsInterface->ClearOnQueryBlockedPlayersCompleteDelegates(this)
961     Объявляет — TArray<TSharedRef<FOnlineBlockedPlayer>> BlockedPlayers;
962     Вызывает FriendsInterface->GetBlockedPlayers(UserId, BlockedPlayers)
964     Вызывает ProcessOSSBlockedPlayers(SubsystemType, BlockedPlayers)
966     Вызывает OnQueryBlockedPlayersSuccess(SubsystemType, BlockedPlayers)
968   Иначе
974 Вызывает OnQueryBlockedPlayersComplete(UserId, bWasSuccessful, ErrorStr, SubsystemType)
```

<a id="sym-543103"></a>

## USocialToolkit::HandleQueryRecentPlayersComplete

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 977 · function

```
void USocialToolkit::HandleQueryRecentPlayersComplete(const FUniqueNetId & UserId,const FString & Namespace,bool bWasSuccessful,const FString & ErrorStr,ESocialSubsystem SubsystemType)
```

AST · строки 977–1000

```
979 Если (UserId == *GetLocalUserNetId(SubsystemType))
981   Вызывает UE_LOGF(LogParty, Log, "SocialToolkit [%d] finished querying recent player list Namespace=[%ls] Subsystem=[%ls] bWasSuccessful=[%ls] Error=[%ls].", GetLocalUserNum(), *Namespace, ToString(SubsystemType), *LexToString(bWasSuccessful), *ErrorStr)
983   Если (bWasSuccessful)
985     Объявляет — IOnlineFriendsPtr FriendsInterface = Online::GetFriendsInterfaceChecked(GetWorld(), USocialManager::GetSocialOssName(SubsystemType));
986     Вызывает FriendsInterface->ClearOnQueryRecentPlayersCompleteDelegates(this)
988     Объявляет — TArray<TSharedRef<FOnlineRecentPlayer>> RecentPlayers;
989     Вызывает FriendsInterface->GetRecentPlayers(UserId, Namespace, RecentPlayers)
990     Вызывает ProcessUserList(RecentPlayers, SubsystemType, OnRecentPlayerAdded())
991     Вызывает OnQueryRecentPlayersSuccess(SubsystemType, RecentPlayers)
993   Иначе
999 Вызывает OnQueryRecentPlayersComplete(UserId, Namespace, bWasSuccessful, ErrorStr, SubsystemType)
```

<a id="sym-543104"></a>

## USocialToolkit::HandleRecentPlayersAdded

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1002 · function

```
void USocialToolkit::HandleRecentPlayersAdded(const FUniqueNetId & LocalUserId,const TArray<TSharedRef<FOnlineRecentPlayer>> & NewRecentPlayers,ESocialSubsystem SubsystemType)
```

AST · строки 1002–1016

```
1004 Если (LocalUserId == *GetLocalUserNetId(SubsystemType))
1006   Перебор — for (const TSharedRef<FOnlineRecentPlayer>& RecentPlayerInfo : NewRecentPlayers)
1008     Вызывает QueueUserDependentActionInternal(RecentPlayerInfo->GetUserId(), SubsystemType, [this, RecentPlayerInfo, SubsystemType] (USocialUser& User) { User.EstablishOssInfo(RecentPlayerInfo, SubsystemType); OnRecentPlayerAdded().Broadcast(User, SubsystemType, true); })
```

<a id="sym-543105"></a>

## USocialToolkit::HandleRecentPlayersAdded::__anon1c74eae70502

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1010 · function

```
USocialToolkit::HandleRecentPlayersAdded::__anon1c74eae70502(USocialUser& User)
```

Лямбда AST · строки 1010–1013

```
1009 Захват лямбды — [this, RecentPlayerInfo, SubsystemType]
1011 Вызывает User.EstablishOssInfo(RecentPlayerInfo, SubsystemType)
1012 Вызывает OnRecentPlayerAdded().Broadcast(User, SubsystemType, true)
```

<a id="sym-543106"></a>

## USocialToolkit::HandleMapExternalIdComplete

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1018 · function

```
void USocialToolkit::HandleMapExternalIdComplete(ESocialSubsystem SubsystemType,bool bWasSuccessful,const FUniqueNetIdRepl & MappedPrimaryId,FUniqueNetIdRepl ExternalId,TFunction<void (USocialUser &)> UserActionFunc,bool bExecutePostInit)
```

AST · строки 1018–1034

```
1020 Если (bWasSuccessful && MappedPrimaryId.IsValid())
1022   Вызывает QueueUserDependentActionInternal(MappedPrimaryId, ESocialSubsystem::Primary, [this, SubsystemType, ExternalId, UserActionFunc] (USocialUser& User) { // Make sure the primary user info agreed about the external Id if (ensure(User.GetUserId(SubsystemType) == ExternalId) && UserActionFunc) { UserActionFunc(User); } } //@todo DanH: Since we're relying on the primary UserInfo as the authority here, platform ID-based queued actions always execute post-init. Revisit this #future /*, bExecutePostInit*/)
```

<a id="sym-543107"></a>

## USocialToolkit::HandleMapExternalIdComplete::__anon1c74eae70602

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1024 · function

```
USocialToolkit::HandleMapExternalIdComplete::__anon1c74eae70602(USocialUser& User)
```

Лямбда AST · строки 1024–1030

```
1023 Захват лямбды — [this, SubsystemType, ExternalId, UserActionFunc]
1026 Если (ensure(User.GetUserId(SubsystemType) == ExternalId) && UserActionFunc)
1028   Вызывает UserActionFunc(User)
```

<a id="sym-543108"></a>

## USocialToolkit::HandleServicesPresenceUpdated

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1036 · function

```
void USocialToolkit::HandleServicesPresenceUpdated(const UE::Online::FPresenceUpdated & Event,ESocialSubsystem SubsystemType)
```

AST · строки 1036–1077

```
1038 Если (USocialManager::ShouldReadPresenceFromOnlineServices())
1040   Объявляет — using namespace UE::Online;
1041   Объявляет — using namespace UE::OnlineFramework;
1043   Объявляет — TSharedRef<const FUserPresence> UpdatedPresence = Event.UpdatedPresence;
1045   Объявляет — FCommonConfig CommonConfig(this);
1047   Если (FCommonAccountPtr CommonAccountPtr = GetCommonAccountFromV2(CommonConfig, UpdatedPresence->AccountId, USocialManager::GetPresenceFrameworkInstance()))
1050     Если (FUniqueNetIdPtr UserId = GetV1FromCommonAccount(CommonAccountPtr.ToSharedRef(), USocialManager::GetPresenceFrameworkAdapterInstance()))
1052       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_USocialToolkit_HandlePresenceReceived)
1053       Если (USocialUser* UpdatedUser = FindUser(UserId.ToSharedRef()))
1055         Вызывает UpdatedUser->NotifyPresenceChanged(SubsystemType)
1057         Если (UpdatedUser->IsFriend())
1059           Вызывает QueueUserDependentActionInternal(UserId.ToSharedRef(), ESocialSubsystem::Primary, [this, UpdatedPresence](USocialUser& SocialUser) { OnFriendPresenceDidChangeV2(SocialUser, UpdatedPresence, ESocialSubsystem::Primary); })
1066       Иначе
1066         Если (SubsystemType == ESocialSubsystem::Platform)
1068           Вызывает UE_LOGF(LogParty, Error, "Platform presence received for UserId [%ls], but existing SocialUser could not be found.", *UserId->ToDebugString())
1073 Иначе
1075   Вызывает NonReadPresencesReceivedV2.Emplace(Event.UpdatedPresence->AccountId)
```

<a id="sym-543109"></a>

## USocialToolkit::HandleServicesPresenceUpdated::__anon1c74eae70702

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1061 · function

```
USocialToolkit::HandleServicesPresenceUpdated::__anon1c74eae70702(USocialUser& SocialUser)
```

Лямбда AST · строки 1061–1063

```
1060 Захват лямбды — [this, UpdatedPresence]
1062 Вызывает OnFriendPresenceDidChangeV2(SocialUser, UpdatedPresence, ESocialSubsystem::Primary)
```

<a id="sym-543110"></a>

## USocialToolkit::HandlePresenceReceived

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1079 · function

```
void USocialToolkit::HandlePresenceReceived(const FUniqueNetId & UserId,const TSharedRef<FOnlineUserPresence> & NewPresence,ESocialSubsystem SubsystemType)
```

AST · строки 1079–1106

```
1081 Если (!USocialManager::ShouldReadPresenceFromOnlineServices() || SubsystemType == ESocialSubsystem::Platform)
1083   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_USocialToolkit_HandlePresenceReceived)
1084   Если (USocialUser* UpdatedUser = FindUser(UserId.AsShared()))
1086     Вызывает UpdatedUser->NotifyPresenceChanged(SubsystemType)
1088     Если (UpdatedUser->IsFriend())
1090       Вызывает QueueUserDependentActionInternal(UserId.AsShared(), ESocialSubsystem::Primary, [this, NewPresence](USocialUser& SocialUser) { OnFriendPresenceDidChange(SocialUser, NewPresence, ESocialSubsystem::Primary); })
1097   Иначе
1097     Если (SubsystemType == ESocialSubsystem::Platform)
1099       Вызывает UE_LOGF(LogParty, Error, "Platform presence received for UserId [%ls], but existing SocialUser could not be found.", *UserId.ToDebugString())
1102 Иначе
1104   Вызывает NonReadPresencesReceivedV1.Emplace(UserId.AsShared())
```

<a id="sym-543111"></a>

## USocialToolkit::HandlePresenceReceived::__anon1c74eae70802

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1092 · function

```
USocialToolkit::HandlePresenceReceived::__anon1c74eae70802(USocialUser& SocialUser)
```

Лямбда AST · строки 1092–1094

```
1091 Захват лямбды — [this, NewPresence]
1093 Вызывает OnFriendPresenceDidChange(SocialUser, NewPresence, ESocialSubsystem::Primary)
```

<a id="sym-543112"></a>

## USocialToolkit::HandlePresenceReadCVarChanged

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1108 · function

```
void USocialToolkit::HandlePresenceReadCVarChanged(IConsoleVariable *)
```

AST · строки 1108–1164

```
1110 Если (USocialManager::ShouldReadPresenceFromOnlineServices())
1112   Объявляет — using namespace UE::Online;
1113   Объявляет — using namespace UE::OnlineFramework;
1115   Объявляет — FCommonConfig CommonConfig(this);
1116   Объявляет — IOnlineServicesPtr OnlineServices = CommonConfig.GetServices(USocialManager::GetPresenceFrameworkInstance());
1117   Объявляет — IPresencePtr Presence = OnlineServices ? OnlineServices->GetPresenceInterface() : nullptr;
1118   Объявляет — FUniqueNetIdRepl LocalUserIdV1 = LocalUser ? LocalUser->GetUserId(ESocialSubsystem::Primary) : nullptr;
1119   Объявляет — const FCommonAccountPtr LocalUserCommonAccount = LocalUserIdV1.IsValid() ? GetCommonAccountFromV1(CommonConfig, LocalUserIdV1.GetV1(), GetFirstFrameworkInstanceName(*LocalUserIdV1)) : nullptr;
1120   Объявляет — const FAccountId LocalUserAccountId = LocalUserCommonAccount ? LocalUserCommonAccount->GetId(USocialManager::GetPresenceFrameworkInstance()) : FAccountId();
1121   Если (Presence && LocalUserAccountId.IsValid())
1123     Объявляет — const TSet<FAccountId> PreviouslyUpdatedPresences = MoveTemp(NonReadPresencesReceivedV2);
1124     Вызывает NonReadPresencesReceivedV2.Empty()
1125     Перебор — for (const FAccountId TargetAccountId : PreviouslyUpdatedPresences)
1127       Объявляет — TOnlineResult<FGetCachedPresence> Result = Presence->GetCachedPresence({ .LocalAccountId = LocalUserAccountId, .TargetAccountId = TargetAccountId });
1132       Если (Result.IsOk())
1134         Вызывает HandleServicesPresenceUpdated({ .LocalAccountId = LocalUserAccountId, .UpdatedPresence = Result.GetOkValue().Presence }, ESocialSubsystem::Primary)
1142 Иначе
1144   Если (IOnlineSubsystem* Oss = GetSocialOss(ESocialSubsystem::Primary))
1146     Объявляет — IOnlinePresencePtr Presence = Oss->GetPresenceInterface();
1147     Объявляет — FUniqueNetIdRepl LocalUserId = LocalUser ? LocalUser->GetUserId(ESocialSubsystem::Primary) : nullptr;
1148     Если (Presence && LocalUserId.IsValid())
1150       Объявляет — const FUniqueNetIdSet PreviouslyUpdatedNetIds = MoveTemp(NonReadPresencesReceivedV1);
1151       Вызывает NonReadPresencesReceivedV1.Empty()
1152       Перебор — for (const FUniqueNetIdRef& TargetNetId : PreviouslyUpdatedNetIds)
1154         Объявляет — TSharedPtr<FOnlineUserPresence> UserPresence;
1155         Объявляет — EOnlineCachedResult::Type Result = Presence->GetCachedPresenceForApp(*LocalUserId, *TargetNetId, Oss->GetAppId(), UserPresence);
1156         Если (UserPresence)
1158           Вызывает HandlePresenceReceived(*TargetNetId, UserPresence.ToSharedRef(), ESocialSubsystem::Primary)
```

<a id="sym-543113"></a>

## USocialToolkit::HandleQueryPrimaryUserIdMappingComplete

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1166 · function

```
void USocialToolkit::HandleQueryPrimaryUserIdMappingComplete(bool bWasSuccessful,const FUniqueNetId & RequestingUserId,const FString & DisplayName,const FUniqueNetId & IdentifiedUserId,const FString & Error)
```

AST · строки 1166–1195

```
1168 Если (!IdentifiedUserId.IsValid())
1170   Вызывает OnSendFriendInviteComplete(IdentifiedUserId, DisplayName, false, FriendInviteFailureReason::InviteFailReason_NotFound)
1172 Иначе
1172   Если (RequestingUserId == IdentifiedUserId)
1174     Вызывает OnSendFriendInviteComplete(IdentifiedUserId, DisplayName, false, FriendInviteFailureReason::InviteFailReason_AddingSelfFail)
1176   Иначе
1178     Вызывает QueueUserDependentActionInternal(IdentifiedUserId.AsShared(), ESocialSubsystem::Primary, [this, DisplayName] (USocialUser& SocialUser) { if (SocialUser.IsBlocked()) { OnSendFriendInviteComplete(*SocialUser.GetUserId(ESocialSubsystem::Primary), DisplayName, false, FriendInviteFailureReason::InviteFailReason_AddingBlockedFail); } else if (SocialUser.IsFriend(ESocialSubsystem::Primary)) { OnSendFriendInviteComplete(*SocialUser.GetUserId(ESocialSubsystem::Primary), DisplayName, false, FriendInviteFailureReason::InviteFailReason_AlreadyFriends); } else { TrySendFriendInvite(SocialUser, ESocialSubsystem::Primary); } })
```

<a id="sym-543114"></a>

## USocialToolkit::HandleQueryPrimaryUserIdMappingComplete::__anon1c74eae70902

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1180 · function

```
USocialToolkit::HandleQueryPrimaryUserIdMappingComplete::__anon1c74eae70902(USocialUser& SocialUser)
```

Лямбда AST · строки 1180–1193

```
1179 Захват лямбды — [this, DisplayName]
1181 Если (SocialUser.IsBlocked())
1183   Вызывает OnSendFriendInviteComplete(*SocialUser.GetUserId(ESocialSubsystem::Primary), DisplayName, false, FriendInviteFailureReason::InviteFailReason_AddingBlockedFail)
1185 Иначе
1185   Если (SocialUser.IsFriend(ESocialSubsystem::Primary))
1187     Вызывает OnSendFriendInviteComplete(*SocialUser.GetUserId(ESocialSubsystem::Primary), DisplayName, false, FriendInviteFailureReason::InviteFailReason_AlreadyFriends)
1189   Иначе
1191     Вызывает TrySendFriendInvite(SocialUser, ESocialSubsystem::Primary)
```

<a id="sym-543115"></a>

## USocialToolkit::HandleFriendInviteReceived

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1197 · function

```
void USocialToolkit::HandleFriendInviteReceived(const FUniqueNetId & LocalUserId,const FUniqueNetId & SenderId,ESocialSubsystem SubsystemType)
```

AST · строки 1197–1216

```
1199 Если (LocalUserId == *GetLocalUserNetId(SubsystemType))
1201   Вызывает QueueUserDependentActionInternal(SenderId.AsShared(), SubsystemType, [this, SubsystemType] (USocialUser& SocialUser) { //@todo DanH: This event should send the name of the list the accepting friend is on, shouldn't it? IOnlineFriendsPtr FriendsInterface = Online::GetFriendsInterfaceChecked(GetWorld(), USocialManager::GetSocialOssName(SubsystemType)); if (TSharedPtr<FOnlineFriend> OssFriend = FriendsInterface->GetFriend(GetLocalUserNum(), *SocialUser.GetUserId(SubsystemType), FriendListToQuery)) { SocialUser.EstablishOssInfo(OssFriend.ToSharedRef(), SubsystemType); if (ensure(SocialUser.GetFriendInviteStatus(SubsystemType) == EInviteStatus::PendingInbound)) { OnFriendInviteReceived().Broadcast(SocialUser, SubsystemType); } } })
```

<a id="sym-543116"></a>

## USocialToolkit::HandleFriendInviteReceived::__anon1c74eae70a02

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1203 · function

```
USocialToolkit::HandleFriendInviteReceived::__anon1c74eae70a02(USocialUser& SocialUser)
```

Лямбда AST · строки 1203–1214

```
1202 Захват лямбды — [this, SubsystemType]
1205 Объявляет — IOnlineFriendsPtr FriendsInterface = Online::GetFriendsInterfaceChecked(GetWorld(), USocialManager::GetSocialOssName(SubsystemType));
1206 Если (TSharedPtr<FOnlineFriend> OssFriend = FriendsInterface->GetFriend(GetLocalUserNum(), *SocialUser.GetUserId(SubsystemType), FriendListToQuery))
1208   Вызывает SocialUser.EstablishOssInfo(OssFriend.ToSharedRef(), SubsystemType)
1209   Если (ensure(SocialUser.GetFriendInviteStatus(SubsystemType) == EInviteStatus::PendingInbound))
1211     Вызывает OnFriendInviteReceived().Broadcast(SocialUser, SubsystemType)
```

<a id="sym-543117"></a>

## USocialToolkit::HandleFriendInviteAccepted

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1218 · function

```
void USocialToolkit::HandleFriendInviteAccepted(const FUniqueNetId & LocalUserId,const FUniqueNetId & FriendId,ESocialSubsystem SubsystemType)
```

AST · строки 1218–1237

```
1220 Если (LocalUserId == *GetLocalUserNetId(SubsystemType))
1222   Вызывает QueueUserDependentActionInternal(FriendId.AsShared(), SubsystemType, [this, SubsystemType] (USocialUser& SocialUser) { //@todo DanH: This event should send the name of the list the accepting friend is on, shouldn't it? IOnlineFriendsPtr FriendsInterface = Online::GetFriendsInterfaceChecked(GetWorld(), USocialManager::GetSocialOssName(SubsystemType)); if (TSharedPtr<FOnlineFriend> OssFriend = FriendsInterface->GetFriend(GetLocalUserNum(), *SocialUser.GetUserId(SubsystemType), FriendListToQuery)) { SocialUser.EstablishOssInfo(OssFriend.ToSharedRef(), SubsystemType); if (SocialUser.IsFriend(SubsystemType)) { OnFriendshipEstablished().Broadcast(SocialUser, SubsystemType, true); } } })
```

<a id="sym-543118"></a>

## USocialToolkit::HandleFriendInviteAccepted::__anon1c74eae70b02

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1224 · function

```
USocialToolkit::HandleFriendInviteAccepted::__anon1c74eae70b02(USocialUser& SocialUser)
```

Лямбда AST · строки 1224–1235

```
1223 Захват лямбды — [this, SubsystemType]
1226 Объявляет — IOnlineFriendsPtr FriendsInterface = Online::GetFriendsInterfaceChecked(GetWorld(), USocialManager::GetSocialOssName(SubsystemType));
1227 Если (TSharedPtr<FOnlineFriend> OssFriend = FriendsInterface->GetFriend(GetLocalUserNum(), *SocialUser.GetUserId(SubsystemType), FriendListToQuery))
1229   Вызывает SocialUser.EstablishOssInfo(OssFriend.ToSharedRef(), SubsystemType)
1230   Если (SocialUser.IsFriend(SubsystemType))
1232     Вызывает OnFriendshipEstablished().Broadcast(SocialUser, SubsystemType, true)
```

<a id="sym-543119"></a>

## USocialToolkit::HandleFriendInviteRejected

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1239 · function

```
void USocialToolkit::HandleFriendInviteRejected(const FUniqueNetId & LocalUserId,const FUniqueNetId & FriendId,ESocialSubsystem SubsystemType)
```

AST · строки 1239–1248

```
1241 Если (LocalUserId == *GetLocalUserNetId(SubsystemType))
1243   Если (USocialUser* InvitedUser = FindUser(FriendId.AsShared()))
1245     Вызывает InvitedUser->NotifyFriendInviteRemoved(SubsystemType)
```

<a id="sym-543120"></a>

## USocialToolkit::HandleSendFriendInviteComplete

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1250 · function

```
void USocialToolkit::HandleSendFriendInviteComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & InvitedUserId,const FString & ListName,const FString & ErrorStr,ESocialSubsystem SubsystemType,FString DisplayName)
```

AST · строки 1250–1269

```
1252 Если (bWasSuccessful)
1254   Вызывает QueueUserDependentActionInternal(InvitedUserId.AsShared(), SubsystemType, [this, SubsystemType, ListName, LocalUserNum] (USocialUser& SocialUser) { IOnlineFriendsPtr FriendsInterface = Online::GetFriendsInterfaceChecked(GetWorld(), USocialManager::GetSocialOssName(SubsystemType)); if (TSharedPtr<FOnlineFriend> OssFriend = FriendsInterface->GetFriend(LocalUserNum, *SocialUser.GetUserId(SubsystemType), ListName)) { SocialUser.EstablishOssInfo(OssFriend.ToSharedRef(), SubsystemType); if (SocialUser.GetFriendInviteStatus(SubsystemType) == EInviteStatus::PendingOutbound) { OnFriendInviteSent().Broadcast(SocialUser, SubsystemType); } } })
1268 Вызывает OnSendFriendInviteComplete(InvitedUserId, DisplayName, bWasSuccessful, ErrorStr)
```

<a id="sym-543121"></a>

## USocialToolkit::HandleSendFriendInviteComplete::__anon1c74eae70c02

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1256 · function

```
USocialToolkit::HandleSendFriendInviteComplete::__anon1c74eae70c02(USocialUser& SocialUser)
```

Лямбда AST · строки 1256–1266

```
1255 Захват лямбды — [this, SubsystemType, ListName, LocalUserNum]
1257 Объявляет — IOnlineFriendsPtr FriendsInterface = Online::GetFriendsInterfaceChecked(GetWorld(), USocialManager::GetSocialOssName(SubsystemType));
1258 Если (TSharedPtr<FOnlineFriend> OssFriend = FriendsInterface->GetFriend(LocalUserNum, *SocialUser.GetUserId(SubsystemType), ListName))
1260   Вызывает SocialUser.EstablishOssInfo(OssFriend.ToSharedRef(), SubsystemType)
1261   Если (SocialUser.GetFriendInviteStatus(SubsystemType) == EInviteStatus::PendingOutbound)
1263     Вызывает OnFriendInviteSent().Broadcast(SocialUser, SubsystemType)
```

<a id="sym-543122"></a>

## USocialToolkit::HandleFriendRemoved

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1271 · function

```
void USocialToolkit::HandleFriendRemoved(const FUniqueNetId & LocalUserId,const FUniqueNetId & FriendId,ESocialSubsystem SubsystemType)
```

AST · строки 1271–1281

```
1273 Если (LocalUserId == *GetLocalUserNetId(SubsystemType))
1275   Объявляет — USocialUser* FormerFriend = FindUser(FriendId.AsShared());
1276   Если (ensure(FormerFriend))
1278     Вызывает FormerFriend->NotifyUserUnfriended(SubsystemType)
```

<a id="sym-543123"></a>

## USocialToolkit::HandleFriendsChanged

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1282 · function

```
void USocialToolkit::HandleFriendsChanged(ESocialSubsystem SubsystemType)
```

AST · строки 1282–1290

```
1284 Вызывает UE_LOGF(LogParty, Log, "SocialToolkit [%d] quietly refreshing Friend list due to an external requery of the friends list.", GetLocalUserNum())
1286 Объявляет — TArray<TSharedRef<FOnlineFriend>> FriendsList;
1287 Объявляет — IOnlineFriendsPtr FriendsInterface = Online::GetFriendsInterfaceChecked(GetWorld(), USocialManager::GetSocialOssName(SubsystemType));
1288 Вызывает FriendsInterface->GetFriendsList(GetLocalUserNum(), FriendListToQuery, FriendsList)
1289 Вызывает ProcessUserList(FriendsList, SubsystemType, OnFriendshipEstablished())
```

<a id="sym-543124"></a>

## USocialToolkit::HandleDeleteFriendComplete

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1291 · function

```
void USocialToolkit::HandleDeleteFriendComplete(int32 InLocalUserNum,bool bWasSuccessful,const FUniqueNetId & DeletedFriendId,const FString & ListName,const FString & ErrorStr,ESocialSubsystem SubsystemType)
```

AST · строки 1291–1303

```
1293 Если (bWasSuccessful && InLocalUserNum == GetLocalUserNum())
1295   Объявляет — USocialUser* FormerFriend = FindUser(DeletedFriendId.AsShared());
1296   Если (ensure(FormerFriend))
1298     Вызывает FormerFriend->NotifyUserUnfriended(SubsystemType)
1302 Вызывает OnDeleteFriendComplete(InLocalUserNum, bWasSuccessful, DeletedFriendId, ListName, ErrorStr, SubsystemType)
```

<a id="sym-543125"></a>

## USocialToolkit::HandleAcceptFriendInviteComplete

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1305 · function

```
void USocialToolkit::HandleAcceptFriendInviteComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & InviterUserId,const FString & ListName,const FString & ErrorStr)
```

Передаёт управление OnAcceptFriendInviteComplete с аргументами InviterUserId, bWasSuccessful, ErrorStr. Сам вызов записан как отдельная инструкция.

AST · строки 1305–1308

```
1307 Вызывает OnAcceptFriendInviteComplete(InviterUserId, bWasSuccessful, ErrorStr)
```

<a id="sym-543126"></a>

## USocialToolkit::IsInviteAllowedFromUser

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1310 · function

```
const bool USocialToolkit::IsInviteAllowedFromUser(const USocialUser & User,const TSharedRef<const IOnlinePartyJoinInfo> & InvitePtr) const
```

Возвращает результат User.IsFriend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1310–1313

```
1312 Возвращает User.IsFriend()
```

<a id="sym-543127"></a>

## USocialToolkit::HandlePartyInviteReceived

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1315 · function

```
void USocialToolkit::HandlePartyInviteReceived(const FUniqueNetId & LocalUserId,const IOnlinePartyJoinInfo & Invite)
```

AST · строки 1315–1353

```
1317 Если (LocalUserId == GetLocalUserNetId(ESocialSubsystem::Primary))
1319   Вызывает PartyInvitations.Add(Invite.AsShared())
1322   Вызывает QueueUserDependentActionInternal(Invite.GetSourceUserId(), ESocialSubsystem::Primary, [this, Invite = Invite.AsShared()] (USocialUser& User) { if (IsInviteAllowedFromUser(User, Invite)) { #if PARTY_PLATFORM_INVITE_PERMISSIONS CanReceiveInviteFrom(User, Invite, [this, Invite, UserId = User.GetUserId(ESocialSubsystem::Primary)](const bool bResult) { // Check whether the invitation was removed while the async check was completing. if (PartyInvitations.Find(Invite) == nullptr) { UE_LOGF(LogParty, Log, "USocialToolkit::HandlePartyInviteReceived Invitation is no longer valid. LocalUser=[%ls] Inviter=[%ls]", *GetLocalUserNetId(ESocialSubsystem::Primary).ToDebugString(), *UserId.ToDebugString()); return; } UE_LOGF(LogParty, Log, "USocialToolkit::HandlePartyInviteReceived LocalUser=[%ls] Inviter=[%ls] CanReceiveInviteFrom=[%ls]", *GetLocalUserNetId(ESocialSubsystem::Primary).ToDebugString(), *UserId.ToDebugString(), *LexToString(bResult)); USocialUser* User = FindUser(UserId); if (bResult && User) { User->HandlePartyInviteReceived(*Invite); } }); #else User.HandlePartyInviteReceived(*Invite); #endif } })
```

<a id="sym-543128"></a>

## USocialToolkit::HandlePartyInviteReceived::__anon1c74eae70d02

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1324 · function

```
USocialToolkit::HandlePartyInviteReceived::__anon1c74eae70d02(USocialUser& User)
```

Лямбда AST · строки 1324–1351

```
1323 Захват лямбды — [this, Invite = Invite.AsShared()]
1325 Если (IsInviteAllowedFromUser(User, Invite))
1327   Ветка препроцессора — #if PARTY_PLATFORM_INVITE_PERMISSIONS
1328     Вызывает CanReceiveInviteFrom(User, Invite, [this, Invite, UserId = User.GetUserId(ESocialSubsystem::Primary)](const bool bResult) { // Check whether the invitation was removed while the async check was completing. if (PartyInvitations.Find(Invite) == nullptr) { UE_LOGF(LogParty, Log, "USocialToolkit::HandlePartyInviteReceived Invitation is no longer valid. LocalUser=[%ls] Inviter=[%ls]", *GetLocalUserNetId(ESocialSubsystem::Primary).ToDebugString(), *UserId.ToDebugString()); return; } UE_LOGF(LogParty, Log, "USocialToolkit::HandlePartyInviteReceived LocalUser=[%ls] Inviter=[%ls] CanReceiveInviteFrom=[%ls]", *GetLocalUserNetId(ESocialSubsystem::Primary).ToDebugString(), *UserId.ToDebugString(), *LexToString(bResult)); USocialUser* User = FindUser(UserId); if (bResult && User) { User->HandlePartyInviteReceived(*Invite); } })
1347     Ветка препроцессора — #else
1348       Вызывает User.HandlePartyInviteReceived(*Invite)
```

<a id="sym-543129"></a>

## USocialToolkit::HandlePartyInviteReceived::__anon1c74eae70d02::__anon1c74eae70e02

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1329 · function

```
USocialToolkit::HandlePartyInviteReceived::__anon1c74eae70d02::__anon1c74eae70e02(const bool bResult)
```

Лямбда AST · строки 1329–1346

```
1328 Захват лямбды — [this, Invite, UserId = User.GetUserId(ESocialSubsystem::Primary)]
1331 Если (PartyInvitations.Find(Invite) == nullptr)
1333   Вызывает UE_LOGF(LogParty, Log, "USocialToolkit::HandlePartyInviteReceived Invitation is no longer valid. LocalUser=[%ls] Inviter=[%ls]", *GetLocalUserNetId(ESocialSubsystem::Primary).ToDebugString(), *UserId.ToDebugString())
1335   Завершает вызов без значения
1338 Вызывает UE_LOGF(LogParty, Log, "USocialToolkit::HandlePartyInviteReceived LocalUser=[%ls] Inviter=[%ls] CanReceiveInviteFrom=[%ls]", *GetLocalUserNetId(ESocialSubsystem::Primary).ToDebugString(), *UserId.ToDebugString(), *LexToString(bResult))
1341 Объявляет — USocialUser* User = FindUser(UserId);
1342 Если (bResult && User)
1344   Вызывает User->HandlePartyInviteReceived(*Invite)
```

<a id="sym-543130"></a>

## USocialToolkit::HandlePartyInviteRemoved

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1355 · function

```
void USocialToolkit::HandlePartyInviteRemoved(const FUniqueNetId & LocalUserId,const IOnlinePartyJoinInfo & Invite,EPartyInvitationRemovedReason Reason)
```

AST · строки 1355–1366

```
1357 Если (LocalUserId == GetLocalUserNetId(ESocialSubsystem::Primary))
1359   Вызывает PartyInvitations.Remove(Invite.AsShared())
1361   Если (USocialUser* User = FindUser(Invite.GetSourceUserId()))
1363     Вызывает User->HandlePartyInviteRemoved(Invite, Reason)
```

<a id="sym-543131"></a>

## USocialToolkit::HandlePartyDataReceived

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1368 · function

```
void USocialToolkit::HandlePartyDataReceived(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FName & Namespace,const FOnlinePartyData & PartyData)
```

AST · строки 1368–1400

```
1370 Если (bQueryRecentPlayersAfterPartyUpdates)
1372   Если (LocalUserId == GetLocalUserNetId(ESocialSubsystem::Primary))
1374     Объявляет — bool RecentPlayerListRequiresUpdate = false;
1375     Если (const USocialParty* SocialParty = GetSocialManager().GetParty(PartyId))
1377       Перебор — for (const UPartyMember* Member : SocialParty->GetPartyMembers())
1379         Объявляет — const USocialUser& SocialUser = Member->GetSocialUser();
1380         Объявляет — const FUniqueNetIdRepl SocialUserId = SocialUser.GetUserId(ESocialSubsystem::Primary);
1381         Если (!SocialUserId.IsValid() || *SocialUserId == LocalUserId)
1383           Переходит к следующей итерации — continue;
1385         Если (!SocialUser.IsFriend() && !SocialUser.IsRecentPlayer())
1387           Записывает в RecentPlayerListRequiresUpdate значение true
1388           Выходит из ближайшего цикла или switch — break;
1393     Если (RecentPlayerListRequiresUpdate)
1396       Вызывает QueryRecentPlayers()
```

<a id="sym-543132"></a>

## USocialToolkit::HandleBlockPlayerComplete

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1402 · function

```
void USocialToolkit::HandleBlockPlayerComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & BlockedPlayerId,const FString & ListName,const FString & ErrorStr,ESocialSubsystem SubsystemType)
```

AST · строки 1402–1432

```
1404 Если (bWasSuccessful && LocalUserNum == GetLocalUserNum())
1406   Вызывает QueueUserDependentActionInternal(BlockedPlayerId.AsShared(), SubsystemType, [this, SubsystemType] (USocialUser& User) { // Quite frustrating that the event doesn't sent the FOnlineBlockedPlayer in the first place or provide a direct getter on the interface... TArray<TSharedRef<FOnlineBlockedPlayer>> AllBlockedPlayers; IOnlineFriendsPtr FriendsInterface = Online::GetFriendsInterfaceChecked(GetWorld(), USocialManager::GetSocialOssName(SubsystemType)); if (FriendsInterface->GetBlockedPlayers(*GetLocalUserNetId(SubsystemType), AllBlockedPlayers)) { FUniqueNetIdRepl BlockedUserId = User.GetUserId(SubsystemType); const TSharedRef<FOnlineBlockedPlayer>* BlockedPlayerInfoPtr = AllBlockedPlayers.FindByPredicate( [&BlockedUserId] (TSharedRef<FOnlineBlockedPlayer> BlockedPlayerInfo) { return *BlockedPlayerInfo->GetUserId() == *BlockedUserId; }); if (BlockedPlayerInfoPtr) { UE_LOGF(LogParty, Log, "%ls Block player %ls complete, Establishing Oss info...", ANSI_TO_TCHAR(__FUNCTION__), *BlockedUserId.ToDebugString()); User.EstablishOssInfo(*BlockedPlayerInfoPtr, SubsystemType); OnUserBlocked().Broadcast(User, SubsystemType, true); } } })
1431 Вызывает OnBlockPlayerComplete(LocalUserNum, bWasSuccessful, BlockedPlayerId, ListName, ErrorStr, SubsystemType)
```

<a id="sym-543133"></a>

## USocialToolkit::HandleBlockPlayerComplete::__anon1c74eae70f02

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1408 · function

```
USocialToolkit::HandleBlockPlayerComplete::__anon1c74eae70f02(USocialUser& User)
```

Лямбда AST · строки 1408–1428

```
1407 Захват лямбды — [this, SubsystemType]
1410 Объявляет — TArray<TSharedRef<FOnlineBlockedPlayer>> AllBlockedPlayers;
1411 Объявляет — IOnlineFriendsPtr FriendsInterface = Online::GetFriendsInterfaceChecked(GetWorld(), USocialManager::GetSocialOssName(SubsystemType));
1412 Если (FriendsInterface->GetBlockedPlayers(*GetLocalUserNetId(SubsystemType), AllBlockedPlayers))
1414   Объявляет — FUniqueNetIdRepl BlockedUserId = User.GetUserId(SubsystemType);
1415   Объявляет — const TSharedRef<FOnlineBlockedPlayer>* BlockedPlayerInfoPtr = AllBlockedPlayers.FindByPredicate( [&BlockedUserId] (TSharedRef<FOnlineBlockedPlayer> BlockedPlayerInfo) { return *BlockedPlayerInfo->GetUserId() == *BlockedUserId; });
1421   Если (BlockedPlayerInfoPtr)
1423     Вызывает UE_LOGF(LogParty, Log, "%ls Block player %ls complete, Establishing Oss info...", ANSI_TO_TCHAR(__FUNCTION__), *BlockedUserId.ToDebugString())
1424     Вызывает User.EstablishOssInfo(*BlockedPlayerInfoPtr, SubsystemType)
1425     Вызывает OnUserBlocked().Broadcast(User, SubsystemType, true)
```

<a id="sym-543134"></a>

## USocialToolkit::HandleBlockPlayerComplete::__anon1c74eae70f02::__anon1c74eae71002

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1417 · function

```
USocialToolkit::HandleBlockPlayerComplete::__anon1c74eae70f02::__anon1c74eae71002(TSharedRef<FOnlineBlockedPlayer> BlockedPlayerInfo)
```

Лямбда AST · строки 1417–1419

```
1416 Захват лямбды — [&BlockedUserId]
1418 Возвращает *BlockedPlayerInfo->GetUserId() == *BlockedUserId
```

<a id="sym-543135"></a>

## USocialToolkit::HandleUnblockPlayerComplete

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1434 · function

```
void USocialToolkit::HandleUnblockPlayerComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UnblockedPlayerId,const FString & ListName,const FString & ErrorStr,ESocialSubsystem SubsystemType)
```

AST · строки 1434–1446

```
1436 Если (bWasSuccessful && LocalUserNum == GetLocalUserNum())
1438   Объявляет — USocialUser* UnblockedUser = FindUser(UnblockedPlayerId.AsShared());
1439   Если (ensure(UnblockedUser))
1441     Вызывает UnblockedUser->NotifyUserUnblocked(SubsystemType)
1445 Вызывает OnUnblockPlayerComplete(LocalUserNum, bWasSuccessful, UnblockedPlayerId, ListName, ErrorStr, SubsystemType)
```

<a id="sym-543136"></a>

## USocialToolkit::HandleBlockListChanged

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1448 · function

```
void USocialToolkit::HandleBlockListChanged(int32 LocalUserNum,const FString & ListName,ESocialSubsystem SubsystemType)
```

AST · строки 1448–1460

```
1450 Если (LocalUserNum == GetLocalUserNum())
1452   Вызывает UE_LOGF(LogParty, Log, "SocialToolkit [%d] Subsystem=[%ls] Blocklist changed", GetLocalUserNum(), ToString(SubsystemType))
1454   Объявляет — TArray<TSharedRef<FOnlineBlockedPlayer>> BlockedPlayers;
1455   Объявляет — IOnlineFriendsPtr FriendsInterface = Online::GetFriendsInterfaceChecked(GetWorld(), USocialManager::GetSocialOssName(SubsystemType));
1456   Вызывает FriendsInterface->GetBlockedPlayers(*GetLocalUserNetId(SubsystemType), BlockedPlayers)
1458   Вызывает ProcessOSSBlockedPlayers(SubsystemType, BlockedPlayers)
```

<a id="sym-543137"></a>

## USocialToolkit::ProcessOSSBlockedPlayers

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1462 · function

```
void USocialToolkit::ProcessOSSBlockedPlayers(ESocialSubsystem SubsystemType,const TArray<TSharedRef<FOnlineBlockedPlayer>> & InBlockedPlayers)
```

AST · строки 1462–1490

```
1464 Объявляет — TSet<FUniqueNetIdRepl> InBlockedPlayerNetIds;
1465 Вызывает Algo::Transform(InBlockedPlayers, InBlockedPlayerNetIds, [](const TSharedRef<FOnlineBlockedPlayer>& BlockedPlayer) { return BlockedPlayer->GetUserId(); })
1467 Объявляет — TSet<FUniqueNetIdRepl>& CurrentBlockedUserNetIds = BlockedUsers.FindOrAdd(SubsystemType);
1468 Объявляет — TSet<FUniqueNetIdRepl> UnblockedNetIds = CurrentBlockedUserNetIds.Difference(InBlockedPlayerNetIds);
1470 Вызывает UE_LOGF(LogParty, Log, "SocialToolkit [%d] Subsystem=[%ls] BlockedPlayers=[%ls] UnblockedPlayers=[%ls]", GetLocalUserNum(), LexToString(SubsystemType), *FString::JoinBy(InBlockedPlayerNetIds, TEXT(","), &FUniqueNetIdRepl::ToDebugString), *FString::JoinBy(UnblockedNetIds, TEXT(","), &FUniqueNetIdRepl::ToDebugString))
1476 Записывает в CurrentBlockedUserNetIds значение MoveTemp(InBlockedPlayerNetIds)
1478 Перебор — for (const FUniqueNetIdRepl& UnblockedNetId : UnblockedNetIds)
1480   Если (TWeakObjectPtr<USocialUser>* WeakUnblockedUser = UsersBySubsystemIds.Find(UnblockedNetId))
1482     Если (USocialUser* UnblockedUser = WeakUnblockedUser->Get())
1484       Вызывает UnblockedUser->NotifyUserUnblocked(SubsystemType)
1489 Вызывает ProcessUserList(InBlockedPlayers, SubsystemType, OnUserBlocked())
```

<a id="sym-543138"></a>

## USocialToolkit::ProcessOSSBlockedPlayers::__anon1c74eae71102

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1465 · function

```
USocialToolkit::ProcessOSSBlockedPlayers::__anon1c74eae71102(const TSharedRef<FOnlineBlockedPlayer>& BlockedPlayer)
```

Лямбда AST · строки 1465–1465

```
1465 Захват лямбды — []
1465 Возвращает BlockedPlayer->GetUserId()
```

<a id="sym-543139"></a>

## USocialToolkit::HandlePartyMemberExited

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1494 · function

```
void USocialToolkit::HandlePartyMemberExited(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & MemberId,const EMemberExitedReason Reason)
```

AST · строки 1494–1497

```
1495 Пустое тело функции.
```

<a id="sym-543140"></a>

## USocialToolkit::HandleGameDestroyed

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1499 · function

```
void USocialToolkit::HandleGameDestroyed(const FName SessionName,bool bWasSuccessful)
```

AST · строки 1499–1502

```
1500 Пустое тело функции.
```

<a id="sym-543141"></a>

## USocialToolkit::HandleUserInvalidated

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1504 · function

```
void USocialToolkit::HandleUserInvalidated(USocialUser & InvalidUser)
```

AST · строки 1504–1520

```
1506 Вызывает AllUsers.Remove(&InvalidUser)
1508 Если (bRemoveInvalidatedUserFromMaps)
1510   Перебор — for (const ESocialSubsystem& SocialSubsystemType : InvalidUser.GetRelevantSubsystems())
1512     Объявляет — FUniqueNetIdRepl SubsystemUserId = InvalidUser.GetUserId(SocialSubsystemType);
1513     Если (SubsystemUserId.IsValid())
1515       Вызывает UsersBySubsystemIds.Remove(SubsystemUserId)
1519 Вызывает OnSocialUserInvalidated().Broadcast(InvalidUser)
```

<a id="sym-543142"></a>

## USocialToolkit::HandleExistingPartyInvites

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1522 · function

```
void USocialToolkit::HandleExistingPartyInvites(ESocialSubsystem SubsystemType)
```

AST · строки 1522–1541

```
1524 Если (SubsystemType == ESocialSubsystem::Primary)
1526   Если (IOnlineSubsystem* Oss = GetSocialOss(SubsystemType))
1528     Объявляет — IOnlinePartyPtr PartyInterface = Oss->GetPartyInterface();
1529     Объявляет — FUniqueNetIdRepl LocalUserId = GetLocalUserNetId(SubsystemType);
1530     Если (PartyInterface.IsValid() && LocalUserId.IsValid())
1532       Объявляет — TArray<IOnlinePartyJoinInfoConstRef> PendingInvites;
1533       Вызывает PartyInterface->GetPendingInvites(*LocalUserId, PendingInvites)
1534       Перебор — for (const IOnlinePartyJoinInfoConstRef& PendingInvite : PendingInvites)
1536         Вызывает HandlePartyInviteReceived(*LocalUserId, *PendingInvite)
```

<a id="sym-543143"></a>

## USocialToolkit::HandlePartyRequestToJoinReceived

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1543 · function

```
void USocialToolkit::HandlePartyRequestToJoinReceived(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & RequesterId,const IOnlinePartyRequestToJoinInfo & Request)
```

AST · строки 1543–1563

```
1545 Если (LocalUserId == GetLocalUserNetId(ESocialSubsystem::Primary))
1547   Вызывает QueueUserDependentActionInternal(RequesterId.AsShared(), ESocialSubsystem::Primary, [this, RequestRef = Request.AsShared()](USocialUser& User) { // The requesting user won't know they're blocked, so we can't prevent their request from being sent. // Instead, ignore the request at the receiving end. if (!User.IsBlocked()) { User.HandleRequestToJoinReceived(*RequestRef); OnPartyRequestToJoinReceived().Broadcast(User, RequestRef); } else { UE_LOGF(LogParty, VeryVerbose, "%ls - Join request from blocked user [%ls] ignored", ANSI_TO_TCHAR(__FUNCTION__), *User.GetUserId(ESocialSubsystem::Primary).ToDebugString()); } })
```

<a id="sym-543144"></a>

## USocialToolkit::HandlePartyRequestToJoinReceived::__anon1c74eae71202

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1549 · function

```
USocialToolkit::HandlePartyRequestToJoinReceived::__anon1c74eae71202(USocialUser& User)
```

Лямбда AST · строки 1549–1561

```
1548 Захват лямбды — [this, RequestRef = Request.AsShared()]
1552 Если (!User.IsBlocked())
1554   Вызывает User.HandleRequestToJoinReceived(*RequestRef)
1555   Вызывает OnPartyRequestToJoinReceived().Broadcast(User, RequestRef)
1557 Иначе
1559   Вызывает UE_LOGF(LogParty, VeryVerbose, "%ls - Join request from blocked user [%ls] ignored", ANSI_TO_TCHAR(__FUNCTION__), *User.GetUserId(ESocialSubsystem::Primary).ToDebugString())
```

<a id="sym-543145"></a>

## USocialToolkit::HandlePartyRequestToJoinRemoved

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1565 · function

```
void USocialToolkit::HandlePartyRequestToJoinRemoved(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & RequesterId,const IOnlinePartyRequestToJoinInfo & Request,EPartyRequestToJoinRemovedReason Reason)
```

AST · строки 1565–1576

```
1567 Если (LocalUserId == GetLocalUserNetId(ESocialSubsystem::Primary))
1569   Вызывает QueueUserDependentActionInternal(RequesterId.AsShared(), ESocialSubsystem::Primary, [this, RequestRef = Request.AsShared(), Reason](USocialUser& User) { User.HandleRequestToJoinRemoved(*RequestRef, Reason); OnPartyRequestToJoinRemoved().Broadcast(User, RequestRef, Reason); })
```

<a id="sym-543146"></a>

## USocialToolkit::HandlePartyRequestToJoinRemoved::__anon1c74eae71302

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1571 · function

```
USocialToolkit::HandlePartyRequestToJoinRemoved::__anon1c74eae71302(USocialUser& User)
```

Лямбда AST · строки 1571–1574

```
1570 Захват лямбды — [this, RequestRef = Request.AsShared(), Reason]
1572 Вызывает User.HandleRequestToJoinRemoved(*RequestRef, Reason)
1573 Вызывает OnPartyRequestToJoinRemoved().Broadcast(User, RequestRef, Reason)
```

<a id="sym-543147"></a>

## USocialToolkit::Debug_OnStartRandomizeUserPresence

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1579 · function

```
void USocialToolkit::Debug_OnStartRandomizeUserPresence(uint8 NumRandomUser,float TickerTimer)
```

AST · строки 1579–1592

```
1581 Если (Debug_PresenceTickerHandle.IsValid())
1583   Вызывает FTSTicker::RemoveTicker(Debug_PresenceTickerHandle)
1584   Вызывает Debug_PresenceTickerHandle.Reset()
1587 Если (ensure(TickerTimer > 0.f))
1589   Записывает в bDebug_IsRandomlyChangingUserPresence значение true
1590   Записывает в Debug_PresenceTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateUObject(this, &USocialToolkit::Debug_HandleRandomizeUserPresenceTick, NumRandomUser), TickerTimer)
```

<a id="sym-543148"></a>

## USocialToolkit::Debug_OnStopRandomizeUserPresence

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1594 · function

```
void USocialToolkit::Debug_OnStopRandomizeUserPresence(bool bClearGeneratedPresence)
```

AST · строки 1594–1612

```
1596 Записывает в bDebug_IsRandomlyChangingUserPresence значение false
1597 Если (Debug_PresenceTickerHandle.IsValid())
1599   Вызывает FTSTicker::RemoveTicker(Debug_PresenceTickerHandle)
1600   Вызывает Debug_PresenceTickerHandle.Reset()
1603 Если (bClearGeneratedPresence)
1606   Перебор — for (USocialUser* User : AllUsers)
1608     Записывает в User->bDebug_IsPresenceArtificial значение false
1609     Вызывает User->NotifyPresenceChanged(ESocialSubsystem::Primary)
```

<a id="sym-543149"></a>

## USocialToolkit::Debug_HandleRandomizeUserPresenceTick

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1614 · function

```
bool USocialToolkit::Debug_HandleRandomizeUserPresenceTick(float DeltaTime,uint8 NumRandomUser)
```

AST · строки 1614–1619

```
1616 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_USocialToolkit_Debug_HandleRandomizeUserPresenceTick)
1617 Вызывает Debug_ChangeRandomUserPresence(NumRandomUser)
1618 Возвращает true
```

<a id="sym-543150"></a>

## USocialToolkit::Debug_ChangeRandomUserPresence

Plugins/Online/OnlineFramework/Source/Party/Private/SocialToolkit.cpp, строка 1621 · function

```
void USocialToolkit::Debug_ChangeRandomUserPresence(uint8 NumRandomUser)
```

AST · строки 1621–1636

```
1623 Объявляет — const TArray<USocialUser*> SocialUsers = GetAllUsers();
1624 Если (SocialUsers.Num() > 0)
1626   Цикл — for (int32 i = 0; i < NumRandomUser; i++)
1628     Объявляет — int32 UserIndex = FMath::RandRange(0, SocialUsers.Num() - 1);
1629     Если (USocialUser* SocialUser = SocialUsers[UserIndex])
1631       Вызывает SocialUser->Debug_RandomizePresence()
1632       Вызывает SocialUser->NotifyPresenceChanged(ESocialSubsystem::Primary)
```

<a id="sym-543151"></a>

## FUserPlatform::FUserPlatform

Plugins/Online/OnlineFramework/Source/Party/Private/SocialTypes.cpp, строка 17 · function

```
FUserPlatform::FUserPlatform()
```

AST · строки 17–20

```
18 Пустое тело функции.
```

<a id="sym-543152"></a>

## FUserPlatform::FUserPlatform

Plugins/Online/OnlineFramework/Source/Party/Private/SocialTypes.cpp, строка 22 · function

```
FUserPlatform::FUserPlatform(const FString & InPlatform)
```

AST · строки 22–35

```
24 Объявляет — const TArray<FSocialPlatformDescription>& SocialPlatformDescriptions = USocialSettings::GetSocialPlatformDescriptions();
25 Перебор — for (const FSocialPlatformDescription& Entry : SocialPlatformDescriptions)
27   Если (Entry.Name == InPlatform)
29     Записывает в PlatformDescription значение Entry
30     Выходит из ближайшего цикла или switch — break;
34 Вызывает ensureMsgf(IsValid(), TEXT("[FUserPlatform] PlatformStr [%s] is not valid."), *InPlatform)
```

<a id="sym-543153"></a>

## FUserPlatform::operator ==

Plugins/Online/OnlineFramework/Source/Party/Private/SocialTypes.cpp, строка 37 · function

```
bool FUserPlatform::operator ==(const FString & OtherStr) const
```

Результат определяет оператор == для левого операнда PlatformDescription.Name и правого операнда OtherStr.

AST · строки 37–40

```
39 Возвращает PlatformDescription.Name == OtherStr
```

<a id="sym-543154"></a>

## FUserPlatform::operator ==

Plugins/Online/OnlineFramework/Source/Party/Private/SocialTypes.cpp, строка 42 · function

```
bool FUserPlatform::operator ==(const FUserPlatform & Other) const
```

Результат определяет оператор == для левого операнда PlatformDescription.Name и правого операнда Other.PlatformDescription.Name.

AST · строки 42–45

```
44 Возвращает PlatformDescription.Name == Other.PlatformDescription.Name
```

<a id="sym-543155"></a>

## FUserPlatform::IsValid

Plugins/Online/OnlineFramework/Source/Party/Private/SocialTypes.cpp, строка 47 · function

```
bool FUserPlatform::IsValid() const
```

AST · строки 47–50

```
49 Возвращает !PlatformDescription.Name.IsEmpty()
```

<a id="sym-543156"></a>

## FUserPlatform::IsDesktop

Plugins/Online/OnlineFramework/Source/Party/Private/SocialTypes.cpp, строка 52 · function

```
bool FUserPlatform::IsDesktop() const
```

Результат определяет оператор == для левого операнда PlatformDescription.PlatformType и правого операнда PLATFORM_NAME_DESKTOP.

AST · строки 52–55

```
54 Возвращает PlatformDescription.PlatformType == PLATFORM_NAME_DESKTOP
```

<a id="sym-543157"></a>

## FUserPlatform::IsMobile

Plugins/Online/OnlineFramework/Source/Party/Private/SocialTypes.cpp, строка 57 · function

```
bool FUserPlatform::IsMobile() const
```

Результат определяет оператор == для левого операнда PlatformDescription.PlatformType и правого операнда PLATFORM_NAME_MOBILE.

AST · строки 57–60

```
59 Возвращает PlatformDescription.PlatformType == PLATFORM_NAME_MOBILE
```

<a id="sym-543158"></a>

## FUserPlatform::IsConsole

Plugins/Online/OnlineFramework/Source/Party/Private/SocialTypes.cpp, строка 62 · function

```
bool FUserPlatform::IsConsole() const
```

Результат определяет оператор == для левого операнда PlatformDescription.PlatformType и правого операнда PLATFORM_NAME_CONSOLE.

AST · строки 62–65

```
64 Возвращает PlatformDescription.PlatformType == PLATFORM_NAME_CONSOLE
```

<a id="sym-543159"></a>

## FUserPlatform::IsCrossplayWith

Plugins/Online/OnlineFramework/Source/Party/Private/SocialTypes.cpp, строка 67 · function

```
bool FUserPlatform::IsCrossplayWith(const FUserPlatform & OtherPlatform) const
```

Результат определяет оператор != для левого операнда PlatformDescription.CrossplayPool и правого операнда OtherPlatform.PlatformDescription.CrossplayPool.

AST · строки 67–70

```
69 Возвращает PlatformDescription.CrossplayPool != OtherPlatform.PlatformDescription.CrossplayPool
```

<a id="sym-543160"></a>

## FUserPlatform::IsCrossplayWith

Plugins/Online/OnlineFramework/Source/Party/Private/SocialTypes.cpp, строка 72 · function

```
bool FUserPlatform::IsCrossplayWith(const FString & OtherPlatformStr) const
```

AST · строки 72–75

```
74 Возвращает IsCrossplayWith(FUserPlatform(OtherPlatformStr))
```

<a id="sym-543161"></a>

## FUserPlatform::IsCrossplayWithLocalPlatform

Plugins/Online/OnlineFramework/Source/Party/Private/SocialTypes.cpp, строка 77 · function

```
bool FUserPlatform::IsCrossplayWithLocalPlatform() const
```

AST · строки 77–80

```
79 Возвращает IsCrossplayWith(IOnlineSubsystem::GetLocalPlatformName())
```

<a id="sym-543162"></a>

## FSocialActionTimeTracker::BeginStep

Plugins/Online/OnlineFramework/Source/Party/Private/SocialTypes.cpp, строка 86 · function

```
void FSocialActionTimeTracker::BeginStep(FName StepName)
```

AST · строки 86–92

```
88 Вызывает UE_LOGF(LogParty, VeryVerbose, "Beginning social action step [%ls]", *StepName.ToString())
90 Объявляет — FSocialActionStep& NewStep = ActionSteps[ActionSteps.Add(FSocialActionStep())];
91 Записывает в NewStep.StepName значение StepName
```

<a id="sym-543163"></a>

## FSocialActionTimeTracker::CompleteStep

Plugins/Online/OnlineFramework/Source/Party/Private/SocialTypes.cpp, строка 94 · function

```
void FSocialActionTimeTracker::CompleteStep(FName StepName)
```

AST · строки 94–103

```
97 Если (FSocialActionStep* Step = ActionSteps.FindByKey(StepName))
99   Записывает в Step->EndTime значение FPlatformTime::Seconds()
101   Вызывает UE_LOGF(LogParty, VeryVerbose, "Finished social action step [%ls] in %.2fs", *StepName.ToString(), Step->GetDurationMs())
```

<a id="sym-543164"></a>

## FSocialActionTimeTracker::GetActionStartTime

Plugins/Online/OnlineFramework/Source/Party/Private/SocialTypes.cpp, строка 105 · function

```
double FSocialActionTimeTracker::GetActionStartTime() const
```

AST · строки 105–108

```
107 Возвращает ActionSteps.Num() > 0 ? ActionSteps[0].StartTime : 0.0
```

<a id="sym-543165"></a>

## FSocialActionTimeTracker::GetTotalDurationMs

Plugins/Online/OnlineFramework/Source/Party/Private/SocialTypes.cpp, строка 110 · function

```
double FSocialActionTimeTracker::GetTotalDurationMs() const
```

AST · строки 110–118

```
112 Объявляет — double TotalDuration = 0.0;
113 Перебор — for (const FSocialActionStep& Step : ActionSteps)
115   Обновляет TotalDuration операцией += с Step.GetDurationMs()
117 Возвращает TotalDuration
```

<a id="sym-543166"></a>

## FSocialActionTimeTracker::GetCurrentStepName

Plugins/Online/OnlineFramework/Source/Party/Private/SocialTypes.cpp, строка 120 · function

```
FName FSocialActionTimeTracker::GetCurrentStepName() const
```

AST · строки 120–123

```
122 Возвращает ActionSteps.Num() > 0 ? ActionSteps.Last().StepName : NAME_None
```

<a id="sym-543167"></a>

## FSocialActionTimeTracker::GetStepDurationMs

Plugins/Online/OnlineFramework/Source/Party/Private/SocialTypes.cpp, строка 125 · function

```
double FSocialActionTimeTracker::GetStepDurationMs(FName StepName) const
```

AST · строки 125–132

```
127 Если (const FSocialActionStep* Step = ActionSteps.FindByKey(StepName))
129   Возвращает Step->GetDurationMs()
131 Возвращает 0.0
```

<a id="sym-543168"></a>

## FSocialActionTimeTracker::FSocialActionStep::GetDurationMs

Plugins/Online/OnlineFramework/Source/Party/Private/SocialTypes.cpp, строка 134 · function

```
double FSocialActionTimeTracker::FSocialActionStep::GetDurationMs() const
```

Границы Ctags · строки 134–138

```
136 Объявляет — double TotalSeconds = (EndTime != 0.0 ? EndTime : FPlatformTime::Seconds()) - StartTime;
137 Возвращает TotalSeconds * 1000.0
```

<a id="sym-543169"></a>

## USocialUser::FDebugInitializer::FDebugInitializer

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 30 · function

```
USocialUser::FDebugInitializer::FDebugInitializer(USocialUser & InParent)
```

AST · строки 30–33

```
31 Инициализирует — : Parent(InParent)
32 Пустое тело функции.
```

<a id="sym-543170"></a>

## USocialUser::FDebugInitializer::~FDebugInitializer

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 34 · function

```
USocialUser::FDebugInitializer::~FDebugInitializer()
```

AST · строки 34–40

```
36 Если (TickHandle.IsValid())
38   Вызывает FTSTicker::RemoveTicker(TickHandle)
```

<a id="sym-543171"></a>

## USocialUser::FDebugInitializer::IsEnabled

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 42 · function

```
bool USocialUser::FDebugInitializer::IsEnabled()
```

AST · строки 42–46

```
44 Возвращает CVarSocialUserDeferInitializeSeconds.GetValueOnGameThread() > 0 || !CVarSocialUserDeferInitializePauseIds.GetValueOnGameThread().IsEmpty()
```

<a id="sym-543172"></a>

## USocialUser::FDebugInitializer::FinishInitialization

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 47 · function

```
void USocialUser::FDebugInitializer::FinishInitialization()
```

AST · строки 47–71

```
49 Если (CVarSocialUserDeferInitializePauseIds.GetValueOnGameThread().Contains(Parent.GetUserId(ESocialSubsystem::Primary).ToString()))
52   Вызывает UE_LOGF(LogParty, Log, "%s Deferring initialization of user [%ls] until they are removed from party.SocialUserDeferInitializePauseIds", __FUNCTION__, *Parent.ToDebugString())
53   Вызывает PausedSocialUsers.Emplace(TWeakObjectPtr<USocialUser>(&Parent))
55 Иначе
55   Если (int32 DelaySeconds = CVarSocialUserDeferInitializeSeconds.GetValueOnGameThread(); DelaySeconds > 0)
59     Вызывает UE_LOGF(LogParty, Log, "%s Deferring initialization of user [%ls] for %d seconds", __FUNCTION__, *Parent.ToDebugString(), DelaySeconds)
60     Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("USocialUser::FDebugInitializer"), (double)DelaySeconds, [this](float)->bool { TickHandle.Reset(); Parent.FinishInitialization(); return false; })
67   Иначе
69     Вызывает Parent.FinishInitialization()
```

<a id="sym-543173"></a>

## USocialUser::FDebugInitializer::FinishInitialization::__anon085325ae0102

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 61 · function

```
bool USocialUser::FDebugInitializer::FinishInitialization::__anon085325ae0102(float)
```

Лямбда AST · строки 61–65

```
60 Захват лямбды — [this]
62 Вызывает TickHandle.Reset()
63 Вызывает Parent.FinishInitialization()
64 Возвращает false
```

<a id="sym-543174"></a>

## USocialUser::FDebugInitializer::OnPausedSocialUserIdsChanged

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 81 · function

```
void USocialUser::FDebugInitializer::OnPausedSocialUserIdsChanged(IConsoleVariable * CVar)
```

AST · строки 81–101

```
83 Объявляет — TArray<FString> PausedSocialUserIds;
84 Вызывает CVar->GetString().ParseIntoArray(PausedSocialUserIds, TEXT(","))
85 Объявляет — TArray<TWeakObjectPtr<USocialUser>> PausedSocialUsersCopy = PausedSocialUsers;
86 Перебор — for (TWeakObjectPtr<USocialUser>& WeakSocialUser : PausedSocialUsersCopy)
88   Объявляет — USocialUser* SocialUser = WeakSocialUser.Get();
89   Если (SocialUser == nullptr)
91     Вызывает PausedSocialUsers.Remove(WeakSocialUser)
92     Переходит к следующей итерации — continue;
94   Иначе
94     Если (!PausedSocialUserIds.Contains(SocialUser->GetUserId(ESocialSubsystem::Primary).ToString()))
96       Вызывает UE_LOGF(LogParty, Log, "%s Finishing initialization of user [%ls]", __FUNCTION__, *SocialUser->ToDebugString())
97       Вызывает PausedSocialUsers.Remove(WeakSocialUser)
98       Вызывает SocialUser->FinishInitialization()
```

<a id="sym-543175"></a>

## FSocialQuery_UserInfoV2::GetQueryId

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 132 · function

```
FName FSocialQuery_UserInfoV2::GetQueryId()
```

Возвращает результат TEXT с аргументами "UserInfoV2". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает TEXT("UserInfoV2")
```

<a id="sym-543176"></a>

## FSocialQuery_UserInfoV2::ExecuteQuery

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 134 · function

```
void FSocialQuery_UserInfoV2::ExecuteQuery()
```

AST · строки 134–234

```
136 Объявляет — using namespace UE::Online;
137 Объявляет — using namespace UE::OnlineFramework;
139 Объявляет — TArray<FAccountId> SocialUserAccountIds;
140 Вызывает CompletionCallbacksByUserId.GenerateKeyArray(SocialUserAccountIds)
142 Если (const USocialToolkit* StrongToolkit = Toolkit.Get())
144   Объявляет — FCommonConfig CommonConfig(StrongToolkit);
145   Если (IOnlineServicesPtr Services = CommonConfig.GetServices(USocialManager::GetPresenceFrameworkInstance()))
147     Если (IUserInfoPtr UserInfo = Services->GetUserInfoInterface())
149       Записывает в bHasExecuted значение true
151       Объявляет — const FUniqueNetIdRepl& LocalUserNetId = Toolkit->GetLocalUserNetId(SubsystemType);
152       Если (LocalUserNetId.IsValid())
154         Если (const FCommonAccountPtr LocalUserCommonAccountPtr = GetCommonAccountFromV1(CommonConfig, LocalUserNetId->AsShared(), GetFirstFrameworkInstanceName(LocalUserNetId)))
156           Объявляет — FAccountId LocalUserAccountId = LocalUserCommonAccountPtr->GetId(USocialManager::GetPresenceFrameworkInstance());
158           Вызывает UE_LOGF(LogParty, Log, "FSocialQuery_UserInfoV2 executing for [%d] users on services [%ls]", SocialUserAccountIds.Num(), ToString(SubsystemType))
160           Вызывает UserInfo->QueryUserInfo({ LocalUserAccountId, SocialUserAccountIds }) .OnComplete([this, LocalUserAccountId, SocialUserAccountIds, UserInfoWeakPtr = UserInfo.ToWeakPtr()](const TOnlineResult<FQueryUserInfo>& Result) { UE::Online::FOnlineError Error = Errors::Success(); if (Result.IsOk()) { UE_LOGF(LogParty, VeryVerbose, "FSocialQuery_UserInfoV2 completed query on services [%ls]", ToString(SubsystemType)); if (IUserInfoPtr UserInfo = UserInfoWeakPtr.Pin()) { // Notify users of the query completion for (const FAccountId& UserAccountId : SocialUserAccountIds) { TOnlineResult<FGetUserInfo> GetUserInfoResult = UserInfo->GetUserInfo({ LocalUserAccountId, UserAccountId }); if (GetUserInfoResult.IsOk()) { if (const FOnQueryComplete* CompletionCallback = CompletionCallbacksByUserId.Find(UserAccountId)) { CompletionCallback->ExecuteIfBound(SubsystemType, true, MakeValue(GetUserInfoResult.GetOkValue().UserInfo)); } } else { if (const FOnQueryComplete* CompletionCallback = CompletionCallbacksByUserId.Find(UserAccountId)) { CompletionCallback->ExecuteIfBound(SubsystemType, false, MakeError(GetUserInfoResult.GetErrorValue())); } } } OnQueryCompleted.ExecuteIfBound(GetQueryId(), AsShared()); return; } else { Error = Errors::InvalidState(); } } else { Error = Result.GetErrorValue(); UE_LOGF(LogParty, Log, "FSocialQuery_UserInfoV2 failed query on services [%ls] with error [%ls]", ToString(SubsystemType), *ToLogString(Error)); } for (const FAccountId& UserAccountId : SocialUserAccountIds) { if (const FOnQueryComplete* CompletionCallback = CompletionCallbacksByUserId.Find(UserAccountId)) { CompletionCallback->ExecuteIfBound(SubsystemType, false, MakeError(Error)); } } OnQueryCompleted.ExecuteIfBound(GetQueryId(), AsShared()); })
218           Завершает вызов без значения
225 Перебор — for (const FAccountId& UserAccountId : SocialUserAccountIds)
227   Если (const FOnQueryComplete* CompletionCallback = CompletionCallbacksByUserId.Find(UserAccountId))
229     Вызывает CompletionCallback->ExecuteIfBound(SubsystemType, false, MakeError(Errors::InvalidState()))
233 Вызывает OnQueryCompleted.ExecuteIfBound(GetQueryId(), AsShared())
```

<a id="sym-543177"></a>

## FSocialQuery_UserInfoV2::ExecuteQuery::__anon085325ae0202

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 162 · function

```
FSocialQuery_UserInfoV2::ExecuteQuery::__anon085325ae0202(const TOnlineResult<FQueryUserInfo>& Result)
```

Лямбда AST · строки 162–216

```
161 Захват лямбды — [this, LocalUserAccountId, SocialUserAccountIds, UserInfoWeakPtr = UserInfo.ToWeakPtr()]
163 Объявляет — UE::Online::FOnlineError Error = Errors::Success();
165 Если (Result.IsOk())
167   Вызывает UE_LOGF(LogParty, VeryVerbose, "FSocialQuery_UserInfoV2 completed query on services [%ls]", ToString(SubsystemType))
169   Если (IUserInfoPtr UserInfo = UserInfoWeakPtr.Pin())
172     Перебор — for (const FAccountId& UserAccountId : SocialUserAccountIds)
174       Объявляет — TOnlineResult<FGetUserInfo> GetUserInfoResult = UserInfo->GetUserInfo({ LocalUserAccountId, UserAccountId });
175       Если (GetUserInfoResult.IsOk())
177         Если (const FOnQueryComplete* CompletionCallback = CompletionCallbacksByUserId.Find(UserAccountId))
179           Вызывает CompletionCallback->ExecuteIfBound(SubsystemType, true, MakeValue(GetUserInfoResult.GetOkValue().UserInfo))
182       Иначе
184         Если (const FOnQueryComplete* CompletionCallback = CompletionCallbacksByUserId.Find(UserAccountId))
186           Вызывает CompletionCallback->ExecuteIfBound(SubsystemType, false, MakeError(GetUserInfoResult.GetErrorValue()))
191     Вызывает OnQueryCompleted.ExecuteIfBound(GetQueryId(), AsShared())
193     Завершает вызов без значения
195   Иначе
197     Записывает в Error значение Errors::InvalidState()
200 Иначе
202   Записывает в Error значение Result.GetErrorValue()
204   Вызывает UE_LOGF(LogParty, Log, "FSocialQuery_UserInfoV2 failed query on services [%ls] with error [%ls]", ToString(SubsystemType), *ToLogString(Error))
207 Перебор — for (const FAccountId& UserAccountId : SocialUserAccountIds)
209   Если (const FOnQueryComplete* CompletionCallback = CompletionCallbacksByUserId.Find(UserAccountId))
211     Вызывает CompletionCallback->ExecuteIfBound(SubsystemType, false, MakeError(Error))
215 Вызывает OnQueryCompleted.ExecuteIfBound(GetQueryId(), AsShared())
```

<a id="sym-543178"></a>

## FSocialQuery_UserInfo::GetQueryId

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 240 · function

```
FName FSocialQuery_UserInfo::GetQueryId()
```

Возвращает результат TEXT с аргументами "UserInfo". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает TEXT("UserInfo")
```

<a id="sym-543179"></a>

## FSocialQuery_UserInfo::ExecuteQuery

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 242 · function

```
void FSocialQuery_UserInfo::ExecuteQuery()
```

AST · строки 242–259

```
244 Объявляет — IOnlineSubsystem* OSS = GetOSS();
245 Объявляет — IOnlineUserPtr UserInterface = OSS ? OSS->GetUserInterface() : nullptr;
246 Если (UserInterface.IsValid() && CompletionCallbacksByUserId.Num() > 0)
248   Записывает в bHasExecuted значение true
250   Объявляет — const int32 LocalUserNum = Toolkit->GetLocalUserNum();
251   Вызывает UserInterface->AddOnQueryUserInfoCompleteDelegate_Handle(LocalUserNum, FOnQueryUserInfoCompleteDelegate::CreateSP(this, &FSocialQuery_UserInfo::HandleQueryUserInfoComplete))
253   Объявляет — TArray<FUniqueNetIdRef> UserIds;
254   Вызывает CompletionCallbacksByUserId.GenerateKeyArray(UserIds)
255   Вызывает UE_LOGF(LogParty, Log, "FSocialQuery_UserInfo executing for [%d] users on subsystem [%ls]", UserIds.Num(), ToString(SubsystemType))
257   Вызывает UserInterface->QueryUserInfo(LocalUserNum, UserIds)
```

<a id="sym-543180"></a>

## FSocialQuery_UserInfo::HandleQueryUserInfoComplete

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 262 · function

```
void FSocialQuery_UserInfo::HandleQueryUserInfoComplete(int32 LocalUserNum,bool bWasSuccessful,const TArray<FUniqueNetIdRef> & UserIds,const FString & ErrorStr)
```

AST · строки 262–310

```
264 Если (!ensure(Toolkit.IsValid()) || Toolkit->GetLocalUserNum() != LocalUserNum)
266   Завершает вызов без значения
269 Вызывает UE_LOGF(LogParty, Log, "FSocialQuery_UserInfo completed query for [%d] users on subsystem [%ls] with error [%ls]", UserIds.Num(), ToString(SubsystemType), *ErrorStr)
271 Объявляет — IOnlineSubsystem* OSS = GetOSS();
272 Если (IOnlineUserPtr UserInterface = OSS ? OSS->GetUserInterface() : nullptr)
275   Объявляет — bool bIsOurQuery = true;
276   Перебор — for (const TPair<FUniqueNetIdRef, FOnQueryComplete>& IdCallbackPair : CompletionCallbacksByUserId)
278     Объявляет — const auto ContainsPred = [&IdCallbackPair] (FUniqueNetIdRef& QueryUserId) { return *QueryUserId == *IdCallbackPair.Key; };
284     Если (!UserIds.ContainsByPredicate(ContainsPred))
286       Записывает в bIsOurQuery значение false
287       Выходит из ближайшего цикла или switch — break;
291   Если (bIsOurQuery)
294     Перебор — for (const FUniqueNetIdRef& UserId : UserIds)
296       Объявляет — TSharedPtr<FOnlineUser> UserInfo = UserInterface->GetUserInfo(LocalUserNum, *UserId);
297       Перебор — for (auto& IdCallbackPair : CompletionCallbacksByUserId)
299         Если (*UserId == *IdCallbackPair.Key)
301           Вызывает IdCallbackPair.Value.ExecuteIfBound(SubsystemType, bWasSuccessful, UserInfo)
302           Выходит из ближайшего цикла или switch — break;
307     Вызывает OnQueryCompleted.ExecuteIfBound(GetQueryId(), AsShared())
```

<a id="sym-543181"></a>

## FSocialQuery_UserInfo::HandleQueryUserInfoComplete::__anon085325ae0302

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 280 · function

```
FSocialQuery_UserInfo::HandleQueryUserInfoComplete::__anon085325ae0302(FUniqueNetIdRef& QueryUserId)
```

Лямбда AST · строки 280–282

```
279 Захват лямбды — [&IdCallbackPair]
281 Возвращает *QueryUserId == *IdCallbackPair.Key
```

<a id="sym-543182"></a>

## USocialUser::FSubsystemUserInfo::GetPresenceInfo

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 317 · function

```
const FOnlineUserPresence * USocialUser::FSubsystemUserInfo::GetPresenceInfo() const
```

Границы Ctags · строки 317–324

```
319 Если (IsFriend())
321   Возвращает &FriendInfo.Pin()->GetPresence()
323 Возвращает nullptr
```

<a id="sym-543183"></a>

## USocialUser::USocialUser

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 330 · function

```
USocialUser::USocialUser()
```

AST · строки 330–331

```
331 Пустое тело функции.
```

<a id="sym-543184"></a>

## USocialUser::~USocialUser

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 333 · function

```
USocialUser::~USocialUser()
```

AST · строки 333–344

```
335 Если (OnReadUserInfoV2CVarChanged.IsValid())
337   Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("onlineframework.party.shouldreaduserinfofromonlineservices")))
339     Вызывает CVar->OnChangedDelegate().Remove(OnReadUserInfoV2CVarChanged)
342   Вызывает OnReadUserInfoV2CVarChanged.Reset()
```

<a id="sym-543185"></a>

## USocialUser::InitLocalUser

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 346 · function

```
void USocialUser::InitLocalUser()
```

AST · строки 346–374

```
348 Вызывает check(IsLocalUser())
350 Объявляет — USocialToolkit& OwningToolkit = GetOwningToolkit();
351 Вызывает UE_LOGF(LogParty, Log, "Initializing local SocialUser for Toolkit [%d]", OwningToolkit.GetLocalUserNum())
353 Перебор — for (ESocialSubsystem SubsystemType : USocialManager::GetDefaultSubsystems())
355   Объявляет — IOnlineSubsystem* OSS = OwningToolkit.GetSocialOss(SubsystemType);
356   Вызывает check(OSS)
358   Если (IOnlineIdentityPtr IdentityInterface = OSS->GetIdentityInterface())
360     Объявляет — const int32 LocalUserNum = OwningToolkit.GetLocalUserNum();
361     Объявляет — FUniqueNetIdRepl LocalUserSubsystemId = IdentityInterface->GetUniquePlayerId(LocalUserNum);
362     Если (IdentityInterface->GetLoginStatus(LocalUserNum) == ELoginStatus::LoggedIn && ensure(LocalUserSubsystemId.IsValid()))
364       Вызывает SetSubsystemId(SubsystemType, LocalUserSubsystemId)
366     Иначе
368       Вызывает UE_LOGF(LogParty, Warning, "Local SocialUser unable to establish a valid UniqueId on subsystem [%ls]", ToString(SubsystemType))
373 Вызывает TryBroadcastInitializationComplete()
```

<a id="sym-543186"></a>

## USocialUser::Initialize

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 376 · function

```
void USocialUser::Initialize(const FUniqueNetIdRepl & PrimaryId)
```

AST · строки 376–395

```
378 Вызывает check(PrimaryId.IsValid())
380 Если (ensure(SubsystemInfoByType.Num() == 0 && !bIsInitialized))
382   Вызывает UE_LOGF(LogParty, VeryVerbose, "Initializing new SocialUser with ID [%ls]", *PrimaryId.ToDebugString())
385   Если (USocialManager::IsSocialSubsystemEnabled(ESocialSubsystem::Primary))
387     Вызывает SetSubsystemId(ESocialSubsystem::Primary, PrimaryId)
388     Вызывает TryBroadcastInitializationComplete()
390   Иначе
392     Вызывает UE_LOGF(LogParty, Error, "User cannot be initialized with ID [%ls] - no primary OSS available.", *PrimaryId.ToDebugString())
```

<a id="sym-543187"></a>

## USocialUser::RegisterInitCompleteHandler

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 397 · function

```
void USocialUser::RegisterInitCompleteHandler(const FOnNewSocialUserInitialized & OnInitializationComplete)
```

AST · строки 397–410

```
399 Если (ensure(OnInitializationComplete.IsBound()))
401   Если (bIsInitialized)
403     Вызывает OnInitializationComplete.Execute(*this)
405   Иначе
407     Вызывает UserInitializedEvents.Add(OnInitializationComplete)
```

<a id="sym-543188"></a>

## USocialUser::ValidateFriendInfo

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 412 · function

```
void USocialUser::ValidateFriendInfo(ESocialSubsystem SubsystemType)
```

AST · строки 412–429

```
414 Если (FSubsystemUserInfo* SubsystemInfo = SubsystemInfoByType.Find(SubsystemType))
416   Если (!SubsystemInfo->FriendInfo.IsValid())
418     Объявляет — const USocialToolkit& OwningToolkit = GetOwningToolkit();
419     Если (IOnlineSubsystem* OSS = OwningToolkit.GetSocialOss(SubsystemType))
421       Объявляет — IOnlineFriendsPtr FriendsInterface = OSS->GetFriendsInterface();
422       Если (FriendsInterface.IsValid())
424         Записывает в SubsystemInfo->FriendInfo значение FriendsInterface->GetFriend(OwningToolkit.GetLocalUserNum(), *SubsystemInfo->GetUserId(), EFriendsLists::ToString(EFriendsLists::Default))
```

<a id="sym-543189"></a>

## USocialUser::GetRelationshipSubsystems

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 431 · function

```
TArray<ESocialSubsystem> USocialUser::GetRelationshipSubsystems(ESocialRelationship Relationship) const
```

AST · строки 431–504

```
433 Объявляет — static TArray<ESocialSubsystem> RelationshipSubsystems;
434 Вызывает RelationshipSubsystems.Reset()
436 Если (Relationship == ESocialRelationship::PartyInvite)
438   Если (HasSentPartyInvite(IOnlinePartySystem::GetPrimaryPartyTypeId()))
440     Вызывает RelationshipSubsystems.Add(ESocialSubsystem::Primary)
443 Иначе
443   Если (Relationship == ESocialRelationship::JoinRequest)
445     Если (HasRequestedToJoinUs())
447       Вызывает RelationshipSubsystems.Add(ESocialSubsystem::Primary)
450   Иначе
452     Перебор — for (const TPair<ESocialSubsystem, FSubsystemUserInfo>& SubsystemInfoPair : SubsystemInfoByType)
454       Выбор ветви — switch (Relationship)
456         Ветка ESocialRelationship::Any
457         Ветка ESocialRelationship::AnyWithLocal
458           Если (Relationship == ESocialRelationship::AnyWithLocal || !IsLocalUser())
460             Вызывает RelationshipSubsystems.Add(SubsystemInfoPair.Key)
462           Выходит из ближайшего цикла или switch — break;
463         Ветка ESocialRelationship::FriendInviteReceived
464           Если (SubsystemInfoPair.Value.GetFriendInviteStatus() == EInviteStatus::PendingInbound)
466             Вызывает RelationshipSubsystems.Add(SubsystemInfoPair.Key)
468           Выходит из ближайшего цикла или switch — break;
469         Ветка ESocialRelationship::FriendInviteSent
470           Если (SubsystemInfoPair.Value.GetFriendInviteStatus() == EInviteStatus::PendingOutbound)
472             Вызывает RelationshipSubsystems.Add(SubsystemInfoPair.Key)
474           Выходит из ближайшего цикла или switch — break;
475         Ветка ESocialRelationship::SuggestedFriend
476           Если (SubsystemInfoPair.Value.GetFriendInviteStatus() == EInviteStatus::Suggested)
478             Вызывает RelationshipSubsystems.Add(SubsystemInfoPair.Key)
480           Выходит из ближайшего цикла или switch — break;
481         Ветка ESocialRelationship::Friend
482           Если (SubsystemInfoPair.Value.IsFriend())
484             Вызывает RelationshipSubsystems.Add(SubsystemInfoPair.Key)
486           Выходит из ближайшего цикла или switch — break;
487         Ветка ESocialRelationship::BlockedPlayer
488           Если (SubsystemInfoPair.Value.IsBlocked())
490             Вызывает RelationshipSubsystems.Add(SubsystemInfoPair.Key)
492           Выходит из ближайшего цикла или switch — break;
493         Ветка ESocialRelationship::RecentPlayer
494           Если (SubsystemInfoPair.Value.RecentPlayerInfo.IsValid() && !IsFriend())
496             Вызывает RelationshipSubsystems.Add(SubsystemInfoPair.Key)
498           Выходит из ближайшего цикла или switch — break;
503 Возвращает RelationshipSubsystems
```

<a id="sym-543190"></a>

## USocialUser::IsLocalUser

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 506 · function

```
bool USocialUser::IsLocalUser() const
```

AST · строки 506–509

```
508 Возвращает &GetOwningToolkit().GetLocalUser() == this
```

<a id="sym-543191"></a>

## USocialUser::HasNetId

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 511 · function

```
bool USocialUser::HasNetId(const FUniqueNetIdRepl & UniqueId) const
```

AST · строки 511–514

```
513 Возвращает GetOwningToolkit().FindUser(UniqueId) == this
```

<a id="sym-543192"></a>

## USocialUser::GetOwningToolkit

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 516 · function

```
USocialToolkit & USocialUser::GetOwningToolkit() const
```

Границы Ctags · строки 516–519

```
518 Возвращает *CastChecked<USocialToolkit>(GetOuter())
```

<a id="sym-543193"></a>

## USocialUser::GetOnlineStatus

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 521 · function

```
EOnlinePresenceState::Type USocialUser::GetOnlineStatus() const
```

AST · строки 521–558

```
523 Если (IsLocalUser())
527   Если (const FOnlineUserPresence* LocalPresenceInfo = GetOwningToolkit().GetPresenceInfo(ESocialSubsystem::Primary))
529     Возвращает LocalPresenceInfo->Status.State
531   Возвращает EOnlinePresenceState::Offline
534 Ветка препроцессора — #if WITH_EDITOR || !UE_BUILD_SHIPPING
535   Если (bDebug_IsPresenceArtificial && !IsBlocked())
537     Возвращает Debug_RandomPresence
541 Объявляет — EOnlinePresenceState::Type OnlineStatus = EOnlinePresenceState::Offline;
544 Перебор — for (const TPair<ESocialSubsystem, FSubsystemUserInfo>& SubsystemInfoPair : SubsystemInfoByType)
546   Если (const FOnlineUserPresence* PresenceInfo = SubsystemInfoPair.Value.GetPresenceInfo())
548     Если (OnlineStatus == EOnlinePresenceState::Offline || PresenceInfo->Status.State == EOnlinePresenceState::Online || (PresenceInfo->Status.State == EOnlinePresenceState::Away && OnlineStatus != EOnlinePresenceState::Online))
552       Записывает в OnlineStatus значение PresenceInfo->Status.State
557 Возвращает OnlineStatus
```

<a id="sym-543194"></a>

## USocialUser::GetOnlineStatusV2

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 560 · function

```
UE::Online::EUserPresenceStatus USocialUser::GetOnlineStatusV2() const
```

AST · строки 560–650

```
562 Объявляет — using namespace UE::Online;
563 Объявляет — using namespace UE::OnlineFramework;
565 Объявляет — EUserPresenceStatus Result = EUserPresenceStatus::Unknown;
567 Если (IsLocalUser())
569   Объявляет — TOnlineResult<FGetCachedPresence> GetCachedPresenceResult = GetOwningToolkit().GetPresenceInfoV2(ESocialSubsystem::Primary);
570   Если (GetCachedPresenceResult.IsOk())
572     Записывает в Result значение GetCachedPresenceResult.GetOkValue().Presence->Status
575   Возвращает Result
578 Ветка препроцессора — #if WITH_EDITOR || !UE_BUILD_SHIPPING
579   Если (bDebug_IsPresenceArtificial && !IsBlocked())
581     Возвращает Debug_RandomPresenceV2
585 Записывает в Result значение EUserPresenceStatus::Offline
587 Объявляет — const FName& PresenceFrameworkInstance = USocialManager::GetPresenceFrameworkInstance();
588 Объявляет — FCommonConfig CommonConfig(this);
589 Если (IOnlineServicesPtr OnlineServices = CommonConfig.GetServices(PresenceFrameworkInstance))
591   Если (IPresencePtr Presence = OnlineServices->GetPresenceInterface())
594     Перебор — for (const TPair<ESocialSubsystem, FSubsystemUserInfo>& SubsystemInfoPair : SubsystemInfoByType)
596       Если (SubsystemInfoPair.Key == ESocialSubsystem::Primary)
598         Объявляет — const FUniqueNetIdRepl& LocalUserNetId = GetOwningToolkit().GetLocalUserNetId(SubsystemInfoPair.Key);
599         Если (LocalUserNetId.IsValid())
601           Если (const FCommonAccountPtr LocalUserCommonAccountPtr = GetCommonAccountFromV1(CommonConfig, LocalUserNetId->AsShared(), GetFirstFrameworkInstanceName(LocalUserNetId)))
603             Объявляет — FAccountId LocalUserAccountId = LocalUserCommonAccountPtr->GetId(PresenceFrameworkInstance);
605             Объявляет — const FUniqueNetIdRepl& UserId = SubsystemInfoPair.Value.GetUserId();
606             Если (UserId.IsValid())
608               Если (const FCommonAccountPtr CommonAccountPtr = GetCommonAccountFromV1(CommonConfig, UserId->AsShared(), GetFirstFrameworkInstanceName(UserId)))
610                 Объявляет — FAccountId AccountId = CommonAccountPtr->GetId(PresenceFrameworkInstance);
612                 Объявляет — TOnlineResult<FGetCachedPresence> GetCachedPresenceResult = Presence->GetCachedPresence({ LocalUserAccountId, AccountId });
613                 Если (GetCachedPresenceResult.IsOk())
615                   Объявляет — EUserPresenceStatus CachedPresenceStatus = GetCachedPresenceResult.GetOkValue().Presence->Status;
617                   Если (Result == EUserPresenceStatus::Offline || CachedPresenceStatus == EUserPresenceStatus::Online || (CachedPresenceStatus == EUserPresenceStatus::Away && Result != EUserPresenceStatus::Online))
621                     Записывает в Result значение CachedPresenceStatus
629       Иначе
629         Если (SubsystemInfoPair.Key == ESocialSubsystem::Platform)
631           Объявляет — EOnlinePresenceState::Type OnlineStatus = UE::Online::FPresenceOSSAdapter::StatusV2toV1(Result);
633           Если (const FOnlineUserPresence* PresenceInfo = SubsystemInfoPair.Value.GetPresenceInfo())
635             Если (OnlineStatus == EOnlinePresenceState::Offline || PresenceInfo->Status.State == EOnlinePresenceState::Online || (PresenceInfo->Status.State == EOnlinePresenceState::Away && OnlineStatus != EOnlinePresenceState::Online))
639               Записывает в OnlineStatus значение PresenceInfo->Status.State
643           Записывает в Result значение UE::Online::FPresenceOSSAdapter::StatusV1toV2(OnlineStatus)
649 Возвращает Result
```

<a id="sym-543195"></a>

## USocialUser::TryBroadcastInitializationComplete

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 652 · function

```
void USocialUser::TryBroadcastInitializationComplete()
```

AST с фрагментами · строки 652–688

```
654 Если (!bIsInitialized && NumPendingQueries == 0)
657   Объявляет — const FSubsystemUserInfo* SubsystemInfo = SubsystemInfoByType.Find(ESocialSubsystem::Primary);
658   Если (SubsystemInfo)
660     Если (SubsystemInfo->UserInfo.IsValid())
662       Ветка препроцессора — #if !UE_BUILD_SHIPPING
663         Если (FDebugInitializer::IsEnabled())
665           Записывает в DebugInitializer значение MakeUnique<FDebugInitializer>(*this)
666           Вызывает DebugInitializer->FinishInitialization()
668         Фрагмент с неоднозначным синтаксисом — else
671       Вызывает FinishInitialization()
674     Иначе
677       Вызывает UE_LOGF(LogParty, Warning, "%ls User %ls does not have UserInfo!", ANSI_TO_TCHAR(__FUNCTION__), *ToDebugString())
681       Вызывает UserInitializedEvents.Reset()
684       Вызывает GetOwningToolkit().HandleUserInvalidated(*this)
```

<a id="sym-543196"></a>

## USocialUser::FinishInitialization

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 690 · function

```
void USocialUser::FinishInitialization()
```

AST · строки 690–704

```
692 Вызывает UE_LOGF(LogParty, VeryVerbose, "SocialUser [%ls] fully initialized.", *ToDebugString())
693 Записывает в bIsInitialized значение true
694 Ветка препроцессора — #if !UE_BUILD_SHIPPING
695   Вызывает DebugInitializer.Reset()
698 Объявляет — TArray<FOnNewSocialUserInitialized> InitEvents = MoveTemp(UserInitializedEvents);
699 Вызывает UserInitializedEvents.Reset()
700 Перебор — for (FOnNewSocialUserInitialized& InitEvent : InitEvents)
702   Вызывает InitEvent.ExecuteIfBound(*this)
```

<a id="sym-543197"></a>

## USocialUser::FindOrCreateSubsystemInfo

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 706 · function

```
USocialUser::FSubsystemUserInfo & USocialUser::FindOrCreateSubsystemInfo(const FUniqueNetIdRepl & SubsystemId,ESocialSubsystem SubsystemType)
```

Границы Ctags · строки 706–717

```
708 Объявляет — FSubsystemUserInfo* SubsystemInfo = SubsystemInfoByType.Find(SubsystemType);
709 Если (!SubsystemInfo)
711   Записывает в SubsystemInfo значение &SubsystemInfoByType.Add(SubsystemType, FSubsystemUserInfo(SubsystemId))
714 Вызывает check(SubsystemId == SubsystemInfo->GetUserId())
716 Возвращает *SubsystemInfo
```

<a id="sym-543198"></a>

## USocialUser::ShouldReadUserInfoFromOnlineServices

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 719 · function

```
bool USocialUser::ShouldReadUserInfoFromOnlineServices() const
```

AST · строки 719–728

```
721 Объявляет — static const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("onlineframework.party.shouldreaduserinfofromonlineservices"));
722 Если (CVar)
724   Возвращает CVar->GetBool()
727 Возвращает false
```

<a id="sym-543199"></a>

## USocialUser::GetDisplayNameOnlinePlatformTypeFromUserPlatform

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 730 · function

```
UE::Online::EOnlinePlatformType USocialUser::GetDisplayNameOnlinePlatformTypeFromUserPlatform(const FString & UserCurrentPlatformStr) const
```

AST · строки 730–751

```
732 Объявляет — using namespace UE::Online;
734 Если (UserCurrentPlatformStr == TEXT("PS5") || UserCurrentPlatformStr == TEXT("PSN"))
736   Возвращает EOnlinePlatformType::PSN
738 Иначе
738   Если (UserCurrentPlatformStr == TEXT("XSX") || UserCurrentPlatformStr == TEXT("XBL"))
740     Возвращает EOnlinePlatformType::XBL
742   Иначе
742     Если (UserCurrentPlatformStr == TEXT("SWT2") || UserCurrentPlatformStr == TEXT("SWT"))
744       Возвращает EOnlinePlatformType::Nintendo
746     Иначе
749       Возвращает EOnlinePlatformType::Epic
```

<a id="sym-543200"></a>

## USocialUser::GetDisplayName

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 753 · function

```
FString USocialUser::GetDisplayName() const
```

AST · строки 753–847

```
755 Объявляет — FString DisplayName;
757 Если (const FSubsystemUserInfo* SubsystemInfo = SubsystemInfoByType.Find(ESocialSubsystem::Primary))
759   Объявляет — const FUserPlatform& UserCurrentPlatform = GetCurrentPlatform();
762   Если (TSharedPtr<FOnlineUser> PrimaryUserInfo = SubsystemInfo->UserInfo.Pin())
765     Записывает в DisplayName значение PrimaryUserInfo->GetDisplayName(UserCurrentPlatform.ToString())
767   Иначе
770     Записывает в DisplayName значение GetDisplayName(ESocialSubsystem::Platform)
773   Если (ShouldReadUserInfoFromOnlineServices())
775     Объявляет — using namespace UE::Online;
776     Объявляет — using namespace UE::OnlineFramework;
778     Объявляет — const FName& PresenceFrameworkInstance = USocialManager::GetPresenceFrameworkInstance();
779     Объявляет — FCommonConfig CommonConfig(this);
781     Объявляет — const FUniqueNetIdRepl& LocalUserNetId = GetOwningToolkit().GetLocalUserNetId(ESocialSubsystem::Primary);
782     Если (LocalUserNetId.IsValid())
784       Если (const FCommonAccountPtr LocalUserCommonAccountPtr = GetCommonAccountFromV1(CommonConfig, LocalUserNetId->AsShared(), GetFirstFrameworkInstanceName(LocalUserNetId)))
786         Объявляет — FAccountId LocalUserAccountId = LocalUserCommonAccountPtr->GetId(PresenceFrameworkInstance);
788         Объявляет — const FUniqueNetIdRepl& SocialUserId = SubsystemInfo->GetUserId();
789         Если (SocialUserId.IsValid())
791           Если (const FCommonAccountPtr SocialUserCommonAccountPtr = GetCommonAccountFromV1(CommonConfig, SocialUserId->AsShared(), GetFirstFrameworkInstanceName(SocialUserId)))
793             Объявляет — FAccountId SocialUserAccountId = SocialUserCommonAccountPtr->GetId(PresenceFrameworkInstance);
795             Если (IOnlineServicesPtr OnlineServices = CommonConfig.GetServices(PresenceFrameworkInstance))
797               Если (IUserInfoPtr UserInfo = OnlineServices->GetUserInfoInterface())
799                 Объявляет — FString DisplayNameV2;
801                 Если (ShouldSpecifyDisplayNameServicesProvider(SubsystemInfo))
803                   Объявляет — EOnlinePlatformType OnlinePlatformType = GetDisplayNameOnlinePlatformTypeFromUserPlatform(UserCurrentPlatform.ToString());
805                   Объявляет — TOnlineResult<FGetUserInfo> GetUserInfoResult = UserInfo->GetUserInfo({ LocalUserAccountId, SocialUserAccountId, OnlinePlatformType });
806                   Если (GetUserInfoResult.IsOk())
808                     Записывает в DisplayNameV2 значение GetUserInfoResult.GetOkValue().UserInfo->DisplayName
813                 Если (DisplayNameV2.IsEmpty())
815                   Объявляет — TOnlineResult<FGetUserInfo> GetUserInfoResult = UserInfo->GetUserInfo({ LocalUserAccountId, SocialUserAccountId });
816                   Если (GetUserInfoResult.IsOk())
818                     Записывает в DisplayNameV2 значение GetUserInfoResult.GetOkValue().UserInfo->DisplayName
820                   Иначе
823                     Записывает в DisplayNameV2 значение GetDisplayName(ESocialSubsystem::Platform)
826                 Ветка препроцессора — #if !UE_BUILD_SHIPPING
828                   Если (DisplayName != DisplayNameV2)
830                     Вызывает UE_LOGF(LogParty, Warning, "DisplayName disparity: DisplayNameV1: %ls. DisplayNameV2: %ls", *DisplayName, *DisplayNameV2)
833                 Если (!DisplayNameV2.IsEmpty())
835                   Записывает в DisplayName значение DisplayNameV2
846 Возвращает DisplayName
```

<a id="sym-543201"></a>

## USocialUser::GetDisplayName

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 849 · function

```
FString USocialUser::GetDisplayName(ESocialSubsystem SubsystemType) const
```

AST · строки 849–912

```
851 Объявляет — FString DisplayName;
853 Если (const FSubsystemUserInfo* SubsystemInfo = SubsystemInfoByType.Find(SubsystemType))
855   Если (TSharedPtr<FOnlineUser> PrimaryUserInfo = SubsystemInfo->UserInfo.Pin())
857     Записывает в DisplayName значение PrimaryUserInfo->GetDisplayName()
859     Если (ShouldReadUserInfoFromOnlineServices() && SubsystemType == ESocialSubsystem::Primary)
861       Объявляет — using namespace UE::Online;
862       Объявляет — using namespace UE::OnlineFramework;
864       Объявляет — const FName& PresenceFrameworkInstance = USocialManager::GetPresenceFrameworkInstance();
865       Объявляет — FCommonConfig CommonConfig(this);
867       Объявляет — const FUniqueNetIdRepl& LocalUserNetId = GetOwningToolkit().GetLocalUserNetId(ESocialSubsystem::Primary);
868       Если (LocalUserNetId.IsValid())
870         Если (const FCommonAccountPtr LocalUserCommonAccountPtr = GetCommonAccountFromV1(CommonConfig, LocalUserNetId->AsShared(), GetFirstFrameworkInstanceName(LocalUserNetId)))
872           Объявляет — FAccountId LocalUserAccountId = LocalUserCommonAccountPtr->GetId(PresenceFrameworkInstance);
874           Объявляет — const FUniqueNetIdRepl& SocialUserId = SubsystemInfo->GetUserId();
875           Если (SocialUserId.IsValid())
877             Если (const FCommonAccountPtr SocialUserCommonAccountPtr = GetCommonAccountFromV1(CommonConfig, SocialUserId->AsShared(), GetFirstFrameworkInstanceName(SocialUserId)))
879               Объявляет — FAccountId SocialUserAccountId = SocialUserCommonAccountPtr->GetId(PresenceFrameworkInstance);
881               Если (IOnlineServicesPtr OnlineServices = CommonConfig.GetServices(PresenceFrameworkInstance))
883                 Если (IUserInfoPtr UserInfo = OnlineServices->GetUserInfoInterface())
885                   Объявляет — TOnlineResult<FGetUserInfo> GetUserInfoResult = UserInfo->GetUserInfo({ LocalUserAccountId, SocialUserAccountId });
886                   Если (GetUserInfoResult.IsOk())
888                     Объявляет — FString DisplayNameV2 = GetUserInfoResult.GetOkValue().UserInfo->DisplayName;
889                     Ветка препроцессора — #if !UE_BUILD_SHIPPING
891                       Если (DisplayName != DisplayNameV2)
893                         Вызывает UE_LOGF(LogParty, Warning, "DisplayName disparity: DisplayNameV1: %ls. DisplayNameV2: %ls", *DisplayName, *DisplayNameV2)
896                     Если (!DisplayNameV2.IsEmpty())
898                       Записывает в DisplayName значение DisplayNameV2
911 Возвращает DisplayName
```

<a id="sym-543202"></a>

## USocialUser::GetNickname

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 914 · function

```
FString USocialUser::GetNickname() const
```

AST · строки 914–946

```
916 Если (IsFriend())
918   Ветка препроцессора — #if WITH_EDITOR
919     Объявляет — bool bRandomNickname = FParse::Param(FCommandLine::Get(), TEXT("RandomNickname"));
920     Если (bRandomNickname && !IsLocalUser())
922       Если (GetTypeHash(GetUserId(ESocialSubsystem::Primary)) % 2)
924         Объявляет — FString RandomNickname = GetDisplayName(ESocialSubsystem::Primary);
925         Цикл — for (int i = 1; i < RandomNickname.Len(); i += 2)
927           Вызывает RandomNickname.RemoveAt(i)
929         Возвращает RandomNickname
934   Если (const FSubsystemUserInfo* SubsystemInfo = SubsystemInfoByType.Find(ESocialSubsystem::Primary))
936     Если (SubsystemInfo->FriendInfo.IsValid())
938       Объявляет — TSharedPtr<FOnlineFriend> OnlineFriend = SubsystemInfo->FriendInfo.Pin();
939       Объявляет — FString Nickname;
940       Вызывает OnlineFriend->GetUserAttribute(USER_ATTR_ALIAS, Nickname)
941       Возвращает Nickname
945 Возвращает TEXT("")
```

<a id="sym-543203"></a>

## USocialUser::SetNickname

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 948 · function

```
bool USocialUser::SetNickname(const FString & InNickname)
```

AST · строки 948–968

```
950 Если (IsFriend())
952   Объявляет — IOnlineFriendsPtr FriendsInterface = GetOwningToolkit().GetSocialOss(ESocialSubsystem::Primary)->GetFriendsInterface();
953   Вызывает check(FriendsInterface.IsValid())
955   Если (!InNickname.IsEmpty())
957     Вызывает FriendsInterface->SetFriendAlias(GetOwningToolkit().GetLocalUserNum(), *GetUserId(ESocialSubsystem::Primary), EFriendsLists::ToString(EFriendsLists::Default), InNickname, FOnSetFriendAliasComplete::CreateUObject(const_cast<USocialUser*>(this), &USocialUser::HandleSetNicknameComplete))
958     Возвращает true
960   Иначе
960     Если (!GetNickname().IsEmpty())
962       Вызывает FriendsInterface->DeleteFriendAlias(GetOwningToolkit().GetLocalUserNum(), *GetUserId(ESocialSubsystem::Primary), EFriendsLists::ToString(EFriendsLists::Default), FOnDeleteFriendAliasComplete::CreateUObject(const_cast<USocialUser*>(this), &USocialUser::HandleSetNicknameComplete))
963       Возвращает true
966 Вызывает OnSetNicknameCompleted().Broadcast(FText::GetEmpty())
967 Возвращает false
```

<a id="sym-543204"></a>

## USocialUser::GetFriendInviteStatus

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 970 · function

```
EInviteStatus::Type USocialUser::GetFriendInviteStatus(ESocialSubsystem SubsystemType) const
```

AST · строки 970–977

```
972 Если (const FSubsystemUserInfo* SubsystemInfo = SubsystemInfoByType.Find(SubsystemType))
974   Возвращает SubsystemInfo->GetFriendInviteStatus()
976 Возвращает EInviteStatus::Unknown
```

<a id="sym-543205"></a>

## USocialUser::IsFriend

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 979 · function

```
bool USocialUser::IsFriend(ESocialSubsystem SubsystemType) const
```

AST · строки 979–989

```
981 Если (!IsBlocked())
983   Если (const FSubsystemUserInfo* SubsystemInfo = SubsystemInfoByType.Find(SubsystemType))
985     Возвращает SubsystemInfo->IsFriend()
988 Возвращает false
```

<a id="sym-543206"></a>

## USocialUser::IsFriend

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 991 · function

```
bool USocialUser::IsFriend() const
```

AST · строки 991–1004

```
993 Если (!IsBlocked())
995   Перебор — for (const TPair<ESocialSubsystem, FSubsystemUserInfo>& SubsystemInfoPair : SubsystemInfoByType)
997     Если (SubsystemInfoPair.Value.IsFriend())
999       Возвращает true
1003 Возвращает false
```

<a id="sym-543207"></a>

## USocialUser::IsFriendshipPending

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1006 · function

```
bool USocialUser::IsFriendshipPending(ESocialSubsystem SubsystemType) const
```

AST · строки 1006–1010

```
1008 Объявляет — const EInviteStatus::Type FriendInviteStatus = GetFriendInviteStatus(SubsystemType);
1009 Возвращает FriendInviteStatus == EInviteStatus::PendingInbound || FriendInviteStatus == EInviteStatus::PendingOutbound
```

<a id="sym-543208"></a>

## USocialUser::IsAnyInboundFriendshipPending

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1012 · function

```
bool USocialUser::IsAnyInboundFriendshipPending() const
```

AST · строки 1012–1026

```
1014 Перебор — for (const TPair<ESocialSubsystem, FSubsystemUserInfo>& SubsystemInfoPair : SubsystemInfoByType)
1016   Если (const FOnlineFriend* OnlineFriend = SubsystemInfoPair.Value.FriendInfo.Pin().Get())
1018     Объявляет — const EInviteStatus::Type FriendInviteStatus = OnlineFriend->GetInviteStatus();
1019     Если (FriendInviteStatus == EInviteStatus::PendingInbound)
1021       Возвращает true
1025 Возвращает false
```

<a id="sym-543209"></a>

## USocialUser::GetFriendPresenceInfo

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1028 · function

```
const FOnlineUserPresence * USocialUser::GetFriendPresenceInfo(ESocialSubsystem SubsystemType) const
```

AST · строки 1028–1049

```
1030 Объявляет — const FSubsystemUserInfo* SubsystemInfo = SubsystemInfoByType.Find(SubsystemType);
1031 Если (const FOnlineUserPresence* PresenceInfo = SubsystemInfo ? SubsystemInfo->GetPresenceInfo() : nullptr)
1033   Возвращает PresenceInfo
1035 Иначе
1035   Если (IsLocalUser())
1037     Объявляет — IOnlineSubsystem* SocialOss = GetOwningToolkit().GetSocialOss(SubsystemType);
1038     Если (IOnlinePresencePtr PresenceInterface = SocialOss ? SocialOss->GetPresenceInterface() : nullptr)
1040       Объявляет — TSharedPtr<FOnlineUserPresence> LocalUserPresence;
1041       Объявляет — const FUniqueNetIdRepl& UserId = GetUserId(SubsystemType);
1042       Если (UserId.IsValid() && PresenceInterface->GetCachedPresence(*UserId, LocalUserPresence) == EOnlineCachedResult::Success)
1044         Возвращает LocalUserPresence.Get()
1048 Возвращает nullptr
```

<a id="sym-543210"></a>

## USocialUser::GetFriendPresenceInfoV2

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1051 · function

```
UE::Online::TOnlineResult<UE::Online::FGetCachedPresence> USocialUser::GetFriendPresenceInfoV2(ESocialSubsystem SubsystemType) const
```

AST · строки 1051–1098

```
1053 Объявляет — using namespace UE::Online;
1054 Объявляет — using namespace UE::OnlineFramework;
1056 Объявляет — TOnlineResult<FGetCachedPresence> Result(Errors::NotFound());
1058 Объявляет — FAccountId LocalUserAccountId, FriendAccountId;
1060 Объявляет — const FName& PresenceFrameworkInstance = USocialManager::GetPresenceFrameworkInstance();
1061 Объявляет — FCommonConfig CommonConfig(this);
1062 Объявляет — FUniqueNetIdRepl LocalUserNetId = GetOwningToolkit().GetLocalUserNetId(SubsystemType);
1063 Если (LocalUserNetId.IsValid())
1065   Если (const FCommonAccountPtr LocalUserCommonAccountPtr = GetCommonAccountFromV1(CommonConfig, LocalUserNetId->AsShared(), GetFirstFrameworkInstanceName(LocalUserNetId)))
1067     Записывает в LocalUserAccountId значение LocalUserCommonAccountPtr->GetId(PresenceFrameworkInstance)
1072 Если (const FSubsystemUserInfo* SubsystemInfo = SubsystemInfoByType.Find(SubsystemType))
1074   Объявляет — FUniqueNetIdRepl FriendUserId = SubsystemInfo->GetUserId();
1075   Если (FriendUserId.IsValid())
1077     Если (const FCommonAccountPtr FriendCommonAccountPtr = GetCommonAccountFromV1(CommonConfig, FriendUserId->AsShared(), GetFirstFrameworkInstanceName(FriendUserId)))
1079       Записывает в FriendAccountId значение FriendCommonAccountPtr->GetId(PresenceFrameworkInstance)
1084 Если (LocalUserAccountId.IsValid() && FriendAccountId.IsValid())
1086   Если (IOnlineServicesPtr OnlineServices = CommonConfig.GetServices(PresenceFrameworkInstance))
1088     Если (IPresencePtr Presence = OnlineServices->GetPresenceInterface())
1090       Объявляет — FGetCachedPresence::Params Params = { LocalUserAccountId, FriendAccountId };
1092       Записывает в Result значение Presence->GetCachedPresence(MoveTemp(Params))
1097 Возвращает Result
```

<a id="sym-543211"></a>

## USocialUser::GetFriendshipCreationDate

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1100 · function

```
FDateTime USocialUser::GetFriendshipCreationDate() const
```

AST · строки 1100–1120

```
1102 Если (const FSubsystemUserInfo* SubsystemInfo = SubsystemInfoByType.Find(ESocialSubsystem::Primary))
1104   Если (SubsystemInfo->FriendInfo.IsValid())
1106     Объявляет — TSharedPtr<FOnlineFriend> OnlineFriend = SubsystemInfo->FriendInfo.Pin();
1107     Объявляет — FString FriendshipCreationDateString;
1108     Если (OnlineFriend->GetUserAttribute(TEXT("created"), FriendshipCreationDateString))
1110       Объявляет — FDateTime CreatedDate;
1111       Если (ensure(FDateTime::ParseIso8601(*FriendshipCreationDateString, CreatedDate)))
1113         Возвращает CreatedDate
1119 Возвращает FDateTime::MaxValue()
```

<a id="sym-543212"></a>

## USocialUser::GetLastOnlineDate

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1122 · function

```
FDateTime USocialUser::GetLastOnlineDate() const
```

AST · строки 1122–1134

```
1124 Если (IsFriend(ESocialSubsystem::Primary))
1126   Объявляет — const FOnlineUserPresence* PrimaryPresence = GetFriendPresenceInfo(ESocialSubsystem::Primary);
1127   Если (PrimaryPresence)
1129     Возвращает PrimaryPresence->LastOnline
1133 Возвращает FDateTime::MaxValue()
```

<a id="sym-543213"></a>

## USocialUser::GetSocialName

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1136 · function

```
FText USocialUser::GetSocialName() const
```

AST · строки 1136–1157

```
1138 Если (ensure(IsFriend(ESocialSubsystem::Primary)))
1140   Если (const FSubsystemUserInfo* SubsystemInfo = SubsystemInfoByType.Find(ESocialSubsystem::Primary))
1142     Если (SubsystemInfo->FriendInfo.IsValid())
1144       Объявляет — TSharedPtr<FOnlineFriend> OnlineFriend = SubsystemInfo->FriendInfo.Pin();
1145       Объявляет — FString FriendSocialName;
1146       Вызывает OnlineFriend->GetUserAttribute(TEXT("socialname:facebook"), FriendSocialName)
1148       Если (!FriendSocialName.IsEmpty())
1150         Возвращает FText::FromString(FriendSocialName)
1156 Возвращает FText::GetEmpty()
```

<a id="sym-543214"></a>

## USocialUser::GetCurrentPlatform

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1159 · function

```
FUserPlatform USocialUser::GetCurrentPlatform() const
```

AST с фрагментами · строки 1159–1266

```
1161 Объявляет — FString PlatformString;
1164 Если (IsLocalUser())
1166   Записывает в PlatformString значение IOnlineSubsystem::GetLocalPlatformName()
1168 Иначе
1170   Объявляет — bool bIsPrimaryPresenceValid = false;
1171   Объявляет — bool bIsPrimaryPresenceUserOnline = false;
1172   Объявляет — bool bIsPrimariPresenceUserPlayingThisGame = false;
1173   Объявляет — FString PrimaryPresencePlatformStr;
1175   Если (USocialManager::ShouldReadPresenceFromOnlineServices() || ShouldReadUserInfoFromOnlineServices())
1177     Объявляет — using namespace UE::Online;
1179     Объявляет — const TOnlineResult<FGetCachedPresence>& GetCachedPresenceResult = GetFriendPresenceInfoV2(ESocialSubsystem::Primary);
1180     Если (GetCachedPresenceResult.IsOk())
1182       Объявляет — const TSharedRef<const FUserPresence> CachedPresence = GetCachedPresenceResult.GetOkValue().Presence;
1184       Записывает в bIsPrimaryPresenceValid значение true
1185       Записывает в bIsPrimaryPresenceUserOnline значение CachedPresence->Status != UE::Online::EUserPresenceStatus::Offline
1186       Записывает в bIsPrimariPresenceUserPlayingThisGame значение CachedPresence->GameStatus == UE::Online::EUserPresenceGameStatus::PlayingThisGame
1188       Если (const FPresenceProperty* PlatformAttribute = CachedPresence->Properties.Find(PLATFORM_ATTRIBUTE_KEY))
1190         Записывает в PrimaryPresencePlatformStr значение PlatformAttribute->Get<FString>()
1194   Иначе
1197     Объявляет — const FOnlineUserPresence* PrimaryPresence = GetFriendPresenceInfo(ESocialSubsystem::Primary);
1199     Записывает в bIsPrimaryPresenceValid значение PrimaryPresence != nullptr
1200     Если (bIsPrimaryPresenceValid)
1202       Записывает в bIsPrimaryPresenceUserOnline значение PrimaryPresence->bIsOnline
1203       Записывает в bIsPrimariPresenceUserPlayingThisGame значение PrimaryPresence->bIsPlayingThisGame
1204       Записывает в PrimaryPresencePlatformStr значение PrimaryPresence->GetPlatform()
1208   Объявляет — const FOnlineUserPresence* PlatformPresence = GetFriendPresenceInfo(ESocialSubsystem::Platform);
1212   Ветка препроцессора — #if !((defined(PLATFORM_SWITCH) && PLATFORM_SWITCH) || (defined(PLATFORM_SWITCH2) && PLATFORM_SWITCH2))
1213     Если (PlatformPresence && PlatformPresence->bIsOnline && PlatformPresence->bIsPlayingThisGame)
1216       Записывает в PlatformString значение IOnlineSubsystem::GetLocalPlatformName()
1218     Иначе
1218       Если (bIsPrimaryPresenceValid && bIsPrimaryPresenceUserOnline && bIsPrimariPresenceUserPlayingThisGame)
1221         Записывает в PlatformString значение PrimaryPresencePlatformStr
1223       Иначе
1223         Если (PlatformPresence && PlatformPresence->bIsOnline)
1226           Записывает в PlatformString значение IOnlineSubsystem::GetLocalPlatformName()
1228     Фрагмент с неоднозначным синтаксисом — else
1230   Если (bIsPrimaryPresenceValid && bIsPrimaryPresenceUserOnline)
1233     Записывает в PlatformString значение PrimaryPresencePlatformStr
1235   Иначе
1237     Вызывает UE_LOGF(LogOnline, VeryVerbose, "%ls - No Presence found for user, searching Party...", ANSI_TO_TCHAR(__FUNCTION__))
1238     Если (USocialParty* Party = GetOwningToolkit().GetSocialManager().GetPersistentParty())
1240       Если (UPartyMember* PartyMember = Party->GetPartyMember(GetUserId(ESocialSubsystem::Primary)))
1242         Объявляет — const FUserPlatform& PartyMemberPlatform = PartyMember->GetRepData().GetPlatformDataPlatform();
1243         Вызывает UE_LOGF(LogOnline, VeryVerbose, "%ls - Party Member Found for user! RepDataPlatform: %ls", ANSI_TO_TCHAR(__FUNCTION__), *PartyMemberPlatform.ToString())
1244         Если (PartyMemberPlatform.IsValid())
1246           Записывает в PlatformString значение PartyMemberPlatform
1251     Если (PlatformString.IsEmpty())
1259 Объявляет — FUserPlatform UserPlatform;
1260 Если (!PlatformString.IsEmpty())
1262   Записывает в UserPlatform значение MoveTemp(PlatformString)
1265 Возвращает UserPlatform
```

<a id="sym-543215"></a>

## USocialUser::GetPlatformIconMarkupTag

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1268 · function

```
FString USocialUser::GetPlatformIconMarkupTag(EPlatformIconDisplayRule DisplayRule) const
```

AST · строки 1268–1272

```
1270 Объявляет — FString DummyString;
1271 Возвращает GetPlatformIconMarkupTag(DisplayRule, DummyString)
```

<a id="sym-543216"></a>

## USocialUser::GetPlatformIconMarkupTag

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1274 · function

```
FString USocialUser::GetPlatformIconMarkupTag(EPlatformIconDisplayRule DisplayRule,FString & OutLegacyString) const
```

AST · строки 1274–1326

```
1276 Объявляет — const FUserPlatform UserPlatform = GetCurrentPlatform();
1277 Объявляет — const FUserPlatform LocalPlatform = FUserPlatform(IOnlineSubsystem::GetLocalPlatformName());
1279 Записывает в OutLegacyString значение UserPlatform
1280 Объявляет — FString MarkupTag = GetMarkupTagForPlatform(UserPlatform);
1282 Выбор ветви — switch (DisplayRule)
1284   Ветка EPlatformIconDisplayRule::Always
1285     Вызывает UE_LOGF(LogOnline, VeryVerbose, "    %ls - User: %ls - Returning Platform Tag %ls due to ALWAYS", ANSI_TO_TCHAR(__FUNCTION__), *GetDisplayName(), *MarkupTag)
1286     Возвращает MarkupTag
1287   Ветка EPlatformIconDisplayRule::AlwaysIfDifferent
1288     Вызывает UE_LOGF(LogOnline, VeryVerbose, "    %ls - User: %ls - CrossplayLocalPlatform? %d Returning %ls due to ALWAYSIFDIFFERENT", ANSI_TO_TCHAR(__FUNCTION__), *GetDisplayName(), UserPlatform.IsCrossplayWithLocalPlatform(), UserPlatform.IsCrossplayWithLocalPlatform() ? *MarkupTag : TEXT(""))
1289     Если (!UserPlatform.IsCrossplayWithLocalPlatform())
1291       Записывает в OutLegacyString значение TEXT("")
1292       Возвращает TEXT("")
1294     Возвращает MarkupTag
1295   Ветка EPlatformIconDisplayRule::Never
1296     Вызывает UE_LOG(LogOnline, VeryVerbose, TEXT("    %s - User: %s - Returning nothing due to NEVER"), ANSI_TO_TCHAR(__FUNCTION__), *GetDisplayName())
1297     Записывает в OutLegacyString значение TEXT("")
1298     Возвращает TEXT("")
1301 Если (DisplayRule == EPlatformIconDisplayRule::AlwaysWhenInCrossplayParty || DisplayRule == EPlatformIconDisplayRule::AlwaysIfDifferentWhenInCrossplayParty)
1304   Если (USocialParty* Party = GetOwningToolkit().GetSocialManager().GetPersistentParty())
1306     Если (!Party->IsCurrentlyCrossplaying())
1308       Вызывает UE_LOGF(LogOnline, VeryVerbose, "    %ls - User: %ls - Returning nothing due to Not Being In Crossplay with WHENINCROSSPLAYPARTY specified", ANSI_TO_TCHAR(__FUNCTION__), *GetDisplayName())
1309       Записывает в OutLegacyString значение TEXT("")
1310       Возвращает TEXT("")
1315 Объявляет — const bool bIsCrossplayWithMe = UserPlatform.IsCrossplayWithLocalPlatform();
1316 Если (DisplayRule == EPlatformIconDisplayRule::AlwaysWhenInCrossplayParty || (DisplayRule == EPlatformIconDisplayRule::AlwaysIfDifferentWhenInCrossplayParty && bIsCrossplayWithMe))
1319   Вызывает UE_LOGF(LogOnline, VeryVerbose, "    %ls - User: %ls - Returning Platform Tag %ls, DisplayRule: %d, bIsCrossplayWithMe: %d", ANSI_TO_TCHAR(__FUNCTION__), *GetDisplayName(), *MarkupTag, (int32)DisplayRule, bIsCrossplayWithMe)
1320   Возвращает MarkupTag
1323 Вызывает UE_LOGF(LogOnline, VeryVerbose, "    %ls - User: %ls - Returning nothing, likely due to AlwaysIfDifferentWhenInCrossplayParty and not being different, being in a Crossplay Party, and not being Different", ANSI_TO_TCHAR(__FUNCTION__), *GetDisplayName())
1324 Записывает в OutLegacyString значение TEXT("")
1325 Возвращает TEXT("")
```

<a id="sym-543217"></a>

## USocialUser::GetRichPresenceText

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1328 · function

```
void USocialUser::GetRichPresenceText(FText & OutRichPresence) const
```

AST · строки 1328–1378

```
1330 Если (IsBlocked())
1332   Записывает в OutRichPresence значение LOCTEXT("UserStatus_Blocked", "Blocked")
1334 Иначе
1334   Если (IsFriend() || IsLocalUser())
1336     Объявляет — bool bIsPrimaryPresenceStatusStrValid = false;
1337     Если (USocialManager::ShouldReadPresenceFromOnlineServices() || ShouldReadUserInfoFromOnlineServices())
1339       Объявляет — using namespace UE::Online;
1341       Объявляет — TOnlineResult<FGetCachedPresence> GetCachedPresenceResult = GetFriendPresenceInfoV2(ESocialSubsystem::Primary);
1342       Если (GetCachedPresenceResult.IsOk() && !GetCachedPresenceResult.GetOkValue().Presence->RichPresenceString.IsEmpty())
1344         Записывает в OutRichPresence значение FText::FromString(SanitizePresenceString(GetCachedPresenceResult.GetOkValue().Presence->RichPresenceString))
1345         Записывает в bIsPrimaryPresenceStatusStrValid значение true
1348     Иначе
1350       Объявляет — const FOnlineUserPresence* PrimaryPresence = GetFriendPresenceInfo(ESocialSubsystem::Primary);
1351       Если (PrimaryPresence && !PrimaryPresence->Status.StatusStr.IsEmpty())
1353         Записывает в OutRichPresence значение FText::FromString(SanitizePresenceString(PrimaryPresence->Status.StatusStr))
1354         Записывает в bIsPrimaryPresenceStatusStrValid значение true
1358     Если (!bIsPrimaryPresenceStatusStrValid)
1360       Объявляет — const FOnlineUserPresence* PlatformPresence = GetFriendPresenceInfo(ESocialSubsystem::Platform);
1361       Если (PlatformPresence && !PlatformPresence->Status.StatusStr.IsEmpty())
1363         Записывает в OutRichPresence значение FText::FromString(SanitizePresenceString(PlatformPresence->Status.StatusStr))
1365       Иначе
1367         Если (USocialManager::ShouldReadPresenceFromOnlineServices() || ShouldReadUserInfoFromOnlineServices())
1369           Записывает в OutRichPresence значение ToLocText(GetOnlineStatusV2())
1371         Иначе
1373           Записывает в OutRichPresence значение EOnlinePresenceState::ToLocText(GetOnlineStatus())
```

<a id="sym-543218"></a>

## USocialUser::IsRecentPlayer

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1380 · function

```
bool USocialUser::IsRecentPlayer(ESocialSubsystem SubsystemType) const
```

AST · строки 1380–1387

```
1382 Если (const FSubsystemUserInfo* SubsystemInfo = SubsystemInfoByType.Find(SubsystemType))
1384   Возвращает SubsystemInfo->RecentPlayerInfo.IsValid()
1386 Возвращает false
```

<a id="sym-543219"></a>

## USocialUser::IsRecentPlayer

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1389 · function

```
bool USocialUser::IsRecentPlayer() const
```

AST · строки 1389–1399

```
1391 Перебор — for (const TPair<ESocialSubsystem, FSubsystemUserInfo>& SubsystemInfoPair : SubsystemInfoByType)
1393   Если (SubsystemInfoPair.Value.RecentPlayerInfo.IsValid())
1395     Возвращает true
1398 Возвращает false
```

<a id="sym-543220"></a>

## USocialUser::IsBlocked

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1401 · function

```
bool USocialUser::IsBlocked(ESocialSubsystem SubsystemType) const
```

AST · строки 1401–1408

```
1403 Если (const FSubsystemUserInfo* SubsystemInfo = SubsystemInfoByType.Find(SubsystemType))
1405   Возвращает SubsystemInfo->IsBlocked()
1407 Возвращает false
```

<a id="sym-543221"></a>

## USocialUser::IsBlocked

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1410 · function

```
bool USocialUser::IsBlocked() const
```

AST · строки 1410–1420

```
1412 Перебор — for (const TPair<ESocialSubsystem, FSubsystemUserInfo>& SubsystemInfoPair : SubsystemInfoByType)
1414   Если (SubsystemInfoPair.Value.IsBlocked())
1416     Возвращает true
1419 Возвращает false
```

<a id="sym-543222"></a>

## USocialUser::IsOnline

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1422 · function

```
bool USocialUser::IsOnline() const
```

AST · строки 1422–1482

```
1425 Перебор — for (const TPair<ESocialSubsystem, FSubsystemUserInfo>& SubsystemInfoPair : SubsystemInfoByType)
1427   Если ((USocialManager::ShouldReadPresenceFromOnlineServices() || ShouldReadUserInfoFromOnlineServices()) && SubsystemInfoPair.Key == ESocialSubsystem::Primary)
1429     Объявляет — using namespace UE::Online;
1430     Объявляет — using namespace UE::OnlineFramework;
1432     Объявляет — FAccountId LocalUserAccountId, TargetAccountId;
1434     Объявляет — const FName& PresenceFrameworkInstance = USocialManager::GetPresenceFrameworkInstance();
1435     Объявляет — FCommonConfig CommonConfig(this);
1436     Объявляет — const FUniqueNetIdRepl& LocalUserNetId = GetOwningToolkit().GetLocalUserNetId(SubsystemInfoPair.Key);
1437     Если (LocalUserNetId.IsValid())
1439       Если (const FCommonAccountPtr LocalUserCommonAccountPtr = GetCommonAccountFromV1(CommonConfig, LocalUserNetId->AsShared(), GetFirstFrameworkInstanceName(LocalUserNetId)))
1441         Записывает в LocalUserAccountId значение LocalUserCommonAccountPtr->GetId(PresenceFrameworkInstance)
1445     Объявляет — const FUniqueNetIdRepl& UserId = SubsystemInfoPair.Value.GetUserId();
1446     Если (UserId.IsValid())
1448       Если (const FCommonAccountPtr CommonAccountPtr = GetCommonAccountFromV1(CommonConfig, UserId->AsShared(), GetFirstFrameworkInstanceName(UserId)))
1450         Записывает в TargetAccountId значение CommonAccountPtr->GetId(PresenceFrameworkInstance)
1454     Если (LocalUserAccountId.IsValid() && TargetAccountId.IsValid())
1456       Если (IOnlineServicesPtr OnlineServices = CommonConfig.GetServices(PresenceFrameworkInstance))
1458         Если (IPresencePtr Presence = OnlineServices->GetPresenceInterface())
1460           Объявляет — TOnlineResult<FGetCachedPresence> GetCachedPresenceResult = Presence->GetCachedPresence({ LocalUserAccountId, TargetAccountId });
1461           Если (GetCachedPresenceResult.IsOk())
1463             Возвращает GetCachedPresenceResult.GetOkValue().Presence->Status == EUserPresenceStatus::Online || GetCachedPresenceResult.GetOkValue().Presence->Status == EUserPresenceStatus::Away || GetCachedPresenceResult.GetOkValue().Presence->Status == EUserPresenceStatus::ExtendedAway || GetCachedPresenceResult.GetOkValue().Presence->Status == EUserPresenceStatus::DoNotDisturb
1472   Иначе
1474     Объявляет — const FOnlineUserPresence* PresenceInfo = SubsystemInfoPair.Value.GetPresenceInfo();
1475     Если (PresenceInfo && PresenceInfo->bIsOnline)
1477       Возвращает true
1481 Возвращает false
```

<a id="sym-543223"></a>

## USocialUser::IsPlayingThisGame

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1484 · function

```
bool USocialUser::IsPlayingThisGame() const
```

AST · строки 1484–1541

```
1486 Перебор — for (const TPair<ESocialSubsystem, FSubsystemUserInfo>& SubsystemInfoPair : SubsystemInfoByType)
1488   Если ((USocialManager::ShouldReadPresenceFromOnlineServices() || ShouldReadUserInfoFromOnlineServices()) && SubsystemInfoPair.Key == ESocialSubsystem::Primary)
1490     Объявляет — using namespace UE::Online;
1491     Объявляет — using namespace UE::OnlineFramework;
1493     Объявляет — FAccountId LocalUserAccountId, TargetAccountId;
1495     Объявляет — const FName& PresenceFrameworkInstance = USocialManager::GetPresenceFrameworkInstance();
1496     Объявляет — FCommonConfig CommonConfig(this);
1497     Объявляет — const FUniqueNetIdRepl& LocalUserNetId = GetOwningToolkit().GetLocalUserNetId(SubsystemInfoPair.Key);
1498     Если (LocalUserNetId.IsValid())
1500       Если (const FCommonAccountPtr LocalUserCommonAccountPtr = GetCommonAccountFromV1(CommonConfig, LocalUserNetId->AsShared(), GetFirstFrameworkInstanceName(LocalUserNetId)))
1502         Записывает в LocalUserAccountId значение LocalUserCommonAccountPtr->GetId(PresenceFrameworkInstance)
1506     Объявляет — const FUniqueNetIdRepl& UserId = SubsystemInfoPair.Value.GetUserId();
1507     Если (UserId.IsValid())
1509       Если (const FCommonAccountPtr CommonAccountPtr = GetCommonAccountFromV1(CommonConfig, UserId->AsShared(), GetFirstFrameworkInstanceName(UserId)))
1511         Записывает в TargetAccountId значение CommonAccountPtr->GetId(PresenceFrameworkInstance)
1515     Если (LocalUserAccountId.IsValid() && TargetAccountId.IsValid())
1517       Если (IOnlineServicesPtr OnlineServices = CommonConfig.GetServices(PresenceFrameworkInstance))
1519         Если (IPresencePtr Presence = OnlineServices->GetPresenceInterface())
1521           Объявляет — TOnlineResult<FGetCachedPresence> GetCachedPresenceResult = Presence->GetCachedPresence({ LocalUserAccountId, TargetAccountId });
1522           Если (GetCachedPresenceResult.IsOk())
1524             Объявляет — EUserPresenceGameStatus CachedGameStatus = GetCachedPresenceResult.GetOkValue().Presence->GameStatus;
1525             Возвращает CachedGameStatus == EUserPresenceGameStatus::PlayingThisGame
1531   Иначе
1533     Объявляет — const FOnlineUserPresence* PresenceInfo = SubsystemInfoPair.Value.GetPresenceInfo();
1534     Если (PresenceInfo && PresenceInfo->bIsPlayingThisGame)
1536       Возвращает true
1540 Возвращает false
```

<a id="sym-543224"></a>

## USocialUser::SetUserLocalAttribute

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1543 · function

```
bool USocialUser::SetUserLocalAttribute(ESocialSubsystem SubsystemType,const FString & AttrName,const FString & AttrValue)
```

AST · строки 1543–1551

```
1545 Объявляет — const FSubsystemUserInfo* SubsystemInfo = SubsystemInfoByType.Find(SubsystemType);
1546 Если (SubsystemInfo && SubsystemInfo->UserInfo.IsValid())
1548   Возвращает SubsystemInfo->UserInfo.Pin()->SetUserLocalAttribute(AttrName, AttrValue)
1550 Возвращает false
```

<a id="sym-543225"></a>

## USocialUser::GetUserAttribute

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1553 · function

```
bool USocialUser::GetUserAttribute(ESocialSubsystem SubsystemType,const FString & AttrName,FString & OutAttrValue) const
```

AST · строки 1553–1561

```
1555 Объявляет — const FSubsystemUserInfo* SubsystemInfo = SubsystemInfoByType.Find(SubsystemType);
1556 Если (SubsystemInfo && SubsystemInfo->UserInfo.IsValid())
1558   Возвращает SubsystemInfo->UserInfo.Pin()->GetUserAttribute(AttrName, OutAttrValue)
1560 Возвращает false
```

<a id="sym-543226"></a>

## USocialUser::HasAnyInteractionsAvailable

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1563 · function

```
bool USocialUser::HasAnyInteractionsAvailable() const
```

AST · строки 1563–1573

```
1565 Перебор — for (const FSocialInteractionHandle& Interaction : USocialManager::GetRegisteredInteractions())
1567   Если (Interaction.IsAvailable(*this))
1569     Возвращает true
1572 Возвращает false
```

<a id="sym-543227"></a>

## USocialUser::GetAllAvailableInteractions

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1575 · function

```
TArray<FSocialInteractionHandle> USocialUser::GetAllAvailableInteractions() const
```

AST · строки 1575–1588

```
1577 Объявляет — static TArray<FSocialInteractionHandle> AvailableInteractions;
1578 Вызывает AvailableInteractions.Reset()
1580 Перебор — for (const FSocialInteractionHandle& Interaction : USocialManager::GetRegisteredInteractions())
1582   Если (Interaction.IsAvailable(*this))
1584     Вызывает AvailableInteractions.Add(Interaction)
1587 Возвращает AvailableInteractions
```

<a id="sym-543228"></a>

## USocialUser::CanSendFriendInvite

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1590 · function

```
bool USocialUser::CanSendFriendInvite(ESocialSubsystem SubsystemType) const
```

AST · строки 1590–1603

```
1592 Если (SubsystemType == ESocialSubsystem::Platform)
1595   Объявляет — const FName PlatformOssName = USocialManager::GetSocialOssName(ESocialSubsystem::Platform);
1596   Если (PlatformOssName != PS4_SUBSYSTEM && !USocialSettings::IsSonyOSS(PlatformOssName) && PlatformOssName != TENCENT_SUBSYSTEM)
1598     Возвращает false
1602 Возвращает HasSubsystemInfo(SubsystemType) && !IsLocalUser() && !IsFriend(SubsystemType) && !IsBlocked(SubsystemType) && !IsFriendshipPending(SubsystemType)
```

<a id="sym-543229"></a>

## USocialUser::JoinParty

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1605 · function

```
void USocialUser::JoinParty(const FOnlinePartyTypeId & PartyTypeId,const FName & JoinMethod) const
```

AST · строки 1605–1618

```
1607 Объявляет — IOnlinePartyJoinInfoConstPtr SentInvite = GetSentPartyInvite(PartyTypeId);
1609 Вызывает GetOwningToolkit().GetSocialManager().JoinParty(*this, PartyTypeId, USocialManager::FOnJoinPartyAttemptComplete::CreateUObject(this, &USocialUser::OnJoinPartyComplete, PartyTypeId, SentInvite), JoinMethod)
1612 Если (SentInvite && !CVarSocialUserRemoveInvitationOnJoinPartyCompleteEnabled.GetValueOnAnyThread())
1614   Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
1615   Вызывает PartyInterface->ClearInvitations(*GetOwningToolkit().GetLocalUserNetId(ESocialSubsystem::Primary), *GetUserId(ESocialSubsystem::Primary), nullptr)
1616   Вызывает OnPartyInviteAcceptedInternal(PartyTypeId, *SentInvite)
```

<a id="sym-543230"></a>

## USocialUser::OnJoinPartyComplete

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1620 · function

```
void USocialUser::OnJoinPartyComplete(const FJoinPartyResult & JoinPartyResult,FOnlinePartyTypeId PartyTypeId,IOnlinePartyJoinInfoConstPtr SentInvite) const
```

AST · строки 1620–1628

```
1622 Если (SentInvite && CVarSocialUserRemoveInvitationOnJoinPartyCompleteEnabled.GetValueOnAnyThread() && JoinPartyResult.GetResult() != EJoinPartyCompletionResult::NoResponse)
1624   Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
1625   Вызывает PartyInterface->ClearInvitations(*GetOwningToolkit().GetLocalUserNetId(ESocialSubsystem::Primary), *GetUserId(ESocialSubsystem::Primary), nullptr)
1626   Вызывает OnPartyInviteAcceptedInternal(PartyTypeId, *SentInvite)
```

<a id="sym-543231"></a>

## USocialUser::RejectPartyInvite

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1630 · function

```
void USocialUser::RejectPartyInvite(const FOnlinePartyTypeId & PartyTypeId)
```

AST · строки 1630–1638

```
1632 Если (HasSentPartyInvite(PartyTypeId))
1634   Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
1635   Вызывает PartyInterface->RejectInvitation(*GetOwningToolkit().GetLocalUserNetId(ESocialSubsystem::Primary), *GetUserId(ESocialSubsystem::Primary))
1636   Вызывает OnPartyInviteRejectedInternal(PartyTypeId)
```

<a id="sym-543232"></a>

## USocialUser::HasBeenInvitedToParty

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1640 · function

```
bool USocialUser::HasBeenInvitedToParty(const FOnlinePartyTypeId & PartyTypeId) const
```

AST · строки 1640–1647

```
1642 Если (USocialParty* Party = GetOwningToolkit().GetSocialManager().GetParty(PartyTypeId))
1644   Возвращает Party->HasUserBeenInvited(*this)
1646 Возвращает false
```

<a id="sym-543233"></a>

## USocialUser::CanInviteToParty

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1649 · function

```
bool USocialUser::CanInviteToParty(const FOnlinePartyTypeId & PartyTypeId) const
```

AST · строки 1649–1658

```
1651 Если (!IsBlocked())
1653   Объявляет — const USocialParty* Party = GetOwningToolkit().GetSocialManager().GetParty(PartyTypeId);
1654   Возвращает Party && Party->CanInviteUser(*this)
1657 Возвращает false
```

<a id="sym-543234"></a>

## USocialUser::InviteToParty

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1660 · function

```
bool USocialUser::InviteToParty(const FOnlinePartyTypeId & PartyTypeId,const ESocialPartyInviteMethod InviteMethod,const FString & MetaData) const
```

AST · строки 1660–1667

```
1662 Если (USocialParty* Party = GetOwningToolkit().GetSocialManager().GetParty(PartyTypeId))
1664   Возвращает Party->TryInviteUser(*this, InviteMethod, MetaData)
1666 Возвращает false
```

<a id="sym-543235"></a>

## USocialUser::BlockUser

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1669 · function

```
bool USocialUser::BlockUser(ESocialSubsystem Subsystem) const
```

AST · строки 1669–1685

```
1671 Если (IOnlineSubsystem* Oss = GetOwningToolkit().GetSocialOss(Subsystem))
1673   Объявляет — IOnlineFriendsPtr FriendsInterface = Oss->GetFriendsInterface();
1674   Если (FriendsInterface.IsValid())
1676     Объявляет — FUniqueNetIdPtr UniqueNetId = GetUserId(Subsystem).GetUniqueNetId();
1677     Если (UniqueNetId.IsValid())
1679       Возвращает FriendsInterface->BlockPlayer(GetOwningToolkit().GetLocalUserNum(), *UniqueNetId.Get())
1684 Возвращает false
```

<a id="sym-543236"></a>

## USocialUser::UnblockUser

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1687 · function

```
bool USocialUser::UnblockUser(ESocialSubsystem Subsystem) const
```

AST · строки 1687–1703

```
1689 Если (IOnlineSubsystem* Oss = GetOwningToolkit().GetSocialOss(Subsystem))
1691   Объявляет — IOnlineFriendsPtr FriendsInterface = Oss->GetFriendsInterface();
1692   Если (FriendsInterface.IsValid())
1694     Объявляет — FUniqueNetIdPtr UniqueNetId = GetUserId(Subsystem).GetUniqueNetId();
1695     Если (UniqueNetId.IsValid())
1697       Возвращает FriendsInterface->UnblockPlayer(GetOwningToolkit().GetLocalUserNum(), *UniqueNetId.Get())
1702 Возвращает false
```

<a id="sym-543237"></a>

## USocialUser::GetPartyMember

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1705 · function

```
UPartyMember * USocialUser::GetPartyMember(const FOnlinePartyTypeId & PartyTypeId) const
```

AST · строки 1705–1712

```
1707 Если (const USocialParty* Party = GetOwningToolkit().GetSocialManager().GetParty(PartyTypeId))
1709   Возвращает Party->GetPartyMember(GetUserId(ESocialSubsystem::Primary))
1711 Возвращает nullptr
```

<a id="sym-543238"></a>

## USocialUser::ToDebugString

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1714 · function

```
FString USocialUser::ToDebugString() const
```

AST · строки 1714–1722

```
1716 Ветка препроцессора — #if UE_BUILD_SHIPPING
1717   Возвращает GetUserId(ESocialSubsystem::Primary).ToDebugString()
1718   Ветка препроцессора — #else
1720     Возвращает FString::Printf(TEXT("%s (%s)"), *GetDisplayName(), *GetUserId(ESocialSubsystem::Primary).ToDebugString())
```

<a id="sym-543239"></a>

## USocialUser::WithContext

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1724 · function

```
void USocialUser::WithContext(const TMap<FString,FString> & InAnalyticsContext,void (* Func)(USocialUser &))
```

AST · строки 1724–1730

```
1726 Объявляет — TMap<FString, FString> PreviousContext = MoveTemp(AnalyticsContext);
1727 Записывает в AnalyticsContext значение InAnalyticsContext
1728 Вызывает Func(*this)
1729 Записывает в AnalyticsContext значение MoveTemp(PreviousContext)
```

<a id="sym-543240"></a>

## USocialUser::SendFriendInvite

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1732 · function

```
bool USocialUser::SendFriendInvite(ESocialSubsystem SubsystemType)
```

AST · строки 1732–1735

```
1734 Возвращает GetOwningToolkit().TrySendFriendInvite(*this, SubsystemType)
```

<a id="sym-543241"></a>

## USocialUser::AcceptFriendInvite

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1737 · function

```
bool USocialUser::AcceptFriendInvite(ESocialSubsystem SocialSubsystem) const
```

AST · строки 1737–1740

```
1739 Возвращает GetOwningToolkit().AcceptFriendInvite(*this, SocialSubsystem)
```

<a id="sym-543242"></a>

## USocialUser::RejectFriendInvite

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1742 · function

```
bool USocialUser::RejectFriendInvite(ESocialSubsystem SocialSubsystem) const
```

AST · строки 1742–1752

```
1744 Если (GetFriendInviteStatus(SocialSubsystem) == EInviteStatus::PendingInbound)
1746   Объявляет — IOnlineFriendsPtr FriendsInterface = GetOwningToolkit().GetSocialOss(SocialSubsystem)->GetFriendsInterface();
1747   Вызывает check(FriendsInterface.IsValid())
1749   Возвращает FriendsInterface->RejectInvite(GetOwningToolkit().GetLocalUserNum(), *GetUserId(SocialSubsystem), EFriendsLists::ToString(EFriendsLists::Default))
1751 Возвращает false
```

<a id="sym-543243"></a>

## USocialUser::EndFriendship

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1754 · function

```
bool USocialUser::EndFriendship(ESocialSubsystem SocialSubsystem) const
```

AST · строки 1754–1764

```
1756 Если (IsFriend(SocialSubsystem))
1758   Объявляет — IOnlineFriendsPtr FriendsInterface = GetOwningToolkit().GetSocialOss(SocialSubsystem)->GetFriendsInterface();
1759   Вызывает check(FriendsInterface.IsValid())
1761   Возвращает FriendsInterface->DeleteFriend(GetOwningToolkit().GetLocalUserNum(), *GetUserId(SocialSubsystem), EFriendsLists::ToString(EFriendsLists::Default))
1763 Возвращает false
```

<a id="sym-543244"></a>

## USocialUser::CheckPartyJoinability

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1766 · function

```
FJoinPartyResult USocialUser::CheckPartyJoinability(const FOnlinePartyTypeId & PartyTypeId,bool bCheckPlatformSession) const
```

AST · строки 1766–1769

```
1768 Возвращает GetOwningToolkit().GetSocialManager().ValidateJoinTarget(*this, PartyTypeId, USocialManager::FValidateJoinTargetOptions{ .bCheckPlatformSession = bCheckPlatformSession, .bIsActivelyJoining = false })
```

<a id="sym-543245"></a>

## USocialUser::ShowPlatformProfile

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1771 · function

```
bool USocialUser::ShowPlatformProfile()
```

AST · строки 1771–1784

```
1773 Объявляет — const FUniqueNetIdRepl LocalUserPlatformId = GetOwningToolkit().GetLocalUserNetId(ESocialSubsystem::Platform);
1774 Объявляет — const FUniqueNetIdRepl PlatformId = GetUserId(ESocialSubsystem::Platform);
1775 Если (LocalUserPlatformId.IsValid() && PlatformId.IsValid())
1777   Объявляет — const IOnlineExternalUIPtr ExternalUI = Online::GetExternalUIInterface(GetWorld(), USocialManager::GetSocialOssName(ESocialSubsystem::Platform));
1778   Если (ExternalUI.IsValid())
1780     Возвращает ExternalUI->ShowProfileUI(*LocalUserPlatformId, *PlatformId)
1783 Возвращает false
```

<a id="sym-543246"></a>

## USocialUser::HandlePartyInviteReceived

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1786 · function

```
void USocialUser::HandlePartyInviteReceived(const IOnlinePartyJoinInfo & Invite)
```

AST · строки 1786–1790

```
1788 Вызывает ReceivedPartyInvites.Emplace(Invite.AsShared())
1789 Вызывает GetOwningToolkit().NotifyPartyInviteReceived(*this, Invite)
```

<a id="sym-543247"></a>

## USocialUser::HandlePartyInviteRemoved

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1792 · function

```
void USocialUser::HandlePartyInviteRemoved(const IOnlinePartyJoinInfo & Invite,EPartyInvitationRemovedReason Reason)
```

AST · строки 1792–1796

```
1794 Вызывает ReceivedPartyInvites.Remove(Invite.AsShared())
1795 Вызывает GetOwningToolkit().NotifyPartyInviteRemoved(*this, Invite)
```

<a id="sym-543248"></a>

## USocialUser::HandleRequestToJoinReceived

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1798 · function

```
void USocialUser::HandleRequestToJoinReceived(const IOnlinePartyRequestToJoinInfo & Request)
```

Передаёт управление NotifyRequestToJoinReceived с аргументами Request. Сам вызов записан как отдельная инструкция.

AST · строки 1798–1801

```
1800 Вызывает NotifyRequestToJoinReceived(Request)
```

<a id="sym-543249"></a>

## USocialUser::HandleRequestToJoinRemoved

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1803 · function

```
void USocialUser::HandleRequestToJoinRemoved(const IOnlinePartyRequestToJoinInfo & Request,EPartyRequestToJoinRemovedReason Reason)
```

Передаёт управление NotifyRequestToJoinRemoved с аргументами Request, Reason. Сам вызов записан как отдельная инструкция.

AST · строки 1803–1806

```
1805 Вызывает NotifyRequestToJoinRemoved(Request, Reason)
```

<a id="sym-543250"></a>

## USocialUser::RequestToJoinParty

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1808 · function

```
void USocialUser::RequestToJoinParty(const FName & JoinMethod)
```

AST · строки 1808–1814

```
1810 Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
1811 Объявляет — FPartyInvitationRecipient Recipient(*GetUserId(ESocialSubsystem::Primary));
1812 Записывает в Recipient.PlatformData значение GetRequestToJoinMetadata(JoinMethod.ToString())
1813 Вызывает PartyInterface->RequestToJoinParty(*GetOwningToolkit().GetLocalUserNetId(ESocialSubsystem::Primary), IOnlinePartySystem::GetPrimaryPartyTypeId(), Recipient, FOnRequestToJoinPartyComplete::CreateUObject(this, &USocialUser::HandlePartyRequestToJoinSent, JoinMethod, Recipient.PlatformData))
```

<a id="sym-543251"></a>

## USocialUser::GetRequestToJoinMetadata

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1816 · function

```
FString USocialUser::GetRequestToJoinMetadata(const FString & ExistingMetadata)
```

AST · строки 1816–1819

```
1818 Возвращает ExistingMetadata
```

<a id="sym-543252"></a>

## USocialUser::AcceptRequestToJoinParty

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1821 · function

```
void USocialUser::AcceptRequestToJoinParty() const
```

AST · строки 1821–1829

```
1823 Если (USocialParty* Party = GetOwningToolkit().GetSocialManager().GetParty(IOnlinePartySystem::GetPrimaryPartyTypeId()))
1825   Вызывает Party->TryInviteUser(*this, ESocialPartyInviteMethod::AcceptRequestToJoin, TEXT("RequestToJoin"))
1826   Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
1827   Вызывает PartyInterface->ClearRequestToJoinParty(*GetOwningToolkit().GetLocalUserNetId(ESocialSubsystem::Primary), Party->GetPartyId(), *GetUserId(ESocialSubsystem::Primary), EPartyRequestToJoinRemovedReason::Accepted)
```

<a id="sym-543253"></a>

## USocialUser::DismissRequestToJoinParty

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1831 · function

```
void USocialUser::DismissRequestToJoinParty() const
```

AST · строки 1831–1838

```
1833 Если (USocialParty* Party = GetOwningToolkit().GetSocialManager().GetParty(IOnlinePartySystem::GetPrimaryPartyTypeId()))
1835   Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
1836   Вызывает PartyInterface->ClearRequestToJoinParty(*GetOwningToolkit().GetLocalUserNetId(ESocialSubsystem::Primary), Party->GetPartyId(), *GetUserId(ESocialSubsystem::Primary), EPartyRequestToJoinRemovedReason::Dismissed)
```

<a id="sym-543254"></a>

## USocialUser::HandlePartyRequestToJoinSent

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1840 · function

```
void USocialUser::HandlePartyRequestToJoinSent(const FUniqueNetId & LocalUserId,const FUniqueNetId & PartyLeaderId,const FDateTime & ExpiresAt,const ERequestToJoinPartyCompletionResult Result,FName JoinMethod,FString Metadata)
```

AST с фрагментами · строки 1840–1851

```
1842 Вызывает UE_LOGF(LogParty, VeryVerbose, "%ls - User [%ls] sent a join request to [%ls] with result[%ls]", ANSI_TO_TCHAR(__FUNCTION__), *LocalUserId.ToDebugString(), *PartyLeaderId.ToDebugString(), ToString(Result))
1844 Если (Result == ERequestToJoinPartyCompletionResult::Succeeded)
1846   Вызывает GetOwningToolkit().OnPartyRequestToJoinSent().Broadcast(*this)
1848 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS HandlePartyRequestToJoinSent(LocalUserId, PartyLeaderId, ExpiresAt, Result, JoinMethod);
1850 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-543255"></a>

## USocialUser::HandlePartyRequestToJoinSent

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1853 · function

```
void USocialUser::HandlePartyRequestToJoinSent(const FUniqueNetId & LocalUserId,const FUniqueNetId & PartyLeaderId,const FDateTime & ExpiresAt,const ERequestToJoinPartyCompletionResult Result,FName JoinMethod)
```

AST · строки 1853–1855

```
1854 Пустое тело функции.
```

<a id="sym-543256"></a>

## USocialUser::GetPartyJoinInfo

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1857 · function

```
TSharedPtr<const IOnlinePartyJoinInfo> USocialUser::GetPartyJoinInfo(const FOnlinePartyTypeId & PartyTypeId) const
```

AST · строки 1857–1885

```
1859 Объявляет — TSharedPtr<const IOnlinePartyJoinInfo> JoinInfo = nullptr;
1861 Если (IOnlinePartyPtr PartyInterface = Online::GetPartyInterface(GetWorld()))
1863   Объявляет — const FUniqueNetIdRepl LocalUserId = GetOwningToolkit().GetLocalUserNetId(ESocialSubsystem::Primary);
1864   Объявляет — const FUniqueNetIdRepl UserId = GetUserId(ESocialSubsystem::Primary);
1865   Если (ensure(LocalUserId.IsValid()) && ensure(UserId.IsValid()))
1867     Записывает в JoinInfo значение PartyInterface->GetAdvertisedParty(*LocalUserId, *UserId, PartyTypeId)
1872 Если (!JoinInfo.IsValid())
1874   Перебор — for (const IOnlinePartyJoinInfoConstRef& Invite : ReceivedPartyInvites)
1876     Если (Invite->GetPartyTypeId() == PartyTypeId)
1878       Записывает в JoinInfo значение Invite
1879       Выходит из ближайшего цикла или switch — break;
1884 Возвращает JoinInfo
```

<a id="sym-543257"></a>

## USocialUser::HasSentPartyInvite

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1887 · function

```
bool USocialUser::HasSentPartyInvite(const FOnlinePartyTypeId & PartyTypeId) const
```

AST · строки 1887–1897

```
1889 Перебор — for (const IOnlinePartyJoinInfoConstRef& Invite : ReceivedPartyInvites)
1891   Если (Invite->GetPartyTypeId() == PartyTypeId)
1893     Возвращает true
1896 Возвращает false
```

<a id="sym-543258"></a>

## USocialUser::GetSentPartyInvite

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1899 · function

```
IOnlinePartyJoinInfoConstPtr USocialUser::GetSentPartyInvite(const FOnlinePartyTypeId & PartyTypeId) const
```

AST · строки 1899–1909

```
1901 Перебор — for (const IOnlinePartyJoinInfoConstRef& Invite : ReceivedPartyInvites)
1903   Если (Invite->GetPartyTypeId() == PartyTypeId)
1905     Возвращает Invite
1908 Возвращает nullptr
```

<a id="sym-543259"></a>

## USocialUser::GetUserId

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1911 · function

```
FUniqueNetIdRepl USocialUser::GetUserId(ESocialSubsystem SubsystemType) const
```

AST · строки 1911–1918

```
1913 Если (const FSubsystemUserInfo* SubsystemInfo = SubsystemInfoByType.Find(SubsystemType))
1915   Возвращает SubsystemInfo->GetUserId()
1917 Возвращает FUniqueNetIdRepl()
```

<a id="sym-543260"></a>

## USocialUser::GetRelevantSubsystems

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1920 · function

```
TArray<ESocialSubsystem> USocialUser::GetRelevantSubsystems() const
```

AST · строки 1920–1925

```
1922 Объявляет — TArray<ESocialSubsystem> OutSubsystemTypes;
1923 Вызывает SubsystemInfoByType.GenerateKeyArray(OutSubsystemTypes)
1924 Возвращает OutSubsystemTypes
```

<a id="sym-543261"></a>

## USocialUser::HasSubsystemInfo

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1927 · function

```
bool USocialUser::HasSubsystemInfo(const TSet<ESocialSubsystem> & SubsystemTypes,bool bRequireAll)
```

AST · строки 1927–1947

```
1929 Если (SubsystemTypes.Num() > 0)
1931   Перебор — for (ESocialSubsystem Subsystem : SubsystemTypes)
1933     Объявляет — const bool bHasInfo = SubsystemInfoByType.Contains(Subsystem);
1934     Если (bHasInfo && !bRequireAll)
1936       Возвращает true
1938     Иначе
1938       Если (bRequireAll && !bHasInfo)
1940         Возвращает false
1944   Возвращает bRequireAll
1946 Возвращает false
```

<a id="sym-543262"></a>

## USocialUser::HasSubsystemInfo

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1949 · function

```
bool USocialUser::HasSubsystemInfo(ESocialSubsystem Subsystem) const
```

Возвращает результат SubsystemInfoByType.Contains с аргументами Subsystem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1949–1952

```
1951 Возвращает SubsystemInfoByType.Contains(Subsystem)
```

<a id="sym-543263"></a>

## USocialUser::NotifyUserUnblocked

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1954 · function

```
void USocialUser::NotifyUserUnblocked(ESocialSubsystem SubsystemType)
```

AST · строки 1954–1966

```
1956 Если (FSubsystemUserInfo* SubsystemInfo = SubsystemInfoByType.Find(SubsystemType))
1959   Если (SubsystemInfo->BlockedPlayerInfo.IsValid())
1961     Вызывает UE_LOGF(LogParty, Log, "SocialUser [%ls] has been unblocked on [%ls], but still has valid blocked player info. Possible leak via hard ref somewhere.",*ToDebugString(), ToString(SubsystemType))
1962     Вызывает SubsystemInfo->BlockedPlayerInfo.Reset()
1964   Вызывает OnBlockedStatusChanged().Broadcast(SubsystemType, false)
```

<a id="sym-543264"></a>

## USocialUser::NotifyFriendInviteRemoved

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1968 · function

```
void USocialUser::NotifyFriendInviteRemoved(ESocialSubsystem SubsystemType)
```

AST · строки 1968–1980

```
1970 Если (FSubsystemUserInfo* SubsystemInfo = SubsystemInfoByType.Find(SubsystemType))
1973   Если (SubsystemInfo->FriendInfo.IsValid())
1975     Вызывает UE_LOGF(LogParty, Log, "SocialUser [%ls] has cancelled a friend invite on [%ls], but still has valid friend info. Possible leak via hard ref somewhere.", *ToDebugString(), ToString(SubsystemType))
1976     Вызывает SubsystemInfo->FriendInfo.Reset()
1978   Вызывает OnFriendInviteRemoved().Broadcast(SubsystemType)
```

<a id="sym-543265"></a>

## USocialUser::NotifyUserUnfriended

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1982 · function

```
void USocialUser::NotifyUserUnfriended(ESocialSubsystem SubsystemType)
```

AST · строки 1982–1994

```
1984 Если (FSubsystemUserInfo* SubsystemInfo = SubsystemInfoByType.Find(SubsystemType))
1987   Если (SubsystemInfo->FriendInfo.IsValid())
1989     Вызывает UE_LOGF(LogParty, Log, "SocialUser [%ls] has been unfriended on [%ls], but still has valid friend info. Possible leak via hard ref somewhere.", *ToDebugString(), ToString(SubsystemType))
1990     Вызывает SubsystemInfo->FriendInfo.Reset()
1992   Вызывает OnFriendRemoved().Broadcast(SubsystemType)
```

<a id="sym-543266"></a>

## USocialUser::EstablishOssInfo

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 1996 · function

```
void USocialUser::EstablishOssInfo(const TSharedRef<FOnlineFriend> & InFriendInfo,ESocialSubsystem SubsystemType)
```

AST · строки 1996–2017

```
1998 Объявляет — FSubsystemUserInfo& SubsystemInfo = FindOrCreateSubsystemInfo(InFriendInfo->GetUserId(), SubsystemType);
2000 Если (InFriendInfo != SubsystemInfo.FriendInfo)
2005   Записывает в SubsystemInfo.FriendInfo значение InFriendInfo
2008   Если (USocialManager::ShouldReadPresenceFromOnlineServices())
2010     Вызывает OnPresenceChangedInternalV2(SubsystemType)
2012   Иначе
2014     Вызывает OnPresenceChangedInternal(SubsystemType)
```

<a id="sym-543267"></a>

## USocialUser::EstablishOssInfo

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 2019 · function

```
void USocialUser::EstablishOssInfo(const TSharedRef<FOnlineBlockedPlayer> & InBlockedPlayerInfo,ESocialSubsystem SubsystemType)
```

AST · строки 2019–2031

```
2021 Объявляет — FSubsystemUserInfo& SubsystemInfo = FindOrCreateSubsystemInfo(InBlockedPlayerInfo->GetUserId(), SubsystemType);
2023 Если (InBlockedPlayerInfo != SubsystemInfo.BlockedPlayerInfo)
2025   Вызывает UE_CLOGF(SubsystemInfo.BlockedPlayerInfo.IsValid(), LogParty, Warning, "SocialUser [%ls] is establishing new blocked player info on [%ls], but the existing info is still valid.", *ToDebugString(), ToString(SubsystemType))
2028   Записывает в SubsystemInfo.BlockedPlayerInfo значение InBlockedPlayerInfo
2029   Вызывает OnBlockedStatusChanged().Broadcast(SubsystemType, true)
```

<a id="sym-543268"></a>

## USocialUser::EstablishOssInfo

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 2033 · function

```
void USocialUser::EstablishOssInfo(const TSharedRef<FOnlineRecentPlayer> & InRecentPlayerInfo,ESocialSubsystem SubsystemType)
```

AST · строки 2033–2044

```
2035 Объявляет — FSubsystemUserInfo& SubsystemInfo = FindOrCreateSubsystemInfo(InRecentPlayerInfo->GetUserId(), SubsystemType);
2037 Если (InRecentPlayerInfo != SubsystemInfo.RecentPlayerInfo)
2039   Вызывает UE_CLOGF(SubsystemInfo.RecentPlayerInfo.IsValid(), LogParty, Warning, "SocialUser [%ls] is establishing new recent player info on [%ls], but the existing info is still valid.", *ToDebugString(), ToString(SubsystemType))
2042   Записывает в SubsystemInfo.RecentPlayerInfo значение InRecentPlayerInfo
```

<a id="sym-543269"></a>

## USocialUser::Debug_RandomizePresence

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 2047 · function

```
void USocialUser::Debug_RandomizePresence()
```

AST · строки 2047–2052

```
2049 Записывает в bDebug_IsPresenceArtificial значение true
2050 Записывает в Debug_RandomPresence значение static_cast<EOnlinePresenceState::Type>(FMath::RandRange((int32)EOnlinePresenceState::Online, (int32)EOnlinePresenceState::Away))
2051 Записывает в Debug_RandomPresenceV2 значение static_cast<UE::Online::EUserPresenceStatus>(FMath::RandRange((int32)UE::Online::EUserPresenceStatus::Offline, (int32)UE::Online::EUserPresenceStatus::Unknown))
```

<a id="sym-543270"></a>

## USocialUser::OnPresenceChangedInternalV2

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 2055 · function

```
void USocialUser::OnPresenceChangedInternalV2(ESocialSubsystem SubsystemType)
```

AST · строки 2055–2058

```
2057 Вызывает OnUserPresenceChanged().Broadcast(SubsystemType)
```

<a id="sym-543271"></a>

## USocialUser::OnPresenceChangedInternal

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 2060 · function

```
void USocialUser::OnPresenceChangedInternal(ESocialSubsystem SubsystemType)
```

AST · строки 2060–2063

```
2062 Вызывает OnUserPresenceChanged().Broadcast(SubsystemType)
```

<a id="sym-543272"></a>

## USocialUser::OnPartyInviteAcceptedInternal

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 2065 · function

```
void USocialUser::OnPartyInviteAcceptedInternal(const FOnlinePartyTypeId & PartyTypeId,const IOnlinePartyJoinInfo & Invite) const
```

AST с фрагментами · строки 2065–2073

```
2068 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnPartyInviteAcceptedInternal(PartyTypeId);
2070 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OnPartyInviteAccepted().Broadcast();
```

<a id="sym-543273"></a>

## USocialUser::OnPartyInviteRejectedInternal

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 2075 · function

```
void USocialUser::OnPartyInviteRejectedInternal(const FOnlinePartyTypeId & PartyTypeId) const
```

AST · строки 2075–2078

```
2077 Вызывает OnPartyInviteRejected().Broadcast()
```

<a id="sym-543274"></a>

## USocialUser::NotifyPresenceChanged

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 2080 · function

```
void USocialUser::NotifyPresenceChanged(ESocialSubsystem SubsystemType)
```

AST · строки 2080–2090

```
2082 Если (USocialManager::ShouldReadPresenceFromOnlineServices())
2084   Вызывает OnPresenceChangedInternalV2(SubsystemType)
2086 Иначе
2088   Вызывает OnPresenceChangedInternal(SubsystemType)
```

<a id="sym-543275"></a>

## USocialUser::SetSubsystemId

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 2092 · function

```
void USocialUser::SetSubsystemId(ESocialSubsystem SubsystemType,const FUniqueNetIdRepl & SubsystemId)
```

AST · строки 2092–2182

```
2094 Если (ensure(!SubsystemInfoByType.Contains(SubsystemType)) && ensure(SubsystemId.IsValid()))
2096   Вызывает SubsystemInfoByType.Add(SubsystemType, FSubsystemUserInfo(SubsystemId))
2098   Объявляет — USocialToolkit& OwningToolkit = GetOwningToolkit();
2099   Вызывает OwningToolkit.NotifySubsystemIdEstablished(*this, SubsystemType, SubsystemId)
2102   Объявляет — IOnlineSubsystem* OSS = OwningToolkit.GetSocialOss(SubsystemType);
2103   Если (ensure(OSS))
2105     Объявляет — IOnlineUserPtr UserInterface = OSS->GetUserInterface();
2106     Если (UserInterface.IsValid())
2108       Объявляет — TSharedPtr<FOnlineUser> UserInfo = UserInterface->GetUserInfo(OwningToolkit.GetLocalUserNum(), *SubsystemId);
2110       Если (UserInfo.IsValid() && !IsLocalUser())
2112         Вызывает SetUserInfo(SubsystemType, UserInfo.ToSharedRef())
2114       Иначе
2116         Вызывает UE_LOGF(LogParty, VeryVerbose, "SocialUser [%ls] querying user info on subsystem [%ls]", *ToDebugString(), ToString(SubsystemType))
2120         Объявляет — auto QueryCompleteHandler = FSocialQuery_UserInfo::FOnQueryComplete::CreateUObject(this, &USocialUser::HandleQueryUserInfoComplete);
2121         Вызывает FSocialQueryManager::AddUserId<FSocialQuery_UserInfo>(OwningToolkit, SubsystemType, SubsystemId.GetUniqueNetId().ToSharedRef(), QueryCompleteHandler)
2122         Операция — NumPendingQueries++
2128   Если (SubsystemType == ESocialSubsystem::Primary)
2130     Объявляет — auto QueryUserInfoV2 = [WeakThis = TWeakObjectPtr<USocialUser>(this)]() { if (USocialUser* StrongThis = WeakThis.Get()) { if(StrongThis->ShouldReadUserInfoFromOnlineServices()) { using namespace UE::OnlineFramework; UE_LOGF(LogParty, VeryVerbose, "SocialUser [%ls] querying user info on services [%ls]", *StrongThis->ToDebugString(), ToString(ESocialSubsystem::Primary)); const FUniqueNetIdRepl UserId = StrongThis->GetUserId(ESocialSubsystem::Primary); if (UserId.IsValid()) { FCommonConfig CommonConfig(StrongThis); if (const FCommonAccountPtr CommonAccountPtr = GetCommonAccountFromV1(CommonConfig, UserId->AsShared(), GetFirstFrameworkInstanceName(UserId))) { UE::Online::FAccountId AccountId = CommonAccountPtr->GetId(USocialManager::GetPresenceFrameworkInstance()); if (AccountId.IsValid()) { // No valid user info exists on this subsystem, so queue up a query for it FSocialQuery_UserInfoV2::FOnQueryComplete QueryCompleteHandler = FSocialQuery_UserInfoV2::FOnQueryComplete::CreateUObject(StrongThis, &USocialUser::HandleQueryUserInfoV2Complete); FSocialQueryManager::AddUserId<FSocialQuery_UserInfoV2>(StrongThis->GetOwningToolkit(), ESocialSubsystem::Primary, AccountId, QueryCompleteHandler); if (!StrongThis->bIsInitialized) { StrongThis->NumPendingQueries++; } } } } } } };
2165     Если (!OnReadUserInfoV2CVarChanged.IsValid())
2167       Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("onlineframework.party.shouldreaduserinfofromonlineservices")))
2169         Записывает в OnReadUserInfoV2CVarChanged значение CVar->OnChangedDelegate().AddWeakLambda(this, [QueryUserInfoV2](IConsoleVariable*) { QueryUserInfoV2(); })
2176     Если (ShouldReadUserInfoFromOnlineServices())
2178       Вызывает QueryUserInfoV2()
```

<a id="sym-543276"></a>

## USocialUser::SetSubsystemId::__anon085325ae0402

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 2131 · function

```
USocialUser::SetSubsystemId::__anon085325ae0402()
```

Лямбда AST · строки 2131–2162

```
2130 Захват лямбды — [WeakThis = TWeakObjectPtr<USocialUser>(this)]
2132 Если (USocialUser* StrongThis = WeakThis.Get())
2134   Если (StrongThis->ShouldReadUserInfoFromOnlineServices())
2136     Объявляет — using namespace UE::OnlineFramework;
2138     Вызывает UE_LOGF(LogParty, VeryVerbose, "SocialUser [%ls] querying user info on services [%ls]", *StrongThis->ToDebugString(), ToString(ESocialSubsystem::Primary))
2140     Объявляет — const FUniqueNetIdRepl UserId = StrongThis->GetUserId(ESocialSubsystem::Primary);
2141     Если (UserId.IsValid())
2143       Объявляет — FCommonConfig CommonConfig(StrongThis);
2144       Если (const FCommonAccountPtr CommonAccountPtr = GetCommonAccountFromV1(CommonConfig, UserId->AsShared(), GetFirstFrameworkInstanceName(UserId)))
2146         Объявляет — UE::Online::FAccountId AccountId = CommonAccountPtr->GetId(USocialManager::GetPresenceFrameworkInstance());
2147         Если (AccountId.IsValid())
2150           Объявляет — FSocialQuery_UserInfoV2::FOnQueryComplete QueryCompleteHandler = FSocialQuery_UserInfoV2::FOnQueryComplete::CreateUObject(StrongThis, &USocialUser::HandleQueryUserInfoV2Complete);
2151           Вызывает FSocialQueryManager::AddUserId<FSocialQuery_UserInfoV2>(StrongThis->GetOwningToolkit(), ESocialSubsystem::Primary, AccountId, QueryCompleteHandler)
2153           Если (!StrongThis->bIsInitialized)
2155             Операция — StrongThis->NumPendingQueries++
```

<a id="sym-543277"></a>

## USocialUser::SetSubsystemId::__anon085325ae0502

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 2170 · function

```
USocialUser::SetSubsystemId::__anon085325ae0502(IConsoleVariable*)
```

Лямбда AST · строки 2170–2172

```
2169 Захват лямбды — [QueryUserInfoV2]
2171 Вызывает QueryUserInfoV2()
```

<a id="sym-543278"></a>

## USocialUser::SetUserInfo

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 2184 · function

```
void USocialUser::SetUserInfo(ESocialSubsystem SubsystemType,const TSharedRef<FOnlineUser> & UserInfo)
```

AST · строки 2184–2230

```
2186 Объявляет — FSubsystemUserInfo& SubsystemInfo = SubsystemInfoByType.FindChecked(SubsystemType);
2187 Записывает в SubsystemInfo.UserInfo значение UserInfo
2189 Если (SubsystemType == ESocialSubsystem::Primary)
2192   Перебор — for (ESocialSubsystem Subsystem : USocialManager::GetDefaultSubsystems())
2195     Если (!SubsystemInfoByType.Contains(Subsystem))
2197       Если (IOnlineSubsystem* MissingOSS = GetOwningToolkit().GetSocialOss(Subsystem))
2199         Если (const FSocialPlatformDescription* PlatformDescription = USocialSettings::GetSocialPlatformDescriptionForOnlineSubsystem(MissingOSS->GetSubsystemName()))
2201           Если (!PlatformDescription->ExternalAccountType.IsEmpty())
2203             Объявляет — const FString SubsystemIdKey = FString::Printf(TEXT("%s:id"), *PlatformDescription->ExternalAccountType);
2204             Объявляет — FString SubsystemIdStr;
2205             Если (UserInfo->GetUserAttribute(SubsystemIdKey, SubsystemIdStr) && !SubsystemIdStr.IsEmpty())
2207               Объявляет — const FString IdPrefix = USocialSettings::GetUniqueIdEnvironmentPrefix(Subsystem);
2208               Если (!IdPrefix.IsEmpty())
2211                 Вызывает SubsystemIdStr.RemoveFromStart(IdPrefix)
2214               Объявляет — FUniqueNetIdRepl SubsystemId = MissingOSS->GetIdentityInterface()->CreateUniquePlayerId(SubsystemIdStr);
2215               Если (SubsystemId.IsValid())
2217                 Вызывает SetSubsystemId(Subsystem, SubsystemId)
2219               Иначе
2221                 Вызывает UE_LOGF(LogParty, Error, "SocialUser [%ls] Failed to create SubsystemId for SubsystemType: [%ls] SubsystemIdKey [%ls] IdPrefix: [%ls] SubsystemIdStr: [%ls] for OnlineUser [%ls]", *ToDebugString(), ToString(SubsystemType), *SubsystemIdKey, *IdPrefix, *SubsystemIdStr, *UserInfo->GetUserId()->ToDebugString())
```

<a id="sym-543279"></a>

## USocialUser::SetupCommonAccount

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 2232 · function

```
TFuture<void> USocialUser::SetupCommonAccount()
```

AST · строки 2232–2235

```
2234 Возвращает MakeFulfilledPromise<void>().GetFuture()
```

<a id="sym-543280"></a>

## USocialUser::ShouldSpecifyDisplayNameServicesProvider

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 2237 · function

```
bool USocialUser::ShouldSpecifyDisplayNameServicesProvider(const FSubsystemUserInfo * SubsystemInfo) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2237–2241

```
2240 Возвращает true
```

<a id="sym-543281"></a>

## USocialUser::HandleQueryUserInfoComplete

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 2243 · function

```
void USocialUser::HandleQueryUserInfoComplete(ESocialSubsystem SubsystemType,bool bWasSuccessful,const TSharedPtr<FOnlineUser> & UserInfo)
```

AST · строки 2243–2254

```
2245 Операция — --NumPendingQueries
2247 Если (UserInfo.IsValid())
2249   Вызывает SetUserInfo(SubsystemType, UserInfo.ToSharedRef())
2252 Вызывает UE_LOGF(LogParty, VeryVerbose, "User [%ls] finished querying user info on subsystem [%ls] with result [%d]. [%d] queries still pending.", *ToDebugString(), ToString(SubsystemType), bWasSuccessful, NumPendingQueries)
2253 Вызывает TryBroadcastInitializationComplete()
```

<a id="sym-543282"></a>

## USocialUser::HandleQueryUserInfoV2Complete

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 2256 · function

```
void USocialUser::HandleQueryUserInfoV2Complete(ESocialSubsystem SubsystemType,bool bWasSuccessful,const TValueOrError<TSharedRef<UE::Online::FUserInfo>,UE::Online::FOnlineError> & Result)
```

AST · строки 2256–2262

```
2258 Операция — --NumPendingQueries
2260 Вызывает UE_LOGF(LogParty, VeryVerbose, "User [%ls] finished querying user info on services [%ls] with result [%d]. [%d] queries still pending.", *ToDebugString(), ToString(SubsystemType), bWasSuccessful, NumPendingQueries)
2261 Вызывает TryBroadcastInitializationComplete()
```

<a id="sym-543283"></a>

## USocialUser::HandleSetNicknameComplete

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 2264 · function

```
void USocialUser::HandleSetNicknameComplete(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnlineError & Error)
```

AST · строки 2264–2271

```
2266 Если (!Error.WasSuccessful())
2268   Вызывает UE_LOGF(LogOnline, Log, "Set nickname request failed for user: %ls with error message: %ls", *FriendId.ToDebugString(), *Error.GetErrorMessage().ToString())
2270 Вызывает OnSetNicknameCompleted().Broadcast(Error.GetErrorMessage())
```

<a id="sym-543284"></a>

## USocialUser::SanitizePresenceString

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 2273 · function

```
FString USocialUser::SanitizePresenceString(FString InString) const
```

AST · строки 2273–2276

```
2275 Возвращает InString
```

<a id="sym-543285"></a>

## USocialUser::PopulateSortParameterList

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUser.cpp, строка 2278 · function

```
void USocialUser::PopulateSortParameterList(TArray<int64> & OutSortParams) const
```

AST · строки 2278–2287

```
2280 Объявляет — const int32 TotalSortParams = 3;
2281 Вызывает OutSortParams.Reset(TotalSortParams)
2284 Вызывает OutSortParams.Add(GetCustomSortValuePrimary())
2285 Вызывает OutSortParams.Add(GetCustomSortValueSecondary())
2286 Вызывает OutSortParams.Add(GetCustomSortValueTertiary())
```

<a id="sym-543286"></a>

## FSocialUserList::CreateUserList

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 10 · function

```
TSharedRef<FSocialUserList> FSocialUserList::CreateUserList(const USocialToolkit & InOwnerToolkit,const FSocialUserListConfig & InConfig)
```

AST · строки 10–15

```
12 Объявляет — TSharedRef<FSocialUserList> NewList = MakeShareable(new FSocialUserList(InOwnerToolkit, InConfig));
13 Вызывает NewList->InitializeList()
14 Возвращает NewList
```

<a id="sym-543287"></a>

## FSocialUserList::FSocialUserList

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 17 · function

```
FSocialUserList::FSocialUserList(const USocialToolkit & InOwnerToolkit,const FSocialUserListConfig & InConfig)
```

AST · строки 17–29

```
18 Инициализирует — : OwnerToolkit(&InOwnerToolkit) , ListConfig(InConfig)
21 Если (HasPresenceFilters() && ListConfig.RequiredPresenceFlags != ESocialUserStateFlags::SameParty && ListConfig.ForbiddenPresenceFlags != ESocialUserStateFlags::SameParty && ListConfig.RelationshipType != ESocialRelationship::Any && ListConfig.RelationshipType != ESocialRelationship::AnyWithLocal && ListConfig.RelationshipType != ESocialRelationship::Friend && ListConfig.RelationshipType != ESocialRelationship::PartyInvite)
27   Вызывает UE_LOGF(LogParty, Error, "A user list with friend presence filters can only ever track friends. No users will ever appear in this list.")
```

<a id="sym-543288"></a>

## FSocialUserList::InitializeList

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 31 · function

```
void FSocialUserList::InitializeList()
```

AST · строки 31–86

```
33 Вызывает check(OwnerToolkit.IsValid())
36 Выбор ветви — switch (ListConfig.RelationshipType)
38   Ветка ESocialRelationship::FriendInviteReceived
39     Вызывает OwnerToolkit->OnFriendInviteReceived().AddSP(this, &FSocialUserList::HandleFriendInviteReceived)
40   Ветка ESocialRelationship::FriendInviteSent
41     Вызывает OwnerToolkit->OnFriendshipEstablished().AddSP(this, &FSocialUserList::HandleFriendshipEstablished)
42     Выходит из ближайшего цикла или switch — break;
43   Ветка ESocialRelationship::PartyInvite
44     Вызывает OwnerToolkit->OnPartyInviteReceived().AddSP(this, &FSocialUserList::HandlePartyInviteReceived)
45     Вызывает OwnerToolkit->OnPartyInviteRemoved().AddSP(this, &FSocialUserList::HandlePartyInviteRemoved)
46     Выходит из ближайшего цикла или switch — break;
47   Ветка ESocialRelationship::Friend
48     Вызывает OwnerToolkit->OnFriendshipEstablished().AddSP(this, &FSocialUserList::HandleFriendshipEstablished)
49     Выходит из ближайшего цикла или switch — break;
50   Ветка ESocialRelationship::RecentPlayer
51     Вызывает OwnerToolkit->OnRecentPlayerAdded().AddSP(this, &FSocialUserList::HandleRecentPlayerAdded)
52     Вызывает OwnerToolkit->OnFriendshipEstablished().AddSP(this, &FSocialUserList::HandleFriendshipEstablished)
53     Выходит из ближайшего цикла или switch — break;
54   Ветка ESocialRelationship::SuggestedFriend
55     Вызывает OwnerToolkit->OnFriendshipEstablished().AddSP(this, &FSocialUserList::HandleFriendshipEstablished)
56     Выходит из ближайшего цикла или switch — break;
57   Ветка ESocialRelationship::JoinRequest
58     Вызывает OwnerToolkit->OnPartyRequestToJoinReceived().AddSP(this, &FSocialUserList::HandleRequestToJoinReceived)
59     Вызывает OwnerToolkit->OnPartyRequestToJoinRemoved().AddSP(this, &FSocialUserList::HandleRequestToJoinRemoved)
60     Выходит из ближайшего цикла или switch — break;
63 Вызывает OwnerToolkit->OnToolkitReset().AddSP(this, &FSocialUserList::HandleOwnerToolkitReset)
64 Вызывает OwnerToolkit->OnUserBlocked().AddSP(this, &FSocialUserList::HandleUserBlocked)
67 Вызывает check(Users.Num() == 0)
68 Перебор — for (USocialUser* User : OwnerToolkit->GetAllUsers())
70   Вызывает check(User)
71   Вызывает TryAddUserFast(*User)
74 Если (EnumHasAnyFlags(ListConfig.ForbiddenPresenceFlags, ESocialUserStateFlags::SameParty) || EnumHasAnyFlags(ListConfig.RequiredPresenceFlags, ESocialUserStateFlags::SameParty))
77   Вызывает OwnerToolkit->GetSocialManager().OnPartyJoined().AddSP(this, &FSocialUserList::HandlePartyJoined)
78   Если (USocialParty* PersistentParty = OwnerToolkit->GetSocialManager().GetPersistentParty())
80     Вызывает HandlePartyJoined(*PersistentParty)
84 Записывает в AutoUpdatePeriod значение USocialSettings::GetUserListAutoUpdateRate()
85 Вызывает SetAllowAutoUpdate(ListConfig.bAutoUpdate)
```

<a id="sym-543289"></a>

## FSocialUserList::UpdateNow

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 88 · function

```
void FSocialUserList::UpdateNow()
```

Передаёт управление UpdateListInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает UpdateListInternal()
```

<a id="sym-543290"></a>

## FSocialUserList::SetAllowAutoUpdate

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 93 · function

```
void FSocialUserList::SetAllowAutoUpdate(bool bIsEnabled)
```

AST · строки 93–107

```
95 Операция — bIsEnabled ? AutoUpdateRequests++ : AutoUpdateRequests--
96 Записывает в AutoUpdateRequests значение FMath::Max(AutoUpdateRequests, 0)
98 Если (AutoUpdateRequests == 0 && UpdateTickerHandle.IsValid())
100   Вызывает FTSTicker::RemoveTicker(UpdateTickerHandle)
101   Вызывает UpdateTickerHandle.Reset()
103 Иначе
103   Если (bIsEnabled && !UpdateTickerHandle.IsValid())
105     Записывает в UpdateTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSP(this, &FSocialUserList::HandleAutoUpdateList), AutoUpdatePeriod)
```

<a id="sym-543291"></a>

## FSocialUserList::SetAllowSortDuringUpdate

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 109 · function

```
void FSocialUserList::SetAllowSortDuringUpdate(bool bIsEnabled)
```

Выполняет присваивание ListConfig.bSortDuringUpdate из bIsEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–112

```
111 Записывает в ListConfig.bSortDuringUpdate значение bIsEnabled
```

<a id="sym-543292"></a>

## FSocialUserList::HasPresenceFilters

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 114 · function

```
bool FSocialUserList::HasPresenceFilters() const
```

AST · строки 114–117

```
116 Возвращает ListConfig.RequiredPresenceFlags != ESocialUserStateFlags::None || ListConfig.ForbiddenPresenceFlags != ESocialUserStateFlags::None
```

<a id="sym-543293"></a>

## FSocialUserList::HandleOwnerToolkitReset

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 119 · function

```
void FSocialUserList::HandleOwnerToolkitReset()
```

AST · строки 119–143

```
121 Объявляет — const bool bTriggerChangeEvent = Users.Num() > 0;
123 Перебор — for (TWeakObjectPtr<USocialUser> UserPtr : Users)
125   Если (USocialUser* User = UserPtr.Get(); ensureMsgf(User, TEXT("Encountered a nullptr entry in FSocialUserList::Users array!")))
127     Вызывает OnUserRemoved().Broadcast(*User)
130 Вызывает Users.Reset()
131 Вызывает PendingAdds.Reset()
132 Вызывает PendingRemovals.Reset()
133 Вызывает UsersWithDirtyPresence.Reset()
134 Если (bTriggerChangeEvent)
136   Вызывает OnUpdateComplete().Broadcast()
139 Если (OwnerToolkit.IsValid())
141   Вызывает OwnerToolkit->GetSocialManager().OnPartyJoined().RemoveAll(this)
```

<a id="sym-543294"></a>

## FSocialUserList::HandlePartyInviteReceived

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 145 · function

```
void FSocialUserList::HandlePartyInviteReceived(USocialUser & InvitingUser)
```

AST · строки 145–149

```
147 Вызывает TryAddUser(InvitingUser)
148 Вызывает UpdateListInternal()
```

<a id="sym-543295"></a>

## FSocialUserList::HandlePartyInviteRemoved

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 151 · function

```
void FSocialUserList::HandlePartyInviteRemoved(USocialUser & InvitingUser)
```

AST · строки 151–155

```
153 Вызывает TryRemoveUser(InvitingUser)
154 Вызывает UpdateListInternal()
```

<a id="sym-543296"></a>

## FSocialUserList::HandlePartyInviteHandled

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 157 · function

```
void FSocialUserList::HandlePartyInviteHandled(USocialUser * InvitingUser)
```

AST · строки 157–161

```
159 Вызывает TryRemoveUser(*InvitingUser)
160 Вызывает UpdateListInternal()
```

<a id="sym-543297"></a>

## FSocialUserList::HandleFriendInviteReceived

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 163 · function

```
void FSocialUserList::HandleFriendInviteReceived(USocialUser & User,ESocialSubsystem SubsystemType)
```

AST · строки 163–167

```
165 Вызывает TryAddUser(User)
166 Вызывает UpdateListInternal()
```

<a id="sym-543298"></a>

## FSocialUserList::HandleFriendInviteRemoved

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 169 · function

```
void FSocialUserList::HandleFriendInviteRemoved(ESocialSubsystem SubsystemType,USocialUser * User)
```

AST · строки 169–173

```
171 Вызывает TryRemoveUser(*User)
172 Вызывает UpdateListInternal()
```

<a id="sym-543299"></a>

## FSocialUserList::HandleFriendshipEstablished

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 175 · function

```
void FSocialUserList::HandleFriendshipEstablished(USocialUser & NewFriend,ESocialSubsystem SubsystemType,bool bIsNewRelationship)
```

AST · строки 175–189

```
177 Если (ListConfig.RelationshipType == ESocialRelationship::Friend || ListConfig.RelationshipType == ESocialRelationship::FriendInviteReceived)
180   Вызывает TryAddUser(NewFriend)
183 Если (ListConfig.RelationshipType != ESocialRelationship::Friend)
186   Вызывает TryRemoveUser(NewFriend)
187   Вызывает UpdateListInternal()
```

<a id="sym-543300"></a>

## FSocialUserList::HandleFriendRemoved

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 191 · function

```
void FSocialUserList::HandleFriendRemoved(ESocialSubsystem SubsystemType,USocialUser * User)
```

AST · строки 191–195

```
193 Вызывает TryRemoveUser(*User)
194 Вызывает UpdateListInternal()
```

<a id="sym-543301"></a>

## FSocialUserList::HandleUserBlocked

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 197 · function

```
void FSocialUserList::HandleUserBlocked(USocialUser & BlockedUser,ESocialSubsystem SubsystemType,bool bIsNewRelationship)
```

AST · строки 197–210

```
199 Если (ListConfig.RelationshipType == ESocialRelationship::BlockedPlayer)
201   Вызывает TryAddUser(BlockedUser)
203 Иначе
206   Вызывает TryRemoveUser(BlockedUser)
209 Вызывает UpdateListInternal()
```

<a id="sym-543302"></a>

## FSocialUserList::HandleUserBlockStatusChanged

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 212 · function

```
void FSocialUserList::HandleUserBlockStatusChanged(ESocialSubsystem SubsystemType,bool bIsBlocked,USocialUser * User)
```

AST · строки 212–219

```
214 Если (!bIsBlocked)
216   Вызывает TryRemoveUser(*User)
217   Вызывает UpdateListInternal()
```

<a id="sym-543303"></a>

## FSocialUserList::HandleRecentPlayerAdded

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 221 · function

```
void FSocialUserList::HandleRecentPlayerAdded(USocialUser & AddedUser,ESocialSubsystem SubsystemType,bool bIsNewRelationship)
```

Передаёт управление TryAddUser с аргументами AddedUser. Сам вызов записан как отдельная инструкция.

AST · строки 221–224

```
223 Вызывает TryAddUser(AddedUser)
```

<a id="sym-543304"></a>

## FSocialUserList::HandleRecentPlayerRemoved

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 226 · function

```
void FSocialUserList::HandleRecentPlayerRemoved(USocialUser & RemovedUser,ESocialSubsystem SubsystemType)
```

Передаёт управление TryRemoveUser с аргументами RemovedUser. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает TryRemoveUser(RemovedUser)
```

<a id="sym-543305"></a>

## FSocialUserList::HandleUserPresenceChanged

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 231 · function

```
void FSocialUserList::HandleUserPresenceChanged(ESocialSubsystem SubsystemType,USocialUser * User)
```

Передаёт управление MarkUserAsDirty с аргументами *User. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает MarkUserAsDirty(*User)
```

<a id="sym-543306"></a>

## FSocialUserList::HandleUserGameSpecificStatusChanged

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 236 · function

```
void FSocialUserList::HandleUserGameSpecificStatusChanged(USocialUser * User)
```

AST · строки 236–240

```
238 Вызывает MarkUserAsDirty(*User)
239 Вызывает UpdateNow()
```

<a id="sym-543307"></a>

## FSocialUserList::HandleRequestToJoinReceived

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 242 · function

```
void FSocialUserList::HandleRequestToJoinReceived(USocialUser & SocialUser,IOnlinePartyRequestToJoinInfoConstRef Request)
```

AST · строки 242–246

```
244 Вызывает TryAddUser(SocialUser)
245 Вызывает UpdateListInternal()
```

<a id="sym-543308"></a>

## FSocialUserList::HandleRequestToJoinRemoved

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 248 · function

```
void FSocialUserList::HandleRequestToJoinRemoved(USocialUser & SocialUser,IOnlinePartyRequestToJoinInfoConstRef Request,EPartyRequestToJoinRemovedReason Reason)
```

AST · строки 248–252

```
250 Вызывает TryRemoveUser(SocialUser)
251 Вызывает UpdateListInternal()
```

<a id="sym-543309"></a>

## FSocialUserList::MarkUserAsDirty

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 254 · function

```
void FSocialUserList::MarkUserAsDirty(USocialUser & User)
```

AST · строки 254–259

```
257 Вызывает UsersWithDirtyPresence.Add(&User)
258 Записывает в bNeedsSort значение true
```

<a id="sym-543310"></a>

## FSocialUserList::TryAddUser

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 261 · function

```
void FSocialUserList::TryAddUser(USocialUser & User)
```

AST · строки 261–272

```
263 Если (!PendingAdds.Contains(&User) && (!Users.Contains(&User) || PendingRemovals.Contains(&User)))
265   Вызывает TryAddUserFast(User)
267 Иначе
270   Записывает в bNeedsSort значение true
```

<a id="sym-543311"></a>

## FSocialUserList::TryAddUserFast

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 274 · function

```
void FSocialUserList::TryAddUserFast(USocialUser & User)
```

AST · строки 274–348

```
276 Объявляет — bool bCanAdd = false;
278 Объявляет — TArray<ESocialSubsystem> ActiveRelationshipSubsystems = User.GetRelationshipSubsystems(ListConfig.RelationshipType);
279 Перебор — for (ESocialSubsystem RelationshipSubsystem : ActiveRelationshipSubsystems)
282   Если (ListConfig.ForbiddenSubsystems.Contains(RelationshipSubsystem))
285     Завершает вызов без значения
287   Иначе
287     Если (!bCanAdd && ListConfig.RelevantSubsystems.Contains(RelationshipSubsystem))
290       Если ((HasPresenceFilters() || ListConfig.OnCustomFilterUser.IsBound()) && !User.OnUserPresenceChanged().IsBoundToObject(this))
292         Вызывает User.OnUserPresenceChanged().AddSP(this, &FSocialUserList::HandleUserPresenceChanged, &User)
295       Если (ListConfig.GameSpecificStatusFilters.Num() > 0)
297         Если (!User.OnUserGameSpecificStatusChanged().IsBoundToObject(this))
299           Вызывает User.OnUserGameSpecificStatusChanged().AddSP(this, &FSocialUserList::HandleUserGameSpecificStatusChanged, &User)
304       Если (EvaluateUserPresence(User, RelationshipSubsystem))
307         Записывает в bCanAdd значение ListConfig.OnCustomFilterUser.IsBound() ? ListConfig.OnCustomFilterUser.Execute(User) : true
311         Перебор — for (TFunction<bool(const USocialUser&)> CustomFilterFunction : ListConfig.GameSpecificStatusFilters)
313           Если (!bCanAdd)
315             Выходит из ближайшего цикла или switch — break;
317           Обновляет bCanAdd операцией &= с CustomFilterFunction(User)
323 Если (bCanAdd)
327   Выбор ветви — switch (ListConfig.RelationshipType)
329     Ветка ESocialRelationship::FriendInviteReceived
330     Ветка ESocialRelationship::FriendInviteSent
331       Вызывает User.OnFriendInviteRemoved().AddSP(this, &FSocialUserList::HandleFriendInviteRemoved, &User)
332       Выходит из ближайшего цикла или switch — break;
333     Ветка ESocialRelationship::PartyInvite
335       Вызывает User.OnPartyInviteAccepted().AddSP(this, &FSocialUserList::HandlePartyInviteHandled, &User)
336       Вызывает User.OnPartyInviteRejected().AddSP(this, &FSocialUserList::HandlePartyInviteHandled, &User)
337     Ветка ESocialRelationship::Friend
338       Вызывает User.OnFriendRemoved().AddSP(this, &FSocialUserList::HandleFriendRemoved, &User)
339       Выходит из ближайшего цикла или switch — break;
340     Ветка ESocialRelationship::BlockedPlayer
341       Вызывает User.OnBlockedStatusChanged().AddSP(this, &FSocialUserList::HandleUserBlockStatusChanged, &User)
342       Выходит из ближайшего цикла или switch — break;
345   Вызывает PendingRemovals.Remove(&User)
346   Вызывает PendingAdds.Add(&User)
```

<a id="sym-543312"></a>

## FSocialUserList::TryRemoveUser

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 350 · function

```
void FSocialUserList::TryRemoveUser(USocialUser & User)
```

AST · строки 350–356

```
352 Если (!PendingRemovals.Contains(&User) && (Users.Contains(&User) || PendingAdds.Contains(&User)))
354   Вызывает TryRemoveUserFast(User)
```

<a id="sym-543313"></a>

## FSocialUserList::TryRemoveUserFast

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 358 · function

```
void FSocialUserList::TryRemoveUserFast(USocialUser & User)
```

AST · строки 358–409

```
360 Объявляет — bool bUnbindFromPresenceUpdates = true;
361 Объявляет — bool bRemoveUser = true;
362 Объявляет — TArray<ESocialSubsystem> ActiveRelationshipSubsystems = User.GetRelationshipSubsystems(ListConfig.RelationshipType);
363 Перебор — for (ESocialSubsystem RelationshipSubsystem : ActiveRelationshipSubsystems)
365   Если (ListConfig.ForbiddenSubsystems.Contains(RelationshipSubsystem))
367     Записывает в bRemoveUser значение true
368     Выходит из ближайшего цикла или switch — break;
370   Иначе
370     Если (bRemoveUser && ListConfig.RelevantSubsystems.Contains(RelationshipSubsystem))
372       Записывает в bUnbindFromPresenceUpdates значение false
373       Если (EvaluateUserPresence(User, RelationshipSubsystem))
376         Записывает в bRemoveUser значение ListConfig.OnCustomFilterUser.IsBound() ? !ListConfig.OnCustomFilterUser.Execute(User) : false
380         Если (!bRemoveUser)
382           Перебор — for (TFunction<bool(const USocialUser&)> CustomFilterFunction : ListConfig.GameSpecificStatusFilters)
384             Обновляет bRemoveUser операцией |= с !CustomFilterFunction(User)
391 Если (bRemoveUser)
393   Вызывает PendingAdds.Remove(&User)
394   Вызывает PendingRemovals.Add(&User)
397   Вызывает User.OnFriendInviteRemoved().RemoveAll(this)
398   Вызывает User.OnPartyInviteAccepted().RemoveAll(this)
399   Вызывает User.OnPartyInviteRejected().RemoveAll(this)
400   Вызывает User.OnBlockedStatusChanged().RemoveAll(this)
402   Если (bUnbindFromPresenceUpdates)
405     Вызывает User.OnUserPresenceChanged().RemoveAll(this)
406     Вызывает User.OnUserGameSpecificStatusChanged().RemoveAll(this)
```

<a id="sym-543314"></a>

## FSocialUserList::EvaluateUserPresence

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 411 · function

```
bool FSocialUserList::EvaluateUserPresence(const USocialUser & User,ESocialSubsystem SubsystemType)
```

AST · строки 411–474

```
413 Если (HasPresenceFilters())
415   Объявляет — bool bIsOnline = false;
416   Объявляет — bool bIsPlayingThisGame = false;
417   Объявляет — bool bInSameParty = false;
419   Если (USocialManager::ShouldReadPresenceFromOnlineServices() && SubsystemType == ESocialSubsystem::Primary)
421     Объявляет — using namespace UE::Online;
423     Объявляет — const TOnlineResult<FGetCachedPresence>& GetCachedPresenceResult = User.GetFriendPresenceInfoV2(SubsystemType);
424     Если (GetCachedPresenceResult.IsOk())
426       Объявляет — const TSharedRef<const FUserPresence> CachedPresence = GetCachedPresenceResult.GetOkValue().Presence;
427       Записывает в bIsOnline значение CachedPresence->Status != UE::Online::EUserPresenceStatus::Offline
428       Записывает в bIsPlayingThisGame значение CachedPresence->GameStatus == UE::Online::EUserPresenceGameStatus::PlayingThisGame
431   Иначе
433     Если (const FOnlineUserPresence* UserPresence = User.GetFriendPresenceInfo(SubsystemType))
435       Записывает в bIsOnline значение UserPresence->bIsOnline
436       Записывает в bIsPlayingThisGame значение UserPresence->bIsPlayingThisGame
440   Если (OwnerToolkit.IsValid())
442     Если (const USocialParty* CurrentParty = OwnerToolkit->GetSocialManager().GetPersistentParty())
444       Записывает в bInSameParty значение CurrentParty->ContainsUser(User)
447     Ветка препроцессора — #if WITH_EDITOR || !UE_BUILD_SHIPPING
448       Если (OwnerToolkit->Debug_IsRandomlyChangingPresence())
450         Если (USocialManager::ShouldReadPresenceFromOnlineServices())
452           Записывает в bIsOnline значение User.GetOnlineStatusV2() != UE::Online::EUserPresenceStatus::Offline
454         Иначе
456           Записывает в bIsOnline значение User.GetOnlineStatus() != EOnlinePresenceState::Offline
459         Записывает в bIsOnline значение User.GetOnlineStatus() != EOnlinePresenceState::Offline
460         Записывает в bIsPlayingThisGame значение bIsOnline
465   Возвращает EvaluatePresenceFlag(bIsOnline, ESocialUserStateFlags::Online) && EvaluatePresenceFlag(bIsPlayingThisGame, ESocialUserStateFlags::SameApp) && EvaluatePresenceFlag(bInSameParty, ESocialUserStateFlags::SameParty)
473 Возвращает true
```

<a id="sym-543315"></a>

## FSocialUserList::EvaluatePresenceFlag

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 476 · function

```
bool FSocialUserList::EvaluatePresenceFlag(bool bPresenceValue,ESocialUserStateFlags Flag) const
```

AST · строки 476–490

```
478 Если (EnumHasAnyFlags(ListConfig.RequiredPresenceFlags, Flag))
481   Возвращает bPresenceValue
483 Иначе
483   Если (EnumHasAnyFlags(ListConfig.ForbiddenPresenceFlags, Flag))
486     Возвращает !bPresenceValue
489 Возвращает true
```

<a id="sym-543316"></a>

## FUserSortData::FUserSortData

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 495 · function

```
FUserSortData::FUserSortData(USocialUser * InUser,EOnlinePresenceState::Type InStatus,bool InPlayingThisGame,FString InDisplayName,TSharedRef<const TArray<int64>> InSortParams)
```

AST · строки 495–501

```
496 Инициализирует — : User(InUser) , OnlineStatus(InStatus) , PlayingThisGame(InPlayingThisGame) , DisplayName(MoveTemp(InDisplayName)) , SortParams(InSortParams)
501 Пустое тело функции.
```

<a id="sym-543317"></a>

## FUserSortData::FUserSortData

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 503 · function

```
FUserSortData::FUserSortData(USocialUser * InUser,UE::Online::EUserPresenceStatus InStatus,bool InPlayingThisGame,FString InDisplayName,TSharedRef<const TArray<int64>> InSortParams)
```

AST · строки 503–509

```
504 Инициализирует — : User(InUser) , OnlineStatusV2(InStatus) , PlayingThisGame(InPlayingThisGame) , DisplayName(MoveTemp(InDisplayName)) , SortParams(InSortParams)
509 Пустое тело функции.
```

<a id="sym-543318"></a>

## FUserSortData::operator <

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 518 · function

```
bool FUserSortData::operator <(const FUserSortData & OtherSortData) const
```

AST · строки 518–555

```
521 Если ((OnlineStatus.IsSet() && *OnlineStatus == *OtherSortData.OnlineStatus) || (OnlineStatusV2.IsSet() && *OnlineStatusV2 == *OtherSortData.OnlineStatusV2))
523   Если (PlayingThisGame == OtherSortData.PlayingThisGame)
525     Если (SortParams.IsValid() && OtherSortData.SortParams.IsValid() && SortParams->Num() == OtherSortData.SortParams->Num())
527       Цикл — for (int32 SortIndex = 0; SortIndex < SortParams->Num() && SortIndex < OtherSortData.SortParams->Num(); ++SortIndex)
529         Если ((*SortParams)[SortIndex] != (*OtherSortData.SortParams)[SortIndex])
532           Возвращает (*SortParams)[SortIndex] > (*OtherSortData.SortParams)[SortIndex]
537       Возвращает DisplayName < OtherSortData.DisplayName
539     Иначе
542       Возвращает DisplayName < OtherSortData.DisplayName
545   Иначе
547     Возвращает PlayingThisGame > OtherSortData.PlayingThisGame
550 Иначе
553   Возвращает OnlineStatus.IsSet() ? *OnlineStatus < *OtherSortData.OnlineStatus : OnlineStatusV2.IsSet() ? *OnlineStatusV2 < *OtherSortData.OnlineStatusV2 : false
```

<a id="sym-543319"></a>

## FSocialUserList::HandleAutoUpdateList

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 558 · function

```
bool FSocialUserList::HandleAutoUpdateList(float)
```

AST · строки 558–563

```
560 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FSocialUserList_HandleAutoUpdateList)
561 Вызывает UpdateListInternal()
562 Возвращает true
```

<a id="sym-543320"></a>

## FSocialUserList::UpdateListInternal

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 565 · function

```
void FSocialUserList::UpdateListInternal()
```

AST · строки 565–679

```
567 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SocialUserList_UpdateList)
570 Перебор — for (TWeakObjectPtr<USocialUser> DirtyUser : UsersWithDirtyPresence)
572   Если (DirtyUser.IsValid())
574     Объявляет — const bool bContainsUser = Users.Contains(DirtyUser);
575     Объявляет — const bool bPendingAdd = PendingAdds.Contains(DirtyUser);
576     Объявляет — const bool bPendingRemove = PendingRemovals.Contains(DirtyUser);
578     Если (bPendingRemove || (!bContainsUser && !bPendingAdd))
580       Вызывает TryAddUserFast(*DirtyUser)
582     Иначе
582       Если (bPendingAdd || (bContainsUser && !bPendingRemove))
584         Вызывает TryRemoveUser(*DirtyUser)
588 Вызывает UsersWithDirtyPresence.Reset()
591 Объявляет — bool bListUpdated = false;
592 Если (PendingRemovals.Num() > 0)
594   Записывает в bListUpdated значение true
596   Вызывает Users.RemoveAllSwap( [this] (TWeakObjectPtr<USocialUser> User) { if (PendingRemovals.Contains(User)) { PendingRemovals.Remove(User); OnUserRemoved().Broadcast(*User); return true; } return false; })
609   Вызывает PendingRemovals.Reset()
612 Если (PendingAdds.Num() > 0)
614   Записывает в bListUpdated значение true
615   Вызывает Users.Append(PendingAdds)
617   Перебор — for (TWeakObjectPtr<USocialUser> UserPtr : PendingAdds)
619     Если (USocialUser* User = UserPtr.Get(); ensure(User))
621       Вызывает OnUserAdded().Broadcast(*User)
624   Вызывает PendingAdds.Reset()
627 Если (bListUpdated || bNeedsSort)
629   Если (ListConfig.bSortDuringUpdate)
631     Записывает в bNeedsSort значение false
632     Записывает в bListUpdated значение true
634     Объявляет — const int32 NumUsers = Users.Num();
635     Если (NumUsers > 1)
637       Вызывает SCOPED_NAMED_EVENT(STAT_SocialUserList_Sort, FColor::Orange)
639       Вызывает UE_LOGF(LogParty, VeryVerbose, "%ls sorting list of [%d] users", ANSI_TO_TCHAR(__FUNCTION__), NumUsers)
641       Объявляет — TArray<FUserSortData> SortedData;
642       Вызывает SortedData.Reserve(NumUsers)
644       Вызывает Algo::TransformIf(Users, SortedData, [](const TWeakObjectPtr<USocialUser> UserPtr) { return UserPtr.IsValid(); }, [this](const TWeakObjectPtr<USocialUser> UserPtr) -> FUserSortData { USocialUser* User = UserPtr.Get(); TSharedRef<TArray<int64>> SortParams = MakeShared<TArray<int64>>(); User->PopulateSortParameterList(SortParams.Get()); if (USocialManager::ShouldReadPresenceFromOnlineServices()) { return FUserSortData(User, User->GetOnlineStatusV2(), User->IsPlayingThisGame(), User->GetDisplayName(), SortParams); } else { return FUserSortData(User, User->GetOnlineStatus(), User->IsPlayingThisGame(), User->GetDisplayName(), SortParams); } })
662       Вызывает Algo::Sort(SortedData)
665       Вызывает Users.Reset(SortedData.Num())
666       Вызывает Algo::Transform(SortedData, Users, [](const FUserSortData& Data){ return Data.User; })
669   Иначе
671     Записывает в bNeedsSort значение true
674   Если (bListUpdated)
676     Вызывает OnUpdateComplete().Broadcast()
```

<a id="sym-543321"></a>

## FSocialUserList::UpdateListInternal::__anon28a174ea0102

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 598 · function

```
FSocialUserList::UpdateListInternal::__anon28a174ea0102(TWeakObjectPtr<USocialUser> User)
```

Лямбда AST · строки 598–607

```
597 Захват лямбды — [this]
599 Если (PendingRemovals.Contains(User))
601   Вызывает PendingRemovals.Remove(User)
602   Вызывает OnUserRemoved().Broadcast(*User)
603   Возвращает true
606 Возвращает false
```

<a id="sym-543322"></a>

## FSocialUserList::UpdateListInternal::__anon28a174ea0202

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 645 · function

```
FSocialUserList::UpdateListInternal::__anon28a174ea0202(const TWeakObjectPtr<USocialUser> UserPtr)
```

Лямбда AST · строки 645–645

```
645 Захват лямбды — []
645 Возвращает UserPtr.IsValid()
```

<a id="sym-543323"></a>

## FSocialUserList::UpdateListInternal::__anon28a174ea0302

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 647 · function

```
FUserSortData FSocialUserList::UpdateListInternal::__anon28a174ea0302(const TWeakObjectPtr<USocialUser> UserPtr)
```

Лямбда AST · строки 647–660

```
646 Захват лямбды — [this]
648 Объявляет — USocialUser* User = UserPtr.Get();
649 Объявляет — TSharedRef<TArray<int64>> SortParams = MakeShared<TArray<int64>>();
650 Вызывает User->PopulateSortParameterList(SortParams.Get())
652 Если (USocialManager::ShouldReadPresenceFromOnlineServices())
654   Возвращает FUserSortData(User, User->GetOnlineStatusV2(), User->IsPlayingThisGame(), User->GetDisplayName(), SortParams)
656 Иначе
658   Возвращает FUserSortData(User, User->GetOnlineStatus(), User->IsPlayingThisGame(), User->GetDisplayName(), SortParams)
```

<a id="sym-543324"></a>

## FSocialUserList::UpdateListInternal::__anon28a174ea0402

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 666 · function

```
FSocialUserList::UpdateListInternal::__anon28a174ea0402(const FUserSortData& Data)
```

Лямбда AST · строки 666–666

```
666 Захват лямбды — []
666 Возвращает Data.User
```

<a id="sym-543325"></a>

## FSocialUserList::HandlePartyJoined

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 681 · function

```
void FSocialUserList::HandlePartyJoined(USocialParty & Party)
```

AST · строки 681–696

```
683 Вызывает Party.OnPartyLeft().AddSP(this, &FSocialUserList::HandlePartyLeft, &Party)
684 Вызывает Party.OnPartyMemberCreated().AddSP(this, &FSocialUserList::HandlePartyMemberCreated)
686 Перебор — for (UPartyMember* PartyMember : Party.GetPartyMembers())
688   Если (PartyMember)
690     Вызывает PartyMember->OnLeftParty().AddSP(this, &FSocialUserList::HandlePartyMemberLeft, PartyMember, true)
691     Вызывает MarkPartyMemberAsDirty(*PartyMember)
695 Вызывает UpdateNow()
```

<a id="sym-543326"></a>

## FSocialUserList::HandlePartyLeft

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 698 · function

```
void FSocialUserList::HandlePartyLeft(EMemberExitedReason Reason,USocialParty * LeftParty)
```

AST · строки 698–712

```
700 Если (LeftParty)
702   Перебор — for (UPartyMember* ExistingMember : LeftParty->GetPartyMembers())
704     Вызывает HandlePartyMemberLeft(EMemberExitedReason::Left, ExistingMember, false)
707   Вызывает LeftParty->OnPartyLeft().RemoveAll(this)
708   Вызывает LeftParty->OnPartyMemberCreated().RemoveAll(this)
710   Вызывает UpdateNow()
```

<a id="sym-543327"></a>

## FSocialUserList::HandlePartyMemberCreated

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 714 · function

```
void FSocialUserList::HandlePartyMemberCreated(UPartyMember & Member)
```

AST · строки 714–719

```
716 Вызывает Member.OnLeftParty().AddSP(this, &FSocialUserList::HandlePartyMemberLeft, &Member, true)
717 Вызывает MarkPartyMemberAsDirty(Member)
718 Вызывает UpdateNow()
```

<a id="sym-543328"></a>

## FSocialUserList::HandlePartyMemberLeft

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 721 · function

```
void FSocialUserList::HandlePartyMemberLeft(EMemberExitedReason Reason,UPartyMember * Member,bool bUpdateNow)
```

AST · строки 721–733

```
723 Если (ensure(Member))
725   Вызывает Member->OnLeftParty().RemoveAll(this)
726   Вызывает MarkPartyMemberAsDirty(*Member)
728   Если (bUpdateNow)
730     Вызывает UpdateNow()
```

<a id="sym-543329"></a>

## FSocialUserList::FindOwnersRelationshipTo

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 735 · function

```
USocialUser * FSocialUserList::FindOwnersRelationshipTo(UPartyMember & TargetPartyMember) const
```

AST · строки 735–744

```
737 Если (OwnerToolkit.IsValid())
739   Объявляет — const FUniqueNetIdRepl& PartyMemberNetId = TargetPartyMember.GetPrimaryNetId();
740   Возвращает OwnerToolkit->FindUser(PartyMemberNetId)
743 Возвращает nullptr
```

<a id="sym-543330"></a>

## FSocialUserList::MarkPartyMemberAsDirty

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.cpp, строка 746 · function

```
void FSocialUserList::MarkPartyMemberAsDirty(UPartyMember & PartyMember)
```

AST · строки 746–758

```
751 Если (OwnerToolkit.IsValid())
753   Если (USocialUser* const PartyMemberSocialUser = FindOwnersRelationshipTo(PartyMember))
755     Вызывает MarkUserAsDirty(*PartyMemberSocialUser)
```

<a id="sym-543331"></a>

## FSocialUserList::CreateUserList

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 23 · prototype

```
TSharedRef<FSocialUserList> FSocialUserList::CreateUserList(const USocialToolkit & InOwnerToolkit,const FSocialUserListConfig & Config)
```

[Разбор связанной реализации](symbols-0544.md#sym-543286)

<a id="sym-543332"></a>

## FSocialUserList::OnUserAdded

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 25 · function

```
FOnUserAdded & FSocialUserList::OnUserAdded() const
```

Границы Ctags · строки 25–25

```
25 Возвращает OnUserAddedEvent
```

<a id="sym-543333"></a>

## FSocialUserList::OnUserRemoved

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 26 · function

```
FOnUserRemoved & FSocialUserList::OnUserRemoved() const
```

Границы Ctags · строки 26–26

```
26 Возвращает OnUserRemovedEvent
```

<a id="sym-543334"></a>

## FSocialUserList::OnUpdateComplete

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 27 · function

```
FOnUpdateComplete & FSocialUserList::OnUpdateComplete() const
```

Границы Ctags · строки 27–27

```
27 Возвращает OnUpdateCompleteEvent
```

<a id="sym-543335"></a>

## FSocialUserList::GetListName

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 29 · function

```
FString FSocialUserList::GetListName() const
```

AST · строки 29–29

```
29 Возвращает ListConfig.Name
```

<a id="sym-543336"></a>

## FSocialUserList::UpdateNow

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 31 · prototype

```
void FSocialUserList::UpdateNow()
```

[Разбор связанной реализации](symbols-0544.md#sym-543289)

<a id="sym-543337"></a>

## FSocialUserList::SetAllowAutoUpdate

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 32 · prototype

```
void FSocialUserList::SetAllowAutoUpdate(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0544.md#sym-543290)

<a id="sym-543338"></a>

## FSocialUserList::SetAllowSortDuringUpdate

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 33 · prototype

```
void FSocialUserList::SetAllowSortDuringUpdate(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0544.md#sym-543291)

<a id="sym-543339"></a>

## FSocialUserList::GetUsers

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 34 · function

```
const TArray<TWeakObjectPtr<USocialUser>> & FSocialUserList::GetUsers() const
```

Границы Ctags · строки 34–34

```
34 Возвращает Users
```

<a id="sym-543340"></a>

## FSocialUserList::HasPresenceFilters

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 36 · prototype

```
bool FSocialUserList::HasPresenceFilters() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543292)

<a id="sym-543341"></a>

## FSocialUserList::GetListConfig

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 39 · function

```
const FSocialUserListConfig & FSocialUserList::GetListConfig() const
```

Границы Ctags · строки 39–39

```
39 Возвращает ListConfig
```

<a id="sym-543342"></a>

## FSocialUserList::MarkUserAsDirty

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 40 · prototype

```
void FSocialUserList::MarkUserAsDirty(USocialUser & User)
```

[Разбор связанной реализации](symbols-0544.md#sym-543309)

<a id="sym-543343"></a>

## FSocialUserList::HandleOwnerToolkitReset

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 43 · prototype

```
void FSocialUserList::HandleOwnerToolkitReset()
```

[Разбор связанной реализации](symbols-0544.md#sym-543293)

<a id="sym-543344"></a>

## FSocialUserList::HandlePartyInviteReceived

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 45 · prototype

```
void FSocialUserList::HandlePartyInviteReceived(USocialUser & InvitingUser)
```

[Разбор связанной реализации](symbols-0544.md#sym-543294)

<a id="sym-543345"></a>

## FSocialUserList::HandlePartyInviteRemoved

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 46 · prototype

```
void FSocialUserList::HandlePartyInviteRemoved(USocialUser & InvitingUser)
```

[Разбор связанной реализации](symbols-0544.md#sym-543295)

<a id="sym-543346"></a>

## FSocialUserList::HandlePartyInviteHandled

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 47 · prototype

```
void FSocialUserList::HandlePartyInviteHandled(USocialUser * InvitingUser)
```

[Разбор связанной реализации](symbols-0544.md#sym-543296)

<a id="sym-543347"></a>

## FSocialUserList::HandleFriendInviteReceived

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 49 · prototype

```
void FSocialUserList::HandleFriendInviteReceived(USocialUser & User,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543297)

<a id="sym-543348"></a>

## FSocialUserList::HandleFriendInviteRemoved

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 50 · prototype

```
void FSocialUserList::HandleFriendInviteRemoved(ESocialSubsystem SubsystemType,USocialUser * User)
```

[Разбор связанной реализации](symbols-0544.md#sym-543298)

<a id="sym-543349"></a>

## FSocialUserList::HandleFriendshipEstablished

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 52 · prototype

```
void FSocialUserList::HandleFriendshipEstablished(USocialUser & NewFriend,ESocialSubsystem SubsystemType,bool bIsNewRelationship)
```

[Разбор связанной реализации](symbols-0544.md#sym-543299)

<a id="sym-543350"></a>

## FSocialUserList::HandleFriendRemoved

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 53 · prototype

```
void FSocialUserList::HandleFriendRemoved(ESocialSubsystem SubsystemType,USocialUser * User)
```

[Разбор связанной реализации](symbols-0544.md#sym-543300)

<a id="sym-543351"></a>

## FSocialUserList::HandleUserBlocked

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 55 · prototype

```
void FSocialUserList::HandleUserBlocked(USocialUser & BlockedUser,ESocialSubsystem SubsystemType,bool bIsNewRelationship)
```

[Разбор связанной реализации](symbols-0544.md#sym-543301)

<a id="sym-543352"></a>

## FSocialUserList::HandleUserBlockStatusChanged

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 56 · prototype

```
void FSocialUserList::HandleUserBlockStatusChanged(ESocialSubsystem SubsystemType,bool bIsBlocked,USocialUser * User)
```

[Разбор связанной реализации](symbols-0544.md#sym-543302)

<a id="sym-543353"></a>

## FSocialUserList::HandleRecentPlayerAdded

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 58 · prototype

```
void FSocialUserList::HandleRecentPlayerAdded(USocialUser & AddedUser,ESocialSubsystem SubsystemType,bool bIsNewRelationship)
```

[Разбор связанной реализации](symbols-0544.md#sym-543303)

<a id="sym-543354"></a>

## FSocialUserList::HandleRecentPlayerRemoved

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 59 · prototype

```
void FSocialUserList::HandleRecentPlayerRemoved(USocialUser & RemovedUser,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543304)

<a id="sym-543355"></a>

## FSocialUserList::HandleUserPresenceChanged

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 61 · prototype

```
void FSocialUserList::HandleUserPresenceChanged(ESocialSubsystem SubsystemType,USocialUser * User)
```

[Разбор связанной реализации](symbols-0544.md#sym-543305)

<a id="sym-543356"></a>

## FSocialUserList::HandleUserGameSpecificStatusChanged

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 62 · prototype

```
void FSocialUserList::HandleUserGameSpecificStatusChanged(USocialUser * User)
```

[Разбор связанной реализации](symbols-0544.md#sym-543306)

<a id="sym-543357"></a>

## FSocialUserList::HandleRequestToJoinReceived

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 64 · prototype

```
void FSocialUserList::HandleRequestToJoinReceived(USocialUser & SocialUser,IOnlinePartyRequestToJoinInfoConstRef Request)
```

[Разбор связанной реализации](symbols-0544.md#sym-543307)

<a id="sym-543358"></a>

## FSocialUserList::HandleRequestToJoinRemoved

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 65 · prototype

```
void FSocialUserList::HandleRequestToJoinRemoved(USocialUser & SocialUser,IOnlinePartyRequestToJoinInfoConstRef Request,EPartyRequestToJoinRemovedReason Reason)
```

[Разбор связанной реализации](symbols-0544.md#sym-543308)

<a id="sym-543359"></a>

## FSocialUserList::TryAddUser

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 67 · prototype

```
void FSocialUserList::TryAddUser(USocialUser & User)
```

[Разбор связанной реализации](symbols-0544.md#sym-543310)

<a id="sym-543360"></a>

## FSocialUserList::TryAddUserFast

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 68 · prototype

```
void FSocialUserList::TryAddUserFast(USocialUser & User)
```

[Разбор связанной реализации](symbols-0544.md#sym-543311)

<a id="sym-543361"></a>

## FSocialUserList::TryRemoveUser

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 70 · prototype

```
void FSocialUserList::TryRemoveUser(USocialUser & User)
```

[Разбор связанной реализации](symbols-0544.md#sym-543312)

<a id="sym-543362"></a>

## FSocialUserList::TryRemoveUserFast

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 71 · prototype

```
void FSocialUserList::TryRemoveUserFast(USocialUser & User)
```

[Разбор связанной реализации](symbols-0544.md#sym-543313)

<a id="sym-543363"></a>

## FSocialUserList::EvaluateUserPresence

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 73 · prototype

```
bool FSocialUserList::EvaluateUserPresence(const USocialUser & User,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543314)

<a id="sym-543364"></a>

## FSocialUserList::EvaluatePresenceFlag

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 74 · prototype

```
bool FSocialUserList::EvaluatePresenceFlag(bool bPresenceValue,ESocialUserStateFlags Flag) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543315)

<a id="sym-543365"></a>

## FSocialUserList::HandleAutoUpdateList

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 76 · prototype

```
bool FSocialUserList::HandleAutoUpdateList(float)
```

[Разбор связанной реализации](symbols-0544.md#sym-543319)

<a id="sym-543366"></a>

## FSocialUserList::UpdateListInternal

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 77 · prototype

```
void FSocialUserList::UpdateListInternal()
```

[Разбор связанной реализации](symbols-0544.md#sym-543320)

<a id="sym-543367"></a>

## FSocialUserList::HandlePartyJoined

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 79 · prototype

```
void FSocialUserList::HandlePartyJoined(USocialParty & Party)
```

[Разбор связанной реализации](symbols-0544.md#sym-543325)

<a id="sym-543368"></a>

## FSocialUserList::HandlePartyLeft

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 80 · prototype

```
void FSocialUserList::HandlePartyLeft(EMemberExitedReason Reason,USocialParty * LeftParty)
```

[Разбор связанной реализации](symbols-0544.md#sym-543326)

<a id="sym-543369"></a>

## FSocialUserList::HandlePartyMemberCreated

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 81 · prototype

```
void FSocialUserList::HandlePartyMemberCreated(UPartyMember & Member)
```

[Разбор связанной реализации](symbols-0544.md#sym-543327)

<a id="sym-543370"></a>

## FSocialUserList::HandlePartyMemberLeft

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 82 · prototype

```
void FSocialUserList::HandlePartyMemberLeft(EMemberExitedReason Reason,UPartyMember * Member,bool bUpdateNow)
```

[Разбор связанной реализации](symbols-0544.md#sym-543328)

<a id="sym-543371"></a>

## FSocialUserList::FindOwnersRelationshipTo

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 84 · prototype

```
USocialUser * FSocialUserList::FindOwnersRelationshipTo(UPartyMember & TargetPartyMember) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543329)

<a id="sym-543372"></a>

## FSocialUserList::MarkPartyMemberAsDirty

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 85 · prototype

```
void FSocialUserList::MarkPartyMemberAsDirty(UPartyMember & PartyMember)
```

[Разбор связанной реализации](symbols-0544.md#sym-543330)

<a id="sym-543373"></a>

## FSocialUserList::FSocialUserList

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 88 · prototype

```
FSocialUserList::FSocialUserList(const USocialToolkit & InOwnerToolkit,const FSocialUserListConfig & Config)
```

[Разбор связанной реализации](symbols-0544.md#sym-543287)

<a id="sym-543374"></a>

## FSocialUserList::InitializeList

Plugins/Online/OnlineFramework/Source/Party/Private/User/SocialUserList.h, строка 89 · prototype

```
void FSocialUserList::InitializeList()
```

[Разбор связанной реализации](symbols-0544.md#sym-543288)

<a id="sym-543375"></a>

## FAutoCompleteStruct::FAutoCompleteStruct

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 27 · prototype

```
FAutoCompleteStruct::FAutoCompleteStruct(const FString & InFullString,const TWeakPtr<const FChatSlashCommand> & InCmd,TWeakObjectPtr<USocialUser> InOptionalTargetUser)
```

[Разбор связанной реализации](symbols-0543.md#sym-542384)

<a id="sym-543376"></a>

## FRegisteredSlashCommands::TokenizeMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 42 · prototype

```
UE_API void FRegisteredSlashCommands::TokenizeMessage(const FString & InChatText,TArray<FString> & Tokens)
```

[Разбор связанной реализации](symbols-0543.md#sym-542390)

<a id="sym-543377"></a>

## FRegisteredSlashCommands::TokensExactMatch

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 43 · prototype

```
UE_API bool FRegisteredSlashCommands::TokensExactMatch(TArray<FString> & TokensLHS,TArray<FString> & TokensRHS)
```

[Разбор связанной реализации](symbols-0543.md#sym-542391)

<a id="sym-543378"></a>

## FRegisteredSlashCommands::CmdMatchesFirstToken

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 44 · prototype

```
UE_API bool FRegisteredSlashCommands::CmdMatchesFirstToken(const FString & CmdString,const TArray<FString> & Tokens)
```

[Разбор связанной реализации](symbols-0543.md#sym-542392)

<a id="sym-543379"></a>

## FRegisteredSlashCommands::FRegisteredSlashCommands

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 46 · prototype

```
FRegisteredSlashCommands::FRegisteredSlashCommands()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-543380"></a>

## FRegisteredSlashCommands::Init

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 47 · prototype

```
UE_API void FRegisteredSlashCommands::Init(USocialToolkit & Toolkit)
```

[Разбор связанной реализации](symbols-0543.md#sym-542389)

<a id="sym-543381"></a>

## FRegisteredSlashCommands::NotifyUserTextChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 50 · prototype

```
UE_API bool FRegisteredSlashCommands::NotifyUserTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0543.md#sym-542388)

Комментарий исходника

```
main entry point for class encapsulated behavior; returns true if command executed
```

<a id="sym-543382"></a>

## FRegisteredSlashCommands::TryExecuteCommandByMatchingText

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 52 · prototype

```
UE_API bool FRegisteredSlashCommands::TryExecuteCommandByMatchingText(const FString & UserTypedText)
```

[Разбор связанной реализации](symbols-0543.md#sym-542385)

<a id="sym-543383"></a>

## FRegisteredSlashCommands::HasAutoCompleteSuggestions

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 53 · function

```
bool FRegisteredSlashCommands::HasAutoCompleteSuggestions()
```

AST · строки 53–53

```
53 Возвращает AutoCompleteData.Num() != 0
```

<a id="sym-543384"></a>

## FRegisteredSlashCommands::GetAutoCompleteStrings

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 54 · function

```
const TArray<TSharedPtr<FAutoCompleteStruct>> & FRegisteredSlashCommands::GetAutoCompleteStrings() const
```

Границы Ctags · строки 54–54

```
54 Возвращает AutoCompleteData
```

<a id="sym-543385"></a>

## FRegisteredSlashCommands::RegisterCommand

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 55 · prototype

```
UE_API void FRegisteredSlashCommands::RegisterCommand(const TSharedPtr<FChatSlashCommand> & NewSlashCommand)
```

[Разбор связанной реализации](symbols-0543.md#sym-542386)

<a id="sym-543386"></a>

## FRegisteredSlashCommands::IsEnabled

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 56 · prototype

```
UE_API bool FRegisteredSlashCommands::IsEnabled()
```

[Разбор связанной реализации](symbols-0543.md#sym-542387)

<a id="sym-543387"></a>

## FRegisteredSlashCommands::PrepareInteractionAutocompleteStrings

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 59 · prototype

```
UE_API void FRegisteredSlashCommands::PrepareInteractionAutocompleteStrings(const TArray<FString> & StringTokens)
```

[Разбор связанной реализации](symbols-0543.md#sym-542393)

<a id="sym-543388"></a>

## FRegisteredSlashCommands::HandleCultureChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 60 · prototype

```
UE_API void FRegisteredSlashCommands::HandleCultureChanged() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542394)

<a id="sym-543389"></a>

## FRegisteredSlashCommands::SpaceWasJustTyped

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 64 · prototype

```
UE_API bool FRegisteredSlashCommands::SpaceWasJustTyped(const FString & NewUserText)
```

[Разбор связанной реализации](symbols-0543.md#sym-542395)

<a id="sym-543390"></a>

## FRegisteredSlashCommands::FRegisteredSlashCommands

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 74 · prototype

```
FRegisteredSlashCommands::FRegisteredSlashCommands(const FRegisteredSlashCommands & copy)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-543391"></a>

## FRegisteredSlashCommands::FRegisteredSlashCommands

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 75 · prototype

```
FRegisteredSlashCommands::FRegisteredSlashCommands(FRegisteredSlashCommands && move)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-543392"></a>

## FRegisteredSlashCommands::operator =

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 76 · prototype

```
FRegisteredSlashCommands & FRegisteredSlashCommands::operator =(const FRegisteredSlashCommands & copy)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-543393"></a>

## FRegisteredSlashCommands::operator =

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 77 · prototype

```
FRegisteredSlashCommands & FRegisteredSlashCommands::operator =(FRegisteredSlashCommands && move)
```

Явное объявление · строки 77–77

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-543394"></a>

## FChatSlashCommand::FChatSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 88 · prototype

```
UE_API FChatSlashCommand::FChatSlashCommand(const FText & InCommandName)
```

[Разбор связанной реализации](symbols-0543.md#sym-542397)

Комментарий исходника

```
@param InCommandName Command name including / prefix. eg "/party".
```

<a id="sym-543395"></a>

## FChatSlashCommand::~FChatSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 89 · prototype

```
FChatSlashCommand::~FChatSlashCommand()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-543396"></a>

## FChatSlashCommand::Init

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 91 · prototype

```
UE_API void FChatSlashCommand::Init(USocialToolkit & InToolkit)
```

[Разбор связанной реализации](symbols-0543.md#sym-542398)

<a id="sym-543397"></a>

## FChatSlashCommand::IsEnabled

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 92 · prototype

```
bool FChatSlashCommand::IsEnabled() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-543398"></a>

## FChatSlashCommand::ExecuteSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 93 · prototype

```
void FChatSlashCommand::ExecuteSlashCommand(USocialUser * OptionalTargetUser) const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-543399"></a>

## FChatSlashCommand::GetAutoCompleteStrings

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 95 · prototype

```
UE_API void FChatSlashCommand::GetAutoCompleteStrings(TArray<TSharedPtr<FAutoCompleteStruct>> & OutStringContainer,const TArray<FString> & UserTextTokens) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542399)

<a id="sym-543400"></a>

## FChatSlashCommand::CanExecuteSpacebarFromPartialTokens

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 96 · function

```
bool FChatSlashCommand::CanExecuteSpacebarFromPartialTokens(const TArray<FString> & UserTextTokens) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–96

```
96 Возвращает false
```

<a id="sym-543401"></a>

## FChatSlashCommand::HasSpacebarExecuteFunctionality

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 97 · function

```
bool FChatSlashCommand::HasSpacebarExecuteFunctionality() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-543402"></a>

## FChatSlashCommand::RequiresUserForExecution

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 98 · function

```
bool FChatSlashCommand::RequiresUserForExecution() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–98

```
98 Возвращает false
```

<a id="sym-543403"></a>

## FChatSlashCommand::RecacheForLocalization

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 99 · prototype

```
UE_API void FChatSlashCommand::RecacheForLocalization() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542396)

<a id="sym-543404"></a>

## FChatSlashCommand::GetCommandNameString

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 101 · function

```
const FString & FChatSlashCommand::GetCommandNameString() const
```

Границы Ctags · строки 101–101

```
101 Возвращает CommandNameString
```

<a id="sym-543405"></a>

## FChatSlashCommand::GetToolkit

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 104 · function

```
USocialToolkit * FChatSlashCommand::GetToolkit() const
```

Возвращает результат MyToolkit.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает MyToolkit.Get()
```

<a id="sym-543406"></a>

## FChatSlashCommand::FChatSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 111 · prototype

```
FChatSlashCommand::FChatSlashCommand(const FChatSlashCommand & copy)
```

Явное объявление · строки 111–111

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-543407"></a>

## FChatSlashCommand::FChatSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 112 · prototype

```
FChatSlashCommand::FChatSlashCommand(FChatSlashCommand && move)
```

Явное объявление · строки 112–112

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-543408"></a>

## FChatSlashCommand::operator =

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 113 · prototype

```
FChatSlashCommand & FChatSlashCommand::operator =(const FChatSlashCommand & copy)
```

Явное объявление · строки 113–113

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-543409"></a>

## FChatSlashCommand::operator =

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 114 · prototype

```
FChatSlashCommand & FChatSlashCommand::operator =(FChatSlashCommand && move)
```

Явное объявление · строки 114–114

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-543410"></a>

## FInteractionCommandWrapper::FInteractionCommandWrapper

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 123 · prototype

```
UE_API FInteractionCommandWrapper::FInteractionCommandWrapper(FSocialInteractionHandle Interaction)
```

[Разбор связанной реализации](symbols-0543.md#sym-542400)

Комментарий исходника

```
Interaction tokens will have / prefix appended.
```

<a id="sym-543411"></a>

## FInteractionCommandWrapper::ExecuteSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 125 · prototype

```
UE_API void FInteractionCommandWrapper::ExecuteSlashCommand(USocialUser * OptionalTargetUser) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542401)

<a id="sym-543412"></a>

## FInteractionCommandWrapper::IsEnabled

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 126 · function

```
bool FInteractionCommandWrapper::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 126–126

```
126 Возвращает true
```

<a id="sym-543413"></a>

## FInteractionCommandWrapper::HasSpacebarExecuteFunctionality

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 127 · function

```
bool FInteractionCommandWrapper::HasSpacebarExecuteFunctionality() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 127–127

```
127 Возвращает true
```

<a id="sym-543414"></a>

## FInteractionCommandWrapper::RequiresUserForExecution

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 128 · function

```
bool FInteractionCommandWrapper::RequiresUserForExecution() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 128–128

```
128 Возвращает true
```

<a id="sym-543415"></a>

## FInteractionCommandWrapper::CanExecuteSpacebarFromPartialTokens

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 129 · function

```
bool FInteractionCommandWrapper::CanExecuteSpacebarFromPartialTokens(const TArray<FString> & UserTextTokens) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 129–129

```
129 Возвращает false
```

<a id="sym-543416"></a>

## FInteractionCommandWrapper::ResetUserCache

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 131 · prototype

```
UE_API void FInteractionCommandWrapper::ResetUserCache()
```

[Разбор связанной реализации](symbols-0543.md#sym-542402)

<a id="sym-543417"></a>

## FInteractionCommandWrapper::TryCacheValidAutoCompleteUser

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 132 · prototype

```
void FInteractionCommandWrapper::TryCacheValidAutoCompleteUser(USocialUser & User,const TArray<FString> & StringTokens)
```

[Разбор связанной реализации](symbols-0543.md#sym-542403)

<a id="sym-543418"></a>

## FInteractionCommandWrapper::GetAutoCompleteStrings

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 133 · prototype

```
UE_API void FInteractionCommandWrapper::GetAutoCompleteStrings(TArray<TSharedPtr<FAutoCompleteStruct>> & OutStringContainer,const TArray<FString> & UserTextTokens) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542404)

<a id="sym-543419"></a>

## FInteractionCommandWrapper::RecacheForLocalization

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 134 · prototype

```
UE_API void FInteractionCommandWrapper::RecacheForLocalization() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542405)

<a id="sym-543420"></a>

## FInteractionCommandWrapper::CacheStringDataForLocalization

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/ChatSlashCommands.h, строка 145 · prototype

```
UE_API void FInteractionCommandWrapper::CacheStringDataForLocalization() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542406)

Комментарий исходника

```
NOTE: we cannot simply cache the FText long term because localization changes while running will invalidate cache.
So, there exists the following function to re-query the localization
```

<a id="sym-543421"></a>

## FChannelChangeSlashCommand::FChannelChangeSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/CommonSlashCommands.h, строка 20 · prototype

```
UE_API FChannelChangeSlashCommand::FChannelChangeSlashCommand(const FText & CommandText,ESocialChannelType InChannelType)
```

[Разбор связанной реализации](symbols-0543.md#sym-542407)

<a id="sym-543422"></a>

## FChannelChangeSlashCommand::ExecuteSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/CommonSlashCommands.h, строка 22 · prototype

```
UE_API void FChannelChangeSlashCommand::ExecuteSlashCommand(USocialUser * OptionalTargetUser) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542408)

<a id="sym-543423"></a>

## FChannelChangeSlashCommand::IsEnabled

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/CommonSlashCommands.h, строка 23 · prototype

```
UE_API bool FChannelChangeSlashCommand::IsEnabled() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542409)

<a id="sym-543424"></a>

## FChannelChangeSlashCommand::CanExecuteSpacebarFromPartialTokens

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/CommonSlashCommands.h, строка 24 · prototype

```
UE_API bool FChannelChangeSlashCommand::CanExecuteSpacebarFromPartialTokens(const TArray<FString> & UserTextTokens) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542410)

<a id="sym-543425"></a>

## FChannelChangeSlashCommand::HasSpacebarExecuteFunctionality

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/CommonSlashCommands.h, строка 25 · function

```
bool FChannelChangeSlashCommand::HasSpacebarExecuteFunctionality() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-543426"></a>

## FPartyChannelSlashCommand::FPartyChannelSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/CommonSlashCommands.h, строка 35 · prototype

```
UE_API FPartyChannelSlashCommand::FPartyChannelSlashCommand()
```

[Разбор связанной реализации](symbols-0543.md#sym-542411)

<a id="sym-543427"></a>

## FGlobalChannelSlashCommand::FGlobalChannelSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/CommonSlashCommands.h, строка 41 · prototype

```
UE_API FGlobalChannelSlashCommand::FGlobalChannelSlashCommand()
```

[Разбор связанной реализации](symbols-0543.md#sym-542412)

<a id="sym-543428"></a>

## FTeamChannelSlashCommand::FTeamChannelSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/CommonSlashCommands.h, строка 47 · prototype

```
UE_API FTeamChannelSlashCommand::FTeamChannelSlashCommand()
```

[Разбор связанной реализации](symbols-0543.md#sym-542413)

<a id="sym-543429"></a>

## FFounderChannelSlashCommand::FFounderChannelSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/CommonSlashCommands.h, строка 53 · prototype

```
UE_API FFounderChannelSlashCommand::FFounderChannelSlashCommand()
```

[Разбор связанной реализации](symbols-0543.md#sym-542414)

<a id="sym-543430"></a>

## FReplySlashCommand::FReplySlashCommand

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/CommonSlashCommands.h, строка 61 · prototype

```
UE_API FReplySlashCommand::FReplySlashCommand()
```

[Разбор связанной реализации](symbols-0543.md#sym-542415)

<a id="sym-543431"></a>

## FReplySlashCommand::Init

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/CommonSlashCommands.h, строка 62 · prototype

```
UE_API void FReplySlashCommand::Init(USocialToolkit & InToolkit)
```

[Разбор связанной реализации](symbols-0543.md#sym-542416)

<a id="sym-543432"></a>

## FReplySlashCommand::ExecuteSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/CommonSlashCommands.h, строка 63 · prototype

```
UE_API void FReplySlashCommand::ExecuteSlashCommand(USocialUser * OptionalTargetUser) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542417)

<a id="sym-543433"></a>

## FReplySlashCommand::IsEnabled

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/CommonSlashCommands.h, строка 64 · prototype

```
UE_API bool FReplySlashCommand::IsEnabled() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542418)

<a id="sym-543434"></a>

## FReplySlashCommand::HandleChannelCreated

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/CommonSlashCommands.h, строка 68 · prototype

```
void FReplySlashCommand::HandleChannelCreated(USocialChatChannel & NewChannel)
```

[Разбор связанной реализации](symbols-0543.md#sym-542419)

<a id="sym-543435"></a>

## FReplySlashCommand::HandleChannelLeft

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/CommonSlashCommands.h, строка 69 · prototype

```
void FReplySlashCommand::HandleChannelLeft(USocialChatChannel & LeavingChannel)
```

[Разбор связанной реализации](symbols-0543.md#sym-542421)

<a id="sym-543436"></a>

## USocialChatChannel::USocialChatChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 35 · function

```
USocialChatChannel::USocialChatChannel()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-543437"></a>

## USocialChatChannel::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 37 · prototype

```
USocialChatChannel::DECLARE_EVENT_OneParam(USocialChatChannel,FOnChannelUserChanged,USocialUser &)
```

Явное объявление · строки 37–37

```
Объявляет событие. Аргументы объявления — (USocialChatChannel,FOnChannelUserChanged,USocialUser &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-543438"></a>

## USocialChatChannel::OnUserJoinedChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 38 · function

```
FOnChannelUserChanged & USocialChatChannel::OnUserJoinedChannel() const
```

Границы Ctags · строки 38–38

```
38 Возвращает OnUserJoinedEvent
```

<a id="sym-543439"></a>

## USocialChatChannel::OnUserLeftChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 39 · function

```
FOnChannelUserChanged & USocialChatChannel::OnUserLeftChannel() const
```

Границы Ctags · строки 39–39

```
39 Возвращает OnUserLeftEvent
```

<a id="sym-543440"></a>

## USocialChatChannel::OnChannelUserChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 40 · function

```
FOnChannelUserChanged & USocialChatChannel::OnChannelUserChanged() const
```

Границы Ctags · строки 40–40

```
40 Возвращает OnUserChangedEvent
```

<a id="sym-543441"></a>

## USocialChatChannel::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 42 · prototype

```
USocialChatChannel::DECLARE_EVENT_OneParam(USocialChatChannel,FOnMessageReceived,const FSocialChatMessageRef &)
```

Явное объявление · строки 42–42

```
Объявляет событие. Аргументы объявления — (USocialChatChannel,FOnMessageReceived,const FSocialChatMessageRef &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-543442"></a>

## USocialChatChannel::OnMessageReceived

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 43 · function

```
FOnMessageReceived & USocialChatChannel::OnMessageReceived() const
```

Границы Ctags · строки 43–43

```
43 Возвращает OnMessageReceivedEvent
```

<a id="sym-543443"></a>

## USocialChatChannel::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 45 · prototype

```
USocialChatChannel::DECLARE_EVENT_OneParam(USocialChatChannel,FOnChannelDisplayNameChanged,const FText &)
```

Явное объявление · строки 45–45

```
Объявляет событие. Аргументы объявления — (USocialChatChannel,FOnChannelDisplayNameChanged,const FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-543444"></a>

## USocialChatChannel::OnChannelDisplayNameChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 46 · function

```
FOnChannelDisplayNameChanged & USocialChatChannel::OnChannelDisplayNameChanged() const
```

Границы Ctags · строки 46–46

```
46 Возвращает OnChannelDisplayNameChangedEvent
```

<a id="sym-543445"></a>

## USocialChatChannel::Initialize

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 48 · prototype

```
void USocialChatChannel::Initialize(USocialUser * InSocialUser,const FChatRoomId & InChannelId,ESocialChannelType InSourceChannelType)
```

Явное объявление · строки 48–48

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-543446"></a>

## USocialChatChannel::InjectLocalMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 54 · prototype

```
UE_API void USocialChatChannel::InjectLocalMessage(const TSharedRef<FSocialLocalChatMessage> & LocalMessage)
```

[Разбор связанной реализации](symbols-0543.md#sym-542422)

Комментарий исходника

```
Manually adds the given message to the channel's log locally. Representations of this channel on other clients will not receive the message.
Useful for adding custom messages that did not originate from a user.
```

<a id="sym-543447"></a>

## USocialChatChannel::GetChannelDisplayName

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 55 · function

```
const FText & USocialChatChannel::GetChannelDisplayName() const
```

Границы Ctags · строки 55–55

```
55 Возвращает ChannelDisplayName
```

<a id="sym-543448"></a>

## USocialChatChannel::GetMessageHistory

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 56 · function

```
const TArray<FSocialChatMessageRef> & USocialChatChannel::GetMessageHistory() const
```

Границы Ctags · строки 56–56

```
56 Возвращает MessageHistory
```

<a id="sym-543449"></a>

## USocialChatChannel::UpdateNow

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 58 · function

```
void USocialChatChannel::UpdateNow()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-543450"></a>

## USocialChatChannel::SetAutoUpdatePeriod

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 59 · function

```
void USocialChatChannel::SetAutoUpdatePeriod(float)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-543451"></a>

## USocialChatChannel::SendMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 65 · prototype

```
bool USocialChatChannel::SendMessage(const FString & Message)
```

Явное объявление · строки 65–65

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-543452"></a>

## USocialChatChannel::NotifyUserJoinedChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 69 · prototype

```
UE_API void USocialChatChannel::NotifyUserJoinedChannel(USocialUser & InUser)
```

[Разбор связанной реализации](symbols-0543.md#sym-542423)

<a id="sym-543453"></a>

## USocialChatChannel::NotifyUserLeftChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 70 · prototype

```
UE_API void USocialChatChannel::NotifyUserLeftChannel(USocialUser & InUser)
```

[Разбор связанной реализации](symbols-0543.md#sym-542424)

<a id="sym-543454"></a>

## USocialChatChannel::NotifyChannelUserChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 71 · prototype

```
UE_API void USocialChatChannel::NotifyChannelUserChanged(USocialUser & InUser)
```

[Разбор связанной реализации](symbols-0543.md#sym-542425)

<a id="sym-543455"></a>

## USocialChatChannel::NotifyMessageReceived

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 72 · prototype

```
UE_API void USocialChatChannel::NotifyMessageReceived(const TSharedRef<FChatMessage> & InChatMessage)
```

[Разбор связанной реализации](symbols-0543.md#sym-542426)

<a id="sym-543456"></a>

## USocialChatChannel::ListenToChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 74 · prototype

```
UE_API void USocialChatChannel::ListenToChannel(USocialChatChannel & Channel)
```

[Разбор связанной реализации](symbols-0543.md#sym-542432)

<a id="sym-543457"></a>

## USocialChatChannel::HandleListenedChannelMessageReceived

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 76 · prototype

```
UE_API void USocialChatChannel::HandleListenedChannelMessageReceived(const FSocialChatMessageRef & Message,USocialChatChannel * SourceChannel)
```

[Разбор связанной реализации](symbols-0543.md#sym-542433)

<a id="sym-543458"></a>

## USocialChatChannel::GetChannelType

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 78 · function

```
ESocialChannelType USocialChatChannel::GetChannelType() const
```

AST · строки 78–78

```
78 Возвращает ChannelType
```

<a id="sym-543459"></a>

## USocialChatChannel::SetChannelType

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 79 · function

```
void USocialChatChannel::SetChannelType(ESocialChannelType InType)
```

Выполняет присваивание ChannelType из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–79

```
79 Записывает в ChannelType значение InType
```

<a id="sym-543460"></a>

## USocialChatChannel::SupportsMessageSending

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 81 · function

```
bool USocialChatChannel::SupportsMessageSending() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–81

```
81 Возвращает true
```

<a id="sym-543461"></a>

## USocialChatChannel::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 83 · prototype

```
USocialChatChannel::DECLARE_EVENT_OneParam(USocialChatChannel,FOnHiddenChanged,bool)
```

Явное объявление · строки 83–83

```
Объявляет событие. Аргументы объявления — (USocialChatChannel,FOnHiddenChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-543462"></a>

## USocialChatChannel::OnHiddenChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 84 · function

```
FOnHiddenChanged & USocialChatChannel::OnHiddenChanged()
```

Границы Ctags · строки 84–84

```
84 Возвращает OnHiddenChangedEvent
```

<a id="sym-543463"></a>

## USocialChatChannel::GetIsHidden

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 85 · function

```
bool USocialChatChannel::GetIsHidden() const
```

AST · строки 85–85

```
85 Возвращает bIsHidden
```

<a id="sym-543464"></a>

## USocialChatChannel::SetIsHidden

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 86 · prototype

```
UE_API void USocialChatChannel::SetIsHidden(bool InValue)
```

[Разбор связанной реализации](symbols-0543.md#sym-542435)

<a id="sym-543465"></a>

## USocialChatChannel::AddMirroredMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 89 · prototype

```
UE_API void USocialChatChannel::AddMirroredMessage(FSocialChatMessageRef NewMessage)
```

[Разбор связанной реализации](symbols-0543.md#sym-542436)

Комментарий исходника

```
used by external classes to duplicate a message into a channel that didn't otherwise receive it
```

<a id="sym-543466"></a>

## USocialChatChannel::AddSystemMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 90 · prototype

```
UE_API void USocialChatChannel::AddSystemMessage(const FText & MessageBody)
```

[Разбор связанной реализации](symbols-0543.md#sym-542429)

<a id="sym-543467"></a>

## USocialChatChannel::GetChatInterface

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 93 · prototype

```
UE_API IOnlineChatPtr USocialChatChannel::GetChatInterface() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542427)

<a id="sym-543468"></a>

## USocialChatChannel::SanitizeMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 94 · prototype

```
UE_API void USocialChatChannel::SanitizeMessage(FString & RawMessage) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542428)

<a id="sym-543469"></a>

## USocialChatChannel::AddMessageInternal

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 96 · prototype

```
UE_API void USocialChatChannel::AddMessageInternal(FSocialChatMessageRef NewMessage)
```

[Разбор связанной реализации](symbols-0543.md#sym-542430)

<a id="sym-543470"></a>

## USocialChatChannel::GetOwningToolkit

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatChannel.h, строка 101 · prototype

```
UE_API USocialToolkit & USocialChatChannel::GetOwningToolkit() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542431)

<a id="sym-543471"></a>

## USocialChatManager::GetChatRoom

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 13 · function

```
USocialChatRoom * USocialChatManager::GetChatRoom(const FChatRoomId & ChannelId) const
```

AST · строки 13–20

```
15 Если (TObjectPtr<USocialChatRoom>const* FoundChannel = ChatRoomsById.Find(ChannelId))
17   Возвращает *FoundChannel
19 Возвращает nullptr
```

<a id="sym-543472"></a>

## USocialChatManager::GetJoinedChannels

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 22 · function

```
void USocialChatManager::GetJoinedChannels(TArray<USocialChatChannel * > & JoinedChannels) const
```

AST · строки 22–37

```
24 Вызывает JoinedChannels.Reset()
26 Объявляет — TArray<decltype(ChatRoomsById)::ValueType> JoinedRooms;
27 Вызывает ChatRoomsById.GenerateValueArray(JoinedRooms)
28 Вызывает JoinedChannels.Append(JoinedRooms)
30 Объявляет — TArray<decltype(DirectChannelsByTargetUser)::ValueType> JoinedDirectChannels;
31 Вызывает DirectChannelsByTargetUser.GenerateValueArray(JoinedDirectChannels)
32 Вызывает JoinedChannels.Append(JoinedDirectChannels)
34 Объявляет — TArray<decltype(ReadOnlyChannelsByDisplayName)::ValueType> ReadOnlyChannels;
35 Вызывает ReadOnlyChannelsByDisplayName.GenerateValueArray(ReadOnlyChannels)
36 Вызывает JoinedChannels.Append(ReadOnlyChannels)
```

<a id="sym-543473"></a>

## USocialChatManager::JoinChatRoomPublic

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 39 · function

```
void USocialChatManager::JoinChatRoomPublic(const FChatRoomId & RoomId,const FChatRoomConfig & InChatRoomConfig,ESocialSubsystem InSocialSubsystem)
```

AST · строки 39–61

```
41 Если (!RoomId.IsEmpty())
43   Объявляет — IOnlineChatPtr ChatInterface = GetOnlineChatInterface(InSocialSubsystem);
44   Если (ChatInterface.IsValid())
46     Объявляет — USocialUser& LocalUser = GetOwningToolkit().GetLocalUser();
47     Объявляет — const FUniqueNetIdPtr LocalUserNetId = LocalUser.GetUserId(InSocialSubsystem).GetUniqueNetId();
48     Вызывает check(LocalUserNetId.IsValid())
49     Вызывает ChatInterface->JoinPublicRoom(*LocalUserNetId.Get(), RoomId, LocalUser.GetDisplayName(InSocialSubsystem), InChatRoomConfig)
50     Вызывает UE_LOGF(LogOnline, VeryVerbose, "USocialChatManager::JoinChatRoomPublic - Attempting to join room %ls", *RoomId)
52   Иначе
54     Вызывает UE_LOGF(LogOnline, Warning, "USocialChatManager::JoinChatRoomPublic - Missing ChatInterface for subsystem %ls when asked to join room %ls", LexToString(InSocialSubsystem), *RoomId)
57 Иначе
59   Вызывает UE_LOGF(LogOnline, Warning, "USocialChatManager::JoinChatRoomPublic - Missing RoomId when asked to join room")
```

<a id="sym-543474"></a>

## USocialChatManager::JoinChatRoomPrivate

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 63 · function

```
void USocialChatManager::JoinChatRoomPrivate(const FChatRoomId & RoomId,const FChatRoomConfig & InChatRoomConfig,ESocialSubsystem InSocialSubsystem)
```

AST · строки 63–85

```
65 Если (!RoomId.IsEmpty())
67   Объявляет — IOnlineChatPtr ChatInterface = GetOnlineChatInterface(InSocialSubsystem);
68   Если (ChatInterface.IsValid())
70     Объявляет — USocialUser& LocalUser = GetOwningToolkit().GetLocalUser();
71     Объявляет — const FUniqueNetIdPtr LocalUserNetId = LocalUser.GetUserId(InSocialSubsystem).GetUniqueNetId();
72     Вызывает check(LocalUserNetId.IsValid())
73     Вызывает ChatInterface->JoinPrivateRoom(*LocalUserNetId.Get(), RoomId, LocalUser.GetDisplayName(InSocialSubsystem), InChatRoomConfig)
74     Вызывает UE_LOGF(LogOnline, VeryVerbose, "USocialChatManager::JoinChatRoomPrivate - Attempting to join room %ls", *RoomId)
76   Иначе
78     Вызывает UE_LOGF(LogOnline, Warning, "USocialChatManager::JoinChatRoomPrivate - Missing ChatInterface for subsystem %ls when asked to join room %ls", LexToString(InSocialSubsystem), *RoomId)
81 Иначе
83   Вызывает UE_LOGF(LogOnline, Warning, "USocialChatManager::JoinChatRoomPrivate - Missing RoomId when asked to join room")
```

<a id="sym-543475"></a>

## USocialChatManager::ExitChatRoom

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 87 · function

```
void USocialChatManager::ExitChatRoom(const FChatRoomId & RoomId,ESocialSubsystem InSocialSubsystem)
```

AST · строки 87–109

```
89 Если (!RoomId.IsEmpty())
91   Объявляет — IOnlineChatPtr ChatInterface = GetOnlineChatInterface(InSocialSubsystem);
92   Если (ChatInterface.IsValid())
94     Объявляет — USocialUser& LocalUser = GetOwningToolkit().GetLocalUser();
95     Объявляет — const FUniqueNetIdPtr LocalUserNetId = LocalUser.GetUserId(InSocialSubsystem).GetUniqueNetId();
96     Вызывает check(LocalUserNetId.IsValid())
97     Вызывает ChatInterface->ExitRoom(*LocalUserNetId.Get(), RoomId)
98     Вызывает UE_LOGF(LogOnline, VeryVerbose, "USocialChatManager::ExitChatRoom - Attempting to exit room %ls", *RoomId)
100   Иначе
102     Вызывает UE_LOGF(LogOnline, Warning, "USocialChatManager::ExitChatRoom - Missing ChatInterface for subsystem %ls when asked to join room %ls", LexToString(InSocialSubsystem), *RoomId)
105 Иначе
107   Вызывает UE_LOGF(LogOnline, Warning, "USocialChatManager::ExitChatRoom - Missing RoomId when asked to join room")
```

<a id="sym-543476"></a>

## USocialChatManager::OnChannelCreatedInternal

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 111 · function

```
void USocialChatManager::OnChannelCreatedInternal(USocialChatChannel & CreatedChannel)
```

AST · строки 111–127

```
113 Объявляет — ESocialChannelType ChannelType = CreatedChannel.GetChannelType();
114 Выбор ветви — switch (ChannelType)
116   Ветка ESocialChannelType::Founder
117   Ветка ESocialChannelType::General
118   Ветка ESocialChannelType::Party
119   Ветка ESocialChannelType::Team
121     Вызывает ChannelsByType.Add(ChannelType, &CreatedChannel)
123     Выходит из ближайшего цикла или switch — break;
126 Вызывает OnChannelCreated().Broadcast(CreatedChannel)
```

<a id="sym-543477"></a>

## USocialChatManager::OnChannelLeftInternal

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 129 · function

```
void USocialChatManager::OnChannelLeftInternal(USocialChatChannel & ChannelLeft)
```

AST · строки 129–135

```
131 Объявляет — ESocialChannelType ChannelType = ChannelLeft.GetChannelType();
132 Вызывает ChannelsByType.Remove(ChannelType)
134 Вызывает OnChannelLeft().Broadcast(ChannelLeft)
```

<a id="sym-543478"></a>

## USocialChatManager::CreateChatChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 137 · function

```
USocialChatChannel & USocialChatManager::CreateChatChannel(USocialUser & InRecipient)
```

Возвращает результат FindOrCreateChannel с аргументами InRecipient. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 137–140

```
139 Возвращает FindOrCreateChannel(InRecipient)
```

<a id="sym-543479"></a>

## USocialChatManager::CreateChatChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 142 · function

```
USocialChatChannel * USocialChatManager::CreateChatChannel(FSocialChatChannelConfig & InConfig)
```

AST · строки 142–173

```
144 Вызывает ensure(InConfig.SocialUser || !InConfig.RoomId.IsEmpty() || !InConfig.DisplayName.IsEmpty())
145 Объявляет — USocialChatChannel* CreatedChannel = nullptr;
147 Если (InConfig.SocialUser)
149   Записывает в CreatedChannel значение &FindOrCreateChannel(*InConfig.SocialUser)
151 Иначе
151   Если (!InConfig.RoomId.IsEmpty())
153     Записывает в CreatedChannel значение &FindOrCreateRoom(InConfig.RoomId)
155   Иначе
155     Если (!InConfig.DisplayName.IsEmpty())
157       Записывает в CreatedChannel значение &FindOrCreateChannel(InConfig.DisplayName)
160 Если (CreatedChannel)
162   Вызывает CreatedChannel->SetChannelDisplayName(InConfig.DisplayName)
163   Перебор — for (USocialChatChannel* Channel : InConfig.ListenChannels)
165     Если (ensure(Channel))
167       Вызывает CreatedChannel->ListenToChannel(*Channel)
172 Возвращает CreatedChannel
```

<a id="sym-543480"></a>

## USocialChatManager::FocusChatChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 175 · function

```
void USocialChatManager::FocusChatChannel(USocialUser & InChannelUser)
```

AST · строки 175–179

```
177 Объявляет — USocialChatChannel& Channel = FindOrCreateChannel(InChannelUser);
178 Вызывает OnChannelFocusRequestedEvent.Broadcast(Channel)
```

<a id="sym-543481"></a>

## USocialChatManager::FocusChatChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 181 · function

```
void USocialChatManager::FocusChatChannel(USocialChatChannel & InChannel)
```

Передаёт управление OnChannelFocusRequestedEvent.Broadcast с аргументами InChannel. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает OnChannelFocusRequestedEvent.Broadcast(InChannel)
```

<a id="sym-543482"></a>

## USocialChatManager::DisplayChatChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 186 · function

```
void USocialChatManager::DisplayChatChannel(USocialChatChannel & InChannel)
```

Передаёт управление OnChannelDisplayRequestedEvent.Broadcast с аргументами InChannel. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает OnChannelDisplayRequestedEvent.Broadcast(InChannel)
```

<a id="sym-543483"></a>

## USocialChatManager::GetClassForChatRoom

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 191 · function

```
TSubclassOf<USocialChatRoom> USocialChatManager::GetClassForChatRoom(ESocialChannelType Type) const
```

AST · строки 191–199

```
193 Если (Type == ESocialChannelType::Party)
195   Возвращает USocialPartyChatRoom::StaticClass()
198 Возвращает USocialChatRoom::StaticClass()
```

<a id="sym-543484"></a>

## USocialChatManager::IsChatRestricted

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 201 · function

```
bool USocialChatManager::IsChatRestricted() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 201–204

```
203 Возвращает false
```

<a id="sym-543485"></a>

## USocialChatManager::GetOwningToolkit

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 206 · function

```
USocialToolkit & USocialChatManager::GetOwningToolkit() const
```

Границы Ctags · строки 206–211

```
208 Объявляет — USocialToolkit* OwnerToolkit = GetOuterUSocialToolkit();
209 Вызывает check(OwnerToolkit)
210 Возвращает *OwnerToolkit
```

<a id="sym-543486"></a>

## USocialChatManager::GetChatRoomForType

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 213 · function

```
USocialChatChannel * USocialChatManager::GetChatRoomForType(ESocialChannelType Key)
```

AST · строки 213–220

```
215 Если (TWeakObjectPtr<USocialChatChannel>* Channel = ChannelsByType.Find(Key))
217   Возвращает Channel->Get()
219 Возвращает nullptr
```

<a id="sym-543487"></a>

## USocialChatManager::CreateChatManager

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 233 · function

```
USocialChatManager * USocialChatManager::CreateChatManager(USocialToolkit & InOwnerToolkit)
```

AST · строки 233–240

```
235 Объявляет — USocialChatManager* ChatManager = NewObject<USocialChatManager>(&InOwnerToolkit, InOwnerToolkit.GetChatManagerClass());
236 Вызывает check(ChatManager)
238 Вызывает ChatManager->InitializeChatManager()
239 Возвращает ChatManager
```

<a id="sym-543488"></a>

## USocialChatManager::InitializeChatManager

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 242 · function

```
void USocialChatManager::InitializeChatManager()
```

AST · строки 242–266

```
244 Объявляет — USocialToolkit& OwningToolkit = GetOwningToolkit();
246 Объявляет — IOnlineChatPtr ChatInterface = GetOnlineChatInterface();
247 Если (ChatInterface.IsValid())
249   Вызывает ChatInterface->AddOnChatRoomCreatedDelegate_Handle(FOnChatRoomCreatedDelegate::CreateUObject(this, &USocialChatManager::HandleChatRoomCreated))
250   Вызывает ChatInterface->AddOnChatRoomConfiguredDelegate_Handle(FOnChatRoomConfiguredDelegate::CreateUObject(this, &USocialChatManager::HandleChatRoomConfigured))
251   Вызывает ChatInterface->AddOnChatRoomJoinPublicDelegate_Handle(FOnChatRoomJoinPublicDelegate::CreateUObject(this, &USocialChatManager::HandleChatRoomJoinPublic))
252   Вызывает ChatInterface->AddOnChatRoomJoinPrivateDelegate_Handle(FOnChatRoomJoinPrivateDelegate::CreateUObject(this, &USocialChatManager::HandleChatRoomJoinPrivate))
253   Вызывает ChatInterface->AddOnChatRoomExitDelegate_Handle(FOnChatRoomExitDelegate::CreateUObject(this, &USocialChatManager::HandleChatRoomExit))
254   Вызывает ChatInterface->AddOnChatRoomMemberJoinDelegate_Handle(FOnChatRoomMemberJoinDelegate::CreateUObject(this, &USocialChatManager::HandleChatRoomMemberJoin))
255   Вызывает ChatInterface->AddOnChatRoomMemberExitDelegate_Handle(FOnChatRoomMemberExitDelegate::CreateUObject(this, &USocialChatManager::HandleChatRoomMemberExit))
256   Вызывает ChatInterface->AddOnChatRoomMemberUpdateDelegate_Handle(FOnChatRoomMemberUpdateDelegate::CreateUObject(this, &USocialChatManager::HandleChatRoomMemberUpdate))
257   Вызывает ChatInterface->AddOnChatRoomMessageSentDelegate_Handle(FOnChatRoomMessageSentDelegate::CreateUObject(this, &USocialChatManager::HandleChatRoomMessageSent))
258   Вызывает ChatInterface->AddOnChatRoomMessageReceivedDelegate_Handle(FOnChatRoomMessageReceivedDelegate::CreateUObject(this, &USocialChatManager::HandleChatRoomMessageReceived))
259   Вызывает ChatInterface->AddOnChatPrivateMessageSentDelegate_Handle(FOnChatPrivateMessageSentDelegate::CreateUObject(this, &USocialChatManager::HandleChatPrivateMessageSent))
260   Вызывает ChatInterface->AddOnChatPrivateMessageReceivedDelegate_Handle(FOnChatPrivateMessageReceivedDelegate::CreateUObject(this, &USocialChatManager::HandleChatPrivateMessageReceived))
262 Иначе
```

<a id="sym-543489"></a>

## USocialChatManager::GetOnlineChatInterface

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 268 · function

```
IOnlineChatPtr USocialChatManager::GetOnlineChatInterface(ESocialSubsystem InSocialSubsystem) const
```

AST · строки 268–277

```
271 Если (IOnlineSubsystem* OnlineSub = GetOwningToolkit().GetSocialOss(InSocialSubsystem))
273   Возвращает OnlineSub->GetChatInterface()
276 Возвращает nullptr
```

<a id="sym-543490"></a>

## USocialChatManager::FindOrCreateRoom

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 279 · function

```
USocialChatRoom & USocialChatManager::FindOrCreateRoom(const FChatRoomId & RoomId)
```

Границы Ctags · строки 279–300

```
281 Если (TObjectPtr<USocialChatRoom>* Channel = ChatRoomsById.Find(RoomId))
283   Возвращает **Channel
287 Объявляет — ESocialChannelType ChannelType = TryChannelTypeLookupByRoomId(RoomId);
289 Объявляет — TSubclassOf<USocialChatRoom> NewRoomClass = GetClassForChatRoom(ChannelType);
290 Вызывает check(NewRoomClass)
292 Объявляет — USocialChatRoom* NewRoomChannel = NewObject<USocialChatRoom>(this, NewRoomClass);
293 Вызывает check(NewRoomChannel)
295 Вызывает NewRoomChannel->Initialize(&GetOwningToolkit().GetLocalUser(), RoomId, ChannelType)
296 Вызывает ChatRoomsById.Add(RoomId, NewRoomChannel)
297 Вызывает OnChannelCreatedInternal(*NewRoomChannel)
299 Возвращает *NewRoomChannel
```

<a id="sym-543491"></a>

## USocialChatManager::FindOrCreateChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 302 · function

```
USocialChatChannel & USocialChatManager::FindOrCreateChannel(USocialUser & SocialUser)
```

Границы Ctags · строки 302–320

```
304 Если (TObjectPtr<USocialPrivateMessageChannel>* Channel = DirectChannelsByTargetUser.Find(&SocialUser))
306   Возвращает **Channel
309 Объявляет — TSubclassOf<USocialChatChannel> NewPMChannelClass = GetClassForPrivateMessage();
310 Вызывает check(NewPMChannelClass)
312 Объявляет — USocialPrivateMessageChannel* NewPMChannel = NewObject<USocialPrivateMessageChannel>(this, NewPMChannelClass);
313 Вызывает check(NewPMChannel)
315 Вызывает NewPMChannel->Initialize(&SocialUser, FChatRoomId(TEXT("private")), ESocialChannelType::Private)
316 Вызывает DirectChannelsByTargetUser.Add(&SocialUser, NewPMChannel)
317 Вызывает OnChannelCreatedInternal(*NewPMChannel)
319 Возвращает *NewPMChannel
```

<a id="sym-543492"></a>

## USocialChatManager::FindOrCreateChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 322 · function

```
USocialChatChannel & USocialChatManager::FindOrCreateChannel(const FText & DisplayName)
```

Границы Ctags · строки 322–340

```
324 Если (TObjectPtr<USocialReadOnlyChatChannel>* Channel = ReadOnlyChannelsByDisplayName.Find(DisplayName.ToString()))
326   Возвращает **Channel
329 Объявляет — TSubclassOf<USocialChatChannel> NewReadOnlyChannelClass = GetClassForReadOnlyChannel();
330 Вызывает check(NewReadOnlyChannelClass)
332 Объявляет — USocialReadOnlyChatChannel* NewReadOnlyChannel = NewObject<USocialReadOnlyChatChannel>(this, NewReadOnlyChannelClass);
333 Вызывает check(NewReadOnlyChannel)
335 Вызывает NewReadOnlyChannel->Initialize(&GetOwningToolkit().GetLocalUser(), DisplayName.ToString(), ESocialChannelType::General)
336 Вызывает ReadOnlyChannelsByDisplayName.Add(DisplayName.ToString(), NewReadOnlyChannel)
337 Вызывает OnChannelCreatedInternal(*NewReadOnlyChannel)
339 Возвращает *NewReadOnlyChannel
```

<a id="sym-543493"></a>

## USocialChatManager::HandleChatRoomCreated

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 342 · function

```
void USocialChatManager::HandleChatRoomCreated(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,bool bWasSuccessful,const FString & Error)
```

AST · строки 342–355

```
344 Если (IsUniqueIdOfOwner(LocalUserId))
346   Если (bWasSuccessful)
348     Вызывает FindOrCreateRoom(RoomId)
350   Иначе
352     Вызывает HandleChatRoomCreatedFailure(LocalUserId, RoomId, Error)
```

<a id="sym-543494"></a>

## USocialChatManager::HandleChatRoomConfigured

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 357 · function

```
void USocialChatManager::HandleChatRoomConfigured(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,bool bWasSuccessful,const FString & Error)
```

AST · строки 357–370

```
359 Если (IsUniqueIdOfOwner(LocalUserId))
361   Если (bWasSuccessful)
363     Вызывает FindOrCreateRoom(RoomId)
365   Иначе
367     Вызывает HandleChatRoomConfiguredFailure(LocalUserId, RoomId, Error)
```

<a id="sym-543495"></a>

## USocialChatManager::HandleChatRoomJoinPublic

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 372 · function

```
void USocialChatManager::HandleChatRoomJoinPublic(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,bool bWasSuccessful,const FString & Error)
```

AST · строки 372–385

```
374 Если (IsUniqueIdOfOwner(LocalUserId))
376   Если (bWasSuccessful)
378     Вызывает FindOrCreateRoom(RoomId)
380   Иначе
382     Вызывает HandleChatRoomJoinPublicFailure(LocalUserId, RoomId, Error)
```

<a id="sym-543496"></a>

## USocialChatManager::HandleChatRoomJoinPrivate

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 387 · function

```
void USocialChatManager::HandleChatRoomJoinPrivate(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,bool bWasSuccessful,const FString & Error)
```

AST · строки 387–400

```
389 Если (IsUniqueIdOfOwner(LocalUserId))
391   Если (bWasSuccessful)
393     Вызывает FindOrCreateRoom(RoomId)
395   Иначе
397     Вызывает HandleChatRoomJoinPrivateFailure(LocalUserId, RoomId, Error)
```

<a id="sym-543497"></a>

## USocialChatManager::HandleChatRoomExit

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 402 · function

```
void USocialChatManager::HandleChatRoomExit(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,bool bWasSuccessful,const FString & Error)
```

AST · строки 402–420

```
404 Если (IsUniqueIdOfOwner(LocalUserId))
406   Если (bWasSuccessful)
408     Объявляет — TObjectPtr<USocialChatRoom>* Room = ChatRoomsById.Find(RoomId);
409     Если (ensure(Room))
411       Вызывает ChatRoomsById.Remove(RoomId)
412       Вызывает OnChannelLeftInternal(**Room)
415   Иначе
417     Вызывает HandleChatRoomExitFailure(LocalUserId, RoomId, Error)
```

<a id="sym-543498"></a>

## USocialChatManager::HandleChatRoomMemberJoin

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 422 · function

```
void USocialChatManager::HandleChatRoomMemberJoin(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,const FUniqueNetId & MemberId)
```

AST · строки 422–436

```
424 Если (IsUniqueIdOfOwner(LocalUserId))
427   Вызывает GetOwningToolkit().QueueUserDependentAction(MemberId.AsShared(), [this, RoomId](USocialUser& User) { if (TObjectPtr<USocialChatRoom>* Channel = ChatRoomsById.Find(RoomId)) { (*Channel)->NotifyUserJoinedChannel(User); } })
```

<a id="sym-543499"></a>

## USocialChatManager::HandleChatRoomMemberJoin::__anonc43a898f0102

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 429 · function

```
USocialChatManager::HandleChatRoomMemberJoin::__anonc43a898f0102(USocialUser& User)
```

Лямбда AST · строки 429–434

```
428 Захват лямбды — [this, RoomId]
430 Если (TObjectPtr<USocialChatRoom>* Channel = ChatRoomsById.Find(RoomId))
432   Вызывает (*Channel)->NotifyUserJoinedChannel(User)
```

<a id="sym-543500"></a>

## USocialChatManager::HandleChatRoomMemberExit

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 438 · function

```
void USocialChatManager::HandleChatRoomMemberExit(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,const FUniqueNetId & MemberId)
```

AST · строки 438–451

```
440 Если (IsUniqueIdOfOwner(LocalUserId))
444   Объявляет — USocialChatRoom* Channel = GetChatRoom(RoomId);
445   Объявляет — USocialUser* SocialUser = GetOwningToolkit().FindUser(MemberId.AsShared());
446   Если (ensure(Channel) && SocialUser)
448     Вызывает Channel->NotifyUserLeftChannel(*SocialUser)
```

<a id="sym-543501"></a>

## USocialChatManager::HandleChatRoomMemberUpdate

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 453 · function

```
void USocialChatManager::HandleChatRoomMemberUpdate(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,const FUniqueNetId & MemberId)
```

AST · строки 453–464

```
455 Если (IsUniqueIdOfOwner(LocalUserId))
457   Объявляет — USocialChatRoom* Channel = GetChatRoom(RoomId);
458   Объявляет — USocialUser* SocialUser = GetOwningToolkit().FindUser(MemberId.AsShared());
459   Если (ensure(Channel) && ensure(SocialUser))
461     Вызывает Channel->NotifyChannelUserChanged(*SocialUser)
```

<a id="sym-543502"></a>

## USocialChatManager::HandleChatRoomMessageSent

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 466 · function

```
void USocialChatManager::HandleChatRoomMessageSent(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,bool bWasSuccessful,const FString & Error)
```

AST · строки 466–468

```
467 Пустое тело функции.
```

<a id="sym-543503"></a>

## USocialChatManager::HandleChatRoomMessageReceived

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 470 · function

```
void USocialChatManager::HandleChatRoomMessageReceived(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,const TSharedRef<FChatMessage> & ChatMessage)
```

AST · строки 470–480

```
472 Если (IsUniqueIdOfOwner(LocalUserId))
474   Объявляет — USocialChatRoom* Channel = GetChatRoom(RoomId);
475   Если (ensure(Channel))
477     Вызывает Channel->NotifyMessageReceived(ChatMessage)
```

<a id="sym-543504"></a>

## USocialChatManager::HandleChatPrivateMessageSent

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 482 · function

```
void USocialChatManager::HandleChatPrivateMessageSent(const FUniqueNetId & LocalUserId,const FUniqueNetId & RecipientId,bool bWasSuccessful,const FString & Error)
```

AST · строки 482–484

```
483 Пустое тело функции.
```

<a id="sym-543505"></a>

## USocialChatManager::HandleChatPrivateMessageReceived

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 486 · function

```
void USocialChatManager::HandleChatPrivateMessageReceived(const FUniqueNetId & LocalUserId,const TSharedRef<FChatMessage> & ChatMessage)
```

AST · строки 486–498

```
488 Если (IsUniqueIdOfOwner(LocalUserId))
491   Объявляет — USocialUser* SocialUser = GetOwningToolkit().FindUser(ChatMessage->GetUserId());
492   Если (ensure(SocialUser))
494     Объявляет — USocialChatChannel& Channel = FindOrCreateChannel(*SocialUser);
495     Вызывает Channel.NotifyMessageReceived(ChatMessage)
```

<a id="sym-543506"></a>

## USocialChatManager::TryChannelTypeLookupByRoomId

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 500 · function

```
ESocialChannelType USocialChatManager::TryChannelTypeLookupByRoomId(const FChatRoomId & RoomID)
```

AST · строки 500–503

```
502 Возвращает ESocialChannelType::System
```

<a id="sym-543507"></a>

## USocialChatManager::InitializeGroupChannels

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 509 · function

```
void USocialChatManager::InitializeGroupChannels()
```

AST · строки 509–515

```
511 Объявляет — ESocialSubsystem InSocialSubsystem = ESocialSubsystem::Primary;
513 Вызывает GetOwningToolkit().QueueUserDependentAction( GetOwningToolkit().GetLocalUserNetId(InSocialSubsystem), FUserDependentAction::CreateUObject(this, &ThisClass::LocalUserInitialized))
```

<a id="sym-543508"></a>

## USocialChatManager::LocalUserInitialized

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 517 · function

```
void USocialChatManager::LocalUserInitialized(USocialUser & LocalUser)
```

AST · строки 517–531

```
519 Объявляет — ESocialSubsystem InSocialSubsystem = ESocialSubsystem::Primary;
521 Объявляет — IOnlineGroupsPtr GroupInterface = GetOnlineGroupInterface();
522 Если (GroupInterface.IsValid())
524   Вызывает GroupInterface->OnGroupUpdated.AddUObject(this, &ThisClass::OnGroupUpdated)
526   Объявляет — const FUniqueNetIdPtr LocalUserNetId = LocalUser.GetUserId(InSocialSubsystem).GetUniqueNetId();
527   Вызывает check(LocalUserNetId.IsValid())
529   Вызывает GroupInterface->QueryUserMembership(*LocalUserNetId.Get(), *LocalUserNetId.Get(), FOnGroupsRequestCompleted::CreateUObject(this, &ThisClass::RefreshGroupsRequestCompleted))
```

<a id="sym-543509"></a>

## USocialChatManager::RefreshGroupsRequestCompleted

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 533 · function

```
void USocialChatManager::RefreshGroupsRequestCompleted(FGroupsResult Result)
```

AST · строки 533–557

```
535 Объявляет — IOnlineGroupsPtr GroupInterface = GetOnlineGroupInterface();
536 Если (GroupInterface.IsValid())
538   Объявляет — USocialToolkit& OwningToolkit = GetOwningToolkit();
540   Объявляет — USocialUser& LocalUser = OwningToolkit.GetLocalUser();
541   Объявляет — const FUniqueNetIdPtr LocalUserNetId = LocalUser.GetUserId(ESocialSubsystem::Primary).GetUniqueNetId();
542   Вызывает check(LocalUserNetId.IsValid())
544   Объявляет — TSharedPtr<const IUserMembership> Membership = GroupInterface->GetCachedUserMembership(*LocalUserNetId.Get(), *LocalUserNetId.Get());
545   Если (Membership.IsValid())
547     Объявляет — TArray<FUserMembershipEntry> GroupMemberships;
548     Вызывает Membership->CopyEntries(GroupMemberships)
550     Перебор — for (const FUserMembershipEntry& Entry : GroupMemberships)
552       Объявляет — USocialGroupChannel& GroupChannel = FindOrCreateGroupChannel(GroupInterface, *Entry.GroupId.Get());
553       Вызывает GroupChannel.SetDisplayName(Entry.Name)
```

<a id="sym-543510"></a>

## USocialChatManager::OnGroupUpdated

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 559 · function

```
void USocialChatManager::OnGroupUpdated(const FUniqueNetId & GroupId)
```

AST · строки 559–561

```
560 Пустое тело функции.
```

<a id="sym-543511"></a>

## USocialChatManager::IsUniqueIdOfOwner

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 563 · function

```
bool USocialChatManager::IsUniqueIdOfOwner(const FUniqueNetId & LocalUserId) const
```

AST · строки 563–567

```
565 Объявляет — const USocialUser& Owner = GetOwningToolkit().GetLocalUser();
566 Возвращает LocalUserId == Owner.GetUserId(ESocialSubsystem::Primary)
```

<a id="sym-543512"></a>

## USocialChatManager::GetGroupChannels

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 569 · function

```
void USocialChatManager::GetGroupChannels(TArray<USocialGroupChannel * > & JoinedChannels) const
```

AST · строки 569–575

```
571 Перебор — for (auto& Entry : GroupChannels)
573   Вызывает JoinedChannels.Add(Entry.Value)
```

<a id="sym-543513"></a>

## USocialChatManager::GetOnlineGroupInterface

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 577 · function

```
IOnlineGroupsPtr USocialChatManager::GetOnlineGroupInterface(ESocialSubsystem InSocialSubsystem) const
```

AST · строки 577–585

```
579 Если (IOnlineSubsystem* OnlineSub = GetOwningToolkit().GetSocialOss(InSocialSubsystem))
581   Возвращает OnlineSub->GetGroupsInterface()
584 Возвращает nullptr
```

<a id="sym-543514"></a>

## USocialChatManager::FindOrCreateGroupChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.cpp, строка 587 · function

```
USocialGroupChannel & USocialChatManager::FindOrCreateGroupChannel(IOnlineGroupsPtr InGroupInterface,const FUniqueNetId & GroupId)
```

Границы Ctags · строки 587–603

```
589 Объявляет — TSubclassOf<USocialGroupChannel> NewGroupClass = GetClassForGroupChannel();
590 Вызывает check(NewGroupClass)
592 Объявляет — USocialGroupChannel* NewGroupChannel = NewObject<USocialGroupChannel>(this, NewGroupClass);
593 Вызывает check(NewGroupChannel)
595 Вызывает GroupChannels.Add(GroupId.AsShared(), NewGroupChannel)
597 Вызывает NewGroupChannel->Initialize(InGroupInterface, GetOwningToolkit().GetLocalUser(), GroupId)
602 Возвращает *NewGroupChannel
```

<a id="sym-543515"></a>

## FSocialChatChannelConfig::FSocialChatChannelConfig

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 27 · function

```
FSocialChatChannelConfig::FSocialChatChannelConfig()
```

Выполняет присваивание SocialUser из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–27

```
27 Записывает в SocialUser значение nullptr
```

<a id="sym-543516"></a>

## FSocialChatChannelConfig::FSocialChatChannelConfig

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 29 · function

```
FSocialChatChannelConfig::FSocialChatChannelConfig(class USocialUser * InSocialUser,FString InRoomId,FText InDisplayName,TArray<USocialChatChannel * > InListenChannels=TArray<USocialChatChannel * > ())
```

AST · строки 29–35

```
30 Инициализирует — : SocialUser(InSocialUser) , RoomId(InRoomId) , DisplayName(InDisplayName)
34 Записывает в ListenChannels значение InListenChannels
```

<a id="sym-543517"></a>

## USocialChatManager::CreateChatManager

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 54 · prototype

```
UE_API USocialChatManager * USocialChatManager::CreateChatManager(USocialToolkit & InOwnerToolkit)
```

[Разбор связанной реализации](symbols-0544.md#sym-543487)

<a id="sym-543518"></a>

## USocialChatManager::GetChatRoom

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 56 · prototype

```
UE_API USocialChatRoom * USocialChatManager::GetChatRoom(const FChatRoomId & ChannelId) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543471)

<a id="sym-543519"></a>

## USocialChatManager::GetJoinedChannels

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 57 · prototype

```
UE_API void USocialChatManager::GetJoinedChannels(TArray<USocialChatChannel * > & JoinedChannels) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543472)

<a id="sym-543520"></a>

## USocialChatManager::JoinChatRoomPublic

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 69 · prototype

```
UE_API void USocialChatManager::JoinChatRoomPublic(const FChatRoomId & RoomId,const FChatRoomConfig & InChatRoomConfig=FChatRoomConfig (),ESocialSubsystem InSocialSubsystem=ESocialSubsystem::Primary)
```

[Разбор связанной реализации](symbols-0544.md#sym-543473)

<a id="sym-543521"></a>

## USocialChatManager::JoinChatRoomPrivate

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 70 · prototype

```
UE_API void USocialChatManager::JoinChatRoomPrivate(const FChatRoomId & RoomId,const FChatRoomConfig & InChatRoomConfig=FChatRoomConfig (),ESocialSubsystem InSocialSubsystem=ESocialSubsystem::Primary)
```

[Разбор связанной реализации](symbols-0544.md#sym-543474)

<a id="sym-543522"></a>

## USocialChatManager::ExitChatRoom

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 72 · prototype

```
UE_API void USocialChatManager::ExitChatRoom(const FChatRoomId & RoomId,ESocialSubsystem InSocialSubsystem=ESocialSubsystem::Primary)
```

[Разбор связанной реализации](symbols-0544.md#sym-543475)

<a id="sym-543523"></a>

## USocialChatManager::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 74 · prototype

```
USocialChatManager::DECLARE_EVENT_OneParam(USocialChatManager,FOnChatChannelCreated,USocialChatChannel &)
```

Явное объявление · строки 74–74

```
Объявляет событие. Аргументы объявления — (USocialChatManager,FOnChatChannelCreated,USocialChatChannel &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-543524"></a>

## USocialChatManager::OnChannelCreated

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 75 · function

```
FOnChatChannelCreated & USocialChatManager::OnChannelCreated() const
```

Границы Ctags · строки 75–75

```
75 Возвращает OnChannelCreatedEvent
```

<a id="sym-543525"></a>

## USocialChatManager::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 77 · prototype

```
USocialChatManager::DECLARE_EVENT_OneParam(USocialChatManager,FOnChatChannelLeft,USocialChatChannel &)
```

Явное объявление · строки 77–77

```
Объявляет событие. Аргументы объявления — (USocialChatManager,FOnChatChannelLeft,USocialChatChannel &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-543526"></a>

## USocialChatManager::OnChannelLeft

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 78 · function

```
FOnChatChannelLeft & USocialChatManager::OnChannelLeft() const
```

Границы Ctags · строки 78–78

```
78 Возвращает OnChannelLeftEvent
```

<a id="sym-543527"></a>

## USocialChatManager::CreateChatChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 85 · prototype

```
UE_API USocialChatChannel & USocialChatManager::CreateChatChannel(USocialUser & InRecipient)
```

[Разбор связанной реализации](symbols-0544.md#sym-543478)

Комментарий исходника

```
TODO - Deubanks - Move to Protected here (public version in UFortChatManager once it exists)
```

<a id="sym-543528"></a>

## USocialChatManager::CreateChatChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 86 · prototype

```
UE_API USocialChatChannel * USocialChatManager::CreateChatChannel(FSocialChatChannelConfig & InConfig)
```

[Разбор связанной реализации](symbols-0544.md#sym-543479)

<a id="sym-543529"></a>

## USocialChatManager::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 88 · prototype

```
USocialChatManager::DECLARE_EVENT_OneParam(USocialChatManager,FOnChatChannelFocusRequested,USocialChatChannel &)
```

Явное объявление · строки 88–88

```
Объявляет событие. Аргументы объявления — (USocialChatManager,FOnChatChannelFocusRequested,USocialChatChannel &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-543530"></a>

## USocialChatManager::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 89 · prototype

```
USocialChatManager::DECLARE_EVENT_OneParam(USocialChatManager,FOnChatChannelDisplayRequested,USocialChatChannel &)
```

Явное объявление · строки 89–89

```
Объявляет событие. Аргументы объявления — (USocialChatManager,FOnChatChannelDisplayRequested,USocialChatChannel &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-543531"></a>

## USocialChatManager::OnChannelFocusRequested

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 90 · function

```
FOnChatChannelFocusRequested & USocialChatManager::OnChannelFocusRequested() const
```

Границы Ctags · строки 90–90

```
90 Возвращает OnChannelFocusRequestedEvent
```

<a id="sym-543532"></a>

## USocialChatManager::OnChannelDisplayRequested

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 91 · function

```
FOnChatChannelDisplayRequested & USocialChatManager::OnChannelDisplayRequested() const
```

Границы Ctags · строки 91–91

```
91 Возвращает OnChannelDisplayRequestedEvent
```

<a id="sym-543533"></a>

## USocialChatManager::FocusChatChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 93 · prototype

```
UE_API void USocialChatManager::FocusChatChannel(USocialUser & InChannelUser)
```

[Разбор связанной реализации](symbols-0544.md#sym-543480)

<a id="sym-543534"></a>

## USocialChatManager::FocusChatChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 94 · prototype

```
UE_API void USocialChatManager::FocusChatChannel(USocialChatChannel & InChannel)
```

[Разбор связанной реализации](symbols-0544.md#sym-543481)

<a id="sym-543535"></a>

## USocialChatManager::DisplayChatChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 95 · prototype

```
UE_API void USocialChatManager::DisplayChatChannel(USocialChatChannel & InChannel)
```

[Разбор связанной реализации](symbols-0544.md#sym-543482)

<a id="sym-543536"></a>

## USocialChatManager::GetClassForChatRoom

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 97 · prototype

```
UE_API TSubclassOf<USocialChatRoom> USocialChatManager::GetClassForChatRoom(ESocialChannelType Type) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543483)

<a id="sym-543537"></a>

## USocialChatManager::GetClassForPrivateMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 98 · function

```
TSubclassOf<USocialChatChannel> USocialChatManager::GetClassForPrivateMessage() const
```

Возвращает результат USocialPrivateMessageChannel::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает USocialPrivateMessageChannel::StaticClass()
```

<a id="sym-543538"></a>

## USocialChatManager::GetClassForReadOnlyChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 101 · function

```
TSubclassOf<USocialChatChannel> USocialChatManager::GetClassForReadOnlyChannel() const
```

Возвращает результат USocialReadOnlyChatChannel::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает USocialReadOnlyChatChannel::StaticClass()
```

<a id="sym-543539"></a>

## USocialChatManager::IsChatRestricted

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 103 · prototype

```
UE_API bool USocialChatManager::IsChatRestricted() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543484)

<a id="sym-543540"></a>

## USocialChatManager::GetClassForGroupChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 104 · function

```
TSubclassOf<USocialGroupChannel> USocialChatManager::GetClassForGroupChannel() const
```

Возвращает результат USocialGroupChannel::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает USocialGroupChannel::StaticClass()
```

<a id="sym-543541"></a>

## USocialChatManager::GetOwningToolkit

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 106 · prototype

```
UE_API USocialToolkit & USocialChatManager::GetOwningToolkit() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543485)

<a id="sym-543542"></a>

## USocialChatManager::AreSlashCommandsEnabled

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 108 · function

```
bool USocialChatManager::AreSlashCommandsEnabled()
```

AST · строки 108–108

```
108 Возвращает bEnableChatSlashCommands
```

<a id="sym-543543"></a>

## USocialChatManager::GetChatRoomForType

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 110 · prototype

```
UE_API USocialChatChannel * USocialChatManager::GetChatRoomForType(ESocialChannelType Key)
```

[Разбор связанной реализации](symbols-0544.md#sym-543486)

<a id="sym-543544"></a>

## USocialChatManager::GetGroupChannels

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 120 · prototype

```
UE_API void USocialChatManager::GetGroupChannels(TArray<USocialGroupChannel * > & JoinedChannels) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543512)

<a id="sym-543545"></a>

## USocialChatManager::InitializeGroupChannels

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 126 · prototype

```
UE_API void USocialChatManager::InitializeGroupChannels()
```

[Разбор связанной реализации](symbols-0544.md#sym-543507)

<a id="sym-543546"></a>

## USocialChatManager::LocalUserInitialized

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 127 · prototype

```
UE_API void USocialChatManager::LocalUserInitialized(USocialUser & LocalUser)
```

[Разбор связанной реализации](symbols-0544.md#sym-543508)

<a id="sym-543547"></a>

## USocialChatManager::RefreshGroupsRequestCompleted

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 128 · prototype

```
UE_API void USocialChatManager::RefreshGroupsRequestCompleted(FGroupsResult Result)
```

[Разбор связанной реализации](symbols-0544.md#sym-543509)

<a id="sym-543548"></a>

## USocialChatManager::GetOnlineGroupInterface

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 130 · prototype

```
UE_API IOnlineGroupsPtr USocialChatManager::GetOnlineGroupInterface(ESocialSubsystem InSocialSubsystem=ESocialSubsystem::Primary) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543513)

<a id="sym-543549"></a>

## USocialChatManager::FindOrCreateGroupChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 131 · prototype

```
UE_API USocialGroupChannel & USocialChatManager::FindOrCreateGroupChannel(IOnlineGroupsPtr InGroupInterface,const FUniqueNetId & GroupId)
```

[Разбор связанной реализации](symbols-0544.md#sym-543514)

<a id="sym-543550"></a>

## USocialChatManager::OnGroupUpdated

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 133 · prototype

```
UE_API void USocialChatManager::OnGroupUpdated(const FUniqueNetId & GroupId)
```

[Разбор связанной реализации](symbols-0544.md#sym-543510)

<a id="sym-543551"></a>

## USocialChatManager::IsUniqueIdOfOwner

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 135 · prototype

```
UE_API bool USocialChatManager::IsUniqueIdOfOwner(const FUniqueNetId & LocalUserId) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543511)

<a id="sym-543552"></a>

## USocialChatManager::GetOnlineChatInterface

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 141 · prototype

```
UE_API IOnlineChatPtr USocialChatManager::GetOnlineChatInterface(ESocialSubsystem InSocialSubsystem=ESocialSubsystem::Primary) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543489)

<a id="sym-543553"></a>

## USocialChatManager::InitializeChatManager

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 142 · prototype

```
UE_API void USocialChatManager::InitializeChatManager()
```

[Разбор связанной реализации](symbols-0544.md#sym-543488)

<a id="sym-543554"></a>

## USocialChatManager::TryChannelTypeLookupByRoomId

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 143 · prototype

```
UE_API ESocialChannelType USocialChatManager::TryChannelTypeLookupByRoomId(const FChatRoomId & RoomID)
```

[Разбор связанной реализации](symbols-0544.md#sym-543506)

<a id="sym-543555"></a>

## USocialChatManager::HandleChatRoomMessageSent

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 145 · prototype

```
UE_API void USocialChatManager::HandleChatRoomMessageSent(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,bool bWasSuccessful,const FString & Error)
```

[Разбор связанной реализации](symbols-0544.md#sym-543502)

<a id="sym-543556"></a>

## USocialChatManager::HandleChatRoomMessageReceived

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 146 · prototype

```
UE_API void USocialChatManager::HandleChatRoomMessageReceived(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,const TSharedRef<FChatMessage> & ChatMessage)
```

[Разбор связанной реализации](symbols-0544.md#sym-543503)

<a id="sym-543557"></a>

## USocialChatManager::HandleChatPrivateMessageSent

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 147 · prototype

```
UE_API void USocialChatManager::HandleChatPrivateMessageSent(const FUniqueNetId & LocalUserId,const FUniqueNetId & RecipientId,bool bWasSuccessful,const FString & Error)
```

[Разбор связанной реализации](symbols-0544.md#sym-543504)

<a id="sym-543558"></a>

## USocialChatManager::HandleChatPrivateMessageReceived

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 148 · prototype

```
UE_API void USocialChatManager::HandleChatPrivateMessageReceived(const FUniqueNetId & LocalUserId,const TSharedRef<FChatMessage> & ChatMessage)
```

[Разбор связанной реализации](symbols-0544.md#sym-543505)

<a id="sym-543559"></a>

## USocialChatManager::OnChannelCreatedInternal

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 150 · prototype

```
UE_API void USocialChatManager::OnChannelCreatedInternal(USocialChatChannel & CreatedChannel)
```

[Разбор связанной реализации](symbols-0544.md#sym-543476)

<a id="sym-543560"></a>

## USocialChatManager::OnChannelLeftInternal

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 151 · prototype

```
UE_API void USocialChatManager::OnChannelLeftInternal(USocialChatChannel & ChannelLeft)
```

[Разбор связанной реализации](symbols-0544.md#sym-543477)

<a id="sym-543561"></a>

## USocialChatManager::FindOrCreateRoom

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 155 · prototype

```
UE_API USocialChatRoom & USocialChatManager::FindOrCreateRoom(const FChatRoomId & RoomId)
```

[Разбор связанной реализации](symbols-0544.md#sym-543490)

<a id="sym-543562"></a>

## USocialChatManager::FindOrCreateChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 156 · prototype

```
UE_API USocialChatChannel & USocialChatManager::FindOrCreateChannel(USocialUser & SocialUser)
```

[Разбор связанной реализации](symbols-0544.md#sym-543491)

<a id="sym-543563"></a>

## USocialChatManager::FindOrCreateChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 157 · prototype

```
UE_API USocialChatChannel & USocialChatManager::FindOrCreateChannel(const FText & DisplayName)
```

[Разбор связанной реализации](symbols-0544.md#sym-543492)

<a id="sym-543564"></a>

## USocialChatManager::HandleChatRoomCreated

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 159 · prototype

```
UE_API void USocialChatManager::HandleChatRoomCreated(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,bool bWasSuccessful,const FString & Error)
```

[Разбор связанной реализации](symbols-0544.md#sym-543493)

<a id="sym-543565"></a>

## USocialChatManager::HandleChatRoomConfigured

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 160 · prototype

```
UE_API void USocialChatManager::HandleChatRoomConfigured(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,bool bWasSuccessful,const FString & Error)
```

[Разбор связанной реализации](symbols-0544.md#sym-543494)

<a id="sym-543566"></a>

## USocialChatManager::HandleChatRoomJoinPublic

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 161 · prototype

```
UE_API void USocialChatManager::HandleChatRoomJoinPublic(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,bool bWasSuccessful,const FString & Error)
```

[Разбор связанной реализации](symbols-0544.md#sym-543495)

<a id="sym-543567"></a>

## USocialChatManager::HandleChatRoomJoinPrivate

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 162 · prototype

```
UE_API void USocialChatManager::HandleChatRoomJoinPrivate(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,bool bWasSuccessful,const FString & Error)
```

[Разбор связанной реализации](symbols-0544.md#sym-543496)

<a id="sym-543568"></a>

## USocialChatManager::HandleChatRoomExit

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 163 · prototype

```
UE_API void USocialChatManager::HandleChatRoomExit(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,bool bWasSuccessful,const FString & Error)
```

[Разбор связанной реализации](symbols-0544.md#sym-543497)

<a id="sym-543569"></a>

## USocialChatManager::HandleChatRoomMemberJoin

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 164 · prototype

```
UE_API void USocialChatManager::HandleChatRoomMemberJoin(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,const FUniqueNetId & MemberId)
```

[Разбор связанной реализации](symbols-0544.md#sym-543498)

<a id="sym-543570"></a>

## USocialChatManager::HandleChatRoomMemberExit

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 165 · prototype

```
UE_API void USocialChatManager::HandleChatRoomMemberExit(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,const FUniqueNetId & MemberId)
```

[Разбор связанной реализации](symbols-0544.md#sym-543500)

<a id="sym-543571"></a>

## USocialChatManager::HandleChatRoomMemberUpdate

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 166 · prototype

```
UE_API void USocialChatManager::HandleChatRoomMemberUpdate(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,const FUniqueNetId & MemberId)
```

[Разбор связанной реализации](symbols-0544.md#sym-543501)

<a id="sym-543572"></a>

## USocialChatManager::HandleChatRoomCreatedFailure

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 169 · function

```
void USocialChatManager::HandleChatRoomCreatedFailure(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,const FString & Error)
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-543573"></a>

## USocialChatManager::HandleChatRoomConfiguredFailure

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 170 · function

```
void USocialChatManager::HandleChatRoomConfiguredFailure(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,const FString & Error)
```

AST · строки 170–170

```
170 Пустое тело функции.
```

<a id="sym-543574"></a>

## USocialChatManager::HandleChatRoomJoinPublicFailure

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 171 · function

```
void USocialChatManager::HandleChatRoomJoinPublicFailure(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,const FString & Error)
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-543575"></a>

## USocialChatManager::HandleChatRoomJoinPrivateFailure

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 172 · function

```
void USocialChatManager::HandleChatRoomJoinPrivateFailure(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,const FString & Error)
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-543576"></a>

## USocialChatManager::HandleChatRoomExitFailure

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatManager.h, строка 173 · function

```
void USocialChatManager::HandleChatRoomExitFailure(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,const FString & Error)
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-543577"></a>

## FSocialChatMessage::~FSocialChatMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 26 · prototype

```
FSocialChatMessage::~FSocialChatMessage()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-543578"></a>

## FSocialChatMessage::GetMessageBody

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 28 · function

```
const FString & FSocialChatMessage::GetMessageBody() const
```

Границы Ctags · строки 28–28

```
28 Возвращает MessageBody
```

<a id="sym-543579"></a>

## FSocialChatMessage::GetTimestamp

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 29 · function

```
const FDateTime & FSocialChatMessage::GetTimestamp() const
```

Границы Ctags · строки 29–29

```
29 Возвращает Timestamp
```

<a id="sym-543580"></a>

## FSocialChatMessage::AsTypedMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 32 · function

```
ChatMessageT * FSocialChatMessage::AsTypedMessage()
```

AST · строки 32–39

```
34 Если (IsDerivedFrom(ChatMessageT::StaticMessageType()))
36   Возвращает static_cast<ChatMessageT*>(this)
38 Возвращает nullptr
```

<a id="sym-543581"></a>

## FSocialChatMessage::SetPreviousMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 41 · function

```
void FSocialChatMessage::SetPreviousMessage(TSharedPtr<FSocialChatMessage> InPrevious)
```

Выполняет присваивание PreviousMessage из InPrevious. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в PreviousMessage значение InPrevious
```

<a id="sym-543582"></a>

## FSocialChatMessage::GetPreviousMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 42 · function

```
TSharedPtr<FSocialChatMessage> FSocialChatMessage::GetPreviousMessage()
```

AST · строки 42–42

```
42 Возвращает PreviousMessage
```

<a id="sym-543583"></a>

## FSocialChatMessage::GetSourceName

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 44 · prototype

```
FString FSocialChatMessage::GetSourceName() const
```

Явное объявление · строки 44–44

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-543584"></a>

## FSocialChatMessage::GetSourceChannelType

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 45 · function

```
ESocialChannelType FSocialChatMessage::GetSourceChannelType() const
```

AST · строки 45–45

```
45 Возвращает SourceChannelType
```

<a id="sym-543585"></a>

## FSocialChatMessage::FSocialChatMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 48 · function

```
FSocialChatMessage::FSocialChatMessage(const FString & InMessageBody,ESocialChannelType InSourceChannelType)
```

AST · строки 48–52

```
49 Инициализирует — : MessageBody(InMessageBody) , Timestamp(FDateTime::UtcNow()) , SourceChannelType(InSourceChannelType)
52 Пустое тело функции.
```

<a id="sym-543586"></a>

## FSocialChatMessage::FSocialChatMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 54 · function

```
FSocialChatMessage::FSocialChatMessage(const FChatMessage & ChatMessage,ESocialChannelType InSourceChannelType)
```

AST · строки 54–58

```
55 Инициализирует — : MessageBody(ChatMessage.GetBody()) , Timestamp(ChatMessage.GetTimestamp()) , SourceChannelType(InSourceChannelType)
58 Пустое тело функции.
```

<a id="sym-543587"></a>

## FSocialChatMessage::StaticMessageType

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 60 · function

```
FName FSocialChatMessage::StaticMessageType()
```

Возвращает результат TEXT с аргументами "Base". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает TEXT("Base")
```

<a id="sym-543588"></a>

## FSocialChatMessage::IsDerivedFrom

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 61 · function

```
bool FSocialChatMessage::IsDerivedFrom(FName MessageTypeName) const
```

AST · строки 61–61

```
61 Возвращает MessageTypeName == StaticMessageType()
```

<a id="sym-543589"></a>

## FSocialUserChatMessage::Create

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 77 · function

```
FSocialChatMessageRef FSocialUserChatMessage::Create(USocialUser & Sender,const FChatMessage & Message,ESocialChannelType SourceChannelType)
```

AST · строки 77–80

```
79 Возвращает MakeShareable(new FSocialUserChatMessage(Sender, Message, SourceChannelType))
```

<a id="sym-543590"></a>

## FSocialUserChatMessage::Create

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 82 · function

```
FSocialChatMessageRef FSocialUserChatMessage::Create(USocialUser & Sender,const FString & MessageBody,ESocialChannelType SourceChannelType)
```

AST · строки 82–85

```
84 Возвращает MakeShareable(new FSocialUserChatMessage(Sender, MessageBody, SourceChannelType))
```

<a id="sym-543591"></a>

## FSocialUserChatMessage::GetSourceName

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 87 · prototype

```
UE_API FString FSocialUserChatMessage::GetSourceName() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542437)

<a id="sym-543592"></a>

## FSocialUserChatMessage::GetSender

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 88 · function

```
USocialUser * FSocialUserChatMessage::GetSender() const
```

Возвращает результат FromUser.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает FromUser.Get()
```

<a id="sym-543593"></a>

## FSocialUserChatMessage::FSocialUserChatMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 91 · function

```
FSocialUserChatMessage::FSocialUserChatMessage(USocialUser & Sender,const FChatMessage & Message,ESocialChannelType InSourceChannelType)
```

AST · строки 91–94

```
92 Инициализирует — : FSocialChatMessage(Message, InSourceChannelType) , FromUser(&Sender)
94 Пустое тело функции.
```

<a id="sym-543594"></a>

## FSocialUserChatMessage::FSocialUserChatMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 96 · function

```
FSocialUserChatMessage::FSocialUserChatMessage(USocialUser & Sender,const FString & MessageBody,ESocialChannelType InSourceChannelType)
```

AST · строки 96–99

```
97 Инициализирует — : FSocialChatMessage(MessageBody, InSourceChannelType) , FromUser(&Sender)
99 Пустое тело функции.
```

<a id="sym-543595"></a>

## FSocialUserChatMessage::FSocialUserChatMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 102 · function

```
FSocialUserChatMessage::FSocialUserChatMessage(const FString & MessageBody,ESocialChannelType InSourceChannelType)
```

AST · строки 102–105

```
103 Инициализирует — : FSocialChatMessage(MessageBody, InSourceChannelType) , FromUser(nullptr)
105 Пустое тело функции.
```

<a id="sym-543596"></a>

## FSocialLocalChatMessage::GetSourceName

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 120 · function

```
FString FSocialLocalChatMessage::GetSourceName() const
```

AST · строки 120–120

```
120 Возвращает SourceName
```

<a id="sym-543597"></a>

## FSocialLocalChatMessage::FSocialLocalChatMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 123 · function

```
FSocialLocalChatMessage::FSocialLocalChatMessage(const FString & InSourceName,const FString & MessageBody,ESocialChannelType SourceChannelType)
```

AST · строки 123–126

```
124 Инициализирует — : FSocialChatMessage(MessageBody, SourceChannelType) , SourceName(InSourceName)
126 Пустое тело функции.
```

<a id="sym-543598"></a>

## FSocialSystemChatMessage::Create

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 143 · function

```
FSocialChatMessageRef FSocialSystemChatMessage::Create(const FString & InSourceName,const FString & InMessageBody,ESocialChannelType InSourceChannelType,EChatSystemMessagePurpose InPurpose)
```

AST · строки 143–146

```
145 Возвращает MakeShareable(new FSocialSystemChatMessage(InSourceName, InMessageBody, InSourceChannelType, InPurpose))
```

<a id="sym-543599"></a>

## FSocialSystemChatMessage::FSocialSystemChatMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 149 · function

```
FSocialSystemChatMessage::FSocialSystemChatMessage(const FString & InSourceName,const FString & InMessageBody,ESocialChannelType InSourceChannelType,EChatSystemMessagePurpose InPurpose)
```

AST · строки 149–152

```
150 Инициализирует — : FSocialLocalChatMessage(InSourceName, InMessageBody, InSourceChannelType) , Purpose(InPurpose)
152 Пустое тело функции.
```

<a id="sym-543600"></a>

## FDesignerPreviewSocialUserChatMessage::Create

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 163 · function

```
FSocialChatMessageRef FDesignerPreviewSocialUserChatMessage::Create(FString & InSenderName,const FString & MessageBody,ESocialChannelType SourceChannelType)
```

AST · строки 163–166

```
165 Возвращает MakeShareable(new FDesignerPreviewSocialUserChatMessage(InSenderName, MessageBody, SourceChannelType))
```

<a id="sym-543601"></a>

## FDesignerPreviewSocialUserChatMessage::GetSourceName

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 168 · function

```
FString FDesignerPreviewSocialUserChatMessage::GetSourceName() const
```

AST · строки 168–168

```
168 Возвращает SenderName
```

<a id="sym-543602"></a>

## FDesignerPreviewSocialUserChatMessage::FDesignerPreviewSocialUserChatMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatMessage.h, строка 171 · function

```
FDesignerPreviewSocialUserChatMessage::FDesignerPreviewSocialUserChatMessage(FString & InSenderName,const FString & InMessage,ESocialChannelType InSourceChannelType)
```

AST · строки 171–174

```
172 Инициализирует — : FSocialUserChatMessage(InMessage, InSourceChannelType) , SenderName(InSenderName)
174 Пустое тело функции.
```

<a id="sym-543603"></a>

## USocialChatRoom::Initialize

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatRoom.h, строка 19 · prototype

```
UE_API void USocialChatRoom::Initialize(USocialUser * InSocialUser,const FChatRoomId & InChannelId,ESocialChannelType InSourceChannelType)
```

[Разбор связанной реализации](symbols-0543.md#sym-542438)

<a id="sym-543604"></a>

## USocialChatRoom::SendMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatRoom.h, строка 25 · prototype

```
UE_API bool USocialChatRoom::SendMessage(const FString & InMessage)
```

[Разбор связанной реализации](symbols-0543.md#sym-542439)

<a id="sym-543605"></a>

## USocialChatRoom::GetChatRoomId

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatRoom.h, строка 26 · function

```
const FChatRoomId & USocialChatRoom::GetChatRoomId() const
```

Границы Ctags · строки 26–26

```
26 Возвращает RoomId
```

<a id="sym-543606"></a>

## USocialChatRoom::DetermineChannelDisplayName

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatRoom.h, строка 34 · prototype

```
UE_API const FText USocialChatRoom::DetermineChannelDisplayName(ESocialChannelType InSourceChannelType,const FChatRoomId & InRoomId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542440)

Комментарий исходника

```
virtual bool HasUnreadMessages() const override;
```

<a id="sym-543607"></a>

## USocialChatRoom::SetRoomId

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialChatRoom.h, строка 37 · function

```
void USocialChatRoom::SetRoomId(const FChatRoomId & Id)
```

Выполняет присваивание RoomId из Id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в RoomId значение Id
```

<a id="sym-543608"></a>

## USocialGroupChannel::USocialGroupChannel

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialGroupChannel.h, строка 22 · prototype

```
UE_API USocialGroupChannel::USocialGroupChannel()
```

[Разбор связанной реализации](symbols-0543.md#sym-542441)

<a id="sym-543609"></a>

## USocialGroupChannel::Initialize

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialGroupChannel.h, строка 24 · prototype

```
UE_API void USocialGroupChannel::Initialize(IOnlineGroupsPtr InGroupInterface,USocialUser & InSocialUser,const FUniqueNetId & InGroupId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542442)

<a id="sym-543610"></a>

## USocialGroupChannel::SetDisplayName

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialGroupChannel.h, строка 26 · function

```
void USocialGroupChannel::SetDisplayName(const FText & InDisplayName)
```

Выполняет присваивание DisplayName из InDisplayName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в DisplayName значение InDisplayName
```

<a id="sym-543611"></a>

## USocialGroupChannel::GetDisplayName

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialGroupChannel.h, строка 27 · function

```
FText USocialGroupChannel::GetDisplayName() const
```

AST · строки 27–27

```
27 Возвращает DisplayName
```

<a id="sym-543612"></a>

## USocialGroupChannel::GetMembers

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialGroupChannel.h, строка 29 · function

```
const TArray<USocialUser * > & USocialGroupChannel::GetMembers() const
```

Границы Ctags · строки 29–29

```
29 Возвращает Members
```

<a id="sym-543613"></a>

## USocialGroupChannel::RefreshCompleted_GroupInfo

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialGroupChannel.h, строка 32 · prototype

```
UE_API void USocialGroupChannel::RefreshCompleted_GroupInfo(FGroupsResult Result)
```

[Разбор связанной реализации](symbols-0543.md#sym-542443)

<a id="sym-543614"></a>

## USocialGroupChannel::RefreshCompleted_Roster

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialGroupChannel.h, строка 33 · prototype

```
UE_API void USocialGroupChannel::RefreshCompleted_Roster(FGroupsResult Result)
```

[Разбор связанной реализации](symbols-0543.md#sym-542444)

<a id="sym-543615"></a>

## USocialPartyChatRoom::Initialize

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialPartyChatRoom.h, строка 23 · prototype

```
UE_API void USocialPartyChatRoom::Initialize(USocialUser * InSocialUser,const FChatRoomId & InChannelId,ESocialChannelType InSourceChannelType)
```

[Разбор связанной реализации](symbols-0543.md#sym-542445)

<a id="sym-543616"></a>

## USocialPartyChatRoom::HandlePartyMemberLeft

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialPartyChatRoom.h, строка 26 · prototype

```
UE_API void USocialPartyChatRoom::HandlePartyMemberLeft(EMemberExitedReason Reason)
```

[Разбор связанной реализации](symbols-0543.md#sym-542446)

<a id="sym-543617"></a>

## USocialPartyChatRoom::HandlePartyMemberJoined

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialPartyChatRoom.h, строка 27 · prototype

```
UE_API void USocialPartyChatRoom::HandlePartyMemberJoined(UPartyMember & NewMember)
```

[Разбор связанной реализации](symbols-0543.md#sym-542447)

<a id="sym-543618"></a>

## USocialPrivateMessageChannel::Initialize

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialPrivateMessageChannel.h, строка 20 · prototype

```
UE_API void USocialPrivateMessageChannel::Initialize(USocialUser * InSocialUser,const FChatRoomId & InChannelId,ESocialChannelType InSourceChannelType)
```

[Разбор связанной реализации](symbols-0543.md#sym-542448)

<a id="sym-543619"></a>

## USocialPrivateMessageChannel::SendMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialPrivateMessageChannel.h, строка 22 · prototype

```
UE_API bool USocialPrivateMessageChannel::SendMessage(const FString & InMessage)
```

[Разбор связанной реализации](symbols-0543.md#sym-542449)

<a id="sym-543620"></a>

## USocialPrivateMessageChannel::GetTargetUser

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialPrivateMessageChannel.h, строка 24 · prototype

```
UE_API USocialUser & USocialPrivateMessageChannel::GetTargetUser() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542451)

<a id="sym-543621"></a>

## USocialPrivateMessageChannel::SetTargetUser

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialPrivateMessageChannel.h, строка 27 · prototype

```
void USocialPrivateMessageChannel::SetTargetUser(USocialUser & InTargetUser)
```

[Разбор связанной реализации](symbols-0543.md#sym-542450)

<a id="sym-543622"></a>

## USocialReadOnlyChatChannel::Initialize

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialReadOnlyChatChannel.h, строка 21 · prototype

```
UE_API void USocialReadOnlyChatChannel::Initialize(USocialUser * InSocialUser,const FChatRoomId & InChannelId,ESocialChannelType InSourceChannelType)
```

[Разбор связанной реализации](symbols-0543.md#sym-542452)

<a id="sym-543623"></a>

## USocialReadOnlyChatChannel::SendMessage

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialReadOnlyChatChannel.h, строка 23 · prototype

```
UE_API bool USocialReadOnlyChatChannel::SendMessage(const FString & InMessage)
```

[Разбор связанной реализации](symbols-0543.md#sym-542453)

<a id="sym-543624"></a>

## USocialReadOnlyChatChannel::SupportsMessageSending

Plugins/Online/OnlineFramework/Source/Party/Public/Chat/SocialReadOnlyChatChannel.h, строка 25 · function

```
bool USocialReadOnlyChatChannel::SupportsMessageSending() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-543625"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineFramework/Source/Party/Public/Chatroom.h, строка 20 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnChatRoomCreatedOrJoined,const FChatRoomId &,bool)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnChatRoomCreatedOrJoined,const FChatRoomId &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-543626"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/Chatroom.h, строка 27 · prototype

```
DECLARE_DELEGATE_OneParam(FOnChatRoomLeft,const FChatRoomId &)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnChatRoomLeft,const FChatRoomId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-543627"></a>

## UChatroom::UChatroom

Plugins/Online/OnlineFramework/Source/Party/Public/Chatroom.h, строка 40 · prototype

```
UE_API UChatroom::UChatroom()
```

[Разбор связанной реализации](symbols-0543.md#sym-542455)

Комментарий исходника

```
Ctor
```

<a id="sym-543628"></a>

## UChatroom::CreateOrJoinChatRoom

Plugins/Online/OnlineFramework/Source/Party/Public/Chatroom.h, строка 57 · prototype

```
UE_API void UChatroom::CreateOrJoinChatRoom(FUniqueNetIdRepl LocalUserId,FChatRoomId ChatRoomId,FOnChatRoomCreatedOrJoined CompletionDelegate,FChatRoomConfig RoomConfig=FChatRoomConfig ())
```

[Разбор связанной реализации](symbols-0543.md#sym-542457)

Комментарий исходника

```
Try to join a chat room by calling CreateRoom, will either create or join if it already exists

@param LocalUserId local user that will be joining the room
@param ChatRoomId chat room id to connect with
@param CompletionDelegate delegate fired when operation completes
@param RoomConfig optional room configuration
NOTE: All parameters are by value because ClearTimer/SetTimer can destroy the internal lambda function
```

<a id="sym-543629"></a>

## UChatroom::LeaveChatRoom

Plugins/Online/OnlineFramework/Source/Party/Public/Chatroom.h, строка 65 · prototype

```
UE_API void UChatroom::LeaveChatRoom(const FUniqueNetIdRepl & LocalUserId,const FOnChatRoomLeft & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0543.md#sym-542461)

Комментарий исходника

```
Leave the joined chat room

@param LocalUserId user leaving the chat room
@param CompletionDelegate delegate fired when operation completes
```

<a id="sym-543630"></a>

## UChatroom::OnChatRoomCreatedOrJoined

Plugins/Online/OnlineFramework/Source/Party/Public/Chatroom.h, строка 79 · prototype

```
void UChatroom::OnChatRoomCreatedOrJoined(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,bool bWasSuccessful,const FString & Error,FOnChatRoomCreatedOrJoined CompletionDelegate,FChatRoomConfig RoomConfig)
```

[Разбор связанной реализации](symbols-0543.md#sym-542458)

Комментарий исходника

```
Delegate fired after CreateOrJoinChatRoom completes

@param LocalUserId user joining the chat room
@param RoomId id of room joined
@param bWasSuccessful was the join successful
@param Error error string if not successful
@param CompletionDelegate user passed in delegate
@param RoomConfig room configuration from previous call if needed on retry
```

<a id="sym-543631"></a>

## UChatroom::OnChatRoomLeft

Plugins/Online/OnlineFramework/Source/Party/Public/Chatroom.h, строка 91 · prototype

```
void UChatroom::OnChatRoomLeft(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,bool bWasSuccessful,const FString & Error,FChatRoomId ChatRoomIdCopy,FOnChatRoomLeft CompletionDelegate)
```

[Разбор связанной реализации](symbols-0543.md#sym-542462)

Комментарий исходника

```
Delegate fired after LeaveChatRoom completes

@param LocalUserId user leaving the chat room
@param RoomId id of room left
@param bWasSuccessful was the leave successful
@param Error error string if not successful
@param ChatRoomIdCopy room we are trying to leave
@param CompletionDelegate user passed in delegate
```

<a id="sym-543632"></a>

## UChatroom::ChatRoomLeftInternal

Plugins/Online/OnlineFramework/Source/Party/Public/Chatroom.h, строка 99 · prototype

```
void UChatroom::ChatRoomLeftInternal(const FChatRoomId & RoomId,const FOnChatRoomLeft & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0543.md#sym-542463)

Комментарий исходника

```
Common code called at the end of chat room cleanup

@param RoomId id of the room let
@param CompletionDelegate delegate to fire to notify that the room has been left
```

<a id="sym-543633"></a>

## UChatroom::UnregisterDelegates

Plugins/Online/OnlineFramework/Source/Party/Public/Chatroom.h, строка 124 · prototype

```
UE_API void UChatroom::UnregisterDelegates()
```

[Разбор связанной реализации](symbols-0543.md#sym-542456)

<a id="sym-543634"></a>

## UChatroom::IsOnline

Plugins/Online/OnlineFramework/Source/Party/Public/Chatroom.h, строка 127 · prototype

```
UE_API bool UChatroom::IsOnline() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542465)

Комментарий исходника

```
@return true if the local player is signed in, false otherwise
```

<a id="sym-543635"></a>

## UChatroom::IsAlreadyInChatRoom

Plugins/Online/OnlineFramework/Source/Party/Public/Chatroom.h, строка 130 · prototype

```
UE_API bool UChatroom::IsAlreadyInChatRoom(const FUniqueNetIdRepl & LocalUserId,const FChatRoomId & ChatRoomId) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542466)

Комментарий исходника

```
@return true if the user is already logged as being a part of a given chat room, false otherwise
```

<a id="sym-543636"></a>

## UChatroom::GetWorld

Plugins/Online/OnlineFramework/Source/Party/Public/Chatroom.h, строка 132 · prototype

```
UE_API UWorld * UChatroom::GetWorld() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542468)

<a id="sym-543637"></a>

## UChatroom::GetTimerManager

Plugins/Online/OnlineFramework/Source/Party/Public/Chatroom.h, строка 133 · prototype

```
UE_API FTimerManager & UChatroom::GetTimerManager() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542469)

<a id="sym-543638"></a>

## FSocialInteractionHandle::FSocialInteractionHandle

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionHandle.h, строка 22 · function

```
FSocialInteractionHandle::FSocialInteractionHandle()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-543639"></a>

## FSocialInteractionHandle::IsValid

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionHandle.h, строка 24 · prototype

```
UE_API bool FSocialInteractionHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542547)

<a id="sym-543640"></a>

## FSocialInteractionHandle::operator ==

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionHandle.h, строка 25 · prototype

```
UE_API bool FSocialInteractionHandle::operator ==(const FSocialInteractionHandle & Other) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542548)

<a id="sym-543641"></a>

## FSocialInteractionHandle::operator !=

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionHandle.h, строка 26 · function

```
bool FSocialInteractionHandle::operator !=(const FSocialInteractionHandle & Other) const
```

AST · строки 26–26

```
26 Возвращает !operator==(Other)
```

<a id="sym-543642"></a>

## FSocialInteractionHandle::GetInteractionName

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionHandle.h, строка 28 · prototype

```
UE_API FName FSocialInteractionHandle::GetInteractionName() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542549)

<a id="sym-543643"></a>

## FSocialInteractionHandle::GetDisplayName

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionHandle.h, строка 29 · prototype

```
UE_API FText FSocialInteractionHandle::GetDisplayName(const USocialUser & User) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542550)

<a id="sym-543644"></a>

## FSocialInteractionHandle::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionHandle.h, строка 30 · prototype

```
UE_API FString FSocialInteractionHandle::GetSlashCommandToken() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542551)

<a id="sym-543645"></a>

## FSocialInteractionHandle::IsAvailable

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionHandle.h, строка 32 · prototype

```
UE_API bool FSocialInteractionHandle::IsAvailable(const USocialUser & User) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542552)

<a id="sym-543646"></a>

## FSocialInteractionHandle::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionHandle.h, строка 33 · prototype

```
UE_API void FSocialInteractionHandle::ExecuteInteraction(USocialUser & User) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542553)

<a id="sym-543647"></a>

## FSocialInteractionHandle::ExecuteInteractionWithContext

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionHandle.h, строка 34 · prototype

```
UE_API void FSocialInteractionHandle::ExecuteInteractionWithContext(USocialUser & User,const TMap<FString,FString> & AnalyticsContext) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542554)

<a id="sym-543648"></a>

## FSocialInteractionHandle::FSocialInteractionHandle

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionHandle.h, строка 38 · prototype

```
UE_API FSocialInteractionHandle::FSocialInteractionHandle(const ISocialInteractionWrapper & Wrapper)
```

[Разбор связанной реализации](symbols-0543.md#sym-542546)

<a id="sym-543649"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionMacros.h, строка 8 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnCustomIsInteractionAvailable,const USocialUser &)
```

Явное объявление · строки 8–8

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCustomIsInteractionAvailable,const USocialUser &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-543650"></a>

## ISocialInteractionWrapper::~ISocialInteractionWrapper

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionMacros.h, строка 17 · prototype

```
ISocialInteractionWrapper::~ISocialInteractionWrapper()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-543651"></a>

## ISocialInteractionWrapper::GetInteractionName

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionMacros.h, строка 19 · prototype

```
FName ISocialInteractionWrapper::GetInteractionName() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-543652"></a>

## ISocialInteractionWrapper::GetDisplayName

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionMacros.h, строка 20 · prototype

```
FText ISocialInteractionWrapper::GetDisplayName(const USocialUser & User) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-543653"></a>

## ISocialInteractionWrapper::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionMacros.h, строка 21 · prototype

```
FString ISocialInteractionWrapper::GetSlashCommandToken() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-543654"></a>

## ISocialInteractionWrapper::IsAvailable

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionMacros.h, строка 23 · prototype

```
bool ISocialInteractionWrapper::IsAvailable(const USocialUser & User) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-543655"></a>

## ISocialInteractionWrapper::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionMacros.h, строка 24 · prototype

```
void ISocialInteractionWrapper::ExecuteInteraction(USocialUser & User) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-543656"></a>

## ISocialInteractionWrapper::ExecuteInteractionWithContext

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionMacros.h, строка 25 · prototype

```
void ISocialInteractionWrapper::ExecuteInteractionWithContext(USocialUser & User,const TMap<FString,FString> & AnalyticsContext) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-543657"></a>

## TSocialInteractionWrapper::GetInteractionName

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionMacros.h, строка 32 · function

```
FName TSocialInteractionWrapper::GetInteractionName() const
```

Возвращает результат InteractionT::GetInteractionName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает InteractionT::GetInteractionName()
```

<a id="sym-543658"></a>

## TSocialInteractionWrapper::GetDisplayName

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionMacros.h, строка 33 · function

```
FText TSocialInteractionWrapper::GetDisplayName(const USocialUser & User) const
```

Возвращает результат InteractionT::GetDisplayName с аргументами User. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает InteractionT::GetDisplayName(User)
```

<a id="sym-543659"></a>

## TSocialInteractionWrapper::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionMacros.h, строка 34 · function

```
FString TSocialInteractionWrapper::GetSlashCommandToken() const
```

Возвращает результат InteractionT::GetSlashCommandToken без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает InteractionT::GetSlashCommandToken()
```

<a id="sym-543660"></a>

## TSocialInteractionWrapper::IsAvailable

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionMacros.h, строка 36 · function

```
bool TSocialInteractionWrapper::IsAvailable(const USocialUser & User) const
```

Возвращает результат InteractionT::IsAvailable с аргументами User. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает InteractionT::IsAvailable(User)
```

<a id="sym-543661"></a>

## TSocialInteractionWrapper::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionMacros.h, строка 37 · function

```
void TSocialInteractionWrapper::ExecuteInteraction(USocialUser & User) const
```

Передаёт управление InteractionT::ExecuteInteraction с аргументами User. Сам вызов записан как отдельная инструкция.

AST · строки 37–37

```
37 Вызывает InteractionT::ExecuteInteraction(User)
```

<a id="sym-543662"></a>

## TSocialInteractionWrapper::ExecuteInteractionWithContext

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionMacros.h, строка 38 · function

```
void TSocialInteractionWrapper::ExecuteInteractionWithContext(USocialUser & User,const TMap<FString,FString> & AnalyticsContext) const
```

Передаёт управление InteractionT::ExecuteInteractionWithContext с аргументами User, AnalyticsContext. Сам вызов записан как отдельная инструкция.

AST · строки 38–38

```
38 Вызывает InteractionT::ExecuteInteractionWithContext(User, AnalyticsContext)
```

<a id="sym-543663"></a>

## TSocialInteractionWrapper::TSocialInteractionWrapper

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionMacros.h, строка 42 · function

```
TSocialInteractionWrapper::TSocialInteractionWrapper()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-543664"></a>

## TSocialInteractionWrapper::GetHandle

Plugins/Online/OnlineFramework/Source/Party/Public/Interactions/SocialInteractionMacros.h, строка 44 · function

```
FSocialInteractionHandle TSocialInteractionWrapper::GetHandle() const
```

Возвращает результат FSocialInteractionHandle с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает FSocialInteractionHandle(*this)
```

<a id="sym-543665"></a>

## UE::Party::IsRepDataAsyncLoadingEnabled

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyDataReplicator.h, строка 18 · prototype

```
bool UE::Party::IsRepDataAsyncLoadingEnabled()
```

[Разбор связанной реализации](symbols-0543.md#sym-542564)

<a id="sym-543666"></a>

## FPartyDataReplicatorHelper::ReplicateDataToMembers

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyDataReplicator.h, строка 25 · prototype

```
void FPartyDataReplicatorHelper::ReplicateDataToMembers(const FOnlinePartyRepDataBase & RepDataInstance,const UScriptStruct & RepDataType,const FOnlinePartyData & ReplicationPayload)
```

[Разбор связанной реализации](symbols-0543.md#sym-542565)

<a id="sym-543667"></a>

## TPartyDataReplicator::~TPartyDataReplicator

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyDataReplicator.h, строка 36 · function

```
TPartyDataReplicator::~TPartyDataReplicator()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Reset()
```

<a id="sym-543668"></a>

## TPartyDataReplicator::operator ->

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyDataReplicator.h, строка 41 · function

```
const RepDataT * TPartyDataReplicator::operator ->() const
```

AST · строки 41–41

```
41 Вызывает check(RepDataPtr)
41 Возвращает RepDataPtr
```

<a id="sym-543669"></a>

## TPartyDataReplicator::operator ->

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyDataReplicator.h, строка 42 · function

```
RepDataT * TPartyDataReplicator::operator ->()
```

AST · строки 42–42

```
42 Вызывает check(RepDataPtr)
42 Возвращает RepDataPtr
```

<a id="sym-543670"></a>

## TPartyDataReplicator::operator *

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyDataReplicator.h, строка 43 · function

```
const RepDataT & TPartyDataReplicator::operator *() const
```

Границы Ctags · строки 43–43

```
43 Возвращает *RepDataPtr
```

<a id="sym-543671"></a>

## TPartyDataReplicator::operator *

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyDataReplicator.h, строка 44 · function

```
RepDataT & TPartyDataReplicator::operator *()
```

Границы Ctags · строки 44–44

```
44 Возвращает *RepDataPtr
```

<a id="sym-543672"></a>

## TPartyDataReplicator::AddReferencedObjects

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyDataReplicator.h, строка 46 · function

```
void TPartyDataReplicator::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами RepDataType. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Collector.AddReferencedObject(RepDataType)
```

<a id="sym-543673"></a>

## TPartyDataReplicator::GetReferencerName

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyDataReplicator.h, строка 51 · function

```
FString TPartyDataReplicator::GetReferencerName() const
```

AST · строки 51–54

```
53 Возвращает "TPartyDataReplicator"
```

<a id="sym-543674"></a>

## TPartyDataReplicator::IsValid

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyDataReplicator.h, строка 56 · function

```
bool TPartyDataReplicator::IsValid() const
```

AST · строки 56–56

```
56 Возвращает RepDataType && RepDataPtr && RepDataCopy
```

<a id="sym-543675"></a>

## TPartyDataReplicator::EstablishRepDataInstance

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyDataReplicator.h, строка 59 · function

```
void TPartyDataReplicator::EstablishRepDataInstance(ChildRepDataT & RepDataInstance)
```

AST · строки 59–71

```
61 Операция — static_assert(TIsDerivedFrom<ChildRepDataT, RepDataT>::IsDerived, "Incompatible RepData child struct type");
63 Вызывает static_cast<FOnlinePartyRepDataBase*>(&RepDataInstance)->OnDataChanged.BindRaw(this, &TPartyDataReplicator::HandleRepDataChanged)
65 Записывает в RepDataPtr значение &RepDataInstance
66 Записывает в RepDataType значение ChildRepDataT::StaticStruct()
68 Записывает в RepDataCopy значение (ChildRepDataT*)FMemory::Malloc(RepDataType->GetCppStructOps()->GetSize(), RepDataType->GetCppStructOps()->GetAlignment())
69 Вызывает RepDataType->GetCppStructOps()->Construct(RepDataCopy)
70 Вызывает RepDataType->GetCppStructOps()->Copy(RepDataCopy, RepDataPtr, 1)
```

<a id="sym-543676"></a>

## TPartyDataReplicator::Flush

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyDataReplicator.h, строка 73 · function

```
void TPartyDataReplicator::Flush()
```

AST · строки 73–83

```
76 Если (UpdateTickerHandle.IsValid())
79   Вызывает FTSTicker::RemoveTicker(UpdateTickerHandle)
80   Вызывает UpdateTickerHandle.Reset()
81   Вызывает DeferredHandleReplicateChanges(0.f)
```

<a id="sym-543677"></a>

## TPartyDataReplicator::ProcessReceivedData

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyDataReplicator.h, строка 86 · function

```
void TPartyDataReplicator::ProcessReceivedData(TNotNull<OwningObjectT * > Owner,const FOnlinePartyData & IncomingPartyData,bool bCompareToPrevious=true)
```

AST · строки 86–162

```
88 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("TPartyDataReplicator::ProcessReceivedData")
91 Если (!static_cast<FOnlinePartyRepDataBase*>(RepDataPtr)->CanEditData())
93   Если (UE::Party::IsRepDataAsyncLoadingEnabled())
101     Если (!PendingRepData)
104       Записывает в PendingRepData значение (RepDataT*)FMemory::Malloc(RepDataType->GetCppStructOps()->GetSize(), RepDataType->GetCppStructOps()->GetAlignment())
105       Вызывает RepDataType->GetCppStructOps()->Construct(PendingRepData)
110     Вызывает RepDataType->GetCppStructOps()->Copy(PendingRepData, RepDataPtr, 1)
113     Если (FVariantDataConverter::VariantMapToUStruct(IncomingPartyData.GetKeyValAttrs(), RepDataType, PendingRepData, 0, CPF_Transient | CPF_RepSkip))
115       Объявляет — FStreamableAsyncLoadParams LoadParams;
117       Вызывает static_cast<FOnlinePartyRepDataBase*>(PendingRepData)->GetAssetsToAsyncLoad(LoadParams.TargetsToStream)
119       Объявляет — TSharedPtr<FStreamableHandle> LoadHandle = UAssetManager::GetStreamableManager().RequestAsyncLoad(MoveTemp(LoadParams));
121       Объявляет — static int32 NextId = 0;
122       Объявляет — const int32 RequestId = ++NextId;
124       Объявляет — FQueuedRepData QueuedData;
125       Записывает в QueuedData.LoadHandle значение LoadHandle
126       Записывает в QueuedData.KeyValueAttrs значение IncomingPartyData.GetKeyValAttrs()
127       Записывает в QueuedData.Id значение RequestId
128       Записывает в QueuedData.bCompareToPrevious значение bCompareToPrevious
131       Вызывает RepDataLoadQueue.Push(MoveTemp(QueuedData))
133       Если (LoadHandle.IsValid() && LoadHandle->IsLoadingInProgress())
135         Вызывает UE_LOGF(LogParty, Verbose, "Queueing RepData load request %d for %ls. Loading %d assets.", RequestId, *(Owner->GetName()), LoadParams.TargetsToStream.Num())
138         Вызывает LoadHandle->BindCompleteDelegate( FStreamableDelegate::CreateWeakLambda(Owner, [this] { ProcessLoadQueue(); }))
144       Иначе
146         Вызывает UE_LOGF(LogParty, Verbose, "Queueing RepData request %d for %ls. All required assets already loaded.", RequestId, *(Owner->GetName()))
149         Вызывает ProcessLoadQueue()
152     Иначе
154       Вызывает UE_LOGF(LogParty, Error, "Failed to serialize received party data!")
157   Иначе
159     Вызывает PostReceiveData(IncomingPartyData.GetKeyValAttrs(), bCompareToPrevious)
```

<a id="sym-543678"></a>

## TPartyDataReplicator::ProcessReceivedData::__anon619df76d0102

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyDataReplicator.h, строка 140 · function

```
TPartyDataReplicator::ProcessReceivedData::__anon619df76d0102
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [this]
141 Вызывает ProcessLoadQueue()
```

<a id="sym-543679"></a>

## TPartyDataReplicator::Reset

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyDataReplicator.h, строка 164 · function

```
void TPartyDataReplicator::Reset()
```

AST · строки 164–201

```
166 Если (RepDataPtr)
168   Вызывает static_cast<FOnlinePartyRepDataBase*>(RepDataPtr)->OnDataChanged.Unbind()
169   Записывает в RepDataPtr значение nullptr
171 Если (RepDataType)
173   Если (PendingRepData)
175     Вызывает RepDataType->GetCppStructOps()->Destruct(PendingRepData)
176     Вызывает FMemory::Free(PendingRepData)
177     Записывает в PendingRepData значение nullptr
179   Если (RepDataCopy)
181     Вызывает RepDataType->GetCppStructOps()->Destruct(RepDataCopy)
182     Вызывает FMemory::Free(RepDataCopy)
183     Записывает в RepDataCopy значение nullptr
185   Записывает в RepDataType значение nullptr
187 Если (UpdateTickerHandle.IsValid())
189   Вызывает FTSTicker::RemoveTicker(UpdateTickerHandle)
190   Вызывает UpdateTickerHandle.Reset()
193 Перебор — for (FQueuedRepData& Request : RepDataLoadQueue)
195   Если (Request.LoadHandle.IsValid())
197     Вызывает Request.LoadHandle->CancelHandle()
200 Вызывает RepDataLoadQueue.Empty()
```

<a id="sym-543680"></a>

## TPartyDataReplicator::HandleRepDataChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyDataReplicator.h, строка 204 · function

```
void TPartyDataReplicator::HandleRepDataChanged()
```

AST · строки 204–210

```
206 Если (!UpdateTickerHandle.IsValid())
208   Записывает в UpdateTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &TPartyDataReplicator::DeferredHandleReplicateChanges))
```

<a id="sym-543681"></a>

## TPartyDataReplicator::DeferredHandleReplicateChanges

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyDataReplicator.h, строка 212 · function

```
bool TPartyDataReplicator::DeferredHandleReplicateChanges(float)
```

AST · строки 212–228

```
214 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_TPartyDataReplicator_DeferredHandleReplicateChanges)
217 Вызывает UpdateTickerHandle.Reset()
219 Объявляет — FOnlinePartyData OnlinePartyData;
220 Если (FVariantDataConverter::UStructToVariantMap(RepDataType, RepDataPtr, OnlinePartyData.GetKeyValAttrs(), 0, CPF_Transient | CPF_RepSkip))
222   Вызывает FPartyDataReplicatorHelper::ReplicateDataToMembers(*RepDataPtr, *RepDataType, OnlinePartyData)
225   Вызывает ensure(RepDataType->GetCppStructOps()->Copy(RepDataCopy, RepDataPtr, 1))
227 Возвращает false
```

<a id="sym-543682"></a>

## TPartyDataReplicator::PostReceiveData

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyDataReplicator.h, строка 230 · function

```
void TPartyDataReplicator::PostReceiveData(const FOnlineKeyValuePairs<FString,FVariantData> & KeyValueAttrs,bool bCompareToPrevious,TSharedPtr<FStreamableHandle> ResourceHandle=nullptr)
```

AST · строки 230–259

```
232 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("TPartyDataReplicator::PostReceiveData")
234 Объявляет — bool bRepDataUpdated = false;
235 Если (UE::Party::IsRepDataAsyncLoadingEnabled())
239   Записывает в bRepDataUpdated значение FVariantDataConverter::ApplyVariantMapToUnchangedProperties(KeyValueAttrs, RepDataType, RepDataPtr, RepDataCopy, 0, CPF_Transient | CPF_RepSkip)
241 Иначе
243   Записывает в bRepDataUpdated значение FVariantDataConverter::VariantMapToUStruct(KeyValueAttrs, RepDataType, RepDataPtr, 0, CPF_Transient | CPF_RepSkip)
246 Если (bRepDataUpdated)
248   Вызывает static_cast<FOnlinePartyRepDataBase*>(RepDataPtr)->PostReplication(*RepDataCopy, MoveTemp(ResourceHandle))
249   Если (bCompareToPrevious)
251     Вызывает static_cast<FOnlinePartyRepDataBase*>(RepDataPtr)->CompareAgainst(*RepDataCopy)
253   Вызывает ensure(RepDataType->GetCppStructOps()->Copy(RepDataCopy, RepDataPtr, 1))
255 Иначе
257   Вызывает UE_LOGF(LogParty, Error, "Failed to serialize received party data!")
```

<a id="sym-543683"></a>

## TPartyDataReplicator::ProcessLoadQueue

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyDataReplicator.h, строка 261 · function

```
void TPartyDataReplicator::ProcessLoadQueue()
```

AST · строки 261–288

```
263 Объявляет — int32 Index = 0;
266 Цикл с условием — while (Index < RepDataLoadQueue.Num())
268   Объявляет — FQueuedRepData& Request = RepDataLoadQueue[Index];
271   Если (Request.LoadHandle.IsValid() && Request.LoadHandle->IsLoadingInProgress())
273     Вызывает UE_LOGF(LogParty, Verbose, "Waiting for RepData request %d to finish loading. %d requests in the queue.", Request.Id, RepDataLoadQueue.Num())
274     Выходит из ближайшего цикла или switch — break;
277   Вызывает UE_LOGF(LogParty, Verbose, "Applying loaded RepData request %d.", Request.Id)
278   Вызывает PostReceiveData(Request.KeyValueAttrs, Request.bCompareToPrevious, MoveTemp(Request.LoadHandle))
280   Операция — ++Index
283 Если (Index > 0)
286   Вызывает RepDataLoadQueue.RemoveAt(0, Index, EAllowShrinking::No)
```

<a id="sym-543684"></a>

## FPartyMemberPlatformData::operator ==

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 27 · function

```
bool FPartyMemberPlatformData::operator ==(const FPartyMemberPlatformData & Other) const
```

AST · строки 27–27

```
27 Возвращает Platform == Other.Platform && UniqueId == Other.UniqueId && SessionId == Other.SessionId
```

<a id="sym-543685"></a>

## FPartyMemberPlatformData::operator !=

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 28 · function

```
bool FPartyMemberPlatformData::operator !=(const FPartyMemberPlatformData & Other) const
```

AST · строки 28–28

```
28 Возвращает !operator==(Other)
```

<a id="sym-543686"></a>

## FPartyMemberJoinInProgressRequest::operator ==

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 53 · function

```
bool FPartyMemberJoinInProgressRequest::operator ==(const FPartyMemberJoinInProgressRequest & Other) const
```

AST · строки 53–53

```
53 Возвращает Target == Other.Target && Time == Other.Time
```

<a id="sym-543687"></a>

## FPartyMemberJoinInProgressRequest::operator !=

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 54 · function

```
bool FPartyMemberJoinInProgressRequest::operator !=(const FPartyMemberJoinInProgressRequest & Other) const
```

AST · строки 54–54

```
54 Возвращает !operator==(Other)
```

<a id="sym-543688"></a>

## FPartyMemberJoinInProgressResponse::operator ==

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 72 · function

```
bool FPartyMemberJoinInProgressResponse::operator ==(const FPartyMemberJoinInProgressResponse & Other) const
```

AST · строки 72–78

```
74 Возвращает Requester == Other.Requester && RequestTime == Other.RequestTime && ResponseTime == Other.ResponseTime && DenialReason == Other.DenialReason
```

<a id="sym-543689"></a>

## FPartyMemberJoinInProgressResponse::operator !=

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 79 · function

```
bool FPartyMemberJoinInProgressResponse::operator !=(const FPartyMemberJoinInProgressResponse & Other) const
```

AST · строки 79–79

```
79 Возвращает !operator==(Other)
```

<a id="sym-543690"></a>

## FPartyMemberJoinInProgressData::operator ==

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 109 · function

```
bool FPartyMemberJoinInProgressData::operator ==(const FPartyMemberJoinInProgressData & Other) const
```

AST · строки 109–109

```
109 Возвращает Request == Other.Request && Responses == Other.Responses
```

<a id="sym-543691"></a>

## FPartyMemberJoinInProgressData::operator !=

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 110 · function

```
bool FPartyMemberJoinInProgressData::operator !=(const FPartyMemberJoinInProgressData & Other) const
```

AST · строки 110–110

```
110 Возвращает !operator==(Other)
```

<a id="sym-543692"></a>

## FPartyMemberRepData::FPartyMemberRepData

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 128 · function

```
FPartyMemberRepData::FPartyMemberRepData()
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-543693"></a>

## FPartyMemberRepData::operator =

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 129 · function

```
FPartyMemberRepData & FPartyMemberRepData::operator =(const FPartyMemberRepData & Other)
```

Границы Ctags · строки 129–143

```
131 Вызывает FOnlinePartyRepDataBase::operator=(Other)
135 Записывает в OwnerMember значение Other.OwnerMember
136 Записывает в bAllowOwnerless значение Other.bAllowOwnerless
137 Записывает в PlatformData значение Other.PlatformData
138 Записывает в CrossplayPreference значение Other.CrossplayPreference
139 Записывает в JoinMethod значение Other.JoinMethod
140 Записывает в JoinInProgressData значение Other.JoinInProgressData
142 Возвращает *this
```

<a id="sym-543694"></a>

## FPartyMemberRepData::SetOwningMember

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 144 · prototype

```
UE_API void FPartyMemberRepData::SetOwningMember(const class UPartyMember & InOwnerMember)
```

[Разбор связанной реализации](symbols-0543.md#sym-542566)

<a id="sym-543695"></a>

## FPartyMemberRepData::MarkOwnerless

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 146 · prototype

```
UE_API void FPartyMemberRepData::MarkOwnerless()
```

[Разбор связанной реализации](symbols-0543.md#sym-542567)

Комментарий исходника

```
Mark the party data as ownerless. This will bypass any "CanEdit" checks. Useful for using this object in a test context.
```

<a id="sym-543696"></a>

## FPartyMemberRepData::CanEditData

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 149 · prototype

```
UE_API bool FPartyMemberRepData::CanEditData() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542568)

<a id="sym-543697"></a>

## FPartyMemberRepData::CompareAgainst

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 150 · prototype

```
UE_API void FPartyMemberRepData::CompareAgainst(const FOnlinePartyRepDataBase & OldData) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542569)

<a id="sym-543698"></a>

## FPartyMemberRepData::GetOwnerParty

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 151 · prototype

```
UE_API const USocialParty * FPartyMemberRepData::GetOwnerParty() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542570)

<a id="sym-543699"></a>

## FPartyMemberRepData::GetOwningMember

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 152 · prototype

```
UE_API const UPartyMember * FPartyMemberRepData::GetOwningMember() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542571)

<a id="sym-543700"></a>

## FPartyMemberRepData::EXPOSE_REP_DATA_PROPERTY

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 168 · prototype

```
FPartyMemberRepData::EXPOSE_REP_DATA_PROPERTY(FPartyMemberRepData,ECrossplayPreference,CrossplayPreference)
```

[Одноимённые определения макроса](macros.md#macro-529)

<a id="sym-543701"></a>

## FPartyMemberRepData::EXPOSE_REP_DATA_PROPERTY

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 173 · prototype

```
FPartyMemberRepData::EXPOSE_REP_DATA_PROPERTY(FPartyMemberRepData,FString,JoinMethod)
```

[Одноимённые определения макроса](macros.md#macro-529)

<a id="sym-543702"></a>

## FPartyMemberRepData::EXPOSE_USTRUCT_REP_DATA_PROPERTY

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 178 · prototype

```
FPartyMemberRepData::EXPOSE_USTRUCT_REP_DATA_PROPERTY(FPartyMemberRepData,FPartyMemberJoinInProgressRequest,JoinInProgressData,Request)
```

[Одноимённые определения макроса](macros.md#macro-530)

<a id="sym-543703"></a>

## FPartyMemberRepData::EXPOSE_USTRUCT_REP_DATA_PROPERTY

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 179 · prototype

```
FPartyMemberRepData::EXPOSE_USTRUCT_REP_DATA_PROPERTY(FPartyMemberRepData,TArray<FPartyMemberJoinInProgressResponse>,JoinInProgressData,Responses)
```

[Одноимённые определения макроса](macros.md#macro-530)

<a id="sym-543704"></a>

## UPartyMember::UPartyMember

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 193 · prototype

```
UE_API UPartyMember::UPartyMember()
```

[Разбор связанной реализации](symbols-0543.md#sym-542582)

<a id="sym-543705"></a>

## UPartyMember::BeginDestroy

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 195 · prototype

```
UE_API void UPartyMember::BeginDestroy()
```

[Разбор связанной реализации](symbols-0543.md#sym-542583)

<a id="sym-543706"></a>

## UPartyMember::CanPromoteToLeader

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 197 · prototype

```
UE_API bool UPartyMember::CanPromoteToLeader(const ULocalPlayer & PerformingPlayer) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542588)

<a id="sym-543707"></a>

## UPartyMember::PromoteToPartyLeader

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 198 · prototype

```
UE_API bool UPartyMember::PromoteToPartyLeader(const ULocalPlayer & PerformingPlayer)
```

[Разбор связанной реализации](symbols-0543.md#sym-542589)

<a id="sym-543708"></a>

## UPartyMember::CanKickFromParty

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 199 · prototype

```
UE_API bool UPartyMember::CanKickFromParty(const ULocalPlayer & PerformingPlayer) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542590)

<a id="sym-543709"></a>

## UPartyMember::KickFromParty

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 200 · prototype

```
UE_API bool UPartyMember::KickFromParty(const ULocalPlayer & PerformingPlayer)
```

[Разбор связанной реализации](symbols-0543.md#sym-542591)

<a id="sym-543710"></a>

## UPartyMember::IsInitialized

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 202 · prototype

```
UE_API bool UPartyMember::IsInitialized() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542592)

<a id="sym-543711"></a>

## UPartyMember::IsPartyLeader

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 203 · prototype

```
UE_API bool UPartyMember::IsPartyLeader() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542600)

<a id="sym-543712"></a>

## UPartyMember::IsLocalPlayer

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 204 · prototype

```
UE_API bool UPartyMember::IsLocalPlayer() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542601)

<a id="sym-543713"></a>

## UPartyMember::GetParty

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 206 · prototype

```
UE_API USocialParty & UPartyMember::GetParty() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542593)

<a id="sym-543714"></a>

## UPartyMember::GetPrimaryNetId

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 207 · prototype

```
UE_API FUniqueNetIdRepl UPartyMember::GetPrimaryNetId() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542594)

<a id="sym-543715"></a>

## UPartyMember::GetRepData

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 208 · function

```
const FPartyMemberRepData & UPartyMember::GetRepData() const
```

Границы Ctags · строки 208–208

```
208 Возвращает *MemberDataReplicator
```

<a id="sym-543716"></a>

## UPartyMember::GetSocialUser

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 210 · prototype

```
UE_API USocialUser & UPartyMember::GetSocialUser() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542595)

Комментарий исходника

```
Get the default social user. NOTE: This method will be deprecated in the future. Prefer GetSocialUser(InLocalUserId).
```

<a id="sym-543717"></a>

## UPartyMember::GetSocialUser

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 216 · prototype

```
UE_API USocialUser * UPartyMember::GetSocialUser(const FUniqueNetIdRepl & InLocalUserId) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542596)

Комментарий исходника

```
Get the social user for a local player
@param InLocalUserId the primary user id of the local user to get the social user for.
@return the social user registered for this party member and local user. May be null if InLocalUserId does not map to a social toolkit, otherwise expected to be non-null.
```

<a id="sym-543718"></a>

## UPartyMember::GetMemberConnectionStatus

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 218 · prototype

```
UE_API EMemberConnectionStatus UPartyMember::GetMemberConnectionStatus() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542613)

<a id="sym-543719"></a>

## UPartyMember::GetDisplayName

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 220 · prototype

```
UE_API FString UPartyMember::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542597)

<a id="sym-543720"></a>

## UPartyMember::GetPlatformOssName

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 221 · prototype

```
UE_API FName UPartyMember::GetPlatformOssName() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542598)

<a id="sym-543721"></a>

## UPartyMember::DECLARE_EVENT

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 223 · prototype

```
UPartyMember::DECLARE_EVENT(UPartyMember,FOnPartyMemberStateChanged)
```

Явное объявление · строки 223–223

```
Объявляет событие. Аргументы объявления — (UPartyMember,FOnPartyMemberStateChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-543722"></a>

## UPartyMember::OnInitializationComplete

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 224 · function

```
FOnPartyMemberStateChanged & UPartyMember::OnInitializationComplete() const
```

Границы Ctags · строки 224–224

```
224 Возвращает OnMemberInitializedEvent
```

<a id="sym-543723"></a>

## UPartyMember::OnPromotedToLeader

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 225 · function

```
FOnPartyMemberStateChanged & UPartyMember::OnPromotedToLeader() const
```

Границы Ctags · строки 225–225

```
225 Возвращает OnPromotedToLeaderEvent
```

<a id="sym-543724"></a>

## UPartyMember::OnDemoted

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 226 · function

```
FOnPartyMemberStateChanged & UPartyMember::OnDemoted() const
```

Границы Ctags · строки 226–226

```
226 Возвращает OnDemotedEvent
```

<a id="sym-543725"></a>

## UPartyMember::OnMemberConnectionStatusChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 227 · function

```
FOnPartyMemberStateChanged & UPartyMember::OnMemberConnectionStatusChanged() const
```

Границы Ctags · строки 227–227

```
227 Возвращает OnMemberConnectionStatusChangedEvent
```

<a id="sym-543726"></a>

## UPartyMember::OnDisplayNameChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 228 · function

```
FOnPartyMemberStateChanged & UPartyMember::OnDisplayNameChanged() const
```

Границы Ctags · строки 228–228

```
228 Возвращает OnDisplayNameChangedEvent
```

<a id="sym-543727"></a>

## UPartyMember::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 230 · function

```
UPartyMember::DECLARE_EVENT_OneParam(UPartyMember,FOnPartyMemberLeft,EMemberExitedReason)
```

Границы Ctags · строки 230–231

```
231 Возвращает OnLeftPartyEvent
```

<a id="sym-543728"></a>

## UPartyMember::ToDebugString

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 233 · prototype

```
UE_API FString UPartyMember::ToDebugString(bool bIncludePartyId=true) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542599)

<a id="sym-543729"></a>

## UPartyMember::InitializePartyMember

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 236 · prototype

```
UE_API void UPartyMember::InitializePartyMember(const FOnlinePartyMemberConstRef & OssMember,FSimpleDelegate && OnInitComplete)
```

[Разбор связанной реализации](symbols-0543.md#sym-542584)

<a id="sym-543730"></a>

## UPartyMember::GetMutableRepData

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 238 · function

```
FPartyMemberRepData & UPartyMember::GetMutableRepData()
```

Границы Ctags · строки 238–238

```
238 Возвращает *MemberDataReplicator
```

<a id="sym-543731"></a>

## UPartyMember::NotifyMemberDataReceived

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 239 · prototype

```
UE_API void UPartyMember::NotifyMemberDataReceived(const FOnlinePartyData & MemberData)
```

[Разбор связанной реализации](symbols-0543.md#sym-542602)

<a id="sym-543732"></a>

## UPartyMember::NotifyMemberPromoted

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 240 · prototype

```
UE_API void UPartyMember::NotifyMemberPromoted()
```

[Разбор связанной реализации](symbols-0543.md#sym-542603)

<a id="sym-543733"></a>

## UPartyMember::NotifyMemberDemoted

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 241 · prototype

```
UE_API void UPartyMember::NotifyMemberDemoted()
```

[Разбор связанной реализации](symbols-0543.md#sym-542604)

<a id="sym-543734"></a>

## UPartyMember::NotifyRemovedFromParty

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 242 · prototype

```
UE_API void UPartyMember::NotifyRemovedFromParty(EMemberExitedReason ExitReason)
```

[Разбор связанной реализации](symbols-0543.md#sym-542605)

<a id="sym-543735"></a>

## UPartyMember::FinishInitializing

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 245 · prototype

```
UE_API void UPartyMember::FinishInitializing()
```

[Разбор связанной реализации](symbols-0543.md#sym-542606)

<a id="sym-543736"></a>

## UPartyMember::InitializeLocalMemberRepData

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 246 · prototype

```
UE_API void UPartyMember::InitializeLocalMemberRepData()
```

[Разбор связанной реализации](symbols-0543.md#sym-542586)

<a id="sym-543737"></a>

## UPartyMember::OnMemberPromotedInternal

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 248 · prototype

```
UE_API void UPartyMember::OnMemberPromotedInternal()
```

[Разбор связанной реализации](symbols-0543.md#sym-542607)

<a id="sym-543738"></a>

## UPartyMember::OnMemberDemotedInternal

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 249 · prototype

```
UE_API void UPartyMember::OnMemberDemotedInternal()
```

[Разбор связанной реализации](symbols-0543.md#sym-542608)

<a id="sym-543739"></a>

## UPartyMember::OnRemovedFromPartyInternal

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 250 · prototype

```
UE_API void UPartyMember::OnRemovedFromPartyInternal(EMemberExitedReason ExitReason)
```

[Разбор связанной реализации](symbols-0543.md#sym-542609)

<a id="sym-543740"></a>

## UPartyMember::Shutdown

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 251 · prototype

```
UE_API void UPartyMember::Shutdown()
```

[Разбор связанной реализации](symbols-0543.md#sym-542587)

<a id="sym-543741"></a>

## UPartyMember::GetOSSPartyMember

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 255 · function

```
TSharedPtr<const FOnlinePartyMember> UPartyMember::GetOSSPartyMember() const
```

AST · строки 255–255

```
255 Возвращает OssPartyMember
```

<a id="sym-543742"></a>

## UPartyMember::InitializeSocialUserForToolkit

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 258 · prototype

```
UE_API void UPartyMember::InitializeSocialUserForToolkit(USocialToolkit & Toolkit)
```

[Разбор связанной реализации](symbols-0543.md#sym-542610)

<a id="sym-543743"></a>

## UPartyMember::HandleSocialUserInitialized

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 259 · prototype

```
UE_API void UPartyMember::HandleSocialUserInitialized(USocialUser & InitializedUser)
```

[Разбор связанной реализации](symbols-0543.md#sym-542612)

<a id="sym-543744"></a>

## UPartyMember::HandleMemberConnectionStatusChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 260 · prototype

```
UE_API void UPartyMember::HandleMemberConnectionStatusChanged(const FUniqueNetId & ChangedUserId,const EMemberConnectionStatus NewMemberConnectionStatus,const EMemberConnectionStatus PreviousMemberConnectionStatus)
```

[Разбор связанной реализации](symbols-0543.md#sym-542614)

<a id="sym-543745"></a>

## UPartyMember::HandleMemberAttributeChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 261 · prototype

```
UE_API void UPartyMember::HandleMemberAttributeChanged(const FUniqueNetId & ChangedUserId,const FString & Attribute,const FString & NewValue,const FString & OldValue)
```

[Разбор связанной реализации](symbols-0543.md#sym-542615)

<a id="sym-543746"></a>

## UPartyMember::OnSocialToolkitCreated

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 262 · prototype

```
UE_API void UPartyMember::OnSocialToolkitCreated(USocialToolkit & Toolkit)
```

[Разбор связанной реализации](symbols-0543.md#sym-542616)

<a id="sym-543747"></a>

## UPartyMember::OnSocialToolkitDestroyed

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 263 · prototype

```
UE_API void UPartyMember::OnSocialToolkitDestroyed(USocialToolkit & Toolkit)
```

[Разбор связанной реализации](symbols-0543.md#sym-542619)

<a id="sym-543748"></a>

## UPartyMember::OnSocialToolkitLoggedIn

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 264 · prototype

```
UE_API void UPartyMember::OnSocialToolkitLoggedIn(USocialToolkit & Toolkit)
```

[Разбор связанной реализации](symbols-0543.md#sym-542618)

<a id="sym-543749"></a>

## UPartyMember::FRIEND_ENUM_CLASS_FLAGS

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 278 · prototype

```
UPartyMember::FRIEND_ENUM_CLASS_FLAGS(EInitializingFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-543750"></a>

## UE::OnlineFramework::OnPartyMemberInitializeComplete

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyMember.h, строка 305 · prototype

```
void UE::OnlineFramework::OnPartyMemberInitializeComplete(UPartyMember & InPartyMember,FSimpleDelegate && InDelegate)
```

[Разбор связанной реализации](symbols-0543.md#sym-542630)

Комментарий исходника

```
Utility method to trigger a delegate when a party member is initialized, or trigger immediately if already initialized.
Avoids needing to use the pattern 'if (Member->IsInitialized()) { DoWork(); } else { Member->OnInitializationComplete().Add...'
@param InPartyMember the party member
@param InDelegate the delegate to trigger when initialization is complete (or trigger immediately if already initialized)
```

<a id="sym-543751"></a>

## ToString

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 150 · prototype

```
const TCHAR * ToString(EPartyJoinDenialReason Type)
```

[Разбор связанной реализации](symbols-0543.md#sym-542768)

<a id="sym-543752"></a>

## LexToString

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 200 · prototype

```
const TCHAR * LexToString(ESocialPartyInviteFailureReason Type)
```

[Разбор связанной реализации](symbols-0543.md#sym-542769)

<a id="sym-543753"></a>

## FPartyPlatformSessionInfo::operator ==

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 224 · prototype

```
bool FPartyPlatformSessionInfo::operator ==(const FString & InSessionType) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542753)

<a id="sym-543754"></a>

## FPartyPlatformSessionInfo::operator ==

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 225 · prototype

```
bool FPartyPlatformSessionInfo::operator ==(const FPartyPlatformSessionInfo & Other) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542752)

<a id="sym-543755"></a>

## FPartyPlatformSessionInfo::operator !=

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 226 · function

```
bool FPartyPlatformSessionInfo::operator !=(const FPartyPlatformSessionInfo & Other) const
```

AST · строки 226–226

```
226 Возвращает !(*this == Other)
```

<a id="sym-543756"></a>

## FPartyPlatformSessionInfo::ToDebugString

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 228 · prototype

```
FString FPartyPlatformSessionInfo::ToDebugString() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542754)

<a id="sym-543757"></a>

## FPartyPlatformSessionInfo::IsSessionOwner

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 229 · prototype

```
bool FPartyPlatformSessionInfo::IsSessionOwner(const UPartyMember & PartyMember) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542755)

<a id="sym-543758"></a>

## FPartyPlatformSessionInfo::IsInSession

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 230 · prototype

```
bool FPartyPlatformSessionInfo::IsInSession(const UPartyMember & PartyMember) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542756)

<a id="sym-543759"></a>

## FPartyPrivacySettings::operator ==

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 251 · prototype

```
bool FPartyPrivacySettings::operator ==(const FPartyPrivacySettings & Other) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542757)

<a id="sym-543760"></a>

## FPartyPrivacySettings::operator !=

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 252 · function

```
bool FPartyPrivacySettings::operator !=(const FPartyPrivacySettings & Other) const
```

AST · строки 252–252

```
252 Возвращает !operator==(Other)
```

<a id="sym-543761"></a>

## FPartyPrivacySettings::FPartyPrivacySettings

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 254 · function

```
FPartyPrivacySettings::FPartyPrivacySettings()
```

AST · строки 254–254

```
254 Пустое тело функции.
```

<a id="sym-543762"></a>

## FPartyJoinDenialReason::FPartyJoinDenialReason

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 262 · function

```
FPartyJoinDenialReason::FPartyJoinDenialReason()
```

AST · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-543763"></a>

## FPartyJoinDenialReason::FPartyJoinDenialReason

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 263 · function

```
FPartyJoinDenialReason::FPartyJoinDenialReason(int32 DenialReasonCode)
```

AST · строки 263–269

```
265 Если (ensure(DenialReasonCode >= 0 && DenialReasonCode < (uint8)EPartyJoinDenialReason::MAX))
267   Записывает в DenialReason значение (EPartyJoinDenialReason)DenialReasonCode
```

<a id="sym-543764"></a>

## FPartyJoinDenialReason::FPartyJoinDenialReason

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 272 · function

```
FPartyJoinDenialReason::FPartyJoinDenialReason(CustomReasonEnumT CustomReason)
```

AST · строки 272–275

```
273 Инициализирует — : FPartyJoinDenialReason((int32)CustomReason)
274 Пустое тело функции.
```

<a id="sym-543765"></a>

## FPartyJoinDenialReason::operator ==

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 277 · function

```
bool FPartyJoinDenialReason::operator ==(const FPartyJoinDenialReason & Other) const
```

Результат определяет оператор == для левого операнда DenialReason и правого операнда Other.DenialReason.

AST · строки 277–277

```
277 Возвращает DenialReason == Other.DenialReason
```

<a id="sym-543766"></a>

## FPartyJoinDenialReason::operator ==

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 278 · function

```
bool FPartyJoinDenialReason::operator ==(int32 ReasonCode) const
```

AST · строки 278–278

```
278 Возвращает (int32)DenialReason == ReasonCode
```

<a id="sym-543767"></a>

## FPartyJoinDenialReason::operator ==

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 281 · function

```
bool FPartyJoinDenialReason::operator ==(CustomReasonEnumT CustomReason) const
```

AST · строки 281–281

```
281 Возвращает (uint8)DenialReason == (uint8)CustomReason
```

<a id="sym-543768"></a>

## FPartyJoinDenialReason::operator int32

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 283 · function

```
FPartyJoinDenialReason::operator int32() const
```

Границы Ctags · строки 283–283

```
283 Возвращает (int32)DenialReason
```

<a id="sym-543769"></a>

## FPartyJoinDenialReason::HasAnyReason

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 285 · function

```
bool FPartyJoinDenialReason::HasAnyReason() const
```

Результат определяет оператор != для левого операнда DenialReason и правого операнда EPartyJoinDenialReason::NoReason.

AST · строки 285–285

```
285 Возвращает DenialReason != EPartyJoinDenialReason::NoReason
```

<a id="sym-543770"></a>

## FPartyJoinDenialReason::HasCustomReason

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 286 · function

```
bool FPartyJoinDenialReason::HasCustomReason() const
```

Результат определяет оператор >= для левого операнда DenialReason и правого операнда EPartyJoinDenialReason::CustomReason0.

AST · строки 286–286

```
286 Возвращает DenialReason >= EPartyJoinDenialReason::CustomReason0
```

<a id="sym-543771"></a>

## FPartyJoinDenialReason::GetReason

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 287 · function

```
EPartyJoinDenialReason FPartyJoinDenialReason::GetReason() const
```

AST · строки 287–287

```
287 Возвращает DenialReason
```

<a id="sym-543772"></a>

## FPartyJoinDenialReason::GetCustomReason

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 290 · function

```
CustomReasonEnumT FPartyJoinDenialReason::GetCustomReason() const
```

AST · строки 290–294

```
292 Вызывает checkf(HasCustomReason(), TEXT("Cannot convert a non-custom disapproval reason to a custom one. Always check HasCustomReason() first."))
293 Возвращает static_cast<CustomReasonEnumT>((uint8)DenialReason)
```

<a id="sym-543773"></a>

## FPartyJoinDenialReason::AsString

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 297 · function

```
const TCHAR * FPartyJoinDenialReason::AsString() const
```

AST · строки 297–304

```
299 Если (HasCustomReason())
301   Возвращает ToString(GetCustomReason<CustomReasonEnumT>())
303 Возвращает ToString(DenialReason)
```

<a id="sym-543774"></a>

## FPartyJoinApproval::FPartyJoinApproval

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 312 · function

```
FPartyJoinApproval::FPartyJoinApproval()
```

AST · строки 312–312

```
312 Пустое тело функции.
```

<a id="sym-543775"></a>

## FPartyJoinApproval::SetDenialReason

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 314 · function

```
void FPartyJoinApproval::SetDenialReason(FPartyJoinDenialReason InDenialReason)
```

AST · строки 314–321

```
316 Записывает в DenialReason значение InDenialReason
317 Если (DenialReason.HasAnyReason())
319   Записывает в ApprovalAction значение EApprovalAction::Deny
```

<a id="sym-543776"></a>

## FPartyJoinApproval::SetApprovalAction

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 323 · function

```
void FPartyJoinApproval::SetApprovalAction(EApprovalAction InApprovalAction)
```

AST · строки 323–330

```
325 Записывает в ApprovalAction значение InApprovalAction
326 Если (ApprovalAction != EApprovalAction::Deny)
328   Записывает в DenialReason значение EPartyJoinDenialReason::NoReason
```

<a id="sym-543777"></a>

## FPartyJoinApproval::GetApprovalAction

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 332 · function

```
EApprovalAction FPartyJoinApproval::GetApprovalAction() const
```

AST · строки 332–332

```
332 Возвращает ApprovalAction
```

<a id="sym-543778"></a>

## FPartyJoinApproval::GetDenialReason

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 333 · function

```
FPartyJoinDenialReason FPartyJoinApproval::GetDenialReason() const
```

AST · строки 333–333

```
333 Возвращает DenialReason
```

<a id="sym-543779"></a>

## FPartyJoinApproval::CanJoin

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 335 · function

```
bool FPartyJoinApproval::CanJoin() const
```

AST · строки 335–335

```
335 Возвращает ApprovalAction != EApprovalAction::Deny && ensure(!DenialReason.HasAnyReason())
```

<a id="sym-543780"></a>

## FJoinPartyResult::FJoinPartyResult

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 345 · prototype

```
UE_API FJoinPartyResult::FJoinPartyResult()
```

[Разбор связанной реализации](symbols-0543.md#sym-542758)

<a id="sym-543781"></a>

## FJoinPartyResult::FJoinPartyResult

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 346 · prototype

```
UE_API FJoinPartyResult::FJoinPartyResult(FPartyJoinDenialReason InDenialReason)
```

[Разбор связанной реализации](symbols-0543.md#sym-542759)

<a id="sym-543782"></a>

## FJoinPartyResult::FJoinPartyResult

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 347 · prototype

```
UE_API FJoinPartyResult::FJoinPartyResult(EJoinPartyCompletionResult InResult)
```

[Разбор связанной реализации](symbols-0543.md#sym-542760)

<a id="sym-543783"></a>

## FJoinPartyResult::FJoinPartyResult

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 348 · prototype

```
UE_API FJoinPartyResult::FJoinPartyResult(EJoinPartyCompletionResult InResult,FPartyJoinDenialReason InDenialReason)
```

[Разбор связанной реализации](symbols-0543.md#sym-542761)

<a id="sym-543784"></a>

## FJoinPartyResult::FJoinPartyResult

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 349 · prototype

```
UE_API FJoinPartyResult::FJoinPartyResult(EJoinPartyCompletionResult InResult,int32 InResultSubCode)
```

[Разбор связанной реализации](symbols-0543.md#sym-542762)

<a id="sym-543785"></a>

## FJoinPartyResult::SetDenialReason

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 351 · prototype

```
UE_API void FJoinPartyResult::SetDenialReason(FPartyJoinDenialReason InDenialReason)
```

[Разбор связанной реализации](symbols-0543.md#sym-542763)

<a id="sym-543786"></a>

## FJoinPartyResult::SetResult

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 352 · prototype

```
UE_API void FJoinPartyResult::SetResult(EJoinPartyCompletionResult InResult)
```

[Разбор связанной реализации](symbols-0543.md#sym-542764)

<a id="sym-543787"></a>

## FJoinPartyResult::WasSuccessful

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 354 · prototype

```
UE_API bool FJoinPartyResult::WasSuccessful() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542765)

<a id="sym-543788"></a>

## FJoinPartyResult::GetResult

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 356 · function

```
EJoinPartyCompletionResult FJoinPartyResult::GetResult() const
```

AST · строки 356–356

```
356 Возвращает Result
```

<a id="sym-543789"></a>

## FJoinPartyResult::GetDenialReason

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 357 · function

```
FPartyJoinDenialReason FJoinPartyResult::GetDenialReason() const
```

AST · строки 357–357

```
357 Возвращает DenialReason
```

<a id="sym-543790"></a>

## FJoinPartyResult::GetResultSubCode

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 358 · function

```
int32 FJoinPartyResult::GetResultSubCode() const
```

AST · строки 358–358

```
358 Возвращает ResultSubCode
```

<a id="sym-543791"></a>

## FOnlinePartyRepDataBase::~FOnlinePartyRepDataBase

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 373 · prototype

```
GENERATED_USTRUCT_BODY () FOnlinePartyRepDataBase::~FOnlinePartyRepDataBase()
```

Явное объявление · строки 373–373

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-543792"></a>

## FOnlinePartyRepDataBase::GetAssetsToAsyncLoad

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 380 · function

```
void FOnlinePartyRepDataBase::GetAssetsToAsyncLoad(TArray<FSoftObjectPath> & OutAssets) const
```

AST · строки 380–380

```
380 Пустое тело функции.
```

<a id="sym-543793"></a>

## FOnlinePartyRepDataBase::CompareAgainst

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 388 · function

```
void FOnlinePartyRepDataBase::CompareAgainst(const FOnlinePartyRepDataBase & OldData) const
```

AST · строки 388–388

```
388 Пустое тело функции.
```

<a id="sym-543794"></a>

## FOnlinePartyRepDataBase::PostReplication

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 395 · function

```
void FOnlinePartyRepDataBase::PostReplication(const FOnlinePartyRepDataBase & OldData,TSharedPtr<FStreamableHandle> InResourceHandle)
```

AST · строки 395–395

```
395 Пустое тело функции.
```

<a id="sym-543795"></a>

## FOnlinePartyRepDataBase::PostReplication

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 397 · function

```
void FOnlinePartyRepDataBase::PostReplication(const FOnlinePartyRepDataBase & OldData)
```

AST · строки 397–397

```
397 Пустое тело функции.
```

<a id="sym-543796"></a>

## FOnlinePartyRepDataBase::CanEditData

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 398 · function

```
bool FOnlinePartyRepDataBase::CanEditData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 398–398

```
398 Возвращает false
```

<a id="sym-543797"></a>

## FOnlinePartyRepDataBase::GetOwnerParty

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 399 · function

```
const USocialParty * FOnlinePartyRepDataBase::GetOwnerParty() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 399–399

```
399 Возвращает nullptr
```

<a id="sym-543798"></a>

## FOnlinePartyRepDataBase::GetOwningMember

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 400 · function

```
const UPartyMember * FOnlinePartyRepDataBase::GetOwningMember() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 400–400

```
400 Возвращает nullptr
```

<a id="sym-543799"></a>

## FOnlinePartyRepDataBase::LogSetPropertyFailure

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 402 · prototype

```
UE_API void FOnlinePartyRepDataBase::LogSetPropertyFailure(const TCHAR * OwningStructTypeName,const TCHAR * PropertyName) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542766)

<a id="sym-543800"></a>

## FOnlinePartyRepDataBase::LogPropertyChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 403 · prototype

```
UE_API void FOnlinePartyRepDataBase::LogPropertyChanged(const TCHAR * OwningStructTypeName,const TCHAR * PropertyName,bool bFromReplication) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542767)

<a id="sym-543801"></a>

## ToString

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 581 · prototype

```
const TCHAR * ToString(EPartyType Type)
```

[Разбор связанной реализации](symbols-0543.md#sym-542770)

<a id="sym-543802"></a>

## ToString

Plugins/Online/OnlineFramework/Source/Party/Public/Party/PartyTypes.h, строка 582 · prototype

```
const TCHAR * ToString(EApprovalAction Type)
```

[Разбор связанной реализации](symbols-0543.md#sym-542771)

<a id="sym-543803"></a>

## FPartyRepData::FPartyRepData

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 41 · function

```
FPartyRepData::FPartyRepData()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-543804"></a>

## FPartyRepData::operator =

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 42 · function

```
FPartyRepData & FPartyRepData::operator =(const FPartyRepData & Other)
```

Границы Ctags · строки 42–54

```
44 Вызывает FOnlinePartyRepDataBase::operator=(Other)
48 Записывает в OwnerParty значение Other.OwnerParty
49 Записывает в bAllowOwnerless значение Other.bAllowOwnerless
50 Записывает в PrivacySettings значение Other.PrivacySettings
51 Записывает в PlatformSessions значение Other.PlatformSessions
53 Возвращает *this
```

<a id="sym-543805"></a>

## FPartyRepData::SetOwningParty

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 56 · prototype

```
UE_API void FPartyRepData::SetOwningParty(const class USocialParty & InOwnerParty)
```

[Разбор связанной реализации](symbols-0543.md#sym-542772)

<a id="sym-543806"></a>

## FPartyRepData::MarkOwnerless

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 58 · prototype

```
UE_API void FPartyRepData::MarkOwnerless()
```

Комментарий исходника

```
Mark the party data as ownerless. This will bypass any "CanEdit" checks. Useful for using this object in a test context.
```

<a id="sym-543807"></a>

## FPartyRepData::FindSessionInfo

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 60 · prototype

```
UE_API const FPartyPlatformSessionInfo * FPartyRepData::FindSessionInfo(const FString & SessionType) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542773)

<a id="sym-543808"></a>

## FPartyRepData::GetPlatformSessions

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 61 · function

```
const TArray<FPartyPlatformSessionInfo> & FPartyRepData::GetPlatformSessions() const
```

Границы Ctags · строки 61–61

```
61 Возвращает PlatformSessions
```

<a id="sym-543809"></a>

## FPartyRepData::OnPlatformSessionsChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 62 · function

```
FSimpleMulticastDelegate & FPartyRepData::OnPlatformSessionsChanged() const
```

Границы Ctags · строки 62–62

```
62 Возвращает OnPlatformSessionsChangedEvent
```

<a id="sym-543810"></a>

## FPartyRepData::UpdatePlatformSessionInfo

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 64 · prototype

```
UE_API void FPartyRepData::UpdatePlatformSessionInfo(FPartyPlatformSessionInfo && SessionInfo)
```

[Разбор связанной реализации](symbols-0543.md#sym-542774)

<a id="sym-543811"></a>

## FPartyRepData::ClearPlatformSessionInfo

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 65 · prototype

```
UE_API void FPartyRepData::ClearPlatformSessionInfo(const FString & SessionType)
```

[Разбор связанной реализации](symbols-0543.md#sym-542775)

<a id="sym-543812"></a>

## FPartyRepData::OnPostReplicationProcessed

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 68 · function

```
FSimpleMulticastDelegate & FPartyRepData::OnPostReplicationProcessed() const
```

Границы Ctags · строки 68–68

```
68 Возвращает OnPostReplicationProcessedEvent
```

<a id="sym-543813"></a>

## FPartyRepData::CanEditData

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 71 · prototype

```
UE_API bool FPartyRepData::CanEditData() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542777)

<a id="sym-543814"></a>

## FPartyRepData::CompareAgainst

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 72 · prototype

```
UE_API void FPartyRepData::CompareAgainst(const FOnlinePartyRepDataBase & OldData) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542778)

<a id="sym-543815"></a>

## FPartyRepData::GetOwnerParty

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 73 · prototype

```
UE_API const USocialParty * FPartyRepData::GetOwnerParty() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542779)

<a id="sym-543816"></a>

## FPartyRepData::PostReplication

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 74 · prototype

```
UE_API void FPartyRepData::PostReplication(const FOnlinePartyRepDataBase & OldData,TSharedPtr<FStreamableHandle> InResourceHandle)
```

[Разбор связанной реализации](symbols-0543.md#sym-542780)

<a id="sym-543817"></a>

## FPartyRepData::EXPOSE_REP_DATA_PROPERTY

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 83 · prototype

```
FPartyRepData::EXPOSE_REP_DATA_PROPERTY(FPartyRepData,FPartyPrivacySettings,PrivacySettings)
```

[Одноимённые определения макроса](macros.md#macro-529)

<a id="sym-543818"></a>

## USocialParty::IsJoiningDuringLoadEnabled

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 110 · prototype

```
UE_API bool USocialParty::IsJoiningDuringLoadEnabled()
```

[Разбор связанной реализации](symbols-0543.md#sym-542781)

<a id="sym-543819"></a>

## USocialParty::USocialParty

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 112 · prototype

```
UE_API USocialParty::USocialParty()
```

[Разбор связанной реализации](symbols-0543.md#sym-542782)

<a id="sym-543820"></a>

## USocialParty::RefreshPublicJoinability

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 115 · prototype

```
UE_API void USocialParty::RefreshPublicJoinability()
```

[Разбор связанной реализации](symbols-0543.md#sym-542810)

Комментарий исходника

```
Re-evaluates whether this party is joinable by anyone and, if not, establishes the reason why
```

<a id="sym-543821"></a>

## USocialParty::DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 117 · prototype

```
USocialParty::DECLARE_DELEGATE_OneParam(FOnLeavePartyAttemptComplete,ELeavePartyCompletionResult)
```

Явное объявление · строки 117–117

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLeavePartyAttemptComplete,ELeavePartyCompletionResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-543822"></a>

## USocialParty::RemoveLocalMember

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 119 · prototype

```
UE_API void USocialParty::RemoveLocalMember(const FUniqueNetIdRepl & LocalUserId,const FOnLeavePartyAttemptComplete & OnLeaveAttemptComplete=FOnLeavePartyAttemptComplete ())
```

[Разбор связанной реализации](symbols-0543.md#sym-542857)

<a id="sym-543823"></a>

## USocialParty::GetRepData

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 121 · function

```
const FPartyRepData & USocialParty::GetRepData() const
```

Границы Ctags · строки 121–121

```
121 Возвращает *PartyDataReplicator
```

<a id="sym-543824"></a>

## USocialParty::GetSocialManager

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 124 · function

```
SocialManagerT & USocialParty::GetSocialManager() const
```

Границы Ctags · строки 124–129

```
126 Объявляет — SocialManagerT* ManagerOuter = GetTypedOuter<SocialManagerT>();
127 Вызывает check(ManagerOuter)
128 Возвращает *ManagerOuter
```

<a id="sym-543825"></a>

## USocialParty::GetOwningLocalMember

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 132 · function

```
MemberT & USocialParty::GetOwningLocalMember() const
```

Границы Ctags · строки 132–137

```
134 Объявляет — MemberT* LocalMember = GetPartyMember<MemberT>(OwningLocalUserId);
135 Вызывает check(LocalMember)
136 Возвращает *LocalMember
```

<a id="sym-543826"></a>

## USocialParty::GetPartyLeader

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 140 · function

```
MemberT * USocialParty::GetPartyLeader() const
```

AST · строки 140–143

```
142 Возвращает GetPartyMember<MemberT>(CurrentLeaderId)
```

<a id="sym-543827"></a>

## USocialParty::GetPartyMember

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 146 · function

```
MemberT * USocialParty::GetPartyMember(const FUniqueNetIdRepl & MemberId) const
```

AST · строки 146–149

```
148 Возвращает Cast<MemberT>(GetMemberInternal(MemberId))
```

<a id="sym-543828"></a>

## USocialParty::ContainsUser

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 151 · prototype

```
UE_API bool USocialParty::ContainsUser(const USocialUser & User) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542858)

<a id="sym-543829"></a>

## USocialParty::GetOwningLocalPlayerPtr

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 153 · prototype

```
UE_API ULocalPlayer * USocialParty::GetOwningLocalPlayerPtr() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542859)

<a id="sym-543830"></a>

## USocialParty::GetOwningLocalUserId

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 154 · function

```
const FUniqueNetIdRepl & USocialParty::GetOwningLocalUserId() const
```

Границы Ctags · строки 154–154

```
154 Возвращает OwningLocalUserId
```

<a id="sym-543831"></a>

## USocialParty::GetPartyLeaderId

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 155 · function

```
const FUniqueNetIdRepl & USocialParty::GetPartyLeaderId() const
```

Границы Ctags · строки 155–155

```
155 Возвращает CurrentLeaderId
```

<a id="sym-543832"></a>

## USocialParty::IsLocalPlayerPartyLeader

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 156 · prototype

```
UE_API bool USocialParty::IsLocalPlayerPartyLeader() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542860)

<a id="sym-543833"></a>

## USocialParty::IsPartyLeader

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 157 · prototype

```
UE_API bool USocialParty::IsPartyLeader(const ULocalPlayer & LocalPlayer) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542861)

<a id="sym-543834"></a>

## USocialParty::IsPartyLeaderLocal

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 158 · prototype

```
UE_API bool USocialParty::IsPartyLeaderLocal() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542862)

<a id="sym-543835"></a>

## USocialParty::GetChatRoomId

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 160 · prototype

```
UE_API FChatRoomId USocialParty::GetChatRoomId() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542839)

<a id="sym-543836"></a>

## USocialParty::IsPersistentParty

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 161 · prototype

```
UE_API bool USocialParty::IsPersistentParty() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542840)

<a id="sym-543837"></a>

## USocialParty::GetPartyTypeId

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 162 · prototype

```
UE_API const FOnlinePartyTypeId & USocialParty::GetPartyTypeId() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542841)

<a id="sym-543838"></a>

## USocialParty::GetPartyId

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 163 · prototype

```
UE_API const FOnlinePartyId & USocialParty::GetPartyId() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542842)

<a id="sym-543839"></a>

## USocialParty::GetOssPartyState

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 165 · prototype

```
UE_API EPartyState USocialParty::GetOssPartyState() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542843)

<a id="sym-543840"></a>

## USocialParty::GetOssPartyPreviousState

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 166 · prototype

```
UE_API EPartyState USocialParty::GetOssPartyPreviousState() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542844)

<a id="sym-543841"></a>

## USocialParty::IsCurrentlyCrossplaying

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 168 · prototype

```
UE_API bool USocialParty::IsCurrentlyCrossplaying() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542845)

<a id="sym-543842"></a>

## USocialParty::IsPartyFunctionalityDegraded

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 169 · prototype

```
UE_API bool USocialParty::IsPartyFunctionalityDegraded() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542846)

<a id="sym-543843"></a>

## USocialParty::IsPartyFull

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 171 · prototype

```
UE_API bool USocialParty::IsPartyFull() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542851)

<a id="sym-543844"></a>

## USocialParty::GetNumPartyMembers

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 172 · prototype

```
UE_API int32 USocialParty::GetNumPartyMembers() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542847)

<a id="sym-543845"></a>

## USocialParty::SetPartyMaxSize

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 173 · prototype

```
UE_API void USocialParty::SetPartyMaxSize(int32 NewSize)
```

[Разбор связанной реализации](symbols-0543.md#sym-542848)

<a id="sym-543846"></a>

## USocialParty::GetPartyMaxSize

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 174 · prototype

```
UE_API int32 USocialParty::GetPartyMaxSize() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542849)

<a id="sym-543847"></a>

## USocialParty::GetPublicJoinability

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 175 · prototype

```
UE_API FPartyJoinDenialReason USocialParty::GetPublicJoinability() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542850)

<a id="sym-543848"></a>

## USocialParty::IsLeavingParty

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 176 · function

```
bool USocialParty::IsLeavingParty() const
```

AST · строки 176–176

```
176 Возвращает bIsLeavingParty
```

<a id="sym-543849"></a>

## USocialParty::IsNetDriverFromReservationBeacon

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 179 · prototype

```
UE_API bool USocialParty::IsNetDriverFromReservationBeacon(const UNetDriver * InNetDriver) const
```

Комментарий исходника

```
Is the specified net driver for our reservation beacon?
```

<a id="sym-543850"></a>

## USocialParty::DisconnectParty

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 181 · prototype

```
UE_API void USocialParty::DisconnectParty()
```

[Разбор связанной реализации](symbols-0543.md#sym-542885)

<a id="sym-543851"></a>

## USocialParty::GetPartyMembers

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 184 · function

```
TArray<MemberT * > USocialParty::GetPartyMembers() const
```

AST · строки 184–196

```
186 Объявляет — TArray<MemberT*> PartyMembers;
187 Вызывает PartyMembers.Reserve(PartyMembersById.Num())
188 Перебор — for (const auto& IdMemberPair : PartyMembersById)
190   Если (MemberT* PartyMember = Cast<MemberT>(IdMemberPair.Value))
192     Вызывает PartyMembers.Add(PartyMember)
195 Возвращает PartyMembers
```

<a id="sym-543852"></a>

## USocialParty::ToDebugString

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 198 · prototype

```
UE_API FString USocialParty::ToDebugString() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542864)

<a id="sym-543853"></a>

## USocialParty::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 200 · prototype

```
USocialParty::DECLARE_EVENT_OneParam(USocialParty,FLeavePartyEvent,EMemberExitedReason)
```

Явное объявление · строки 200–200

```
Объявляет событие. Аргументы объявления — (USocialParty,FLeavePartyEvent,EMemberExitedReason). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-543854"></a>

## USocialParty::OnPartyLeaveBegin

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 201 · function

```
FLeavePartyEvent & USocialParty::OnPartyLeaveBegin() const
```

Границы Ctags · строки 201–201

```
201 Возвращает OnPartyLeaveBeginEvent
```

<a id="sym-543855"></a>

## USocialParty::OnPartyLeft

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 202 · function

```
FLeavePartyEvent & USocialParty::OnPartyLeft() const
```

Границы Ctags · строки 202–202

```
202 Возвращает OnPartyLeftEvent
```

<a id="sym-543856"></a>

## USocialParty::DECLARE_EVENT

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 204 · prototype

```
USocialParty::DECLARE_EVENT(USocialParty,FDisconnectPartyEvent)
```

Явное объявление · строки 204–204

```
Объявляет событие. Аргументы объявления — (USocialParty,FDisconnectPartyEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-543857"></a>

## USocialParty::OnPartyDisconnected

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 205 · function

```
FDisconnectPartyEvent & USocialParty::OnPartyDisconnected() const
```

Границы Ctags · строки 205–205

```
205 Возвращает OnPartyDisconnectedEvent
```

<a id="sym-543858"></a>

## USocialParty::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 207 · prototype

```
USocialParty::DECLARE_EVENT_OneParam(USocialParty,FOnPartyMemberCreated,UPartyMember &)
```

Явное объявление · строки 207–207

```
Объявляет событие. Аргументы объявления — (USocialParty,FOnPartyMemberCreated,UPartyMember &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-543859"></a>

## USocialParty::OnPartyMemberCreated

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 208 · function

```
FOnPartyMemberCreated & USocialParty::OnPartyMemberCreated() const
```

Границы Ctags · строки 208–208

```
208 Возвращает OnPartyMemberCreatedEvent
```

<a id="sym-543860"></a>

## USocialParty::DECLARE_EVENT_TwoParams

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 210 · prototype

```
USocialParty::DECLARE_EVENT_TwoParams(USocialParty,FOnPartyMemberLeft,UPartyMember *,const EMemberExitedReason)
```

Явное объявление · строки 210–210

```
Объявляет событие. Аргументы объявления — (USocialParty,FOnPartyMemberLeft,UPartyMember *,const EMemberExitedReason). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-543861"></a>

## USocialParty::OnPartyMemberLeft

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 211 · function

```
FOnPartyMemberLeft & USocialParty::OnPartyMemberLeft() const
```

Границы Ctags · строки 211–211

```
211 Возвращает OnPartyMemberLeftEvent
```

<a id="sym-543862"></a>

## USocialParty::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 217 · prototype

```
USocialParty::DECLARE_EVENT_OneParam(USocialParty,FOnPartyLeaderChanged,UPartyMember *)
```

Явное объявление · строки 217–217

```
Объявляет событие. Аргументы объявления — (USocialParty,FOnPartyLeaderChanged,UPartyMember *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-543863"></a>

## USocialParty::OnPartyLeaderChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 218 · function

```
FOnPartyLeaderChanged & USocialParty::OnPartyLeaderChanged() const
```

Границы Ctags · строки 218–218

```
218 Возвращает OnPartyLeaderChangedEvent
```

<a id="sym-543864"></a>

## USocialParty::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 220 · prototype

```
USocialParty::DECLARE_EVENT_OneParam(USocialParty,FOnPartyConfigurationChanged,const FPartyConfiguration &)
```

Явное объявление · строки 220–220

```
Объявляет событие. Аргументы объявления — (USocialParty,FOnPartyConfigurationChanged,const FPartyConfiguration &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-543865"></a>

## USocialParty::OnPartyConfigurationChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 221 · function

```
FOnPartyConfigurationChanged & USocialParty::OnPartyConfigurationChanged() const
```

Границы Ctags · строки 221–221

```
221 Возвращает OnPartyConfigurationChangedEvent
```

<a id="sym-543866"></a>

## USocialParty::DECLARE_EVENT_TwoParams

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 223 · prototype

```
USocialParty::DECLARE_EVENT_TwoParams(USocialParty,FOnPartyStateChanged,EPartyState,EPartyState)
```

Явное объявление · строки 223–223

```
Объявляет событие. Аргументы объявления — (USocialParty,FOnPartyStateChanged,EPartyState,EPartyState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-543867"></a>

## USocialParty::OnPartyStateChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 224 · function

```
FOnPartyStateChanged & USocialParty::OnPartyStateChanged() const
```

Границы Ctags · строки 224–224

```
224 Возвращает OnPartyStateChangedEvent
```

<a id="sym-543868"></a>

## USocialParty::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 226 · prototype

```
USocialParty::DECLARE_EVENT_OneParam(USocialParty,FOnPartyFunctionalityDegradedChanged,bool)
```

Явное объявление · строки 226–226

```
Объявляет событие. Аргументы объявления — (USocialParty,FOnPartyFunctionalityDegradedChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-543869"></a>

## USocialParty::OnPartyFunctionalityDegradedChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 227 · function

```
FOnPartyFunctionalityDegradedChanged & USocialParty::OnPartyFunctionalityDegradedChanged() const
```

Границы Ctags · строки 227–227

```
227 Возвращает OnPartyFunctionalityDegradedChangedEvent
```

<a id="sym-543870"></a>

## USocialParty::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 229 · prototype

```
USocialParty::DECLARE_EVENT_OneParam(USocialParty,FOnInviteSent,const USocialUser &)
```

Явное объявление · строки 229–229

```
Объявляет событие. Аргументы объявления — (USocialParty,FOnInviteSent,const USocialUser &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-543871"></a>

## USocialParty::OnInviteSent

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 230 · function

```
FOnInviteSent & USocialParty::OnInviteSent() const
```

Границы Ctags · строки 230–230

```
230 Возвращает OnInviteSentEvent
```

<a id="sym-543872"></a>

## USocialParty::DECLARE_EVENT_TwoParams

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 232 · prototype

```
USocialParty::DECLARE_EVENT_TwoParams(USocialParty,FOnPartyMemberConnectionStatusChanged,UPartyMember &,EMemberConnectionStatus)
```

Явное объявление · строки 232–232

```
Объявляет событие. Аргументы объявления — (USocialParty,FOnPartyMemberConnectionStatusChanged,UPartyMember &,EMemberConnectionStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-543873"></a>

## USocialParty::OnPartyMemberConnectionStatusChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 233 · function

```
FOnPartyMemberConnectionStatusChanged & USocialParty::OnPartyMemberConnectionStatusChanged() const
```

Границы Ctags · строки 233–233

```
233 Возвращает OnPartyMemberConnectionStatusChangedEvent
```

<a id="sym-543874"></a>

## USocialParty::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 235 · prototype

```
USocialParty::DECLARE_MULTICAST_DELEGATE_OneParam(FOnInitializationCompletePreNotify,USocialParty &)
```

Явное объявление · строки 235–235

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInitializationCompletePreNotify,USocialParty &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-543875"></a>

## USocialParty::OnInitializationCompletePreNotify

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 236 · function

```
FOnInitializationCompletePreNotify & USocialParty::OnInitializationCompletePreNotify() const
```

Границы Ctags · строки 236–236

```
236 Возвращает OnInitializationCompletePreNotifyEvent
```

<a id="sym-543876"></a>

## USocialParty::ResetPrivacySettings

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 238 · prototype

```
UE_API void USocialParty::ResetPrivacySettings()
```

[Разбор связанной реализации](symbols-0543.md#sym-542802)

<a id="sym-543877"></a>

## USocialParty::GetPrivacySettings

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 239 · prototype

```
UE_API const FPartyPrivacySettings & USocialParty::GetPrivacySettings() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542803)

<a id="sym-543878"></a>

## USocialParty::ShouldAlwaysJoinPlatformSession

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 241 · prototype

```
UE_API bool USocialParty::ShouldAlwaysJoinPlatformSession(const FSessionId & SessionId) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542889)

<a id="sym-543879"></a>

## USocialParty::AugmentPlatformSessionSettings

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 244 · prototype

```
UE_API void USocialParty::AugmentPlatformSessionSettings(FOnlineSessionSettings & SessionSettings) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542890)

Комментарий исходника

```
Hook for subclasses to add game-specific keys to NAME_PartySession (default: no-op).
```

<a id="sym-543880"></a>

## USocialParty::DECLARE_EVENT

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 247 · prototype

```
USocialParty::DECLARE_EVENT(USocialParty,FOnPlatformSessionUpdateRequested)
```

Явное объявление · строки 247–247

```
Объявляет событие. Аргументы объявления — (USocialParty,FOnPlatformSessionUpdateRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-543881"></a>

## USocialParty::OnPlatformSessionUpdateRequested

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 248 · function

```
FOnPlatformSessionUpdateRequested & USocialParty::OnPlatformSessionUpdateRequested() const
```

Границы Ctags · строки 248–248

```
248 Возвращает OnPlatformSessionUpdateRequestedEvent
```

<a id="sym-543882"></a>

## USocialParty::JoinSessionCompleteAnalytics

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 250 · prototype

```
UE_API void USocialParty::JoinSessionCompleteAnalytics(const FSessionId & SessionId,const FString & JoinBootableGroupSessionResult)
```

[Разбор связанной реализации](symbols-0543.md#sym-542891)

<a id="sym-543883"></a>

## USocialParty::IsCurrentlyLeaving

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 251 · prototype

```
UE_API bool USocialParty::IsCurrentlyLeaving() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542788)

<a id="sym-543884"></a>

## USocialParty::DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 253 · prototype

```
USocialParty::DECLARE_DELEGATE_OneParam(FOnRequestJoinInProgressComplete,const EPartyJoinDenialReason)
```

Явное объявление · строки 253–253

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestJoinInProgressComplete,const EPartyJoinDenialReason). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-543885"></a>

## USocialParty::RequestJoinInProgress

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 254 · prototype

```
UE_API void USocialParty::RequestJoinInProgress(const UPartyMember & TargetMember,const FOnRequestJoinInProgressComplete & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0543.md#sym-542892)

<a id="sym-543886"></a>

## USocialParty::CancelJoinInProgressRequest

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 255 · prototype

```
UE_API void USocialParty::CancelJoinInProgressRequest()
```

[Разбор связанной реализации](symbols-0543.md#sym-542894)

<a id="sym-543887"></a>

## USocialParty::IsJoinInProgeressRequestActive

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 256 · prototype

```
UE_API bool USocialParty::IsJoinInProgeressRequestActive() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542895)

<a id="sym-543888"></a>

## USocialParty::CanInviteUser

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 258 · prototype

```
UE_API bool USocialParty::CanInviteUser(const USocialUser & User,const ESocialPartyInviteMethod InviteMethod=ESocialPartyInviteMethod::Other) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542791)

<a id="sym-543889"></a>

## USocialParty::IsInitialized

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 260 · prototype

```
UE_API bool USocialParty::IsInitialized() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542789)

<a id="sym-543890"></a>

## USocialParty::InitializeParty

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 263 · prototype

```
UE_API void USocialParty::InitializeParty(const TSharedRef<const FOnlineParty> & InOssParty)
```

[Разбор связанной реализации](symbols-0543.md#sym-542804)

<a id="sym-543891"></a>

## USocialParty::TryFinishInitialization

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 264 · prototype

```
UE_API void USocialParty::TryFinishInitialization()
```

[Разбор связанной реализации](symbols-0543.md#sym-542808)

<a id="sym-543892"></a>

## USocialParty::NotifyRepDataProcessed

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 265 · prototype

```
UE_API void USocialParty::NotifyRepDataProcessed()
```

[Разбор связанной реализации](symbols-0543.md#sym-542809)

<a id="sym-543893"></a>

## USocialParty::SetIsMissingPlatformSession

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 267 · prototype

```
UE_API void USocialParty::SetIsMissingPlatformSession(bool bInIsMissingPlatformSession)
```

[Разбор связанной реализации](symbols-0543.md#sym-542881)

<a id="sym-543894"></a>

## USocialParty::IsMissingPlatformSession

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 268 · function

```
bool USocialParty::IsMissingPlatformSession()
```

AST · строки 268–268

```
268 Возвращает bIsMissingPlatformSession
```

<a id="sym-543895"></a>

## USocialParty::GetMutableRepData

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 270 · function

```
FPartyRepData & USocialParty::GetMutableRepData()
```

Границы Ctags · строки 270–270

```
270 Возвращает *PartyDataReplicator
```

<a id="sym-543896"></a>

## USocialParty::HasUserBeenInvited

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 274 · prototype

```
UE_API bool USocialParty::HasUserBeenInvited(const USocialUser & User) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542790)

Комментарий исходника

```
--------------------------
User/member-specific actions that are best exposed on the individuals themselves, but best handled by the actual party
```

<a id="sym-543897"></a>

## USocialParty::CanPromoteMember

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 276 · prototype

```
UE_API bool USocialParty::CanPromoteMember(const ULocalPlayer & PerformingPlayer,const UPartyMember & PartyMember) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542796)

<a id="sym-543898"></a>

## USocialParty::CanKickMember

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 277 · prototype

```
UE_API bool USocialParty::CanKickMember(const ULocalPlayer & PerformingPlayer,const UPartyMember & PartyMember) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542799)

<a id="sym-543899"></a>

## USocialParty::TryPromoteMember

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 278 · prototype

```
UE_API bool USocialParty::TryPromoteMember(const ULocalPlayer & PerformingPlayer,const UPartyMember & PartyMember)
```

[Разбор связанной реализации](symbols-0543.md#sym-542798)

<a id="sym-543900"></a>

## USocialParty::TryKickMember

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 279 · prototype

```
UE_API bool USocialParty::TryKickMember(const ULocalPlayer & PerformingPlayer,const UPartyMember & PartyMember)
```

[Разбор связанной реализации](symbols-0543.md#sym-542801)

<a id="sym-543901"></a>

## USocialParty::TryInviteUser

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 281 · prototype

```
UE_API bool USocialParty::TryInviteUser(const USocialUser & UserToInvite,const ESocialPartyInviteMethod InviteMethod=ESocialPartyInviteMethod::Other,const FString & MetaData=FString ())
```

[Разбор связанной реализации](symbols-0543.md#sym-542795)

<a id="sym-543902"></a>

## USocialParty::AllowJoinInProgressToMember

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 284 · prototype

```
UE_API bool USocialParty::AllowJoinInProgressToMember()
```

[Разбор связанной реализации](symbols-0543.md#sym-542805)

<a id="sym-543903"></a>

## USocialParty::InitializePartyInternal

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 287 · prototype

```
UE_API void USocialParty::InitializePartyInternal()
```

[Разбор связанной реализации](symbols-0543.md#sym-542806)

<a id="sym-543904"></a>

## USocialParty::GetCurrentConfiguration

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 289 · function

```
FPartyConfiguration & USocialParty::GetCurrentConfiguration()
```

Границы Ctags · строки 289–289

```
289 Возвращает CurrentConfig
```

<a id="sym-543905"></a>

## USocialParty::InitializePartyRepData

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 292 · prototype

```
UE_API void USocialParty::InitializePartyRepData()
```

[Разбор связанной реализации](symbols-0543.md#sym-542811)

Комментарий исходника

```
Only called when a new party is being created by the local player and they are responsible for the rep data. Otherwise we just wait to receive it from the leader.
```

<a id="sym-543906"></a>

## USocialParty::GetDesiredPrivacySettings

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 293 · prototype

```
UE_API FPartyPrivacySettings USocialParty::GetDesiredPrivacySettings() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542812)

<a id="sym-543907"></a>

## USocialParty::GetPrivacySettingsForConfig

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 294 · prototype

```
UE_API FPartyPrivacySettings USocialParty::GetPrivacySettingsForConfig(const FPartyConfiguration & PartyConfig)
```

[Разбор связанной реализации](symbols-0543.md#sym-542813)

<a id="sym-543908"></a>

## USocialParty::OnLocalPlayerIsLeaderChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 295 · prototype

```
UE_API void USocialParty::OnLocalPlayerIsLeaderChanged(bool bIsLeader)
```

[Разбор связанной реализации](symbols-0543.md#sym-542814)

<a id="sym-543909"></a>

## USocialParty::HandlePrivacySettingsChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 296 · prototype

```
UE_API void USocialParty::HandlePrivacySettingsChanged(const FPartyPrivacySettings & NewPrivacySettings)
```

[Разбор связанной реализации](symbols-0543.md#sym-542833)

<a id="sym-543910"></a>

## USocialParty::OnMemberCreatedInternal

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 297 · prototype

```
UE_API void USocialParty::OnMemberCreatedInternal(UPartyMember & NewMember)
```

[Разбор связанной реализации](symbols-0543.md#sym-542834)

<a id="sym-543911"></a>

## USocialParty::OnLeftPartyInternal

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 298 · prototype

```
UE_API void USocialParty::OnLeftPartyInternal(EMemberExitedReason Reason)
```

[Разбор связанной реализации](symbols-0543.md#sym-542815)

<a id="sym-543912"></a>

## USocialParty::CanInviteUserInternal

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 301 · prototype

```
UE_API ESocialPartyInviteFailureReason USocialParty::CanInviteUserInternal(const USocialUser & User,const ESocialPartyInviteMethod InviteMethod) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542792)

Комментарий исходника

```
Virtual versions of the package-scoped "CanX" methods above, as a virtual declared within package scoping cannot link (exported public, imported protected)
```

<a id="sym-543913"></a>

## USocialParty::CanPromoteMemberInternal

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 303 · prototype

```
UE_API bool USocialParty::CanPromoteMemberInternal(const ULocalPlayer & PerformingPlayer,const UPartyMember & PartyMember) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542797)

<a id="sym-543914"></a>

## USocialParty::CanKickMemberInternal

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 304 · prototype

```
UE_API bool USocialParty::CanKickMemberInternal(const ULocalPlayer & PerformingPlayer,const UPartyMember & PartyMember) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542800)

<a id="sym-543915"></a>

## USocialParty::OnInviteSentInternal

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 306 · prototype

```
UE_API void USocialParty::OnInviteSentInternal(ESocialSubsystem SubsystemType,const USocialUser & InvitedUser,bool bWasSuccessful,const ESocialPartyInviteFailureReason FailureReason,const ESocialPartyInviteMethod InviteMethod,const FString & MetaData)
```

[Разбор связанной реализации](symbols-0543.md#sym-542816)

<a id="sym-543916"></a>

## USocialParty::OnInviteSentInternal

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 309 · function

```
void USocialParty::OnInviteSentInternal(ESocialSubsystem SubsystemType,const USocialUser & InvitedUser,bool bWasSuccessful,const ESocialPartyInviteFailureReason FailureReason,const ESocialPartyInviteMethod InviteMethod)
```

Границы Ctags · строки 309–309

```
309 Пустое тело функции.
```

<a id="sym-543917"></a>

## USocialParty::OnInviteSentInternal

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 312 · function

```
void USocialParty::OnInviteSentInternal(ESocialSubsystem SubsystemType,const USocialUser & InvitedUser,bool bWasSuccessful)
```

Границы Ctags · строки 312–312

```
312 Пустое тело функции.
```

<a id="sym-543918"></a>

## USocialParty::HandlePartySystemStateChange

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 314 · prototype

```
UE_API void USocialParty::HandlePartySystemStateChange(EPartySystemState NewState)
```

[Разбор связанной реализации](symbols-0543.md#sym-542837)

<a id="sym-543919"></a>

## USocialParty::EvaluateJoinRequest

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 317 · prototype

```
UE_API FPartyJoinApproval USocialParty::EvaluateJoinRequest(const TArray<IOnlinePartyUserPendingJoinRequestInfoConstRef> & Players,bool bFromJoinRequest) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542785)

Комментарий исходника

```
Determines the joinability of this party for a group of users requesting to join
```

<a id="sym-543920"></a>

## USocialParty::EvaluateJoinRequestAwayCheck

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 322 · prototype

```
UE_API bool USocialParty::EvaluateJoinRequestAwayCheck(const TArray<IOnlinePartyUserPendingJoinRequestInfoConstRef> & Players,bool bFromJoinRequest) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542786)

Комментарий исходника

```
Perform the Away status check for an incoming join request
@return true if the join request passes the away check
```

<a id="sym-543921"></a>

## USocialParty::DetermineCurrentJoinability

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 325 · prototype

```
UE_API FPartyJoinDenialReason USocialParty::DetermineCurrentJoinability() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542865)

Комментарий исходника

```
Determines the reason why, if at all, this party is currently flat-out unjoinable
```

<a id="sym-543922"></a>

## USocialParty::GetDesiredMemberClass

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 328 · prototype

```
UE_API TSubclassOf<UPartyMember> USocialParty::GetDesiredMemberClass(bool bLocalPlayer) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542866)

Комментарий исходника

```
Override in child classes to specify the type of UPartyMember to create
```

<a id="sym-543923"></a>

## USocialParty::InitializeBeaconEncryptionData

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 331 · prototype

```
UE_API bool USocialParty::InitializeBeaconEncryptionData(AOnlineBeaconClient & BeaconClient,const FString & SessionId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542867)

Комментарий исходника

```
Override in child classes to provide encryption data for party beacon connections.
```

<a id="sym-543924"></a>

## USocialParty::GetLocalPartyMembersForJoinInProgress

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 334 · prototype

```
UE_API TArray<UPartyMember * > USocialParty::GetLocalPartyMembersForJoinInProgress() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542868)

Комментарий исходника

```
The list of party members to send the request for joining in progress.
```

<a id="sym-543925"></a>

## USocialParty::GetInviteMetadata

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 337 · prototype

```
UE_API FString USocialParty::GetInviteMetadata(const FString & ExistingMetadata)
```

[Разбор связанной реализации](symbols-0543.md#sym-542793)

Комментарий исходника

```
Override in child classes to provide extra invite metadata.
```

<a id="sym-543926"></a>

## USocialParty::IsInviteRateLimited

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 339 · prototype

```
UE_API bool USocialParty::IsInviteRateLimited(const USocialUser & User,ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542794)

<a id="sym-543927"></a>

## USocialParty::ApplyCrossplayRestriction

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 341 · prototype

```
UE_API bool USocialParty::ApplyCrossplayRestriction(FPartyJoinApproval & JoinApproval,const FUserPlatform & Platform,const FOnlinePartyData & JoinData) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542784)

<a id="sym-543928"></a>

## USocialParty::GetGameSessionName

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 342 · prototype

```
UE_API FName USocialParty::GetGameSessionName() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542880)

<a id="sym-543929"></a>

## USocialParty::IsInRestrictedGameSession

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 343 · prototype

```
UE_API bool USocialParty::IsInRestrictedGameSession() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542852)

<a id="sym-543930"></a>

## USocialParty::ConnectToReservationBeacon

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 349 · prototype

```
UE_API void USocialParty::ConnectToReservationBeacon()
```

[Разбор связанной реализации](symbols-0543.md#sym-542870)

Комментарий исходника

```
Create a reservation beacon and connect to the server to get approval for new party members
Only relevant while in an active game, not required while pre lobby / game
```

<a id="sym-543931"></a>

## USocialParty::CleanupReservationBeacon

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 350 · prototype

```
UE_API void USocialParty::CleanupReservationBeacon()
```

[Разбор связанной реализации](symbols-0543.md#sym-542878)

<a id="sym-543932"></a>

## USocialParty::CreateReservationBeaconClient

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 351 · prototype

```
UE_API APartyBeaconClient * USocialParty::CreateReservationBeaconClient()
```

[Разбор связанной реализации](symbols-0543.md#sym-542873)

<a id="sym-543933"></a>

## USocialParty::GetReservationBeaconClient

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 353 · function

```
APartyBeaconClient * USocialParty::GetReservationBeaconClient() const
```

Возвращает результат ReservationBeaconClient.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–353

```
353 Возвращает ReservationBeaconClient.Get()
```

<a id="sym-543934"></a>

## USocialParty::CleanupSpectatorBeacon

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 358 · prototype

```
UE_API void USocialParty::CleanupSpectatorBeacon()
```

[Разбор связанной реализации](symbols-0543.md#sym-542879)

Комментарий исходника

```
Create a spectator beacon and connect to the server to get approval for new spectators
```

<a id="sym-543935"></a>

## USocialParty::CreateSpectatorBeaconClient

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 359 · prototype

```
UE_API ASpectatorBeaconClient * USocialParty::CreateSpectatorBeaconClient()
```

[Разбор связанной реализации](symbols-0543.md#sym-542874)

<a id="sym-543936"></a>

## USocialParty::GetSpectatorBeaconClient

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 361 · function

```
ASpectatorBeaconClient * USocialParty::GetSpectatorBeaconClient() const
```

Возвращает результат SpectatorBeaconClient.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–361

```
361 Возвращает SpectatorBeaconClient.Get()
```

<a id="sym-543937"></a>

## USocialParty::UpdatePartyConfig

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 375 · prototype

```
UE_API void USocialParty::UpdatePartyConfig(bool bResetAccessKey=false)
```

[Разбор связанной реализации](symbols-0543.md#sym-542854)

Комментарий исходника

```
Apply local party configuration to the OSS party, optionally resetting the access key to the party in the process
```

<a id="sym-543938"></a>

## USocialParty::GetOrCreatePartyMember

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 378 · prototype

```
UE_API UPartyMember * USocialParty::GetOrCreatePartyMember(const FUniqueNetId & MemberId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542817)

<a id="sym-543939"></a>

## USocialParty::PumpApprovalQueue

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 379 · prototype

```
UE_API void USocialParty::PumpApprovalQueue()
```

[Разбор связанной реализации](symbols-0543.md#sym-542875)

<a id="sym-543940"></a>

## USocialParty::RejectAllPendingJoinRequests

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 380 · prototype

```
UE_API void USocialParty::RejectAllPendingJoinRequests()
```

[Разбор связанной реализации](symbols-0543.md#sym-542871)

<a id="sym-543941"></a>

## USocialParty::SetIsMissingXmppConnection

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 381 · prototype

```
UE_API void USocialParty::SetIsMissingXmppConnection(bool bInMissingXmppConnection)
```

[Разбор связанной реализации](symbols-0543.md#sym-542882)

<a id="sym-543942"></a>

## USocialParty::BeginLeavingParty

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 382 · prototype

```
UE_API void USocialParty::BeginLeavingParty(EMemberExitedReason Reason)
```

[Разбор связанной реализации](symbols-0543.md#sym-542884)

<a id="sym-543943"></a>

## USocialParty::FinalizePartyLeave

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 383 · prototype

```
UE_API void USocialParty::FinalizePartyLeave(EMemberExitedReason Reason)
```

[Разбор связанной реализации](symbols-0543.md#sym-542886)

<a id="sym-543944"></a>

## USocialParty::SetIsRequestingShutdown

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 385 · prototype

```
UE_API void USocialParty::SetIsRequestingShutdown(bool bInRequestingShutdown)
```

[Разбор связанной реализации](symbols-0543.md#sym-542883)

<a id="sym-543945"></a>

## USocialParty::CreatePlatformSession

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 387 · prototype

```
UE_API void USocialParty::CreatePlatformSession(const FString & SessionType)
```

[Разбор связанной реализации](symbols-0543.md#sym-542887)

<a id="sym-543946"></a>

## USocialParty::UpdatePlatformSessionLeader

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 388 · prototype

```
UE_API void USocialParty::UpdatePlatformSessionLeader(const FString & SessionType)
```

[Разбор связанной реализации](symbols-0543.md#sym-542888)

<a id="sym-543947"></a>

## USocialParty::HandlePreClientTravel

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 390 · prototype

```
UE_API void USocialParty::HandlePreClientTravel(const FString & PendingURL,ETravelType TravelType,bool bIsSeamlessTravel)
```

[Разбор связанной реализации](symbols-0543.md#sym-542853)

<a id="sym-543948"></a>

## USocialParty::GetMemberInternal

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 392 · prototype

```
UE_API UPartyMember * USocialParty::GetMemberInternal(const FUniqueNetIdRepl & MemberId) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542855)

<a id="sym-543949"></a>

## USocialParty::HandlePartyStateChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 395 · prototype

```
UE_API void USocialParty::HandlePartyStateChanged(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,EPartyState PartyState,EPartyState PreviousPartyState)
```

[Разбор связанной реализации](symbols-0543.md#sym-542869)

<a id="sym-543950"></a>

## USocialParty::HandlePartyConfigChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 397 · prototype

```
UE_API void USocialParty::HandlePartyConfigChanged(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FPartyConfiguration & PartyConfig)
```

[Разбор связанной реализации](symbols-0543.md#sym-542823)

<a id="sym-543951"></a>

## USocialParty::HandleUpdatePartyConfigComplete

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 398 · prototype

```
UE_API void USocialParty::HandleUpdatePartyConfigComplete(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,EUpdateConfigCompletionResult Result)
```

[Разбор связанной реализации](symbols-0543.md#sym-542824)

<a id="sym-543952"></a>

## USocialParty::HandlePartyDataReceived

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 399 · prototype

```
UE_API void USocialParty::HandlePartyDataReceived(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FName & Namespace,const FOnlinePartyData & PartyData)
```

[Разбор связанной реализации](symbols-0543.md#sym-542821)

<a id="sym-543953"></a>

## USocialParty::HandleJoinabilityQueryReceived

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 400 · prototype

```
UE_API void USocialParty::HandleJoinabilityQueryReceived(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const IOnlinePartyPendingJoinRequestInfo & JoinRequestInfo)
```

[Разбор связанной реализации](symbols-0543.md#sym-542820)

<a id="sym-543954"></a>

## USocialParty::HandlePartyJoinRequestReceived

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 401 · prototype

```
UE_API void USocialParty::HandlePartyJoinRequestReceived(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const IOnlinePartyPendingJoinRequestInfo & JoinRequestInfo)
```

[Разбор связанной реализации](symbols-0543.md#sym-542818)

<a id="sym-543955"></a>

## USocialParty::HandlePartyLeft

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 402 · prototype

```
UE_API void USocialParty::HandlePartyLeft(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542835)

<a id="sym-543956"></a>

## USocialParty::HandlePartyMemberExited

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 403 · prototype

```
UE_API void USocialParty::HandlePartyMemberExited(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & MemberId,EMemberExitedReason ExitReason)
```

[Разбор связанной реализации](symbols-0543.md#sym-542836)

<a id="sym-543957"></a>

## USocialParty::HandlePartyMemberDataReceived

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 404 · prototype

```
UE_API void USocialParty::HandlePartyMemberDataReceived(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & MemberId,const FName & Namespace,const FOnlinePartyData & PartyMemberData)
```

[Разбор связанной реализации](symbols-0543.md#sym-542822)

<a id="sym-543958"></a>

## USocialParty::HandlePartyMemberJoined

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 405 · prototype

```
UE_API void USocialParty::HandlePartyMemberJoined(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & MemberId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542825)

<a id="sym-543959"></a>

## USocialParty::HandlePartyMemberPromoted

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 406 · prototype

```
UE_API void USocialParty::HandlePartyMemberPromoted(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & NewLeaderId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542826)

<a id="sym-543960"></a>

## USocialParty::HandlePartyPromotionLockoutChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 407 · prototype

```
UE_API void USocialParty::HandlePartyPromotionLockoutChanged(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,bool bArePromotionsLocked)
```

[Разбор связанной реализации](symbols-0543.md#sym-542827)

<a id="sym-543961"></a>

## USocialParty::HandleMemberInitialized

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 409 · prototype

```
UE_API void USocialParty::HandleMemberInitialized(UPartyMember * Member)
```

[Разбор связанной реализации](symbols-0543.md#sym-542828)

<a id="sym-543962"></a>

## USocialParty::HandleMemberPlatformUniqueIdChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 410 · prototype

```
UE_API void USocialParty::HandleMemberPlatformUniqueIdChanged(const FUniqueNetIdRepl & NewPlatformUniqueId,UPartyMember * Member)
```

[Разбор связанной реализации](symbols-0543.md#sym-542829)

<a id="sym-543963"></a>

## USocialParty::HandleMemberSessionIdChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 411 · prototype

```
UE_API void USocialParty::HandleMemberSessionIdChanged(const FSessionId & NewSessionId,UPartyMember * Member)
```

[Разбор связанной реализации](symbols-0543.md#sym-542830)

<a id="sym-543964"></a>

## USocialParty::HandleBeaconHostConnectionFailed

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 413 · prototype

```
UE_API void USocialParty::HandleBeaconHostConnectionFailed()
```

[Разбор связанной реализации](symbols-0543.md#sym-542872)

<a id="sym-543965"></a>

## USocialParty::HandleReservationRequestComplete

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 414 · prototype

```
UE_API void USocialParty::HandleReservationRequestComplete(EPartyReservationResult::Type ReservationResponse)
```

[Разбор связанной реализации](symbols-0543.md#sym-542877)

<a id="sym-543966"></a>

## USocialParty::HandleLeavePartyComplete

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 416 · prototype

```
UE_API void USocialParty::HandleLeavePartyComplete(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,ELeavePartyCompletionResult LeaveResult,FOnLeavePartyAttemptComplete OnAttemptComplete)
```

[Разбор связанной реализации](symbols-0543.md#sym-542831)

<a id="sym-543967"></a>

## USocialParty::HandleRemoveLocalPlayerComplete

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 417 · prototype

```
UE_API void USocialParty::HandleRemoveLocalPlayerComplete(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,ELeavePartyCompletionResult LeaveResult,FOnLeavePartyAttemptComplete OnAttemptComplete)
```

[Разбор связанной реализации](symbols-0543.md#sym-542832)

<a id="sym-543968"></a>

## USocialParty::RemovePlayerFromReservationBeacon

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 419 · prototype

```
UE_API void USocialParty::RemovePlayerFromReservationBeacon(const FUniqueNetId & LocalUserId,const FUniqueNetId & PlayerToRemove)
```

[Разбор связанной реализации](symbols-0543.md#sym-542819)

<a id="sym-543969"></a>

## USocialParty::HandleJoinInProgressDataRequestChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 421 · prototype

```
UE_API void USocialParty::HandleJoinInProgressDataRequestChanged(const FPartyMemberJoinInProgressRequest & Request,UPartyMember * Member)
```

[Разбор связанной реализации](symbols-0543.md#sym-542896)

<a id="sym-543970"></a>

## USocialParty::HandleJoinInProgressDataResponsesChanged

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 422 · prototype

```
UE_API void USocialParty::HandleJoinInProgressDataResponsesChanged(const TArray<FPartyMemberJoinInProgressResponse> & Responses,UPartyMember * Member)
```

[Разбор связанной реализации](symbols-0543.md#sym-542899)

<a id="sym-543971"></a>

## USocialParty::FPendingMemberApproval::FMemberInfo::FMemberInfo

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 452 · function

```
USocialParty::FPendingMemberApproval::FMemberInfo::FMemberInfo(FUniqueNetIdRepl InMemberId,FUserPlatform InPlatform,TSharedPtr<const FOnlinePartyData> InJoinData=TSharedPtr<const FOnlinePartyData> ())
```

AST · строки 452–456

```
453 Инициализирует — : MemberId(InMemberId) , Platform(MoveTemp(InPlatform)) , JoinData(InJoinData)
456 Пустое тело функции.
```

<a id="sym-543972"></a>

## USocialParty::RespondToJoinInProgressRequest

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 508 · prototype

```
UE_API void USocialParty::RespondToJoinInProgressRequest(const FPendingMemberApproval & PendingApproval,const EPartyJoinDenialReason DenialReason)
```

[Разбор связанной реализации](symbols-0543.md#sym-542897)

<a id="sym-543973"></a>

## USocialParty::CallJoinInProgressComplete

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 509 · prototype

```
UE_API void USocialParty::CallJoinInProgressComplete(const EPartyJoinDenialReason DenialReason)
```

[Разбор связанной реализации](symbols-0543.md#sym-542900)

<a id="sym-543974"></a>

## USocialParty::RunJoinInProgressTimer

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 510 · prototype

```
UE_API void USocialParty::RunJoinInProgressTimer()
```

[Разбор связанной реализации](symbols-0543.md#sym-542901)

<a id="sym-543975"></a>

## UE::OnlineFramework::GetPartyMemberIds

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 554 · prototype

```
TArray<FUniqueNetIdRepl> UE::OnlineFramework::GetPartyMemberIds(const USocialParty & SocialParty)
```

[Разбор связанной реализации](symbols-0543.md#sym-542902)

<a id="sym-543976"></a>

## UE::OnlineFramework::GetLocalPartyMemberToolkits

Plugins/Online/OnlineFramework/Source/Party/Public/Party/SocialParty.h, строка 555 · prototype

```
TArray<USocialToolkit * > UE::OnlineFramework::GetLocalPartyMemberToolkits(const USocialParty & SocialParty)
```

[Разбор связанной реализации](symbols-0543.md#sym-542905)

<a id="sym-543977"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineFramework/Source/Party/Public/PartyModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogParty,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Logging related to parties
```

<a id="sym-543978"></a>

## FPartyModule::Get

Plugins/Online/OnlineFramework/Source/Party/Public/PartyModule.h, строка 31 · function

```
FPartyModule & FPartyModule::Get()
```

Границы Ctags · строки 31–34

```
33 Возвращает FModuleManager::LoadModuleChecked<FPartyModule>("Party")
```

<a id="sym-543979"></a>

## FPartyModule::IsAvailable

Plugins/Online/OnlineFramework/Source/Party/Public/PartyModule.h, строка 41 · function

```
bool FPartyModule::IsAvailable()
```

AST · строки 41–44

```
43 Возвращает FModuleManager::Get().IsModuleLoaded("Party")
```

<a id="sym-543980"></a>

## FPartyModule::StartupModule

Plugins/Online/OnlineFramework/Source/Party/Public/PartyModule.h, строка 54 · prototype

```
void FPartyModule::StartupModule()
```

[Разбор связанной реализации](symbols-0543.md#sym-542909)

Комментарий исходника

```
Called when party module is loaded
Initialize platform specific parts of voice handling
```

<a id="sym-543981"></a>

## FPartyModule::ShutdownModule

Plugins/Online/OnlineFramework/Source/Party/Public/PartyModule.h, строка 60 · prototype

```
void FPartyModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0543.md#sym-542910)

Комментарий исходника

```
Called when party module is unloaded
Shutdown platform specific parts of voice handling
```

<a id="sym-543982"></a>

## USocialDebugTools::GetSocialManager

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 34 · prototype

```
UE_API USocialManager & USocialDebugTools::GetSocialManager() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542936)

<a id="sym-543983"></a>

## USocialDebugTools::Exec

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 38 · prototype

```
UE_API bool USocialDebugTools::Exec(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Out)
```

[Разбор связанной реализации](symbols-0543.md#sym-542915)

<a id="sym-543984"></a>

## USocialDebugTools::USocialDebugTools

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 43 · prototype

```
UE_API USocialDebugTools::USocialDebugTools()
```

[Разбор связанной реализации](symbols-0543.md#sym-542911)

<a id="sym-543985"></a>

## USocialDebugTools::Shutdown

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 44 · prototype

```
UE_API void USocialDebugTools::Shutdown()
```

[Разбор связанной реализации](symbols-0543.md#sym-542912)

<a id="sym-543986"></a>

## USocialDebugTools::DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 46 · prototype

```
USocialDebugTools::DECLARE_DELEGATE_OneParam(FLoginComplete,bool)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (FLoginComplete,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-543987"></a>

## USocialDebugTools::Login

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 47 · prototype

```
UE_API void USocialDebugTools::Login(const FString & Instance,const FOnlineAccountCredentials & Credentials,const FLoginComplete & OnComplete)
```

[Разбор связанной реализации](symbols-0543.md#sym-542916)

<a id="sym-543988"></a>

## USocialDebugTools::DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 49 · prototype

```
USocialDebugTools::DECLARE_DELEGATE_OneParam(FLogoutComplete,bool)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (FLogoutComplete,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-543989"></a>

## USocialDebugTools::Logout

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 50 · prototype

```
UE_API void USocialDebugTools::Logout(const FString & Instance,const FLogoutComplete & OnComplete)
```

[Разбор связанной реализации](symbols-0543.md#sym-542920)

<a id="sym-543990"></a>

## USocialDebugTools::DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 52 · prototype

```
USocialDebugTools::DECLARE_DELEGATE_OneParam(FJoinPartyComplete,bool)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (FJoinPartyComplete,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-543991"></a>

## USocialDebugTools::JoinParty

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 53 · prototype

```
UE_API void USocialDebugTools::JoinParty(const FString & Instance,const FString & FriendName,const FJoinPartyComplete & OnComplete)
```

[Разбор связанной реализации](symbols-0543.md#sym-542925)

<a id="sym-543992"></a>

## USocialDebugTools::DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 55 · prototype

```
USocialDebugTools::DECLARE_DELEGATE_OneParam(FJoinInProgressComplete,EPartyJoinDenialReason)
```

Явное объявление · строки 55–55

```
Объявляет одноадресный делегат. Аргументы объявления — (FJoinInProgressComplete,EPartyJoinDenialReason). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-543993"></a>

## USocialDebugTools::JoinInProgress

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 56 · prototype

```
UE_API void USocialDebugTools::JoinInProgress(const FString & Instance,const FJoinInProgressComplete & OnComplete)
```

[Разбор связанной реализации](symbols-0543.md#sym-542922)

<a id="sym-543994"></a>

## USocialDebugTools::DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 58 · prototype

```
USocialDebugTools::DECLARE_DELEGATE_OneParam(FLeavePartyComplete,bool)
```

Явное объявление · строки 58–58

```
Объявляет одноадресный делегат. Аргументы объявления — (FLeavePartyComplete,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-543995"></a>

## USocialDebugTools::LeaveParty

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 59 · prototype

```
UE_API void USocialDebugTools::LeaveParty(const FString & Instance,const FLeavePartyComplete & OnComplete)
```

[Разбор связанной реализации](symbols-0543.md#sym-542929)

<a id="sym-543996"></a>

## USocialDebugTools::DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 61 · prototype

```
USocialDebugTools::DECLARE_DELEGATE_OneParam(FCleanupPartiesComplete,bool)
```

Явное объявление · строки 61–61

```
Объявляет одноадресный делегат. Аргументы объявления — (FCleanupPartiesComplete,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-543997"></a>

## USocialDebugTools::CleanupParties

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 62 · prototype

```
UE_API void USocialDebugTools::CleanupParties(const FString & Instance,const FCleanupPartiesComplete & OnComplete)
```

[Разбор связанной реализации](symbols-0543.md#sym-542931)

<a id="sym-543998"></a>

## USocialDebugTools::DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 64 · prototype

```
USocialDebugTools::DECLARE_DELEGATE_OneParam(FSetPartyMemberDataComplete,bool)
```

Явное объявление · строки 64–64

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetPartyMemberDataComplete,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-543999"></a>

## USocialDebugTools::SetPartyMemberData

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 65 · prototype

```
UE_API void USocialDebugTools::SetPartyMemberData(const FString & Instance,const UStruct * StructType,const void * StructData,const FSetPartyMemberDataComplete & OnComplete)
```

[Разбор связанной реализации](symbols-0543.md#sym-542933)

<a id="sym-544000"></a>

## USocialDebugTools::SetPartyMemberDataJson

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 66 · prototype

```
UE_API void USocialDebugTools::SetPartyMemberDataJson(const FString & Instance,const FString & JsonStr,const FSetPartyMemberDataComplete & OnComplete)
```

[Разбор связанной реализации](symbols-0543.md#sym-542934)

