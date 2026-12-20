# Записи 556001–557000

[По модулям](README.md) · [Предыдущий том](symbols-0556.md) · [Следующий том](symbols-0558.md)

<a id="sym-556001"></a>

## FOnlineAsyncTaskSteamGetAchievements::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 526 · function

```
void FOnlineAsyncTaskSteamGetAchievements::Tick()
```

AST · строки 526–558

```
528 Если (!bInit)
531   Записывает в CallbackHandle значение SteamUserStats()->RequestUserStats(*UserId)
532   Записывает в bInit значение true
535 Если (CallbackHandle != k_uAPICallInvalid)
537   Объявляет — ISteamUtils* SteamUtilsPtr = SteamUtils();
538   Объявляет — bool bFailedCall = false;
541   Записывает в bIsComplete значение SteamUtilsPtr->IsAPICallCompleted(CallbackHandle, &bFailedCall) ? true : false
542   Если (bIsComplete)
544     Объявляет — bool bFailedResult;
546     Объявляет — bool bSuccessCallResult = SteamUtilsPtr->GetAPICallResult(CallbackHandle, &CallbackResults, sizeof(CallbackResults), CallbackResults.k_iCallback, &bFailedResult);
547     Записывает в bWasSuccessful значение (bSuccessCallResult ? true : false) && (!bFailedCall ? true : false) && (!bFailedResult ? true : false) && CallbackResults.m_eResult == k_EResultOK
553 Иначе
555   Записывает в bWasSuccessful значение false
556   Записывает в bIsComplete значение true
```

<a id="sym-556002"></a>

## FOnlineAsyncTaskSteamGetAchievements::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 564 · function

```
void FOnlineAsyncTaskSteamGetAchievements::Finalize()
```

AST · строки 564–570

```
566 Вызывает FOnlineAsyncTaskSteam::Finalize()
568 Объявляет — FOnlineAchievementsSteamPtr Achievements = StaticCastSharedPtr<FOnlineAchievementsSteam>(Subsystem->GetAchievementsInterface());
569 Вызывает Achievements->UpdateAchievementsForUser(*UserId, bWasSuccessful)
```

<a id="sym-556003"></a>

## FOnlineAsyncTaskSteamGetAchievements::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 575 · function

```
void FOnlineAsyncTaskSteamGetAchievements::TriggerDelegates()
```

AST · строки 575–581

```
577 Вызывает FOnlineAsyncTaskSteam::TriggerDelegates()
579 Объявляет — FOnlineAchievementsSteamPtr Achievements = StaticCastSharedPtr<FOnlineAchievementsSteam>(Subsystem->GetAchievementsInterface());
580 Вызывает AchievementDelegate.ExecuteIfBound(*UserId, bWasSuccessful)
```

<a id="sym-556004"></a>

## FOnlineAsyncTaskSteamRetrieveLeaderboard::CreateOrFindLeaderboard

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 612 · function

```
void FOnlineAsyncTaskSteamRetrieveLeaderboard::CreateOrFindLeaderboard(const FString & InLeaderboardName,ELeaderboardSort::Type InSortMethod,ELeaderboardFormat::Type InDisplayFormat)
```

AST · строки 612–624

```
614 Если (bFindOnly)
616   Записывает в CallbackHandle значение SteamUserStats()->FindLeaderboard(TCHAR_TO_UTF8(*InLeaderboardName))
618 Иначе
620   Объявляет — ELeaderboardSortMethod SortMethodSteam = ToSteamLeaderboardSortMethod(InSortMethod);
621   Объявляет — ELeaderboardDisplayType DisplayTypeSteam = ToSteamLeaderboardDisplayType(InDisplayFormat);
622   Записывает в CallbackHandle значение SteamUserStats()->FindOrCreateLeaderboard(TCHAR_TO_UTF8(*InLeaderboardName), SortMethodSteam, DisplayTypeSteam)
```

<a id="sym-556005"></a>

## FOnlineAsyncTaskSteamRetrieveLeaderboard::FOnlineAsyncTaskSteamRetrieveLeaderboard

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 627 · function

```
FOnlineAsyncTaskSteamRetrieveLeaderboard::FOnlineAsyncTaskSteamRetrieveLeaderboard()
```

AST · строки 627–634

```
627 Инициализирует — : FOnlineAsyncTaskSteam(NULL, k_uAPICallInvalid), bInit(false), SortMethod(ELeaderboardSort::Ascending), DisplayFormat(ELeaderboardFormat::Number), bFindOnly(true)
633 Пустое тело функции.
```

<a id="sym-556006"></a>

## FOnlineAsyncTaskSteamRetrieveLeaderboard::FOnlineAsyncTaskSteamRetrieveLeaderboard

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 638 · function

```
FOnlineAsyncTaskSteamRetrieveLeaderboard::FOnlineAsyncTaskSteamRetrieveLeaderboard(FOnlineSubsystemSteam * InSteamSubsystem,const FString & InLeaderboardName,ELeaderboardSort::Type InSortMethod,ELeaderboardFormat::Type InDisplayFormat)
```

AST · строки 638–646

```
638 Инициализирует — : FOnlineAsyncTaskSteam(InSteamSubsystem, k_uAPICallInvalid), bInit(false), LeaderboardName(InLeaderboardName), SortMethod(InSortMethod), DisplayFormat(InDisplayFormat), bFindOnly(false)
645 Пустое тело функции.
```

<a id="sym-556007"></a>

## FOnlineAsyncTaskSteamRetrieveLeaderboard::FOnlineAsyncTaskSteamRetrieveLeaderboard

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 649 · function

```
FOnlineAsyncTaskSteamRetrieveLeaderboard::FOnlineAsyncTaskSteamRetrieveLeaderboard(FOnlineSubsystemSteam * InSteamSubsystem,const FString & InLeaderboardName)
```

AST · строки 649–657

```
649 Инициализирует — : FOnlineAsyncTaskSteam(InSteamSubsystem, k_uAPICallInvalid), bInit(false), LeaderboardName(InLeaderboardName), SortMethod(ELeaderboardSort::Ascending), DisplayFormat(ELeaderboardFormat::Number), bFindOnly(true)
656 Пустое тело функции.
```

<a id="sym-556008"></a>

## FOnlineAsyncTaskSteamRetrieveLeaderboard::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 662 · function

```
FString FOnlineAsyncTaskSteamRetrieveLeaderboard::ToString() const
```

AST · строки 662–665

```
664 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamRetrieveLeaderboard bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-556009"></a>

## FOnlineAsyncTaskSteamRetrieveLeaderboard::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 671 · function

```
void FOnlineAsyncTaskSteamRetrieveLeaderboard::Tick()
```

AST · строки 671–705

```
673 Объявляет — ISteamUtils* SteamUtilsPtr = SteamUtils();
674 Вызывает check(SteamUtilsPtr)
676 Если (!bInit)
678   Вызывает CreateOrFindLeaderboard(LeaderboardName, SortMethod, DisplayFormat)
679   Записывает в bInit значение true
682 Если (CallbackHandle != k_uAPICallInvalid)
684   Объявляет — bool bFailedCall = false;
687   Записывает в bIsComplete значение SteamUtilsPtr->IsAPICallCompleted(CallbackHandle, &bFailedCall) ? true : false
688   Если (bIsComplete)
690     Объявляет — bool bFailedResult;
692     Объявляет — bool bSuccessCallResult = SteamUtilsPtr->GetAPICallResult(CallbackHandle, &CallbackResults, sizeof(CallbackResults), CallbackResults.k_iCallback, &bFailedResult);
693     Записывает в bWasSuccessful значение (bSuccessCallResult ? true : false) && (!bFailedCall ? true : false) && (!bFailedResult ? true : false) && ((CallbackResults.m_bLeaderboardFound != 0) ? true : false)
699 Иначе
702   Записывает в bIsComplete значение true
703   Записывает в bWasSuccessful значение false
```

<a id="sym-556010"></a>

## FOnlineAsyncTaskSteamRetrieveLeaderboard::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 711 · function

```
void FOnlineAsyncTaskSteamRetrieveLeaderboard::Finalize()
```

AST · строки 711–739

```
713 Вызывает FOnlineAsyncTaskSteam::Finalize()
716 Объявляет — FOnlineLeaderboardsSteamPtr Leaderboards = StaticCastSharedPtr<FOnlineLeaderboardsSteam>(Subsystem->GetLeaderboardsInterface());
718 Объявляет — FScopeLock ScopeLock(&Leaderboards->LeaderboardMetadataLock);
719 Объявляет — FLeaderboardMetadataSteam* Leaderboard = Leaderboards->GetLeaderboardMetadata(LeaderboardName);
720 Вызывает check(Leaderboard)
722 Если (bWasSuccessful)
724   Объявляет — ISteamUserStats* SteamUserPtr = SteamUserStats();
725   Вызывает check(LeaderboardName == FString(SteamUserPtr->GetLeaderboardName(CallbackResults.m_hSteamLeaderboard)))
727   Записывает в Leaderboard->LeaderboardHandle значение CallbackResults.m_hSteamLeaderboard
728   Записывает в Leaderboard->TotalLeaderboardRows значение SteamUserPtr->GetLeaderboardEntryCount(CallbackResults.m_hSteamLeaderboard)
729   Записывает в Leaderboard->DisplayFormat значение FromSteamLeaderboardDisplayType(SteamUserPtr->GetLeaderboardDisplayType(CallbackResults.m_hSteamLeaderboard))
730   Записывает в Leaderboard->SortMethod значение FromSteamLeaderboardSortMethod(SteamUserPtr->GetLeaderboardSortMethod(CallbackResults.m_hSteamLeaderboard))
731   Записывает в Leaderboard->AsyncState значение EOnlineAsyncTaskState::Done
733 Иначе
735   Записывает в Leaderboard->LeaderboardHandle значение -1
736   Записывает в Leaderboard->TotalLeaderboardRows значение 0
737   Записывает в Leaderboard->AsyncState значение EOnlineAsyncTaskState::Failed
```

<a id="sym-556011"></a>

## FOnlineAsyncTaskSteamRetrieveLeaderboardEntries::FOnlineAsyncTaskSteamRetrieveLeaderboardEntries

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 783 · function

```
FOnlineAsyncTaskSteamRetrieveLeaderboardEntries::FOnlineAsyncTaskSteamRetrieveLeaderboardEntries(FOnlineSubsystemSteam * InSteamSubsystem,const TArray<FUniqueNetIdRef> & InPlayers,const FOnlineLeaderboardReadRef & InReadObject)
```

AST · строки 783–791

```
783 Инициализирует — : FOnlineAsyncTaskSteam(InSteamSubsystem, k_uAPICallInvalid), bInit(false), Players(InPlayers), ReadObject(InReadObject), Type(RetrieveType::FetchUsers), bShouldTriggerDelegates(false)
790 Пустое тело функции.
```

<a id="sym-556012"></a>

## FOnlineAsyncTaskSteamRetrieveLeaderboardEntries::FOnlineAsyncTaskSteamRetrieveLeaderboardEntries

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 793 · function

```
FOnlineAsyncTaskSteamRetrieveLeaderboardEntries::FOnlineAsyncTaskSteamRetrieveLeaderboardEntries(FOnlineSubsystemSteam * InSteamSubsystem,int32 InRank,int32 InRange,const FOnlineLeaderboardReadRef & InReadObject)
```

AST · строки 793–802

```
793 Инициализирует — : FOnlineAsyncTaskSteam(InSteamSubsystem, k_uAPICallInvalid), bInit(false), ReadObject(InReadObject), Type(RetrieveType::FetchRank), Rank(InRank), Range(InRange), bShouldTriggerDelegates(false)
801 Пустое тело функции.
```

<a id="sym-556013"></a>

## FOnlineAsyncTaskSteamRetrieveLeaderboardEntries::FOnlineAsyncTaskSteamRetrieveLeaderboardEntries

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 804 · function

```
FOnlineAsyncTaskSteamRetrieveLeaderboardEntries::FOnlineAsyncTaskSteamRetrieveLeaderboardEntries(FOnlineSubsystemSteam * InSteamSubsystem,const FOnlineLeaderboardReadRef & InReadObject)
```

AST · строки 804–811

```
804 Инициализирует — : FOnlineAsyncTaskSteam(InSteamSubsystem, k_uAPICallInvalid), bInit(false), ReadObject(InReadObject), Type(RetrieveType::FetchFriends), bShouldTriggerDelegates(false)
810 Пустое тело функции.
```

<a id="sym-556014"></a>

## FOnlineAsyncTaskSteamRetrieveLeaderboardEntries::FOnlineAsyncTaskSteamRetrieveLeaderboardEntries

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 813 · function

```
FOnlineAsyncTaskSteamRetrieveLeaderboardEntries::FOnlineAsyncTaskSteamRetrieveLeaderboardEntries(FOnlineSubsystemSteam * InSteamSubsystem,FUniqueNetIdRef InUser,int32 InRange,const FOnlineLeaderboardReadRef & InReadObject)
```

AST · строки 813–822

```
813 Инициализирует — : FOnlineAsyncTaskSteam(InSteamSubsystem, k_uAPICallInvalid), bInit(false), ReadObject(InReadObject), Range(InRange), bShouldTriggerDelegates(false)
820 Вызывает Players.Push(FUniqueNetIdSteam::Create(*InUser))
821 Записывает в Type значение Subsystem->IsLocalPlayer(*Players[0]) ? RetrieveType::FetchCurRankUser : RetrieveType::FetchRankUser
```

<a id="sym-556015"></a>

## FOnlineAsyncTaskSteamRetrieveLeaderboardEntries::TaskTypeToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 824 · function

```
FString FOnlineAsyncTaskSteamRetrieveLeaderboardEntries::TaskTypeToString() const
```

AST · строки 824–841

```
826 Выбор ветви — switch (Type)
828   Ветка default
829     Возвращает TEXT("Invalid")
830   Ветка FetchUsers
831     Возвращает TEXT("Fetch Users")
832   Ветка FetchFriends
833     Возвращает TEXT("Fetch Friends")
834   Ветка FetchRank
835     Возвращает TEXT("Fetch Global Ranks")
836   Ветка FetchCurRankUser
837     Возвращает TEXT("Fetch Rank around current user")
838   Ветка FetchRankUser
839     Возвращает TEXT("Fetch Rank around the users")
```

<a id="sym-556016"></a>

## FOnlineAsyncTaskSteamRetrieveLeaderboardEntries::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 846 · function

```
FString FOnlineAsyncTaskSteamRetrieveLeaderboardEntries::ToString() const
```

AST · строки 846–849

```
848 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamRetrieveLeaderboardEntries Task Type %s bWasSuccessful: %d"), *TaskTypeToString(), WasSuccessful())
```

<a id="sym-556017"></a>

## FOnlineAsyncTaskSteamRetrieveLeaderboardEntries::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 855 · function

```
void FOnlineAsyncTaskSteamRetrieveLeaderboardEntries::Tick()
```

AST · строки 855–941

```
857 Объявляет — ISteamUtils* SteamUtilsPtr = SteamUtils();
858 Вызывает check(SteamUtilsPtr)
860 Если (!bInit)
863   Объявляет — SteamLeaderboard_t LeaderboardHandle = -1;
865   Объявляет — FOnlineLeaderboardsSteamPtr Leaderboards = StaticCastSharedPtr<FOnlineLeaderboardsSteam>(Subsystem->GetLeaderboardsInterface());
866   Объявляет — FScopeLock ScopeLock(&Leaderboards->LeaderboardMetadataLock);
867   Объявляет — FLeaderboardMetadataSteam* Leaderboard = Leaderboards->GetLeaderboardMetadata(ReadObject->LeaderboardName);
868   Если (Leaderboard)
870     Записывает в LeaderboardHandle значение Leaderboard->LeaderboardHandle
874   Если (LeaderboardHandle != -1)
876     Объявляет — ISteamUserStats* SteamUserStatsPtr = SteamUserStats();
877     Выбор ветви — switch (Type)
879       Ветка default
880       Ветка RetrieveType::FetchUsers
881       Ветка RetrieveType::FetchRankUser
883         Если (Players.Num() > 0)
886           Объявляет — int32 NumUsers = FPlatformMath::Min(Players.Num(), 100);
887           Объявляет — CSteamID* IdArray = new CSteamID[NumUsers];
888           Цикл — for (int32 UserIdx = 0; UserIdx<NumUsers; UserIdx++)
890             Записывает в IdArray[UserIdx] значение *(uint64*)Players[UserIdx]->GetBytes()
892           Записывает в CallbackHandle значение SteamUserStatsPtr->DownloadLeaderboardEntriesForUsers(LeaderboardHandle, IdArray, NumUsers)
894           Операция — delete[] IdArray
896         Выходит из ближайшего цикла или switch — break;
897       Ветка RetrieveType::FetchCurRankUser
899         Записывает в CallbackHandle значение SteamUserStatsPtr->DownloadLeaderboardEntries(LeaderboardHandle, k_ELeaderboardDataRequestGlobalAroundUser, -Range, Range)
900         Выходит из ближайшего цикла или switch — break;
901       Ветка RetrieveType::FetchRank
905         Объявляет — int32 AdjustedStart = ((Rank - Range) <= 0) ? 1 : (Rank - Range);
906         Записывает в CallbackHandle значение SteamUserStatsPtr->DownloadLeaderboardEntries(LeaderboardHandle, k_ELeaderboardDataRequestGlobal, AdjustedStart, (Rank + Range))
907         Выходит из ближайшего цикла или switch — break;
908       Ветка RetrieveType::FetchFriends
910         Записывает в CallbackHandle значение SteamUserStatsPtr->DownloadLeaderboardEntries(LeaderboardHandle, k_ELeaderboardDataRequestFriends, 0, 0)
911         Выходит из ближайшего цикла или switch — break;
914     Записывает в bInit значение true
918 Если (CallbackHandle != k_uAPICallInvalid)
920   Объявляет — bool bFailedCall = false;
923   Записывает в bIsComplete значение SteamUtilsPtr->IsAPICallCompleted(CallbackHandle, &bFailedCall) ? true : false
924   Если (bIsComplete)
926     Объявляет — bool bFailedResult;
928     Объявляет — bool bSuccessCallResult = SteamUtilsPtr->GetAPICallResult(CallbackHandle, &CallbackResults, sizeof(CallbackResults), CallbackResults.k_iCallback, &bFailedResult);
929     Записывает в bWasSuccessful значение (bSuccessCallResult ? true : false) && (!bFailedCall ? true : false) && (!bFailedResult ? true : false) && ((CallbackResults.m_hSteamLeaderboard != -1) ? true : false)
935 Иначе
935   Если (bInit)
938     Записывает в bIsComplete значение true
939     Записывает в bWasSuccessful значение false
```

<a id="sym-556018"></a>

## FOnlineAsyncTaskSteamRetrieveLeaderboardEntries::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 947 · function

```
void FOnlineAsyncTaskSteamRetrieveLeaderboardEntries::Finalize()
```

AST · строки 947–1041

```
949 Вызывает FOnlineAsyncTaskSteam::Finalize()
952 Объявляет — TUniqueNetIdMap<int32> PlayersHaveStats;
954 Объявляет — ISteamUserStats* SteamUserStatsPtr = SteamUserStats();
955 Цикл — for (int32 EntryIdx=0; EntryIdx < CallbackResults.m_cEntryCount; EntryIdx++)
957   Объявляет — LeaderboardEntry_t LeaderboardEntry;
958   Если (SteamUserStatsPtr->GetDownloadedLeaderboardEntry(CallbackResults.m_hSteamLeaderboardEntries, EntryIdx, &LeaderboardEntry, NULL, 0))
960     Объявляет — FUniqueNetIdSteamRef CurrentUser = FUniqueNetIdSteam::Create(LeaderboardEntry.m_steamIDUser);
961     Объявляет — FOnlineStatsRow* UserRow = ReadObject->FindPlayerRecord(*CurrentUser);
962     Если (UserRow == NULL)
964       Объявляет — const FString NickName(UTF8_TO_TCHAR(SteamFriends()->GetFriendPersonaName(LeaderboardEntry.m_steamIDUser)));
965       Объявляет — FUniqueNetIdRef UserId = FUniqueNetIdSteam::Create(LeaderboardEntry.m_steamIDUser);
966       Записывает в UserRow значение new (ReadObject->Rows) FOnlineStatsRow(NickName, UserId)
970     Записывает в UserRow->Rank значение LeaderboardEntry.m_nGlobalRank
971     Вызывает PlayersHaveStats.Add(CurrentUser, 1)
975     Если (Type != RetrieveType::FetchUsers && Type != RetrieveType::FetchRankUser)
977       Объявляет — FOnlineAsyncTaskSteamRetrieveStats* NewStatsTask = new FOnlineAsyncTaskSteamRetrieveStats(Subsystem, *CurrentUser, ReadObject, (EntryIdx + 1 == CallbackResults.m_cEntryCount));
980       Вызывает Subsystem->QueueAsyncTask(NewStatsTask)
986 Если (Type == RetrieveType::FetchRankUser)
988   Объявляет — FOnlineLeaderboardsSteamPtr Leaderboards = StaticCastSharedPtr<FOnlineLeaderboardsSteam>(Subsystem->GetLeaderboardsInterface());
989   Объявляет — FOnlineStatsRow* UserRow = ReadObject->FindPlayerRecord(*Players[0]);
992   Если (UserRow != NULL)
996     Вызывает Leaderboards->ReadLeaderboardsAroundRank(UserRow->Rank, Range, ReadObject)
997     Завершает вызов без значения
1002 Объявляет — FVariantData EmptyData;
1003 Цикл — for (int32 UserIdx=0; UserIdx<Players.Num(); UserIdx++)
1005   Объявляет — const FUniqueNetIdRef& CurrentUser = Players[UserIdx];
1006   Если (PlayersHaveStats.Find(CurrentUser) == NULL)
1008     Объявляет — FOnlineStatsRow* UserRow = ReadObject->FindPlayerRecord(*CurrentUser);
1009     Если (UserRow == NULL)
1011       Объявляет — const FUniqueNetIdSteam& SteamId = FUniqueNetIdSteam::Cast(*CurrentUser);
1012       Объявляет — const FString NickName(UTF8_TO_TCHAR(SteamFriends()->GetFriendPersonaName(SteamId)));
1013       Записывает в UserRow значение new (ReadObject->Rows) FOnlineStatsRow(NickName, SteamId.AsShared())
1017       Если (Type != RetrieveType::FetchUsers)
1020         Цикл — for (int32 StatIdx = 0; StatIdx < ReadObject->ColumnMetadata.Num(); StatIdx++)
1022           Объявляет — const FColumnMetaData& ColumnMeta = ReadObject->ColumnMetadata[StatIdx];
1023           Вызывает UserRow->Columns.Add(ColumnMeta.ColumnName, EmptyData)
1029     Записывает в UserRow->Rank значение -1
1036 Если (CallbackResults.m_cEntryCount == 0 && Type != RetrieveType::FetchUsers)
1038   Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::Done
1039   Записывает в bShouldTriggerDelegates значение true
```

<a id="sym-556019"></a>

## FOnlineAsyncTaskSteamRetrieveLeaderboardEntries::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1046 · function

```
void FOnlineAsyncTaskSteamRetrieveLeaderboardEntries::TriggerDelegates()
```

AST · строки 1046–1057

```
1048 Вызывает FOnlineAsyncTaskSteam::TriggerDelegates()
1052 Если (bShouldTriggerDelegates)
1054   Объявляет — FOnlineLeaderboardsSteamPtr Leaderboards = StaticCastSharedPtr<FOnlineLeaderboardsSteam>(Subsystem->GetLeaderboardsInterface());
1055   Вызывает Leaderboards->TriggerOnLeaderboardReadCompleteDelegates(bWasSuccessful)
```

<a id="sym-556020"></a>

## FOnlineAsyncTaskSteamUpdateLeaderboard::FOnlineAsyncTaskSteamUpdateLeaderboard

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1082 · function

```
FOnlineAsyncTaskSteamUpdateLeaderboard::FOnlineAsyncTaskSteamUpdateLeaderboard()
```

AST · строки 1082–1089

```
1082 Инициализирует — : FOnlineAsyncTaskSteam(NULL, k_uAPICallInvalid), bInit(false), NewScore(0), UpdateMethod(ELeaderboardUpdateMethod::KeepBest), bShouldTriggerDelegates(false)
1088 Пустое тело функции.
```

<a id="sym-556021"></a>

## FOnlineAsyncTaskSteamUpdateLeaderboard::FOnlineAsyncTaskSteamUpdateLeaderboard

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1092 · function

```
FOnlineAsyncTaskSteamUpdateLeaderboard::FOnlineAsyncTaskSteamUpdateLeaderboard(FOnlineSubsystemSteam * InSteamSubsystem,const FString & InLeaderboardName,const FString & InRatedStat,ELeaderboardUpdateMethod::Type InUpdateMethod,bool bInShouldTriggerDelegates)
```

AST · строки 1092–1101

```
1092 Инициализирует — : FOnlineAsyncTaskSteam(InSteamSubsystem, k_uAPICallInvalid), bInit(false), LeaderboardName(InLeaderboardName), RatedStat(InRatedStat), NewScore(0), UpdateMethod(InUpdateMethod), bShouldTriggerDelegates(bInShouldTriggerDelegates)
1100 Пустое тело функции.
```

<a id="sym-556022"></a>

## FOnlineAsyncTaskSteamUpdateLeaderboard::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1106 · function

```
FString FOnlineAsyncTaskSteamUpdateLeaderboard::ToString() const
```

AST · строки 1106–1109

```
1108 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamUpdateLeaderboard bWasSuccessful: %d Leaderboard: %s Score: %d"), WasSuccessful(), *LeaderboardName, NewScore)
```

<a id="sym-556023"></a>

## FOnlineAsyncTaskSteamUpdateLeaderboard::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1115 · function

```
void FOnlineAsyncTaskSteamUpdateLeaderboard::Tick()
```

AST · строки 1115–1184

```
1117 Объявляет — ISteamUtils* SteamUtilsPtr = SteamUtils();
1118 Вызывает check(SteamUtilsPtr)
1120 Если (!bInit)
1123   Объявляет — SteamLeaderboard_t LeaderboardHandle = -1;
1125   Объявляет — FOnlineLeaderboardsSteamPtr Leaderboards = StaticCastSharedPtr<FOnlineLeaderboardsSteam>(Subsystem->GetLeaderboardsInterface());
1126   Объявляет — FScopeLock ScopeLock(&Leaderboards->LeaderboardMetadataLock);
1127   Объявляет — FLeaderboardMetadataSteam* Leaderboard = Leaderboards->GetLeaderboardMetadata(LeaderboardName);
1128   Если (Leaderboard)
1130     Записывает в LeaderboardHandle значение Leaderboard->LeaderboardHandle
1134   Если (LeaderboardHandle != -1)
1136     Объявляет — ISteamUserStats* SteamUserStatsPtr = SteamUserStats();
1137     Вызывает check(SteamUserStatsPtr)
1139     Объявляет — ELeaderboardUploadScoreMethod UpdateMethodSteam;
1140     Выбор ветви — switch(UpdateMethod)
1142       Ветка ELeaderboardUpdateMethod::Force
1143         Записывает в UpdateMethodSteam значение k_ELeaderboardUploadScoreMethodForceUpdate
1144         Выходит из ближайшего цикла или switch — break;
1145       Ветка ELeaderboardUpdateMethod::KeepBest
1146       Ветка default
1147         Записывает в UpdateMethodSteam значение k_ELeaderboardUploadScoreMethodKeepBest
1148         Выходит из ближайшего цикла или switch — break;
1151     Объявляет — const FString RatedStatName = GetLeaderboardStatName(LeaderboardName, RatedStat);
1152     Если (SteamUserStats()->GetStat(TCHAR_TO_UTF8(*RatedStatName), &NewScore))
1154       Записывает в CallbackHandle значение SteamUserStatsPtr->UploadLeaderboardScore(LeaderboardHandle, UpdateMethodSteam, NewScore, NULL, 0)
1157     Записывает в bInit значение true
1161 Если (CallbackHandle != k_uAPICallInvalid)
1163   Объявляет — bool bFailedCall = false;
1166   Записывает в bIsComplete значение SteamUtilsPtr->IsAPICallCompleted(CallbackHandle, &bFailedCall) ? true : false
1167   Если (bIsComplete)
1169     Объявляет — bool bFailedResult;
1171     Объявляет — bool bSuccessCallResult = SteamUtilsPtr->GetAPICallResult(CallbackHandle, &CallbackResults, sizeof(CallbackResults), CallbackResults.k_iCallback, &bFailedResult);
1172     Записывает в bWasSuccessful значение (bSuccessCallResult ? true : false) && (!bFailedCall ? true : false) && (!bFailedResult ? true : false) && ((CallbackResults.m_bSuccess != 0) ? true : false)
1178 Иначе
1178   Если (bInit)
1181     Записывает в bIsComplete значение true
1182     Записывает в bWasSuccessful значение false
```

<a id="sym-556024"></a>

## FOnlineAsyncTaskSteamUpdateLeaderboard::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1189 · function

```
void FOnlineAsyncTaskSteamUpdateLeaderboard::TriggerDelegates()
```

AST · строки 1189–1196

```
1191 Вызывает FOnlineAsyncTaskSteam::TriggerDelegates()
1192 Если (bShouldTriggerDelegates)
```

<a id="sym-556025"></a>

## FOnlineAsyncTaskSteamStoreStats::FOnlineAsyncTaskSteamStoreStats

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1215 · function

```
FOnlineAsyncTaskSteamStoreStats::FOnlineAsyncTaskSteamStoreStats()
```

AST · строки 1215–1221

```
1215 Инициализирует — : FOnlineAsyncTaskSteam(NULL, k_uAPICallInvalid), bInit(false), SessionName(NAME_None), UserId(FUniqueNetIdSteam::EmptyId())
1220 Пустое тело функции.
```

<a id="sym-556026"></a>

## FOnlineAsyncTaskSteamStoreStats::OperationStarted

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1224 · function

```
void FOnlineAsyncTaskSteamStoreStats::OperationStarted()
```

AST · строки 1224–1227

```
1225 Пустое тело функции.
```

<a id="sym-556027"></a>

## FOnlineAsyncTaskSteamStoreStats::OperationFailed

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1230 · function

```
void FOnlineAsyncTaskSteamStoreStats::OperationFailed()
```

AST · строки 1230–1233

```
1231 Пустое тело функции.
```

<a id="sym-556028"></a>

## FOnlineAsyncTaskSteamStoreStats::OperationSucceeded

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1236 · function

```
void FOnlineAsyncTaskSteamStoreStats::OperationSucceeded()
```

AST · строки 1236–1239

```
1237 Пустое тело функции.
```

<a id="sym-556029"></a>

## FOnlineAsyncTaskSteamStoreStats::FOnlineAsyncTaskSteamStoreStats

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1242 · function

```
FOnlineAsyncTaskSteamStoreStats::FOnlineAsyncTaskSteamStoreStats(FOnlineSubsystemSteam * InSteamSubsystem,const FName & InSessionName,const FUniqueNetIdSteam & InUserId)
```

AST · строки 1242–1248

```
1242 Инициализирует — : FOnlineAsyncTaskSteam(InSteamSubsystem, k_uAPICallInvalid), bInit(false), SessionName(InSessionName), UserId(InUserId.AsShared())
1247 Пустое тело функции.
```

<a id="sym-556030"></a>

## FOnlineAsyncTaskSteamStoreStats::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1253 · function

```
FString FOnlineAsyncTaskSteamStoreStats::ToString() const
```

AST · строки 1253–1256

```
1255 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamStoreStats SessionName: %s bWasSuccessful: %d"), *SessionName.ToString(), WasSuccessful())
```

<a id="sym-556031"></a>

## FOnlineAsyncTaskSteamStoreStats::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1262 · function

```
void FOnlineAsyncTaskSteamStoreStats::Tick()
```

AST · строки 1262–1277

```
1264 Объявляет — FOnlineLeaderboardsSteamPtr Leaderboards = StaticCastSharedPtr<FOnlineLeaderboardsSteam>(Subsystem->GetLeaderboardsInterface());
1266 Если (!bInit)
1268   Вызывает OperationStarted()
1269   Записывает в bInit значение true
1270   Вызывает Leaderboards->UserStatsStoreStatsFinishedDelegate.BindRaw(this, &FOnlineAsyncTaskSteamStoreStats::OnUserStatsStoreStatsFinished)
1271   Если (!SteamUserStats()->StoreStats())
1273     Вызывает OnUserStatsStoreStatsFinished(EOnlineAsyncTaskState::Failed)
1274     Завершает вызов без значения
```

<a id="sym-556032"></a>

## FOnlineAsyncTaskSteamStoreStats::OnUserStatsStoreStatsFinished

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1279 · function

```
void FOnlineAsyncTaskSteamStoreStats::OnUserStatsStoreStatsFinished(EOnlineAsyncTaskState::Type State)
```

AST · строки 1279–1295

```
1281 Объявляет — FOnlineLeaderboardsSteamPtr Leaderboards = StaticCastSharedPtr<FOnlineLeaderboardsSteam>(Subsystem->GetLeaderboardsInterface());
1282 Вызывает Leaderboards->UserStatsStoreStatsFinishedDelegate.Unbind()
1284 Записывает в bIsComplete значение true
1285 Записывает в bWasSuccessful значение State == EOnlineAsyncTaskState::Done
1287 Если (bWasSuccessful)
1289   Вызывает OperationSucceeded()
1291 Иначе
1293   Вызывает OperationFailed()
```

<a id="sym-556033"></a>

## FOnlineAsyncTaskSteamFlushLeaderboards::FOnlineAsyncTaskSteamFlushLeaderboards

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1307 · function

```
FOnlineAsyncTaskSteamFlushLeaderboards::FOnlineAsyncTaskSteamFlushLeaderboards()
```

AST · строки 1307–1310

```
1307 Инициализирует — : FOnlineAsyncTaskSteamStoreStats()
1309 Пустое тело функции.
```

<a id="sym-556034"></a>

## FOnlineAsyncTaskSteamFlushLeaderboards::FOnlineAsyncTaskSteamFlushLeaderboards

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1313 · function

```
FOnlineAsyncTaskSteamFlushLeaderboards::FOnlineAsyncTaskSteamFlushLeaderboards(FOnlineSubsystemSteam * InSteamSubsystem,const FName & InSessionName,const FUniqueNetIdSteam & InUserId)
```

AST · строки 1313–1316

```
1313 Инициализирует — : FOnlineAsyncTaskSteamStoreStats(InSteamSubsystem, InSessionName, InUserId)
1315 Пустое тело функции.
```

<a id="sym-556035"></a>

## FOnlineAsyncTaskSteamFlushLeaderboards::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1321 · function

```
void FOnlineAsyncTaskSteamFlushLeaderboards::TriggerDelegates()
```

AST · строки 1321–1327

```
1323 Вызывает FOnlineAsyncTaskSteam::TriggerDelegates()
1325 Объявляет — FOnlineLeaderboardsSteamPtr Leaderboards = StaticCastSharedPtr<FOnlineLeaderboardsSteam>(Subsystem->GetLeaderboardsInterface());
1326 Вызывает Leaderboards->TriggerOnLeaderboardFlushCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-556036"></a>

## FOnlineAsyncTaskSteamWriteAchievements::FOnlineAsyncTaskSteamWriteAchievements

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1345 · function

```
FOnlineAsyncTaskSteamWriteAchievements::FOnlineAsyncTaskSteamWriteAchievements()
```

AST · строки 1345–1349

```
1345 Инициализирует — : FOnlineAsyncTaskSteamStoreStats(), WriteObject(NULL)
1348 Пустое тело функции.
```

<a id="sym-556037"></a>

## FOnlineAsyncTaskSteamWriteAchievements::OperationStarted

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1352 · function

```
void FOnlineAsyncTaskSteamWriteAchievements::OperationStarted()
```

AST · строки 1352–1356

```
1354 Вызывает check(WriteObject.IsValid())
1355 Записывает в WriteObject->WriteState значение EOnlineAsyncTaskState::InProgress
```

<a id="sym-556038"></a>

## FOnlineAsyncTaskSteamWriteAchievements::OperationFailed

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1359 · function

```
void FOnlineAsyncTaskSteamWriteAchievements::OperationFailed()
```

AST · строки 1359–1363

```
1361 Вызывает check(WriteObject.IsValid())
1362 Записывает в WriteObject->WriteState значение EOnlineAsyncTaskState::Failed
```

<a id="sym-556039"></a>

## FOnlineAsyncTaskSteamWriteAchievements::OperationSucceeded

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1366 · function

```
void FOnlineAsyncTaskSteamWriteAchievements::OperationSucceeded()
```

AST · строки 1366–1370

```
1368 Вызывает check(WriteObject.IsValid())
1369 Записывает в WriteObject->WriteState значение EOnlineAsyncTaskState::Done
```

<a id="sym-556040"></a>

## FOnlineAsyncTaskSteamWriteAchievements::FOnlineAsyncTaskSteamWriteAchievements

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1373 · function

```
FOnlineAsyncTaskSteamWriteAchievements::FOnlineAsyncTaskSteamWriteAchievements(FOnlineSubsystemSteam * InSteamSubsystem,const FUniqueNetIdSteam & InUserId,FOnlineAchievementsWriteRef & InWriteObject,const FOnAchievementsWrittenDelegate & InOnWriteFinishedDelegate)
```

AST · строки 1373–1378

```
1374 Инициализирует — : FOnlineAsyncTaskSteamStoreStats(InSteamSubsystem, TEXT("Unused"), InUserId) , WriteObject(InWriteObject) , OnWriteFinishedDelegate(InOnWriteFinishedDelegate)
1377 Пустое тело функции.
```

<a id="sym-556041"></a>

## FOnlineAsyncTaskSteamWriteAchievements::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1383 · function

```
void FOnlineAsyncTaskSteamWriteAchievements::TriggerDelegates()
```

AST · строки 1383–1389

```
1385 Вызывает FOnlineAsyncTaskSteam::TriggerDelegates()
1387 Объявляет — FOnlineAchievementsSteamPtr Achievements = StaticCastSharedPtr<FOnlineAchievementsSteam>(Subsystem->GetAchievementsInterface());
1388 Вызывает Achievements->OnWriteAchievementsComplete(*UserId, bWasSuccessful, WriteObject, OnWriteFinishedDelegate)
```

<a id="sym-556042"></a>

## FOnlineLeaderboardsSteam::ReadLeaderboards

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1392 · function

```
bool FOnlineLeaderboardsSteam::ReadLeaderboards(const TArray<FUniqueNetIdRef> & Players,FOnlineLeaderboardReadRef & ReadObject)
```

AST · строки 1392–1417

```
1394 Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::InProgress
1397 Вызывает ReadObject->Rows.Empty()
1400 Вызывает FindLeaderboard(ReadObject->LeaderboardName)
1403 Объявляет — FOnlineAsyncTaskSteamRetrieveLeaderboardEntries* NewLeaderboardTask = new FOnlineAsyncTaskSteamRetrieveLeaderboardEntries(SteamSubsystem, Players, ReadObject);
1404 Вызывает SteamSubsystem->QueueAsyncTask(NewLeaderboardTask)
1407 Объявляет — int32 NumPlayers = Players.Num();
1408 Цикл — for (int32 UserIdx=0; UserIdx < NumPlayers; UserIdx++)
1410   Объявляет — bool bLastPlayer = (UserIdx == NumPlayers-1) ? true : false;
1411   Объявляет — const FUniqueNetIdSteam& UserId = FUniqueNetIdSteam::Cast(*Players[UserIdx]);
1412   Объявляет — FOnlineAsyncTaskSteamRetrieveStats* NewStatsTask = new FOnlineAsyncTaskSteamRetrieveStats(SteamSubsystem, UserId, ReadObject, bLastPlayer);
1413   Вызывает SteamSubsystem->QueueAsyncTask(NewStatsTask)
1416 Возвращает true
```

<a id="sym-556043"></a>

## FOnlineLeaderboardsSteam::ReadLeaderboardsAroundRank

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1419 · function

```
bool FOnlineLeaderboardsSteam::ReadLeaderboardsAroundRank(int32 Rank,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

AST · строки 1419–1433

```
1421 Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::InProgress
1424 Вызывает ReadObject->Rows.Empty()
1427 Вызывает FindLeaderboard(ReadObject->LeaderboardName)
1429 Объявляет — FOnlineAsyncTaskSteamRetrieveLeaderboardEntries* NewLeaderboardTask = new FOnlineAsyncTaskSteamRetrieveLeaderboardEntries(SteamSubsystem, Rank, Range, ReadObject);
1430 Вызывает SteamSubsystem->QueueAsyncTask(NewLeaderboardTask)
1432 Возвращает true
```

<a id="sym-556044"></a>

## FOnlineLeaderboardsSteam::ReadLeaderboardsAroundUser

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1434 · function

```
bool FOnlineLeaderboardsSteam::ReadLeaderboardsAroundUser(FUniqueNetIdRef Player,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

AST · строки 1434–1449

```
1436 Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::InProgress
1439 Вызывает ReadObject->Rows.Empty()
1442 Вызывает FindLeaderboard(ReadObject->LeaderboardName)
1444 Объявляет — FOnlineAsyncTaskSteamRetrieveLeaderboardEntries* NewLeaderboardTask = new FOnlineAsyncTaskSteamRetrieveLeaderboardEntries(SteamSubsystem, Player, Range, ReadObject);
1446 Вызывает SteamSubsystem->QueueAsyncTask(NewLeaderboardTask)
1448 Возвращает true
```

<a id="sym-556045"></a>

## FOnlineLeaderboardsSteam::ReadLeaderboardsForFriends

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1451 · function

```
bool FOnlineLeaderboardsSteam::ReadLeaderboardsForFriends(int32 LocalUserNum,FOnlineLeaderboardReadRef & ReadObject)
```

AST · строки 1451–1465

```
1453 Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::InProgress
1456 Вызывает ReadObject->Rows.Empty()
1459 Вызывает FindLeaderboard(ReadObject->LeaderboardName)
1461 Объявляет — FOnlineAsyncTaskSteamRetrieveLeaderboardEntries* NewLeaderboardTask = new FOnlineAsyncTaskSteamRetrieveLeaderboardEntries(SteamSubsystem, ReadObject);
1462 Вызывает SteamSubsystem->QueueAsyncTask(NewLeaderboardTask)
1464 Возвращает true
```

<a id="sym-556046"></a>

## FOnlineLeaderboardsSteam::QueryAchievementsInternal

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1467 · function

```
void FOnlineLeaderboardsSteam::QueryAchievementsInternal(const FUniqueNetIdSteam & UserId,const FOnQueryAchievementsCompleteDelegate & AchievementDelegate)
```

AST · строки 1467–1472

```
1469 Объявляет — FOnlineAsyncTaskSteamGetAchievements* NewStatsTask = new FOnlineAsyncTaskSteamGetAchievements(SteamSubsystem, UserId, AchievementDelegate);
1471 Вызывает SteamSubsystem->QueueAsyncTask(NewStatsTask)
```

<a id="sym-556047"></a>

## FOnlineLeaderboardsSteam::FreeStats

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1475 · function

```
void FOnlineLeaderboardsSteam::FreeStats(FOnlineLeaderboardRead & ReadObject)
```

AST · строки 1475–1478

```
1476 Пустое тело функции.
```

<a id="sym-556048"></a>

## FOnlineLeaderboardsSteam::WriteLeaderboards

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1480 · function

```
bool FOnlineLeaderboardsSteam::WriteLeaderboards(const FName & SessionName,const FUniqueNetId & Player,FOnlineLeaderboardWrite & WriteObject)
```

AST · строки 1480–1519

```
1482 Объявляет — bool bWasSuccessful = true;
1485 Объявляет — int32 NumLeaderboards = WriteObject.LeaderboardNames.Num();
1486 Цикл — for (int32 LeaderboardIdx = 0; LeaderboardIdx < NumLeaderboards; LeaderboardIdx++)
1489   Вызывает CreateLeaderboard(WriteObject.LeaderboardNames[LeaderboardIdx], WriteObject.SortMethod, WriteObject.DisplayFormat)
1493 Объявляет — FStatPropertyArray LeaderboardStats;
1494 Цикл — for (int32 LeaderboardIdx = 0; LeaderboardIdx < NumLeaderboards; LeaderboardIdx++)
1496   Цикл — for (FStatPropertyArray::TConstIterator It(WriteObject.Properties); It; ++It)
1498     Объявляет — const FVariantData& Stat = It.Value();
1499     Объявляет — const FString LeaderboardStatName = GetLeaderboardStatName(WriteObject.LeaderboardNames[LeaderboardIdx], It.Key());
1500     Вызывает LeaderboardStats.Add(LeaderboardStatName, Stat)
1504 Объявляет — const FUniqueNetIdSteam& UserId = FUniqueNetIdSteam::Cast(Player);
1505 Объявляет — FOnlineAsyncTaskSteamUpdateStats* NewUpdateStatsTask = new FOnlineAsyncTaskSteamUpdateStats(SteamSubsystem, UserId, LeaderboardStats);
1506 Вызывает SteamSubsystem->QueueAsyncTask(NewUpdateStatsTask)
1509 Цикл — for (int32 LeaderboardIdx = 0; LeaderboardIdx < NumLeaderboards; LeaderboardIdx++)
1511   Объявляет — bool bLastLeaderboard = (LeaderboardIdx == NumLeaderboards - 1) ? true : false;
1513   Объявляет — FOnlineAsyncTaskSteamUpdateLeaderboard* NewUpdateLeaderboardTask = new FOnlineAsyncTaskSteamUpdateLeaderboard(SteamSubsystem, WriteObject.LeaderboardNames[LeaderboardIdx], WriteObject.RatedStat, WriteObject.UpdateMethod, bLastLeaderboard);
1515   Вызывает SteamSubsystem->QueueAsyncTask(NewUpdateLeaderboardTask)
1518 Возвращает bWasSuccessful
```

<a id="sym-556049"></a>

## FOnlineLeaderboardsSteam::WriteAchievementsInternal

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1521 · function

```
void FOnlineLeaderboardsSteam::WriteAchievementsInternal(const FUniqueNetIdSteam & UserId,FOnlineAchievementsWriteRef & WriteObject,const FOnAchievementsWrittenDelegate & OnWriteFinishedDelegate)
```

AST · строки 1521–1525

```
1523 Объявляет — FOnlineAsyncTaskSteamWriteAchievements* NewTask = new FOnlineAsyncTaskSteamWriteAchievements(SteamSubsystem, UserId, WriteObject, OnWriteFinishedDelegate);
1524 Вызывает SteamSubsystem->QueueAsyncTask(NewTask)
```

<a id="sym-556050"></a>

## FOnlineLeaderboardsSteam::FlushLeaderboards

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1527 · function

```
bool FOnlineLeaderboardsSteam::FlushLeaderboards(const FName & SessionName)
```

AST · строки 1527–1533

```
1529 Объявляет — const FUniqueNetIdSteamRef UserId = FUniqueNetIdSteam::Create(SteamUser()->GetSteamID());
1530 Объявляет — FOnlineAsyncTaskSteamFlushLeaderboards* NewTask = new FOnlineAsyncTaskSteamFlushLeaderboards(SteamSubsystem, SessionName, *UserId);
1531 Вызывает SteamSubsystem->QueueAsyncTask(NewTask)
1532 Возвращает true
```

<a id="sym-556051"></a>

## FOnlineLeaderboardsSteam::WriteOnlinePlayerRatings

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1535 · function

```
bool FOnlineLeaderboardsSteam::WriteOnlinePlayerRatings(const FName & SessionName,int32 LeaderboardId,const TArray<FOnlinePlayerScore> & PlayerScores)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1535–1538

```
1537 Возвращает false
```

<a id="sym-556052"></a>

## FOnlineLeaderboardsSteam::GetLeaderboardMetadata

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1540 · function

```
FLeaderboardMetadataSteam * FOnlineLeaderboardsSteam::GetLeaderboardMetadata(const FString & LeaderboardName)
```

AST · строки 1540–1553

```
1542 Объявляет — FScopeLock ScopeLock(&LeaderboardMetadataLock);
1543 Цикл — for (int32 LeaderboardIdx = 0; LeaderboardIdx < Leaderboards.Num(); LeaderboardIdx++)
1545   Объявляет — const FLeaderboardMetadataSteam& Leaderboard = Leaderboards[LeaderboardIdx];
1546   Если (Leaderboard.LeaderboardName == LeaderboardName)
1548     Возвращает &Leaderboards[LeaderboardIdx]
1552 Возвращает NULL
```

<a id="sym-556053"></a>

## FOnlineLeaderboardsSteam::CreateLeaderboard

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1555 · function

```
void FOnlineLeaderboardsSteam::CreateLeaderboard(const FString & LeaderboardName,ELeaderboardSort::Type SortMethod,ELeaderboardFormat::Type DisplayFormat)
```

AST · строки 1555–1572

```
1557 Объявляет — FScopeLock ScopeLock(&LeaderboardMetadataLock);
1558 Объявляет — FLeaderboardMetadataSteam* LeaderboardMetadata = GetLeaderboardMetadata(LeaderboardName);
1561 Объявляет — bool bPrevAttemptFailed = (LeaderboardMetadata != NULL && LeaderboardMetadata->LeaderboardHandle == -1 && (LeaderboardMetadata->AsyncState == EOnlineAsyncTaskState::Done || LeaderboardMetadata->AsyncState == EOnlineAsyncTaskState::Failed));
1565 Если (LeaderboardMetadata == NULL || bPrevAttemptFailed)
1567   Объявляет — FLeaderboardMetadataSteam* NewLeaderboard = new (Leaderboards) FLeaderboardMetadataSteam(LeaderboardName, SortMethod, DisplayFormat);
1568   Записывает в NewLeaderboard->AsyncState значение EOnlineAsyncTaskState::InProgress
1569   Вызывает SteamSubsystem->QueueAsyncTask(new FOnlineAsyncTaskSteamRetrieveLeaderboard(SteamSubsystem, LeaderboardName, SortMethod, DisplayFormat))
```

<a id="sym-556054"></a>

## FOnlineLeaderboardsSteam::FindLeaderboard

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 1574 · function

```
void FOnlineLeaderboardsSteam::FindLeaderboard(const FString & LeaderboardName)
```

AST · строки 1574–1592

```
1576 Объявляет — FScopeLock ScopeLock(&LeaderboardMetadataLock);
1577 Объявляет — FLeaderboardMetadataSteam* LeaderboardMetadata = GetLeaderboardMetadata(LeaderboardName);
1580 Объявляет — bool bPrevAttemptFailed = (LeaderboardMetadata != NULL && LeaderboardMetadata->LeaderboardHandle == -1 && (LeaderboardMetadata->AsyncState == EOnlineAsyncTaskState::Done || LeaderboardMetadata->AsyncState == EOnlineAsyncTaskState::Failed));
1584 Если (LeaderboardMetadata == NULL || bPrevAttemptFailed)
1587   Объявляет — FLeaderboardMetadataSteam* NewLeaderboard = new (Leaderboards) FLeaderboardMetadataSteam(LeaderboardName);
1588   Записывает в NewLeaderboard->AsyncState значение EOnlineAsyncTaskState::InProgress
1589   Вызывает SteamSubsystem->QueueAsyncTask(new FOnlineAsyncTaskSteamRetrieveLeaderboard(SteamSubsystem, LeaderboardName))
```

<a id="sym-556055"></a>

## FUserStatsStateSteam::FUserStatsStateSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.h, строка 20 · prototype

```
FUserStatsStateSteam::FUserStatsStateSteam()
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-556056"></a>

## FUserStatsStateSteam::FUserStatsStateSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.h, строка 28 · function

```
FUserStatsStateSteam::FUserStatsStateSteam(const FUniqueNetIdSteam & InUserId,EOnlineAsyncTaskState::Type InState)
```

AST · строки 28–32

```
28 Инициализирует — : UserId(InUserId.AsShared()), StatsState(InState)
31 Пустое тело функции.
```

<a id="sym-556057"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.h, строка 35 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSteamUserStatsStoreStatsFinished,EOnlineAsyncTaskState::Type)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSteamUserStatsStoreStatsFinished,EOnlineAsyncTaskState::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-556058"></a>

## FOnlineLeaderboardsSteam::FOnlineLeaderboardsSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.h, строка 49 · function

```
FOnlineLeaderboardsSteam::FOnlineLeaderboardsSteam()
```

AST · строки 49–52

```
49 Инициализирует — : SteamSubsystem(NULL)
51 Пустое тело функции.
```

<a id="sym-556059"></a>

## FOnlineLeaderboardsSteam::FOnlineLeaderboardsSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.h, строка 63 · function

```
FOnlineLeaderboardsSteam::FOnlineLeaderboardsSteam(FOnlineSubsystemSteam * InSteamSubsystem)
```

AST · строки 63–66

```
63 Инициализирует — : SteamSubsystem(InSteamSubsystem)
65 Пустое тело функции.
```

<a id="sym-556060"></a>

## FOnlineLeaderboardsSteam::GetLeaderboardMetadata

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.h, строка 75 · prototype

```
FLeaderboardMetadataSteam * FOnlineLeaderboardsSteam::GetLeaderboardMetadata(const FString & LeaderboardName)
```

[Разбор связанной реализации](symbols-0557.md#sym-556052)

Комментарий исходника

```
Get the leaderboard metadata for a given leaderboard
If the data doesn't exist, the game hasn't asked to Create or Find the leaderboard below

@param LeaderboardName name of leaderboard to get information for
@return leaderboard metadata if it exists, else NULL
```

<a id="sym-556061"></a>

## FOnlineLeaderboardsSteam::CreateLeaderboard

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.h, строка 84 · prototype

```
void FOnlineLeaderboardsSteam::CreateLeaderboard(const FString & LeaderboardName,ELeaderboardSort::Type SortMethod,ELeaderboardFormat::Type DisplayFormat)
```

[Разбор связанной реализации](symbols-0557.md#sym-556053)

Комментарий исходника

```
Start an async task to create a leaderboard with the Steam backend
If the leaderboard already exists, the leaderboard data will still be retrieved
@param LeaderboardName name of leaderboard to create
@param SortMethod method the leaderboard scores will be sorted, ignored if leaderboard exists
@param DisplayFormat type of data the leaderboard represents, ignored if leaderboard exists
```

<a id="sym-556062"></a>

## FOnlineLeaderboardsSteam::FindLeaderboard

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.h, строка 91 · prototype

```
void FOnlineLeaderboardsSteam::FindLeaderboard(const FString & LeaderboardName)
```

[Разбор связанной реализации](symbols-0557.md#sym-556054)

Комментарий исходника

```
Start an async task to find a leaderboard with the Steam backend
If the leaderboard doesn't exist, a warning will be generated
@param LeaderboardName name of leaderboard to create
```

<a id="sym-556063"></a>

## FOnlineLeaderboardsSteam::GetUserStatsState

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.h, строка 99 · prototype

```
EOnlineAsyncTaskState::Type FOnlineLeaderboardsSteam::GetUserStatsState(const FUniqueNetIdSteam & UserId)
```

Комментарий исходника

```
Get the received stats state for a given user (game thread only)

@param User user to check if stats have been received
@return State of the stats download for a given user, or NotStarted if user isn't found
```

<a id="sym-556064"></a>

## FOnlineLeaderboardsSteam::SetUserStatsState

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.h, строка 107 · prototype

```
void FOnlineLeaderboardsSteam::SetUserStatsState(const FUniqueNetIdSteam & UserId,EOnlineAsyncTaskState::Type NewState)
```

Комментарий исходника

```
Set the received stats state for a given user (game thread only)

@param User user to set state of stats received
@param NewState state of the stats download for a given user
```

<a id="sym-556065"></a>

## FOnlineLeaderboardsSteam::WriteAchievementsInternal

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.h, строка 115 · prototype

```
void FOnlineLeaderboardsSteam::WriteAchievementsInternal(const FUniqueNetIdSteam & UserId,FOnlineAchievementsWriteRef & WriteObject,const FOnAchievementsWrittenDelegate & OnWriteFinishedDelegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556049)

Комментарий исходника

```
Commits any changes in the online stats cache to the permanent storage (internal helper for FOnlineAchievementsSteam::WriteAchievements)

@param UserId user to set state of stats stored
@param WriteObject object to track the state of stats
```

<a id="sym-556066"></a>

## FOnlineLeaderboardsSteam::QueryAchievementsInternal

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.h, строка 123 · prototype

```
void FOnlineLeaderboardsSteam::QueryAchievementsInternal(const FUniqueNetIdSteam & UserId,const FOnQueryAchievementsCompleteDelegate & AchievementDelegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556046)

Комментарий исходника

```
Reads achievements for user (internal helper for FOnlineAchievementsSteam::QueryAchievements)

@param UserId user to set state of stats stored
@param bTriggerDescriptionsDelegatesInstead - async task will normally trigger OnAchievementsRead delegates, this bool tells it to trigger OnAchievementDescriptionsRead instead
```

<a id="sym-556067"></a>

## FOnlineLeaderboardsSteam::~FOnlineLeaderboardsSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.h, строка 127 · function

```
FOnlineLeaderboardsSteam::~FOnlineLeaderboardsSteam()
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-556068"></a>

## FOnlineLeaderboardsSteam::ReadLeaderboards

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.h, строка 130 · prototype

```
bool FOnlineLeaderboardsSteam::ReadLeaderboards(const TArray<FUniqueNetIdRef> & Players,FOnlineLeaderboardReadRef & ReadObject)
```

[Разбор связанной реализации](symbols-0557.md#sym-556042)

Комментарий исходника

```
IOnlineLeaderboards
```

<a id="sym-556069"></a>

## FOnlineLeaderboardsSteam::ReadLeaderboardsForFriends

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.h, строка 131 · prototype

```
bool FOnlineLeaderboardsSteam::ReadLeaderboardsForFriends(int32 LocalUserNum,FOnlineLeaderboardReadRef & ReadObject)
```

[Разбор связанной реализации](symbols-0557.md#sym-556045)

<a id="sym-556070"></a>

## FOnlineLeaderboardsSteam::ReadLeaderboardsAroundRank

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.h, строка 132 · prototype

```
bool FOnlineLeaderboardsSteam::ReadLeaderboardsAroundRank(int32 Rank,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

[Разбор связанной реализации](symbols-0557.md#sym-556043)

<a id="sym-556071"></a>

## FOnlineLeaderboardsSteam::ReadLeaderboardsAroundUser

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.h, строка 133 · prototype

```
bool FOnlineLeaderboardsSteam::ReadLeaderboardsAroundUser(FUniqueNetIdRef Player,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

[Разбор связанной реализации](symbols-0557.md#sym-556044)

<a id="sym-556072"></a>

## FOnlineLeaderboardsSteam::FreeStats

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.h, строка 134 · prototype

```
void FOnlineLeaderboardsSteam::FreeStats(FOnlineLeaderboardRead & ReadObject)
```

[Разбор связанной реализации](symbols-0557.md#sym-556047)

<a id="sym-556073"></a>

## FOnlineLeaderboardsSteam::WriteLeaderboards

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.h, строка 135 · prototype

```
bool FOnlineLeaderboardsSteam::WriteLeaderboards(const FName & SessionName,const FUniqueNetId & Player,FOnlineLeaderboardWrite & WriteObject)
```

[Разбор связанной реализации](symbols-0557.md#sym-556048)

<a id="sym-556074"></a>

## FOnlineLeaderboardsSteam::FlushLeaderboards

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.h, строка 136 · prototype

```
bool FOnlineLeaderboardsSteam::FlushLeaderboards(const FName & SessionName)
```

[Разбор связанной реализации](symbols-0557.md#sym-556050)

<a id="sym-556075"></a>

## FOnlineLeaderboardsSteam::WriteOnlinePlayerRatings

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.h, строка 137 · prototype

```
bool FOnlineLeaderboardsSteam::WriteOnlinePlayerRatings(const FName & SessionName,int32 LeaderboardId,const TArray<FOnlinePlayerScore> & PlayerScores)
```

[Разбор связанной реализации](symbols-0557.md#sym-556051)

<a id="sym-556076"></a>

## FOnlineUserPresenceSteam::Update

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePresenceInterfaceSteam.cpp, строка 21 · function

```
void FOnlineUserPresenceSteam::Update(const FUniqueNetIdSteam & FriendId)
```

AST · строки 21–106

```
23 Вызывает Reset()
24 Объявляет — ISteamFriends* SteamFriendPtr = SteamFriends();
25 Если (SteamFriendPtr == nullptr || SteamUtils() == nullptr)
27   Завершает вызов без значения
30 Объявляет — FriendGameInfo_t FriendInfo;
31 Записывает в bIsAFriend значение (SteamFriendPtr->GetFriendRelationship(FriendId) == k_EFriendRelationshipFriend)
32 Записывает в bIsOnline значение true
35 Выбор ветви — switch (SteamFriendPtr->GetFriendPersonaState(FriendId))
37   Ветка default
38   Ветка k_EPersonaStateOffline
39     Записывает в bIsOnline значение false
40     Записывает в Status.State значение EOnlinePresenceState::Offline
41     Выходит из ближайшего цикла или switch — break;
42   Ветка k_EPersonaStateBusy
43     Записывает в Status.State значение EOnlinePresenceState::DoNotDisturb
44     Выходит из ближайшего цикла или switch — break;
45   Ветка k_EPersonaStateAway
46     Записывает в Status.State значение EOnlinePresenceState::Away
47     Выходит из ближайшего цикла или switch — break;
48   Ветка k_EPersonaStateSnooze
49     Записывает в Status.State значение EOnlinePresenceState::ExtendedAway
50     Выходит из ближайшего цикла или switch — break;
51   Ветка k_EPersonaStateOnline
52   Ветка k_EPersonaStateLookingToTrade
53   Ветка k_EPersonaStateLookingToPlay
54     Записывает в Status.State значение EOnlinePresenceState::Online
55     Выходит из ближайшего цикла или switch — break;
59 Если (SteamFriendPtr->GetFriendGamePlayed(FriendId, &FriendInfo))
61   Записывает в bIsPlaying значение true
62   Записывает в SessionId значение FUniqueNetIdSteam::Create(FriendInfo.m_steamIDLobby)
63   Записывает в bIsPlayingThisGame значение (FriendInfo.m_gameID.AppID() == SteamUtils()->GetAppID())
65 Иначе
67   Записывает в bIsPlaying значение false
68   Записывает в SessionId значение nullptr
69   Записывает в bIsPlayingThisGame значение false
72 Записывает в bIsJoinable значение false
73 Записывает в bHasVoiceSupport значение false
76 Цикл — for (int32 RPIdx = 0; RPIdx < SteamFriendPtr->GetFriendRichPresenceKeyCount(FriendId); ++RPIdx)
78   Объявляет — FString Key = SteamFriendPtr->GetFriendRichPresenceKeyByIndex(FriendId, RPIdx);
79   Объявляет — FString Value = SteamFriendPtr->GetFriendRichPresence(FriendId, TCHAR_TO_UTF8(*Key));
82   Если (Key == DefaultSteamConnectionKey)
84     Записывает в bIsJoinable значение true
85     Переходит к следующей итерации — continue;
89   Если (Key == DefaultSteamPresenceKey)
91     Записывает в Status.StatusStr значение Value
92     Переходит к следующей итерации — continue;
96   Если (Key == "HasVoice" && Value == "true")
98     Записывает в bHasVoiceSupport значение true
99     Переходит к следующей итерации — continue;
102   Объявляет — FVariantData PropertyData;
103   Вызывает PropertyData.SetValue(Value)
104   Вызывает Status.Properties.Add(Key, PropertyData)
```

<a id="sym-556077"></a>

## FOnlinePresenceSteam::FOnlinePresenceSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePresenceInterfaceSteam.cpp, строка 109 · function

```
FOnlinePresenceSteam::FOnlinePresenceSteam(class FOnlineSubsystemSteam * InSubsystem)
```

AST · строки 109–114

```
109 Инициализирует — : SteamFriendsPtr(SteamFriends()), SteamSubsystem(InSubsystem)
113 Пустое тело функции.
```

<a id="sym-556078"></a>

## FOnlinePresenceSteam::FOnlinePresenceSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePresenceInterfaceSteam.cpp, строка 116 · function

```
FOnlinePresenceSteam::FOnlinePresenceSteam()
```

AST · строки 116–120

```
116 Инициализирует — : SteamFriendsPtr(nullptr), SteamSubsystem(nullptr)
119 Пустое тело функции.
```

<a id="sym-556079"></a>

## FOnlinePresenceSteam::SetPresence

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePresenceInterfaceSteam.cpp, строка 122 · function

```
void FOnlinePresenceSteam::SetPresence(const FUniqueNetId & User,const FOnlineUserPresenceStatus & Status,const FOnPresenceTaskCompleteDelegate & Delegate)
```

AST · строки 122–223

```
124 Если (SteamFriendsPtr == nullptr || SteamSubsystem == nullptr)
126   Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Steam friends is null, cannot set presence!"))
127   Вызывает Delegate.ExecuteIfBound(User, false)
128   Завершает вызов без значения
132 Вызывает SteamFriendsPtr->ClearRichPresence()
135 Если (Status.Properties.Num() > k_cchMaxRichPresenceKeys)
138   Вызывает UE_LOG_ONLINE_PRESENCE(Error, TEXT("Number of presence properties (%d) exceeds maximum keys allowed!"), Status.Properties.Num())
139   Вызывает Delegate.ExecuteIfBound(User, false)
140   Завершает вызов без значения
145 Объявляет — FString StatusString = Status.StatusStr;
146 Если (!StatusString.StartsWith(TEXT("#")))
148   Записывает в StatusString значение FString::Printf(TEXT("#%s"), *StatusString)
151 Если (!SteamFriendsPtr->SetRichPresence(TCHAR_TO_UTF8(*DefaultSteamPresenceKey), TCHAR_TO_UTF8(*StatusString)))
153   Если (Status.StatusStr.Len() >= k_cchMaxRichPresenceValueLength)
155     Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Cannot push rich presence status to steam, string is too long (%d)"), StatusString.Len())
157   Иначе
159     Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("An unknown error occurred when trying to push rich presence status to steam!"))
164 Объявляет — FOnlineSessionSteamPtr SessionInterface = StaticCastSharedPtr<FOnlineSessionSteam>(SteamSubsystem->GetSessionInterface());
165 Если (SessionInterface.IsValid())
167   Объявляет — FNamedOnlineSession* CurrentSession = SessionInterface->GetNamedSession(NAME_GameSession);
168   Если (CurrentSession != NULL && CurrentSession->SessionSettings.bAllowJoinViaPresence)
170     Объявляет — FString SteamConnectString = SessionInterface->GetSteamConnectionString(NAME_GameSession);
171     Если (!SteamConnectString.IsEmpty() && !SteamFriendsPtr->SetRichPresence(TCHAR_TO_UTF8(*DefaultSteamConnectionKey), TCHAR_TO_UTF8(*SteamConnectString)))
173       Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Could not push the connection information to Steam"))
177   Объявляет — bool bDisableSteamAdvancedPresence = false;
178   Вызывает GConfig->GetBool(TEXT("OnlineSubsystemSteam"), TEXT("DisableAdvancedPresence"), bDisableSteamAdvancedPresence, GEngineIni)
179   Если (CurrentSession != NULL && CurrentSession->SessionSettings.bUsesPresence && !bDisableSteamAdvancedPresence)
181     Объявляет — FString SteamPlayerGroupingKeyString = CurrentSession->GetSessionIdStr();
182     Если (!SteamPlayerGroupingKeyString.IsEmpty() && !SteamFriendsPtr->SetRichPresence(DefaultSteamPlayerGroupingKey, TCHAR_TO_UTF8(*SteamPlayerGroupingKeyString)))
184       Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Could not push the player grouping key information to Steam"))
187     Объявляет — FString SteamPlayerGroupSizeString = FString::FromInt(CurrentSession->RegisteredPlayers.Num());
188     Если (!SteamPlayerGroupSizeString.IsEmpty() && !SteamFriendsPtr->SetRichPresence(DefaultSteamPlayerGroupSizeKey, TCHAR_TO_UTF8(*SteamPlayerGroupSizeString)))
190       Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Could not push the player group size information to Steam"))
196 Цикл — for (FPresenceProperties::TConstIterator Itr(Status.Properties); Itr; ++Itr)
198   Объявляет — const FString& Key = Itr.Key();
199   Объявляет — const FString& Value = Itr.Value().ToString();
200   Если (!SteamFriendsPtr->SetRichPresence(TCHAR_TO_UTF8(*Key), TCHAR_TO_UTF8(*Value)))
202     Если (Key.Len() >= k_cchMaxRichPresenceKeyLength || Key.IsEmpty())
204       Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Steam presence key %s is either empty or over the max length of a key"), *Key)
206     Иначе
206       Если (Value.Len() >= k_cchMaxRichPresenceValueLength)
208         Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Steam presence value for key %s (%d) is over the max size allowed"), *Key, Value.Len())
210       Иначе
214         Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Could not push presence key %s to steam!"), *Key)
222 Вызывает QueryPresence(User, Delegate)
```

<a id="sym-556080"></a>

## FOnlinePresenceSteam::QueryPresence

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePresenceInterfaceSteam.cpp, строка 225 · function

```
void FOnlinePresenceSteam::QueryPresence(const FUniqueNetId & User,const FOnPresenceTaskCompleteDelegate & Delegate)
```

AST · строки 225–265

```
227 Если (SteamFriendsPtr == nullptr || SteamSubsystem == nullptr)
229   Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Steam friends is null, cannot fetch presence!"))
230   Вызывает Delegate.ExecuteIfBound(User, false)
231   Завершает вызов без значения
234 Объявляет — const FUniqueNetIdSteam& SteamId = FUniqueNetIdSteam::Cast(User);
235 Если (!SteamId.IsValid())
237   Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("User id %s is not valid, cannot query presence"), *SteamId.ToString())
238   Вызывает Delegate.ExecuteIfBound(User, false)
239   Завершает вызов без значения
242 Объявляет — TSharedRef<FOnlineUserPresenceSteam>* FoundEntry = CachedPresence.Find(SteamId.AsShared());
245 Если (FoundEntry == nullptr)
247   Объявляет — TSharedRef<FOnlineUserPresenceSteam> Presence(new FOnlineUserPresenceSteam());
248   Записывает в FoundEntry значение &CachedPresence.Add(SteamId.AsShared(), Presence)
253 Если (SteamFriendsPtr->GetFriendRelationship(SteamId) != k_EFriendRelationshipFriend && !SteamSubsystem->IsLocalPlayer(User))
256   Вызывает DelayedPresenceDelegates.Add(SteamId.AsShared(), MakeShared<const FOnPresenceTaskCompleteDelegate>(Delegate))
257   Вызывает SteamFriendsPtr->RequestFriendRichPresence(SteamId)
258   Завершает вызов без значения
263 Вызывает FoundEntry->Get().Update(SteamId)
264 Вызывает Delegate.ExecuteIfBound(User, true)
```

<a id="sym-556081"></a>

## FOnlinePresenceSteam::UpdatePresenceForUser

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePresenceInterfaceSteam.cpp, строка 267 · function

```
void FOnlinePresenceSteam::UpdatePresenceForUser(const FUniqueNetId & User)
```

AST · строки 267–307

```
270 Если (SteamFriendsPtr == nullptr || SteamSubsystem == nullptr || SteamSubsystem->IsLocalPlayer(User))
272   Завершает вызов без значения
275 Объявляет — const FUniqueNetIdSteam& SteamId = FUniqueNetIdSteam::Cast(User);
276 Объявляет — TSharedRef<FOnlineUserPresenceSteam>* FoundEntry = CachedPresence.Find(SteamId.AsShared());
281 Если (FoundEntry == nullptr)
283   Объявляет — TSharedRef<FOnlineUserPresenceSteam> Presence(new FOnlineUserPresenceSteam());
284   Записывает в FoundEntry значение &CachedPresence.Add(SteamId.AsShared(), Presence)
287 Вызывает FoundEntry->Get().Update(SteamId)
291 Объявляет — TSharedRef<const FOnPresenceTaskCompleteDelegate>* DelayedDelegate = DelayedPresenceDelegates.Find(SteamId.AsShared());
292 Если (DelayedDelegate != nullptr)
294   Вызывает DelayedDelegate->Get().ExecuteIfBound(User, true)
295   Вызывает DelayedPresenceDelegates.Remove(SteamId.AsShared())
297 Иначе
301   Объявляет — TArray<TSharedRef<FOnlineUserPresence> > PresenceArray;
302   Вызывает PresenceArray.Add(*FoundEntry)
304   Вызывает TriggerOnPresenceArrayUpdatedDelegates(User, PresenceArray)
305   Вызывает TriggerOnPresenceReceivedDelegates(User, *FoundEntry)
```

<a id="sym-556082"></a>

## FOnlinePresenceSteam::GetCachedPresence

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePresenceInterfaceSteam.cpp, строка 309 · function

```
EOnlineCachedResult::Type FOnlinePresenceSteam::GetCachedPresence(const FUniqueNetId & User,TSharedPtr<FOnlineUserPresence> & OutPresence)
```

AST · строки 309–319

```
311 Объявляет — TSharedRef<FOnlineUserPresenceSteam>* Found = CachedPresence.Find(User.AsShared());
312 Если (Found == nullptr)
314   Возвращает EOnlineCachedResult::NotFound
317 Записывает в OutPresence значение Found->ToSharedPtr()
318 Возвращает EOnlineCachedResult::Success
```

<a id="sym-556083"></a>

## FOnlinePresenceSteam::GetCachedPresenceForApp

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePresenceInterfaceSteam.cpp, строка 321 · function

```
EOnlineCachedResult::Type FOnlinePresenceSteam::GetCachedPresenceForApp(const FUniqueNetId & LocalUserId,const FUniqueNetId & User,const FString & AppId,TSharedPtr<FOnlineUserPresence> & OutPresence)
```

AST · строки 321–330

```
324 Если (SteamUtils() != nullptr && SteamUtils()->GetAppID() == FCString::Atoi(*AppId))
326   Возвращает GetCachedPresence(User, OutPresence)
329 Возвращает EOnlineCachedResult::NotFound
```

<a id="sym-556084"></a>

## FOnlineUserPresenceSteam::FOnlineUserPresenceSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePresenceInterfaceSteam.h, строка 15 · function

```
FOnlineUserPresenceSteam::FOnlineUserPresenceSteam()
```

AST · строки 15–19

```
17 Вызывает Reset()
18 Записывает в bIsAFriend значение false
```

<a id="sym-556085"></a>

## FOnlineUserPresenceSteam::Update

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePresenceInterfaceSteam.h, строка 21 · prototype

```
void FOnlineUserPresenceSteam::Update(const FUniqueNetIdSteam & FriendId)
```

[Разбор связанной реализации](symbols-0557.md#sym-556076)

<a id="sym-556086"></a>

## FOnlinePresenceSteam::FOnlinePresenceSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePresenceInterfaceSteam.h, строка 34 · prototype

```
FOnlinePresenceSteam::FOnlinePresenceSteam()
```

[Разбор связанной реализации](symbols-0557.md#sym-556078)

Комментарий исходника

```
Hide the default constructor
```

<a id="sym-556087"></a>

## FOnlinePresenceSteam::UpdatePresenceForUser

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePresenceInterfaceSteam.h, строка 46 · prototype

```
void FOnlinePresenceSteam::UpdatePresenceForUser(const FUniqueNetId & User)
```

[Разбор связанной реализации](symbols-0557.md#sym-556081)

Комментарий исходника

```
Called from Steam callback events
```

<a id="sym-556088"></a>

## FOnlinePresenceSteam::SetPresence

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePresenceInterfaceSteam.h, строка 51 · prototype

```
void FOnlinePresenceSteam::SetPresence(const FUniqueNetId & User,const FOnlineUserPresenceStatus & Status,const FOnPresenceTaskCompleteDelegate & Delegate=FOnPresenceTaskCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0557.md#sym-556079)

Комментарий исходника

```
~ Begin IOnlinePresence Interface
```

<a id="sym-556089"></a>

## FOnlinePresenceSteam::QueryPresence

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePresenceInterfaceSteam.h, строка 52 · prototype

```
void FOnlinePresenceSteam::QueryPresence(const FUniqueNetId & User,const FOnPresenceTaskCompleteDelegate & Delegate=FOnPresenceTaskCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0557.md#sym-556080)

<a id="sym-556090"></a>

## FOnlinePresenceSteam::GetCachedPresence

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePresenceInterfaceSteam.h, строка 53 · prototype

```
EOnlineCachedResult::Type FOnlinePresenceSteam::GetCachedPresence(const FUniqueNetId & User,TSharedPtr<FOnlineUserPresence> & OutPresence)
```

[Разбор связанной реализации](symbols-0557.md#sym-556082)

<a id="sym-556091"></a>

## FOnlinePresenceSteam::GetCachedPresenceForApp

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePresenceInterfaceSteam.h, строка 54 · prototype

```
EOnlineCachedResult::Type FOnlinePresenceSteam::GetCachedPresenceForApp(const FUniqueNetId & LocalUserId,const FUniqueNetId & User,const FString & AppId,TSharedPtr<FOnlineUserPresence> & OutPresence)
```

[Разбор связанной реализации](symbols-0557.md#sym-556083)

<a id="sym-556092"></a>

## FOnlinePresenceSteam::~FOnlinePresenceSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePresenceInterfaceSteam.h, строка 57 · function

```
FOnlinePresenceSteam::~FOnlinePresenceSteam()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-556093"></a>

## FOnlinePurchaseSteam::FOnlinePurchaseSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePurchaseInterfaceSteam.cpp, строка 11 · function

```
FOnlinePurchaseSteam::FOnlinePurchaseSteam(FOnlineSubsystemSteam * InSteamSubsystem)
```

AST · строки 11–21

```
12 Инициализирует — : SteamSubsystem(InSteamSubsystem)
15 Ветка препроцессора — #if USE_STEAM_DEBUG_PURCHASING_LINK
16   Объявляет — TSharedRef<FSteamPurchasingServerLinkDebug> DebugLink = MakeShared<FSteamPurchasingServerLinkDebug>();
17   Вызывает RegisterServerLink(DebugLink)
18   Вызывает DebugLink->OffersUpdatedDelegate.ExecuteIfBound(DebugLink->ConfigCategories, DebugLink->ConfigMtxns)
```

<a id="sym-556094"></a>

## FOnlinePurchaseSteam::~FOnlinePurchaseSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePurchaseInterfaceSteam.cpp, строка 23 · function

```
FOnlinePurchaseSteam::~FOnlinePurchaseSteam()
```

AST · строки 23–26

```
24 Пустое тело функции.
```

<a id="sym-556095"></a>

## FOnlinePurchaseSteam::IsAllowedToPurchase

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePurchaseInterfaceSteam.cpp, строка 28 · function

```
bool FOnlinePurchaseSteam::IsAllowedToPurchase(const FUniqueNetId & UserId)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–31

```
30 Возвращает true
```

<a id="sym-556096"></a>

## FOnlinePurchaseSteam::IsAllowedToPurchase

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePurchaseInterfaceSteam.cpp, строка 33 · function

```
bool FOnlinePurchaseSteam::IsAllowedToPurchase(const FUniqueNetId & UserId,FOnlineError & Error)
```

AST · строки 33–37

```
35 Записывает в Error значение FOnlineError(EOnlineErrorResult::Success)
36 Возвращает true
```

<a id="sym-556097"></a>

## FOnlinePurchaseSteam::Checkout

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePurchaseInterfaceSteam.cpp, строка 39 · function

```
void FOnlinePurchaseSteam::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseCheckoutComplete & Delegate)
```

AST · строки 39–64

```
41 Если (!ServerLink.IsValid())
43   Вызывает SteamSubsystem->ExecuteNextTick([Delegate]() { UE_LOG_ONLINE_PURCHASE(Error, TEXT("Could not checkout: Steam Server Link is invalid")); const TSharedRef<FPurchaseReceipt> PurchaseReceipt = MakeShared<FPurchaseReceipt>(); PurchaseReceipt->TransactionState = EPurchaseTransactionState::Failed; Delegate.ExecuteIfBound(FOnlineError(EOnlineErrorResult::Unknown), PurchaseReceipt); })
51   Завершает вызов без значения
54 Объявляет — TArray<FSteamPurchaseDef> Mtxns;
55 Перебор — for(const FPurchaseCheckoutRequest::FPurchaseOfferEntry& PurchaseOffer : CheckoutRequest.PurchaseOffers)
57   Объявляет — FSteamPurchaseDef& PurchaseDef = Mtxns.Emplace_GetRef();
58   Записывает в PurchaseDef.Quantity значение PurchaseOffer.Quantity
59   Вызывает PurchaseDef.Mtxn->DynamicFields.Add(DYNAMIC_FIELD_ITEM_NAMESPACE, PurchaseOffer.OfferNamespace)
60   Записывает в PurchaseDef.Mtxn->OfferId значение PurchaseOffer.OfferId
63 Вызывает ServerLink->InitiateTransaction(UserId, Mtxns, Delegate)
```

<a id="sym-556098"></a>

## FOnlinePurchaseSteam::Checkout::__anonb8d4368d0102

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePurchaseInterfaceSteam.cpp, строка 43 · function

```
FOnlinePurchaseSteam::Checkout::__anonb8d4368d0102()
```

Лямбда AST · строки 43–50

```
43 Захват лямбды — [Delegate]
44 Вызывает UE_LOG_ONLINE_PURCHASE(Error, TEXT("Could not checkout: Steam Server Link is invalid"))
46 Объявляет — const TSharedRef<FPurchaseReceipt> PurchaseReceipt = MakeShared<FPurchaseReceipt>();
47 Записывает в PurchaseReceipt->TransactionState значение EPurchaseTransactionState::Failed
49 Вызывает Delegate.ExecuteIfBound(FOnlineError(EOnlineErrorResult::Unknown), PurchaseReceipt)
```

<a id="sym-556099"></a>

## FOnlinePurchaseSteam::Checkout

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePurchaseInterfaceSteam.cpp, строка 66 · function

```
void FOnlinePurchaseSteam::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseReceiptlessCheckoutComplete & Delegate)
```

AST · строки 66–72

```
68 Вызывает Checkout(UserId, CheckoutRequest, FOnPurchaseCheckoutComplete::CreateLambda([this, &Delegate](const FOnlineError& Result, const TSharedRef<FPurchaseReceipt>& Receipt) { Delegate.ExecuteIfBound(Result); }))
```

<a id="sym-556100"></a>

## FOnlinePurchaseSteam::Checkout::__anonb8d4368d0202

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePurchaseInterfaceSteam.cpp, строка 69 · function

```
FOnlinePurchaseSteam::Checkout::__anonb8d4368d0202(const FOnlineError& Result, const TSharedRef<FPurchaseReceipt>& Receipt)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [this, &Delegate]
70 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-556101"></a>

## FOnlinePurchaseSteam::FinalizePurchase

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePurchaseInterfaceSteam.cpp, строка 74 · function

```
void FOnlinePurchaseSteam::FinalizePurchase(const FUniqueNetId & UserId,const FString & ReceiptId)
```

Передаёт управление ServerLink->FinalizePurchase с аргументами UserId, ReceiptId. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает ServerLink->FinalizePurchase(UserId, ReceiptId)
```

<a id="sym-556102"></a>

## FOnlinePurchaseSteam::RedeemCode

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePurchaseInterfaceSteam.cpp, строка 79 · function

```
void FOnlinePurchaseSteam::RedeemCode(const FUniqueNetId & UserId,const FRedeemCodeRequest & RedeemCodeRequest,const FOnPurchaseRedeemCodeComplete & Delegate)
```

AST · строки 79–84

```
81 Вызывает SteamSubsystem->ExecuteNextTick([Delegate]() { Delegate.ExecuteIfBound(FOnlineError(EOnlineErrorResult::Unknown), MakeShared<FPurchaseReceipt>()); })
```

<a id="sym-556103"></a>

## FOnlinePurchaseSteam::RedeemCode::__anonb8d4368d0302

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePurchaseInterfaceSteam.cpp, строка 81 · function

```
FOnlinePurchaseSteam::RedeemCode::__anonb8d4368d0302()
```

Лямбда AST · строки 81–83

```
81 Захват лямбды — [Delegate]
82 Вызывает Delegate.ExecuteIfBound(FOnlineError(EOnlineErrorResult::Unknown), MakeShared<FPurchaseReceipt>())
```

<a id="sym-556104"></a>

## FOnlinePurchaseSteam::QueryReceipts

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePurchaseInterfaceSteam.cpp, строка 86 · function

```
void FOnlinePurchaseSteam::QueryReceipts(const FUniqueNetId & UserId,bool bRestoreReceipts,const FOnQueryReceiptsComplete & Delegate)
```

AST · строки 86–100

```
88 Вызывает CachedDLC.Empty()
89 Объявляет — int32 DLCCount = SteamApps()->GetDLCCount();
90 Цикл — for (int i = 0; i < DLCCount; ++i)
91   Объявляет — AppId_t OutAppId;
92   Объявляет — bool OutbAvailable;
93   Объявляет — char OutName[128];
94   Объявляет — bool bSuccess = SteamApps()->BGetDLCDataByIndex(i, &OutAppId, &OutbAvailable, OutName, 128);
95   Если (bSuccess)
96     Объявляет — FPurchaseReceipt& DLCRef = CachedDLC.Emplace_GetRef();
97     Вызывает DLCRef.AddReceiptOffer(FOfferNamespace(), ANSI_TO_TCHAR(OutName), 1)
```

<a id="sym-556105"></a>

## FOnlinePurchaseSteam::GetReceipts

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePurchaseInterfaceSteam.cpp, строка 102 · function

```
void FOnlinePurchaseSteam::GetReceipts(const FUniqueNetId & UserId,TArray<FPurchaseReceipt> & OutReceipts) const
```

AST · строки 102–109

```
104 Вызывает OutReceipts.Empty()
105 Перебор — for(const FPurchaseReceipt& Receipt : CachedDLC)
107   Вызывает OutReceipts.Add(Receipt)
```

<a id="sym-556106"></a>

## FOnlinePurchaseSteam::FinalizeReceiptValidationInfo

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePurchaseInterfaceSteam.cpp, строка 111 · function

```
void FOnlinePurchaseSteam::FinalizeReceiptValidationInfo(const FUniqueNetId & UserId,FString & InReceiptValidationInfo,const FOnFinalizeReceiptValidationInfoComplete & Delegate)
```

Передаёт управление ServerLink->FinalizeReceiptValidationInfo с аргументами UserId, InReceiptValidationInfo, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает ServerLink->FinalizeReceiptValidationInfo(UserId, InReceiptValidationInfo, Delegate)
```

<a id="sym-556107"></a>

## FOnlinePurchaseSteam::RegisterServerLink

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePurchaseInterfaceSteam.cpp, строка 116 · function

```
void FOnlinePurchaseSteam::RegisterServerLink(TSharedRef<ISteamPurchasingServerLink> InServerLink)
```

AST · строки 116–123

```
118 Если (ensure(!ServerLink.IsValid()))
120   Записывает в ServerLink значение InServerLink
121   Вызывает ServerLink->OffersUpdatedDelegate.BindRaw(this, &FOnlinePurchaseSteam::OnServerLinkOffersUpdated)
```

<a id="sym-556108"></a>

## FOnlinePurchaseSteam::OnServerLinkOffersUpdated

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePurchaseInterfaceSteam.cpp, строка 125 · function

```
void FOnlinePurchaseSteam::OnServerLinkOffersUpdated(TArray<FString> Categories,TArray<FOnlineStoreOfferRef> Mtxns)
```

AST · строки 125–129

```
127 Записывает в CachedCategories значение Categories
128 Записывает в CachedMtxns значение Mtxns
```

<a id="sym-556109"></a>

## FOnlinePurchaseSteam::GetStoreCategories

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePurchaseInterfaceSteam.cpp, строка 132 · function

```
void FOnlinePurchaseSteam::GetStoreCategories(TArray<FOnlineStoreCategory> & OutCategories) const
```

AST · строки 132–141

```
134 Вызывает OutCategories.Empty()
135 Цикл — for(int i = 0; i < CachedCategories.Num(); i++)
137   Объявляет — FOnlineStoreCategory& NewCategory = OutCategories.Emplace_GetRef();
138   Записывает в NewCategory.Id значение FString::Printf(TEXT("%d"), i)
139   Записывает в NewCategory.Description значение FText::FromString(CachedCategories[i])
```

<a id="sym-556110"></a>

## FOnlinePurchaseSteam::GetStoreOffers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePurchaseInterfaceSteam.cpp, строка 143 · function

```
void FOnlinePurchaseSteam::GetStoreOffers(TArray<FOnlineStoreOfferRef> & OutOffers) const
```

AST · строки 143–150

```
145 Вызывает OutOffers.Empty()
146 Перебор — for(const FOnlineStoreOfferRef& CachedMtxn : CachedMtxns)
148   Вызывает OutOffers.Add(CachedMtxn)
```

<a id="sym-556111"></a>

## FOnlinePurchaseSteam::GetStoreOffer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePurchaseInterfaceSteam.cpp, строка 152 · function

```
TSharedPtr<FOnlineStoreOffer> FOnlinePurchaseSteam::GetStoreOffer(const FUniqueOfferId & OfferId) const
```

AST · строки 152–162

```
154 Перебор — for (const FOnlineStoreOfferRef& CachedMtxn : CachedMtxns)
156   Если (CachedMtxn->OfferId.Equals(OfferId))
158     Возвращает CachedMtxn
161 Возвращает nullptr
```

<a id="sym-556112"></a>

## FSteamPurchasingServerLinkDebug::FSteamPurchasingServerLinkDebug

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePurchaseInterfaceSteam.cpp, строка 166 · function

```
FSteamPurchasingServerLinkDebug::FSteamPurchasingServerLinkDebug()
```

AST · строки 166–192

```
168 Объявляет — TArray<FString> ConfigMtxnStrings;
169 Если (GConfig->GetArray(TEXT("OnlineSubsystemSteam"), TEXT("StaticMicrotransactions"), ConfigMtxnStrings, GEngineIni))
171   Перебор — for(const FString& Mtxn : ConfigMtxnStrings)
173     Объявляет — FString ItemId, ItemNamespace, ItemDescription, ItemCost, ItemTitle, ItemCategory;
175     Вызывает FParse::Value(*Mtxn, TEXT("Id="), ItemId)
176     Вызывает FParse::Value(*Mtxn, TEXT("Namespace="), ItemNamespace)
177     Вызывает FParse::Value(*Mtxn, TEXT("Title="), ItemTitle)
178     Вызывает FParse::Value(*Mtxn, TEXT("Description="), ItemDescription)
179     Вызывает FParse::Value(*Mtxn, TEXT("Cost="), ItemCost)
180     Вызывает FParse::Value(*Mtxn, TEXT("Category="), ItemCategory)
182     Объявляет — FOnlineStoreOfferRef& NewMtxn = ConfigMtxns.Add_GetRef(MakeShared<FOnlineStoreOffer>());
183     Записывает в NewMtxn->Description значение FText::FromString(ItemDescription)
184     Записывает в NewMtxn->Title значение FText::FromString(ItemTitle)
185     Записывает в NewMtxn->OfferId значение ItemId
186     Вызывает NewMtxn->DynamicFields.Add(DYNAMIC_FIELD_ITEM_NAMESPACE, ItemNamespace)
187     Вызывает NewMtxn->DynamicFields.Add(DYNAMIC_FIELD_ITEM_CATEGORY, ItemCategory)
188     Записывает в NewMtxn->RegularPriceText значение FText::FromString(ItemCost)
191 Вызывает GConfig->GetArray(TEXT("OnlineSubsystemSteam"), TEXT("StaticMicrotransactionCategories"), ConfigCategories, GEngineIni)
```

<a id="sym-556113"></a>

## FSteamPurchasingServerLinkDebug::InitiateTransaction

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlinePurchaseInterfaceSteam.cpp, строка 194 · function

```
void FSteamPurchasingServerLinkDebug::InitiateTransaction(const FUniqueNetId & UserId,TArray<FSteamPurchaseDef> Mtxns,const FOnPurchaseCheckoutComplete & Delegate)
```

AST · строки 194–209

```
196 Объявляет — TSharedRef<FPurchaseReceipt> Receipt = MakeShared<FPurchaseReceipt>();
198 Перебор — for(const FSteamPurchaseDef& PurchaseDef : Mtxns)
200   Объявляет — FString Namespace;
201   Если (PurchaseDef.Mtxn->DynamicFields.Contains(DYNAMIC_FIELD_ITEM_NAMESPACE))
203     Записывает в Namespace значение PurchaseDef.Mtxn->DynamicFields.FindChecked(DYNAMIC_FIELD_ITEM_NAMESPACE)
205   Вызывает Receipt->AddReceiptOffer(Namespace, PurchaseDef.Mtxn->OfferId, PurchaseDef.Quantity)
208 Вызывает Delegate.ExecuteIfBound(FOnlineError::Success(), Receipt)
```

<a id="sym-556114"></a>

## ToSteamLobbyCompareOp

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 18 · function

```
ELobbyComparison ToSteamLobbyCompareOp(EOnlineComparisonOp::Type InComparisonOp)
```

AST · строки 18–37

```
20 Выбор ветви — switch (InComparisonOp)
22   Ветка EOnlineComparisonOp::NotEquals
23     Возвращает k_ELobbyComparisonNotEqual
24   Ветка EOnlineComparisonOp::GreaterThan
25     Возвращает k_ELobbyComparisonGreaterThan
26   Ветка EOnlineComparisonOp::GreaterThanEquals
27     Возвращает k_ELobbyComparisonEqualToOrGreaterThan
28   Ветка EOnlineComparisonOp::LessThan
29     Возвращает k_ELobbyComparisonLessThan
30   Ветка EOnlineComparisonOp::LessThanEquals
31     Возвращает k_ELobbyComparisonEqualToOrLessThan
32   Ветка EOnlineComparisonOp::Near
33   Ветка EOnlineComparisonOp::Equals
34   Ветка default
35     Возвращает k_ELobbyComparisonEqual
```

<a id="sym-556115"></a>

## FromSteamLobbyCompareOp

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 43 · function

```
EOnlineComparisonOp::Type FromSteamLobbyCompareOp(ELobbyComparison InComparisonOp)
```

AST · строки 43–61

```
45 Выбор ветви — switch (InComparisonOp)
47   Ветка k_ELobbyComparisonNotEqual
48     Возвращает EOnlineComparisonOp::NotEquals
49   Ветка k_ELobbyComparisonGreaterThan
50     Возвращает EOnlineComparisonOp::GreaterThan
51   Ветка k_ELobbyComparisonEqualToOrGreaterThan
52     Возвращает EOnlineComparisonOp::GreaterThanEquals
53   Ветка k_ELobbyComparisonLessThan
54     Возвращает EOnlineComparisonOp::LessThan
55   Ветка k_ELobbyComparisonEqualToOrLessThan
56     Возвращает EOnlineComparisonOp::LessThanEquals
57   Ветка k_ELobbyComparisonEqual
58   Ветка default
59     Возвращает EOnlineComparisonOp::Equals
```

<a id="sym-556116"></a>

## BuildLobbyType

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 70 · function

```
ELobbyType BuildLobbyType(FOnlineSessionSettings * SessionSettings)
```

AST · строки 70–96

```
72 Если (!SessionSettings->bIsLANMatch)
74   Если (SessionSettings->bShouldAdvertise)
76     Если (SessionSettings->bAllowJoinViaPresenceFriendsOnly)
79       Возвращает k_ELobbyTypeFriendsOnly
81     Иначе
81       Если (SessionSettings->bAllowInvites && !SessionSettings->bAllowJoinViaPresence)
84         Возвращает k_ELobbyTypePrivate
86       Иначе
89         Возвращает k_ELobbyTypePublic
95 Возвращает k_ELobbyTypePrivate
```

<a id="sym-556117"></a>

## GetLobbyKeyValuePairsFromSessionSettings

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 104 · function

```
void GetLobbyKeyValuePairsFromSessionSettings(const FOnlineSessionSettings & SessionSettings,FSteamSessionKeyValuePairs & KeyValuePairs)
```

AST · строки 104–150

```
106 Объявляет — int32 BitShift = 0;
107 Объявляет — int32 SessionFlags = 0;
108 Обновляет SessionFlags операцией |= с (SessionSettings.bShouldAdvertise ? 1 : 0) << BitShift++
109 Обновляет SessionFlags операцией |= с (SessionSettings.bAllowJoinInProgress ? 1 : 0) << BitShift++
110 Обновляет SessionFlags операцией |= с (SessionSettings.bIsLANMatch ? 1 : 0) << BitShift++
111 Обновляет SessionFlags операцией |= с (SessionSettings.bIsDedicated ? 1 : 0) << BitShift++
112 Обновляет SessionFlags операцией |= с (SessionSettings.bUsesStats ? 1 : 0) << BitShift++
113 Обновляет SessionFlags операцией |= с (SessionSettings.bAllowInvites ? 1 : 0) << BitShift++
114 Обновляет SessionFlags операцией |= с (SessionSettings.bUsesPresence ? 1 : 0) << BitShift++
115 Обновляет SessionFlags операцией |= с (SessionSettings.bUseLobbiesIfAvailable ? 1 : 0) << BitShift++
116 Обновляет SessionFlags операцией |= с (SessionSettings.bAllowJoinViaPresence ? 1 : 0) << BitShift++
117 Обновляет SessionFlags операцией |= с (SessionSettings.bAllowJoinViaPresenceFriendsOnly ? 1 : 0) << BitShift++
118 Обновляет SessionFlags операцией |= с (SessionSettings.bAntiCheatProtected ? 1 : 0) << BitShift++
120 Вызывает KeyValuePairs.Add(STEAMKEY_NUMPUBLICCONNECTIONS, FString::FromInt(SessionSettings.NumPublicConnections))
121 Вызывает KeyValuePairs.Add(STEAMKEY_NUMPRIVATECONNECTIONS, FString::FromInt(SessionSettings.NumPrivateConnections))
122 Вызывает KeyValuePairs.Add(STEAMKEY_SESSIONFLAGS, FString::FromInt(SessionFlags))
123 Вызывает KeyValuePairs.Add(STEAMKEY_BUILDUNIQUEID, FString::FromInt(SessionSettings.BuildUniqueId))
125 Объявляет — FString KeyStr;
126 Цикл — for (FSessionSettings::TConstIterator It(SessionSettings.Settings); It; ++It)
128   Объявляет — FName Key = It.Key();
129   Объявляет — const FOnlineSessionSetting& Setting = It.Value();
130   Если (Setting.AdvertisementType >= EOnlineDataAdvertisementType::ViaOnlineService)
132     Если (SessionKeyToSteamKey(Key, Setting.Data, KeyStr))
134       Объявляет — FString SettingStr = Setting.Data.ToString();
135       Если (!SettingStr.IsEmpty())
137         Вызывает KeyValuePairs.Add(KeyStr, SettingStr)
139       Иначе
141         Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Empty session setting %s %s of type %s"), *Key.ToString(), *Setting.ToString(), EOnlineKeyValuePairDataType::ToString(Setting.Data.GetType()))
144     Иначе
146       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unsupported session setting %s %s of type %s"), *Key.ToString(), *Setting.ToString(), EOnlineKeyValuePairDataType::ToString(Setting.Data.GetType()))
```

<a id="sym-556118"></a>

## GetLobbyKeyValuePairsFromSessionInfo

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 158 · function

```
void GetLobbyKeyValuePairsFromSessionInfo(const FOnlineSessionInfoSteam & SessionInfo,FSteamSessionKeyValuePairs & KeyValuePairs)
```

AST · строки 158–177

```
161 Если (SessionInfo.HostAddr.IsValid())
163   Объявляет — uint32 HostAddr;
164   Вызывает SessionInfo.HostAddr->GetIp(HostAddr)
165   Вызывает KeyValuePairs.Add(STEAMKEY_HOSTIP, FString::FromInt(HostAddr))
166   Вызывает KeyValuePairs.Add(STEAMKEY_HOSTPORT, FString::FromInt(SessionInfo.HostAddr->GetPort()))
170 Вызывает KeyValuePairs.Add(STEAMKEY_CONNECTIONMETHOD, FString::Printf(TEXT("%s"), *LexToString(FSteamConnectionMethod::P2P)))
172 Если (SessionInfo.SteamP2PAddr.IsValid())
174   Вызывает KeyValuePairs.Add(STEAMKEY_P2PADDR, SessionInfo.SteamP2PAddr->ToString(false))
175   Вызывает KeyValuePairs.Add(STEAMKEY_P2PPORT, FString::FromInt(SessionInfo.SteamP2PAddr->GetPort()))
```

<a id="sym-556119"></a>

## GetLobbyKeyValuePairsFromSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 185 · function

```
void GetLobbyKeyValuePairsFromSession(const FOnlineSession * Session,FSteamSessionKeyValuePairs & KeyValuePairs)
```

AST · строки 185–215

```
187 Объявляет — FUniqueNetIdSteamPtr SteamId = StaticCastSharedPtr<const FUniqueNetIdSteam>(Session->OwningUserId);
188 Если (SteamId.IsValid())
190   Вызывает KeyValuePairs.Add(STEAMKEY_OWNINGUSERID, SteamId->ToString())
192 Вызывает KeyValuePairs.Add(STEAMKEY_OWNINGUSERNAME, Session->OwningUserName)
193 Вызывает KeyValuePairs.Add(STEAMKEY_NUMOPENPRIVATECONNECTIONS, FString::FromInt(Session->NumOpenPrivateConnections))
194 Вызывает KeyValuePairs.Add(STEAMKEY_NUMOPENPUBLICCONNECTIONS, FString::FromInt(Session->NumOpenPublicConnections))
196 Если (Session->SessionInfo.IsValid())
198   Объявляет — TSharedPtr<FOnlineSessionInfoSteam> SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoSteam>(Session->SessionInfo);
199   Вызывает GetLobbyKeyValuePairsFromSessionInfo(*SessionInfo, KeyValuePairs)
203 Объявляет — FOnlineSubsystemSteam* SteamSubsystem = static_cast<FOnlineSubsystemSteam*>(IOnlineSubsystem::Get(STEAM_SUBSYSTEM));
204 Если (SteamSubsystem && SteamSubsystem->GetPingInterface().IsValid() && SteamSubsystem->GetPingInterface()->IsUsingP2PRelays())
206   Объявляет — FString PingData = SteamSubsystem->GetPingInterface()->GetHostPingData();
208   Если (!PingData.IsEmpty())
210     Вызывает KeyValuePairs.Add(STEAMKEY_P2PPING, PingData)
214 Вызывает GetLobbyKeyValuePairsFromSessionSettings(Session->SessionSettings, KeyValuePairs)
```

<a id="sym-556120"></a>

## FillSessionFromLobbyData

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 228 · function

```
bool FillSessionFromLobbyData(FOnlineSubsystemSteam * SteamSubsystem,const FUniqueNetIdSteam & LobbyId,FOnlineSession & Session,FOnlineSessionSearchResult * SearchData)
```

AST · строки 228–419

```
230 Объявляет — bool bSuccess = true;
232 Объявляет — ISteamMatchmaking* SteamMatchmakingPtr = SteamMatchmaking();
233 Вызывает check(SteamMatchmakingPtr)
236 Вызывает Session.SessionSettings.Settings.Empty()
239 Объявляет — TSharedPtr<FOnlineSessionInfoSteam> SessionInfo = MakeShared<FOnlineSessionInfoSteam>(ESteamSession::LobbySession, LobbyId);
240 Объявляет — TSharedRef<FInternetAddr> HostAddr = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr();
241 Объявляет — TSharedRef<FInternetAddrSteam> SteamP2PAddr = MakeShareable(new FInternetAddrSteam);
244 Объявляет — int32 KeysFound = 0;
245 Объявляет — int32 HostKeysFound = 0;
246 Объявляет — int32 SteamAddrKeysFound = 0;
248 Объявляет — const int32 LobbyDataBufferSize = 2000;
249 Объявляет — ANSICHAR Key[LobbyDataBufferSize];
250 Объявляет — ANSICHAR Value[LobbyDataBufferSize];
253 Объявляет — int32 LobbyDataCount = SteamMatchmakingPtr->GetLobbyDataCount(LobbyId);
254 Цикл — for (int32 LobbyDataIdx=0; LobbyDataIdx<LobbyDataCount; LobbyDataIdx++)
256   Если (!SteamMatchmakingPtr->GetLobbyDataByIndex(LobbyId, LobbyDataIdx, Key, LobbyDataBufferSize, Value, LobbyDataBufferSize))
259     Записывает в KeysFound значение 0
260     Выходит из ближайшего цикла или switch — break;
263   Если (FCStringAnsi::Stricmp(Key, STEAMKEY_NUMPUBLICCONNECTIONS) == 0)
265     Записывает в Session.SessionSettings.NumPublicConnections значение FCString::Atoi(ANSI_TO_TCHAR(Value))
266     Операция — KeysFound++
268   Иначе
268     Если (FCStringAnsi::Stricmp(Key, STEAMKEY_NUMPRIVATECONNECTIONS) == 0)
270       Записывает в Session.SessionSettings.NumPrivateConnections значение FCString::Atoi(ANSI_TO_TCHAR(Value))
271       Операция — KeysFound++
273     Иначе
273       Если (FCStringAnsi::Stricmp(Key, STEAMKEY_SESSIONFLAGS) == 0)
275         Объявляет — int32 BitShift = 0;
276         Объявляет — int32 SessionFlags = FCString::Atoi(ANSI_TO_TCHAR(Value));
277         Записывает в Session.SessionSettings.bShouldAdvertise значение (SessionFlags & (1 << BitShift++)) ? true : false
278         Записывает в Session.SessionSettings.bAllowJoinInProgress значение (SessionFlags & (1 << BitShift++)) ? true : false
279         Записывает в Session.SessionSettings.bIsLANMatch значение (SessionFlags & (1 << BitShift++)) ? true : false
280         Записывает в Session.SessionSettings.bIsDedicated значение (SessionFlags & (1 << BitShift++)) ? true : false
281         Записывает в Session.SessionSettings.bUsesStats значение (SessionFlags & (1 << BitShift++)) ? true : false
282         Записывает в Session.SessionSettings.bAllowInvites значение (SessionFlags & (1 << BitShift++)) ? true : false
283         Записывает в Session.SessionSettings.bUsesPresence значение (SessionFlags & (1 << BitShift++)) ? true : false
284         Записывает в Session.SessionSettings.bUseLobbiesIfAvailable значение (SessionFlags & (1 << BitShift++)) ? true : false
285         Записывает в Session.SessionSettings.bAllowJoinViaPresence значение (SessionFlags & (1 << BitShift++)) ? true : false
286         Записывает в Session.SessionSettings.bAllowJoinViaPresenceFriendsOnly значение (SessionFlags & (1 << BitShift++)) ? true : false
287         Записывает в Session.SessionSettings.bAntiCheatProtected значение (SessionFlags & (1 << BitShift++)) ? true : false
288         Операция — KeysFound++
290       Иначе
290         Если (FCStringAnsi::Stricmp(Key, STEAMKEY_BUILDUNIQUEID) == 0)
292           Записывает в Session.SessionSettings.BuildUniqueId значение FCString::Atoi(ANSI_TO_TCHAR(Value))
293           Операция — KeysFound++
295         Иначе
295           Если (FCStringAnsi::Stricmp(Key, STEAMKEY_OWNINGUSERID) == 0)
297             Объявляет — uint64 UniqueId = FCString::Atoi64(ANSI_TO_TCHAR(Value));
298             Если (UniqueId != 0)
300               Записывает в Session.OwningUserId значение FUniqueNetIdSteam::Create(UniqueId)
301               Операция — KeysFound++
304           Иначе
304             Если (FCStringAnsi::Stricmp(Key, STEAMKEY_OWNINGUSERNAME) == 0)
306               Если (FCString::Strlen(UTF8_TO_TCHAR(Value)) > 0)
308                 Записывает в Session.OwningUserName значение UTF8_TO_TCHAR(Value)
309                 Операция — KeysFound++
312             Иначе
312               Если (FCStringAnsi::Stricmp(Key, STEAMKEY_NUMOPENPRIVATECONNECTIONS) == 0)
314                 Записывает в Session.NumOpenPrivateConnections значение FCString::Atoi(ANSI_TO_TCHAR(Value))
315                 Операция — KeysFound++
317               Иначе
317                 Если (FCStringAnsi::Stricmp(Key, STEAMKEY_NUMOPENPUBLICCONNECTIONS) == 0)
319                   Записывает в Session.NumOpenPublicConnections значение FCString::Atoi(ANSI_TO_TCHAR(Value))
320                   Операция — KeysFound++
322                 Иначе
322                   Если (FCStringAnsi::Strcmp(Key, STEAMKEY_P2PPING) == 0)
324                     Если (SteamSubsystem && SearchData != nullptr && SteamSubsystem->GetPingInterface().IsValid())
326                       Объявляет — int32 PingResult = SteamSubsystem->GetPingInterface()->GetPingFromHostData(ANSI_TO_TCHAR(Value));
328                       Если (PingResult >= 0)
330                         Записывает в SearchData->PingInMs значение PingResult
334                   Иначе
334                     Если (FCStringAnsi::Stricmp(Key, STEAMKEY_HOSTIP) == 0)
336                       Объявляет — uint32 HostIp = FCString::Atoi(ANSI_TO_TCHAR(Value));
337                       Если (HostIp != 0)
339                         Вызывает HostAddr->SetIp(HostIp)
340                         Операция — HostKeysFound++
343                     Иначе
343                       Если (FCStringAnsi::Stricmp(Key, STEAMKEY_HOSTPORT) == 0)
345                         Объявляет — int32 Port = FCString::Atoi(ANSI_TO_TCHAR(Value));
346                         Если (Port != 0)
348                           Вызывает HostAddr->SetPort(Port)
349                           Операция — HostKeysFound++
352                       Иначе
352                         Если (FCStringAnsi::Stricmp(Key, STEAMKEY_CONNECTIONMETHOD) == 0)
354                           Записывает в SessionInfo->ConnectionMethod значение ToConnectionMethod(ANSI_TO_TCHAR(Value))
355                           Операция — ++KeysFound
357                         Иначе
357                           Если (FCStringAnsi::Stricmp(Key, STEAMKEY_P2PADDR) == 0)
359                             Объявляет — FString KeyValue = ANSI_TO_TCHAR(Value);
361                             Вызывает KeyValue.RemoveFromStart(STEAM_URL_PREFIX)
363                             Объявляет — uint64 SteamAddr = FCString::Atoi64(*KeyValue);
364                             Если (SteamAddr != 0)
366                               Вызывает SteamP2PAddr->SetSteamID(CSteamID(SteamAddr))
367                               Операция — SteamAddrKeysFound++
370                           Иначе
370                             Если (FCStringAnsi::Stricmp(Key, STEAMKEY_P2PPORT) == 0)
372                               Объявляет — int32 Port = FCString::Atoi(ANSI_TO_TCHAR(Value));
373                               Вызывает SteamP2PAddr->SetPort(Port)
374                               Операция — SteamAddrKeysFound++
376                             Иначе
378                               Объявляет — FName NewKey;
379                               Объявляет — FOnlineSessionSetting NewSetting;
380                               Если (SteamKeyToSessionSetting(ANSI_TO_TCHAR(Key), Value, NewKey, NewSetting))
382                                 Вызывает Session.SessionSettings.Set(NewKey, NewSetting)
384                               Иначе
386                                 Записывает в bSuccess значение false
387                                 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to parse setting from key %s value %s"), ANSI_TO_TCHAR(Key), ANSI_TO_TCHAR(Value))
393 Если (bSuccess && (KeysFound == STEAMKEY_NUMREQUIREDLOBBYKEYS) && (HostKeysFound == 2 || SteamAddrKeysFound == 2))
395   Объявляет — int32 BuildUniqueId = GetBuildUniqueId();
396   Если (Session.SessionSettings.BuildUniqueId == BuildUniqueId)
398     Если (HostKeysFound == 2)
400       Записывает в SessionInfo->HostAddr значение HostAddr
403     Если (SteamAddrKeysFound == 2)
405       Записывает в SessionInfo->SteamP2PAddr значение SteamP2PAddr
408     Записывает в Session.SessionInfo значение SessionInfo
409     Возвращает true
411   Иначе
413     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Removed incompatible build: ServerBuildUniqueId = 0x%08x, GetBuildUniqueId() = 0x%08x"), Session.SessionSettings.BuildUniqueId, BuildUniqueId)
418 Возвращает false
```

<a id="sym-556121"></a>

## FillMembersFromLobbyData

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 429 · function

```
bool FillMembersFromLobbyData(const FUniqueNetIdSteam & LobbyId,FNamedOnlineSession & Session)
```

AST · строки 429–459

```
431 Объявляет — bool bSuccess = true;
433 Объявляет — ISteamMatchmaking* SteamMatchmakingPtr = SteamMatchmaking();
434 Вызывает check(SteamMatchmakingPtr)
437 Объявляет — int32 LobbyMemberCount = SteamMatchmakingPtr->GetNumLobbyMembers(LobbyId);
438 Объявляет — int32 MaxLobbyMembers = SteamMatchmakingPtr->GetLobbyMemberLimit(LobbyId);
439 Если (MaxLobbyMembers > 0)
442   Записывает в Session.NumOpenPublicConnections значение MaxLobbyMembers - LobbyMemberCount
444   Если (SteamMatchmakingPtr->GetLobbyOwner(LobbyId) == SteamUser()->GetSteamID())
447     Объявляет — bool bLobbyJoinable = Session.SessionSettings.bAllowJoinInProgress && (LobbyMemberCount < MaxLobbyMembers);
449     Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Updating lobby joinability to %s."), bLobbyJoinable ? TEXT("true") : TEXT("false"))
450     Если (!SteamMatchmakingPtr->SetLobbyJoinable(LobbyId, bLobbyJoinable))
452       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to update lobby joinability."))
453       Записывает в bSuccess значение false
458 Возвращает bSuccess
```

<a id="sym-556122"></a>

## FOnlineAsyncTaskSteamCreateLobby::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 464 · function

```
FString FOnlineAsyncTaskSteamCreateLobby::ToString() const
```

AST · строки 464–467

```
466 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamCreateLobby bWasSuccessful: %d LobbyId: %llu LobbyType: %d Result: %s"), WasSuccessful(), CallbackResults.m_ulSteamIDLobby, (int32)LobbyType, *SteamResultString(CallbackResults.m_eResult))
```

<a id="sym-556123"></a>

## FOnlineAsyncTaskSteamCreateLobby::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 473 · function

```
void FOnlineAsyncTaskSteamCreateLobby::Tick()
```

AST · строки 473–508

```
475 Объявляет — ISteamUtils* SteamUtilsPtr = SteamUtils();
476 Вызывает check(SteamUtilsPtr)
478 Если (!bInit)
480   Записывает в CallbackHandle значение SteamMatchmaking()->CreateLobby(LobbyType, MaxLobbyMembers)
481   Записывает в bInit значение true
484 Если (CallbackHandle != k_uAPICallInvalid)
486   Объявляет — bool bFailedCall = false;
489   Записывает в bIsComplete значение SteamUtilsPtr->IsAPICallCompleted(CallbackHandle, &bFailedCall) ? true : false
490   Если (bIsComplete)
492     Объявляет — bool bFailedResult;
494     Объявляет — bool bSuccessCallResult = SteamUtilsPtr->GetAPICallResult(CallbackHandle, &CallbackResults, sizeof(CallbackResults), CallbackResults.k_iCallback, &bFailedResult);
495     Записывает в bWasSuccessful значение (bSuccessCallResult ? true : false) && (!bFailedCall ? true : false) && (!bFailedResult ? true : false) && ((CallbackResults.m_eResult == k_EResultOK) ? true : false) && ((CallbackResults.m_ulSteamIDLobby > 0 ? true : false))
502 Иначе
505   Записывает в bIsComplete значение true
506   Записывает в bWasSuccessful значение false
```

<a id="sym-556124"></a>

## FOnlineAsyncTaskSteamCreateLobby::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 514 · function

```
void FOnlineAsyncTaskSteamCreateLobby::Finalize()
```

AST · строки 514–577

```
516 Объявляет — FOnlineSessionSteamPtr SessionInt = StaticCastSharedPtr<FOnlineSessionSteam>(Subsystem->GetSessionInterface());
518 Если (bWasSuccessful)
520   Объявляет — FNamedOnlineSession* Session = SessionInt->GetNamedSession(SessionName);
521   Если (Session)
523     Записывает в Session->LocalOwnerId значение FUniqueNetIdSteam::Create(SteamUser()->GetSteamID())
525     Объявляет — ISteamMatchmaking* SteamMatchMakingPtr = SteamMatchmaking();
526     Вызывает check(SteamMatchMakingPtr)
527     Объявляет — const FUniqueNetIdSteamRef LobbyId = FUniqueNetIdSteam::Create(CallbackResults.m_ulSteamIDLobby);
530     Объявляет — TSharedRef<FOnlineSessionInfoSteam> NewSessionInfo = MakeShared<FOnlineSessionInfoSteam>(ESteamSession::LobbySession, *LobbyId);
532     Записывает в NewSessionInfo->HostAddr значение NULL
534     Объявляет — TSharedRef<FInternetAddrSteam> SteamAddr = MakeShared<FInternetAddrSteam>(SteamUser()->GetSteamID());
535     Вызывает SteamAddr->SetPort(Subsystem->GetGameServerGamePort())
536     Записывает в NewSessionInfo->SteamP2PAddr значение SteamAddr
539     Записывает в Session->SessionInfo значение NewSessionInfo
542     Записывает в Session->SessionState значение EOnlineSessionState::Pending
544     Объявляет — FSteamSessionKeyValuePairs KeyValuePairs;
545     Вызывает GetLobbyKeyValuePairsFromSession(Session, KeyValuePairs)
548     Цикл — for (FSteamSessionKeyValuePairs::TConstIterator It(KeyValuePairs); It; ++It)
550       Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Lobby Data (%s, %s)"), *It.Key(), *It.Value())
551       Если (!SteamMatchMakingPtr->SetLobbyData(*LobbyId, TCHAR_TO_UTF8(*It.Key()), TCHAR_TO_UTF8(*It.Value())))
553         Записывает в bWasSuccessful значение false
554         Выходит из ближайшего цикла или switch — break;
558     Если (!bWasSuccessful)
560       Записывает в bWasSuccessful значение false
561       Вызывает SteamMatchMakingPtr->LeaveLobby(*LobbyId)
562       Вызывает SessionInt->RemoveNamedSession(SessionName)
563       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to set lobby data for session %s, cleaning up."), *SessionName.ToString())
565     Иначе
567       Вызывает SessionInt->JoinedLobby(*LobbyId)
568       Вызывает SessionInt->RegisterLocalPlayers(Session)
569       Вызывает DumpNamedSession(Session)
573 Иначе
575   Вызывает SessionInt->RemoveNamedSession(SessionName)
```

<a id="sym-556125"></a>

## FOnlineAsyncTaskSteamCreateLobby::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 582 · function

```
void FOnlineAsyncTaskSteamCreateLobby::TriggerDelegates()
```

AST · строки 582–589

```
584 Объявляет — IOnlineSessionPtr SessionInt = Subsystem->GetSessionInterface();
585 Если (SessionInt.IsValid())
587   Вызывает SessionInt->TriggerOnCreateSessionCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-556126"></a>

## FOnlineAsyncTaskSteamJoinLobby::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 594 · function

```
FString FOnlineAsyncTaskSteamJoinLobby::ToString() const
```

AST · строки 594–601

```
596 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamJoinLobby bWasSuccessful: %d Session: %s LobbyId: %s Result: %s"), WasSuccessful(), *SessionName.ToString(), *LobbyId->ToDebugString(), *SteamChatRoomEnterResponseString((EChatRoomEnterResponse)CallbackResults.m_EChatRoomEnterResponse))
```

<a id="sym-556127"></a>

## FOnlineAsyncTaskSteamUpdateLobby::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 606 · function

```
FString FOnlineAsyncTaskSteamUpdateLobby::ToString() const
```

AST · строки 606–611

```
608 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamUpdateLobby bWasSuccessful: %d Session: %s"), WasSuccessful(), *SessionName.ToString())
```

<a id="sym-556128"></a>

## FOnlineAsyncTaskSteamUpdateLobby::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 617 · function

```
void FOnlineAsyncTaskSteamUpdateLobby::Tick()
```

AST · строки 617–703

```
619 Записывает в bWasSuccessful значение false
621 Объявляет — IOnlineSessionPtr SessionInt = Subsystem->GetSessionInterface();
622 Если (SessionInt.IsValid())
625   Объявляет — FNamedOnlineSession* Session = SessionInt->GetNamedSession(SessionName);
626   Если (Session)
628     Объявляет — TSharedPtr<FOnlineSessionInfoSteam> SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoSteam>(Session->SessionInfo);
629     Если (SessionInfo.IsValid())
631       Объявляет — bool bUsesPresence = Session->SessionSettings.bUsesPresence;
632       Если (bUsesPresence != NewSessionSettings.bUsesPresence)
634         Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't change presence settings on existing session %s, ignoring."), *SessionName.ToString())
637       Объявляет — FSteamSessionKeyValuePairs OldKeyValuePairs;
638       Вызывает GetLobbyKeyValuePairsFromSession(Session, OldKeyValuePairs)
640       Записывает в Session->SessionSettings значение NewSessionSettings
641       Записывает в Session->SessionSettings.bUsesPresence значение bUsesPresence
643       Если (bUpdateOnlineData)
645         Объявляет — ISteamMatchmaking* SteamMatchmakingPtr = SteamMatchmaking();
646         Вызывает check(SteamMatchmakingPtr)
648         Объявляет — ELobbyType LobbyType = BuildLobbyType(&Session->SessionSettings);
649         Если (SteamMatchmakingPtr->SetLobbyType(*SessionInfo->SessionId, LobbyType))
651           Объявляет — int32 LobbyMemberCount = SteamMatchmakingPtr->GetNumLobbyMembers(*SessionInfo->SessionId);
652           Объявляет — int32 NumConnections = Session->SessionSettings.NumPrivateConnections + Session->SessionSettings.NumPublicConnections;
654           Если (SteamMatchmakingPtr->SetLobbyMemberLimit(*SessionInfo->SessionId, NumConnections))
656             Объявляет — int32 MaxLobbyMembers = SteamMatchmakingPtr->GetLobbyMemberLimit(*SessionInfo->SessionId);
657             Объявляет — bool bLobbyJoinable = Session->SessionSettings.bAllowJoinInProgress && (LobbyMemberCount < MaxLobbyMembers) && (MaxLobbyMembers != 0);
658             Если (SteamMatchmakingPtr->SetLobbyJoinable(*SessionInfo->SessionId, bLobbyJoinable))
660               Записывает в bWasSuccessful значение true
662               Объявляет — FSteamSessionKeyValuePairs KeyValuePairs;
663               Вызывает GetLobbyKeyValuePairsFromSession(Session, KeyValuePairs)
667               Цикл — for (FSteamSessionKeyValuePairs::TConstIterator It(OldKeyValuePairs); It; ++It)
669                 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Removing Lobby Data (%s, %s)"), *It.Key(), *It.Value())
670                 Если (!SteamMatchmakingPtr->SetLobbyData(*SessionInfo->SessionId, TCHAR_TO_UTF8(*It.Key()), ""))
672                   Записывает в bWasSuccessful значение false
673                   Выходит из ближайшего цикла или switch — break;
677               Если (bWasSuccessful)
680                 Цикл — for (FSteamSessionKeyValuePairs::TConstIterator It(KeyValuePairs); It; ++It)
682                   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Updating Lobby Data (%s, %s)"), *It.Key(), *It.Value())
683                   Если (!SteamMatchmakingPtr->SetLobbyData(*SessionInfo->SessionId, TCHAR_TO_UTF8(*It.Key()), TCHAR_TO_UTF8(*It.Value())))
685                     Записывает в bWasSuccessful значение false
686                     Выходит из ближайшего цикла или switch — break;
694       Иначе
696         Записывает в bWasSuccessful значение true
702 Записывает в bIsComplete значение true
```

<a id="sym-556129"></a>

## FOnlineAsyncTaskSteamUpdateLobby::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 708 · function

```
void FOnlineAsyncTaskSteamUpdateLobby::TriggerDelegates()
```

AST · строки 708–715

```
710 Объявляет — IOnlineSessionPtr SessionInt = Subsystem->GetSessionInterface();
711 Если (SessionInt.IsValid())
713   Вызывает SessionInt->TriggerOnUpdateSessionCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-556130"></a>

## FOnlineAsyncTaskSteamJoinLobby::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 721 · function

```
void FOnlineAsyncTaskSteamJoinLobby::Tick()
```

AST · строки 721–756

```
723 Объявляет — ISteamUtils* SteamUtilsPtr = SteamUtils();
724 Вызывает check(SteamUtilsPtr)
726 Если (!bInit)
728   Записывает в CallbackHandle значение SteamMatchmaking()->JoinLobby(*LobbyId)
729   Записывает в bInit значение true
732 Если (CallbackHandle != k_uAPICallInvalid)
734   Объявляет — bool bFailedCall = false;
737   Записывает в bIsComplete значение SteamUtilsPtr->IsAPICallCompleted(CallbackHandle, &bFailedCall) ? true : false
738   Если (bIsComplete)
740     Объявляет — bool bFailedResult;
742     Объявляет — bool bSuccessCallResult = SteamUtilsPtr->GetAPICallResult(CallbackHandle, &CallbackResults, sizeof(CallbackResults), CallbackResults.k_iCallback, &bFailedResult);
743     Записывает в bWasSuccessful значение (bSuccessCallResult ? true : false) && (!bFailedCall ? true : false) && (!bFailedResult ? true : false) && ((CallbackResults.m_EChatRoomEnterResponse == k_EChatRoomEnterResponseSuccess) ? true : false) && (CSteamID(CallbackResults.m_ulSteamIDLobby) == *LobbyId ? true : false)
750 Иначе
753   Записывает в bIsComplete значение true
754   Записывает в bWasSuccessful значение false
```

<a id="sym-556131"></a>

## FOnlineAsyncTaskSteamJoinLobby::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 762 · function

```
void FOnlineAsyncTaskSteamJoinLobby::Finalize()
```

AST · строки 762–789

```
764 Объявляет — FOnlineSessionSteamPtr SessionInt = StaticCastSharedPtr<FOnlineSessionSteam>(Subsystem->GetSessionInterface());
765 Если (SessionInt.IsValid())
767   Если (bWasSuccessful)
769     Объявляет — FNamedOnlineSession* Session = SessionInt->GetNamedSession(SessionName);
770     Если (Session)
773       Записывает в Session->SessionState значение EOnlineSessionState::Pending
774       Вызывает SessionInt->JoinedLobby(*LobbyId)
775       Вызывает SessionInt->RegisterLocalPlayers(Session)
777     Иначе
779       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Session %s not found when trying to join"), *SessionName.ToString())
784 Если (!bWasSuccessful)
787   Вызывает SessionInt->RemoveNamedSession(SessionName)
```

<a id="sym-556132"></a>

## FOnlineAsyncTaskSteamJoinLobby::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 794 · function

```
void FOnlineAsyncTaskSteamJoinLobby::TriggerDelegates()
```

AST · строки 794–801

```
796 Объявляет — IOnlineSessionPtr SessionInt = Subsystem->GetSessionInterface();
797 Если (SessionInt.IsValid())
799   Вызывает SessionInt->TriggerOnJoinSessionCompleteDelegates(SessionName, bWasSuccessful ? EOnJoinSessionCompleteResult::Success : EOnJoinSessionCompleteResult::UnknownError)
```

<a id="sym-556133"></a>

## FOnlineAsyncTaskSteamLeaveLobby::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 806 · function

```
FString FOnlineAsyncTaskSteamLeaveLobby::ToString() const
```

AST · строки 806–809

```
808 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamLeaveLobby bWasSuccessful: %d SessionName: %s LobbyId: %s"), WasSuccessful(), *SessionName.ToString(), *LobbyId->ToDebugString())
```

<a id="sym-556134"></a>

## FOnlineAsyncTaskSteamLeaveLobby::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 815 · function

```
void FOnlineAsyncTaskSteamLeaveLobby::Tick()
```

AST · строки 815–826

```
817 Вызывает SteamMatchmaking()->LeaveLobby(*LobbyId)
818 Объявляет — FOnlineSessionSteamPtr SessionInt = StaticCastSharedPtr<FOnlineSessionSteam>(Subsystem->GetSessionInterface());
819 Если (SessionInt.IsValid())
821   Вызывает SessionInt->LeftLobby(*LobbyId)
824 Записывает в bIsComplete значение true
825 Записывает в bWasSuccessful значение true
```

<a id="sym-556135"></a>

## FOnlineAsyncTaskSteamFindLobbiesBase::CreateQuery

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 831 · function

```
void FOnlineAsyncTaskSteamFindLobbiesBase::CreateQuery()
```

AST · строки 831–922

```
833 Вызывает check(SteamMatchmakingPtr)
836 Если (SearchSettings->MaxSearchResults > 0)
838   Вызывает SteamMatchmakingPtr->AddRequestLobbyListResultCountFilter(SearchSettings->MaxSearchResults)
845 Вызывает SteamMatchmakingPtr->AddRequestLobbyListDistanceFilter(k_ELobbyDistanceFilterDefault)
847 Цикл — for (FSearchParams::TConstIterator It(SearchSettings->QuerySettings.SearchParams); It; ++It)
849   Объявляет — const FName Key = It.Key();
850   Объявляет — const FOnlineSessionSearchParam& SearchParam = It.Value();
853   Если (Key == SEARCH_DEDICATED_ONLY || Key == SETTING_MAPNAME || Key == SEARCH_EMPTY_SERVERS_ONLY || Key == SEARCH_SECURE_SERVERS_ONLY || Key == SEARCH_LOBBIES)
855     Переходит к следующей итерации — continue;
858   Объявляет — FString KeyStr;
859   Если (SessionKeyToSteamKey(Key, SearchParam.Data, KeyStr))
861     Если (SearchParam.ComparisonOp == EOnlineComparisonOp::Near)
864       Выбор ветви — switch(SearchParam.Data.GetType())
866         Ветка EOnlineKeyValuePairDataType::Int32
868           Объявляет — int32 Value;
869           Вызывает SearchParam.Data.GetValue(Value)
870           Вызывает SteamMatchmakingPtr->AddRequestLobbyListNearValueFilter(TCHAR_TO_UTF8(*KeyStr), Value)
871           Выходит из ближайшего цикла или switch — break;
873         Ветка default
874           Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unable to set search parameter %s"), *SearchParam.ToString())
875           Выходит из ближайшего цикла или switch — break;
878     Иначе
880       Выбор ветви — switch(SearchParam.Data.GetType())
882         Ветка EOnlineKeyValuePairDataType::Int32
884           Объявляет — int32 Value;
885           Вызывает SearchParam.Data.GetValue(Value)
886           Вызывает SteamMatchmakingPtr->AddRequestLobbyListNumericalFilter(TCHAR_TO_UTF8(*KeyStr), Value, ToSteamLobbyCompareOp(SearchParam.ComparisonOp))
887           Выходит из ближайшего цикла или switch — break;
889         Ветка EOnlineKeyValuePairDataType::Float
892           Вызывает SteamMatchmakingPtr->AddRequestLobbyListStringFilter(TCHAR_TO_UTF8(*KeyStr), TCHAR_TO_UTF8(*SearchParam.Data.ToString()), ToSteamLobbyCompareOp(SearchParam.ComparisonOp))
893           Выходит из ближайшего цикла или switch — break;
895         Ветка EOnlineKeyValuePairDataType::String
897           Объявляет — FString Value;
898           Вызывает SearchParam.Data.GetValue(Value)
900           Если (!Value.IsEmpty())
902             Вызывает SteamMatchmakingPtr->AddRequestLobbyListStringFilter(TCHAR_TO_UTF8(*KeyStr), TCHAR_TO_UTF8(*Value), ToSteamLobbyCompareOp(SearchParam.ComparisonOp))
904           Иначе
906             Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Empty search parameter %s: %s"), *Key.ToString(), *SearchParam.ToString())
909           Выходит из ближайшего цикла или switch — break;
911         Ветка default
912           Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unable to set search parameter %s: %s"), *Key.ToString(), *SearchParam.ToString())
913           Выходит из ближайшего цикла или switch — break;
917   Иначе
919     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unsupported search setting %s %s of type %s"), *Key.ToString(), *SearchParam.ToString(), EOnlineComparisonOp::ToString(SearchParam.ComparisonOp))
```

<a id="sym-556136"></a>

## FOnlineAsyncTaskSteamFindLobbiesBase::ParseSearchResult

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 929 · function

```
void FOnlineAsyncTaskSteamFindLobbiesBase::ParseSearchResult(const FUniqueNetIdSteam & LobbyId)
```

AST · строки 929–938

```
931 Объявляет — FOnlineSessionSearchResult* NewSearchResult = new (SearchSettings->SearchResults) FOnlineSessionSearchResult();
932 Если (!FillSessionFromLobbyData(Subsystem, LobbyId, NewSearchResult->Session, NewSearchResult))
934   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unable to parse search result for lobby '%s'"), *LobbyId.ToDebugString())
936   Вызывает SearchSettings->SearchResults.RemoveAtSwap(SearchSettings->SearchResults.Num() - 1)
```

<a id="sym-556137"></a>

## FOnlineAsyncTaskSteamFindLobbiesBase::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 944 · function

```
void FOnlineAsyncTaskSteamFindLobbiesBase::Tick()
```

AST · строки 944–1076

```
946 Объявляет — ISteamUtils* SteamUtilsPtr = SteamUtils();
947 Вызывает check(SteamUtilsPtr)
949 Выбор ветви — switch (FindLobbiesState)
951   Ветка EFindLobbiesState::Init
954     Если (ISocketSubsystem::Get()->HasNetworkDevice())
957       Если (SteamUser()->BLoggedOn())
959         Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Starting search for Internet games..."))
962         Вызывает CreateQuery()
964         Записывает в CallbackHandle значение SteamMatchmakingPtr->RequestLobbyList()
966       Иначе
968         Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("You must be logged in to an online profile to search for internet games"))
971     Иначе
973       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't search for an internet game without a network connection"))
976     Если (CallbackHandle == k_uAPICallInvalid)
978       Записывает в bWasSuccessful значение false
979       Записывает в FindLobbiesState значение EFindLobbiesState::Finished
981     Иначе
983       Записывает в FindLobbiesState значение EFindLobbiesState::RequestLobbyList
985     Выходит из ближайшего цикла или switch — break;
987   Ветка EFindLobbiesState::RequestLobbyList
990     Объявляет — bool bFailedCall = false;
991     Если (SteamUtilsPtr->IsAPICallCompleted(CallbackHandle, &bFailedCall))
993       Объявляет — bool bFailedResult;
995       Объявляет — bool bSuccessCallResult = SteamUtilsPtr->GetAPICallResult(CallbackHandle, &CallbackResults, sizeof(CallbackResults), CallbackResults.k_iCallback, &bFailedResult);
996       Записывает в bWasSuccessful значение bSuccessCallResult && !bFailedCall && !bFailedResult
997       Если (bWasSuccessful)
999         Объявляет — FOnlineSessionSteamPtr SessionInt = StaticCastSharedPtr<FOnlineSessionSteam>(Subsystem->GetSessionInterface());
1000         Вызывает check(SessionInt.IsValid())
1003         Объявляет — int32 NumLobbies = (int32)CallbackResults.m_nLobbiesMatching;
1004         Цикл — for (int32 LobbyIdx = 0; LobbyIdx < NumLobbies; LobbyIdx++)
1007           Объявляет — FUniqueNetIdSteamRef LobbyID = FUniqueNetIdSteam::Create(SteamMatchmakingPtr->GetLobbyByIndex(LobbyIdx));
1008           Если (!SessionInt->IsMemberOfLobby(*LobbyID))
1010             Вызывает LobbyIDs.Add(**LobbyID)
1013         Записывает в FindLobbiesState значение EFindLobbiesState::RequestLobbyData
1015       Иначе
1017         Записывает в FindLobbiesState значение EFindLobbiesState::Finished
1020     Выходит из ближайшего цикла или switch — break;
1022   Ветка EFindLobbiesState::RequestLobbyData
1024     Записывает в bWasSuccessful значение true
1025     Перебор — for (CSteamID LobbyId : LobbyIDs)
1027       Если (!SteamMatchmakingPtr->RequestLobbyData(LobbyId))
1029         Записывает в bWasSuccessful значение false
1030         Записывает в FindLobbiesState значение EFindLobbiesState::Finished
1031         Выходит из ближайшего цикла или switch — break;
1036     Если (bWasSuccessful)
1038       Записывает в FindLobbiesState значение EFindLobbiesState::WaitForRequestLobbyData
1041     Выходит из ближайшего цикла или switch — break;
1043   Ветка EFindLobbiesState::WaitForRequestLobbyData
1045     Объявляет — FOnlineSessionSteamPtr SessionInt = StaticCastSharedPtr<FOnlineSessionSteam>(Subsystem->GetSessionInterface());
1047     Объявляет — float AsyncTimeout = ASYNC_TASK_TIMEOUT;
1048     Вызывает GConfig->GetFloat(TEXT("OnlineSubsystemSteam"), TEXT("OnlineAsyncTaskSteamFindLobbiesBaseTimeout"), AsyncTimeout, GEngineIni)
1051     Если (LobbyIDs.Num() == SessionInt->PendingSearchLobbyIds.Num())
1053       Записывает в FindLobbiesState значение EFindLobbiesState::Finished
1056     Иначе
1056       Если (GetElapsedTime() >= AsyncTimeout)
1058         Записывает в bWasSuccessful значение false
1059         Записывает в FindLobbiesState значение EFindLobbiesState::Finished
1061     Выходит из ближайшего цикла или switch — break;
1063   Ветка EFindLobbiesState::Finished
1065     Записывает в bIsComplete значение true
1066     Выходит из ближайшего цикла или switch — break;
1068   Ветка default
1070     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unexpected state %d reached in FOnlineAsyncTaskSteamFindLobbiesBase::Tick, ending task."), (int32)FindLobbiesState)
1071     Записывает в bWasSuccessful значение false
1072     Записывает в FindLobbiesState значение EFindLobbiesState::Finished
1073     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-556138"></a>

## FOnlineAsyncTaskSteamFindLobbiesBase::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 1082 · function

```
void FOnlineAsyncTaskSteamFindLobbiesBase::Finalize()
```

AST · строки 1082–1121

```
1084 Объявляет — FOnlineSessionSteamPtr SessionInt = StaticCastSharedPtr<FOnlineSessionSteam>(Subsystem->GetSessionInterface());
1086 Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Found %d lobbies, finalizing the search"), SessionInt->PendingSearchLobbyIds.Num())
1088 Если (bWasSuccessful)
1091   Цикл — for (int32 LobbyIdx=0; LobbyIdx < SessionInt->PendingSearchLobbyIds.Num(); LobbyIdx++)
1093     Объявляет — const FUniqueNetIdSteam& LobbyId = *SessionInt->PendingSearchLobbyIds[LobbyIdx];
1094     Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Search result %d: LobbyId=%s, LobbyId.IsValid()=%s, CSteamID(LobbyId).IsLobby()=%s"), LobbyIdx, *LobbyId.ToDebugString(), LobbyId.IsValid() ? TEXT("true") : TEXT("false"), (*LobbyId).IsLobby() ? TEXT("true") : TEXT("false") )
1097     Если (LobbyId.IsValid() && (*LobbyId).IsLobby())
1099       Вызывает ParseSearchResult(LobbyId)
1101     Иначе
1103       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Lobby %d is invalid (or not a lobby), skipping."), LobbyIdx)
1107   Если (SearchSettings->SearchResults.Num() > 0)
1110     Вызывает SearchSettings->SortSearchResults()
1114 Записывает в SearchSettings->SearchState значение bWasSuccessful ? EOnlineAsyncTaskState::Done : EOnlineAsyncTaskState::Failed
1115 Если (SessionInt->CurrentSessionSearch.IsValid() && SearchSettings == SessionInt->CurrentSessionSearch)
1117   Записывает в SessionInt->CurrentSessionSearch значение NULL
1120 Вызывает SessionInt->PendingSearchLobbyIds.Empty()
```

<a id="sym-556139"></a>

## FOnlineAsyncTaskSteamFindLobbies::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 1126 · function

```
FString FOnlineAsyncTaskSteamFindLobbies::ToString() const
```

AST · строки 1126–1129

```
1128 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamFindLobbiesForFindSessions bWasSuccessful: %d NumResults: %d"), WasSuccessful(), CallbackResults.m_nLobbiesMatching)
```

<a id="sym-556140"></a>

## FOnlineAsyncTaskSteamFindLobbies::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 1134 · function

```
void FOnlineAsyncTaskSteamFindLobbies::TriggerDelegates()
```

AST · строки 1134–1141

```
1136 Объявляет — IOnlineSessionPtr SessionInt = Subsystem->GetSessionInterface();
1137 Если (SessionInt.IsValid())
1139   Вызывает SessionInt->TriggerOnFindSessionsCompleteDelegates(bWasSuccessful)
```

<a id="sym-556141"></a>

## FOnlineAsyncTaskSteamFindLobbiesForInviteSession::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 1146 · function

```
FString FOnlineAsyncTaskSteamFindLobbiesForInviteSession::ToString() const
```

AST · строки 1146–1149

```
1148 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamFindLobbiesForInviteSession bWasSuccessful: %d Lobby ID: %llu"), WasSuccessful(), LobbyIDs[0].ConvertToUint64())
```

<a id="sym-556142"></a>

## FOnlineAsyncTaskSteamFindLobbiesForInviteSession::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 1154 · function

```
void FOnlineAsyncTaskSteamFindLobbiesForInviteSession::TriggerDelegates()
```

AST · строки 1154–1165

```
1156 Если (bWasSuccessful && SearchSettings->SearchResults.Num() > 0)
1158   Вызывает OnFindLobbyCompleteWithNetIdDelegate.Broadcast(bWasSuccessful, LocalUserNum, FUniqueNetIdSteam::Create(SteamUser()->GetSteamID()), SearchSettings->SearchResults[0])
1160 Иначе
1162   Объявляет — FOnlineSessionSearchResult EmptyResult;
1163   Вызывает OnFindLobbyCompleteWithNetIdDelegate.Broadcast(bWasSuccessful, LocalUserNum, FUniqueNetIdSteam::Create(SteamUser()->GetSteamID()), EmptyResult)
```

<a id="sym-556143"></a>

## FOnlineAsyncTaskSteamFindLobbiesForFriendSession::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 1170 · function

```
FString FOnlineAsyncTaskSteamFindLobbiesForFriendSession::ToString() const
```

AST · строки 1170–1173

```
1172 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamFindLobbiesForFriendSession bWasSuccessful: %d Lobby ID: %llu"), WasSuccessful(), LobbyIDs[0].ConvertToUint64())
```

<a id="sym-556144"></a>

## FOnlineAsyncTaskSteamFindLobbiesForFriendSession::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 1178 · function

```
void FOnlineAsyncTaskSteamFindLobbiesForFriendSession::TriggerDelegates()
```

AST · строки 1178–1189

```
1180 Если (bWasSuccessful && SearchSettings->SearchResults.Num() > 0)
1182   Вызывает OnFindFriendSessionCompleteDelegate.Broadcast(LocalUserNum, bWasSuccessful, SearchSettings->SearchResults)
1184 Иначе
1186   Объявляет — TArray<FOnlineSessionSearchResult> EmptyResult;
1187   Вызывает OnFindFriendSessionCompleteDelegate.Broadcast(LocalUserNum, bWasSuccessful, EmptyResult)
```

<a id="sym-556145"></a>

## FOnlineAsyncEventSteamLobbyInviteAccepted::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 1194 · function

```
FString FOnlineAsyncEventSteamLobbyInviteAccepted::ToString() const
```

AST · строки 1194–1199

```
1196 Возвращает FString::Printf(TEXT("FOnlineAsyncEventSteamLobbyInviteAccepted LobbyId: %s Friend: %s"), *LobbyId->ToDebugString(), *FriendId->ToDebugString())
```

<a id="sym-556146"></a>

## FOnlineAsyncEventSteamLobbyInviteAccepted::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.cpp, строка 1205 · function

```
void FOnlineAsyncEventSteamLobbyInviteAccepted::Finalize()
```

AST · строки 1205–1221

```
1207 Объявляет — FOnlineSessionSteamPtr SessionInt = StaticCastSharedPtr<FOnlineSessionSteam>(Subsystem->GetSessionInterface());
1208 Если (SessionInt.IsValid() && !SessionInt->CurrentSessionSearch.IsValid())
1211   Записывает в SessionInt->CurrentSessionSearch значение MakeShareable(new FOnlineSessionSearch())
1212   Записывает в SessionInt->CurrentSessionSearch->SearchState значение EOnlineAsyncTaskState::InProgress
1214   Объявляет — FOnlineAsyncTaskSteamFindLobbiesForInviteSession* NewTask = new FOnlineAsyncTaskSteamFindLobbiesForInviteSession(Subsystem, *LobbyId, SessionInt->CurrentSessionSearch, LocalUserNum, SessionInt->OnSessionUserInviteAcceptedDelegates);
1215   Вызывает Subsystem->QueueAsyncTask(NewTask)
1217 Иначе
1219   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Invalid session or search already in progress when accepting invite.  Ignoring invite request."))
```

<a id="sym-556147"></a>

## FOnlineAsyncTaskSteamCreateLobby::FOnlineAsyncTaskSteamCreateLobby

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 29 · function

```
FOnlineAsyncTaskSteamCreateLobby::FOnlineAsyncTaskSteamCreateLobby()
```

AST · строки 29–35

```
29 Инициализирует — : bInit(false), SessionName(NAME_None), LobbyType(k_ELobbyTypePublic), MaxLobbyMembers(0)
34 Пустое тело функции.
```

<a id="sym-556148"></a>

## FOnlineAsyncTaskSteamCreateLobby::FOnlineAsyncTaskSteamCreateLobby

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 44 · function

```
FOnlineAsyncTaskSteamCreateLobby::FOnlineAsyncTaskSteamCreateLobby(class FOnlineSubsystemSteam * InSubsystem,FName InSessionName,ELobbyType InLobbyType,int32 InMaxLobbyMembers)
```

AST · строки 44–51

```
44 Инициализирует — : FOnlineAsyncTaskSteam(InSubsystem, k_uAPICallInvalid), bInit(false), SessionName(InSessionName), LobbyType(InLobbyType), MaxLobbyMembers(InMaxLobbyMembers)
50 Пустое тело функции.
```

<a id="sym-556149"></a>

## FOnlineAsyncTaskSteamCreateLobby::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 56 · prototype

```
FString FOnlineAsyncTaskSteamCreateLobby::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556122)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-556150"></a>

## FOnlineAsyncTaskSteamCreateLobby::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 62 · prototype

```
void FOnlineAsyncTaskSteamCreateLobby::Tick()
```

[Разбор связанной реализации](symbols-0557.md#sym-556123)

Комментарий исходника

```
Give the async task time to do its work
Can only be called on the async task manager thread
```

<a id="sym-556151"></a>

## FOnlineAsyncTaskSteamCreateLobby::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 68 · prototype

```
void FOnlineAsyncTaskSteamCreateLobby::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556124)

Комментарий исходника

```
Give the async task a chance to marshal its data back to the game thread
Can only be called on the game thread by the async task manager
```

<a id="sym-556152"></a>

## FOnlineAsyncTaskSteamCreateLobby::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 73 · prototype

```
void FOnlineAsyncTaskSteamCreateLobby::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556125)

Комментарий исходника

```
Async task is given a chance to trigger it's delegates
```

<a id="sym-556153"></a>

## FOnlineAsyncTaskSteamUpdateLobby::FOnlineAsyncTaskSteamUpdateLobby

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 91 · function

```
FOnlineAsyncTaskSteamUpdateLobby::FOnlineAsyncTaskSteamUpdateLobby()
```

AST · строки 91–95

```
91 Инициализирует — : SessionName(NAME_None), bUpdateOnlineData(false)
94 Пустое тело функции.
```

<a id="sym-556154"></a>

## FOnlineAsyncTaskSteamUpdateLobby::FOnlineAsyncTaskSteamUpdateLobby

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 100 · function

```
FOnlineAsyncTaskSteamUpdateLobby::FOnlineAsyncTaskSteamUpdateLobby(class FOnlineSubsystemSteam * InSubsystem,FName InSessionName,bool bInUpdateOnlineData,const FOnlineSessionSettings & InNewSessionSettings)
```

AST · строки 100–106

```
100 Инициализирует — : FOnlineAsyncTaskSteam(InSubsystem, k_uAPICallInvalid), SessionName(InSessionName), NewSessionSettings(InNewSessionSettings), bUpdateOnlineData(bInUpdateOnlineData)
105 Пустое тело функции.
```

<a id="sym-556155"></a>

## FOnlineAsyncTaskSteamUpdateLobby::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 111 · prototype

```
FString FOnlineAsyncTaskSteamUpdateLobby::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556127)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-556156"></a>

## FOnlineAsyncTaskSteamUpdateLobby::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 117 · prototype

```
void FOnlineAsyncTaskSteamUpdateLobby::Tick()
```

[Разбор связанной реализации](symbols-0557.md#sym-556128)

Комментарий исходника

```
Give the async task time to do its work
Can only be called on the async task manager thread
```

<a id="sym-556157"></a>

## FOnlineAsyncTaskSteamUpdateLobby::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 122 · prototype

```
void FOnlineAsyncTaskSteamUpdateLobby::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556129)

Комментарий исходника

```
Async task is given a chance to trigger it's delegates
```

<a id="sym-556158"></a>

## FOnlineAsyncTaskSteamJoinLobby::FOnlineAsyncTaskSteamJoinLobby

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 140 · prototype

```
FOnlineAsyncTaskSteamJoinLobby::FOnlineAsyncTaskSteamJoinLobby()
```

Явное объявление · строки 140–140

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-556159"></a>

## FOnlineAsyncTaskSteamJoinLobby::FOnlineAsyncTaskSteamJoinLobby

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 150 · function

```
FOnlineAsyncTaskSteamJoinLobby::FOnlineAsyncTaskSteamJoinLobby(class FOnlineSubsystemSteam * InSubsystem,FName InSessionName,const FUniqueNetIdSteam & InLobbyId)
```

AST · строки 150–156

```
150 Инициализирует — : FOnlineAsyncTaskSteam(InSubsystem, k_uAPICallInvalid), bInit(false), SessionName(InSessionName), LobbyId(InLobbyId.AsShared())
155 Пустое тело функции.
```

<a id="sym-556160"></a>

## FOnlineAsyncTaskSteamJoinLobby::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 161 · prototype

```
FString FOnlineAsyncTaskSteamJoinLobby::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556126)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-556161"></a>

## FOnlineAsyncTaskSteamJoinLobby::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 167 · prototype

```
void FOnlineAsyncTaskSteamJoinLobby::Tick()
```

[Разбор связанной реализации](symbols-0557.md#sym-556130)

Комментарий исходника

```
Give the async task time to do its work
Can only be called on the async task manager thread
```

<a id="sym-556162"></a>

## FOnlineAsyncTaskSteamJoinLobby::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 173 · prototype

```
void FOnlineAsyncTaskSteamJoinLobby::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556131)

Комментарий исходника

```
Give the async task a chance to marshal its data back to the game thread
Can only be called on the game thread by the async task manager
```

<a id="sym-556163"></a>

## FOnlineAsyncTaskSteamJoinLobby::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 178 · prototype

```
void FOnlineAsyncTaskSteamJoinLobby::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556132)

Комментарий исходника

```
Async task is given a chance to trigger it's delegates
```

<a id="sym-556164"></a>

## FOnlineAsyncTaskSteamLeaveLobby::FOnlineAsyncTaskSteamLeaveLobby

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 194 · prototype

```
FOnlineAsyncTaskSteamLeaveLobby::FOnlineAsyncTaskSteamLeaveLobby()
```

Явное объявление · строки 194–194

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-556165"></a>

## FOnlineAsyncTaskSteamLeaveLobby::FOnlineAsyncTaskSteamLeaveLobby

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 198 · function

```
FOnlineAsyncTaskSteamLeaveLobby::FOnlineAsyncTaskSteamLeaveLobby(class FOnlineSubsystemSteam * InSubsystem,FName InSessionName,const FUniqueNetIdSteam & InLobbyId)
```

AST · строки 198–203

```
198 Инициализирует — : FOnlineAsyncTaskSteam(InSubsystem, k_uAPICallInvalid), SessionName(InSessionName), LobbyId(InLobbyId.AsShared())
202 Пустое тело функции.
```

<a id="sym-556166"></a>

## FOnlineAsyncTaskSteamLeaveLobby::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 208 · prototype

```
FString FOnlineAsyncTaskSteamLeaveLobby::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556133)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-556167"></a>

## FOnlineAsyncTaskSteamLeaveLobby::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 214 · prototype

```
void FOnlineAsyncTaskSteamLeaveLobby::Tick()
```

[Разбор связанной реализации](symbols-0557.md#sym-556134)

Комментарий исходника

```
Give the async task time to do its work
Can only be called on the async task manager thread
```

<a id="sym-556168"></a>

## FOnlineAsyncTaskSteamFindLobbiesBase::FOnlineAsyncTaskSteamFindLobbiesBase

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 227 · function

```
FOnlineAsyncTaskSteamFindLobbiesBase::FOnlineAsyncTaskSteamFindLobbiesBase()
```

AST · строки 227–230

```
227 Инициализирует — : SteamMatchmakingPtr(NULL)
229 Пустое тело функции.
```

<a id="sym-556169"></a>

## FOnlineAsyncTaskSteamFindLobbiesBase::CreateQuery

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 235 · prototype

```
void FOnlineAsyncTaskSteamFindLobbiesBase::CreateQuery()
```

[Разбор связанной реализации](symbols-0557.md#sym-556135)

Комментарий исходника

```
Create and trigger the lobby query from the defined search settings
```

<a id="sym-556170"></a>

## FOnlineAsyncTaskSteamFindLobbiesBase::FOnlineAsyncTaskSteamFindLobbiesBase

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 260 · function

```
FOnlineAsyncTaskSteamFindLobbiesBase::FOnlineAsyncTaskSteamFindLobbiesBase(class FOnlineSubsystemSteam * InSubsystem,const TSharedPtr<FOnlineSessionSearch> & InSearchSettings)
```

AST · строки 260–266

```
260 Инициализирует — : FOnlineAsyncTaskSteam(InSubsystem, k_uAPICallInvalid), SteamMatchmakingPtr(SteamMatchmaking()), SearchSettings(InSearchSettings), FindLobbiesState(EFindLobbiesState::Init)
265 Пустое тело функции.
```

<a id="sym-556171"></a>

## FOnlineAsyncTaskSteamFindLobbiesBase::ParseSearchResult

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 273 · prototype

```
void FOnlineAsyncTaskSteamFindLobbiesBase::ParseSearchResult(const FUniqueNetIdSteam & LobbyId)
```

[Разбор связанной реализации](symbols-0557.md#sym-556136)

Комментарий исходника

```
Create a search result from a specified lobby id 

@param LobbyId lobby to create the search result for
```

<a id="sym-556172"></a>

## FOnlineAsyncTaskSteamFindLobbiesBase::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 279 · prototype

```
void FOnlineAsyncTaskSteamFindLobbiesBase::Tick()
```

[Разбор связанной реализации](symbols-0557.md#sym-556137)

Комментарий исходника

```
Give the async task time to do its work
Can only be called on the async task manager thread
```

<a id="sym-556173"></a>

## FOnlineAsyncTaskSteamFindLobbiesBase::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 285 · prototype

```
void FOnlineAsyncTaskSteamFindLobbiesBase::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556138)

Комментарий исходника

```
Give the async task a chance to marshal its data back to the game thread
Can only be called on the game thread by the async task manager
```

<a id="sym-556174"></a>

## FOnlineAsyncTaskSteamFindLobbies::FOnlineAsyncTaskSteamFindLobbies

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 297 · function

```
FOnlineAsyncTaskSteamFindLobbies::FOnlineAsyncTaskSteamFindLobbies(class FOnlineSubsystemSteam * InSubsystem,const TSharedPtr<FOnlineSessionSearch> & InSearchSettings)
```

AST · строки 297–300

```
297 Инициализирует — : FOnlineAsyncTaskSteamFindLobbiesBase(InSubsystem, InSearchSettings)
299 Пустое тело функции.
```

<a id="sym-556175"></a>

## FOnlineAsyncTaskSteamFindLobbies::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 305 · prototype

```
FString FOnlineAsyncTaskSteamFindLobbies::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556139)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-556176"></a>

## FOnlineAsyncTaskSteamFindLobbies::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 310 · prototype

```
void FOnlineAsyncTaskSteamFindLobbies::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556140)

Комментарий исходника

```
Async task is given a chance to trigger it's delegates
```

<a id="sym-556177"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 313 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnAsyncFindLobbyCompleteWithNetId,const bool,const int32,FUniqueNetIdPtr,const class FOnlineSessionSearchResult &)
```

Явное объявление · строки 313–313

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAsyncFindLobbyCompleteWithNetId,const bool,const int32,FUniqueNetIdPtr,const class FOnlineSessionSearchResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-556178"></a>

## FOnlineAsyncTaskSteamFindLobbiesForInviteSession::FOnlineAsyncTaskSteamFindLobbiesForInviteSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 320 · function

```
FOnlineAsyncTaskSteamFindLobbiesForInviteSession::FOnlineAsyncTaskSteamFindLobbiesForInviteSession(class FOnlineSubsystemSteam * InSubsystem,const FUniqueNetIdSteam & InLobbyId,const TSharedPtr<FOnlineSessionSearch> & InSearchSettings,int32 InLocalUserNum,const FOnAsyncFindLobbyCompleteWithNetId & InOnFindLobbyCompleteDelegates)
```

AST · строки 320–327

```
320 Инициализирует — : FOnlineAsyncTaskSteamFindLobbiesBase(InSubsystem, InSearchSettings), LocalUserNum(InLocalUserNum), OnFindLobbyCompleteWithNetIdDelegate(InOnFindLobbyCompleteDelegates)
325 Вызывает LobbyIDs.Add(CSteamID(*(uint64*)InLobbyId.GetBytes()))
326 Записывает в FindLobbiesState значение FOnlineAsyncTaskSteamFindLobbiesBase::EFindLobbiesState::RequestLobbyData
```

<a id="sym-556179"></a>

## FOnlineAsyncTaskSteamFindLobbiesForInviteSession::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 332 · prototype

```
FString FOnlineAsyncTaskSteamFindLobbiesForInviteSession::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556141)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-556180"></a>

## FOnlineAsyncTaskSteamFindLobbiesForInviteSession::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 337 · prototype

```
void FOnlineAsyncTaskSteamFindLobbiesForInviteSession::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556142)

Комментарий исходника

```
Async task is given a chance to trigger it's delegates
```

<a id="sym-556181"></a>

## FOnlineAsyncTaskSteamFindLobbiesForFriendSession::FOnlineAsyncTaskSteamFindLobbiesForFriendSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 351 · function

```
FOnlineAsyncTaskSteamFindLobbiesForFriendSession::FOnlineAsyncTaskSteamFindLobbiesForFriendSession(class FOnlineSubsystemSteam * InSubsystem,const FUniqueNetIdSteam & InLobbyId,const TSharedPtr<FOnlineSessionSearch> & InSearchSettings,int32 InLocalUserNum,const FOnFindFriendSessionComplete & InOnFindFriendSessionCompleteDelegate)
```

AST · строки 351–358

```
351 Инициализирует — : FOnlineAsyncTaskSteamFindLobbiesBase(InSubsystem, InSearchSettings), LocalUserNum(InLocalUserNum), OnFindFriendSessionCompleteDelegate(InOnFindFriendSessionCompleteDelegate)
356 Вызывает LobbyIDs.Add(CSteamID(*(uint64*)InLobbyId.GetBytes()))
357 Записывает в FindLobbiesState значение FOnlineAsyncTaskSteamFindLobbiesBase::EFindLobbiesState::RequestLobbyData
```

<a id="sym-556182"></a>

## FOnlineAsyncTaskSteamFindLobbiesForFriendSession::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 363 · prototype

```
FString FOnlineAsyncTaskSteamFindLobbiesForFriendSession::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556143)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-556183"></a>

## FOnlineAsyncTaskSteamFindLobbiesForFriendSession::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 368 · prototype

```
void FOnlineAsyncTaskSteamFindLobbiesForFriendSession::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556144)

Комментарий исходника

```
Async task is given a chance to trigger it's delegates
```

<a id="sym-556184"></a>

## FOnlineAsyncEventSteamLobbyInviteAccepted::FOnlineAsyncEventSteamLobbyInviteAccepted

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 391 · prototype

```
FOnlineAsyncEventSteamLobbyInviteAccepted::FOnlineAsyncEventSteamLobbyInviteAccepted()
```

Явное объявление · строки 391–391

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-556185"></a>

## FOnlineAsyncEventSteamLobbyInviteAccepted::FOnlineAsyncEventSteamLobbyInviteAccepted

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 394 · function

```
FOnlineAsyncEventSteamLobbyInviteAccepted::FOnlineAsyncEventSteamLobbyInviteAccepted(FOnlineSubsystemSteam * InSubsystem,const FUniqueNetIdSteam & InFriendId,const FUniqueNetIdSteam & InLobbyId)
```

AST · строки 394–400

```
394 Инициализирует — : FOnlineAsyncEvent(InSubsystem), FriendId(InFriendId.AsShared()), LobbyId(InLobbyId.AsShared()), LocalUserNum(0)
399 Пустое тело функции.
```

<a id="sym-556186"></a>

## FOnlineAsyncEventSteamLobbyInviteAccepted::~FOnlineAsyncEventSteamLobbyInviteAccepted

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 402 · function

```
FOnlineAsyncEventSteamLobbyInviteAccepted::~FOnlineAsyncEventSteamLobbyInviteAccepted()
```

AST · строки 402–404

```
403 Пустое тело функции.
```

<a id="sym-556187"></a>

## FOnlineAsyncEventSteamLobbyInviteAccepted::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 409 · prototype

```
FString FOnlineAsyncEventSteamLobbyInviteAccepted::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556145)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-556188"></a>

## FOnlineAsyncEventSteamLobbyInviteAccepted::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 415 · prototype

```
void FOnlineAsyncEventSteamLobbyInviteAccepted::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556146)

Комментарий исходника

```
Give the async task a chance to marshal its data back to the game thread
Can only be called on the game thread by the async task manager
```

<a id="sym-556189"></a>

## BuildLobbyType

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 425 · prototype

```
ELobbyType BuildLobbyType(FOnlineSessionSettings * SessionSettings)
```

[Разбор связанной реализации](symbols-0557.md#sym-556116)

Комментарий исходника

```
Generate the proper lobby type from session settings

@param SessionSettings current settings for the session

@return type of lobby to generate, defaulting to private if not advertising and public otherwise
```

<a id="sym-556190"></a>

## FillSessionFromLobbyData

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 438 · prototype

```
bool FillSessionFromLobbyData(FOnlineSubsystemSteam * SteamSubsystem,const FUniqueNetIdSteam & LobbyId,class FOnlineSession & Session,FOnlineSessionSearchResult * SearchData=nullptr)
```

[Разбор связанной реализации](symbols-0557.md#sym-556120)

Комментарий исходника

```
Populate an FSession data structure from the data stored with a lobby
Expects a certain number of keys to be present otherwise this will fail

@param SteamSubsystem the online subsystem to use
@param LobbyId the Steam lobby to fill data from
@param Session empty session structure to fill in
@param SearchData if this is provided and the Steam session supports SteamSockets, the ping for the lobby will be written into the search result data.

@return true if successful, false otherwise
```

<a id="sym-556191"></a>

## FillMembersFromLobbyData

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncLobbySteam.h, строка 448 · prototype

```
bool FillMembersFromLobbyData(const FUniqueNetIdSteam & LobbyId,class FNamedOnlineSession & Session)
```

[Разбор связанной реализации](symbols-0557.md#sym-556121)

Комментарий исходника

```
Populate an FSession data structure from the data stored with the members of the lobby

@param LobbyId the Steam lobby to fill data from
@param Session session structure to fill in

@return true if successful, false otherwise
```

<a id="sym-556192"></a>

## GetBuildIdAsSteamKey

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 47 · function

```
FString GetBuildIdAsSteamKey(const FOnlineSessionSettings & SessionSettings)
```

AST · строки 47–50

```
49 Возвращает FString::Printf(TEXT("%s:%d"), UTF8_TO_TCHAR(STEAMKEY_BUILDUNIQUEID), SessionSettings.BuildUniqueId)
```

<a id="sym-556193"></a>

## GetSessionFlagsAsString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 59 · function

```
FString GetSessionFlagsAsString(const FOnlineSessionSettings & SessionSettings)
```

AST · строки 59–76

```
61 Объявляет — int32 BitShift = 0;
62 Объявляет — int32 SessionFlags = 0;
64 Обновляет SessionFlags операцией |= с (SessionSettings.bShouldAdvertise ? 1 : 0) << BitShift++
65 Обновляет SessionFlags операцией |= с (SessionSettings.bAllowJoinInProgress ? 1 : 0) << BitShift++
66 Обновляет SessionFlags операцией |= с (SessionSettings.bIsLANMatch ? 1 : 0) << BitShift++
67 Обновляет SessionFlags операцией |= с (SessionSettings.bIsDedicated ? 1 : 0) << BitShift++
68 Обновляет SessionFlags операцией |= с (SessionSettings.bUsesStats ? 1 : 0) << BitShift++
69 Обновляет SessionFlags операцией |= с (SessionSettings.bAllowInvites ? 1 : 0) << BitShift++
70 Обновляет SessionFlags операцией |= с (SessionSettings.bUsesPresence ? 1 : 0) << BitShift++
71 Обновляет SessionFlags операцией |= с (SessionSettings.bAllowJoinViaPresence ? 1 : 0) << BitShift++
72 Обновляет SessionFlags операцией |= с (SessionSettings.bAllowJoinViaPresenceFriendsOnly ? 1 : 0) << BitShift++
73 Обновляет SessionFlags операцией |= с (SessionSettings.bAntiCheatProtected ? 1 : 0) << BitShift++
75 Возвращает FString::FromInt(SessionFlags)
```

<a id="sym-556194"></a>

## GetServerKeyValuePairsFromSessionSettings

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 84 · function

```
void GetServerKeyValuePairsFromSessionSettings(const FOnlineSessionSettings & SessionSettings,FSteamSessionKeyValuePairs & KeyValuePairs,EOnlineDataAdvertisementType::Type AdvertisementType)
```

AST · строки 84–114

```
89 Объявляет — FString KeyStr;
90 Цикл — for (FSessionSettings::TConstIterator It(SessionSettings.Settings); It; ++It)
92   Объявляет — FName Key = It.Key();
93   Объявляет — const FOnlineSessionSetting& Setting = It.Value();
94   Если (Setting.AdvertisementType == AdvertisementType)
96     Если (SessionKeyToSteamKey(Key, Setting.Data, KeyStr))
98       Объявляет — FString SettingStr = Setting.Data.ToString();
99       Если (!SettingStr.IsEmpty())
101         Вызывает KeyValuePairs.Add(KeyStr, SettingStr)
103       Иначе
105         Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Empty session setting %s %s of type %s"), *Key.ToString(), *Setting.ToString(), EOnlineKeyValuePairDataType::ToString(Setting.Data.GetType()))
108     Иначе
110       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unsupported session setting %s %s of type %s"), *Key.ToString(), *Setting.ToString(), EOnlineKeyValuePairDataType::ToString(Setting.Data.GetType()))
```

<a id="sym-556195"></a>

## GetServerKeyValuePairsFromSessionInfo

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 122 · function

```
void GetServerKeyValuePairsFromSessionInfo(FOnlineSessionInfoSteam * SessionInfo,FSteamSessionKeyValuePairs & KeyValuePairs)
```

AST · строки 122–175

```
124 Объявляет — FOnlineSubsystemSteam* SteamSubsystem = static_cast<FOnlineSubsystemSteam*>(IOnlineSubsystem::Get(STEAM_SUBSYSTEM));
125 Объявляет — FSteamConnectionMethod MethodUsed = SessionInfo->ConnectionMethod;
128 Если (SteamSubsystem && GConfig && MethodUsed == FSteamConnectionMethod::None)
130   Объявляет — bool bUseRelays = false;
131   Объявляет — bool bIsDefaultSubsystem = false;
132   Вызывает GConfig->GetBool(TEXT("OnlineSubsystemSteam"), TEXT("bAllowP2PPacketRelay"), bUseRelays, GEngineIni)
134   Если (!GConfig->GetBool(TEXT("OnlineSubsystemSteam"), TEXT("bUseSteamNetworking"), bIsDefaultSubsystem, GEngineIni))
136     Записывает в bIsDefaultSubsystem значение true
140   Если (!SteamSubsystem->IsUsingSteamNetworking())
142     Если (!bUseRelays)
144       Записывает в MethodUsed значение FSteamConnectionMethod::Direct
146     Иначе
148       Записывает в MethodUsed значение FSteamConnectionMethod::P2P
151   Иначе
154     Если (bIsDefaultSubsystem)
156       Записывает в MethodUsed значение FSteamConnectionMethod::P2P
158     Иначе
160       Записывает в MethodUsed значение FSteamConnectionMethod::Direct
165   Записывает в SessionInfo->ConnectionMethod значение MethodUsed
168 Вызывает KeyValuePairs.Add(STEAMKEY_CONNECTIONMETHOD, FString::Printf(TEXT("%s"), *LexToString(MethodUsed)))
170 Если (SessionInfo->SteamP2PAddr.IsValid())
172   Вызывает KeyValuePairs.Add(STEAMKEY_P2PADDR, SessionInfo->SteamP2PAddr->ToString(false))
173   Вызывает KeyValuePairs.Add(STEAMKEY_P2PPORT, FString::FromInt(SessionInfo->SteamP2PAddr->GetPort()))
```

<a id="sym-556196"></a>

## GetServerKeyValuePairsFromSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 183 · function

```
void GetServerKeyValuePairsFromSession(const FOnlineSession * Session,FSteamSessionKeyValuePairs & KeyValuePairs)
```

AST · строки 183–191

```
185 Объявляет — FUniqueNetIdSteam* SteamId = (FUniqueNetIdSteam*)(Session->OwningUserId.Get());
186 Объявляет — FString OwningUserIdStr = SteamId->ToString();
187 Вызывает KeyValuePairs.Add(STEAMKEY_OWNINGUSERID, OwningUserIdStr)
188 Вызывает KeyValuePairs.Add(STEAMKEY_OWNINGUSERNAME, Session->OwningUserName)
```

<a id="sym-556197"></a>

## UpdatePublishedSettings

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 199 · function

```
void UpdatePublishedSettings(UWorld * World,FNamedOnlineSession * Session)
```

AST · строки 199–344

```
201 Объявляет — ISteamGameServer* SteamGameServerPtr = SteamGameServer();
202 Вызывает check(SteamGameServerPtr)
205 Объявляет — FOnlineSessionSettings TempSessionSettings = Session->SessionSettings;
208 Объявляет — FString ServerName = Session->OwningUserName;
209 Вызывает SteamGameServerPtr->SetServerName(TCHAR_TO_UTF8(*ServerName))
212 Объявляет — int32 NumTotalSlots = Session->SessionSettings.NumPublicConnections + Session->SessionSettings.NumPrivateConnections;
213 Вызывает SteamGameServerPtr->SetMaxPlayerCount(NumTotalSlots)
216 Объявляет — FString Region(TEXT(""));
217 Вызывает SteamGameServerPtr->SetRegion(TCHAR_TO_UTF8(*Region))
220 Вызывает SteamGameServerPtr->SetPasswordProtected(false)
223 Объявляет — FString MapName;
224 Если (TempSessionSettings.Get(SETTING_MAPNAME, MapName) && !MapName.IsEmpty())
226   Вызывает SteamGameServerPtr->SetMapName(TCHAR_TO_UTF8(*MapName))
228 Вызывает TempSessionSettings.Remove(SETTING_MAPNAME)
231 Объявляет — int32 BotCount = 0;
232 Если (TempSessionSettings.Get(SETTING_NUMBOTS, BotCount))
234   Вызывает SteamGameServerPtr->SetBotPlayerCount(BotCount)
236 Вызывает TempSessionSettings.Remove(SETTING_NUMBOTS)
239 Ветка препроцессора — #if WITH_ENGINE
240   Если (World)
242     Объявляет — AGameStateBase const* const GameState = World->GetGameState();
243     Если (GameState)
245       Цикл — for (int32 PlayerIdx=0; PlayerIdx < GameState->PlayerArray.Num(); PlayerIdx++)
247         Объявляет — APlayerState const* const PlayerState = GameState->PlayerArray[PlayerIdx];
248         Если (PlayerState && PlayerState->GetUniqueId().IsValid())
250           Объявляет — CSteamID SteamId(*(uint64*)PlayerState->GetUniqueId()->GetBytes());
251           Вызывает SteamGameServerPtr->BUpdateUserData(SteamId, TCHAR_TO_UTF8(*PlayerState->GetPlayerName()), PlayerState->GetScore())
259 Объявляет — FSteamSessionKeyValuePairs ViaOnlineServicePairs;
260 Вызывает GetServerKeyValuePairsFromSession(Session, ViaOnlineServicePairs)
263 Вызывает ViaOnlineServicePairs.Add(STEAMKEY_SESSIONFLAGS, GetSessionFlagsAsString(Session->SessionSettings))
266 Объявляет — FString GameTagsString = GetBuildIdAsSteamKey(Session->SessionSettings);
268 Вызывает GetServerKeyValuePairsFromSessionSettings(TempSessionSettings, ViaOnlineServicePairs, EOnlineDataAdvertisementType::ViaOnlineService)
270 Объявляет — FSteamSessionKeyValuePairs ViaPingPairs;
271 Вызывает GetServerKeyValuePairsFromSessionSettings(TempSessionSettings, ViaPingPairs, EOnlineDataAdvertisementType::ViaPingOnly)
273 Объявляет — FSteamSessionKeyValuePairs ViaOnlineServicePingPairs;
274 Вызывает GetServerKeyValuePairsFromSessionSettings(TempSessionSettings, ViaOnlineServicePingPairs, EOnlineDataAdvertisementType::ViaOnlineServiceAndPing)
277 Цикл — for (FSteamSessionKeyValuePairs::TConstIterator It(ViaOnlineServicePairs); It; ++It)
279   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Server List Game Tags (%s, %s)"), *It.Key(), *It.Value())
280   Объявляет — FString NewKey = FString::Printf(TEXT(",%s:%s"), *It.Key(), *It.Value());
281   Если (GameTagsString.Len() + NewKey.Len() < k_cbMaxGameServerTags)
283     Обновляет GameTagsString операцией += с NewKey
285   Иначе
287     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Server setting %s overflows Steam SetGameTags call"), *NewKey)
292 Если (Session->SessionInfo.IsValid())
294   Объявляет — FOnlineSessionInfoSteam* SessionInfo = (FOnlineSessionInfoSteam*)(Session->SessionInfo.Get());
295   Вызывает GetServerKeyValuePairsFromSessionInfo(SessionInfo, ViaOnlineServicePairs)
299 Вызывает ViaOnlineServicePairs.Append(ViaOnlineServicePingPairs)
302 Объявляет — FString GameDataString;
303 Цикл — for (FSteamSessionKeyValuePairs::TConstIterator It(ViaOnlineServicePairs); It; ++It)
305   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Server List Game Data (%s, %s)"), *It.Key(), *It.Value())
306   Объявляет — FString NewKey = FString::Printf(TEXT("%s:%s"), *It.Key(), *It.Value());
308   Если (GameDataString.Len() + NewKey.Len() < k_cbMaxGameServerGameData)
310     Обновляет GameDataString операцией += с ((GameDataString.Len() > 0) ? "," : "") + NewKey
312   Иначе
314     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Server setting %s overflows Steam SetGameData call"), *NewKey)
319 Если (GameTagsString.Len() > 0 && GameTagsString.Len() < k_cbMaxGameServerTags)
321   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("SetGameTags(%s)"), *GameTagsString)
322   Вызывает SteamGameServerPtr->SetGameTags(TCHAR_TO_UTF8(*GameTagsString))
326 Если (GameDataString.Len() > 0 && GameDataString.Len() < k_cbMaxGameServerGameData)
328   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("SetGameData(%s)"), *GameDataString)
329   Вызывает SteamGameServerPtr->SetGameData(TCHAR_TO_UTF8(*GameDataString))
333 Вызывает SteamGameServerPtr->ClearAllKeyValues()
336 Вызывает ViaOnlineServicePairs.Append(ViaPingPairs)
339 Цикл — for (FSteamSessionKeyValuePairs::TConstIterator AuxKeyIt(ViaOnlineServicePairs); AuxKeyIt; ++AuxKeyIt)
341   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Pushing Server KVData (%s, %s)"), *AuxKeyIt.Key(), *AuxKeyIt.Value())
342   Вызывает SteamGameServerPtr->SetKeyValue(TCHAR_TO_UTF8(*AuxKeyIt.Key()), TCHAR_TO_UTF8(*AuxKeyIt.Value()))
```

<a id="sym-556198"></a>

## FOnlineAsyncTaskSteamCreateServer::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 349 · function

```
FString FOnlineAsyncTaskSteamCreateServer::ToString() const
```

AST · строки 349–352

```
351 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamCreateServer bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-556199"></a>

## FOnlineAsyncTaskSteamCreateServer::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 358 · function

```
void FOnlineAsyncTaskSteamCreateServer::Tick()
```

AST · строки 358–412

```
360 Объявляет — FOnlineSessionSteamPtr SessionInt = StaticCastSharedPtr<FOnlineSessionSteam>(Subsystem->GetSessionInterface());
361 Если (!bInit)
363   Объявляет — ISteamGameServer* SteamGameServerPtr = SteamGameServer();
364   Объявляет — FNamedOnlineSession* Session = (SessionInt.IsValid()) ? SessionInt->GetNamedSession(SessionName) : nullptr;
365   Если (Session != nullptr && SteamGameServerPtr != nullptr)
367     Объявляет — bool bWantsDedicated = Session->SessionSettings.bIsDedicated;
368     Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Starting Steam game server. Dedicated? %d Game Dir is: %s Product Name is: %s\nGame Desc is: %s"), bWantsDedicated, ANSI_TO_TCHAR((UE_PROJECT_STEAMGAMEDIR)), ANSI_TO_TCHAR((UE_PROJECT_STEAMPRODUCTNAME)), ANSI_TO_TCHAR((UE_PROJECT_STEAMGAMEDESC)))
374     Вызывает SteamGameServerPtr->SetModDir(UE_PROJECT_STEAMGAMEDIR)
375     Вызывает SteamGameServerPtr->SetProduct(UE_PROJECT_STEAMPRODUCTNAME)
376     Вызывает SteamGameServerPtr->SetGameDescription(UE_PROJECT_STEAMGAMEDESC)
377     Вызывает SteamGameServerPtr->SetDedicatedServer(bWantsDedicated)
379     Если (!SteamGameServerPtr->BLoggedOn())
382       Вызывает SteamGameServerPtr->LogOnAnonymous()
387     Вызывает SteamGameServerPtr->SetAdvertiseServerActive(true)
390     Записывает в bInit значение true
395 Если (bInit && SessionInt->bSteamworksGameServerConnected && SessionInt->GameServerSteamId->IsValid() && SessionInt->bPolicyResponseReceived)
397   Записывает в bIsComplete значение true
398   Записывает в bWasSuccessful значение true
400 Иначе
402   Объявляет — float AsyncTimeout = ASYNC_TASK_TIMEOUT;
403   Вызывает GConfig->GetFloat(TEXT("OnlineSubsystemSteam"), TEXT("OnlineAsyncTaskSteamCreateServerTimeout"), AsyncTimeout, GEngineIni)
406   Если (GetElapsedTime() >= AsyncTimeout)
408     Записывает в bIsComplete значение true
409     Записывает в bWasSuccessful значение false
```

<a id="sym-556200"></a>

## FOnlineAsyncTaskSteamCreateServer::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 418 · function

```
void FOnlineAsyncTaskSteamCreateServer::Finalize()
```

AST · строки 418–492

```
420 Объявляет — FOnlineSessionSteamPtr SessionInt = StaticCastSharedPtr<FOnlineSessionSteam>(Subsystem->GetSessionInterface());
421 Если (bWasSuccessful)
423   Объявляет — FNamedOnlineSession* Session = SessionInt->GetNamedSession(SessionName);
424   Если (Session)
427     Объявляет — FOnlineSessionInfoSteam* NewSessionInfo = new FOnlineSessionInfoSteam(ESteamSession::AdvertisedSessionHost, *SessionInt->GameServerSteamId);
428     Вызывает NewSessionInfo->Init()
430     Объявляет — ISteamGameServer* SteamGameServerPtr = SteamGameServer();
431     Вызывает check(SteamGameServerPtr)
433     Ветка препроцессора — #if WITH_ENGINE
435       Записывает в NewSessionInfo->SteamP2PAddr значение ISocketSubsystem::Get()->GetLocalBindAddr(*GLog)
436       Вызывает NewSessionInfo->SteamP2PAddr->SetPort(Subsystem->GetGameServerGamePort())
437       Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Server SteamP2P IP: %s"), *NewSessionInfo->SteamP2PAddr->ToString(true))
440       Записывает в NewSessionInfo->HostAddr значение ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr()
441       Вызывает NewSessionInfo->HostAddr->SetIp(SteamGameServerPtr->GetPublicIP().m_unIPv4)
442       Вызывает NewSessionInfo->HostAddr->SetPort(Subsystem->GetGameServerGamePort())
443       Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Server IP: %s"), *NewSessionInfo->HostAddr->ToString(true))
446     Если (!Session->OwningUserId.IsValid())
448       Вызывает check(Session->SessionSettings.bIsDedicated)
450       Записывает в Session->OwningUserId значение SessionInt->GameServerSteamId
453       Объявляет — FString CustomDedicatedServerName = SessionInt->GetCustomDedicatedServerName();
454       Записывает в Session->OwningUserName значение (!CustomDedicatedServerName.IsEmpty()) ? CustomDedicatedServerName : Session->OwningUserId->ToString()
457     Объявляет — bool bShouldUseAdvertise = true;
458     Объявляет — FOnlineAuthSteamPtr SteamAuth = Subsystem->GetAuthInterface();
459     Если (SteamAuth.IsValid())
462       Записывает в bShouldUseAdvertise значение !SteamAuth->IsSessionAuthEnabled()
465     Записывает в Session->SessionInfo значение MakeShareable(NewSessionInfo)
466     Записывает в Session->SessionSettings.bAntiCheatProtected значение SteamGameServerPtr->BSecure() != 0 ? true : false
468     Записывает в Session->SessionState значение EOnlineSessionState::Pending
470     Ветка препроцессора — #if WITH_ENGINE
471       Объявляет — UWorld* World = GetWorldForOnline(Subsystem->GetInstanceName());
472       Вызывает UpdatePublishedSettings(World, Session)
475     Вызывает SessionInt->RegisterLocalPlayers(Session)
477     Если (SteamUser() && bShouldUseAdvertise)
479       Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: CreateServerSteam is calling the depricated AdvertiseGame call"))
480       Вызывает SteamUser()->AdvertiseGame(k_steamIDNonSteamGS, SteamGameServerPtr->GetPublicIP().m_unIPv4, Subsystem->GetGameServerGamePort())
483   Иначе
485     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No session %s found to update with Steam backend"), *SessionName.ToString())
488 Иначе
490   Вызывает SessionInt->RemoveNamedSession(SessionName)
```

<a id="sym-556201"></a>

## FOnlineAsyncTaskSteamCreateServer::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 497 · function

```
void FOnlineAsyncTaskSteamCreateServer::TriggerDelegates()
```

AST · строки 497–504

```
499 Объявляет — IOnlineSessionPtr SessionInt = Subsystem->GetSessionInterface();
500 Если (SessionInt.IsValid())
502   Вызывает SessionInt->TriggerOnCreateSessionCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-556202"></a>

## FOnlineAsyncTaskSteamUpdateServer::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 509 · function

```
FString FOnlineAsyncTaskSteamUpdateServer::ToString() const
```

AST · строки 509–514

```
511 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamUpdateServer bWasSuccessful: %d Session: %s"), WasSuccessful(), *SessionName.ToString())
```

<a id="sym-556203"></a>

## FOnlineAsyncTaskSteamUpdateServer::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 520 · function

```
void FOnlineAsyncTaskSteamUpdateServer::Tick()
```

AST · строки 520–553

```
522 Объявляет — FOnlineSessionSteamPtr SessionInt = StaticCastSharedPtr<FOnlineSessionSteam>(Subsystem->GetSessionInterface());
523 Объявляет — FNamedOnlineSession* Session = SessionInt->GetNamedSession(SessionName);
524 Если (Session)
526   Объявляет — bool bUsesPresence = Session->SessionSettings.bUsesPresence;
527   Если (bUsesPresence != NewSessionSettings.bUsesPresence)
529     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't change presence settings on existing session %s, ignoring."), *SessionName.ToString())
532   Записывает в Session->SessionSettings значение NewSessionSettings
533   Записывает в Session->SessionSettings.bUsesPresence значение bUsesPresence
535   Ветка препроцессора — #if WITH_ENGINE
536     Если (bUpdateOnlineData)
538       Объявляет — UWorld* World = GetWorldForOnline(Subsystem->GetInstanceName());
541       Вызывает UpdatePublishedSettings(World, Session)
545   Записывает в bWasSuccessful значение true
547 Иначе
549   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No session %s found to update with Steam backend"), *SessionName.ToString())
552 Записывает в bIsComplete значение true
```

<a id="sym-556204"></a>

## FOnlineAsyncTaskSteamUpdateServer::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 558 · function

```
void FOnlineAsyncTaskSteamUpdateServer::TriggerDelegates()
```

AST · строки 558–565

```
560 Объявляет — IOnlineSessionPtr SessionInt = Subsystem->GetSessionInterface();
561 Если (SessionInt.IsValid())
563   Вызывает SessionInt->TriggerOnUpdateSessionCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-556205"></a>

## FOnlineAsyncTaskSteamLogoffServer::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 570 · function

```
FString FOnlineAsyncTaskSteamLogoffServer::ToString() const
```

AST · строки 570–573

```
572 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamLogoffServer bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-556206"></a>

## FOnlineAsyncTaskSteamLogoffServer::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 579 · function

```
void FOnlineAsyncTaskSteamLogoffServer::Tick()
```

AST · строки 579–611

```
581 Если (!bInit)
585   Вызывает SteamGameServer()->SetAdvertiseServerActive(false)
586   Вызывает SteamGameServer()->LogOff()
587   Записывает в bInit значение true
591 Объявляет — FOnlineSessionSteamPtr SessionInt = StaticCastSharedPtr<FOnlineSessionSteam>(Subsystem->GetSessionInterface());
592 Если (!SessionInt->bSteamworksGameServerConnected && !SessionInt->GameServerSteamId.IsValid())
594   Записывает в bIsComplete значение true
595   Записывает в bWasSuccessful значение true
597 Иначе
600   Объявляет — float AsyncTimeout = ASYNC_TASK_TIMEOUT;
601   Вызывает GConfig->GetFloat(TEXT("OnlineSubsystemSteam"), TEXT("OnlineAsyncTaskSteamLogoffServerTimeout"), AsyncTimeout, GEngineIni)
603   Если (GetElapsedTime() >= AsyncTimeout)
605     Записывает в SessionInt->bSteamworksGameServerConnected значение false
606     Записывает в SessionInt->GameServerSteamId значение NULL
607     Записывает в bIsComplete значение true
608     Записывает в bWasSuccessful значение false
```

<a id="sym-556207"></a>

## FPendingSearchResultSteam::FillSessionFromServerRules

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 618 · function

```
bool FPendingSearchResultSteam::FillSessionFromServerRules()
```

AST · строки 618–739

```
620 Объявляет — bool bSuccess = true;
623 Объявляет — TSharedPtr<FOnlineSessionInfoSteam> SessionInfo = MakeShareable(new FOnlineSessionInfoSteam(ESteamSession::AdvertisedSessionClient, *ServerId));
624 Объявляет — TSharedRef<FInternetAddrSteam> SteamP2PAddr = MakeShareable(new FInternetAddrSteam);
626 Объявляет — FOnlineSession* Session = &PendingSearchResult.Session;
629 Объявляет — int32 KeysFound = 0;
630 Объявляет — int32 SteamAddrKeysFound = 0;
632 Цикл — for (FSteamSessionKeyValuePairs::TConstIterator It(ServerRules); It; ++It)
644   Если (FCStringAnsi::Stricmp(TCHAR_TO_ANSI(*It.Key()), STEAMKEY_SESSIONFLAGS) == 0)
646     Объявляет — int32 BitShift = 0;
647     Объявляет — int32 SessionFlags = FCString::Atoi(*It.Value());
648     Записывает в Session->SessionSettings.bShouldAdvertise значение (SessionFlags & (1 << BitShift++)) ? true : false
649     Записывает в Session->SessionSettings.bAllowJoinInProgress значение (SessionFlags & (1 << BitShift++)) ? true : false
650     Записывает в Session->SessionSettings.bIsLANMatch значение (SessionFlags & (1 << BitShift++)) ? true : false
651     Записывает в Session->SessionSettings.bIsDedicated значение (SessionFlags & (1 << BitShift++)) ? true : false
652     Записывает в Session->SessionSettings.bUsesStats значение (SessionFlags & (1 << BitShift++)) ? true : false
653     Записывает в Session->SessionSettings.bAllowInvites значение (SessionFlags & (1 << BitShift++)) ? true : false
654     Записывает в Session->SessionSettings.bUsesPresence значение (SessionFlags & (1 << BitShift++)) ? true : false
655     Записывает в Session->SessionSettings.bAllowJoinViaPresence значение (SessionFlags & (1 << BitShift++)) ? true : false
656     Записывает в Session->SessionSettings.bAllowJoinViaPresenceFriendsOnly значение (SessionFlags & (1 << BitShift++)) ? true : false
657     Записывает в Session->SessionSettings.bAntiCheatProtected значение (SessionFlags & (1 << BitShift++)) ? true : false
658     Операция — KeysFound++
660   Иначе
660     Если (FCStringAnsi::Stricmp(TCHAR_TO_ANSI(*It.Key()), STEAMKEY_OWNINGUSERID) == 0)
662       Объявляет — uint64 UniqueId = FCString::Atoi64(*It.Value());
663       Если (UniqueId != 0)
665         Записывает в Session->OwningUserId значение FUniqueNetIdSteam::Create(UniqueId)
666         Операция — KeysFound++
669     Иначе
669       Если (FCStringAnsi::Stricmp(TCHAR_TO_ANSI(*It.Key()), STEAMKEY_OWNINGUSERNAME) == 0)
671         Если (FCString::Strlen(*It.Value()) > 0)
673           Записывает в Session->OwningUserName значение It.Value()
674           Операция — KeysFound++
677       Иначе
677         Если (FCStringAnsi::Stricmp(TCHAR_TO_ANSI(*It.Key()), STEAMKEY_CONNECTIONMETHOD) == 0)
679           Записывает в SessionInfo->ConnectionMethod значение ToConnectionMethod(It.Value())
680           Операция — ++KeysFound
692         Иначе
692           Если (FCStringAnsi::Stricmp(TCHAR_TO_ANSI(*It.Key()), STEAMKEY_P2PADDR) == 0)
694             Объявляет — FString KeyValue = It.Value();
696             Вызывает KeyValue.RemoveFromStart(STEAM_URL_PREFIX)
698             Объявляет — uint64 SteamAddr = FCString::Atoi64(*KeyValue);
699             Если (SteamAddr != 0)
701               Вызывает SteamP2PAddr->SetSteamID(CSteamID(SteamAddr))
702               Операция — SteamAddrKeysFound++
705           Иначе
705             Если (FCStringAnsi::Stricmp(TCHAR_TO_ANSI(*It.Key()), STEAMKEY_P2PPORT) == 0)
707               Объявляет — int32 Port = FCString::Atoi(*It.Value());
708               Вызывает SteamP2PAddr->SetPort(Port)
709               Операция — SteamAddrKeysFound++
711             Иначе
713               Объявляет — FName NewKey;
714               Объявляет — FOnlineSessionSetting NewSetting;
715               Если (SteamKeyToSessionSetting(*It.Key(), TCHAR_TO_ANSI(*It.Value()), NewKey, NewSetting))
717                 Вызывает Session->SessionSettings.Set(NewKey, NewSetting)
719               Иначе
721                 Записывает в bSuccess значение false
722                 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to parse setting from key %s value %s"), *It.Key(), *It.Value())
729 Если (bSuccess && (KeysFound == STEAMKEY_NUMREQUIREDSERVERKEYS) && (SteamAddrKeysFound == 2 || (HostAddr.IsValid() && HostAddr->IsValid())))
731   Записывает в SessionInfo->HostAddr значение HostAddr
732   Записывает в SessionInfo->SteamP2PAddr значение SteamP2PAddr
734   Записывает в Session->SessionInfo значение SessionInfo
735   Возвращает true
738 Возвращает false
```

<a id="sym-556208"></a>

## FPendingSearchResultSteam::RulesResponded

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 745 · function

```
void FPendingSearchResultSteam::RulesResponded(const char * pchRule,const char * pchValue)
```

AST · строки 745–750

```
747 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Rules response %s %s"), UTF8_TO_TCHAR(pchRule), UTF8_TO_TCHAR(pchValue))
748 Записывает в ParentQuery->ElapsedTime значение 0.0f
749 Вызывает ServerRules.Add(UTF8_TO_TCHAR(pchRule), UTF8_TO_TCHAR(pchValue))
```

<a id="sym-556209"></a>

## FPendingSearchResultSteam::RulesFailedToRespond

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 755 · function

```
void FPendingSearchResultSteam::RulesFailedToRespond()
```

AST · строки 755–760

```
757 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Rules failed to respond for server"))
758 Записывает в ParentQuery->ElapsedTime значение 0.0f
759 Вызывает RemoveSelf()
```

<a id="sym-556210"></a>

## FPendingSearchResultSteam::RulesRefreshComplete

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 766 · function

```
void FPendingSearchResultSteam::RulesRefreshComplete()
```

AST · строки 766–789

```
768 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Rules refresh complete"))
769 Записывает в ParentQuery->ElapsedTime значение 0.0f
772 Объявляет — FOnlineSessionSteamPtr SessionInt = StaticCastSharedPtr<FOnlineSessionSteam>(ParentQuery->Subsystem->GetSessionInterface());
773 Если (SessionInt.IsValid() && SessionInt->CurrentSessionSearch.IsValid() && SessionInt->CurrentSessionSearch->SearchState == EOnlineAsyncTaskState::InProgress)
775   Если (FillSessionFromServerRules())
778     Объявляет — FOnlineSessionSearchResult* SearchResult = new (ParentQuery->SearchSettings->SearchResults) FOnlineSessionSearchResult(PendingSearchResult);
779     Записывает в SearchResult->Session.SessionInfo значение PendingSearchResult.Session.SessionInfo
780     Если (!SearchResult->IsValid())
783       Вызывает ParentQuery->SearchSettings->SearchResults.RemoveAtSwap(ParentQuery->SearchSettings->SearchResults.Num() - 1)
788 Вызывает RemoveSelf()
```

<a id="sym-556211"></a>

## FPendingSearchResultSteam::RemoveSelf

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 794 · function

```
void FPendingSearchResultSteam::RemoveSelf()
```

AST · строки 794–804

```
796 Цикл — for (int32 SearchIdx=0; SearchIdx< ParentQuery->PendingSearchResults.Num(); SearchIdx++)
798   Если (ParentQuery->PendingSearchResults[SearchIdx].ServerId == ServerId)
800     Вызывает ParentQuery->PendingSearchResults.RemoveAtSwap(SearchIdx)
801     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-556212"></a>

## FPendingSearchResultSteam::CancelQuery

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 809 · function

```
void FPendingSearchResultSteam::CancelQuery()
```

AST · строки 809–816

```
811 Если (ServerQueryHandle != HSERVERQUERY_INVALID)
813   Вызывает SteamMatchmakingServers()->CancelServerQuery(ServerQueryHandle)
814   Записывает в ServerQueryHandle значение HSERVERQUERY_INVALID
```

<a id="sym-556213"></a>

## FOnlineAsyncTaskSteamFindServerBase::CreateQuery

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 830 · function

```
void FOnlineAsyncTaskSteamFindServerBase::CreateQuery(MatchMakingKeyValuePair_t ** OutFilter,int32 & NumFilters)
```

AST · строки 830–993

```
833 Объявляет — FOnlineSearchSettings TempSearchSettings = SearchSettings->QuerySettings;
836 Объявляет — int32 MaxFilters = TempSearchSettings.SearchParams.Num() + 1;
838 Записывает в *OutFilter значение new MatchMakingKeyValuePair_t[MaxFilters]
839 Объявляет — MatchMakingKeyValuePair_t* Filters = *OutFilter;
841 Объявляет — int32 KeySize = sizeof(Filters[0].m_szKey);
842 Объявляет — int32 ValueSize = sizeof(Filters[0].m_szValue);
844 Записывает в NumFilters значение 0
846 Вызывает FCStringAnsi::Strncpy(Filters[NumFilters].m_szKey, "gamedir", KeySize)
847 Вызывает FCStringAnsi::Strncpy(Filters[NumFilters].m_szValue, UE_PROJECT_STEAMGAMEDIR, ValueSize)
848 Операция — NumFilters++
850 Объявляет — FString MapName;
851 Если (TempSearchSettings.Get(SETTING_MAPNAME, MapName) && !MapName.IsEmpty())
854   Вызывает FCStringAnsi::Strncpy(Filters[NumFilters].m_szKey, "map", KeySize)
855   Вызывает FCStringAnsi::Strncpy(Filters[NumFilters].m_szValue, TCHAR_TO_ANSI(*MapName), ValueSize)
856   Операция — NumFilters++
858 Вызывает TempSearchSettings.SearchParams.Remove(SETTING_MAPNAME)
860 Объявляет — FString HostIp;
861 Если (TempSearchSettings.Get(SEARCH_STEAM_HOSTIP, HostIp) && !HostIp.IsEmpty())
864   Вызывает FCStringAnsi::Strncpy(Filters[NumFilters].m_szKey, "gameaddr", KeySize)
865   Вызывает FCStringAnsi::Strncpy(Filters[NumFilters].m_szValue, TCHAR_TO_ANSI(*HostIp), ValueSize)
866   Операция — NumFilters++
868 Вызывает TempSearchSettings.SearchParams.Remove(SEARCH_STEAM_HOSTIP)
870 Объявляет — int32 DedicatedOnly = 0;
871 Если (TempSearchSettings.Get(SEARCH_DEDICATED_ONLY, DedicatedOnly) && DedicatedOnly != 0)
874   Вызывает FCStringAnsi::Strncpy(Filters[NumFilters].m_szKey, "dedicated", KeySize)
875   Вызывает FCStringAnsi::Strncpy(Filters[NumFilters].m_szValue, "true", ValueSize)
876   Операция — NumFilters++
878 Вызывает TempSearchSettings.SearchParams.Remove(SEARCH_DEDICATED_ONLY)
880 Объявляет — int32 SecureOnly = 0;
881 Если (TempSearchSettings.Get(SEARCH_SECURE_SERVERS_ONLY, SecureOnly) && SecureOnly != 0)
884   Вызывает FCStringAnsi::Strncpy(Filters[NumFilters].m_szKey, "secure", KeySize)
885   Вызывает FCStringAnsi::Strncpy(Filters[NumFilters].m_szValue, "true", ValueSize)
886   Операция — NumFilters++
888 Вызывает TempSearchSettings.SearchParams.Remove(SEARCH_SECURE_SERVERS_ONLY)
890 Объявляет — int32 EmptyOnly = 0;
891 Если (TempSearchSettings.Get(SEARCH_EMPTY_SERVERS_ONLY, EmptyOnly) && EmptyOnly != 0)
894   Вызывает FCStringAnsi::Strncpy(Filters[NumFilters].m_szKey, "noplayers", KeySize)
895   Вызывает FCStringAnsi::Strncpy(Filters[NumFilters].m_szValue, "true", ValueSize)
896   Операция — NumFilters++
898 Вызывает TempSearchSettings.SearchParams.Remove(SEARCH_EMPTY_SERVERS_ONLY)
902 Завершает вызов без значения
903 Ветка препроцессора — #if 0
909   Если (NumFilters <= MaxFilters)
912     Объявляет — TArray<FString> Clauses;
913     Объявляет — FString CurrentClause;
914     Цикл — for (FSearchParams::TConstIterator It(TempSearchSettings.SearchParams); It; ++It)
916       Объявляет — const FName Key = It.Key();
917       Объявляет — const FOnlineSessionSearchParam& SearchParam = It.Value();
919       Объявляет — FString KeyStr;
920       Если (SessionKeyToSteamKey(Key, SearchParam.Data, KeyStr))
922         Если (SearchParam.ComparisonOp == EOnlineComparisonOp::Equals)
924           Объявляет — FString NewParam = FString::Printf(TEXT("%s:%s"), *KeyStr, *SearchParam.Data.ToString());
925           Если (NewParam.Len() <= ValueSize)
927             Если (NewParam.Len() + CurrentClause.Len() < ValueSize)
929               Если (CurrentClause.IsEmpty())
931                 Записывает в CurrentClause значение NewParam
933               Иначе
936                 Записывает в CurrentClause значение CurrentClause + "," + NewParam
939             Иначе
942               Вызывает Clauses.Add(CurrentClause)
943               Записывает в CurrentClause значение NewParam
946           Иначе
948             Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Skipping search clause due to size: %s"), *NewParam)
955     Если (!CurrentClause.IsEmpty())
957       Вызывает Clauses.Add(CurrentClause)
960     Если (Clauses.Num() > 0)
963       Если (NumFilters + Clauses.Num() + (Clauses.Num() > 1 ? 1 : 0) <= MaxFilters)
965         Если (Clauses.Num() > 1)
968           Вызывает FCStringAnsi::Strncpy(Filters[NumFilters].m_szKey, "and", KeySize)
969           Вызывает FCStringAnsi::Strncpy(Filters[NumFilters].m_szValue, TCHAR_TO_UTF8(*FString::FromInt(Clauses.Num())), ValueSize)
970           Операция — NumFilters++
972           Цикл — for (int32 ClauseIdx=0; ClauseIdx < Clauses.Num(); ClauseIdx++)
976             Вызывает FCStringAnsi::Strncpy(Filters[NumFilters].m_szKey, "gamedataand", KeySize)
977             Вызывает FCStringAnsi::Strncpy(Filters[NumFilters].m_szValue, TCHAR_TO_UTF8(*Clauses[ClauseIdx]), ValueSize)
978             Операция — NumFilters++
981         Иначе
985           Вызывает FCStringAnsi::Strncpy(Filters[NumFilters].m_szKey, "gamedataand", KeySize)
986           Вызывает FCStringAnsi::Strncpy(Filters[NumFilters].m_szValue, TCHAR_TO_UTF8(*Clauses[0]), ValueSize)
987           Операция — NumFilters++
```

<a id="sym-556214"></a>

## FOnlineAsyncTaskSteamFindServerBase::ParseSearchResult

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 1004 · function

```
void FOnlineAsyncTaskSteamFindServerBase::ParseSearchResult(class gameserveritem_t * ServerDetails)
```

AST · строки 1004–1071

```
1006 Ветка препроцессора — #if WITH_ENGINE
1007   Объявляет — TSharedRef<FInternetAddr> ServerAddr = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr();
1009   Вызывает ServerAddr->SetIp(ServerDetails->m_NetAdr.GetIP())
1010   Вызывает ServerAddr->SetPort(ServerDetails->m_NetAdr.GetConnectionPort())
1011   Объявляет — int32 ServerQueryPort = ServerDetails->m_NetAdr.GetQueryPort();
1013   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Server response IP:%s"), *ServerAddr->ToString(false))
1014   Если (ServerDetails->m_bHadSuccessfulResponse)
1016     Объявляет — FString GameTags(UTF8_TO_TCHAR(ServerDetails->m_szGameTags));
1019     Объявляет — int32 ServerBuildId = 0;
1020     Объявляет — int32 BuildUniqueId = GetBuildUniqueId();
1022     Объявляет — TArray<FString> TagArray;
1023     Вызывает GameTags.ParseIntoArray(TagArray, TEXT(","), true)
1024     Если (TagArray.Num() > 0 && TagArray[0].StartsWith(STEAMKEY_BUILDUNIQUEID))
1026       Записывает в ServerBuildId значение FCString::Atoi(*TagArray[0].Mid(UE_ARRAY_COUNT(STEAMKEY_BUILDUNIQUEID)))
1029     Если (ServerBuildId == BuildUniqueId)
1032       Объявляет — FPendingSearchResultSteam* NewPendingSearch = new FPendingSearchResultSteam(this);
1033       Вызывает PendingSearchResults.Add(NewPendingSearch)
1034       Записывает в NewPendingSearch->ServerId значение FUniqueNetIdSteam::Create(ServerDetails->m_steamID)
1035       Записывает в NewPendingSearch->HostAddr значение ServerAddr
1038       Объявляет — FOnlineSessionSearchResult* NewSearchResult = &NewPendingSearch->PendingSearchResult;
1039       Записывает в NewSearchResult->PingInMs значение FMath::Clamp(ServerDetails->m_nPing, 0, MAX_QUERY_PING)
1042       Объявляет — FOnlineSession* NewSession = &NewSearchResult->Session;
1045       Записывает в NewSession->OwningUserName значение UTF8_TO_TCHAR(ServerDetails->GetName())
1047       Записывает в NewSession->NumOpenPublicConnections значение ServerDetails->m_nMaxPlayers - ServerDetails->m_nPlayers
1048       Записывает в NewSession->NumOpenPrivateConnections значение 0
1051       Записывает в NewSession->SessionSettings.NumPublicConnections значение ServerDetails->m_nMaxPlayers
1052       Записывает в NewSession->SessionSettings.NumPrivateConnections значение 0
1053       Записывает в NewSession->SessionSettings.bAntiCheatProtected значение ServerDetails->m_bSecure ? true : false
1054       Вызывает NewSession->SessionSettings.Set(SETTING_MAPNAME, FString(UTF8_TO_TCHAR(ServerDetails->m_szMap)), EOnlineDataAdvertisementType::ViaOnlineService)
1057       Записывает в NewPendingSearch->ServerQueryHandle значение SteamMatchmakingServersPtr->ServerRules(ServerDetails->m_NetAdr.GetIP(), ServerQueryPort, NewPendingSearch)
1058       Если (NewPendingSearch->ServerQueryHandle == HSERVERQUERY_INVALID)
1061         Вызывает PendingSearchResults.RemoveAtSwap(PendingSearchResults.Num() - 1)
1064     Иначе
1066       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Removed incompatible build: ServerBuildUniqueId = 0x%08x, GetBuildUniqueId() = 0x%08x"), ServerBuildId, BuildUniqueId)
```

<a id="sym-556215"></a>

## FOnlineAsyncTaskSteamFindServerBase::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 1077 · function

```
void FOnlineAsyncTaskSteamFindServerBase::Tick()
```

AST · строки 1077–1160

```
1079 Объявляет — ISteamUtils* SteamUtilsPtr = SteamUtils();
1080 Вызывает check(SteamUtilsPtr)
1082 Если (!bInit)
1084   Записывает в SteamMatchmakingServersPtr значение SteamMatchmakingServers()
1085   Вызывает check(SteamMatchmakingServersPtr)
1087   Объявляет — int32 NumFilters = 0;
1088   Объявляет — MatchMakingKeyValuePair_t* Filters = NULL;
1089   Вызывает CreateQuery(&Filters, NumFilters)
1091   Ветка препроцессора — #if DEBUG_STEAM_FILTERS
1092     Цикл — for (int32 FilterIdx=0; FilterIdx<NumFilters; FilterIdx++)
1094       Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT(" \"%s\" \"%s\" "), UTF8_TO_TCHAR(Filters[FilterIdx].m_szKey), UTF8_TO_TCHAR(Filters[FilterIdx].m_szValue))
1098   Если (SearchSettings->MaxSearchResults <= 0)
1100     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineAsyncTaskSteamFindServerBase::Tick - SearchSettings->MaxSearchResults should be greater than 0, but it is currently %d. No search results will be found."), SearchSettings->MaxSearchResults)
1103   Если (SearchSettings->bIsLanQuery)
1105     Записывает в ServerListRequestHandle значение SteamMatchmakingServersPtr->RequestLANServerList(Subsystem->GetSteamAppId(), this)
1107   Иначе
1109     Записывает в ServerListRequestHandle значение SteamMatchmakingServersPtr->RequestInternetServerList(Subsystem->GetSteamAppId(), &Filters, NumFilters, this)
1112   Если (ServerListRequestHandle == NULL)
1115     Записывает в bIsComplete значение true
1116     Записывает в bWasSuccessful значение false
1120   Вызывает PendingSearchResults.Empty(SearchSettings->MaxSearchResults)
1122   Операция — delete [] Filters
1123   Записывает в bInit значение true
1126 Обновляет ElapsedTime операцией += с 1.0f/16.0f
1129 Объявляет — bool bReachedSearchLimit = (SearchSettings->SearchResults.Num() >= SearchSettings->MaxSearchResults) ? true : false;
1131 Объявляет — float AsyncTimeout = ASYNC_TASK_TIMEOUT;
1132 Вызывает GConfig->GetFloat(TEXT("OnlineSubsystemSteam"), TEXT("OnlineAsyncTaskSteamFindServerBaseTimeout"), AsyncTimeout, GEngineIni)
1134 Объявляет — bool bTimedOut = (ElapsedTime >= AsyncTimeout) ? true : false;
1136 Объявляет — bool bServerSearchComplete = (bServerRefreshComplete && PendingSearchResults.Num() == 0) ? true : false;
1137 Если ( bReachedSearchLimit || bTimedOut || bServerSearchComplete)
1139   Записывает в bIsComplete значение true
1140   Записывает в bWasSuccessful значение true
1143 Если (bIsComplete)
1146   Если (ServerListRequestHandle != NULL)
1148     Вызывает SteamMatchmakingServersPtr->CancelQuery(ServerListRequestHandle)
1149     Вызывает SteamMatchmakingServersPtr->ReleaseRequest(ServerListRequestHandle)
1150     Записывает в ServerListRequestHandle значение NULL
1154   Цикл — for (int32 PendingIdx=0; PendingIdx<PendingSearchResults.Num(); ++PendingIdx)
1156     Вызывает PendingSearchResults[PendingIdx].CancelQuery()
1158   Вызывает PendingSearchResults.Empty()
```

<a id="sym-556216"></a>

## FOnlineAsyncTaskSteamFindServerBase::ServerResponded

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 1165 · function

```
void FOnlineAsyncTaskSteamFindServerBase::ServerResponded(HServerListRequest Request,int iServer)
```

AST · строки 1165–1178

```
1167 Записывает в ElapsedTime значение 0.0f
1169 Объявляет — gameserveritem_t* Server = SteamMatchmakingServersPtr->GetServerDetails(Request, iServer);
1170 Если (Server != NULL)
1173   Если (!Server->m_bDoNotRefresh && Server->m_nAppID == SteamUtils()->GetAppID())
1175     Вызывает ParseSearchResult(Server)
```

<a id="sym-556217"></a>

## FOnlineAsyncTaskSteamFindServerBase::ServerFailedToRespond

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 1183 · function

```
void FOnlineAsyncTaskSteamFindServerBase::ServerFailedToRespond(HServerListRequest Request,int iServer)
```

AST · строки 1183–1206

```
1185 Ветка препроцессора — #if WITH_ENGINE
1186   Записывает в ElapsedTime значение 0.0f
1188   Объявляет — gameserveritem_t* Server = SteamMatchmakingServersPtr->GetServerDetails(Request, iServer);
1189   Если (Server != NULL)
1191     Объявляет — TSharedRef<FInternetAddr> ServerAddr = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr();
1192     Объявляет — int32 ServerQueryPort = 0;
1194     Вызывает ServerAddr->SetIp(Server->m_NetAdr.GetIP())
1195     Вызывает ServerAddr->SetPort(Server->m_NetAdr.GetConnectionPort())
1196     Записывает в ServerQueryPort значение Server->m_NetAdr.GetQueryPort()
1198     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to respond IP:%s"), *ServerAddr->ToString(false))
1201     Если (Server->m_nAppID == SteamUtils()->GetAppID())
```

<a id="sym-556218"></a>

## FOnlineAsyncTaskSteamFindServerBase::RefreshComplete

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 1211 · function

```
void FOnlineAsyncTaskSteamFindServerBase::RefreshComplete(HServerListRequest Request,EMatchMakingServerResponse Response)
```

AST · строки 1211–1216

```
1213 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Server query complete %s"), *SteamMatchMakingServerResponseString(Response))
1214 Записывает в bServerRefreshComplete значение true
1215 Записывает в ElapsedTime значение 0.0f
```

<a id="sym-556219"></a>

## FOnlineAsyncTaskSteamFindServerBase::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 1222 · function

```
void FOnlineAsyncTaskSteamFindServerBase::Finalize()
```

AST · строки 1222–1240

```
1224 Объявляет — FOnlineSessionSteamPtr SessionInt = StaticCastSharedPtr<FOnlineSessionSteam>(Subsystem->GetSessionInterface());
1226 Записывает в SearchSettings->SearchState значение bWasSuccessful ? EOnlineAsyncTaskState::Done : EOnlineAsyncTaskState::Failed
1227 Если (bWasSuccessful)
1229   Если (SearchSettings->SearchResults.Num() > 0)
1232     Вызывает SearchSettings->SortSearchResults()
1236 Если (SessionInt->CurrentSessionSearch.IsValid() && SearchSettings == SessionInt->CurrentSessionSearch)
1238   Записывает в SessionInt->CurrentSessionSearch значение NULL
```

<a id="sym-556220"></a>

## FOnlineAsyncTaskSteamFindServerForInviteSession::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 1245 · function

```
FString FOnlineAsyncTaskSteamFindServerForInviteSession::ToString() const
```

AST · строки 1245–1248

```
1247 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamFindServerForInvite bWasSuccessful: %d Results: %d"), WasSuccessful(), SearchSettings->SearchResults.Num())
```

<a id="sym-556221"></a>

## FOnlineAsyncTaskSteamFindServerForInviteSession::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 1254 · function

```
void FOnlineAsyncTaskSteamFindServerForInviteSession::TriggerDelegates()
```

AST · строки 1254–1268

```
1256 Если (FindServerInviteCompleteWithUserIdDelegates.IsBound() && LocalUserNum >= 0)
1258   Если (bWasSuccessful && SearchSettings->SearchResults.Num() > 0)
1260     Вызывает FindServerInviteCompleteWithUserIdDelegates.Broadcast(bWasSuccessful, LocalUserNum, FUniqueNetIdSteam::Create(SteamUser()->GetSteamID()), SearchSettings->SearchResults[0])
1262   Иначе
1264     Объявляет — FOnlineSessionSearchResult EmptyResult;
1265     Вызывает FindServerInviteCompleteWithUserIdDelegates.Broadcast(bWasSuccessful, LocalUserNum, FUniqueNetIdSteam::Create(SteamUser()->GetSteamID()), EmptyResult)
```

<a id="sym-556222"></a>

## FOnlineAsyncTaskSteamFindServerForFriendSession::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 1273 · function

```
FString FOnlineAsyncTaskSteamFindServerForFriendSession::ToString() const
```

AST · строки 1273–1276

```
1275 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamFindServerForFriend bWasSuccessful: %d Results: %d"), WasSuccessful(), SearchSettings->SearchResults.Num())
```

<a id="sym-556223"></a>

## FOnlineAsyncTaskSteamFindServerForFriendSession::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 1281 · function

```
void FOnlineAsyncTaskSteamFindServerForFriendSession::TriggerDelegates()
```

AST · строки 1281–1295

```
1283 Если (FindServerInviteCompleteDelegates.IsBound() && LocalUserNum >= 0)
1285   Если (bWasSuccessful && SearchSettings->SearchResults.Num() > 0)
1287     Вызывает FindServerInviteCompleteDelegates.Broadcast(LocalUserNum, bWasSuccessful, SearchSettings->SearchResults)
1289   Иначе
1291     Объявляет — TArray<FOnlineSessionSearchResult> EmptyResult;
1292     Вызывает FindServerInviteCompleteDelegates.Broadcast(LocalUserNum, bWasSuccessful, EmptyResult)
```

<a id="sym-556224"></a>

## FOnlineAsyncTaskSteamFindServers::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 1300 · function

```
FString FOnlineAsyncTaskSteamFindServers::ToString() const
```

AST · строки 1300–1303

```
1302 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamFindServers bWasSuccessful: %d Results: %d"), WasSuccessful(), SearchSettings->SearchResults.Num())
```

<a id="sym-556225"></a>

## FOnlineAsyncTaskSteamFindServers::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 1308 · function

```
void FOnlineAsyncTaskSteamFindServers::TriggerDelegates()
```

AST · строки 1308–1314

```
1310 Если (FindServersCompleteDelegates.IsBound())
1312   Вызывает FindServersCompleteDelegates.Broadcast(bWasSuccessful)
```

<a id="sym-556226"></a>

## FOnlineAsyncEventSteamInviteAccepted::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.cpp, строка 1320 · function

```
void FOnlineAsyncEventSteamInviteAccepted::Finalize()
```

AST · строки 1320–1365

```
1322 Объявляет — FOnlineSessionSteamPtr SessionInt = StaticCastSharedPtr<FOnlineSessionSteam>(Subsystem->GetSessionInterface());
1323 Если (SessionInt.IsValid() && !SessionInt->CurrentSessionSearch.IsValid())
1326   Объявляет — TSharedRef<FOnlineSessionSearch> SearchSettings = MakeShareable(new FOnlineSessionSearch());
1327   Записывает в SessionInt->CurrentSessionSearch значение SearchSettings
1328   Записывает в SessionInt->CurrentSessionSearch->SearchState значение EOnlineAsyncTaskState::InProgress
1330   Объявляет — TCHAR ParsedURL[1024];
1331   Если (!FParse::Value(*ConnectionURL, TEXT("SteamConnectIP="), ParsedURL, UE_ARRAY_COUNT(ParsedURL)))
1333     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineAsyncEventSteamInviteAccepted: Failed to parse connection URL"))
1334     Завершает вызов без значения
1338   Объявляет — int32 Port = 0;
1339   Объявляет — TCHAR* PortToken = FCString::Strchr(ParsedURL, ':');
1340   Если (PortToken)
1342     Записывает в Port значение FCString::Atoi(PortToken+1)
1343     Записывает в PortToken[0] значение '\0'
1346   Записывает в Port значение (Port > 0) ? Port : Subsystem->GetGameServerGamePort()
1349   Ветка препроцессора — #if WITH_ENGINE
1350     Объявляет — TSharedPtr<FInternetAddr> IpAddr = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetAddressFromString(ParsedURL);
1351     Если (IpAddr.IsValid())
1353       Вызывает SessionInt->CurrentSessionSearch->QuerySettings.Set(FName(SEARCH_STEAM_HOSTIP), IpAddr->ToString(false), EOnlineComparisonOp::Equals)
1354       Объявляет — FOnlineAsyncTaskSteamFindServerForInviteSession* NewTask = new FOnlineAsyncTaskSteamFindServerForInviteSession(Subsystem, SearchSettings, LocalUserNum, SessionInt->OnSessionUserInviteAcceptedDelegates);
1355       Вызывает Subsystem->QueueAsyncTask(NewTask)
1357     Ветка препроцессора — #else //WITH_ENGINE
1358       Вызывает ensure(false)
1361 Иначе
1363   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Invalid session or search already in progress when accepting invite.  Ignoring invite request."))
```

<a id="sym-556227"></a>

## FOnlineAsyncTaskSteamCreateServer::FOnlineAsyncTaskSteamCreateServer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 27 · prototype

```
FOnlineAsyncTaskSteamCreateServer::FOnlineAsyncTaskSteamCreateServer()
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-556228"></a>

## FOnlineAsyncTaskSteamCreateServer::FOnlineAsyncTaskSteamCreateServer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 31 · function

```
FOnlineAsyncTaskSteamCreateServer::FOnlineAsyncTaskSteamCreateServer(class FOnlineSubsystemSteam * InSubsystem,FName InSessionName)
```

AST · строки 31–36

```
31 Инициализирует — : FOnlineAsyncTaskSteam(InSubsystem, k_uAPICallInvalid), bInit(false), SessionName(InSessionName)
35 Пустое тело функции.
```

<a id="sym-556229"></a>

## FOnlineAsyncTaskSteamCreateServer::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 41 · prototype

```
FString FOnlineAsyncTaskSteamCreateServer::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556198)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-556230"></a>

## FOnlineAsyncTaskSteamCreateServer::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 47 · prototype

```
void FOnlineAsyncTaskSteamCreateServer::Tick()
```

[Разбор связанной реализации](symbols-0557.md#sym-556199)

Комментарий исходника

```
Give the async task time to do its work
Can only be called on the async task manager thread
```

<a id="sym-556231"></a>

## FOnlineAsyncTaskSteamCreateServer::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 53 · prototype

```
void FOnlineAsyncTaskSteamCreateServer::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556200)

Комментарий исходника

```
Give the async task a chance to marshal its data back to the game thread
Can only be called on the game thread by the async task manager
```

<a id="sym-556232"></a>

## FOnlineAsyncTaskSteamCreateServer::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 58 · prototype

```
void FOnlineAsyncTaskSteamCreateServer::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556201)

Комментарий исходника

```
Async task is given a chance to trigger it's delegates
```

<a id="sym-556233"></a>

## FOnlineAsyncTaskSteamUpdateServer::FOnlineAsyncTaskSteamUpdateServer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 76 · function

```
FOnlineAsyncTaskSteamUpdateServer::FOnlineAsyncTaskSteamUpdateServer()
```

AST · строки 76–80

```
76 Инициализирует — : SessionName(NAME_None), bUpdateOnlineData(false)
79 Пустое тело функции.
```

<a id="sym-556234"></a>

## FOnlineAsyncTaskSteamUpdateServer::FOnlineAsyncTaskSteamUpdateServer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 85 · function

```
FOnlineAsyncTaskSteamUpdateServer::FOnlineAsyncTaskSteamUpdateServer(class FOnlineSubsystemSteam * InSubsystem,FName InSessionName,bool bInUpdateOnlineData,const FOnlineSessionSettings & InNewSessionSettings)
```

AST · строки 85–91

```
85 Инициализирует — : FOnlineAsyncTaskSteam(InSubsystem, k_uAPICallInvalid), SessionName(InSessionName), NewSessionSettings(InNewSessionSettings), bUpdateOnlineData(bInUpdateOnlineData)
90 Пустое тело функции.
```

<a id="sym-556235"></a>

## FOnlineAsyncTaskSteamUpdateServer::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 96 · prototype

```
FString FOnlineAsyncTaskSteamUpdateServer::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556202)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-556236"></a>

## FOnlineAsyncTaskSteamUpdateServer::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 102 · prototype

```
void FOnlineAsyncTaskSteamUpdateServer::Tick()
```

[Разбор связанной реализации](symbols-0557.md#sym-556203)

Комментарий исходника

```
Give the async task time to do its work
Can only be called on the async task manager thread
```

<a id="sym-556237"></a>

## FOnlineAsyncTaskSteamUpdateServer::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 107 · prototype

```
void FOnlineAsyncTaskSteamUpdateServer::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556204)

Комментарий исходника

```
Async task is given a chance to trigger it's delegates
```

<a id="sym-556238"></a>

## FOnlineAsyncTaskSteamLogoffServer::FOnlineAsyncTaskSteamLogoffServer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 123 · function

```
FOnlineAsyncTaskSteamLogoffServer::FOnlineAsyncTaskSteamLogoffServer()
```

AST · строки 123–127

```
123 Инициализирует — : bInit(false), SessionName(NAME_None)
126 Пустое тело функции.
```

<a id="sym-556239"></a>

## FOnlineAsyncTaskSteamLogoffServer::FOnlineAsyncTaskSteamLogoffServer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 132 · function

```
FOnlineAsyncTaskSteamLogoffServer::FOnlineAsyncTaskSteamLogoffServer(class FOnlineSubsystemSteam * InSubsystem,FName InSessionName)
```

AST · строки 132–137

```
132 Инициализирует — : FOnlineAsyncTaskSteam(InSubsystem, k_uAPICallInvalid), bInit(false), SessionName(InSessionName)
136 Пустое тело функции.
```

<a id="sym-556240"></a>

## FOnlineAsyncTaskSteamLogoffServer::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 142 · prototype

```
FString FOnlineAsyncTaskSteamLogoffServer::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556205)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-556241"></a>

## FOnlineAsyncTaskSteamLogoffServer::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 148 · prototype

```
void FOnlineAsyncTaskSteamLogoffServer::Tick()
```

[Разбор связанной реализации](symbols-0557.md#sym-556206)

Комментарий исходника

```
Give the async task time to do its work
Can only be called on the async task manager thread
```

<a id="sym-556242"></a>

## FPendingSearchResultSteam::FPendingSearchResultSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 159 · prototype

```
FPendingSearchResultSteam::FPendingSearchResultSteam()
```

Явное объявление · строки 159–159

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-556243"></a>

## FPendingSearchResultSteam::FillSessionFromServerRules

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 181 · prototype

```
bool FPendingSearchResultSteam::FillSessionFromServerRules()
```

[Разбор связанной реализации](symbols-0557.md#sym-556207)

Комментарий исходника

```
Fills in the proxy search result with all the rules returned by the aux query

@return true if session was successfully created, false otherwise
```

<a id="sym-556244"></a>

## FPendingSearchResultSteam::RemoveSelf

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 186 · prototype

```
void FPendingSearchResultSteam::RemoveSelf()
```

[Разбор связанной реализации](symbols-0557.md#sym-556211)

Комментарий исходника

```
Remove this search result from the parent's list of pending entries
```

<a id="sym-556245"></a>

## FPendingSearchResultSteam::FPendingSearchResultSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 191 · function

```
FPendingSearchResultSteam::FPendingSearchResultSteam(class FOnlineAsyncTaskSteamFindServerBase * InParentQuery)
```

AST · строки 191–197

```
191 Инициализирует — : ParentQuery(InParentQuery), ServerQueryHandle(HSERVERQUERY_INVALID), ServerId(FUniqueNetIdSteam::EmptyId())
195 Пустое тело функции.
```

<a id="sym-556246"></a>

## FPendingSearchResultSteam::~FPendingSearchResultSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 199 · function

```
FPendingSearchResultSteam::~FPendingSearchResultSteam()
```

Передаёт управление CancelQuery без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает CancelQuery()
```

<a id="sym-556247"></a>

## FPendingSearchResultSteam::RulesResponded

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 208 · prototype

```
void FPendingSearchResultSteam::RulesResponded(const char * pchRule,const char * pchValue)
```

[Разбор связанной реализации](symbols-0557.md#sym-556208)

Комментарий исходника

```
Got data on a rule on the server -- you'll get one of these per rule defined on
the server you are querying
```

<a id="sym-556248"></a>

## FPendingSearchResultSteam::RulesFailedToRespond

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 213 · prototype

```
void FPendingSearchResultSteam::RulesFailedToRespond()
```

[Разбор связанной реализации](symbols-0557.md#sym-556209)

Комментарий исходника

```
The server failed to respond to the request for rule details
```

<a id="sym-556249"></a>

## FPendingSearchResultSteam::RulesRefreshComplete

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 219 · prototype

```
void FPendingSearchResultSteam::RulesRefreshComplete()
```

[Разбор связанной реализации](symbols-0557.md#sym-556210)

Комментарий исходника

```
The server has finished responding to the rule details request 
(ie, you won't get any more RulesResponded callbacks)
```

<a id="sym-556250"></a>

## FPendingSearchResultSteam::CancelQuery

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 224 · prototype

```
void FPendingSearchResultSteam::CancelQuery()
```

[Разбор связанной реализации](symbols-0557.md#sym-556212)

Комментарий исходника

```
Cancel this rules request
```

<a id="sym-556251"></a>

## FOnlineAsyncTaskSteamFindServerBase::FOnlineAsyncTaskSteamFindServerBase

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 242 · function

```
FOnlineAsyncTaskSteamFindServerBase::FOnlineAsyncTaskSteamFindServerBase()
```

AST · строки 242–250

```
242 Инициализирует — : bInit(false), bServerRefreshComplete(false), SteamMatchmakingServersPtr(NULL), ElapsedTime(0.0f), SearchSettings(NULL), ServerListRequestHandle(NULL)
249 Пустое тело функции.
```

<a id="sym-556252"></a>

## FOnlineAsyncTaskSteamFindServerBase::FOnlineAsyncTaskSteamFindServerBase

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 265 · function

```
FOnlineAsyncTaskSteamFindServerBase::FOnlineAsyncTaskSteamFindServerBase(class FOnlineSubsystemSteam * InSubsystem,const TSharedPtr<class FOnlineSessionSearch> & InSearchSettings)
```

AST · строки 265–274

```
265 Инициализирует — : FOnlineAsyncTaskSteam(InSubsystem, k_uAPICallInvalid), bInit(false), bServerRefreshComplete(false), SteamMatchmakingServersPtr(NULL), ElapsedTime(0.0f), SearchSettings(InSearchSettings), ServerListRequestHandle(NULL)
273 Пустое тело функции.
```

<a id="sym-556253"></a>

## FOnlineAsyncTaskSteamFindServerBase::CreateQuery

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 282 · prototype

```
void FOnlineAsyncTaskSteamFindServerBase::CreateQuery(MatchMakingKeyValuePair_t ** OutFilter,int32 & NumFilters)
```

[Разбор связанной реализации](symbols-0557.md#sym-556213)

Комментарий исходника

```
Create the proper query for the server list based on the given search settings

@param OutFilter Steam structure containing the proper filters
@param NumFilters number of filters contained in the array above
```

<a id="sym-556254"></a>

## FOnlineAsyncTaskSteamFindServerBase::ParseSearchResult

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 289 · prototype

```
void FOnlineAsyncTaskSteamFindServerBase::ParseSearchResult(class gameserveritem_t * ServerDetails)
```

[Разбор связанной реализации](symbols-0557.md#sym-556214)

Комментарий исходника

```
Create a proxy search result from a server response, triggers additional rules query

@param ServerDetails Steam server details
```

<a id="sym-556255"></a>

## FOnlineAsyncTaskSteamFindServerBase::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 295 · prototype

```
void FOnlineAsyncTaskSteamFindServerBase::Tick()
```

[Разбор связанной реализации](symbols-0557.md#sym-556215)

Комментарий исходника

```
Give the async task time to do its work
Can only be called on the async task manager thread
```

<a id="sym-556256"></a>

## FOnlineAsyncTaskSteamFindServerBase::ServerResponded

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 300 · prototype

```
void FOnlineAsyncTaskSteamFindServerBase::ServerResponded(HServerListRequest Request,int iServer)
```

[Разбор связанной реализации](symbols-0557.md#sym-556216)

Комментарий исходника

```
Called by the SteamAPI when a server has successfully responded
```

<a id="sym-556257"></a>

## FOnlineAsyncTaskSteamFindServerBase::ServerFailedToRespond

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 305 · prototype

```
void FOnlineAsyncTaskSteamFindServerBase::ServerFailedToRespond(HServerListRequest Request,int iServer)
```

[Разбор связанной реализации](symbols-0557.md#sym-556217)

Комментарий исходника

```
Called by the SteamAPI when a server has failed to respond
```

<a id="sym-556258"></a>

## FOnlineAsyncTaskSteamFindServerBase::RefreshComplete

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 310 · prototype

```
void FOnlineAsyncTaskSteamFindServerBase::RefreshComplete(HServerListRequest Request,EMatchMakingServerResponse Response)
```

[Разбор связанной реализации](symbols-0557.md#sym-556218)

Комментарий исходника

```
Called by the SteamAPI when all server requests for the list have completed
```

<a id="sym-556259"></a>

## FOnlineAsyncTaskSteamFindServerBase::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 316 · prototype

```
void FOnlineAsyncTaskSteamFindServerBase::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556219)

Комментарий исходника

```
Give the async task a chance to marshal its data back to the game thread
Can only be called on the game thread by the async task manager
```

<a id="sym-556260"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 320 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnAsyncFindServerInviteCompleteWithNetId,const bool,const int32,FUniqueNetIdPtr,const class FOnlineSessionSearchResult &)
```

Явное объявление · строки 320–320

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAsyncFindServerInviteCompleteWithNetId,const bool,const int32,FUniqueNetIdPtr,const class FOnlineSessionSearchResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-556261"></a>

## FOnlineAsyncTaskSteamFindServerForInviteSession::FOnlineAsyncTaskSteamFindServerForInviteSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 332 · function

```
FOnlineAsyncTaskSteamFindServerForInviteSession::FOnlineAsyncTaskSteamFindServerForInviteSession(class FOnlineSubsystemSteam * InSubsystem,const TSharedPtr<class FOnlineSessionSearch> & InSearchSettings,int32 InLocalUserNum,FOnAsyncFindServerInviteCompleteWithNetId & InDelegates)
```

AST · строки 332–337

```
333 Инициализирует — : FOnlineAsyncTaskSteamFindServerBase(InSubsystem, InSearchSettings) , LocalUserNum(InLocalUserNum) , FindServerInviteCompleteWithUserIdDelegates(InDelegates)
336 Пустое тело функции.
```

<a id="sym-556262"></a>

## FOnlineAsyncTaskSteamFindServerForInviteSession::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 342 · prototype

```
FString FOnlineAsyncTaskSteamFindServerForInviteSession::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556220)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-556263"></a>

## FOnlineAsyncTaskSteamFindServerForInviteSession::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 347 · prototype

```
void FOnlineAsyncTaskSteamFindServerForInviteSession::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556221)

Комментарий исходника

```
Async task is given a chance to trigger it's delegates
```

<a id="sym-556264"></a>

## FOnlineAsyncTaskSteamFindServerForFriendSession::FOnlineAsyncTaskSteamFindServerForFriendSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 359 · function

```
FOnlineAsyncTaskSteamFindServerForFriendSession::FOnlineAsyncTaskSteamFindServerForFriendSession(class FOnlineSubsystemSteam * InSubsystem,const TSharedPtr<class FOnlineSessionSearch> & InSearchSettings,int32 InLocalUserNum,FOnFindFriendSessionComplete & InDelegates)
```

AST · строки 359–364

```
360 Инициализирует — : FOnlineAsyncTaskSteamFindServerBase(InSubsystem, InSearchSettings) , LocalUserNum(InLocalUserNum) , FindServerInviteCompleteDelegates(InDelegates)
363 Пустое тело функции.
```

<a id="sym-556265"></a>

## FOnlineAsyncTaskSteamFindServerForFriendSession::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 369 · prototype

```
FString FOnlineAsyncTaskSteamFindServerForFriendSession::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556222)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-556266"></a>

## FOnlineAsyncTaskSteamFindServerForFriendSession::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 374 · prototype

```
void FOnlineAsyncTaskSteamFindServerForFriendSession::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556223)

Комментарий исходника

```
Async task is given a chance to trigger it's delegates
```

<a id="sym-556267"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 382 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnAsyncFindServersComplete,bool)
```

Явное объявление · строки 382–382

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAsyncFindServersComplete,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-556268"></a>

## FOnlineAsyncTaskSteamFindServers::FOnlineAsyncTaskSteamFindServers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 397 · function

```
FOnlineAsyncTaskSteamFindServers::FOnlineAsyncTaskSteamFindServers(class FOnlineSubsystemSteam * InSubsystem,const TSharedPtr<class FOnlineSessionSearch> & InSearchSettings,FOnAsyncFindServersComplete & InDelegates)
```

AST · строки 397–401

```
397 Инициализирует — : FOnlineAsyncTaskSteamFindServerBase(InSubsystem, InSearchSettings), FindServersCompleteDelegates(InDelegates)
400 Пустое тело функции.
```

<a id="sym-556269"></a>

## FOnlineAsyncTaskSteamFindServers::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 406 · prototype

```
FString FOnlineAsyncTaskSteamFindServers::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556224)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-556270"></a>

## FOnlineAsyncTaskSteamFindServers::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 411 · prototype

```
void FOnlineAsyncTaskSteamFindServers::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556225)

Комментарий исходника

```
Async task is given a chance to trigger it's delegates
```

<a id="sym-556271"></a>

## FOnlineAsyncEventSteamInviteAccepted::FOnlineAsyncEventSteamInviteAccepted

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 427 · prototype

```
FOnlineAsyncEventSteamInviteAccepted::FOnlineAsyncEventSteamInviteAccepted()
```

Явное объявление · строки 427–427

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-556272"></a>

## FOnlineAsyncEventSteamInviteAccepted::FOnlineAsyncEventSteamInviteAccepted

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 431 · function

```
FOnlineAsyncEventSteamInviteAccepted::FOnlineAsyncEventSteamInviteAccepted(FOnlineSubsystemSteam * InSubsystem,const FUniqueNetIdSteam & InFriendId,const FString & InConnectionURL)
```

AST · строки 431–437

```
431 Инициализирует — : FOnlineAsyncEvent(InSubsystem), FriendId(FUniqueNetIdSteam::EmptyId()), ConnectionURL(InConnectionURL), LocalUserNum(0)
436 Пустое тело функции.
```

<a id="sym-556273"></a>

## FOnlineAsyncEventSteamInviteAccepted::~FOnlineAsyncEventSteamInviteAccepted

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 439 · function

```
FOnlineAsyncEventSteamInviteAccepted::~FOnlineAsyncEventSteamInviteAccepted()
```

AST · строки 439–441

```
440 Пустое тело функции.
```

<a id="sym-556274"></a>

## FOnlineAsyncEventSteamInviteAccepted::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 446 · function

```
FString FOnlineAsyncEventSteamInviteAccepted::ToString() const
```

AST · строки 446–449

```
448 Возвращает FString::Printf(TEXT("FOnlineAsyncEventSteamInviteAccepted Friend: %s URL: %s"), *FriendId->ToDebugString(), *ConnectionURL)
```

<a id="sym-556275"></a>

## FOnlineAsyncEventSteamInviteAccepted::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionAsyncServerSteam.h, строка 455 · prototype

```
void FOnlineAsyncEventSteamInviteAccepted::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556226)

Комментарий исходника

```
Give the async task a chance to marshal its data back to the game thread
Can only be called on the game thread by the async task manager
```

<a id="sym-556276"></a>

## FOnlineSessionInfoSteam::FOnlineSessionInfoSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 24 · function

```
FOnlineSessionInfoSteam::FOnlineSessionInfoSteam(ESteamSession::Type InSessionType)
```

AST · строки 24–31

```
24 Инициализирует — : SessionType(InSessionType), HostAddr(nullptr), SteamP2PAddr(nullptr), SessionId(FUniqueNetIdSteam::Create((uint64)0)), ConnectionMethod((InSessionType == ESteamSession::LANSession) ? FSteamConnectionMethod::Direct : FSteamConnectionMethod::None)
30 Пустое тело функции.
```

<a id="sym-556277"></a>

## FOnlineSessionInfoSteam::FOnlineSessionInfoSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 34 · function

```
FOnlineSessionInfoSteam::FOnlineSessionInfoSteam(ESteamSession::Type InSessionType,const FUniqueNetIdSteam & InSessionId)
```

AST · строки 34–41

```
34 Инициализирует — : SessionType(InSessionType), HostAddr(nullptr), SteamP2PAddr(nullptr), SessionId(InSessionId.AsShared()), ConnectionMethod(FSteamConnectionMethod::None)
40 Пустое тело функции.
```

<a id="sym-556278"></a>

## FOnlineSessionInfoSteam::Init

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 43 · function

```
void FOnlineSessionInfoSteam::Init()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-556279"></a>

## FOnlineSessionInfoSteam::InitLAN

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 47 · function

```
void FOnlineSessionInfoSteam::InitLAN()
```

AST · строки 47–67

```
49 Ветка препроцессора — #if WITH_ENGINE
50   Записывает в SessionType значение ESteamSession::LANSession
51   Записывает в ConnectionMethod значение FSteamConnectionMethod::Direct
53   Объявляет — uint64 Nonce = 0;
54   Вызывает GenerateNonce((uint8*)&Nonce, 8)
55   Записывает в SessionId значение FUniqueNetIdSteam::Create(Nonce)
58   Объявляет — bool bCanBindAll;
59   Записывает в HostAddr значение ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalHostAddr(*GLog, bCanBindAll)
61   Вызывает HostAddr->SetPort(FURL::UrlConfig.DefaultPort)
63   Вызывает Init()
64   Ветка препроцессора — #else //WITH_ENGINE
65     Вызывает ensure(false)
```

<a id="sym-556280"></a>

## FOnlineAsyncTaskSteamEndSession::FOnlineAsyncTaskSteamEndSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 79 · function

```
FOnlineAsyncTaskSteamEndSession::FOnlineAsyncTaskSteamEndSession(FOnlineSubsystemSteam * InSubsystem,FName InSessionName)
```

AST · строки 79–83

```
79 Инициализирует — : FOnlineAsyncTaskSteam(InSubsystem, k_uAPICallInvalid), SessionName(InSessionName)
82 Пустое тело функции.
```

<a id="sym-556281"></a>

## FOnlineAsyncTaskSteamEndSession::~FOnlineAsyncTaskSteamEndSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 85 · function

```
FOnlineAsyncTaskSteamEndSession::~FOnlineAsyncTaskSteamEndSession()
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-556282"></a>

## FOnlineAsyncTaskSteamEndSession::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 92 · function

```
FString FOnlineAsyncTaskSteamEndSession::ToString() const
```

AST · строки 92–95

```
94 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamEndSession bWasSuccessful: %d SessionName: %s"), WasSuccessful(), *SessionName.ToString())
```

<a id="sym-556283"></a>

## FOnlineAsyncTaskSteamEndSession::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 101 · function

```
void FOnlineAsyncTaskSteamEndSession::Tick()
```

AST · строки 101–105

```
103 Записывает в bIsComplete значение true
104 Записывает в bWasSuccessful значение true
```

<a id="sym-556284"></a>

## FOnlineAsyncTaskSteamEndSession::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 111 · function

```
void FOnlineAsyncTaskSteamEndSession::Finalize()
```

AST · строки 111–119

```
113 Объявляет — IOnlineSessionPtr SessionInt = Subsystem->GetSessionInterface();
114 Объявляет — FNamedOnlineSession* Session = SessionInt->GetNamedSession(SessionName);
115 Если (Session)
117   Записывает в Session->SessionState значение EOnlineSessionState::Ended
```

<a id="sym-556285"></a>

## FOnlineAsyncTaskSteamEndSession::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 124 · function

```
void FOnlineAsyncTaskSteamEndSession::TriggerDelegates()
```

AST · строки 124–131

```
126 Объявляет — IOnlineSessionPtr SessionInt = Subsystem->GetSessionInterface();
127 Если (SessionInt.IsValid())
129   Вызывает SessionInt->TriggerOnEndSessionCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-556286"></a>

## FOnlineAsyncTaskSteamDestroySession::FOnlineAsyncTaskSteamDestroySession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 146 · function

```
FOnlineAsyncTaskSteamDestroySession::FOnlineAsyncTaskSteamDestroySession(FOnlineSubsystemSteam * InSubsystem,FName InSessionName,const FOnDestroySessionCompleteDelegate & InCompletionDelegate)
```

AST · строки 146–151

```
146 Инициализирует — : FOnlineAsyncTaskSteam(InSubsystem, k_uAPICallInvalid), SessionName(InSessionName), CompletionDelegate(InCompletionDelegate)
150 Пустое тело функции.
```

<a id="sym-556287"></a>

## FOnlineAsyncTaskSteamDestroySession::~FOnlineAsyncTaskSteamDestroySession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 153 · function

```
FOnlineAsyncTaskSteamDestroySession::~FOnlineAsyncTaskSteamDestroySession()
```

AST · строки 153–155

```
154 Пустое тело функции.
```

<a id="sym-556288"></a>

## FOnlineAsyncTaskSteamDestroySession::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 160 · function

```
FString FOnlineAsyncTaskSteamDestroySession::ToString() const
```

AST · строки 160–163

```
162 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamDestroySession bWasSuccessful: %d SessionName: %s"), WasSuccessful(), *SessionName.ToString())
```

<a id="sym-556289"></a>

## FOnlineAsyncTaskSteamDestroySession::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 169 · function

```
void FOnlineAsyncTaskSteamDestroySession::Tick()
```

AST · строки 169–173

```
171 Записывает в bIsComplete значение true
172 Записывает в bWasSuccessful значение true
```

<a id="sym-556290"></a>

## FOnlineAsyncTaskSteamDestroySession::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 179 · function

```
void FOnlineAsyncTaskSteamDestroySession::Finalize()
```

AST · строки 179–211

```
181 Объявляет — IOnlineSessionPtr SessionInt = Subsystem->GetSessionInterface();
182 Если (SessionInt.IsValid())
184   Объявляет — FNamedOnlineSession* Session = SessionInt->GetNamedSession(SessionName);
185   Если (Session)
187     Вызывает SessionInt->RemoveNamedSession(SessionName)
188     Если (SessionInt->GetNumSessions() == 0)
190       Объявляет — IOnlineVoicePtr VoiceInt = Subsystem->GetVoiceInterface();
191       Если (VoiceInt.IsValid())
193         Если (!Subsystem->IsDedicated())
196           Вызывает VoiceInt->UnregisterLocalTalkers()
200         Вызывает VoiceInt->RemoveAllRemoteTalkers()
203       Объявляет — FOnlineAuthSteamPtr AuthInt = Subsystem->GetAuthInterface();
204       Если (AuthInt.IsValid())
206         Вызывает AuthInt->RevokeAllTickets()
```

<a id="sym-556291"></a>

## FOnlineAsyncTaskSteamDestroySession::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 216 · function

```
void FOnlineAsyncTaskSteamDestroySession::TriggerDelegates()
```

AST · строки 216–224

```
218 Объявляет — IOnlineSessionPtr SessionInt = Subsystem->GetSessionInterface();
219 Если (SessionInt.IsValid())
221   Вызывает CompletionDelegate.ExecuteIfBound(SessionName, bWasSuccessful)
222   Вызывает SessionInt->TriggerOnDestroySessionCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-556292"></a>

## FOnlineSessionSteam::CreateSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 227 · function

```
bool FOnlineSessionSteam::CreateSession(int32 HostingPlayerNum,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

AST · строки 227–301

```
230 Если (NewSessionSettings.bUsesPresence != NewSessionSettings.bUseLobbiesIfAvailable)
232   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[%hs] The values of FOnlineSessionSettings::bUsesPresence and FOnlineSessionSettings::bUseLobbiesIfAvailable are treated as equal and have to match"), __FUNCTION__)
233   Вызывает TriggerOnCreateSessionCompleteDelegates(SessionName, false)
234   Возвращает false
237 Объявляет — uint32 Result = ONLINE_FAIL;
240 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
241 Если (Session == nullptr)
244   Записывает в Session значение AddNamedSession(SessionName, NewSessionSettings)
245   Вызывает check(Session)
246   Записывает в Session->SessionState значение EOnlineSessionState::Creating
247   Записывает в Session->NumOpenPrivateConnections значение NewSessionSettings.NumPrivateConnections
248   Записывает в Session->NumOpenPublicConnections значение NewSessionSettings.bIsDedicated ? NewSessionSettings.NumPublicConnections : NewSessionSettings.NumPublicConnections - 1
250   Записывает в Session->HostingPlayerNum значение HostingPlayerNum
251   Записывает в Session->OwningUserId значение SteamUser() ? FUniqueNetIdSteamPtr(FUniqueNetIdSteam::Create(SteamUser()->GetSteamID())) : nullptr
252   Записывает в Session->OwningUserName значение SteamFriends() ? UTF8_TO_TCHAR(SteamFriends()->GetPersonaName()) : GetCustomDedicatedServerName()
255   Записывает в Session->SessionSettings.BuildUniqueId значение GetBuildUniqueId()
258   Если (!NewSessionSettings.bIsLANMatch)
260     Если (Session->SessionSettings.bUseLobbiesIfAvailable)
262       Записывает в Result значение CreateLobbySession(HostingPlayerNum, Session)
264     Иначе
266       Записывает в Result значение CreateInternetSession(HostingPlayerNum, Session)
269   Иначе
271     Записывает в Result значение CreateLANSession(HostingPlayerNum, Session)
274   Если (Result != ONLINE_IO_PENDING)
277     Записывает в Session->SessionState значение EOnlineSessionState::Pending
279     Если (Result != ONLINE_SUCCESS)
282       Вызывает RemoveNamedSession(SessionName)
284     Иначе
286       Вызывает RegisterLocalPlayers(Session)
290 Иначе
292   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot create session '%s': session already exists."), *SessionName.ToString())
295 Если (Result != ONLINE_IO_PENDING)
297   Вызывает TriggerOnCreateSessionCompleteDelegates(SessionName, (Result == ONLINE_SUCCESS) ? true : false)
300 Возвращает Result == ONLINE_IO_PENDING || Result == ONLINE_SUCCESS
```

<a id="sym-556293"></a>

## FOnlineSessionSteam::CreateSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 303 · function

```
bool FOnlineSessionSteam::CreateSession(const FUniqueNetId & HostingPlayerId,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

Возвращает результат CreateSession с аргументами 0, SessionName, NewSessionSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–307

```
306 Возвращает CreateSession(0, SessionName, NewSessionSettings)
```

<a id="sym-556294"></a>

## FOnlineSessionSteam::CreateLobbySession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 309 · function

```
uint32 FOnlineSessionSteam::CreateLobbySession(int32 HostingPlayerNum,FNamedOnlineSession * Session)
```

AST · строки 309–332

```
311 Объявляет — uint32 Result = ONLINE_FAIL;
313 Если (Session)
316   Объявляет — int32 MaxLobbySize = Session->SessionSettings.NumPrivateConnections + Session->SessionSettings.NumPublicConnections;
319   Объявляет — ELobbyType SteamLobbyType = BuildLobbyType(&Session->SessionSettings);
321   Объявляет — FOnlineAsyncTaskSteamCreateLobby* NewTask = new FOnlineAsyncTaskSteamCreateLobby(SteamSubsystem, Session->SessionName, SteamLobbyType, MaxLobbySize);
322   Вызывает SteamSubsystem->QueueAsyncTask(NewTask)
324   Записывает в Result значение ONLINE_IO_PENDING
326 Иначе
328   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("CreateLobbySession: NULL Session"))
331 Возвращает Result
```

<a id="sym-556295"></a>

## FOnlineSessionSteam::CreateInternetSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 334 · function

```
uint32 FOnlineSessionSteam::CreateInternetSession(int32 HostingPlayerNum,FNamedOnlineSession * Session)
```

AST · строки 334–362

```
336 Объявляет — uint32 Result = ONLINE_FAIL;
339 Объявляет — FNamedOnlineSession* ListedSession = GetGameServerSession();
340 Если (ListedSession == nullptr)
342   Если (SteamSubsystem->IsSteamServerAvailable())
345     Записывает в bPolicyResponseReceived значение false
347     Объявляет — FOnlineAsyncTaskSteamCreateServer* NewTask = new FOnlineAsyncTaskSteamCreateServer(SteamSubsystem, Session->SessionName);
348     Вызывает SteamSubsystem->QueueAsyncTask(NewTask)
349     Записывает в Result значение ONLINE_IO_PENDING
351   Иначе
353     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to initialize game server with Steam!"))
356 Иначе
358   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Advertised session %s already exists, unable to create another."), *Session->SessionName.ToString())
361 Возвращает Result
```

<a id="sym-556296"></a>

## FOnlineSessionSteam::CreateLANSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 365 · function

```
uint32 FOnlineSessionSteam::CreateLANSession(int32 HostingPlayerNum,FNamedOnlineSession * Session)
```

AST · строки 365–397

```
367 Вызывает check(Session)
368 Объявляет — uint32 Result = ONLINE_SUCCESS;
371 Объявляет — FOnlineSessionInfoSteam* NewSessionInfo = new FOnlineSessionInfoSteam(ESteamSession::LANSession);
372 Вызывает NewSessionInfo->InitLAN()
374 Если (!Session->OwningUserId.IsValid())
377   Записывает в Session->OwningUserId значение FUniqueNetIdSteam::Create(k_steamIDLanModeGS)
379 Записывает в Session->SessionInfo значение MakeShareable(NewSessionInfo)
382 Если (Session->SessionSettings.bShouldAdvertise)
384   Если (!LANSession)
386     Записывает в LANSession значение new FLANSession()
389   Объявляет — FOnValidQueryPacketDelegate QueryPacketDelegate = FOnValidQueryPacketDelegate::CreateRaw(this, &FOnlineSessionSteam::OnValidQueryPacketReceived);
390   Если (!LANSession->Host(QueryPacketDelegate))
392     Записывает в Result значение ONLINE_FAIL
396 Возвращает Result
```

<a id="sym-556297"></a>

## FOnlineSessionSteam::StartSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 399 · function

```
bool FOnlineSessionSteam::StartSession(FName SessionName)
```

AST · строки 399–454

```
401 Объявляет — uint32 Result = ONLINE_FAIL;
403 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
404 Если (Session)
407   Если (Session->SessionState == EOnlineSessionState::Pending || Session->SessionState == EOnlineSessionState::Ended)
410     Если (!Session->SessionSettings.bIsLANMatch)
412       Записывает в Result значение ONLINE_SUCCESS
413       Записывает в Session->SessionState значение EOnlineSessionState::InProgress
415       Если (SteamFriends() != nullptr)
417         Цикл — for (int32 PlayerIdx=0; PlayerIdx < Session->RegisteredPlayers.Num(); PlayerIdx++)
419           Объявляет — FUniqueNetIdSteam& Player = (FUniqueNetIdSteam&)Session->RegisteredPlayers[PlayerIdx].Get();
420           Вызывает SteamFriends()->SetPlayedWith(Player)
424     Иначе
427       Если (!Session->SessionSettings.bAllowJoinInProgress)
429         Вызывает LANSession->StopLANSession()
431       Записывает в Result значение ONLINE_SUCCESS
432       Записывает в Session->SessionState значение EOnlineSessionState::InProgress
435   Иначе
437     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't start an online session (%s) in state %s"), *SessionName.ToString(), EOnlineSessionState::ToString(Session->SessionState))
442 Иначе
444   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't start an online game for session (%s) that hasn't been created"), *SessionName.ToString())
447 Если (Result != ONLINE_IO_PENDING)
450   Вызывает TriggerOnStartSessionCompleteDelegates(SessionName, (Result == ONLINE_SUCCESS) ? true : false)
453 Возвращает Result == ONLINE_SUCCESS || Result == ONLINE_IO_PENDING
```

<a id="sym-556298"></a>

## FOnlineSessionSteam::UpdateSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 456 · function

```
bool FOnlineSessionSteam::UpdateSession(FName SessionName,FOnlineSessionSettings & UpdatedSessionSettings,bool bShouldRefreshOnlineData)
```

AST · строки 456–496

```
458 Объявляет — bool bWasSuccessful = true;
461 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
462 Если (Session)
464   Если (!Session->SessionSettings.bIsLANMatch)
466     Объявляет — FOnlineSessionInfoSteam* SessionInfo = (FOnlineSessionInfoSteam*)(Session->SessionInfo.Get());
467     Если (SessionInfo)
469       Если (SessionInfo->SessionType == ESteamSession::LobbySession && SessionInfo->SessionId->IsValid())
472         Объявляет — FOnlineAsyncTaskSteamUpdateLobby* NewTask = new FOnlineAsyncTaskSteamUpdateLobby(SteamSubsystem, SessionName, bShouldRefreshOnlineData, UpdatedSessionSettings);
473         Вызывает SteamSubsystem->QueueAsyncTask(NewTask)
475       Иначе
475         Если (SessionInfo->SessionType == ESteamSession::AdvertisedSessionHost)
478           Объявляет — FOnlineAsyncTaskSteamUpdateServer* NewTask = new FOnlineAsyncTaskSteamUpdateServer(SteamSubsystem, SessionName, bShouldRefreshOnlineData, UpdatedSessionSettings);
479           Вызывает SteamSubsystem->QueueAsyncTask(NewTask)
482     Иначе
484       Записывает в bWasSuccessful значение false
487   Иначе
490     Записывает в Session->SessionSettings значение UpdatedSessionSettings
491     Вызывает TriggerOnUpdateSessionCompleteDelegates(SessionName, bWasSuccessful)
495 Возвращает bWasSuccessful
```

<a id="sym-556299"></a>

## FOnlineSessionSteam::EndSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 498 · function

```
bool FOnlineSessionSteam::EndSession(FName SessionName)
```

AST · строки 498–553

```
500 Объявляет — uint32 Result = ONLINE_FAIL;
503 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
504 Если (Session)
507   Если (Session->SessionState == EOnlineSessionState::InProgress)
509     Если (!Session->SessionSettings.bIsLANMatch)
511       Записывает в Result значение EndInternetSession(Session)
513     Иначе
516       Если (Session->SessionSettings.bShouldAdvertise && LANSession->LanBeacon == nullptr && SteamSubsystem->IsServer())
521         Записывает в Result значение CreateLANSession(Session->HostingPlayerNum, Session)
523       Иначе
525         Записывает в Result значение ONLINE_SUCCESS
529   Иначе
531     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't end session (%s) in state %s"), *SessionName.ToString(), EOnlineSessionState::ToString(Session->SessionState))
536 Иначе
538   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't end an online game for session (%s) that hasn't been created"), *SessionName.ToString())
542 Если (Result != ONLINE_IO_PENDING)
544   Если (Session)
546     Записывает в Session->SessionState значение EOnlineSessionState::Ended
549   Вызывает TriggerOnEndSessionCompleteDelegates(SessionName, (Result == ONLINE_SUCCESS) ? true : false)
552 Возвращает Result == ONLINE_SUCCESS || Result == ONLINE_IO_PENDING
```

<a id="sym-556300"></a>

## FOnlineSessionSteam::EndInternetSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 555 · function

```
uint32 FOnlineSessionSteam::EndInternetSession(FNamedOnlineSession * Session)
```

AST · строки 555–574

```
558 Вызывает check(Session && Session->SessionState == EOnlineSessionState::InProgress)
561 Объявляет — FOnlineLeaderboardsSteamPtr Leaderboards = StaticCastSharedPtr<FOnlineLeaderboardsSteam>(SteamSubsystem->GetLeaderboardsInterface());
562 Если (Leaderboards.IsValid())
564   Вызывает Leaderboards->FlushLeaderboards(Session->SessionName)
567 Записывает в Session->SessionState значение EOnlineSessionState::Ending
570 Объявляет — FOnlineAsyncTaskSteamEndSession* NewTask = new FOnlineAsyncTaskSteamEndSession(SteamSubsystem, Session->SessionName);
571 Вызывает SteamSubsystem->QueueAsyncTask(NewTask)
573 Возвращает ONLINE_IO_PENDING
```

<a id="sym-556301"></a>

## FOnlineSessionSteam::DestroySession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 576 · function

```
bool FOnlineSessionSteam::DestroySession(FName SessionName,const FOnDestroySessionCompleteDelegate & CompletionDelegate)
```

AST · строки 576–637

```
578 Объявляет — uint32 Result = ONLINE_FAIL;
580 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
581 Если (Session)
583   Если (Session->SessionState != EOnlineSessionState::Destroying)
585     Если (!Session->SessionSettings.bIsLANMatch)
587       Если (Session->SessionState == EOnlineSessionState::InProgress)
590         Вызывает EndInternetSession(Session)
593       Если (Session->SessionSettings.bUseLobbiesIfAvailable)
595         Записывает в Result значение DestroyLobbySession(Session, CompletionDelegate)
597       Иначе
599         Записывает в Result значение DestroyInternetSession(Session, CompletionDelegate)
602     Иначе
604       Если (LANSession)
607         Вызывает LANSession->StopLANSession()
608         Операция — delete LANSession
609         Записывает в LANSession значение nullptr
612       Записывает в Result значение ONLINE_SUCCESS
615     Если (Result != ONLINE_IO_PENDING)
618       Вызывает RemoveNamedSession(Session->SessionName)
619       Вызывает CompletionDelegate.ExecuteIfBound(SessionName, (Result == ONLINE_SUCCESS) ? true : false)
620       Вызывает TriggerOnDestroySessionCompleteDelegates(SessionName, (Result == ONLINE_SUCCESS) ? true : false)
623   Иначе
626     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Already in process of destroying session (%s)"), *SessionName.ToString())
629 Иначе
631   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't destroy a null online session (%s)"), *SessionName.ToString())
632   Вызывает CompletionDelegate.ExecuteIfBound(SessionName, false)
633   Вызывает TriggerOnDestroySessionCompleteDelegates(SessionName, false)
636 Возвращает Result == ONLINE_SUCCESS || Result == ONLINE_IO_PENDING
```

<a id="sym-556302"></a>

## FOnlineSessionSteam::DestroyLobbySession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 639 · function

```
uint32 FOnlineSessionSteam::DestroyLobbySession(FNamedOnlineSession * Session,const FOnDestroySessionCompleteDelegate & CompletionDelegate)
```

AST · строки 639–656

```
641 Записывает в Session->SessionState значение EOnlineSessionState::Destroying
643 Если (Session->SessionInfo.IsValid())
645   Объявляет — FOnlineSessionInfoSteam* SessionInfo = (FOnlineSessionInfoSteam*)(Session->SessionInfo.Get());
646   Вызывает check(SessionInfo->SessionType == ESteamSession::LobbySession)
648   Объявляет — FOnlineAsyncTaskSteamLeaveLobby* NewTask = new FOnlineAsyncTaskSteamLeaveLobby(SteamSubsystem, Session->SessionName, *SessionInfo->SessionId);
649   Вызывает SteamSubsystem->QueueAsyncTask(NewTask)
652 Объявляет — FOnlineAsyncTaskSteamDestroySession* NewTask = new FOnlineAsyncTaskSteamDestroySession(SteamSubsystem, Session->SessionName, CompletionDelegate);
653 Вызывает SteamSubsystem->QueueAsyncTask(NewTask)
655 Возвращает ONLINE_IO_PENDING
```

<a id="sym-556303"></a>

## FOnlineSessionSteam::DestroyInternetSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 658 · function

```
uint32 FOnlineSessionSteam::DestroyInternetSession(FNamedOnlineSession * Session,const FOnDestroySessionCompleteDelegate & CompletionDelegate)
```

AST · строки 658–688

```
660 Записывает в Session->SessionState значение EOnlineSessionState::Destroying
662 Если (Session->SessionInfo.IsValid())
664   Объявляет — FOnlineSessionInfoSteam* SessionInfo = (FOnlineSessionInfoSteam*)(Session->SessionInfo.Get());
665   Вызывает check(SessionInfo->SessionType == ESteamSession::AdvertisedSessionHost || SessionInfo->SessionType == ESteamSession::AdvertisedSessionClient)
669 Объявляет — FOnlineAuthSteamPtr SteamAuth = SteamSubsystem->GetAuthInterface();
670 Если (SteamUser() != nullptr && SteamUser()->BLoggedOn() && (!SteamAuth.IsValid() || !SteamAuth->IsSessionAuthEnabled()))
672   Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: DestroyInternetSession is calling the depricated AdvertiseGame call"))
673   Вызывает SteamUser()->AdvertiseGame(k_steamIDNil, 0, 0)
676 Если (bSteamworksGameServerConnected && GameServerSteamId->IsValid())
679   Объявляет — FOnlineAsyncTaskSteamLogoffServer* LogoffTask = new FOnlineAsyncTaskSteamLogoffServer(SteamSubsystem, Session->SessionName);
680   Вызывает SteamSubsystem->QueueAsyncTask(LogoffTask)
684 Объявляет — FOnlineAsyncTaskSteamDestroySession* DestroyTask = new FOnlineAsyncTaskSteamDestroySession(SteamSubsystem, Session->SessionName, CompletionDelegate);
685 Вызывает SteamSubsystem->QueueAsyncTask(DestroyTask)
687 Возвращает ONLINE_IO_PENDING
```

<a id="sym-556304"></a>

## FOnlineSessionSteam::IsPlayerInSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 690 · function

```
bool FOnlineSessionSteam::IsPlayerInSession(FName SessionName,const FUniqueNetId & UniqueId)
```

Возвращает результат IsPlayerInSessionImpl с аргументами this, SessionName, UniqueId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 690–693

```
692 Возвращает IsPlayerInSessionImpl(this, SessionName, UniqueId)
```

<a id="sym-556305"></a>

## FOnlineSessionSteam::StartMatchmaking

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 695 · function

```
bool FOnlineSessionSteam::StartMatchmaking(const TArray<FUniqueNetIdRef> & LocalPlayers,FName SessionName,const FOnlineSessionSettings & NewSessionSettings,TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

AST · строки 695–700

```
697 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("StartMatchmaking is not supported on this platform. Use FindSessions or FindSessionById."))
698 Вызывает TriggerOnMatchmakingCompleteDelegates(SessionName, false)
699 Возвращает false
```

<a id="sym-556306"></a>

## FOnlineSessionSteam::CancelMatchmaking

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 702 · function

```
bool FOnlineSessionSteam::CancelMatchmaking(int32 SearchingPlayerNum,FName SessionName)
```

AST · строки 702–707

```
704 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("CancelMatchmaking is not supported on this platform. Use CancelFindSessions."))
705 Вызывает TriggerOnCancelMatchmakingCompleteDelegates(SessionName, false)
706 Возвращает false
```

<a id="sym-556307"></a>

## FOnlineSessionSteam::CancelMatchmaking

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 709 · function

```
bool FOnlineSessionSteam::CancelMatchmaking(const FUniqueNetId & SearchingPlayerId,FName SessionName)
```

AST · строки 709–714

```
711 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("CancelMatchmaking is not supported on this platform. Use CancelFindSessions."))
712 Вызывает TriggerOnCancelMatchmakingCompleteDelegates(SessionName, false)
713 Возвращает false
```

<a id="sym-556308"></a>

## FOnlineSessionSteam::FindSessions

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 716 · function

```
bool FOnlineSessionSteam::FindSessions(int32 SearchingPlayerNum,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

AST · строки 716–759

```
718 Объявляет — uint32 Return = ONLINE_FAIL;
721 Если (SteamSubsystem->IsDedicated())
723   Записывает в SearchSettings->SearchState значение EOnlineAsyncTaskState::Failed
724   Вызывает TriggerOnFindSessionsCompleteDelegates(false)
725   Возвращает false
729 Если (!CurrentSessionSearch.IsValid() && SearchSettings->SearchState != EOnlineAsyncTaskState::InProgress)
732   Вызывает SearchSettings->SearchResults.Empty()
735   Записывает в CurrentSessionSearch значение SearchSettings
738   Если (SearchSettings->bIsLanQuery == false)
740     Записывает в Return значение FindInternetSession(SearchSettings)
742   Иначе
744     Записывает в Return значение FindLANSession(SearchSettings)
747   Если (Return == ONLINE_IO_PENDING)
749     Записывает в SearchSettings->SearchState значение EOnlineAsyncTaskState::InProgress
752 Иначе
754   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Ignoring game search request while one is pending"))
755   Записывает в Return значение ONLINE_IO_PENDING
758 Возвращает Return == ONLINE_SUCCESS || Return == ONLINE_IO_PENDING
```

<a id="sym-556309"></a>

## FOnlineSessionSteam::FindSessions

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 761 · function

```
bool FOnlineSessionSteam::FindSessions(const FUniqueNetId & SearchingPlayerId,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

Возвращает результат FindSessions с аргументами 0, SearchSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 761–765

```
764 Возвращает FindSessions(0, SearchSettings)
```

<a id="sym-556310"></a>

## FOnlineSessionSteam::FindSessionById

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 767 · function

```
bool FOnlineSessionSteam::FindSessionById(const FUniqueNetId & SearchingUserId,const FUniqueNetId & SessionId,const FUniqueNetId & FriendId,const FOnSingleSessionResultCompleteDelegate & CompletionDelegates)
```

AST · строки 767–772

```
769 Объявляет — FOnlineSessionSearchResult EmptyResult;
770 Вызывает CompletionDelegates.ExecuteIfBound(0, false, EmptyResult)
771 Возвращает true
```

<a id="sym-556311"></a>

## FOnlineSessionSteam::FindInternetSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 774 · function

```
uint32 FOnlineSessionSteam::FindInternetSession(const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

AST · строки 774–790

```
776 Объявляет — bool PresenceSearch = false;
777 Объявляет — bool LobbySearch = false;
778 Если (SearchSettings->QuerySettings.Get(SEARCH_LOBBIES, LobbySearch) && LobbySearch)
780   Объявляет — FOnlineAsyncTaskSteamFindLobbies* NewTask = new FOnlineAsyncTaskSteamFindLobbies(SteamSubsystem, SearchSettings);
781   Вызывает SteamSubsystem->QueueAsyncTask(NewTask)
783 Иначе
785   Объявляет — FOnlineAsyncTaskSteamFindServers* NewTask = new FOnlineAsyncTaskSteamFindServers(SteamSubsystem, SearchSettings, OnFindSessionsCompleteDelegates);
786   Вызывает SteamSubsystem->QueueAsyncTask(NewTask)
789 Возвращает ONLINE_IO_PENDING
```

<a id="sym-556312"></a>

## FOnlineSessionSteam::FindLANSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 792 · function

```
uint32 FOnlineSessionSteam::FindLANSession(const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

AST · строки 792–822

```
794 Объявляет — uint32 Return = ONLINE_IO_PENDING;
796 Если (!LANSession)
798   Записывает в LANSession значение new FLANSession()
802 Вызывает GenerateNonce((uint8*)&LANSession->LanNonce, 8)
804 Объявляет — FOnValidResponsePacketDelegate ResponseDelegate = FOnValidResponsePacketDelegate::CreateRaw(this, &FOnlineSessionSteam::OnValidResponsePacketReceived);
805 Объявляет — FOnSearchingTimeoutDelegate TimeoutDelegate = FOnSearchingTimeoutDelegate::CreateRaw(this, &FOnlineSessionSteam::OnLANSearchTimeout);
807 Объявляет — FNboSerializeToBufferSteam Packet(LAN_BEACON_MAX_PACKET_SIZE);
808 Вызывает LANSession->CreateClientQueryPacket(Packet, LANSession->LanNonce)
809 Если (Packet.HasOverflow() || LANSession->Search(Packet, ResponseDelegate, TimeoutDelegate) == false)
811   Записывает в Return значение ONLINE_FAIL
812   Операция — delete LANSession
813   Записывает в LANSession значение nullptr
815   Записывает в CurrentSessionSearch->SearchState значение EOnlineAsyncTaskState::Failed
818   Вызывает TriggerOnFindSessionsCompleteDelegates(false)
821 Возвращает Return
```

<a id="sym-556313"></a>

## FOnlineSessionSteam::CancelFindSessions

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 824 · function

```
bool FOnlineSessionSteam::CancelFindSessions()
```

AST · строки 824–857

```
826 Объявляет — uint32 Return = ONLINE_FAIL;
827 Если (CurrentSessionSearch.IsValid() && CurrentSessionSearch->SearchState == EOnlineAsyncTaskState::InProgress)
830   Если (CurrentSessionSearch->bIsLanQuery)
832     Записывает в Return значение ONLINE_SUCCESS
833     Вызывает LANSession->StopLANSession()
834     Записывает в CurrentSessionSearch->SearchState значение EOnlineAsyncTaskState::Failed
836   Иначе
839     Записывает в Return значение ONLINE_SUCCESS
842     Записывает в CurrentSessionSearch->SearchState значение EOnlineAsyncTaskState::Failed
843     Записывает в CurrentSessionSearch значение nullptr
846 Иначе
848   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't cancel a search that isn't in progress"))
851 Если (Return != ONLINE_IO_PENDING)
853   Вызывает TriggerOnCancelFindSessionsCompleteDelegates(true)
856 Возвращает Return == ONLINE_SUCCESS || Return == ONLINE_IO_PENDING
```

<a id="sym-556314"></a>

## FOnlineSessionSteam::JoinSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 859 · function

```
bool FOnlineSessionSteam::JoinSession(int32 PlayerNum,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

AST · строки 859–938

```
862 Если (DesiredSession.Session.SessionSettings.bUsesPresence != DesiredSession.Session.SessionSettings.bUseLobbiesIfAvailable)
864   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[%hs] The values of FOnlineSessionSettings::bUsesPresence and FOnlineSessionSettings::bUseLobbiesIfAvailable are treated as equal and have to match"), __FUNCTION__)
865   Вызывает TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::UnknownError)
866   Возвращает false
869 Объявляет — uint32 Return = ONLINE_FAIL;
870 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
872 Если (Session == nullptr)
875   Записывает в Session значение AddNamedSession(SessionName, DesiredSession.Session)
876   Записывает в Session->HostingPlayerNum значение PlayerNum
879   Если (!Session->SessionSettings.bIsLANMatch)
881     Если (DesiredSession.Session.SessionInfo.IsValid())
883       Объявляет — const FOnlineSessionInfoSteam* SearchSessionInfo = (const FOnlineSessionInfoSteam*)DesiredSession.Session.SessionInfo.Get();
885       Если (DesiredSession.Session.SessionSettings.bUseLobbiesIfAvailable)
887         Объявляет — FOnlineSessionInfoSteam* NewSessionInfo = new FOnlineSessionInfoSteam(ESteamSession::LobbySession, *SearchSessionInfo->SessionId);
888         Записывает в Session->SessionInfo значение MakeShareable(NewSessionInfo)
890         Записывает в Return значение JoinLobbySession(PlayerNum, Session, &DesiredSession.Session)
892       Иначе
894         Объявляет — FOnlineSessionInfoSteam* NewSessionInfo = new FOnlineSessionInfoSteam(ESteamSession::AdvertisedSessionClient, *SearchSessionInfo->SessionId);
895         Записывает в Session->SessionInfo значение MakeShareable(NewSessionInfo)
897         Записывает в Return значение JoinInternetSession(PlayerNum, Session, &DesiredSession.Session)
900     Иначе
902       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Invalid session info on search result"))
905   Иначе
907     Объявляет — FOnlineSessionInfoSteam* NewSessionInfo = new FOnlineSessionInfoSteam(ESteamSession::LANSession);
908     Записывает в Session->SessionInfo значение MakeShareable(NewSessionInfo)
910     Записывает в Return значение JoinLANSession(PlayerNum, Session, &DesiredSession.Session)
913   Если (Return != ONLINE_IO_PENDING)
915     Если (Return != ONLINE_SUCCESS)
918       Вызывает RemoveNamedSession(SessionName)
920     Иначе
922       Вызывает RegisterLocalPlayers(Session)
926 Иначе
928   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Session (%s) already exists, can't join twice"), *SessionName.ToString())
931 Если (Return != ONLINE_IO_PENDING)
934   Вызывает TriggerOnJoinSessionCompleteDelegates(SessionName, Return == ONLINE_SUCCESS ? EOnJoinSessionCompleteResult::Success : EOnJoinSessionCompleteResult::UnknownError)
937 Возвращает Return == ONLINE_SUCCESS || Return == ONLINE_IO_PENDING
```

<a id="sym-556315"></a>

## FOnlineSessionSteam::JoinSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 940 · function

```
bool FOnlineSessionSteam::JoinSession(const FUniqueNetId & PlayerId,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

Возвращает результат JoinSession с аргументами 0, SessionName, DesiredSession. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 940–944

```
943 Возвращает JoinSession(0, SessionName, DesiredSession)
```

<a id="sym-556316"></a>

## FOnlineSessionSteam::JoinLobbySession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 946 · function

```
uint32 FOnlineSessionSteam::JoinLobbySession(int32 PlayerNum,FNamedOnlineSession * Session,const FOnlineSession * SearchSession)
```

AST · строки 946–968

```
948 Объявляет — uint32 Result = ONLINE_FAIL;
949 Если (Session->SessionInfo.IsValid())
951   Объявляет — FOnlineSessionInfoSteam* SteamSessionInfo = (FOnlineSessionInfoSteam*)(Session->SessionInfo.Get());
952   Если (SteamSessionInfo->SessionType == ESteamSession::LobbySession && SteamSessionInfo->SessionId->IsValid())
955     Объявляет — const FOnlineSessionInfoSteam* SearchSessionInfo = (const FOnlineSessionInfoSteam*)SearchSession->SessionInfo.Get();
956     Записывает в SteamSessionInfo->HostAddr значение SearchSessionInfo->HostAddr
957     Записывает в SteamSessionInfo->SteamP2PAddr значение SearchSessionInfo->SteamP2PAddr
958     Записывает в SteamSessionInfo->ConnectionMethod значение SearchSessionInfo->ConnectionMethod
961     Объявляет — FOnlineAsyncTaskSteamJoinLobby* NewTask = new FOnlineAsyncTaskSteamJoinLobby(SteamSubsystem, Session->SessionName, *SteamSessionInfo->SessionId);
962     Вызывает SteamSubsystem->QueueAsyncTask(NewTask)
963     Записывает в Result значение ONLINE_IO_PENDING
967 Возвращает Result
```

<a id="sym-556317"></a>

## FOnlineSessionSteam::JoinInternetSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 970 · function

```
uint32 FOnlineSessionSteam::JoinInternetSession(int32 PlayerNum,FNamedOnlineSession * Session,const FOnlineSession * SearchSession)
```

AST · строки 970–1017

```
972 Объявляет — uint32 Result = ONLINE_FAIL;
973 Записывает в Session->SessionState значение EOnlineSessionState::Pending
975 Если (Session->SessionInfo.IsValid())
977   Объявляет — FOnlineSessionInfoSteam* SteamSessionInfo = (FOnlineSessionInfoSteam*)(Session->SessionInfo.Get());
978   Если (SteamSessionInfo->SessionType == ESteamSession::AdvertisedSessionClient && SteamSessionInfo->SessionId->IsValid())
981     Объявляет — const FOnlineSessionInfoSteam* SearchSessionInfo = (const FOnlineSessionInfoSteam*)SearchSession->SessionInfo.Get();
982     Записывает в SteamSessionInfo->HostAddr значение SearchSessionInfo->HostAddr
983     Записывает в SteamSessionInfo->SteamP2PAddr значение SearchSessionInfo->SteamP2PAddr
984     Записывает в SteamSessionInfo->ConnectionMethod значение SearchSessionInfo->ConnectionMethod
986     Если (SearchSession->SessionSettings.bAllowJoinViaPresence)
988       Объявляет — FString ConnectionString = GetSteamConnectionString(Session->SessionName);
989       Если (!SteamFriends()->SetRichPresence("connect", TCHAR_TO_UTF8(*ConnectionString)))
991         Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Failed to set rich presence for session %s"), *Session->SessionName.ToString())
995       Объявляет — bool bShouldUseFallback = true;
996       Объявляет — FOnlineAuthSteamPtr SteamAuth = SteamSubsystem->GetAuthInterface();
997       Если (SteamAuth.IsValid() && SteamAuth->IsSessionAuthEnabled())
999         Записывает в bShouldUseFallback значение false
1003       Если (SteamUser() != nullptr && SteamUser()->BLoggedOn() && bShouldUseFallback)
1005         Объявляет — uint32 IpAddr;
1006         Объявляет — uint32 Port = SteamSessionInfo->HostAddr->GetPort();
1007         Вызывает SteamSessionInfo->HostAddr->GetIp(IpAddr)
1008         Вызывает SteamUser()->AdvertiseGame(k_steamIDNonSteamGS, IpAddr, Port)
1009         Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: JoinInternetSession is calling the depricated AdvertiseGame call"))
1012     Записывает в Result значение ONLINE_SUCCESS
1016 Возвращает Result
```

<a id="sym-556318"></a>

## FOnlineSessionSteam::JoinLANSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1019 · function

```
uint32 FOnlineSessionSteam::JoinLANSession(int32 PlayerNum,FNamedOnlineSession * Session,const FOnlineSession * SearchSession)
```

AST · строки 1019–1036

```
1021 Объявляет — uint32 Result = ONLINE_FAIL;
1022 Записывает в Session->SessionState значение EOnlineSessionState::Pending
1024 Если (Session->SessionInfo.IsValid())
1027   Объявляет — const FOnlineSessionInfoSteam* SearchSessionInfo = (const FOnlineSessionInfoSteam*)SearchSession->SessionInfo.Get();
1028   Объявляет — FOnlineSessionInfoSteam* SessionInfo = (FOnlineSessionInfoSteam*)Session->SessionInfo.Get();
1030   Записывает в SessionInfo->HostAddr значение SearchSessionInfo->HostAddr->Clone()
1031   Записывает в SessionInfo->ConnectionMethod значение FSteamConnectionMethod::Direct
1032   Записывает в Result значение ONLINE_SUCCESS
1035 Возвращает Result
```

<a id="sym-556319"></a>

## FOnlineSessionSteam::FindFriendSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1038 · function

```
bool FOnlineSessionSteam::FindFriendSession(int32 LocalUserNum,const FUniqueNetId & Friend)
```

AST · строки 1038–1095

```
1040 Объявляет — bool bSuccess = false;
1042 Объявляет — const FUniqueNetIdSteam& SteamFriendId = (const FUniqueNetIdSteam&) Friend;
1045 Если (!CurrentSessionSearch.IsValid())
1047   Объявляет — FriendGameInfo_t FriendGameInfo;
1048   Если (SteamFriends()->GetFriendGamePlayed(SteamFriendId, &FriendGameInfo))
1050     Если (FriendGameInfo.m_gameID.AppID() == SteamSubsystem->GetSteamAppId())
1053       Объявляет — TSharedRef<FOnlineSessionSearch> SearchSettings = MakeShareable(new FOnlineSessionSearch());
1054       Записывает в CurrentSessionSearch значение SearchSettings
1055       Записывает в CurrentSessionSearch->SearchState значение EOnlineAsyncTaskState::InProgress
1057       Если (FriendGameInfo.m_steamIDLobby.IsValid())
1059         Объявляет — const FUniqueNetIdSteamRef LobbyId = FUniqueNetIdSteam::Create(FriendGameInfo.m_steamIDLobby);
1060         Объявляет — FOnlineAsyncTaskSteamFindLobbiesForFriendSession* NewTask = new FOnlineAsyncTaskSteamFindLobbiesForFriendSession(SteamSubsystem, *LobbyId, CurrentSessionSearch, LocalUserNum, OnFindFriendSessionCompleteDelegates[LocalUserNum]);
1061         Вызывает SteamSubsystem->QueueAsyncTask(NewTask)
1062         Записывает в bSuccess значение true
1064       Иначе
1067         Ветка препроцессора — #if WITH_ENGINE
1068           Объявляет — TSharedRef<FInternetAddr> IpAddr = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr();
1069           Вызывает IpAddr->SetIp(FriendGameInfo.m_unGameIP)
1070           Вызывает IpAddr->SetPort(FriendGameInfo.m_usGamePort)
1071           Вызывает CurrentSessionSearch->QuerySettings.Set(FName(SEARCH_STEAM_HOSTIP), IpAddr->ToString(true), EOnlineComparisonOp::Equals)
1072           Ветка препроцессора — #else //WITH_ENGINE
1073             Вызывает ensure(false)
1076         Объявляет — FOnlineAsyncTaskSteamFindServerForFriendSession* NewTask = new FOnlineAsyncTaskSteamFindServerForFriendSession(SteamSubsystem, CurrentSessionSearch, LocalUserNum, OnFindFriendSessionCompleteDelegates[LocalUserNum]);
1077         Вызывает SteamSubsystem->QueueAsyncTask(NewTask)
1078         Записывает в bSuccess значение true
1083 Иначе
1085   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Ignoring friend search request while another search is pending"))
1088 Если (!bSuccess)
1090   Объявляет — TArray<FOnlineSessionSearchResult> EmptyResult;
1091   Вызывает TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, bSuccess, EmptyResult)
1094 Возвращает bSuccess
```

<a id="sym-556320"></a>

## FOnlineSessionSteam::FindFriendSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1097 · function

```
bool FOnlineSessionSteam::FindFriendSession(const FUniqueNetId & LocalUserId,const FUniqueNetId & Friend)
```

Возвращает результат FindFriendSession с аргументами 0, Friend. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1097–1101

```
1100 Возвращает FindFriendSession(0, Friend)
```

<a id="sym-556321"></a>

## FOnlineSessionSteam::FindFriendSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1103 · function

```
bool FOnlineSessionSteam::FindFriendSession(const FUniqueNetId & LocalUserId,const TArray<FUniqueNetIdRef> & FriendList)
```

AST · строки 1103–1110

```
1105 Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("FOnlineSessionSteam::FindFriendSession(const FUniqueNetId& LocalUserId, const TArray<FUniqueNetIdRef>& FriendList) - not implemented"))
1107 Объявляет — TArray<FOnlineSessionSearchResult> EmptyResult;
1108 Вызывает TriggerOnFindFriendSessionCompleteDelegates(0, false, EmptyResult)
1109 Возвращает false
```

<a id="sym-556322"></a>

## FOnlineSessionSteam::PingSearchResults

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1112 · function

```
bool FOnlineSessionSteam::PingSearchResults(const FOnlineSessionSearchResult & SearchResult)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1112–1115

```
1114 Возвращает false
```

<a id="sym-556323"></a>

## FOnlineSessionSteam::CheckPendingSessionInvite

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1117 · function

```
void FOnlineSessionSteam::CheckPendingSessionInvite()
```

AST · строки 1117–1150

```
1119 Объявляет — const TCHAR* CmdLine = FCommandLine::Get();
1120 Объявляет — FString CmdLineStr(CmdLine);
1122 Объявляет — const FString LobbyConnectCmd = TEXT("+connect_lobby");
1123 Объявляет — int32 ConnectIdx = CmdLineStr.Find(LobbyConnectCmd, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
1124 Если (ConnectIdx != INDEX_NONE)
1126   Объявляет — const TCHAR* Str = CmdLine + ConnectIdx + LobbyConnectCmd.Len();
1127   Объявляет — FString LobbyIdStr = FParse::Token(Str, 0);
1128   Объявляет — int64 LobbyId = FCString::Strtoui64(*LobbyIdStr, nullptr, 10);
1129   Если (LobbyId > 0)
1131     Записывает в PendingInvite.PendingInviteType значение ESteamSession::LobbySession
1132     Записывает в PendingInvite.LobbyId значение FUniqueNetIdSteam::Create(LobbyId)
1135 Иначе
1137   Объявляет — const FString ServerConnectCmd = TEXT("+connect");
1138   Записывает в ConnectIdx значение CmdLineStr.Find(ServerConnectCmd, ESearchCase::IgnoreCase, ESearchDir::FromEnd)
1139   Если (ConnectIdx != INDEX_NONE)
1141     Объявляет — const TCHAR* Str = CmdLine + ConnectIdx + ServerConnectCmd.Len();
1142     Объявляет — FString ServerIpAddrStr = FParse::Token(Str, 0);
1143     Если (!ServerIpAddrStr.IsEmpty())
1145       Записывает в PendingInvite.PendingInviteType значение ESteamSession::AdvertisedSessionClient
1146       Записывает в PendingInvite.ServerIp значение FString::Printf(TEXT("-SteamConnectIP=%s"), *ServerIpAddrStr)
```

<a id="sym-556324"></a>

## FOnlineSessionSteam::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1152 · function

```
bool FOnlineSessionSteam::SendSessionInviteToFriend(int32 LocalUserNum,FName SessionName,const FUniqueNetId & Friend)
```

AST · строки 1152–1157

```
1154 Объявляет — TArray<FUniqueNetIdRef> Friends;
1155 Вызывает Friends.Add(Friend.AsShared())
1156 Возвращает SendSessionInviteToFriends(LocalUserNum, SessionName, Friends)
```

<a id="sym-556325"></a>

## FOnlineSessionSteam::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1159 · function

```
bool FOnlineSessionSteam::SendSessionInviteToFriend(const FUniqueNetId & LocalUserId,FName SessionName,const FUniqueNetId & Friend)
```

Возвращает результат SendSessionInviteToFriend с аргументами 0, SessionName, Friend. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1159–1163

```
1162 Возвращает SendSessionInviteToFriend(0, SessionName, Friend)
```

<a id="sym-556326"></a>

## FOnlineSessionSteam::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1165 · function

```
bool FOnlineSessionSteam::SendSessionInviteToFriends(int32 LocalUserNum,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

AST · строки 1165–1224

```
1167 Объявляет — bool bSuccess = false;
1169 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
1170 Если (Session && Session->SessionInfo.IsValid())
1172   Объявляет — FOnlineSessionInfoSteam* SessionInfo = (FOnlineSessionInfoSteam*)(Session->SessionInfo.Get());
1173   Если (SessionInfo->SessionType == ESteamSession::LobbySession && SessionInfo->SessionId->IsValid())
1175     Цикл — for (int32 FriendIdx=0; FriendIdx < Friends.Num(); FriendIdx++)
1177       Объявляет — const FUniqueNetIdSteam& FriendId = FUniqueNetIdSteam::Cast(*Friends[FriendIdx]);
1181       Если (SteamMatchmaking()->InviteUserToLobby(*SessionInfo->SessionId, FriendId))
1183         Записывает в bSuccess значение true
1185       Иначе
1187         Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Error inviting %s to session %s, not connected to Steam"), *FriendId.ToDebugString(), *SessionName.ToString())
1191   Иначе
1191     Если (SessionInfo->SessionType == ESteamSession::AdvertisedSessionHost || SessionInfo->SessionType == ESteamSession::AdvertisedSessionClient)
1194       Объявляет — FString ConnectionURL = GetSteamConnectionString(SessionName);
1196       Цикл — for (int32 FriendIdx=0; FriendIdx < Friends.Num(); FriendIdx++)
1198         Объявляет — FUniqueNetIdSteam& FriendId = (FUniqueNetIdSteam&)(Friends[FriendIdx].Get());
1202         Если (SteamFriends()->InviteUserToGame(FriendId, TCHAR_TO_UTF8(*ConnectionURL)))
1204           Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Inviting %s to session %s with %s"), *FriendId.ToDebugString(), *SessionName.ToString(), *ConnectionURL)
1205           Записывает в bSuccess значение true
1207         Иначе
1209           Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Error inviting %s to session %s"), *FriendId.ToDebugString(), *SessionName.ToString())
1213     Иначе
1215       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Invalid session info for invite %s"), *SessionName.ToString())
1218 Иначе
1220   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Missing or invalid session %s for invite request"), *SessionName.ToString())
1223 Возвращает bSuccess
```

<a id="sym-556327"></a>

## FOnlineSessionSteam::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1226 · function

```
bool FOnlineSessionSteam::SendSessionInviteToFriends(const FUniqueNetId & LocalUserId,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

Возвращает результат SendSessionInviteToFriends с аргументами 0, SessionName, Friends. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1226–1230

```
1229 Возвращает SendSessionInviteToFriends(0, SessionName, Friends)
```

<a id="sym-556328"></a>

## FOnlineSessionSteam::GetSteamConnectionString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1232 · function

```
FString FOnlineSessionSteam::GetSteamConnectionString(FName SessionName)
```

AST · строки 1232–1247

```
1234 Объявляет — FString ConnectionString;
1236 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
1237 Если (Session && Session->SessionInfo.IsValid())
1239   Объявляет — FOnlineSessionInfoSteam* SessionInfo = (FOnlineSessionInfoSteam*)(Session->SessionInfo.Get());
1240   Если (SessionInfo->SessionType == ESteamSession::AdvertisedSessionHost || SessionInfo->SessionType == ESteamSession::AdvertisedSessionClient)
1242     Записывает в ConnectionString значение FString::Printf(TEXT("-SteamConnectIP=%s"), *SessionInfo->HostAddr->ToString(true))
1246 Возвращает ConnectionString
```

<a id="sym-556329"></a>

## GetConnectStringFromSessionInfo

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1250 · function

```
bool GetConnectStringFromSessionInfo(TSharedPtr<FOnlineSessionInfoSteam> & SessionInfo,FString & ConnectInfo,int32 PortOverride=0)
```

AST с фрагментами · строки 1250–1295

```
1252 Объявляет — bool bSuccess = false;
1254 Если (SessionInfo.IsValid())
1256   Объявляет — bool bP2PDataValid = (SessionInfo->SteamP2PAddr.IsValid() && SessionInfo->SteamP2PAddr->IsValid());
1257   Объявляет — bool bHostDataValid = (SessionInfo->HostAddr.IsValid() && SessionInfo->HostAddr->IsValid());
1260   Если (bHostDataValid && SessionInfo->ConnectionMethod == FSteamConnectionMethod::Direct)
1262     Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Using Host Data for Connection Serialization"))
1264     Объявляет — int32 HostPort = SessionInfo->HostAddr->GetPort();
1265     Если (PortOverride > 0)
1267       Записывает в HostPort значение PortOverride
1270     Записывает в ConnectInfo значение FString::Printf(TEXT("%s:%d"), *SessionInfo->HostAddr->ToString(false), HostPort)
1271     Записывает в bSuccess значение true
1273   Иначе
1273     Если (bP2PDataValid)
1275       Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Using P2P Data for Connection Serialization"))
1277       Объявляет — int32 SteamPort = SessionInfo->SteamP2PAddr->GetPort();
1278       Если (PortOverride > 0)
1280         Записывает в SteamPort значение PortOverride
1283       Записывает в ConnectInfo значение FString::Printf(STEAM_URL_PREFIX TEXT("%s:%d"), *SessionInfo->SteamP2PAddr->ToString(false), SteamPort)
1284       Записывает в bSuccess значение true
1286     Иначе
1288       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Steam could not resolve session info! ValidP2P[%d] ValidHost[%d] ConnectionMethod[%s]"), bP2PDataValid, bHostDataValid, *LexToString(SessionInfo->ConnectionMethod))
1290       Возвращает false
1294 Возвращает bSuccess
```

<a id="sym-556330"></a>

## FOnlineSessionSteam::GetResolvedConnectString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1297 · function

```
bool FOnlineSessionSteam::GetResolvedConnectString(FName SessionName,FString & ConnectInfo,FName PortType)
```

AST · строки 1297–1328

```
1299 Объявляет — bool bSuccess = false;
1301 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
1302 Если (Session != nullptr)
1304   Объявляет — TSharedPtr<FOnlineSessionInfoSteam> SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoSteam>(Session->SessionInfo);
1305   Если (PortType == NAME_BeaconPort)
1307     Объявляет — int32 BeaconListenPort = GetBeaconPortFromSessionSettings(Session->SessionSettings);
1308     Записывает в bSuccess значение GetConnectStringFromSessionInfo(SessionInfo, ConnectInfo, BeaconListenPort)
1310   Иначе
1310     Если (PortType == NAME_GamePort)
1312       Записывает в bSuccess значение GetConnectStringFromSessionInfo(SessionInfo, ConnectInfo)
1315   Если (!bSuccess)
1317     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Invalid session info for session %s in GetResolvedConnectString()"), *SessionName.ToString())
1320 Иначе
1322   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unknown session name (%s) specified to GetResolvedConnectString()"), *SessionName.ToString())
1327 Возвращает bSuccess
```

<a id="sym-556331"></a>

## FOnlineSessionSteam::GetResolvedConnectString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1330 · function

```
bool FOnlineSessionSteam::GetResolvedConnectString(const FOnlineSessionSearchResult & SearchResult,const FName PortType,FString & ConnectInfo)
```

AST · строки 1330–1354

```
1332 Объявляет — bool bSuccess = false;
1333 Если (SearchResult.Session.SessionInfo.IsValid())
1335   Объявляет — TSharedPtr<FOnlineSessionInfoSteam> SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoSteam>(SearchResult.Session.SessionInfo);
1337   Если (PortType == NAME_BeaconPort)
1339     Объявляет — int32 BeaconListenPort = GetBeaconPortFromSessionSettings(SearchResult.Session.SessionSettings);
1340     Записывает в bSuccess значение GetConnectStringFromSessionInfo(SessionInfo, ConnectInfo, BeaconListenPort)
1342   Иначе
1342     Если (PortType == NAME_GamePort)
1344       Записывает в bSuccess значение GetConnectStringFromSessionInfo(SessionInfo, ConnectInfo)
1348 Если (!bSuccess || ConnectInfo.IsEmpty())
1350   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Invalid session info in search result to GetResolvedConnectString()"))
1353 Возвращает bSuccess
```

<a id="sym-556332"></a>

## FOnlineSessionSteam::GetCustomDedicatedServerName

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1356 · function

```
FString FOnlineSessionSteam::GetCustomDedicatedServerName() const
```

AST · строки 1356–1373

```
1358 Объявляет — FString ServerName;
1360 Если (!FParse::Value(FCommandLine::Get(), TEXT("-SteamServerName="), ServerName))
1362   Вызывает GConfig->GetString(TEXT("OnlineSubsystemSteam"), TEXT("SteamServerName"), ServerName, GEngineIni)
1365 Если (ServerName.Len() >= k_cbMaxGameServerName)
1367   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("SteamServerName overflows the maximum amount of characters %d allowed, truncating."), k_cbMaxGameServerName)
1369   Вызывает ServerName.LeftInline(k_cbMaxGameServerName - 1)
1372 Возвращает ServerName
```

<a id="sym-556333"></a>

## FOnlineSessionSteam::CreateSessionIdFromString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1375 · function

```
FUniqueNetIdPtr FOnlineSessionSteam::CreateSessionIdFromString(const FString & SessionIdStr)
```

AST · строки 1375–1382

```
1377 Если (!SessionIdStr.IsEmpty())
1379   Возвращает FUniqueNetIdSteam::Create(SessionIdStr)
1381 Возвращает nullptr
```

<a id="sym-556334"></a>

## FOnlineSessionSteam::GetSessionSettings

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1384 · function

```
FOnlineSessionSettings * FOnlineSessionSteam::GetSessionSettings(FName SessionName)
```

AST · строки 1384–1392

```
1386 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
1387 Если (Session)
1389   Возвращает &Session->SessionSettings
1391 Возвращает nullptr
```

<a id="sym-556335"></a>

## FOnlineSessionSteam::RegisterVoice

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1394 · function

```
void FOnlineSessionSteam::RegisterVoice(const FUniqueNetId & PlayerId)
```

AST · строки 1394–1415

```
1396 Если (!SteamSubsystem->IsDedicated())
1398   Если (PlayerId.IsValid())
1400     Объявляет — IOnlineVoicePtr VoiceInt = SteamSubsystem->GetVoiceInterface();
1401     Если (VoiceInt.IsValid())
1403       Если (!SteamSubsystem->IsLocalPlayer(PlayerId))
1405         Вызывает VoiceInt->RegisterRemoteTalker(PlayerId)
1407       Иначе
1410         Вызывает VoiceInt->ProcessMuteChangeNotification()
```

<a id="sym-556336"></a>

## FOnlineSessionSteam::UnregisterVoice

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1417 · function

```
void FOnlineSessionSteam::UnregisterVoice(const FUniqueNetId & PlayerId)
```

AST · строки 1417–1430

```
1419 Если (!SteamSubsystem->IsDedicated())
1421   Объявляет — IOnlineVoicePtr VoiceInt = SteamSubsystem->GetVoiceInterface();
1422   Если (VoiceInt.IsValid())
1424     Если (PlayerId.IsValid() && !SteamSubsystem->IsLocalPlayer(PlayerId))
1426       Вызывает VoiceInt->UnregisterRemoteTalker(PlayerId)
```

<a id="sym-556337"></a>

## FOnlineSessionSteam::RegisterPlayer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1432 · function

```
bool FOnlineSessionSteam::RegisterPlayer(FName SessionName,const FUniqueNetId & PlayerId,bool bWasInvited)
```

AST · строки 1432–1437

```
1434 Объявляет — TArray< FUniqueNetIdRef > Players;
1435 Вызывает Players.Add(PlayerId.AsShared())
1436 Возвращает RegisterPlayers(SessionName, Players, bWasInvited)
```

<a id="sym-556338"></a>

## FOnlineSessionSteam::RegisterPlayers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1439 · function

```
bool FOnlineSessionSteam::RegisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players,bool bWasInvited)
```

AST · строки 1439–1491

```
1441 Объявляет — bool bSuccess = false;
1442 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
1443 Если (Session)
1445   Если (Session->SessionInfo.IsValid())
1447     Объявляет — FOnlineSessionInfoSteam* SessionInfo = (FOnlineSessionInfoSteam*)(Session->SessionInfo.Get());
1449     Объявляет — ISteamFriends* SteamFriendsPtr = SteamFriends();
1450     Цикл — for (int32 PlayerIdx=0; PlayerIdx < Players.Num(); PlayerIdx++)
1452       Объявляет — const FUniqueNetIdRef& PlayerId = Players[PlayerIdx];
1453       Объявляет — const FUniqueNetIdSteam& SteamId = (const FUniqueNetIdSteam&)*PlayerId;
1455       Объявляет — FUniqueNetIdMatcher PlayerMatch(SteamId);
1456       Если (Session->RegisteredPlayers.IndexOfByPredicate(PlayerMatch) == INDEX_NONE)
1458         Вызывает Session->RegisteredPlayers.Add(PlayerId)
1461         Если (!SteamSubsystem->IsLocalPlayer(SteamId))
1463           Если (SteamFriendsPtr)
1465             Вызывает SteamFriendsPtr->RequestUserInformation(SteamId, true)
1469       Иначе
1471         Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Player %s already registered in session %s"), *Players[PlayerIdx]->ToDebugString(), *SessionName.ToString())
1474       Вызывает RegisterVoice(SteamId)
1477     Записывает в bSuccess значение true
1479   Иначе
1481     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No session info to join for session (%s)"), *SessionName.ToString())
1484 Иначе
1486   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No game present to join for session (%s)"), *SessionName.ToString())
1489 Вызывает TriggerOnRegisterPlayersCompleteDelegates(SessionName, Players, bSuccess)
1490 Возвращает bSuccess
```

<a id="sym-556339"></a>

## FOnlineSessionSteam::RegisterLocalPlayers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1493 · function

```
void FOnlineSessionSteam::RegisterLocalPlayers(FNamedOnlineSession * Session)
```

AST · строки 1493–1507

```
1495 Если (!SteamSubsystem->IsDedicated())
1497   Объявляет — IOnlineVoicePtr VoiceInt = SteamSubsystem->GetVoiceInterface();
1498   Если (VoiceInt.IsValid())
1500     Цикл — for (int32 Index = 0; Index < MAX_LOCAL_PLAYERS; Index++)
1503       Вызывает VoiceInt->RegisterLocalTalker(Index)
```

<a id="sym-556340"></a>

## FOnlineSessionSteam::UnregisterPlayer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1509 · function

```
bool FOnlineSessionSteam::UnregisterPlayer(FName SessionName,const FUniqueNetId & PlayerId)
```

AST · строки 1509–1514

```
1511 Объявляет — TArray< FUniqueNetIdRef > Players;
1512 Вызывает Players.Add(PlayerId.AsShared())
1513 Возвращает UnregisterPlayers(SessionName, Players)
```

<a id="sym-556341"></a>

## FOnlineSessionSteam::UnregisterPlayers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1516 · function

```
bool FOnlineSessionSteam::UnregisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players)
```

AST · строки 1516–1558

```
1518 Объявляет — bool bSuccess = false;
1520 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
1521 Если (Session)
1523   Если (Session->SessionInfo.IsValid())
1525     Объявляет — FOnlineSessionInfoSteam* SessionInfo = (FOnlineSessionInfoSteam*)(Session->SessionInfo.Get());
1527     Цикл — for (int32 PlayerIdx=0; PlayerIdx < Players.Num(); PlayerIdx++)
1529       Объявляет — const FUniqueNetIdRef& PlayerId = Players[PlayerIdx];
1531       Объявляет — FUniqueNetIdMatcher PlayerMatch(*PlayerId);
1532       Объявляет — int32 RegistrantIndex = Session->RegisteredPlayers.IndexOfByPredicate(PlayerMatch);
1533       Если (RegistrantIndex != INDEX_NONE)
1535         Вызывает Session->RegisteredPlayers.RemoveAtSwap(RegistrantIndex)
1536         Вызывает UnregisterVoice(*PlayerId)
1538       Иначе
1540         Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Player %s is not part of session (%s)"), *PlayerId->ToDebugString(), *SessionName.ToString())
1544     Записывает в bSuccess значение true
1546   Иначе
1548     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No session info to leave for session (%s)"), *SessionName.ToString())
1551 Иначе
1553   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No game present to leave for session (%s)"), *SessionName.ToString())
1556 Вызывает TriggerOnUnregisterPlayersCompleteDelegates(SessionName, Players, bSuccess)
1557 Возвращает bSuccess
```

<a id="sym-556342"></a>

## FOnlineSessionSteam::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1560 · function

```
void FOnlineSessionSteam::Tick(float DeltaTime)
```

AST · строки 1560–1565

```
1562 Вызывает SCOPE_CYCLE_COUNTER(STAT_Session_Interface)
1563 Вызывает TickLanTasks(DeltaTime)
1564 Вызывает TickPendingInvites(DeltaTime)
```

<a id="sym-556343"></a>

## FOnlineSessionSteam::TickLanTasks

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1567 · function

```
void FOnlineSessionSteam::TickLanTasks(float DeltaTime)
```

AST · строки 1567–1573

```
1569 Если (LANSession != nullptr && LANSession->GetBeaconState() > ELanBeaconState::NotUsingLanBeacon)
1571   Вызывает LANSession->Tick(DeltaTime)
```

<a id="sym-556344"></a>

## FOnlineSessionSteam::TickPendingInvites

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1575 · function

```
void FOnlineSessionSteam::TickPendingInvites(float DeltaTime)
```

AST · строки 1575–1601

```
1577 Если (PendingInvite.PendingInviteType != ESteamSession::None)
1579   Если (OnSessionUserInviteAcceptedDelegates.IsBound())
1581     Объявляет — FOnlineAsyncItem* NewEvent = nullptr;
1582     Если (PendingInvite.PendingInviteType == ESteamSession::LobbySession)
1584       Записывает в NewEvent значение new FOnlineAsyncEventSteamLobbyInviteAccepted(SteamSubsystem, *FUniqueNetIdSteam::EmptyId(), *PendingInvite.LobbyId)
1586     Иначе
1588       Записывает в NewEvent значение new FOnlineAsyncEventSteamInviteAccepted(SteamSubsystem, *FUniqueNetIdSteam::EmptyId(), PendingInvite.ServerIp)
1591     Если (NewEvent)
1593       Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("%s"), *NewEvent->ToString())
1594       Вызывает SteamSubsystem->QueueAsyncOutgoingItem(NewEvent)
1598     Записывает в PendingInvite.PendingInviteType значение ESteamSession::None
```

<a id="sym-556345"></a>

## FOnlineSessionSteam::AppendSessionToPacket

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1603 · function

```
void FOnlineSessionSteam::AppendSessionToPacket(FNboSerializeToBufferSteam & Packet,FOnlineSession * Session)
```

AST · строки 1603–1616

```
1606 Операция — ((FNboSerializeToBuffer&)Packet) << StaticCastSharedPtr<const FUniqueNetIdSteam>(Session->OwningUserId)->UniqueNetId << Session->OwningUserName << Session->NumOpenPrivateConnections << Session->NumOpenPublicConnections
1612 Операция — Packet << *StaticCastSharedPtr<FOnlineSessionInfoSteam>(Session->SessionInfo)
1615 Вызывает AppendSessionSettingsToPacket(Packet, &Session->SessionSettings)
```

<a id="sym-556346"></a>

## FOnlineSessionSteam::AppendSessionSettingsToPacket

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1618 · function

```
void FOnlineSessionSteam::AppendSessionSettingsToPacket(FNboSerializeToBufferSteam & Packet,FOnlineSessionSettings * SessionSettings)
```

AST · строки 1618–1665

```
1620 Ветка препроцессора — #if DEBUG_LAN_BEACON
1621   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Sending session settings to client"))
1625 Операция — ((FNboSerializeToBuffer&)Packet) << SessionSettings->NumPublicConnections << SessionSettings->NumPrivateConnections << (uint8)SessionSettings->bShouldAdvertise << (uint8)SessionSettings->bIsLANMatch << (uint8)SessionSettings->bIsDedicated << (uint8)SessionSettings->bUsesStats << (uint8)SessionSettings->bAllowJoinInProgress << (uint8)SessionSettings->bAllowInvites << (uint8)SessionSettings->bUsesPresence << (uint8)SessionSettings->bUseLobbiesIfAvailable << (uint8)SessionSettings->bAllowJoinViaPresence << (uint8)SessionSettings->bAllowJoinViaPresenceFriendsOnly << (uint8)SessionSettings->bAntiCheatProtected << SessionSettings->BuildUniqueId
1641 Объявляет — int32 NumAdvertisedProperties = 0;
1642 Цикл — for (FSessionSettings::TConstIterator It(SessionSettings->Settings); It; ++It)
1644   Объявляет — const FOnlineSessionSetting& Setting = It.Value();
1645   Если (Setting.AdvertisementType >= EOnlineDataAdvertisementType::ViaOnlineService)
1647     Операция — NumAdvertisedProperties++
1652 Операция — ((FNboSerializeToBuffer&)Packet) << (int32)NumAdvertisedProperties
1653 Цикл — for (FSessionSettings::TConstIterator It(SessionSettings->Settings); It; ++It)
1655   Объявляет — const FOnlineSessionSetting& Setting = It.Value();
1656   Если (Setting.AdvertisementType >= EOnlineDataAdvertisementType::ViaOnlineService)
1658     Операция — ((FNboSerializeToBuffer&)Packet) << It.Key()
1659     Операция — Packet << Setting
1660     Ветка препроцессора — #if DEBUG_LAN_BEACON
1661       Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("%s"), *Setting.ToString())
```

<a id="sym-556347"></a>

## FOnlineSessionSteam::OnValidQueryPacketReceived

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1667 · function

```
void FOnlineSessionSteam::OnValidQueryPacketReceived(uint8 * PacketData,int32 PacketLength,uint64 ClientNonce)
```

AST · строки 1667–1697

```
1670 Объявляет — FScopeLock ScopeLock(&SessionLock);
1671 Цикл — for (int32 SessionIndex = 0; SessionIndex < Sessions.Num(); SessionIndex++)
1673   Объявляет — FNamedOnlineSession& Session = Sessions[SessionIndex];
1675   Объявляет — const FOnlineSessionSettings& Settings = Session.SessionSettings;
1677   Объявляет — const bool bIsMatchInProgress = Session.SessionState == EOnlineSessionState::InProgress;
1679   Объявляет — const bool bIsMatchJoinable = Settings.bIsLANMatch && (!bIsMatchInProgress || Settings.bAllowJoinInProgress) && Settings.NumPublicConnections > 0;
1684   Если (bIsMatchJoinable)
1686     Объявляет — FNboSerializeToBufferSteam Packet(LAN_BEACON_MAX_PACKET_SIZE);
1688     Вызывает LANSession->CreateHostResponsePacket(Packet, ClientNonce)
1691     Вызывает AppendSessionToPacket(Packet, &Session)
1694     Вызывает LANSession->BroadcastPacket(Packet, Packet.GetByteCount())
```

<a id="sym-556348"></a>

## FOnlineSessionSteam::ReadSessionFromPacket

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1699 · function

```
void FOnlineSessionSteam::ReadSessionFromPacket(FNboSerializeFromBufferSteam & Packet,FOnlineSession * Session)
```

AST · строки 1699–1721

```
1701 Ветка препроцессора — #if DEBUG_LAN_BEACON
1702   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Reading session information from server"))
1705 Объявляет — uint64 OwningUserId;
1706 Операция — Packet >> OwningUserId >> Session->OwningUserName >> Session->NumOpenPrivateConnections >> Session->NumOpenPublicConnections
1711 Записывает в Session->OwningUserId значение FUniqueNetIdSteam::Create(OwningUserId)
1714 Объявляет — FOnlineSessionInfoSteam* SteamSessionInfo = new FOnlineSessionInfoSteam(ESteamSession::LANSession);
1715 Записывает в SteamSessionInfo->HostAddr значение ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr()
1716 Операция — Packet >> *SteamSessionInfo
1717 Записывает в Session->SessionInfo значение MakeShareable(SteamSessionInfo)
1720 Вызывает ReadSettingsFromPacket(Packet, Session->SessionSettings)
```

<a id="sym-556349"></a>

## FOnlineSessionSteam::ReadSettingsFromPacket

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1723 · function

```
void FOnlineSessionSteam::ReadSettingsFromPacket(FNboSerializeFromBufferSteam & Packet,FOnlineSessionSettings & SessionSettings)
```

AST · строки 1723–1792

```
1725 Ветка препроцессора — #if DEBUG_LAN_BEACON
1726   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Reading game settings from server"))
1730 Вызывает SessionSettings.Settings.Empty()
1733 Операция — Packet >> SessionSettings.NumPublicConnections >> SessionSettings.NumPrivateConnections
1735 Объявляет — uint8 Read = 0;
1737 Операция — Packet >> Read
1738 Записывает в SessionSettings.bShouldAdvertise значение !!Read
1739 Операция — Packet >> Read
1740 Записывает в SessionSettings.bIsLANMatch значение !!Read
1741 Операция — Packet >> Read
1742 Записывает в SessionSettings.bIsDedicated значение !!Read
1743 Операция — Packet >> Read
1744 Записывает в SessionSettings.bUsesStats значение !!Read
1745 Операция — Packet >> Read
1746 Записывает в SessionSettings.bAllowJoinInProgress значение !!Read
1747 Операция — Packet >> Read
1748 Записывает в SessionSettings.bAllowInvites значение !!Read
1749 Операция — Packet >> Read
1750 Записывает в SessionSettings.bUsesPresence значение !!Read
1751 Операция — Packet >> Read
1752 Записывает в SessionSettings.bUseLobbiesIfAvailable значение !!Read
1753 Операция — Packet >> Read
1754 Записывает в SessionSettings.bAllowJoinViaPresence значение !!Read
1755 Операция — Packet >> Read
1756 Записывает в SessionSettings.bAllowJoinViaPresenceFriendsOnly значение !!Read
1757 Операция — Packet >> Read
1758 Записывает в SessionSettings.bAntiCheatProtected значение !!Read
1761 Операция — Packet >> SessionSettings.BuildUniqueId
1764 Объявляет — int32 NumAdvertisedProperties = 0;
1766 Операция — Packet >> NumAdvertisedProperties
1767 Если (Packet.HasOverflow() == false)
1769   Объявляет — FName Key;
1771   Цикл — for (int32 Index = 0; Index < NumAdvertisedProperties && Packet.HasOverflow() == false; Index++)
1775     Объявляет — FOnlineSessionSetting Setting;
1776     Операция — Packet >> Key
1777     Операция — Packet >> Setting
1778     Вызывает SessionSettings.Set(Key, Setting)
1780     Ветка препроцессора — #if DEBUG_LAN_BEACON
1781       Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("%s"), *Setting->ToString())
1787 Если (Packet.HasOverflow())
1789   Вызывает SessionSettings.Settings.Empty()
1790   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Packet overflow detected in ReadGameSettingsFromPacket()"))
```

<a id="sym-556350"></a>

## FOnlineSessionSteam::OnValidResponsePacketReceived

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1794 · function

```
void FOnlineSessionSteam::OnValidResponsePacketReceived(uint8 * PacketData,int32 PacketLength)
```

AST · строки 1794–1815

```
1797 Объявляет — FOnlineSessionSettings NewServer;
1798 Если (CurrentSessionSearch.IsValid())
1801   Объявляет — FOnlineSessionSearchResult* NewResult = new (CurrentSessionSearch->SearchResults) FOnlineSessionSearchResult();
1802   Объявляет — FOnlineSession* NewSession = &NewResult->Session;
1805   Объявляет — FNboSerializeFromBufferSteam Packet(PacketData, PacketLength);
1807   Вызывает ReadSessionFromPacket(Packet, NewSession)
1811 Иначе
1813   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to create new online game settings object"))
```

<a id="sym-556351"></a>

## FOnlineSessionSteam::OnLANSearchTimeout

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1817 · function

```
void FOnlineSessionSteam::OnLANSearchTimeout()
```

AST · строки 1817–1866

```
1820 Объявляет — bool bWasHosting = false;
1823 Объявляет — FScopeLock ScopeLock(&SessionLock);
1824 Цикл — for (int32 SessionIdx=0; SessionIdx < Sessions.Num(); SessionIdx++)
1826   Объявляет — FNamedOnlineSession& Session = Sessions[SessionIdx];
1827   Если (Session.SessionSettings.bShouldAdvertise && Session.SessionSettings.bIsLANMatch && SteamSubsystem->IsServer())
1831     Записывает в bWasHosting значение true
1832     Выходит из ближайшего цикла или switch — break;
1837 Если (bWasHosting)
1839   Объявляет — FOnValidQueryPacketDelegate QueryPacketDelegate = FOnValidQueryPacketDelegate::CreateRaw(this, &FOnlineSessionSteam::OnValidQueryPacketReceived);
1841   Если (LANSession->Host(QueryPacketDelegate))
1843     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to restart hosted LAN session after search completion"))
1846 Иначе
1849   Вызывает LANSession->StopLANSession()
1852 Если (CurrentSessionSearch.IsValid())
1854   Если (CurrentSessionSearch->SearchResults.Num() > 0)
1857     Вызывает CurrentSessionSearch->SortSearchResults()
1859   Записывает в CurrentSessionSearch->SearchState значение EOnlineAsyncTaskState::Done
1861   Записывает в CurrentSessionSearch значение nullptr
1865 Вызывает TriggerOnFindSessionsCompleteDelegates(true)
```

<a id="sym-556352"></a>

## FOnlineSessionSteam::SyncLobbies

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1868 · function

```
void FOnlineSessionSteam::SyncLobbies()
```

AST · строки 1868–1893

```
1870 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Member of %d lobbies"), JoinedLobbyList.Num())
1871 Объявляет — TArray<FUniqueNetIdSteamRef> LobbiesToRemove = JoinedLobbyList;
1874 Объявляет — FScopeLock ScopeLock(&SessionLock);
1875 Цикл — for (int32 SessionIdx=0; SessionIdx < Sessions.Num(); SessionIdx++)
1877   Объявляет — const FNamedOnlineSession& Session = Sessions[SessionIdx];
1878   Объявляет — FOnlineSessionInfoSteam* SessionInfo = (FOnlineSessionInfoSteam*)(Session.SessionInfo.Get());
1879   Если (SessionInfo->SessionType == ESteamSession::LobbySession && SessionInfo->SessionId->IsValid())
1881     Вызывает LobbiesToRemove.RemoveSingleSwap(SessionInfo->SessionId)
1886 Цикл — for (int32 LobbyIdx=0; LobbyIdx < LobbiesToRemove.Num(); LobbyIdx++)
1888   Объявляет — const FUniqueNetIdSteam& LobbyId = *LobbiesToRemove[LobbyIdx];
1889   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Lobby %s out of sync, removing..."), *LobbyId.ToDebugString())
1890   Объявляет — FOnlineAsyncTaskSteamLeaveLobby* NewTask = new FOnlineAsyncTaskSteamLeaveLobby(SteamSubsystem, TEXT("OUTOFSYNC"), LobbyId);
1891   Вызывает SteamSubsystem->QueueAsyncTask(NewTask)
```

<a id="sym-556353"></a>

## FOnlineSessionSteam::GetNumSessions

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1895 · function

```
int32 FOnlineSessionSteam::GetNumSessions()
```

AST · строки 1895–1899

```
1897 Объявляет — FScopeLock ScopeLock(&SessionLock);
1898 Возвращает Sessions.Num()
```

<a id="sym-556354"></a>

## FOnlineSessionSteam::DumpSessionState

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1901 · function

```
void FOnlineSessionSteam::DumpSessionState()
```

AST · строки 1901–1930

```
1903 Объявляет — FScopeLock ScopeLock(&SessionLock);
1905 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Member of %d lobbies"), JoinedLobbyList.Num())
1906 Объявляет — TArray<FUniqueNetIdSteamRef> OutOfSyncLobbies = JoinedLobbyList;
1907 Цикл — for (int32 SessionIdx=0; SessionIdx < Sessions.Num(); SessionIdx++)
1909   Объявляет — const FNamedOnlineSession& Session = Sessions[SessionIdx];
1910   Объявляет — FOnlineSessionInfoSteam* SessionInfo = (FOnlineSessionInfoSteam*)(Session.SessionInfo.Get());
1911   Если (SessionInfo->SessionType == ESteamSession::LobbySession && SessionInfo->SessionId->IsValid())
1913     Вызывает OutOfSyncLobbies.RemoveSingleSwap(SessionInfo->SessionId)
1917 Если (OutOfSyncLobbies.Num() > 0)
1919   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Out of sync lobbies: %d"), OutOfSyncLobbies.Num())
1920   Цикл — for (int32 LobbyIdx=0; LobbyIdx < OutOfSyncLobbies.Num(); LobbyIdx++)
1922     Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("%s"), *OutOfSyncLobbies[LobbyIdx]->ToDebugString())
1926 Цикл — for (int32 SessionIdx=0; SessionIdx < Sessions.Num(); SessionIdx++)
1928   Вызывает DumpNamedSession(&Sessions[SessionIdx])
```

<a id="sym-556355"></a>

## FOnlineSessionSteam::RegisterLocalPlayer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1932 · function

```
void FOnlineSessionSteam::RegisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnRegisterLocalPlayerCompleteDelegate & Delegate)
```

Передаёт управление Delegate.ExecuteIfBound с аргументами PlayerId, EOnJoinSessionCompleteResult::Success. Сам вызов записан как отдельная инструкция.

AST · строки 1932–1935

```
1934 Вызывает Delegate.ExecuteIfBound(PlayerId, EOnJoinSessionCompleteResult::Success)
```

<a id="sym-556356"></a>

## FOnlineSessionSteam::UnregisterLocalPlayer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1937 · function

```
void FOnlineSessionSteam::UnregisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnUnregisterLocalPlayerCompleteDelegate & Delegate)
```

Передаёт управление Delegate.ExecuteIfBound с аргументами PlayerId, true. Сам вызов записан как отдельная инструкция.

AST · строки 1937–1940

```
1939 Вызывает Delegate.ExecuteIfBound(PlayerId, true)
```

<a id="sym-556357"></a>

## LexToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1943 · function

```
FString LexToString(const FSteamConnectionMethod Method)
```

AST · строки 1943–1957

```
1945 Выбор ветви — switch (Method)
1947   Ветка default
1948   Ветка FSteamConnectionMethod::None
1949     Возвращает TEXT("None")
1950   Ветка FSteamConnectionMethod::Direct
1951     Возвращает TEXT("Direct")
1952   Ветка FSteamConnectionMethod::P2P
1953     Возвращает TEXT("P2P")
1954   Ветка FSteamConnectionMethod::PartnerHosted
1955     Возвращает TEXT("PartnerHosted")
```

<a id="sym-556358"></a>

## ToConnectionMethod

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.cpp, строка 1959 · function

```
FSteamConnectionMethod ToConnectionMethod(const FString & InString)
```

AST · строки 1959–1977

```
1961 Если (InString == TEXT("Direct"))
1963   Возвращает FSteamConnectionMethod::Direct
1965 Иначе
1965   Если (InString == TEXT("P2P"))
1967     Возвращает FSteamConnectionMethod::P2P
1969   Иначе
1969     Если (InString == TEXT("PartnerHosted"))
1971       Возвращает FSteamConnectionMethod::PartnerHosted
1973     Иначе
1975       Возвращает FSteamConnectionMethod::None
```

<a id="sym-556359"></a>

## FOnlineSessionSteam::FOnlineSessionSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 33 · function

```
FOnlineSessionSteam::FOnlineSessionSteam()
```

AST · строки 33–40

```
33 Инициализирует — : SteamSubsystem(NULL), LANSession(NULL), bSteamworksGameServerConnected(false), GameServerSteamId(NULL), bPolicyResponseReceived(false), CurrentSessionSearch(NULL)
40 Пустое тело функции.
```

<a id="sym-556360"></a>

## FOnlineSessionSteam::TickLanTasks

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 47 · prototype

```
void FOnlineSessionSteam::TickLanTasks(float DeltaTime)
```

[Разбор связанной реализации](symbols-0557.md#sym-556343)

Комментарий исходника

```
Ticks any lan beacon background tasks

@param DeltaTime the time since the last tick
```

<a id="sym-556361"></a>

## FOnlineSessionSteam::TickPendingInvites

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 53 · prototype

```
void FOnlineSessionSteam::TickPendingInvites(float DeltaTime)
```

[Разбор связанной реализации](symbols-0557.md#sym-556344)

Комментарий исходника

```
Tick invites captured from the command line
Waits for a delegate to be listening before triggering
```

<a id="sym-556362"></a>

## FOnlineSessionSteam::CreateLobbySession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 63 · prototype

```
uint32 FOnlineSessionSteam::CreateLobbySession(int32 HostingPlayerNum,class FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0557.md#sym-556294)

Комментарий исходника

```
Create a lobby session, advertised on the Steam backend

@param HostingPlayerNum local index of the user initiating the request
@param Session newly allocated session to create

@return ONLINE_SUCCESS if successful, an error code otherwise
```

<a id="sym-556363"></a>

## FOnlineSessionSteam::CreateInternetSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 73 · prototype

```
uint32 FOnlineSessionSteam::CreateInternetSession(int32 HostingPlayerNum,class FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0557.md#sym-556295)

Комментарий исходника

```
Create a game server session, advertised on the Steam backend

@param HostingPlayerNum local index of the user initiating the request
@param Session newly allocated session to create

@return ONLINE_SUCCESS if successful, an error code otherwise
```

<a id="sym-556364"></a>

## FOnlineSessionSteam::JoinLobbySession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 84 · prototype

```
uint32 FOnlineSessionSteam::JoinLobbySession(int32 PlayerNum,class FNamedOnlineSession * Session,const FOnlineSession * SearchSession)
```

[Разбор связанной реализации](symbols-0557.md#sym-556316)

Комментарий исходника

```
Join a lobby session, advertised on the Steam backend

@param PlayerNum local index of the user initiating the request
@param Session newly allocated session with join information
@param SearchSession the desired session to join

@return ONLINE_SUCCESS if successful, an error code otherwise
```

<a id="sym-556365"></a>

## FOnlineSessionSteam::JoinInternetSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 95 · prototype

```
uint32 FOnlineSessionSteam::JoinInternetSession(int32 PlayerNum,FNamedOnlineSession * Session,const FOnlineSession * SearchSession)
```

[Разбор связанной реализации](symbols-0557.md#sym-556317)

Комментарий исходника

```
Join a game server session, advertised on the Steam backend

@param PlayerNum local index of the user initiating the request
@param Session newly allocated session with join information
@param SearchSession the desired session to join

@return ONLINE_SUCCESS if successful, an error code otherwise
```

<a id="sym-556366"></a>

## FOnlineSessionSteam::EndInternetSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 105 · prototype

```
uint32 FOnlineSessionSteam::EndInternetSession(class FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0557.md#sym-556300)

Комментарий исходника

```
End an internet session, advertised on the Steam backend
NOTE: Lobby sessions remain active until DestroyOnlineSession

@param Session session to end

@return ONLINE_SUCCESS if successful, an error code otherwise
```

<a id="sym-556367"></a>

## FOnlineSessionSteam::DestroyLobbySession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 114 · prototype

```
uint32 FOnlineSessionSteam::DestroyLobbySession(class FNamedOnlineSession * Session,const FOnDestroySessionCompleteDelegate & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556302)

Комментарий исходника

```
Destroy a lobby session, advertised on the Steam backend

@param Session session to destroy

@return ONLINE_SUCCESS if successful, an error code otherwise
```

<a id="sym-556368"></a>

## FOnlineSessionSteam::DestroyInternetSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 123 · prototype

```
uint32 FOnlineSessionSteam::DestroyInternetSession(class FNamedOnlineSession * Session,const FOnDestroySessionCompleteDelegate & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556303)

Комментарий исходника

```
Destroy an internet session, advertised on the Steam backend

@param Session session to destroy

@return ONLINE_SUCCESS if successful, an error code otherwise
```

<a id="sym-556369"></a>

## FOnlineSessionSteam::CreateLANSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 133 · prototype

```
uint32 FOnlineSessionSteam::CreateLANSession(int32 HostingPlayerNum,class FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0557.md#sym-556296)

Комментарий исходника

```
Create a local LAN session, managed by a beacon on the host

@param HostingPlayerNum local index of the user initiating the request
@param Session newly allocated session to create

@return ONLINE_SUCCESS if successful, an error code otherwise
```

<a id="sym-556370"></a>

## FOnlineSessionSteam::JoinLANSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 144 · prototype

```
uint32 FOnlineSessionSteam::JoinLANSession(int32 PlayerNum,class FNamedOnlineSession * Session,const class FOnlineSession * SearchSession)
```

[Разбор связанной реализации](symbols-0557.md#sym-556318)

Комментарий исходника

```
Join a LAN session

@param PlayerNum local index of the user initiating the request
@param Session newly allocated session with join information
@param SearchSession the desired session to join

@return ONLINE_SUCCESS if successful, an error code otherwise
```

<a id="sym-556371"></a>

## FOnlineSessionSteam::FindInternetSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 151 · prototype

```
uint32 FOnlineSessionSteam::FindInternetSession(const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0557.md#sym-556311)

Комментарий исходника

```
Builds a Steamworks query and submits it to the Steamworks backend

@return an Error/success code
```

<a id="sym-556372"></a>

## FOnlineSessionSteam::FindLANSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 158 · prototype

```
uint32 FOnlineSessionSteam::FindLANSession(const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0557.md#sym-556312)

Комментарий исходника

```
Builds a LAN search query and broadcasts it

@return ONLINE_SUCCESS if successful, an error code otherwise
```

<a id="sym-556373"></a>

## FOnlineSessionSteam::AppendSessionToPacket

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 167 · prototype

```
void FOnlineSessionSteam::AppendSessionToPacket(class FNboSerializeToBufferSteam & Packet,class FOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0557.md#sym-556345)

Комментарий исходника

```
Adds the game session data to the packet that is sent by the host
in response to a server query

@param Packet the writer object that will encode the data
@param Session the session to add to the packet
```

<a id="sym-556374"></a>

## FOnlineSessionSteam::AppendSessionSettingsToPacket

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 176 · prototype

```
void FOnlineSessionSteam::AppendSessionSettingsToPacket(class FNboSerializeToBufferSteam & Packet,FOnlineSessionSettings * SessionSettings)
```

[Разбор связанной реализации](symbols-0557.md#sym-556346)

Комментарий исходника

```
Adds the game settings data to the packet that is sent by the host
in response to a server query

@param Packet the writer object that will encode the data
@param SessionSettings the session settings to add to the packet
```

<a id="sym-556375"></a>

## FOnlineSessionSteam::ReadSessionFromPacket

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 185 · prototype

```
void FOnlineSessionSteam::ReadSessionFromPacket(class FNboSerializeFromBufferSteam & Packet,class FOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0557.md#sym-556348)

Комментарий исходника

```
Reads the settings data from the packet and applies it to the
specified object

@param Packet the reader object that will read the data
@param SessionSettings the session settings to copy the data to
```

<a id="sym-556376"></a>

## FOnlineSessionSteam::ReadSettingsFromPacket

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 194 · prototype

```
void FOnlineSessionSteam::ReadSettingsFromPacket(class FNboSerializeFromBufferSteam & Packet,FOnlineSessionSettings & SessionSettings)
```

[Разбор связанной реализации](symbols-0557.md#sym-556349)

Комментарий исходника

```
Reads the settings data from the packet and applies it to the
specified object

@param Packet the reader object that will read the data
@param SessionSettings the session settings to copy the data to
```

<a id="sym-556377"></a>

## FOnlineSessionSteam::OnValidQueryPacketReceived

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 203 · prototype

```
void FOnlineSessionSteam::OnValidQueryPacketReceived(uint8 * PacketData,int32 PacketLength,uint64 ClientNonce)
```

[Разбор связанной реализации](symbols-0557.md#sym-556347)

Комментарий исходника

```
Delegate triggered when the LAN beacon has detected a valid client request has been received

@param PacketData packet data sent by the requesting client with header information removed
@param PacketLength length of the packet not including header size
@param ClientNonce the nonce returned by the client to return with the server packet
```

<a id="sym-556378"></a>

## FOnlineSessionSteam::OnValidResponsePacketReceived

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 211 · prototype

```
void FOnlineSessionSteam::OnValidResponsePacketReceived(uint8 * PacketData,int32 PacketLength)
```

[Разбор связанной реализации](symbols-0557.md#sym-556350)

Комментарий исходника

```
Delegate triggered when the LAN beacon has detected a valid host response to a client request has been received

@param PacketData packet data sent by the requesting client with header information removed
@param PacketLength length of the packet not including header size
```

<a id="sym-556379"></a>

## FOnlineSessionSteam::OnLANSearchTimeout

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 216 · prototype

```
void FOnlineSessionSteam::OnLANSearchTimeout()
```

[Разбор связанной реализации](symbols-0557.md#sym-556351)

Комментарий исходника

```
Delegate triggered when the LAN beacon has finished searching (some time after last received host packet)
```

<a id="sym-556380"></a>

## FOnlineSessionSteam::RegisterVoice

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 223 · prototype

```
void FOnlineSessionSteam::RegisterVoice(const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0557.md#sym-556335)

Комментарий исходника

```
Registers and updates voice data for the given player id

@param PlayerId player to register with the voice subsystem
```

<a id="sym-556381"></a>

## FOnlineSessionSteam::UnregisterVoice

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 230 · prototype

```
void FOnlineSessionSteam::UnregisterVoice(const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0557.md#sym-556336)

Комментарий исходника

```
Unregisters a given player id from the voice subsystem

@param PlayerId player to unregister with the voice subsystem
```

<a id="sym-556382"></a>

## FOnlineSessionSteam::FPendingInviteData::FPendingInviteData

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 262 · function

```
FOnlineSessionSteam::FPendingInviteData::FPendingInviteData()
```

AST · строки 262–266

```
262 Инициализирует — : PendingInviteType(ESteamSession::None), LobbyId(FUniqueNetIdSteam::EmptyId())
265 Пустое тело функции.
```

<a id="sym-556383"></a>

## FOnlineSessionSteam::FOnlineSessionSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 281 · function

```
FOnlineSessionSteam::FOnlineSessionSteam(class FOnlineSubsystemSteam * InSubsystem)
```

AST · строки 281–288

```
281 Инициализирует — : SteamSubsystem(InSubsystem), LANSession(NULL), bSteamworksGameServerConnected(false), GameServerSteamId(NULL), bPolicyResponseReceived(false), CurrentSessionSearch(NULL)
288 Пустое тело функции.
```

<a id="sym-556384"></a>

## FOnlineSessionSteam::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 293 · prototype

```
void FOnlineSessionSteam::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0557.md#sym-556342)

Комментарий исходника

```
Session tick for various background tasks
```

<a id="sym-556385"></a>

## FOnlineSessionSteam::AddNamedSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 303 · function

```
class:FNamedOnlineSession * FOnlineSessionSteam::AddNamedSession(FName SessionName,const FOnlineSessionSettings & SessionSettings)
```

AST · строки 303–307

```
305 Объявляет — FScopeLock ScopeLock(&SessionLock);
306 Возвращает &Sessions.Emplace_GetRef(SessionName, SessionSettings)
```

<a id="sym-556386"></a>

## FOnlineSessionSteam::AddNamedSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 317 · function

```
class:FNamedOnlineSession * FOnlineSessionSteam::AddNamedSession(FName SessionName,const FOnlineSession & Session)
```

AST · строки 317–321

```
319 Объявляет — FScopeLock ScopeLock(&SessionLock);
320 Возвращает &Sessions.Emplace_GetRef(SessionName, Session)
```

<a id="sym-556387"></a>

## FOnlineSessionSteam::GetNamedSessionFromLobbyId

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 330 · function

```
FNamedOnlineSession * FOnlineSessionSteam::GetNamedSessionFromLobbyId(const FUniqueNetIdSteam & LobbyId)
```

AST · строки 330–346

```
332 Объявляет — FScopeLock ScopeLock(&SessionLock);
333 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
335   Объявляет — FNamedOnlineSession& Session = Sessions[SearchIndex];
336   Если (Session.SessionInfo.IsValid())
338     Объявляет — FOnlineSessionInfoSteam* SessionInfo = (FOnlineSessionInfoSteam*)Session.SessionInfo.Get();
339     Если (SessionInfo->SessionType == ESteamSession::LobbySession && *SessionInfo->SessionId == LobbyId)
341       Возвращает &Sessions[SearchIndex]
345 Возвращает NULL
```

<a id="sym-556388"></a>

## FOnlineSessionSteam::GetGameServerSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 354 · function

```
FNamedOnlineSession * FOnlineSessionSteam::GetGameServerSession()
```

AST · строки 354–370

```
356 Объявляет — FScopeLock ScopeLock(&SessionLock);
357 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
359   Объявляет — FNamedOnlineSession& Session = Sessions[SearchIndex];
360   Если (Session.SessionInfo.IsValid())
362     Объявляет — FOnlineSessionInfoSteam* SessionInfo = (FOnlineSessionInfoSteam*)Session.SessionInfo.Get();
363     Если (SessionInfo->SessionType == ESteamSession::AdvertisedSessionHost)
365       Возвращает &Sessions[SearchIndex]
369 Возвращает NULL
```

<a id="sym-556389"></a>

## FOnlineSessionSteam::SyncLobbies

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 376 · prototype

```
void FOnlineSessionSteam::SyncLobbies()
```

[Разбор связанной реализации](symbols-0557.md#sym-556352)

Комментарий исходника

```
Debug function to make sure that the sessions and lobbies are in sync
Leaves any lobby that doesn't have a session associated with it
```

<a id="sym-556390"></a>

## FOnlineSessionSteam::JoinedLobby

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 383 · function

```
void FOnlineSessionSteam::JoinedLobby(const FUniqueNetIdSteam & LobbyId)
```

AST · строки 383–387

```
385 Объявляет — FScopeLock ScopeLock(&JoinedLobbyLock);
386 Вызывает JoinedLobbyList.Add(LobbyId.AsShared())
```

<a id="sym-556391"></a>

## FOnlineSessionSteam::LeftLobby

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 394 · function

```
void FOnlineSessionSteam::LeftLobby(const FUniqueNetIdSteam & LobbyId)
```

AST · строки 394–406

```
396 Объявляет — FScopeLock ScopeLock(&JoinedLobbyLock);
398 Цикл — for (int i = 0; i < JoinedLobbyList.Num(); i++)
400   Если (*JoinedLobbyList[i] == LobbyId)
402     Вызывает JoinedLobbyList.RemoveAt(i)
403     Завершает вызов без значения
```

<a id="sym-556392"></a>

## FOnlineSessionSteam::IsMemberOfLobby

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 415 · function

```
bool FOnlineSessionSteam::IsMemberOfLobby(const FUniqueNetIdSteam & LobbyId)
```

AST · строки 415–427

```
417 Объявляет — FScopeLock ScopeLock(&JoinedLobbyLock);
419 Цикл — for (int i = 0; i < JoinedLobbyList.Num(); i++)
421   Если (*JoinedLobbyList[i] == LobbyId)
423     Возвращает true
426 Возвращает false
```

<a id="sym-556393"></a>

## FOnlineSessionSteam::GetSteamConnectionString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 436 · prototype

```
FString FOnlineSessionSteam::GetSteamConnectionString(FName SessionName)
```

[Разбор связанной реализации](symbols-0557.md#sym-556328)

Комментарий исходника

```
Create the proper connection string so another user can connect to the given session

@param SessionName the session to create the string for

@return the proper connection string for this session
```

<a id="sym-556394"></a>

## FOnlineSessionSteam::CheckPendingSessionInvite

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 441 · prototype

```
void FOnlineSessionSteam::CheckPendingSessionInvite()
```

[Разбор связанной реализации](symbols-0557.md#sym-556323)

Комментарий исходника

```
Parse the command line for invite/join information at launch
```

<a id="sym-556395"></a>

## FOnlineSessionSteam::RegisterLocalPlayers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 448 · prototype

```
void FOnlineSessionSteam::RegisterLocalPlayers(class FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0557.md#sym-556339)

Комментарий исходника

```
Registers all local players with the current session

@param Session the session that they are registering in
```

<a id="sym-556396"></a>

## FOnlineSessionSteam::GetCustomDedicatedServerName

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 457 · prototype

```
FString FOnlineSessionSteam::GetCustomDedicatedServerName() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556332)

Комментарий исходника

```
Parses the dedicated server custom name launch argument as specified by the
-SteamServerName= flag.

@return the custom name if the value of the launch argument is specified and less than 64 characters
		otherwise returns empty string
```

<a id="sym-556397"></a>

## FOnlineSessionSteam::~FOnlineSessionSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 461 · function

```
FOnlineSessionSteam::~FOnlineSessionSteam()
```

AST · строки 461–461

```
461 Пустое тело функции.
```

<a id="sym-556398"></a>

## FOnlineSessionSteam::CreateSessionIdFromString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 463 · prototype

```
FUniqueNetIdPtr FOnlineSessionSteam::CreateSessionIdFromString(const FString & SessionIdStr)
```

[Разбор связанной реализации](symbols-0557.md#sym-556333)

<a id="sym-556399"></a>

## FOnlineSessionSteam::GetNamedSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 465 · function

```
FNamedOnlineSession * FOnlineSessionSteam::GetNamedSession(FName SessionName)
```

AST · строки 465–476

```
467 Объявляет — FScopeLock ScopeLock(&SessionLock);
468 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
470   Если (Sessions[SearchIndex].SessionName == SessionName)
472     Возвращает &Sessions[SearchIndex]
475 Возвращает NULL
```

<a id="sym-556400"></a>

## FOnlineSessionSteam::RemoveNamedSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 478 · function

```
void FOnlineSessionSteam::RemoveNamedSession(FName SessionName)
```

AST · строки 478–489

```
480 Объявляет — FScopeLock ScopeLock(&SessionLock);
481 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
483   Если (Sessions[SearchIndex].SessionName == SessionName)
485     Вызывает Sessions.RemoveAtSwap(SearchIndex)
486     Завершает вызов без значения
```

<a id="sym-556401"></a>

## FOnlineSessionSteam::GetSessionState

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 491 · function

```
EOnlineSessionState::Type FOnlineSessionSteam::GetSessionState(FName SessionName) const
```

AST · строки 491–503

```
493 Объявляет — FScopeLock ScopeLock(&SessionLock);
494 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
496   Если (Sessions[SearchIndex].SessionName == SessionName)
498     Возвращает Sessions[SearchIndex].SessionState
502 Возвращает EOnlineSessionState::NoSession
```

<a id="sym-556402"></a>

## FOnlineSessionSteam::HasPresenceSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 505 · function

```
bool FOnlineSessionSteam::HasPresenceSession()
```

AST · строки 505–517

```
507 Объявляет — FScopeLock ScopeLock(&SessionLock);
508 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
510   Если (Sessions[SearchIndex].SessionSettings.bUsesPresence)
512     Возвращает true
516 Возвращает false
```

<a id="sym-556403"></a>

## FOnlineSessionSteam::CreateSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 520 · prototype

```
bool FOnlineSessionSteam::CreateSession(int32 HostingPlayerNum,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

[Разбор связанной реализации](symbols-0557.md#sym-556292)

Комментарий исходника

```
IOnlineSession
```

<a id="sym-556404"></a>

## FOnlineSessionSteam::CreateSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 521 · prototype

```
bool FOnlineSessionSteam::CreateSession(const FUniqueNetId & HostingPlayerId,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

[Разбор связанной реализации](symbols-0557.md#sym-556293)

<a id="sym-556405"></a>

## FOnlineSessionSteam::StartSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 522 · prototype

```
bool FOnlineSessionSteam::StartSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0557.md#sym-556297)

<a id="sym-556406"></a>

## FOnlineSessionSteam::UpdateSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 523 · prototype

```
bool FOnlineSessionSteam::UpdateSession(FName SessionName,FOnlineSessionSettings & UpdatedSessionSettings,bool bShouldRefreshOnlineData=true)
```

[Разбор связанной реализации](symbols-0557.md#sym-556298)

<a id="sym-556407"></a>

## FOnlineSessionSteam::EndSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 524 · prototype

```
bool FOnlineSessionSteam::EndSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0557.md#sym-556299)

<a id="sym-556408"></a>

## FOnlineSessionSteam::DestroySession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 525 · prototype

```
bool FOnlineSessionSteam::DestroySession(FName SessionName,const FOnDestroySessionCompleteDelegate & CompletionDelegate=FOnDestroySessionCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0557.md#sym-556301)

<a id="sym-556409"></a>

## FOnlineSessionSteam::IsPlayerInSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 526 · prototype

```
bool FOnlineSessionSteam::IsPlayerInSession(FName SessionName,const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0557.md#sym-556304)

<a id="sym-556410"></a>

## FOnlineSessionSteam::StartMatchmaking

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 527 · prototype

```
bool FOnlineSessionSteam::StartMatchmaking(const TArray<FUniqueNetIdRef> & LocalPlayers,FName SessionName,const FOnlineSessionSettings & NewSessionSettings,TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0557.md#sym-556305)

<a id="sym-556411"></a>

## FOnlineSessionSteam::CancelMatchmaking

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 528 · prototype

```
bool FOnlineSessionSteam::CancelMatchmaking(int32 SearchingPlayerNum,FName SessionName)
```

[Разбор связанной реализации](symbols-0557.md#sym-556306)

<a id="sym-556412"></a>

## FOnlineSessionSteam::CancelMatchmaking

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 529 · prototype

```
bool FOnlineSessionSteam::CancelMatchmaking(const FUniqueNetId & SearchingPlayerId,FName SessionName)
```

[Разбор связанной реализации](symbols-0557.md#sym-556307)

<a id="sym-556413"></a>

## FOnlineSessionSteam::FindSessions

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 530 · prototype

```
bool FOnlineSessionSteam::FindSessions(int32 SearchingPlayerNum,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0557.md#sym-556308)

<a id="sym-556414"></a>

## FOnlineSessionSteam::FindSessions

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 531 · prototype

```
bool FOnlineSessionSteam::FindSessions(const FUniqueNetId & SearchingPlayerId,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0557.md#sym-556309)

<a id="sym-556415"></a>

## FOnlineSessionSteam::FindSessionById

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 532 · prototype

```
bool FOnlineSessionSteam::FindSessionById(const FUniqueNetId & SearchingUserId,const FUniqueNetId & SessionId,const FUniqueNetId & FriendId,const FOnSingleSessionResultCompleteDelegate & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556310)

<a id="sym-556416"></a>

## FOnlineSessionSteam::CancelFindSessions

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 533 · prototype

```
bool FOnlineSessionSteam::CancelFindSessions()
```

[Разбор связанной реализации](symbols-0557.md#sym-556313)

<a id="sym-556417"></a>

## FOnlineSessionSteam::PingSearchResults

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 534 · prototype

```
bool FOnlineSessionSteam::PingSearchResults(const FOnlineSessionSearchResult & SearchResult)
```

[Разбор связанной реализации](symbols-0557.md#sym-556322)

<a id="sym-556418"></a>

## FOnlineSessionSteam::JoinSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 535 · prototype

```
bool FOnlineSessionSteam::JoinSession(int32 PlayerNum,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

[Разбор связанной реализации](symbols-0557.md#sym-556314)

<a id="sym-556419"></a>

## FOnlineSessionSteam::JoinSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 536 · prototype

```
bool FOnlineSessionSteam::JoinSession(const FUniqueNetId & PlayerId,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

[Разбор связанной реализации](symbols-0557.md#sym-556315)

<a id="sym-556420"></a>

## FOnlineSessionSteam::FindFriendSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 537 · prototype

```
bool FOnlineSessionSteam::FindFriendSession(int32 LocalUserNum,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0557.md#sym-556319)

<a id="sym-556421"></a>

## FOnlineSessionSteam::FindFriendSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 538 · prototype

```
bool FOnlineSessionSteam::FindFriendSession(const FUniqueNetId & LocalUserId,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0557.md#sym-556320)

<a id="sym-556422"></a>

## FOnlineSessionSteam::FindFriendSession

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 539 · prototype

```
bool FOnlineSessionSteam::FindFriendSession(const FUniqueNetId & LocalUserId,const TArray<FUniqueNetIdRef> & FriendList)
```

[Разбор связанной реализации](symbols-0557.md#sym-556321)

<a id="sym-556423"></a>

## FOnlineSessionSteam::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 540 · prototype

```
bool FOnlineSessionSteam::SendSessionInviteToFriend(int32 LocalUserNum,FName SessionName,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0557.md#sym-556324)

<a id="sym-556424"></a>

## FOnlineSessionSteam::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 541 · prototype

```
bool FOnlineSessionSteam::SendSessionInviteToFriend(const FUniqueNetId & LocalUserId,FName SessionName,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0557.md#sym-556325)

<a id="sym-556425"></a>

## FOnlineSessionSteam::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 542 · prototype

```
bool FOnlineSessionSteam::SendSessionInviteToFriends(int32 LocalUserNum,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

[Разбор связанной реализации](symbols-0557.md#sym-556326)

<a id="sym-556426"></a>

## FOnlineSessionSteam::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 543 · prototype

```
bool FOnlineSessionSteam::SendSessionInviteToFriends(const FUniqueNetId & LocalUserId,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

[Разбор связанной реализации](symbols-0557.md#sym-556327)

<a id="sym-556427"></a>

## FOnlineSessionSteam::GetResolvedConnectString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 544 · prototype

```
bool FOnlineSessionSteam::GetResolvedConnectString(FName SessionName,FString & ConnectInfo,FName PortType)
```

[Разбор связанной реализации](symbols-0557.md#sym-556330)

<a id="sym-556428"></a>

## FOnlineSessionSteam::GetResolvedConnectString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 545 · prototype

```
bool FOnlineSessionSteam::GetResolvedConnectString(const FOnlineSessionSearchResult & SearchResult,FName PortType,FString & ConnectInfo)
```

[Разбор связанной реализации](symbols-0557.md#sym-556331)

<a id="sym-556429"></a>

## FOnlineSessionSteam::GetSessionSettings

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 546 · prototype

```
FOnlineSessionSettings * FOnlineSessionSteam::GetSessionSettings(FName SessionName)
```

[Разбор связанной реализации](symbols-0557.md#sym-556334)

<a id="sym-556430"></a>

## FOnlineSessionSteam::RegisterPlayer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 547 · prototype

```
bool FOnlineSessionSteam::RegisterPlayer(FName SessionName,const FUniqueNetId & PlayerId,bool bWasInvited)
```

[Разбор связанной реализации](symbols-0557.md#sym-556337)

<a id="sym-556431"></a>

## FOnlineSessionSteam::RegisterPlayers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 548 · prototype

```
bool FOnlineSessionSteam::RegisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players,bool bWasInvited=false)
```

[Разбор связанной реализации](symbols-0557.md#sym-556338)

<a id="sym-556432"></a>

## FOnlineSessionSteam::UnregisterPlayer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 549 · prototype

```
bool FOnlineSessionSteam::UnregisterPlayer(FName SessionName,const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0557.md#sym-556340)

<a id="sym-556433"></a>

## FOnlineSessionSteam::UnregisterPlayers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 550 · prototype

```
bool FOnlineSessionSteam::UnregisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players)
```

[Разбор связанной реализации](symbols-0557.md#sym-556341)

<a id="sym-556434"></a>

## FOnlineSessionSteam::RegisterLocalPlayer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 551 · prototype

```
void FOnlineSessionSteam::RegisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnRegisterLocalPlayerCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556355)

<a id="sym-556435"></a>

## FOnlineSessionSteam::UnregisterLocalPlayer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 552 · prototype

```
void FOnlineSessionSteam::UnregisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnUnregisterLocalPlayerCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556356)

<a id="sym-556436"></a>

## FOnlineSessionSteam::GetNumSessions

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 553 · prototype

```
int32 FOnlineSessionSteam::GetNumSessions()
```

[Разбор связанной реализации](symbols-0557.md#sym-556353)

<a id="sym-556437"></a>

## FOnlineSessionSteam::DumpSessionState

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSessionInterfaceSteam.h, строка 554 · prototype

```
void FOnlineSessionSteam::DumpSessionState()
```

[Разбор связанной реализации](symbols-0557.md#sym-556354)

<a id="sym-556438"></a>

## FOnlineAsyncTaskSteamReadSharedFile::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.cpp, строка 6 · function

```
FString FOnlineAsyncTaskSteamReadSharedFile::ToString() const
```

AST · строки 6–9

```
8 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamReadSharedFile bWasSuccessful: %d Handle: %s"), WasSuccessful(), *SharedHandle.ToDebugString())
```

<a id="sym-556439"></a>

## FOnlineAsyncTaskSteamReadSharedFile::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.cpp, строка 11 · function

```
void FOnlineAsyncTaskSteamReadSharedFile::Tick()
```

AST · строки 11–62

```
13 Объявляет — ISteamUtils* SteamUtilsPtr = SteamUtils();
14 Вызывает check(SteamUtilsPtr)
16 Если (!bInit)
18   Если (SteamRemoteStorage() && SharedHandle.IsValid())
20     Если (SteamUser()->BLoggedOn())
23       Записывает в CallbackHandle значение SteamRemoteStorage()->UGCDownload(*(UGCHandle_t*)SharedHandle.GetBytes(), 0)
26     Иначе
28       Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("Steam user not logged in."))
31   Иначе
33     Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("Steam remote storage API disabled."))
36   Записывает в bInit значение true
39 Если (CallbackHandle != k_uAPICallInvalid)
41   Объявляет — bool bFailedCall = false;
44   Записывает в bIsComplete значение SteamUtilsPtr->IsAPICallCompleted(CallbackHandle, &bFailedCall) ? true : false
45   Если (bIsComplete)
47     Объявляет — bool bFailedResult;
49     Объявляет — bool bSuccessCallResult = SteamUtilsPtr->GetAPICallResult(CallbackHandle, &CallbackResults, sizeof(CallbackResults), CallbackResults.k_iCallback, &bFailedResult);
50     Записывает в bWasSuccessful значение (bSuccessCallResult ? true : false) && (!bFailedCall ? true : false) && (!bFailedResult ? true : false) && ((CallbackResults.m_eResult == k_EResultOK) ? true : false)
56 Иначе
59   Записывает в bIsComplete значение true
60   Записывает в bWasSuccessful значение false
```

<a id="sym-556440"></a>

## FOnlineAsyncTaskSteamReadSharedFile::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.cpp, строка 64 · function

```
void FOnlineAsyncTaskSteamReadSharedFile::Finalize()
```

AST · строки 64–103

```
66 Вызывает FOnlineAsyncTaskSteam::Finalize()
68 Объявляет — FOnlineSharedCloudSteamPtr SharedCloud = StaticCastSharedPtr<FOnlineSharedCloudSteam>(Subsystem->GetSharedCloudInterface());
69 Объявляет — FCloudFileSteam* SharedFile = SharedCloud->GetSharedCloudFile(SharedHandle);
70 Если (SharedFile)
72   Если (bWasSuccessful)
75     Если (FSharedContentHandleSteam(CallbackResults.m_hFile) == SharedHandle && CallbackResults.m_nSizeInBytes > 0 && CallbackResults.m_nSizeInBytes <= k_unMaxCloudFileChunkSize)
77       Вызывает SharedFile->Data.Empty(CallbackResults.m_nSizeInBytes)
78       Вызывает SharedFile->Data.AddUninitialized(CallbackResults.m_nSizeInBytes)
80       Объявляет — uint32 FileOffset = 0;
82       Если (SteamRemoteStorage()->UGCRead(CallbackResults.m_hFile, SharedFile->Data.GetData(), SharedFile->Data.Num(), FileOffset, k_EUGCRead_ContinueReadingUntilFinished) != CallbackResults.m_nSizeInBytes)
85         Вызывает SharedFile->Data.Empty()
86         Записывает в bWasSuccessful значение false
89     Иначе
92       Записывает в bWasSuccessful значение false
96   Записывает в SharedFile->AsyncState значение bWasSuccessful ? EOnlineAsyncTaskState::Done : EOnlineAsyncTaskState::Failed
98 Иначе
101   Записывает в bWasSuccessful значение false
```

<a id="sym-556441"></a>

## FOnlineAsyncTaskSteamReadSharedFile::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.cpp, строка 105 · function

```
void FOnlineAsyncTaskSteamReadSharedFile::TriggerDelegates()
```

AST · строки 105–111

```
107 Вызывает FOnlineAsyncTaskSteam::TriggerDelegates()
109 Объявляет — IOnlineSharedCloudPtr SharedCloudInterface = Subsystem->GetSharedCloudInterface();
110 Вызывает SharedCloudInterface->TriggerOnReadSharedFileCompleteDelegates(bWasSuccessful, SharedHandle)
```

<a id="sym-556442"></a>

## FOnlineAsyncTaskSteamWriteSharedFile::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.cpp, строка 113 · function

```
FString FOnlineAsyncTaskSteamWriteSharedFile::ToString() const
```

AST · строки 113–117

```
115 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamWriteSharedFile bWasSuccessful:%d UserId:%s FileName:%s Handle:%s"), WasSuccessful(), *UserId->ToDebugString(), *FileName, *FSharedContentHandleSteam(CallbackResults.m_hFile).ToDebugString())
```

<a id="sym-556443"></a>

## FOnlineAsyncTaskSteamWriteSharedFile::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.cpp, строка 119 · function

```
void FOnlineAsyncTaskSteamWriteSharedFile::Tick()
```

AST · строки 119–158

```
121 Объявляет — ISteamUtils* SteamUtilsPtr = SteamUtils();
122 Вызывает check(SteamUtilsPtr)
124 Если (!bInit)
126   Если (WriteUserFile(*UserId, FileName, Contents))
129     Записывает в CallbackHandle значение SteamRemoteStorage()->FileShare(TCHAR_TO_UTF8(*FileName))
132   Записывает в bInit значение true
135 Если (CallbackHandle != k_uAPICallInvalid)
137   Объявляет — bool bFailedCall = false;
140   Записывает в bIsComplete значение SteamUtilsPtr->IsAPICallCompleted(CallbackHandle, &bFailedCall) ? true : false
141   Если (bIsComplete)
143     Объявляет — bool bFailedResult;
145     Объявляет — bool bSuccessCallResult = SteamUtilsPtr->GetAPICallResult(CallbackHandle, &CallbackResults, sizeof(CallbackResults), CallbackResults.k_iCallback, &bFailedResult);
146     Записывает в bWasSuccessful значение (bSuccessCallResult ? true : false) && (!bFailedCall ? true : false) && (!bFailedResult ? true : false) && ((CallbackResults.m_eResult == k_EResultOK) ? true : false)
152 Иначе
155   Записывает в bIsComplete значение true
156   Записывает в bWasSuccessful значение false
```

<a id="sym-556444"></a>

## FOnlineAsyncTaskSteamWriteSharedFile::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.cpp, строка 160 · function

```
void FOnlineAsyncTaskSteamWriteSharedFile::Finalize()
```

AST · строки 160–181

```
162 Вызывает FOnlineAsyncTaskSteam::Finalize()
164 Если (bWasSuccessful)
167   Объявляет — FOnlineSharedCloudSteamPtr SharedCloud = StaticCastSharedPtr<FOnlineSharedCloudSteam>(Subsystem->GetSharedCloudInterface());
168   Объявляет — FSharedContentHandleSteam SharedHandle(CallbackResults.m_hFile);
171   Объявляет — FCloudFileSteam* SharedFile = SharedCloud->GetSharedCloudFile(SharedHandle);
172   Если (SharedFile)
174     Записывает в SharedFile->Data значение Contents
175     Записывает в SharedFile->AsyncState значение EOnlineAsyncTaskState::Done
180 Вызывает Contents.Empty()
```

<a id="sym-556445"></a>

## FOnlineAsyncTaskSteamWriteSharedFile::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.cpp, строка 183 · function

```
void FOnlineAsyncTaskSteamWriteSharedFile::TriggerDelegates()
```

AST · строки 183–193

```
185 Вызывает FOnlineAsyncTaskSteam::TriggerDelegates()
187 Объявляет — IOnlineSharedCloudPtr SharedCloudInterface = Subsystem->GetSharedCloudInterface();
189 Объявляет — UGCHandle_t NewHandle = bWasSuccessful ? CallbackResults.m_hFile : k_UGCHandleInvalid;
190 Объявляет — TSharedRef<FSharedContentHandle> SharedHandle = MakeShareable(new FSharedContentHandleSteam(NewHandle));
192 Вызывает SharedCloudInterface->TriggerOnWriteSharedFileCompleteDelegates(bWasSuccessful, *UserId, FileName, SharedHandle)
```

<a id="sym-556446"></a>

## FOnlineSharedCloudSteam::GetSharedCloudFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.cpp, строка 195 · function

```
FCloudFileSteam * FOnlineSharedCloudSteam::GetSharedCloudFile(const FSharedContentHandle & SharedHandle)
```

AST · строки 195–210

```
197 Цикл — for (int32 FileIdx=0; FileIdx < SharedFileCache.Num(); FileIdx++)
199   Объявляет — FCloudFileSteam* SharedFile = SharedFileCache[FileIdx];
200   Если (SharedFile->SharedHandle == *(FSharedContentHandleSteam*)&SharedHandle)
202     Возвращает SharedFile
207 Объявляет — FCloudFileSteam* NewItem = new FCloudFileSteam(*(FSharedContentHandleSteam*)&SharedHandle);
208 Объявляет — int32 FileIdx = SharedFileCache.Add(NewItem);
209 Возвращает SharedFileCache[FileIdx]
```

<a id="sym-556447"></a>

## FOnlineSharedCloudSteam::GetSharedFileContents

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.cpp, строка 212 · function

```
bool FOnlineSharedCloudSteam::GetSharedFileContents(const FSharedContentHandle & SharedHandle,TArray<uint8> & FileContents)
```

AST · строки 212–226

```
214 Объявляет — FCloudFileSteam* SharedFile = GetSharedCloudFile(SharedHandle);
215 Если (SharedFile && SharedFile->AsyncState == EOnlineAsyncTaskState::Done && SharedFile->Data.Num() > 0)
217   Записывает в FileContents значение SharedFile->Data
218   Возвращает true
220 Иначе
222   Вызывает FileContents.Empty()
225 Возвращает false
```

<a id="sym-556448"></a>

## FOnlineSharedCloudSteam::ClearSharedFiles

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.cpp, строка 228 · function

```
bool FOnlineSharedCloudSteam::ClearSharedFiles()
```

AST · строки 228–248

```
230 Цикл — for (int32 FileIdx=0; FileIdx < SharedFileCache.Num(); FileIdx++)
232   Объявляет — const FCloudFileSteam* SharedFile = SharedFileCache[FileIdx];
234   Если (SharedFile->AsyncState == EOnlineAsyncTaskState::InProgress)
236     Возвращает false
240 Цикл — for (int32 FileIdx=0; FileIdx < SharedFileCache.Num(); FileIdx++)
242   Объявляет — FCloudFileSteam* SharedFile = SharedFileCache[FileIdx];
243   Операция — delete SharedFile
246 Вызывает SharedFileCache.Empty()
247 Возвращает true
```

<a id="sym-556449"></a>

## FOnlineSharedCloudSteam::ClearSharedFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.cpp, строка 250 · function

```
bool FOnlineSharedCloudSteam::ClearSharedFile(const FSharedContentHandle & SharedHandle)
```

AST · строки 250–269

```
252 Цикл — for (int32 FileIdx=0; FileIdx < SharedFileCache.Num(); FileIdx++)
254   Объявляет — const FCloudFileSteam* SharedFile = SharedFileCache[FileIdx];
255   Если (SharedFile->SharedHandle == *(FSharedContentHandleSteam*)&SharedHandle)
258     Если (SharedFile->AsyncState != EOnlineAsyncTaskState::InProgress)
260       Вызывает SharedFileCache.RemoveAtSwap(FileIdx)
261       Операция — delete SharedFile
262       Возвращает true
264     Выходит из ближайшего цикла или switch — break;
268 Возвращает false
```

<a id="sym-556450"></a>

## FOnlineSharedCloudSteam::ReadSharedFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.cpp, строка 271 · function

```
bool FOnlineSharedCloudSteam::ReadSharedFile(const FSharedContentHandle & SharedHandle)
```

AST · строки 271–285

```
273 Объявляет — bool bSuccess = false;
276 Объявляет — FCloudFileSteam* SharedFile = GetSharedCloudFile(SharedHandle);
277 Если (SharedFile)
279   Записывает в SharedFile->AsyncState значение EOnlineAsyncTaskState::InProgress
280   Вызывает SteamSubsystem->QueueAsyncTask(new FOnlineAsyncTaskSteamReadSharedFile(SteamSubsystem, *(FSharedContentHandleSteam*)&SharedHandle))
281   Записывает в bSuccess значение true
284 Возвращает bSuccess
```

<a id="sym-556451"></a>

## FOnlineSharedCloudSteam::WriteSharedFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.cpp, строка 287 · function

```
bool FOnlineSharedCloudSteam::WriteSharedFile(const FUniqueNetId & UserId,const FString & FileName,TArray<uint8> & FileContents)
```

AST · строки 287–291

```
289 Вызывает SteamSubsystem->QueueAsyncTask(new FOnlineAsyncTaskSteamWriteSharedFile(SteamSubsystem, FUniqueNetIdSteam::Cast(UserId), FileName, FileContents))
290 Возвращает true
```

<a id="sym-556452"></a>

## FOnlineSharedCloudSteam::GetDummySharedHandlesForTest

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.cpp, строка 293 · function

```
void FOnlineSharedCloudSteam::GetDummySharedHandlesForTest(TArray<TSharedRef<FSharedContentHandle>> & OutHandles)
```

AST · строки 293–310

```
295 Вызывает OutHandles.Add(MakeShareable(new FSharedContentHandleSteam(594715184766135714)))
296 Вызывает OutHandles.Add(MakeShareable(new FSharedContentHandleSteam(594715184766136144)))
297 Вызывает OutHandles.Add(MakeShareable(new FSharedContentHandleSteam(594715184766136543)))
298 Вызывает OutHandles.Add(MakeShareable(new FSharedContentHandleSteam(594715184766137039)))
299 Вызывает OutHandles.Add(MakeShareable(new FSharedContentHandleSteam(594715184766137499)))
300 Вызывает OutHandles.Add(MakeShareable(new FSharedContentHandleSteam(594715184766137928)))
301 Вызывает OutHandles.Add(MakeShareable(new FSharedContentHandleSteam(594715184766138377)))
302 Вызывает OutHandles.Add(MakeShareable(new FSharedContentHandleSteam(594715184766138784)))
303 Вызывает OutHandles.Add(MakeShareable(new FSharedContentHandleSteam(594715184766139217)))
304 Вызывает OutHandles.Add(MakeShareable(new FSharedContentHandleSteam(594715184766139630)))
305 Вызывает OutHandles.Add(MakeShareable(new FSharedContentHandleSteam(594715184766140275)))
306 Вызывает OutHandles.Add(MakeShareable(new FSharedContentHandleSteam(594715184766140713)))
307 Вызывает OutHandles.Add(MakeShareable(new FSharedContentHandleSteam(594715184766141131)))
308 Вызывает OutHandles.Add(MakeShareable(new FSharedContentHandleSteam(594715184766141899)))
309 Вызывает OutHandles.Add(MakeShareable(new FSharedContentHandleSteam(594715184766142348)))
```

<a id="sym-556453"></a>

## FOnlineAsyncTaskSteamReadSharedFile::FOnlineAsyncTaskSteamReadSharedFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.h, строка 21 · function

```
FOnlineAsyncTaskSteamReadSharedFile::FOnlineAsyncTaskSteamReadSharedFile()
```

AST · строки 21–25

```
21 Инициализирует — : bInit(false), SharedHandle(k_UGCHandleInvalid)
24 Пустое тело функции.
```

<a id="sym-556454"></a>

## FOnlineAsyncTaskSteamReadSharedFile::FOnlineAsyncTaskSteamReadSharedFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.h, строка 34 · function

```
FOnlineAsyncTaskSteamReadSharedFile::FOnlineAsyncTaskSteamReadSharedFile(class FOnlineSubsystemSteam * InSubsystem,const FSharedContentHandleSteam & InSharedHandle)
```

AST · строки 34–39

```
34 Инициализирует — : FOnlineAsyncTaskSteam(InSubsystem, k_uAPICallInvalid), bInit(false), SharedHandle(InSharedHandle)
38 Пустое тело функции.
```

<a id="sym-556455"></a>

## FOnlineAsyncTaskSteamReadSharedFile::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.h, строка 44 · prototype

```
FString FOnlineAsyncTaskSteamReadSharedFile::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556438)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-556456"></a>

## FOnlineAsyncTaskSteamReadSharedFile::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.h, строка 50 · prototype

```
void FOnlineAsyncTaskSteamReadSharedFile::Tick()
```

[Разбор связанной реализации](symbols-0557.md#sym-556439)

Комментарий исходника

```
Give the async task time to do its work
Can only be called on the async task manager thread
```

<a id="sym-556457"></a>

## FOnlineAsyncTaskSteamReadSharedFile::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.h, строка 56 · prototype

```
void FOnlineAsyncTaskSteamReadSharedFile::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556440)

Комментарий исходника

```
Give the async task a chance to marshal its data back to the game thread
Can only be called on the game thread by the async task manager
```

<a id="sym-556458"></a>

## FOnlineAsyncTaskSteamReadSharedFile::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.h, строка 61 · prototype

```
void FOnlineAsyncTaskSteamReadSharedFile::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556441)

Комментарий исходника

```
Async task is given a chance to trigger it's delegates
```

<a id="sym-556459"></a>

## FOnlineAsyncTaskSteamWriteSharedFile::FOnlineAsyncTaskSteamWriteSharedFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.h, строка 75 · prototype

```
FOnlineAsyncTaskSteamWriteSharedFile::FOnlineAsyncTaskSteamWriteSharedFile()
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-556460"></a>

## FOnlineAsyncTaskSteamWriteSharedFile::FOnlineAsyncTaskSteamWriteSharedFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.h, строка 84 · function

```
FOnlineAsyncTaskSteamWriteSharedFile::FOnlineAsyncTaskSteamWriteSharedFile(class FOnlineSubsystemSteam * InSubsystem,const FUniqueNetIdSteam & InUserId,const FString & InFileName,const TArray<uint8> & InContents)
```

AST · строки 84–88

```
84 Инициализирует — : FOnlineAsyncTaskSteamWriteUserFile(InSubsystem, InUserId, InFileName, InContents), bInit(false)
87 Пустое тело функции.
```

<a id="sym-556461"></a>

## FOnlineAsyncTaskSteamWriteSharedFile::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.h, строка 93 · prototype

```
FString FOnlineAsyncTaskSteamWriteSharedFile::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556442)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-556462"></a>

## FOnlineAsyncTaskSteamWriteSharedFile::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.h, строка 99 · prototype

```
void FOnlineAsyncTaskSteamWriteSharedFile::Tick()
```

[Разбор связанной реализации](symbols-0557.md#sym-556443)

Комментарий исходника

```
Give the async task time to do its work
Can only be called on the async task manager thread
```

<a id="sym-556463"></a>

## FOnlineAsyncTaskSteamWriteSharedFile::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.h, строка 104 · prototype

```
void FOnlineAsyncTaskSteamWriteSharedFile::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556444)

Комментарий исходника

```
Write out the state of the request
```

<a id="sym-556464"></a>

## FOnlineAsyncTaskSteamWriteSharedFile::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.h, строка 109 · prototype

```
void FOnlineAsyncTaskSteamWriteSharedFile::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556445)

Комментарий исходника

```
Async task is given a chance to trigger it's delegates
```

<a id="sym-556465"></a>

## FOnlineSharedCloudSteam::FOnlineSharedCloudSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.h, строка 124 · function

```
FOnlineSharedCloudSteam::FOnlineSharedCloudSteam()
```

AST · строки 124–127

```
124 Инициализирует — : SteamSubsystem(NULL)
126 Пустое тело функции.
```

<a id="sym-556466"></a>

## FOnlineSharedCloudSteam::GetSharedCloudFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.h, строка 144 · prototype

```
struct:FCloudFileSteam * FOnlineSharedCloudSteam::GetSharedCloudFile(const FSharedContentHandle & SharedHandle)
```

[Разбор связанной реализации](symbols-0557.md#sym-556446)

Комментарий исходника

```
**INTERNAL**
Get the file entry related to a shared download

@param SharedHandle the handle to search for
@return the struct with the metadata about the requested shared data, will always return a valid struct, creating one if necessary
```

<a id="sym-556467"></a>

## FOnlineSharedCloudSteam::~FOnlineSharedCloudSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.h, строка 148 · function

```
FOnlineSharedCloudSteam::~FOnlineSharedCloudSteam()
```

Передаёт управление ClearSharedFiles без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает ClearSharedFiles()
```

<a id="sym-556468"></a>

## FOnlineSharedCloudSteam::GetSharedFileContents

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.h, строка 154 · prototype

```
bool FOnlineSharedCloudSteam::GetSharedFileContents(const FSharedContentHandle & SharedHandle,TArray<uint8> & FileContents)
```

[Разбор связанной реализации](symbols-0557.md#sym-556447)

Комментарий исходника

```
IOnlineSharedCloud
```

<a id="sym-556469"></a>

## FOnlineSharedCloudSteam::ClearSharedFiles

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.h, строка 155 · prototype

```
bool FOnlineSharedCloudSteam::ClearSharedFiles()
```

[Разбор связанной реализации](symbols-0557.md#sym-556448)

<a id="sym-556470"></a>

## FOnlineSharedCloudSteam::ClearSharedFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.h, строка 156 · prototype

```
bool FOnlineSharedCloudSteam::ClearSharedFile(const FSharedContentHandle & SharedHandle)
```

[Разбор связанной реализации](symbols-0557.md#sym-556449)

<a id="sym-556471"></a>

## FOnlineSharedCloudSteam::ReadSharedFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.h, строка 157 · prototype

```
bool FOnlineSharedCloudSteam::ReadSharedFile(const FSharedContentHandle & SharedHandle)
```

[Разбор связанной реализации](symbols-0557.md#sym-556450)

<a id="sym-556472"></a>

## FOnlineSharedCloudSteam::WriteSharedFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.h, строка 158 · prototype

```
bool FOnlineSharedCloudSteam::WriteSharedFile(const FUniqueNetId & UserId,const FString & Filename,TArray<uint8> & FileContents)
```

[Разбор связанной реализации](symbols-0557.md#sym-556451)

<a id="sym-556473"></a>

## FOnlineSharedCloudSteam::GetDummySharedHandlesForTest

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSharedCloudInterfaceSteam.h, строка 159 · prototype

```
void FOnlineSharedCloudSteam::GetDummySharedHandlesForTest(TArray<TSharedRef<FSharedContentHandle>> & OutHandles)
```

[Разбор связанной реализации](symbols-0557.md#sym-556452)

<a id="sym-556474"></a>

## FOnlineStoreSteam::FOnlineStoreSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineStoreInterfaceSteam.cpp, строка 5 · function

```
FOnlineStoreSteam::FOnlineStoreSteam(FOnlineSubsystemSteam * InSteamSubsystem)
```

AST · строки 5–9

```
6 Инициализирует — : SteamSubsystem(InSteamSubsystem)
8 Записывает в SteamPurchaseInt значение StaticCastSharedRef<FOnlinePurchaseSteam>(InSteamSubsystem->GetPurchaseInterface().ToSharedRef())
```

<a id="sym-556475"></a>

## FOnlineStoreSteam::~FOnlineStoreSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineStoreInterfaceSteam.cpp, строка 11 · function

```
FOnlineStoreSteam::~FOnlineStoreSteam()
```

AST · строки 11–14

```
12 Пустое тело функции.
```

<a id="sym-556476"></a>

## FOnlineStoreSteam::QueryCategories

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineStoreInterfaceSteam.cpp, строка 16 · function

```
void FOnlineStoreSteam::QueryCategories(const FUniqueNetId & UserId,const FOnQueryOnlineStoreCategoriesComplete & Delegate)
```

AST · строки 16–21

```
18 Вызывает SteamSubsystem->ExecuteNextTick([Delegate]() { Delegate.ExecuteIfBound(true, TEXT("")); })
```

<a id="sym-556477"></a>

## FOnlineStoreSteam::QueryCategories::__anonff13607f0102

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineStoreInterfaceSteam.cpp, строка 18 · function

```
FOnlineStoreSteam::QueryCategories::__anonff13607f0102()
```

Лямбда AST · строки 18–20

```
18 Захват лямбды — [Delegate]
19 Вызывает Delegate.ExecuteIfBound(true, TEXT(""))
```

<a id="sym-556478"></a>

## FOnlineStoreSteam::GetCategories

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineStoreInterfaceSteam.cpp, строка 23 · function

```
void FOnlineStoreSteam::GetCategories(TArray<FOnlineStoreCategory> & OutCategories) const
```

Возвращает результат SteamPurchaseInt->GetStoreCategories с аргументами OutCategories. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает SteamPurchaseInt->GetStoreCategories(OutCategories)
```

<a id="sym-556479"></a>

## FOnlineStoreSteam::QueryOffersByFilter

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineStoreInterfaceSteam.cpp, строка 28 · function

```
void FOnlineStoreSteam::QueryOffersByFilter(const FUniqueNetId & UserId,const FOnlineStoreFilter & Filter,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

AST · строки 28–34

```
30 Вызывает SteamSubsystem->ExecuteNextTick([Delegate]() { TArray<FUniqueOfferId> OfferIds; Delegate.ExecuteIfBound(true, OfferIds, TEXT("")); })
```

<a id="sym-556480"></a>

## FOnlineStoreSteam::QueryOffersByFilter::__anonff13607f0202

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineStoreInterfaceSteam.cpp, строка 30 · function

```
FOnlineStoreSteam::QueryOffersByFilter::__anonff13607f0202()
```

Лямбда AST · строки 30–33

```
30 Захват лямбды — [Delegate]
31 Объявляет — TArray<FUniqueOfferId> OfferIds;
32 Вызывает Delegate.ExecuteIfBound(true, OfferIds, TEXT(""))
```

<a id="sym-556481"></a>

## FOnlineStoreSteam::QueryOffersById

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineStoreInterfaceSteam.cpp, строка 36 · function

```
void FOnlineStoreSteam::QueryOffersById(const FUniqueNetId & UserId,const TArray<FUniqueOfferId> & OfferIds,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

AST · строки 36–42

```
38 Вызывает SteamSubsystem->ExecuteNextTick([Delegate]() { TArray<FUniqueOfferId> OfferIds; Delegate.ExecuteIfBound(true, OfferIds, TEXT("")); })
```

<a id="sym-556482"></a>

## FOnlineStoreSteam::QueryOffersById::__anonff13607f0302

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineStoreInterfaceSteam.cpp, строка 38 · function

```
FOnlineStoreSteam::QueryOffersById::__anonff13607f0302()
```

Лямбда AST · строки 38–41

```
38 Захват лямбды — [Delegate]
39 Объявляет — TArray<FUniqueOfferId> OfferIds;
40 Вызывает Delegate.ExecuteIfBound(true, OfferIds, TEXT(""))
```

<a id="sym-556483"></a>

## FOnlineStoreSteam::GetOffers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineStoreInterfaceSteam.cpp, строка 44 · function

```
void FOnlineStoreSteam::GetOffers(TArray<FOnlineStoreOfferRef> & OutOffers) const
```

Возвращает результат SteamPurchaseInt->GetStoreOffers с аргументами OutOffers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает SteamPurchaseInt->GetStoreOffers(OutOffers)
```

<a id="sym-556484"></a>

## FOnlineStoreSteam::GetOffer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineStoreInterfaceSteam.cpp, строка 49 · function

```
TSharedPtr<FOnlineStoreOffer> FOnlineStoreSteam::GetOffer(const FUniqueOfferId & OfferId) const
```

Возвращает результат SteamPurchaseInt->GetStoreOffer с аргументами OfferId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает SteamPurchaseInt->GetStoreOffer(OfferId)
```

<a id="sym-556485"></a>

## FOnlineStoreSteam::FOnlineStoreSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineStoreInterfaceSteam.h, строка 21 · prototype

```
FOnlineStoreSteam::FOnlineStoreSteam(FOnlineSubsystemSteam * InSteamSubsystem)
```

[Разбор связанной реализации](symbols-0557.md#sym-556474)

<a id="sym-556486"></a>

## FOnlineStoreSteam::~FOnlineStoreSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineStoreInterfaceSteam.h, строка 22 · prototype

```
FOnlineStoreSteam::~FOnlineStoreSteam()
```

[Разбор связанной реализации](symbols-0557.md#sym-556475)

<a id="sym-556487"></a>

## FOnlineStoreSteam::QueryCategories

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineStoreInterfaceSteam.h, строка 25 · prototype

```
void FOnlineStoreSteam::QueryCategories(const FUniqueNetId & UserId,const FOnQueryOnlineStoreCategoriesComplete & Delegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556476)

<a id="sym-556488"></a>

## FOnlineStoreSteam::GetCategories

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineStoreInterfaceSteam.h, строка 26 · prototype

```
void FOnlineStoreSteam::GetCategories(TArray<FOnlineStoreCategory> & OutCategories) const
```

[Разбор связанной реализации](symbols-0557.md#sym-556478)

<a id="sym-556489"></a>

## FOnlineStoreSteam::QueryOffersByFilter

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineStoreInterfaceSteam.h, строка 27 · prototype

```
void FOnlineStoreSteam::QueryOffersByFilter(const FUniqueNetId & UserId,const FOnlineStoreFilter & Filter,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556479)

<a id="sym-556490"></a>

## FOnlineStoreSteam::QueryOffersById

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineStoreInterfaceSteam.h, строка 28 · prototype

```
void FOnlineStoreSteam::QueryOffersById(const FUniqueNetId & UserId,const TArray<FUniqueOfferId> & OfferIds,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556481)

<a id="sym-556491"></a>

## FOnlineStoreSteam::GetOffers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineStoreInterfaceSteam.h, строка 29 · prototype

```
void FOnlineStoreSteam::GetOffers(TArray<FOnlineStoreOfferRef> & OutOffers) const
```

[Разбор связанной реализации](symbols-0557.md#sym-556483)

<a id="sym-556492"></a>

## FOnlineStoreSteam::GetOffer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineStoreInterfaceSteam.h, строка 30 · prototype

```
TSharedPtr<FOnlineStoreOffer> FOnlineStoreSteam::GetOffer(const FUniqueOfferId & OfferId) const
```

[Разбор связанной реализации](symbols-0557.md#sym-556484)

<a id="sym-556493"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemModuleSteam.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FOnlineSubsystemSteamModule,OnlineSubsystemSteam)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-556494"></a>

## FOnlineFactorySteam::DestroySubsystem

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemModuleSteam.cpp, строка 24 · function

```
void FOnlineFactorySteam::DestroySubsystem()
```

AST · строки 24–31

```
26 Если (SteamSingleton.IsValid())
28   Вызывает SteamSingleton->Shutdown()
29   Записывает в SteamSingleton значение nullptr
```

<a id="sym-556495"></a>

## FOnlineFactorySteam::FOnlineFactorySteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemModuleSteam.cpp, строка 35 · function

```
FOnlineFactorySteam::FOnlineFactorySteam()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-556496"></a>

## FOnlineFactorySteam::~FOnlineFactorySteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemModuleSteam.cpp, строка 36 · function

```
FOnlineFactorySteam::~FOnlineFactorySteam()
```

Передаёт управление DestroySubsystem без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает DestroySubsystem()
```

<a id="sym-556497"></a>

## FOnlineFactorySteam::CreateSubsystem

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemModuleSteam.cpp, строка 41 · function

```
IOnlineSubsystemPtr FOnlineFactorySteam::CreateSubsystem(FName InstanceName)
```

AST · строки 41–65

```
43 Если (!SteamSingleton.IsValid())
45   Записывает в SteamSingleton значение MakeShared<FOnlineSubsystemSteam, ESPMode::ThreadSafe>(InstanceName)
46   Если (SteamSingleton->IsEnabled())
48     Если (!SteamSingleton->Init())
50       Вызывает UE_LOG_ONLINE(Warning, TEXT("Steam API failed to initialize!"))
51       Вызывает DestroySubsystem()
54   Иначе
56     Вызывает UE_CLOG_ONLINE(IsRunningDedicatedServer() || IsRunningGame(), Warning, TEXT("Steam API disabled!"))
57     Вызывает DestroySubsystem()
60   Возвращает SteamSingleton
63 Вызывает UE_LOG_ONLINE(Warning, TEXT("Can't create more than one instance of Steam online subsystem!"))
64 Возвращает nullptr
```

<a id="sym-556498"></a>

## FOnlineSubsystemSteamModule::StartupModule

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemModuleSteam.cpp, строка 71 · function

```
void FOnlineSubsystemSteamModule::StartupModule()
```

AST · строки 71–94

```
73 Если (FParse::Param(FCommandLine::Get(), TEXT("nosteam")))
75   Вызывает UE_LOG_ONLINE(Warning, TEXT("Steam subsystem has been disabled by command line (-nosteam)"))
76   Завершает вызов без значения
79 Объявляет — FSteamSharedModule& SharedModule = FSteamSharedModule::Get();
82 Если (SharedModule.AreSteamDllsLoaded())
85   Записывает в SteamFactory значение new FOnlineFactorySteam()
87   Объявляет — FOnlineSubsystemModule& OSS = FModuleManager::GetModuleChecked<FOnlineSubsystemModule>("OnlineSubsystem");
88   Вызывает OSS.RegisterPlatformService(STEAM_SUBSYSTEM, SteamFactory)
90 Иначе
92   Вызывает UE_LOG_ONLINE(Warning, TEXT("Steam SDK %s libraries not present at %s or failed to load!"), STEAM_SDK_VER, *SharedModule.GetSteamModulePath())
```

<a id="sym-556499"></a>

## FOnlineSubsystemSteamModule::ShutdownModule

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemModuleSteam.cpp, строка 96 · function

```
void FOnlineSubsystemSteamModule::ShutdownModule()
```

AST · строки 96–103

```
98 Объявляет — FOnlineSubsystemModule& OSS = FModuleManager::GetModuleChecked<FOnlineSubsystemModule>("OnlineSubsystem");
99 Вызывает OSS.UnregisterPlatformService(STEAM_SUBSYSTEM)
101 Операция — delete SteamFactory
102 Записывает в SteamFactory значение nullptr
```

<a id="sym-556500"></a>

## SteamworksWarningMessageHook

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 64 · prototype

```
void __cdecl SteamworksWarningMessageHook(int Severity,const char * Message)
```

[Разбор связанной реализации](symbols-0557.md#sym-556502)

<a id="sym-556501"></a>

## SteamworksWarningMessageHookNoOp

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 65 · prototype

```
void __cdecl SteamworksWarningMessageHookNoOp(int Severity,const char * Message)
```

[Разбор связанной реализации](symbols-0557.md#sym-556503)

<a id="sym-556502"></a>

## SteamworksWarningMessageHook

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 73 · function

```
void __cdecl SteamworksWarningMessageHook(int Severity,const char * Message)
```

AST · строки 73–83

```
75 Объявляет — const TCHAR *MessageType;
76 Выбор ветви — switch (Severity)
78   Ветка 0
78     Записывает в MessageType значение TEXT("message")
78     Выходит из ближайшего цикла или switch — break;
79   Ветка 1
79     Записывает в MessageType значение TEXT("warning")
79     Выходит из ближайшего цикла или switch — break;
80   Ветка default
80     Записывает в MessageType значение TEXT("notification")
80     Выходит из ближайшего цикла или switch — break;
82 Вызывает UE_LOG_ONLINE(Warning, TEXT("Steamworks SDK %s: %s"), MessageType, UTF8_TO_TCHAR(Message))
```

<a id="sym-556503"></a>

## SteamworksWarningMessageHookNoOp

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 90 · function

```
void __cdecl SteamworksWarningMessageHookNoOp(int Severity,const char * Message)
```

AST · строки 90–93

```
91 Пустое тело функции.
```

<a id="sym-556504"></a>

## GetRelaunchSettings

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 103 · function

```
bool GetRelaunchSettings(bool & RequireRelaunch,int32 & RelaunchAppId)
```

AST · строки 103–126

```
105 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_SHIPPING_WITH_EDITOR
107   Если (!GConfig->GetInt(TEXT("OnlineSubsystemSteam"), TEXT("SteamDevAppId"), RelaunchAppId, GEngineIni))
109     Вызывает UE_LOG_ONLINE(Warning, TEXT("Missing SteamDevAppId key in OnlineSubsystemSteam of DefaultEngine.ini"))
110     Возвращает false
114   Если (!GConfig->GetBool(TEXT("OnlineSubsystemSteam"), TEXT("bRelaunchInSteam"), RequireRelaunch, GEngineIni))
116     Вызывает UE_LOG_ONLINE(Warning, TEXT("Missing bRelaunchInSteam key in OnlineSubsystemSteam of DefaultEngine.ini"))
119   Ветка препроцессора — #else
121     Записывает в RequireRelaunch значение true
122     Записывает в RelaunchAppId значение UE_PROJECT_STEAMSHIPPINGID
125 Возвращает true
```

<a id="sym-556505"></a>

## FOnlineSubsystemSteam::GetAuthInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 128 · function

```
FOnlineAuthSteamPtr FOnlineSubsystemSteam::GetAuthInterface() const
```

AST · строки 128–131

```
130 Возвращает AuthInterface
```

<a id="sym-556506"></a>

## FOnlineSubsystemSteam::GetAuthInterfaceUtils

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 133 · function

```
FOnlineAuthSteamUtilsPtr FOnlineSubsystemSteam::GetAuthInterfaceUtils() const
```

AST · строки 133–136

```
135 Возвращает AuthInterfaceUtils
```

<a id="sym-556507"></a>

## FOnlineSubsystemSteam::GetPingInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 138 · function

```
FOnlinePingSteamPtr FOnlineSubsystemSteam::GetPingInterface() const
```

AST · строки 138–141

```
140 Возвращает PingInterface
```

<a id="sym-556508"></a>

## FOnlineSubsystemSteam::SetPingInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 142 · function

```
void FOnlineSubsystemSteam::SetPingInterface(FOnlinePingSteamPtr InPingInterface)
```

Выполняет присваивание PingInterface из InPingInterface. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–145

```
144 Записывает в PingInterface значение InPingInterface
```

<a id="sym-556509"></a>

## FOnlineSubsystemSteam::GetEncryptedAppTicketInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 147 · function

```
FOnlineEncryptedAppTicketSteamPtr FOnlineSubsystemSteam::GetEncryptedAppTicketInterface() const
```

AST · строки 147–150

```
149 Возвращает EncryptedAppTicketInterface
```

<a id="sym-556510"></a>

## FOnlineSubsystemSteam::GetSessionInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 152 · function

```
IOnlineSessionPtr FOnlineSubsystemSteam::GetSessionInterface() const
```

AST · строки 152–155

```
154 Возвращает SessionInterface
```

<a id="sym-556511"></a>

## FOnlineSubsystemSteam::GetFriendsInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 157 · function

```
IOnlineFriendsPtr FOnlineSubsystemSteam::GetFriendsInterface() const
```

AST · строки 157–160

```
159 Возвращает FriendInterface
```

<a id="sym-556512"></a>

## FOnlineSubsystemSteam::GetGroupsInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 162 · function

```
IOnlineGroupsPtr FOnlineSubsystemSteam::GetGroupsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 162–165

```
164 Возвращает nullptr
```

<a id="sym-556513"></a>

## FOnlineSubsystemSteam::GetPartyInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 167 · function

```
IOnlinePartyPtr FOnlineSubsystemSteam::GetPartyInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 167–170

```
169 Возвращает nullptr
```

<a id="sym-556514"></a>

## FOnlineSubsystemSteam::GetSharedCloudInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 172 · function

```
IOnlineSharedCloudPtr FOnlineSubsystemSteam::GetSharedCloudInterface() const
```

AST · строки 172–175

```
174 Возвращает SharedCloudInterface
```

<a id="sym-556515"></a>

## FOnlineSubsystemSteam::GetUserCloudInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 177 · function

```
IOnlineUserCloudPtr FOnlineSubsystemSteam::GetUserCloudInterface() const
```

AST · строки 177–180

```
179 Возвращает UserCloudInterface
```

<a id="sym-556516"></a>

## FOnlineSubsystemSteam::GetLeaderboardsInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 182 · function

```
IOnlineLeaderboardsPtr FOnlineSubsystemSteam::GetLeaderboardsInterface() const
```

AST · строки 182–185

```
184 Возвращает LeaderboardsInterface
```

<a id="sym-556517"></a>

## FOnlineSubsystemSteam::GetVoiceInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 187 · function

```
IOnlineVoicePtr FOnlineSubsystemSteam::GetVoiceInterface() const
```

AST · строки 187–202

```
189 Ветка препроцессора — #if WITH_ENGINE
190   Если (VoiceInterface.IsValid() && !bVoiceInterfaceInitialized)
192     Если (!VoiceInterface->Init())
194       Записывает в VoiceInterface значение nullptr
197     Записывает в bVoiceInterfaceInitialized значение true
201 Возвращает VoiceInterface
```

<a id="sym-556518"></a>

## FOnlineSubsystemSteam::GetExternalUIInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 204 · function

```
IOnlineExternalUIPtr FOnlineSubsystemSteam::GetExternalUIInterface() const
```

AST · строки 204–207

```
206 Возвращает ExternalUIInterface
```

<a id="sym-556519"></a>

## FOnlineSubsystemSteam::GetTimeInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 209 · function

```
IOnlineTimePtr FOnlineSubsystemSteam::GetTimeInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 209–212

```
211 Возвращает nullptr
```

<a id="sym-556520"></a>

## FOnlineSubsystemSteam::GetIdentityInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 214 · function

```
IOnlineIdentityPtr FOnlineSubsystemSteam::GetIdentityInterface() const
```

AST · строки 214–217

```
216 Возвращает IdentityInterface
```

<a id="sym-556521"></a>

## FOnlineSubsystemSteam::GetTitleFileInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 219 · function

```
IOnlineTitleFilePtr FOnlineSubsystemSteam::GetTitleFileInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 219–222

```
221 Возвращает nullptr
```

<a id="sym-556522"></a>

## FOnlineSubsystemSteam::GetEntitlementsInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 224 · function

```
IOnlineEntitlementsPtr FOnlineSubsystemSteam::GetEntitlementsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 224–227

```
226 Возвращает nullptr
```

<a id="sym-556523"></a>

## FOnlineSubsystemSteam::GetEventsInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 229 · function

```
IOnlineEventsPtr FOnlineSubsystemSteam::GetEventsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 229–232

```
231 Возвращает nullptr
```

<a id="sym-556524"></a>

## FOnlineSubsystemSteam::GetAchievementsInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 234 · function

```
IOnlineAchievementsPtr FOnlineSubsystemSteam::GetAchievementsInterface() const
```

AST · строки 234–237

```
236 Возвращает AchievementsInterface
```

<a id="sym-556525"></a>

## FOnlineSubsystemSteam::GetSharingInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 239 · function

```
IOnlineSharingPtr FOnlineSubsystemSteam::GetSharingInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 239–242

```
241 Возвращает nullptr
```

<a id="sym-556526"></a>

## FOnlineSubsystemSteam::GetUserInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 244 · function

```
IOnlineUserPtr FOnlineSubsystemSteam::GetUserInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 244–247

```
246 Возвращает nullptr
```

<a id="sym-556527"></a>

## FOnlineSubsystemSteam::GetMessageInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 249 · function

```
IOnlineMessagePtr FOnlineSubsystemSteam::GetMessageInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 249–252

```
251 Возвращает nullptr
```

<a id="sym-556528"></a>

## FOnlineSubsystemSteam::GetPresenceInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 254 · function

```
IOnlinePresencePtr FOnlineSubsystemSteam::GetPresenceInterface() const
```

AST · строки 254–257

```
256 Возвращает PresenceInterface
```

<a id="sym-556529"></a>

## FOnlineSubsystemSteam::GetPurchaseInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 259 · function

```
IOnlinePurchasePtr FOnlineSubsystemSteam::GetPurchaseInterface() const
```

AST · строки 259–262

```
261 Возвращает PurchaseInterface
```

<a id="sym-556530"></a>

## FOnlineSubsystemSteam::GetStoreV2Interface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 264 · function

```
IOnlineStoreV2Ptr FOnlineSubsystemSteam::GetStoreV2Interface() const
```

AST · строки 264–267

```
266 Возвращает StoreInterface
```

<a id="sym-556531"></a>

## FOnlineSubsystemSteam::GetChatInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 269 · function

```
IOnlineChatPtr FOnlineSubsystemSteam::GetChatInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 269–272

```
271 Возвращает nullptr
```

<a id="sym-556532"></a>

## FOnlineSubsystemSteam::GetStatsInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 274 · function

```
IOnlineStatsPtr FOnlineSubsystemSteam::GetStatsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 274–277

```
276 Возвращает nullptr
```

<a id="sym-556533"></a>

## FOnlineSubsystemSteam::GetTurnBasedInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 279 · function

```
IOnlineTurnBasedPtr FOnlineSubsystemSteam::GetTurnBasedInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 279–282

```
281 Возвращает nullptr
```

<a id="sym-556534"></a>

## FOnlineSubsystemSteam::GetTournamentInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 284 · function

```
IOnlineTournamentPtr FOnlineSubsystemSteam::GetTournamentInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 284–287

```
286 Возвращает nullptr
```

<a id="sym-556535"></a>

## FOnlineSubsystemSteam::QueueAsyncTask

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 289 · function

```
void FOnlineSubsystemSteam::QueueAsyncTask(FOnlineAsyncTask * AsyncTask)
```

AST · строки 289–293

```
291 Вызывает check(OnlineAsyncTaskThreadRunnable)
292 Вызывает OnlineAsyncTaskThreadRunnable->AddToInQueue(AsyncTask)
```

<a id="sym-556536"></a>

## FOnlineSubsystemSteam::QueueAsyncOutgoingItem

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 295 · function

```
void FOnlineSubsystemSteam::QueueAsyncOutgoingItem(FOnlineAsyncItem * AsyncItem)
```

AST · строки 295–299

```
297 Вызывает check(OnlineAsyncTaskThreadRunnable)
298 Вызывает OnlineAsyncTaskThreadRunnable->AddToOutQueue(AsyncItem)
```

<a id="sym-556537"></a>

## FOnlineSubsystemSteam::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 301 · function

```
bool FOnlineSubsystemSteam::Tick(float DeltaTime)
```

AST · строки 301–333

```
303 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSubsystemSteam_Tick)
305 Если (!FOnlineSubsystemImpl::Tick(DeltaTime))
307   Возвращает false
310 Если (OnlineAsyncTaskThreadRunnable)
312   Вызывает OnlineAsyncTaskThreadRunnable->GameTick()
315 Если (SessionInterface.IsValid())
317   Вызывает SessionInterface->Tick(DeltaTime)
320 Ветка препроцессора — #if WITH_ENGINE
321   Если (VoiceInterface.IsValid() && bVoiceInterfaceInitialized)
323     Вызывает VoiceInterface->Tick(DeltaTime)
327 Если (AuthInterface.IsValid())
329   Вызывает AuthInterface->Tick(DeltaTime)
332 Возвращает true
```

<a id="sym-556538"></a>

## FOnlineSubsystemSteam::Init

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 335 · function

```
bool FOnlineSubsystemSteam::Init()
```

AST · строки 335–412

```
337 Объявляет — bool bRelaunchInSteam = false;
338 Объявляет — int RelaunchAppId = 0;
340 Если (!GetRelaunchSettings(bRelaunchInSteam, RelaunchAppId))
342   Вызывает UE_LOG_ONLINE(Warning, TEXT("Could not set up the steam environment! Falling back to another OSS."))
343   Возвращает false
346 Объявляет — const bool bIsServer = IsRunningDedicatedServer();
347 Объявляет — bool bInitServerOnClient = false;
348 Вызывает GConfig->GetBool(TEXT("OnlineSubsystemSteam"), TEXT("bInitServerOnClient"), bInitServerOnClient, GEngineIni)
349 Объявляет — bool bAttemptServerInit = bIsServer || !!OSSConsoleVariables::CVarSteamInitServerOnClient.GetValueOnGameThread() || bInitServerOnClient;
351 Вызывает UE_LOG_ONLINE(Verbose, TEXT("Steam: Starting SteamWorks. Client [%d] Server [%d]"), !bIsServer, bAttemptServerInit)
354 Объявляет — bool bClientInitSuccess = !bIsServer ? InitSteamworksClient(bRelaunchInSteam, RelaunchAppId) : true;
357 Объявляет — bool bServerInitSuccess = bAttemptServerInit ? (InitSteamworksServer()) : true;
359 Если (bClientInitSuccess && bServerInitSuccess)
362   Записывает в OnlineAsyncTaskThreadRunnable значение new FOnlineAsyncTaskManagerSteam(this)
363   Вызывает check(OnlineAsyncTaskThreadRunnable)
364   Записывает в OnlineAsyncTaskThread значение FRunnableThread::Create(OnlineAsyncTaskThreadRunnable, *FString::Printf(TEXT("OnlineAsyncTaskThreadSteam %s"), *InstanceName.ToString()), 128 * 1024, TPri_Normal)
365   Вызывает check(OnlineAsyncTaskThread)
366   Вызывает UE_LOG_ONLINE(Verbose, TEXT("Created thread (ID:%d)."), OnlineAsyncTaskThread->GetThreadID() )
368   Записывает в SessionInterface значение MakeShareable(new FOnlineSessionSteam(this))
369   Вызывает SessionInterface->CheckPendingSessionInvite()
371   Записывает в IdentityInterface значение MakeShareable(new FOnlineIdentitySteam(this))
373   Записывает в PresenceInterface значение MakeShareable(new FOnlinePresenceSteam(this))
375   Записывает в AuthInterfaceUtils значение MakeShareable(new FOnlineAuthUtilsSteam())
376   Записывает в AuthInterface значение MakeShareable(new FOnlineAuthSteam(this, AuthInterfaceUtils))
378   Если (!bIsServer)
380     Записывает в FriendInterface значение MakeShareable(new FOnlineFriendsSteam(this))
381     Записывает в UserCloudInterface значение MakeShareable(new FOnlineUserCloudSteam(this))
382     Записывает в SharedCloudInterface значение MakeShareable(new FOnlineSharedCloudSteam(this))
383     Записывает в LeaderboardsInterface значение MakeShareable(new FOnlineLeaderboardsSteam(this))
384     Ветка препроцессора — #if WITH_ENGINE
385       Записывает в VoiceInterface значение MakeShareable(new FOnlineVoiceSteam(this))
387     Записывает в ExternalUIInterface значение MakeShareable(new FOnlineExternalUISteam(this))
388     Записывает в AchievementsInterface значение MakeShareable(new FOnlineAchievementsSteam(this))
389     Записывает в EncryptedAppTicketInterface значение MakeShareable(new FOnlineEncryptedAppTicketSteam(this))
390     Записывает в PurchaseInterface значение MakeShareable(new FOnlinePurchaseSteam(this))
391     Записывает в StoreInterface значение MakeShareable(new FOnlineStoreSteam(this))
393   Иначе
395     Ветка препроцессора — #if WITH_ENGINE
397       Записывает в VoiceInterface значение MakeShareable(new FOnlineVoiceSteam(this))
401 Иначе
404   Если (bClientInitSuccess)
406     Вызывает UE_LOG_ONLINE(Warning, TEXT("Failed to initialize Steam, this could be due to a Steam server and client running on the same machine. Try running with -NOSTEAM on the cmdline to disable."))
408   Вызывает Shutdown()
411 Возвращает bClientInitSuccess && bServerInitSuccess
```

<a id="sym-556539"></a>

## FOnlineSubsystemSteam::Shutdown

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 414 · function

```
bool FOnlineSubsystemSteam::Shutdown()
```

AST · строки 414–471

```
416 Вызывает UE_LOG_ONLINE(Display, TEXT("OnlineSubsystemSteam::Shutdown()"))
418 Вызывает FOnlineSubsystemImpl::Shutdown()
420 Если (OnlineAsyncTaskThread)
423   Операция — delete OnlineAsyncTaskThread
424   Записывает в OnlineAsyncTaskThread значение nullptr
427 Если (OnlineAsyncTaskThreadRunnable)
429   Операция — delete OnlineAsyncTaskThreadRunnable
430   Записывает в OnlineAsyncTaskThreadRunnable значение nullptr
433 Ветка препроцессора — #if WITH_ENGINE
434   Если (VoiceInterface.IsValid() && bVoiceInterfaceInitialized)
435     Вызывает VoiceInterface->Shutdown()
439 Операция — #define DESTRUCT_INTERFACE(Interface) \ if (Interface.IsValid()) \ { \ ensure(Interface.IsUnique()); \ Interface = nullptr; \ }
447 Вызывает DESTRUCT_INTERFACE(EncryptedAppTicketInterface)
448 Вызывает DESTRUCT_INTERFACE(AchievementsInterface)
449 Вызывает DESTRUCT_INTERFACE(ExternalUIInterface)
450 Вызывает DESTRUCT_INTERFACE(VoiceInterface)
451 Вызывает DESTRUCT_INTERFACE(LeaderboardsInterface)
452 Вызывает DESTRUCT_INTERFACE(SharedCloudInterface)
453 Вызывает DESTRUCT_INTERFACE(UserCloudInterface)
454 Вызывает DESTRUCT_INTERFACE(FriendInterface)
455 Вызывает DESTRUCT_INTERFACE(IdentityInterface)
456 Вызывает DESTRUCT_INTERFACE(AuthInterface)
457 Вызывает DESTRUCT_INTERFACE(AuthInterfaceUtils)
458 Вызывает DESTRUCT_INTERFACE(PingInterface)
459 Вызывает DESTRUCT_INTERFACE(SessionInterface)
460 Вызывает DESTRUCT_INTERFACE(PresenceInterface)
461 Вызывает DESTRUCT_INTERFACE(StoreInterface)
462 Вызывает DESTRUCT_INTERFACE(PurchaseInterface)
464 Операция — #undef DESTRUCT_INTERFACE
466 Вызывает ClearUserCloudFiles()
468 Вызывает ShutdownSteamworks()
470 Возвращает true
```

<a id="sym-556540"></a>

## FOnlineSubsystemSteam::IsEnabled

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 473 · function

```
bool FOnlineSubsystemSteam::IsEnabled() const
```

AST · строки 473–501

```
475 Если (bSteamworksClientInitialized || bSteamworksGameServerInitialized)
477   Возвращает true
481 Объявляет — bool bEnableSteam = FOnlineSubsystemImpl::IsEnabled();
482 Если (bEnableSteam)
484   Ветка препроцессора — #if UE_EDITOR
485     Если (bEnableSteam)
487       Записывает в bEnableSteam значение IsRunningDedicatedServer() || IsRunningGame()
491   Ветка препроцессора — #if !UE_BUILD_SHIPPING
493     Если (!!OSSConsoleVariables::CVarSteamUnitTest.GetValueOnGameThread())
495       Записывает в bEnableSteam значение true
500 Возвращает bEnableSteam
```

<a id="sym-556541"></a>

## FOnlineSubsystemSteam::InitSteamworksClient

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 503 · function

```
bool FOnlineSubsystemSteam::InitSteamworksClient(bool bRelaunchInSteam,int32 SteamAppId)
```

AST · строки 503–585

```
505 Записывает в bSteamworksClientInitialized значение false
508 Если (bRelaunchInSteam && SteamAppId != 0 && SteamAPI_RestartAppIfNecessary(SteamAppId))
510   Если (FPlatformProperties::IsGameOnly() || FPlatformProperties::IsServerOnly())
512     Вызывает UE_LOG_ONLINE(Log, TEXT("Game restarting within Steam client, exiting"))
513     Вызывает FPlatformMisc::RequestExit(false)
516   Возвращает bSteamworksClientInitialized
519 Иначе
521   Записывает в SteamAPIClientHandle значение FSteamSharedModule::Get().ObtainSteamClientInstanceHandle()
523   Записывает в bSteamworksClientInitialized значение (SteamAPIClientHandle.IsValid() ? true : false)
526   Операция — #define GET_STEAMWORKS_INTERFACE(Interface) \ if (Interface() == nullptr) \ { \ UE_LOG_ONLINE(Warning, TEXT("Steamworks: %s() failed!"), TEXT(#Interface)); \ bSteamworksClientInitialized = false; \ } \
534   Вызывает GET_STEAMWORKS_INTERFACE(SteamUtils)
536   Вызывает GET_STEAMWORKS_INTERFACE(SteamUser)
538   Вызывает GET_STEAMWORKS_INTERFACE(SteamFriends)
540   Вызывает GET_STEAMWORKS_INTERFACE(SteamRemoteStorage)
542   Вызывает GET_STEAMWORKS_INTERFACE(SteamUserStats)
544   Вызывает GET_STEAMWORKS_INTERFACE(SteamMatchmakingServers)
546   Вызывает GET_STEAMWORKS_INTERFACE(SteamApps)
548   Вызывает GET_STEAMWORKS_INTERFACE(SteamNetworking)
550   Вызывает GET_STEAMWORKS_INTERFACE(SteamMatchmaking)
552   Операция — #undef GET_STEAMWORKS_INTERFACE
555 Если (bSteamworksClientInitialized)
557   Записывает в GameServerGamePort значение SteamAPIClientHandle->GetGamePort()
559   Объявляет — bool bIsSubscribed = true;
560   Если (FPlatformProperties::IsGameOnly() || FPlatformProperties::IsServerOnly())
562     Записывает в bIsSubscribed значение SteamApps()->BIsSubscribed()
566   Если (bIsSubscribed)
568     Вызывает UE_LOG_ONLINE(Log, TEXT("Steam User is subscribed %i"), bSteamworksClientInitialized)
569     Если (SteamUtils())
571       Записывает в SteamAppID значение SteamUtils()->GetAppID()
572       Вызывает SteamUtils()->SetWarningMessageHook(SteamworksWarningMessageHook)
575   Иначе
577     Вызывает UE_LOG_ONLINE(Error, TEXT("Steam User is NOT subscribed, exiting."))
578     Записывает в bSteamworksClientInitialized значение false
579     Вызывает FPlatformMisc::RequestExit(false)
583 Вызывает UE_LOG_ONLINE(Log, TEXT("[AppId: %d] Client API initialized %i"), GetSteamAppId(), bSteamworksClientInitialized)
584 Возвращает bSteamworksClientInitialized
```

<a id="sym-556542"></a>

## FOnlineSubsystemSteam::InitSteamworksServer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 587 · function

```
bool FOnlineSubsystemSteam::InitSteamworksServer()
```

AST · строки 587–623

```
589 Записывает в SteamAPIServerHandle значение FSteamSharedModule::Get().ObtainSteamServerInstanceHandle()
590 Записывает в bSteamworksGameServerInitialized значение (SteamAPIServerHandle.IsValid())
592 Если (bSteamworksGameServerInitialized)
595   Записывает в GameServerGamePort значение SteamAPIServerHandle->GetGamePort()
596   Записывает в GameServerQueryPort значение SteamAPIServerHandle->GetQueryPort()
599   Операция — #define GET_STEAMWORKS_INTERFACE(Interface) \ if (Interface() == nullptr) \ { \ UE_LOG_ONLINE(Warning, TEXT("Steamworks: %s() failed!"), TEXT(#Interface)); \ bSteamworksGameServerInitialized = false; \ } \
607   Вызывает GET_STEAMWORKS_INTERFACE(SteamGameServer)
608   Вызывает GET_STEAMWORKS_INTERFACE(SteamGameServerStats)
609   Вызывает GET_STEAMWORKS_INTERFACE(SteamGameServerNetworking)
610   Вызывает GET_STEAMWORKS_INTERFACE(SteamGameServerUtils)
612   Операция — #undef GET_STEAMWORKS_INTERFACE
615 Если (SteamGameServerUtils() != nullptr)
617   Записывает в SteamAppID значение SteamGameServerUtils()->GetAppID()
618   Вызывает SteamGameServerUtils()->SetWarningMessageHook(SteamworksWarningMessageHook)
621 Вызывает UE_LOG_ONLINE(Log, TEXT("[AppId: %d] Game Server API initialized %i"), GetSteamAppId(), bSteamworksGameServerInitialized)
622 Возвращает bSteamworksGameServerInitialized
```

<a id="sym-556543"></a>

## FOnlineSubsystemSteam::ShutdownSteamworks

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 625 · function

```
void FOnlineSubsystemSteam::ShutdownSteamworks()
```

AST · строки 625–643

```
627 Если (bSteamworksGameServerInitialized)
629   Вызывает SteamAPIServerHandle.Reset()
630   Если (SessionInterface.IsValid())
632     Записывает в SessionInterface->GameServerSteamId значение nullptr
633     Записывает в SessionInterface->bSteamworksGameServerConnected значение false
635   Записывает в bSteamworksGameServerInitialized значение false
638 Если (bSteamworksClientInitialized)
640   Вызывает SteamAPIClientHandle.Reset()
641   Записывает в bSteamworksClientInitialized значение false
```

<a id="sym-556544"></a>

## FOnlineSubsystemSteam::IsLocalPlayer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 645 · function

```
bool FOnlineSubsystemSteam::IsLocalPlayer(const FUniqueNetId & UniqueId) const
```

AST · строки 645–649

```
647 Объявляет — ISteamUser* SteamUserPtr = SteamUser();
648 Возвращает SteamUserPtr && SteamUserPtr->GetSteamID() == (const FUniqueNetIdSteam&)UniqueId
```

<a id="sym-556545"></a>

## FOnlineSubsystemSteam::GetInternalLeaderboardsInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 651 · function

```
FOnlineLeaderboardsSteam * FOnlineSubsystemSteam::GetInternalLeaderboardsInterface()
```

Возвращает результат LeaderboardsInterface.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 651–654

```
653 Возвращает LeaderboardsInterface.Get()
```

<a id="sym-556546"></a>

## FOnlineSubsystemSteam::GetUserCloudEntry

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 656 · function

```
FSteamUserCloudData * FOnlineSubsystemSteam::GetUserCloudEntry(const FUniqueNetId & UserId)
```

AST · строки 656–673

```
658 Объявляет — FScopeLock ScopeLock(&UserCloudDataLock);
659 Цикл — for (int32 UserIdx = 0; UserIdx < UserCloudData.Num(); UserIdx++)
661   Объявляет — FSteamUserCloudData* UserMetadata = UserCloudData[UserIdx];
662   Если (*UserMetadata->UserId == UserId)
664     Возвращает UserMetadata
669 Объявляет — const FUniqueNetIdSteam& SteamUserId = FUniqueNetIdSteam::Cast(UserId);
670 Объявляет — FSteamUserCloudData* NewItem = new FSteamUserCloudData(SteamUserId);
671 Объявляет — int32 UserIdx = UserCloudData.Add(NewItem);
672 Возвращает UserCloudData[UserIdx]
```

<a id="sym-556547"></a>

## FOnlineSubsystemSteam::ClearUserCloudMetadata

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 675 · function

```
bool FOnlineSubsystemSteam::ClearUserCloudMetadata(const FUniqueNetId & UserId,const FString & FileName)
```

AST · строки 675–689

```
677 Если (FileName.Len() > 0)
679   Объявляет — FScopeLock ScopeLock(&UserCloudDataLock);
681   Объявляет — FSteamUserCloudData* UserCloud = GetUserCloudEntry(UserId);
682   Если (UserCloud)
684     Вызывает UserCloud->ClearMetadata(FileName)
688 Возвращает true
```

<a id="sym-556548"></a>

## FOnlineSubsystemSteam::ClearUserCloudFiles

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 691 · function

```
void FOnlineSubsystemSteam::ClearUserCloudFiles()
```

AST · строки 691–701

```
693 Объявляет — FScopeLock ScopeLock(&UserCloudDataLock);
694 Цикл — for (int32 UserIdx = 0; UserIdx < UserCloudData.Num(); UserIdx++)
696   Объявляет — FSteamUserCloudData* UserCloud = UserCloudData[UserIdx];
697   Операция — delete UserCloud
700 Вызывает UserCloudData.Empty()
```

<a id="sym-556549"></a>

## DeleteFromEnumerateUserFilesComplete

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 707 · function

```
void DeleteFromEnumerateUserFilesComplete(bool bWasSuccessful,const FUniqueNetId & UserId)
```

AST · строки 707–726

```
709 Объявляет — IOnlineSubsystem* OnlineSub = IOnlineSubsystem::Get();
710 Вызывает check(OnlineSub)
712 Объявляет — IOnlineUserCloudPtr UserCloud = OnlineSub->GetUserCloudInterface();
714 Вызывает UserCloud->ClearOnEnumerateUserFilesCompleteDelegate_Handle(GOnEnumerateUserFilesCompleteDelegateHandle)
715 Вызывает GPerCloudDeleteFromEnumerateUserFilesCompleteDelegateHandles.Remove(UserCloud.Get())
716 Если (bWasSuccessful)
718   Объявляет — TArray<FCloudFileHeader> UserFiles;
719   Вызывает UserCloud->GetUserFileList(UserId, UserFiles)
721   Цикл — for (int32 Idx = 0; Idx < UserFiles.Num(); Idx++)
723     Вызывает UserCloud->DeleteUserFile(UserId, UserFiles[Idx].FileName, true, true)
```

<a id="sym-556550"></a>

## FOnlineSubsystemSteam::Exec

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 728 · function

```
bool FOnlineSubsystemSteam::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 728–764

```
730 Если (FOnlineSubsystemImpl::Exec(InWorld, Cmd, Ar))
732   Возвращает true
735 Объявляет — bool bWasHandled = false;
736 Если (FParse::Command(&Cmd, TEXT("DELETECLOUDFILES")))
738   Объявляет — IOnlineUserCloudPtr UserCloud = GetUserCloudInterface();
740   Объявляет — FUniqueNetIdSteamRef SteamId = FUniqueNetIdSteam::Create(SteamUser()->GetSteamID());
742   Объявляет — FOnEnumerateUserFilesCompleteDelegate Delegate = FOnEnumerateUserFilesCompleteDelegate::CreateStatic(&DeleteFromEnumerateUserFilesComplete);
743   Вызывает GPerCloudDeleteFromEnumerateUserFilesCompleteDelegateHandles.Add(UserCloud.Get(), UserCloud->AddOnEnumerateUserFilesCompleteDelegate_Handle(Delegate))
744   Вызывает UserCloud->EnumerateUserFiles(*SteamId)
745   Записывает в bWasHandled значение true
747 Иначе
747   Если (FParse::Command(&Cmd, TEXT("SYNCLOBBIES")))
749     Если (SessionInterface.IsValid())
751       Вызывает SessionInterface->SyncLobbies()
752       Записывает в bWasHandled значение true
755   Иначе
755     Если (FParse::Command(&Cmd, TEXT("AUTH")))
757       Если (AuthInterface.IsValid())
759         Записывает в bWasHandled значение AuthInterface->Exec(Cmd)
763 Возвращает bWasHandled
```

<a id="sym-556551"></a>

## FOnlineSubsystemSteam::GetAppId

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 766 · function

```
FString FOnlineSubsystemSteam::GetAppId() const
```

AST · строки 766–769

```
768 Возвращает FString::Printf(TEXT("%d"),GetSteamAppId())
```

<a id="sym-556552"></a>

## FOnlineSubsystemSteam::GetOnlineServiceName

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteam.cpp, строка 771 · function

```
FText FOnlineSubsystemSteam::GetOnlineServiceName() const
```

Возвращает результат NSLOCTEXT с аргументами "OnlineSubsystemSteam", "OnlineServiceName", "Steam". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 771–774

```
773 Возвращает NSLOCTEXT("OnlineSubsystemSteam", "OnlineServiceName", "Steam")
```

<a id="sym-556553"></a>

## ESteamSession::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 28 · function

```
const TCHAR * ESteamSession::ToString(ESteamSession::Type SessionType)
```

AST · строки 28–54

```
30 Выбор ветви — switch (SessionType)
32   Ветка None
34     Возвращает TEXT("Session undefined")
36   Ветка LobbySession
38     Возвращает TEXT("Lobby session")
40   Ветка AdvertisedSessionHost
42     Возвращает TEXT("Advertised Session Host")
44   Ветка AdvertisedSessionClient
46     Возвращает TEXT("Advertised Session Client")
48   Ветка LANSession
50     Возвращает TEXT("LAN Session")
53 Возвращает TEXT("")
```

<a id="sym-556554"></a>

## FUniqueNetIdSteam::Create

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 72 · function

```
FUniqueNetIdSteamRef FUniqueNetIdSteam::Create(TArgs &&...Args)
```

AST · строки 72–75

```
74 Возвращает MakeShareable(new FUniqueNetIdSteam(Forward<TArgs>(Args)...))
```

<a id="sym-556555"></a>

## FUniqueNetIdSteam::Cast

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 77 · function

```
const FUniqueNetIdSteam & FUniqueNetIdSteam::Cast(const FUniqueNetId & NetId)
```

Границы Ctags · строки 77–80

```
79 Возвращает *static_cast<const FUniqueNetIdSteam*>(&NetId)
```

<a id="sym-556556"></a>

## FUniqueNetIdSteam::AsShared

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 82 · function

```
FUniqueNetIdSteamRef FUniqueNetIdSteam::AsShared() const
```

AST · строки 82–85

```
84 Возвращает StaticCastSharedRef<const FUniqueNetIdSteam>(FUniqueNetId::AsShared())
```

<a id="sym-556557"></a>

## FUniqueNetIdSteam::GetType

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 87 · function

```
FName FUniqueNetIdSteam::GetType() const
```

AST · строки 87–90

```
89 Возвращает STEAM_SUBSYSTEM
```

<a id="sym-556558"></a>

## FUniqueNetIdSteam::GetBytes

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 98 · function

```
const uint8 * FUniqueNetIdSteam::GetBytes() const
```

AST · строки 98–101

```
100 Возвращает (uint8*)&UniqueNetId
```

<a id="sym-556559"></a>

## FUniqueNetIdSteam::GetSize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 108 · function

```
int32 FUniqueNetIdSteam::GetSize() const
```

Возвращает результат sizeof с аргументами uint64. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает sizeof(uint64)
```

<a id="sym-556560"></a>

## FUniqueNetIdSteam::IsValid

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 118 · function

```
bool FUniqueNetIdSteam::IsValid() const
```

AST · строки 118–121

```
120 Возвращает UniqueNetId != 0 && CSteamID(UniqueNetId).IsValid()
```

<a id="sym-556561"></a>

## FUniqueNetIdSteam::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 128 · function

```
FString FUniqueNetIdSteam::ToString() const
```

AST · строки 128–131

```
130 Возвращает FString::Printf(TEXT("%llu"), UniqueNetId)
```

<a id="sym-556562"></a>

## FUniqueNetIdSteam::ToDebugString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 139 · function

```
FString FUniqueNetIdSteam::ToDebugString() const
```

AST · строки 139–161

```
141 Объявляет — const CSteamID SteamID(UniqueNetId);
143 Объявляет — const FString HexStr = FString::Printf(TEXT("[0x%llX]"), UniqueNetId);
144 Если (SteamID.IsLobby())
146   Возвращает TEXT("Lobby") + OSS_UNIQUEID_REDACT(*this, HexStr)
148 Иначе
148   Если (SteamID.BAnonGameServerAccount())
150     Возвращает TEXT("Server") + OSS_UNIQUEID_REDACT(*this, HexStr)
152   Иначе
152     Если (SteamID.IsValid())
154       Объявляет — const FString NickName(SteamFriends() ? UTF8_TO_TCHAR(SteamFriends()->GetFriendPersonaName(UniqueNetId)) : TEXT("UNKNOWN"));
155       Возвращает FString::Printf(TEXT("%s %s"), *NickName, *OSS_UNIQUEID_REDACT(*this, HexStr))
157     Иначе
159       Возвращает TEXT("INVALID") + OSS_UNIQUEID_REDACT(*this, HexStr)
```

<a id="sym-556563"></a>

## FUniqueNetIdSteam::ToDebugString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 163 · function

```
FString FUniqueNetIdSteam::ToDebugString(CSteamID SteamID)
```

AST · строки 163–167

```
166 Возвращает FUniqueNetIdSteam(SteamID).ToDebugString()
```

<a id="sym-556564"></a>

## FUniqueNetIdSteam::GetTypeHash

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 169 · function

```
uint32 FUniqueNetIdSteam::GetTypeHash() const
```

AST · строки 169–172

```
171 Возвращает ::GetTypeHash(UniqueNetId)
```

<a id="sym-556565"></a>

## FUniqueNetIdSteam::EmptyId

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 175 · function

```
const FUniqueNetIdSteamRef & FUniqueNetIdSteam::EmptyId()
```

Границы Ctags · строки 175–179

```
177 Объявляет — static const FUniqueNetIdSteamRef EmptyId(Create());
178 Возвращает EmptyId
```

<a id="sym-556566"></a>

## FUniqueNetIdSteam::operator CSteamID

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 182 · function

```
FUniqueNetIdSteam::operator CSteamID()
```

Границы Ctags · строки 182–185

```
184 Возвращает UniqueNetId
```

<a id="sym-556567"></a>

## FUniqueNetIdSteam::operator const CSteamID

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 188 · function

```
FUniqueNetIdSteam::operator const CSteamID() const
```

Границы Ctags · строки 188–191

```
190 Возвращает UniqueNetId
```

<a id="sym-556568"></a>

## FUniqueNetIdSteam::operator CSteamID*

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 194 · function

```
FUniqueNetIdSteam::operator CSteamID*()
```

Границы Ctags · строки 194–197

```
196 Возвращает (CSteamID*)&UniqueNetId
```

<a id="sym-556569"></a>

## FUniqueNetIdSteam::operator const CSteamID*

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 200 · function

```
FUniqueNetIdSteam::operator const CSteamID*() const
```

Границы Ctags · строки 200–203

```
202 Возвращает (const CSteamID*)&UniqueNetId
```

<a id="sym-556570"></a>

## FUniqueNetIdSteam::FUniqueNetIdSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 207 · function

```
FUniqueNetIdSteam::FUniqueNetIdSteam()
```

AST · строки 207–210

```
207 Инициализирует — : UniqueNetId(0)
209 Пустое тело функции.
```

<a id="sym-556571"></a>

## FUniqueNetIdSteam::FUniqueNetIdSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 217 · function

```
FUniqueNetIdSteam::FUniqueNetIdSteam(const FUniqueNetIdSteam & Src)
```

AST · строки 217–220

```
217 Инициализирует — : UniqueNetId(Src.UniqueNetId)
219 Пустое тело функции.
```

<a id="sym-556572"></a>

## FUniqueNetIdSteam::FUniqueNetIdSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 227 · function

```
FUniqueNetIdSteam::FUniqueNetIdSteam(uint64 InUniqueNetId)
```

AST · строки 227–230

```
227 Инициализирует — : UniqueNetId(InUniqueNetId)
229 Пустое тело функции.
```

<a id="sym-556573"></a>

## FUniqueNetIdSteam::FUniqueNetIdSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 237 · function

```
FUniqueNetIdSteam::FUniqueNetIdSteam(CSteamID InSteamId)
```

AST · строки 237–240

```
237 Инициализирует — : UniqueNetId(InSteamId.ConvertToUint64())
239 Пустое тело функции.
```

<a id="sym-556574"></a>

## FUniqueNetIdSteam::FUniqueNetIdSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 247 · function

```
FUniqueNetIdSteam::FUniqueNetIdSteam(const FString & Str)
```

AST · строки 247–250

```
247 Инициализирует — : UniqueNetId(FCString::Atoi64(*Str))
249 Пустое тело функции.
```

<a id="sym-556575"></a>

## FUniqueNetIdSteam::FUniqueNetIdSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 257 · function

```
FUniqueNetIdSteam::FUniqueNetIdSteam(const FUniqueNetId & InUniqueNetId)
```

AST · строки 257–260

```
257 Инициализирует — : UniqueNetId(*(uint64*)InUniqueNetId.GetBytes())
259 Пустое тело функции.
```

<a id="sym-556576"></a>

## LexToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 273 · prototype

```
FString LexToString(const FSteamConnectionMethod Method)
```

Комментарий исходника

```
Functionality for converting a connection method type between formats
```

<a id="sym-556577"></a>

## ToConnectionMethod

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 274 · prototype

```
FSteamConnectionMethod ToConnectionMethod(const FString & InString)
```

Реализация для этой записи пока не установлена.

<a id="sym-556578"></a>

## FOnlineSessionInfoSteam::FOnlineSessionInfoSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 284 · prototype

```
FOnlineSessionInfoSteam::FOnlineSessionInfoSteam(const FOnlineSessionInfoSteam & Src)
```

Явное объявление · строки 284–284

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-556579"></a>

## FOnlineSessionInfoSteam::operator =

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 285 · prototype

```
FOnlineSessionInfoSteam & FOnlineSessionInfoSteam::operator =(const FOnlineSessionInfoSteam & Src)
```

Явное объявление · строки 285–285

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-556580"></a>

## FOnlineSessionInfoSteam::FOnlineSessionInfoSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 293 · prototype

```
FOnlineSessionInfoSteam::FOnlineSessionInfoSteam(ESteamSession::Type SessionType,const FUniqueNetIdSteam & InSessionId)
```

[Разбор связанной реализации](symbols-0557.md#sym-556277)

Комментарий исходника

```
Constructor for sessions that represent a Steam lobby or an advertised server session
```

<a id="sym-556581"></a>

## FOnlineSessionInfoSteam::Init

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 298 · prototype

```
void FOnlineSessionInfoSteam::Init()
```

[Разбор связанной реализации](symbols-0557.md#sym-556278)

Комментарий исходника

```
Initialize a Steam session info with the address of this machine
```

<a id="sym-556582"></a>

## FOnlineSessionInfoSteam::InitLAN

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 303 · prototype

```
void FOnlineSessionInfoSteam::InitLAN()
```

[Разбор связанной реализации](symbols-0557.md#sym-556279)

Комментарий исходника

```
Initialize a Steam session info with the address of this machine
```

<a id="sym-556583"></a>

## FOnlineSessionInfoSteam::~FOnlineSessionInfoSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 318 · function

```
FOnlineSessionInfoSteam::~FOnlineSessionInfoSteam()
```

AST · строки 318–318

```
318 Пустое тело функции.
```

<a id="sym-556584"></a>

## FOnlineSessionInfoSteam::operator ==

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 323 · function

```
bool FOnlineSessionInfoSteam::operator ==(const FOnlineSessionInfoSteam & Other) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 323–326

```
325 Возвращает false
```

<a id="sym-556585"></a>

## FOnlineSessionInfoSteam::GetBytes

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 328 · function

```
const uint8 * FOnlineSessionInfoSteam::GetBytes() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 328–331

```
330 Возвращает nullptr
```

<a id="sym-556586"></a>

## FOnlineSessionInfoSteam::GetSize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 333 · function

```
int32 FOnlineSessionInfoSteam::GetSize() const
```

AST · строки 333–341

```
335 Возвращает sizeof(uint64) + sizeof(ESteamSession::Type) + sizeof(TSharedPtr<class FInternetAddr>) + sizeof(TSharedPtr<class FInternetAddr>) + sizeof(FUniqueNetIdSteam) + sizeof(FSteamConnectionMethod)
```

<a id="sym-556587"></a>

## FOnlineSessionInfoSteam::IsValid

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 343 · function

```
bool FOnlineSessionInfoSteam::IsValid() const
```

AST · строки 343–357

```
345 Выбор ветви — switch (SessionType)
347   Ветка ESteamSession::LobbySession
348     Возвращает SteamP2PAddr.IsValid() && SteamP2PAddr->IsValid() && SessionId->IsValid()
349   Ветка ESteamSession::AdvertisedSessionHost
350   Ветка ESteamSession::AdvertisedSessionClient
351     Возвращает ((SteamP2PAddr.IsValid() && SteamP2PAddr->IsValid()) || (HostAddr.IsValid() && HostAddr->IsValid())) && SessionId->IsValid()
352   Ветка ESteamSession::LANSession
353   Ветка default
355     Возвращает HostAddr.IsValid() && HostAddr->IsValid()
```

<a id="sym-556588"></a>

## FOnlineSessionInfoSteam::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 359 · function

```
FString FOnlineSessionInfoSteam::ToString() const
```

Возвращает результат SessionId->ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает SessionId->ToString()
```

<a id="sym-556589"></a>

## FOnlineSessionInfoSteam::ToDebugString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 364 · function

```
FString FOnlineSessionInfoSteam::ToDebugString() const
```

AST · строки 364–370

```
366 Возвращает FString::Printf(TEXT("HostIP: %s SteamP2P: %s Type: %s SessionId: %s"), HostAddr.IsValid() ? *HostAddr->ToString(true) : TEXT("INVALID"), SteamP2PAddr.IsValid() ? *SteamP2PAddr->ToString(true) : TEXT("INVALID"), ESteamSession::ToString(SessionType), *SessionId->ToDebugString())
```

<a id="sym-556590"></a>

## FOnlineSessionInfoSteam::GetSessionId

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 372 · function

```
const FUniqueNetId & FOnlineSessionInfoSteam::GetSessionId() const
```

Границы Ctags · строки 372–375

```
374 Возвращает *SessionId
```

<a id="sym-556591"></a>

## FSharedContentHandleSteam::FSharedContentHandleSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 389 · prototype

```
FSharedContentHandleSteam::FSharedContentHandleSteam()
```

Явное объявление · строки 389–389

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-556592"></a>

## FSharedContentHandleSteam::FSharedContentHandleSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 398 · function

```
FSharedContentHandleSteam::FSharedContentHandleSteam(UGCHandle_t InSharedContentHandle)
```

AST · строки 398–401

```
398 Инициализирует — : SharedContentHandle(InSharedContentHandle)
400 Пустое тело функции.
```

<a id="sym-556593"></a>

## FSharedContentHandleSteam::operator ==

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 406 · function

```
bool FSharedContentHandleSteam::operator ==(const FSharedContentHandleSteam & Other) const
```

AST · строки 406–409

```
408 Возвращает (SharedContentHandle == Other.SharedContentHandle)
```

<a id="sym-556594"></a>

## FSharedContentHandleSteam::GetBytes

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 417 · function

```
const uint8 * FSharedContentHandleSteam::GetBytes() const
```

AST · строки 417–420

```
419 Возвращает (uint8*)&SharedContentHandle
```

<a id="sym-556595"></a>

## FSharedContentHandleSteam::GetSize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 427 · function

```
int32 FSharedContentHandleSteam::GetSize() const
```

Возвращает результат sizeof с аргументами UGCHandle_t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает sizeof(UGCHandle_t)
```

<a id="sym-556596"></a>

## FSharedContentHandleSteam::IsValid

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 437 · function

```
bool FSharedContentHandleSteam::IsValid() const
```

Результат определяет оператор != для левого операнда SharedContentHandle и правого операнда k_UGCHandleInvalid.

AST · строки 437–440

```
439 Возвращает SharedContentHandle != k_UGCHandleInvalid
```

<a id="sym-556597"></a>

## FSharedContentHandleSteam::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 447 · function

```
FString FSharedContentHandleSteam::ToString() const
```

AST · строки 447–450

```
449 Возвращает FString::Printf(TEXT("%lld"), SharedContentHandle)
```

<a id="sym-556598"></a>

## FSharedContentHandleSteam::ToDebugString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 458 · function

```
FString FSharedContentHandleSteam::ToDebugString() const
```

AST · строки 458–461

```
460 Возвращает FString::Printf(TEXT("0x%llX"), SharedContentHandle)
```

<a id="sym-556599"></a>

## FCloudFileSteam::FCloudFileSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 471 · function

```
FCloudFileSteam::FCloudFileSteam()
```

AST · строки 471–474

```
471 Инициализирует — : SharedHandle(k_UGCHandleInvalid)
473 Пустое тело функции.
```

<a id="sym-556600"></a>

## FCloudFileSteam::FCloudFileSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 476 · function

```
FCloudFileSteam::FCloudFileSteam(const FSharedContentHandleSteam & InSharedHandle)
```

AST · строки 476–479

```
476 Инициализирует — : SharedHandle(InSharedHandle)
478 Пустое тело функции.
```

<a id="sym-556601"></a>

## FCloudFileSteam::~FCloudFileSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 481 · function

```
FCloudFileSteam::~FCloudFileSteam()
```

AST · строки 481–481

```
481 Пустое тело функции.
```

<a id="sym-556602"></a>

## FSteamUserCloudData::FSteamUserCloudData

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 503 · function

```
FSteamUserCloudData::FSteamUserCloudData(const FUniqueNetIdSteam & InUserId)
```

AST · строки 503–506

```
503 Инициализирует — : UserId(InUserId.AsShared())
505 Пустое тело функции.
```

<a id="sym-556603"></a>

## FSteamUserCloudData::~FSteamUserCloudData

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 508 · function

```
FSteamUserCloudData::~FSteamUserCloudData()
```

AST · строки 508–512

```
510 Вызывает ClearMetadata()
511 Вызывает ClearFiles()
```

<a id="sym-556604"></a>

## FSteamUserCloudData::ClearFiles

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 519 · function

```
bool FSteamUserCloudData::ClearFiles()
```

AST · строки 519–530

```
522 Цикл — for (int32 FileIdx = 0; FileIdx < CloudFileData.Num(); FileIdx++)
524   Вызывает CloudFileData[FileIdx].Data.Empty()
528 Вызывает CloudFileData.Empty()
529 Возвращает true
```

<a id="sym-556605"></a>

## FSteamUserCloudData::ClearFileData

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 538 · function

```
bool FSteamUserCloudData::ClearFileData(const FString & FileName)
```

AST · строки 538–563

```
540 Объявляет — int32 FoundIndex = INDEX_NONE;
541 Цикл — for (int32 FileIdx = 0; FileIdx < CloudFileData.Num(); FileIdx++)
543   Объявляет — FCloudFile* UserFileData = &CloudFileData[FileIdx];
544   Если (UserFileData->FileName == FileName)
547     Если (UserFileData->AsyncState == EOnlineAsyncTaskState::InProgress)
549       Возвращает false
552     Вызывает UserFileData->Data.Empty()
553     Записывает в FoundIndex значение FileIdx
554     Выходит из ближайшего цикла или switch — break;
558 Если (FoundIndex != INDEX_NONE)
560   Вызывает CloudFileData.RemoveAtSwap(FoundIndex)
562 Возвращает true
```

<a id="sym-556606"></a>

## FSteamUserCloudData::ClearMetadata

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 569 · function

```
void FSteamUserCloudData::ClearMetadata()
```

Передаёт управление CloudMetadata.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 569–572

```
571 Вызывает CloudMetadata.Empty()
```

<a id="sym-556607"></a>

## FSteamUserCloudData::ClearMetadata

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 579 · function

```
void FSteamUserCloudData::ClearMetadata(const FString & FileName)
```

AST · строки 579–597

```
581 Объявляет — int32 FoundIndex = INDEX_NONE;
582 Цикл — for (int32 FileIdx = 0; FileIdx < CloudMetadata.Num(); FileIdx++)
584   Объявляет — FCloudFileHeader* UserFileData = &CloudMetadata[FileIdx];
585   Если (UserFileData && UserFileData->FileName == FileName)
588     Записывает в FoundIndex значение FileIdx
589     Выходит из ближайшего цикла или switch — break;
593 Если (FoundIndex != INDEX_NONE)
595   Вызывает CloudMetadata.RemoveAtSwap(FoundIndex)
```

<a id="sym-556608"></a>

## FSteamUserCloudData::GetFileMetadata

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 607 · function

```
struct:FCloudFileHeader * FSteamUserCloudData::GetFileMetadata(const FString & FileName,bool bCreateIfMissing=false)
```

AST · строки 607–628

```
609 Если (FileName.Len() > 0)
611   Цикл — for (int32 FileIdx = 0; FileIdx < CloudMetadata.Num(); FileIdx++)
613     Объявляет — FCloudFileHeader* UserFileData = &CloudMetadata[FileIdx];
614     Если (UserFileData && UserFileData->FileName == FileName)
617       Возвращает UserFileData
621   Если (bCreateIfMissing)
623     Возвращает &CloudMetadata.Emplace_GetRef(FileName, FileName, 0)
627 Возвращает NULL
```

<a id="sym-556609"></a>

## FSteamUserCloudData::GetFileData

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 637 · function

```
struct:FCloudFile * FSteamUserCloudData::GetFileData(const FString & FileName,bool bCreateIfMissing=false)
```

AST · строки 637–658

```
639 Если (FileName.Len() > 0)
641   Цикл — for (int32 FileIdx = 0; FileIdx < CloudFileData.Num(); FileIdx++)
643     Объявляет — FCloudFile* UserFileData = &CloudFileData[FileIdx];
644     Если (UserFileData && UserFileData->FileName == FileName)
647       Возвращает UserFileData
651   Если (bCreateIfMissing)
653     Возвращает &CloudFileData.Emplace_GetRef(FileName)
657 Возвращает nullptr
```

<a id="sym-556610"></a>

## FLeaderboardMetadataSteam::FLeaderboardMetadataSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 666 · function

```
FLeaderboardMetadataSteam::FLeaderboardMetadataSteam()
```

AST · строки 666–666

```
666 Пустое тело функции.
```

<a id="sym-556611"></a>

## FLeaderboardMetadataSteam::FLeaderboardMetadataSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 683 · function

```
FLeaderboardMetadataSteam::FLeaderboardMetadataSteam(const FString & InLeaderboardName,ELeaderboardSort::Type InSortMethod,ELeaderboardFormat::Type InDisplayFormat)
```

AST · строки 683–691

```
683 Инициализирует — : LeaderboardName(InLeaderboardName), SortMethod(InSortMethod), DisplayFormat(InDisplayFormat), TotalLeaderboardRows(0), LeaderboardHandle(-1), AsyncState(EOnlineAsyncTaskState::NotStarted)
690 Пустое тело функции.
```

<a id="sym-556612"></a>

## FLeaderboardMetadataSteam::FLeaderboardMetadataSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineSubsystemSteamTypes.h, строка 693 · function

```
FLeaderboardMetadataSteam::FLeaderboardMetadataSteam(const FString & InLeaderboardName)
```

AST · строки 693–701

```
693 Инициализирует — : LeaderboardName(InLeaderboardName), SortMethod(ELeaderboardSort::None), DisplayFormat(ELeaderboardFormat::Number), TotalLeaderboardRows(0), LeaderboardHandle(-1), AsyncState(EOnlineAsyncTaskState::NotStarted)
700 Пустое тело функции.
```

<a id="sym-556613"></a>

## FOnlineAsyncTaskSteamEnumerateUserFiles::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 7 · function

```
FString FOnlineAsyncTaskSteamEnumerateUserFiles::ToString() const
```

AST · строки 7–11

```
9 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamEnumerateUserFiles bWasSuccessful:%d UserId:%s"), WasSuccessful(), *UserId->ToDebugString())
```

<a id="sym-556614"></a>

## FOnlineAsyncTaskSteamEnumerateUserFiles::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 13 · function

```
void FOnlineAsyncTaskSteamEnumerateUserFiles::Tick()
```

AST · строки 13–53

```
15 Записывает в bIsComplete значение true
16 Записывает в bWasSuccessful значение false
18 Если (SteamRemoteStorage())
20   Если (SteamUser()->BLoggedOn() && SteamUser()->GetSteamID() == *UserId)
24     Объявляет — FScopeLock ScopeLock(&Subsystem->UserCloudDataLock);
27     Объявляет — FSteamUserCloudData* UserMetadata = Subsystem->GetUserCloudEntry(*UserId);
29     Вызывает UserMetadata->CloudMetadata.Empty()
32     Объявляет — const int32 FileCount = (int32) SteamRemoteStorage()->GetFileCount();
33     Цикл — for (int32 FileIdx = 0; FileIdx < FileCount; FileIdx++)
35       Объявляет — int32 FileSize = 0;
36       Объявляет — const char *FileName = SteamRemoteStorage()->GetFileNameAndSize(FileIdx, &FileSize);
37       Операция — new (UserMetadata->CloudMetadata) FCloudFileHeader(UTF8_TO_TCHAR(FileName), UTF8_TO_TCHAR(FileName), int32(FileSize))
42     Записывает в bWasSuccessful значение true
44   Иначе
46     Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("Can only enumerate cloud files for logged in user."))
49 Иначе
51   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("Steam remote storage API disabled."))
```

<a id="sym-556615"></a>

## FOnlineAsyncTaskSteamEnumerateUserFiles::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 55 · function

```
void FOnlineAsyncTaskSteamEnumerateUserFiles::TriggerDelegates()
```

AST · строки 55–61

```
57 Вызывает FOnlineAsyncTaskSteam::TriggerDelegates()
59 Объявляет — IOnlineUserCloudPtr UserCloudInterface = Subsystem->GetUserCloudInterface();
60 Вызывает UserCloudInterface->TriggerOnEnumerateUserFilesCompleteDelegates(bWasSuccessful, *UserId)
```

<a id="sym-556616"></a>

## FOnlineAsyncTaskSteamReadUserFile::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 63 · function

```
FString FOnlineAsyncTaskSteamReadUserFile::ToString() const
```

AST · строки 63–67

```
65 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamReadUserFile bWasSuccessful:%d UserId:%s FileName:%s"), WasSuccessful(), *UserId->ToDebugString(), *FileName)
```

<a id="sym-556617"></a>

## FOnlineAsyncTaskSteamReadUserFile::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 69 · function

```
void FOnlineAsyncTaskSteamReadUserFile::Tick()
```

AST · строки 69–130

```
72 Записывает в bIsComplete значение true
74 Если (SteamRemoteStorage() && FileName.Len() > 0)
76   Если (SteamUser()->BLoggedOn() && SteamUser()->GetSteamID() == *UserId)
79     Объявляет — const int32 FileSize = SteamRemoteStorage()->GetFileSize(TCHAR_TO_UTF8(*FileName));
80     Если (FileSize >= 0 && FileSize <= k_unMaxCloudFileChunkSize)
82       Объявляет — FScopeLock ScopeLock(&Subsystem->UserCloudDataLock);
84       Объявляет — FSteamUserCloudData* UserCloud = Subsystem->GetUserCloudEntry(*UserId);
85       Если (UserCloud)
87         Объявляет — FCloudFile* UserCloudFile = UserCloud->GetFileData(FileName, true);
88         Вызывает check(UserCloudFile)
91         Вызывает UserCloudFile->Data.Empty(FileSize)
92         Вызывает UserCloudFile->Data.AddUninitialized(FileSize)
93         Если (SteamRemoteStorage()->FileRead(TCHAR_TO_UTF8(*FileName), UserCloudFile->Data.GetData(), FileSize) == FileSize)
95           Записывает в bWasSuccessful значение true
97         Иначе
99           Вызывает UserCloudFile->Data.Empty()
103     Иначе
105       Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("Requested file %s has invalid size %d."), *FileName, FileSize)
108   Иначе
110     Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("Can only read cloud files for logged in user."))
113 Иначе
115   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("Steam remote storage API disabled."))
119 Объявляет — FScopeLock ScopeLock(&Subsystem->UserCloudDataLock);
120 Объявляет — FSteamUserCloudData* UserCloud = Subsystem->GetUserCloudEntry(*UserId);
121 Если (UserCloud)
123   Объявляет — FCloudFile* UserCloudFileData = UserCloud->GetFileData(FileName);
124   Если (UserCloudFileData)
126     Записывает в UserCloudFileData->AsyncState значение bWasSuccessful ? EOnlineAsyncTaskState::Done : EOnlineAsyncTaskState::Failed
```

<a id="sym-556618"></a>

## FOnlineAsyncTaskSteamReadUserFile::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 132 · function

```
void FOnlineAsyncTaskSteamReadUserFile::TriggerDelegates()
```

AST · строки 132–138

```
134 Вызывает FOnlineAsyncTaskSteam::TriggerDelegates()
136 Объявляет — IOnlineUserCloudPtr UserCloudInterface = Subsystem->GetUserCloudInterface();
137 Вызывает UserCloudInterface->TriggerOnReadUserFileCompleteDelegates(bWasSuccessful, *UserId, FileName)
```

<a id="sym-556619"></a>

## FOnlineAsyncTaskSteamWriteUserFile::WriteUserFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 140 · function

```
bool FOnlineAsyncTaskSteamWriteUserFile::WriteUserFile(const FUniqueNetId & InUserId,const FString & InFileToWrite,const TArray<uint8> & InContents)
```

AST · строки 140–208

```
142 Объявляет — bool bSuccess = false;
143 Если (InFileToWrite.Len() > 0 && InContents.Num() > 0)
145   Если (SteamRemoteStorage() && FileName.Len() > 0)
147     Объявляет — CSteamID SteamId(*(uint64*)InUserId.GetBytes());
148     Если (SteamUser()->BLoggedOn() && SteamUser()->GetSteamID() == SteamId)
151       Если (InContents.Num() < k_unMaxCloudFileChunkSize)
153         Если (SteamRemoteStorage()->FileWrite(TCHAR_TO_UTF8(*InFileToWrite), InContents.GetData(), InContents.Num()))
155           Объявляет — FScopeLock ScopeLock(&Subsystem->UserCloudDataLock);
156           Объявляет — FSteamUserCloudData* UserCloud = Subsystem->GetUserCloudEntry(InUserId);
157           Если (UserCloud)
160             Объявляет — FCloudFileHeader* UserCloudFileMetadata = UserCloud->GetFileMetadata(InFileToWrite, true);
161             Вызывает check(UserCloudFileMetadata)
163             Записывает в UserCloudFileMetadata->FileSize значение SteamRemoteStorage()->GetFileSize(TCHAR_TO_UTF8(*InFileToWrite))
164             Записывает в UserCloudFileMetadata->Hash значение FString(TEXT("0"))
167             Объявляет — FCloudFile* UserCloudFileData = UserCloud->GetFileData(InFileToWrite, true);
168             Вызывает check(UserCloudFileData)
170             Записывает в UserCloudFileData->Data значение InContents
171             Записывает в bSuccess значение true
174         Иначе
176           Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("Failed to write file to Steam cloud \"%s\"."), *InFileToWrite)
179       Иначе
181         Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("File too large %d to write to Steam cloud."), InContents.Num())
184     Иначе
186       Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("Can only write cloud files for logged in user."))
189   Иначе
191     Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("Steam remote storage API disabled."))
196 Объявляет — FScopeLock ScopeLock(&Subsystem->UserCloudDataLock);
197 Объявляет — FSteamUserCloudData* UserCloud = Subsystem->GetUserCloudEntry(InUserId);
198 Если (UserCloud)
200   Объявляет — FCloudFile* UserCloudFileData = UserCloud->GetFileData(InFileToWrite, true);
201   Вызывает check(UserCloudFileData)
202   Записывает в UserCloudFileData->AsyncState значение bSuccess ? EOnlineAsyncTaskState::Done : EOnlineAsyncTaskState::Failed
207 Возвращает bSuccess
```

<a id="sym-556620"></a>

## FOnlineAsyncTaskSteamWriteUserFile::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 210 · function

```
FString FOnlineAsyncTaskSteamWriteUserFile::ToString() const
```

AST · строки 210–214

```
212 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamWriteUserFile bWasSuccessful:%d UserId:%s FileName:%s"), WasSuccessful(), *UserId->ToDebugString(), *FileName)
```

<a id="sym-556621"></a>

## FOnlineAsyncTaskSteamWriteUserFile::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 216 · function

```
void FOnlineAsyncTaskSteamWriteUserFile::Tick()
```

AST · строки 216–227

```
219 Записывает в bIsComplete значение true
220 Если (WriteUserFile(*UserId, FileName, Contents))
222   Записывает в bWasSuccessful значение true
226 Вызывает Contents.Empty()
```

<a id="sym-556622"></a>

## FOnlineAsyncTaskSteamWriteUserFile::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 229 · function

```
void FOnlineAsyncTaskSteamWriteUserFile::TriggerDelegates()
```

AST · строки 229–235

```
231 Вызывает FOnlineAsyncTaskSteam::TriggerDelegates()
233 Объявляет — IOnlineUserCloudPtr UserCloudInterface = Subsystem->GetUserCloudInterface();
234 Вызывает UserCloudInterface->TriggerOnWriteUserFileCompleteDelegates(bWasSuccessful, *UserId, FileName)
```

<a id="sym-556623"></a>

## FOnlineUserCloudSteam::~FOnlineUserCloudSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 237 · function

```
FOnlineUserCloudSteam::~FOnlineUserCloudSteam()
```

AST · строки 237–243

```
239 Если (SteamSubsystem)
241   Вызывает SteamSubsystem->ClearUserCloudFiles()
```

<a id="sym-556624"></a>

## FOnlineUserCloudSteam::GetFileContents

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 245 · function

```
bool FOnlineUserCloudSteam::GetFileContents(const FUniqueNetId & UserId,const FString & FileName,TArray<uint8> & FileContents)
```

AST · строки 245–261

```
247 Объявляет — FScopeLock ScopeLock(&SteamSubsystem->UserCloudDataLock);
249 Объявляет — FSteamUserCloudData* UserCloudData = SteamSubsystem->GetUserCloudEntry(UserId);
250 Если (UserCloudData)
252   Объявляет — FCloudFile* SteamCloudFile = UserCloudData->GetFileData(FileName);
253   Если (SteamCloudFile && SteamCloudFile->AsyncState == EOnlineAsyncTaskState::Done && SteamCloudFile->Data.Num() > 0)
255     Записывает в FileContents значение SteamCloudFile->Data
256     Возвращает true
260 Возвращает false
```

<a id="sym-556625"></a>

## FOnlineUserCloudSteam::ClearFiles

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 263 · function

```
bool FOnlineUserCloudSteam::ClearFiles(const FUniqueNetId & UserId)
```

AST · строки 263–274

```
265 Объявляет — FScopeLock ScopeLock(&SteamSubsystem->UserCloudDataLock);
267 Объявляет — FSteamUserCloudData* UserCloudData = SteamSubsystem->GetUserCloudEntry(UserId);
268 Если (UserCloudData)
270   Возвращает UserCloudData->ClearFiles()
273 Возвращает true
```

<a id="sym-556626"></a>

## FOnlineUserCloudSteam::ClearFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 276 · function

```
bool FOnlineUserCloudSteam::ClearFile(const FUniqueNetId & UserId,const FString & FileName)
```

AST · строки 276–287

```
278 Объявляет — FScopeLock ScopeLock(&SteamSubsystem->UserCloudDataLock);
280 Объявляет — FSteamUserCloudData* UserCloudData = SteamSubsystem->GetUserCloudEntry(UserId);
281 Если (UserCloudData)
283   Возвращает UserCloudData->ClearFileData(FileName)
286 Возвращает true
```

<a id="sym-556627"></a>

## FOnlineUserCloudSteam::EnumerateUserFiles

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 289 · function

```
void FOnlineUserCloudSteam::EnumerateUserFiles(const FUniqueNetId & UserId)
```

AST · строки 289–292

```
291 Вызывает SteamSubsystem->QueueAsyncTask(new FOnlineAsyncTaskSteamEnumerateUserFiles(SteamSubsystem, FUniqueNetIdSteam::Cast(UserId)))
```

<a id="sym-556628"></a>

## FOnlineUserCloudSteam::GetUserFileList

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 294 · function

```
void FOnlineUserCloudSteam::GetUserFileList(const FUniqueNetId & UserId,TArray<FCloudFileHeader> & UserFiles)
```

AST · строки 294–299

```
296 Объявляет — FScopeLock ScopeLock(&SteamSubsystem->UserCloudDataLock);
297 Объявляет — FSteamUserCloudData* UserMetadata = SteamSubsystem->GetUserCloudEntry(UserId);
298 Записывает в UserFiles значение UserMetadata->CloudMetadata
```

<a id="sym-556629"></a>

## FOnlineUserCloudSteam::ReadUserFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 301 · function

```
bool FOnlineUserCloudSteam::ReadUserFile(const FUniqueNetId & UserId,const FString & FileName)
```

AST · строки 301–315

```
303 Объявляет — FScopeLock ScopeLock(&SteamSubsystem->UserCloudDataLock);
305 Объявляет — FSteamUserCloudData* UserCloud = SteamSubsystem->GetUserCloudEntry(UserId);
306 Если (UserCloud && FileName.Len() > 0)
308   Объявляет — FCloudFile* UserCloudFile = UserCloud->GetFileData(FileName, true);
309   Записывает в UserCloudFile->AsyncState значение EOnlineAsyncTaskState::InProgress
310   Вызывает SteamSubsystem->QueueAsyncTask(new FOnlineAsyncTaskSteamReadUserFile(SteamSubsystem, FUniqueNetIdSteam::Cast(UserId), FileName))
311   Возвращает true
314 Возвращает false
```

<a id="sym-556630"></a>

## FOnlineUserCloudSteam::WriteUserFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 317 · function

```
bool FOnlineUserCloudSteam::WriteUserFile(const FUniqueNetId & UserId,const FString & FileName,TArray<uint8> & FileContents,bool bCompressBeforeUpload)
```

AST · строки 317–331

```
319 Объявляет — FScopeLock ScopeLock(&SteamSubsystem->UserCloudDataLock);
321 Объявляет — FSteamUserCloudData* UserCloud = SteamSubsystem->GetUserCloudEntry(UserId);
322 Если (UserCloud && FileName.Len() > 0)
324   Объявляет — FCloudFile* UserCloudFile = UserCloud->GetFileData(FileName, true);
325   Записывает в UserCloudFile->AsyncState значение EOnlineAsyncTaskState::InProgress
326   Вызывает SteamSubsystem->QueueAsyncTask(new FOnlineAsyncTaskSteamWriteUserFile(SteamSubsystem, FUniqueNetIdSteam::Cast(UserId), FileName, FileContents))
327   Возвращает true
330 Возвращает false
```

<a id="sym-556631"></a>

## FOnlineUserCloudSteam::CancelWriteUserFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 333 · function

```
void FOnlineUserCloudSteam::CancelWriteUserFile(const FUniqueNetId & UserId,const FString & FileName)
```

AST · строки 333–336

```
334 Пустое тело функции.
```

<a id="sym-556632"></a>

## FOnlineUserCloudSteam::DeleteUserFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 339 · function

```
bool FOnlineUserCloudSteam::DeleteUserFile(const FUniqueNetId & UserId,const FString & FileName,bool bShouldCloudDelete,bool bShouldLocallyDelete)
```

AST · строки 339–343

```
341 Вызывает SteamSubsystem->QueueAsyncTask(new FOnlineAsyncTaskSteamDeleteUserFile(SteamSubsystem, FUniqueNetIdSteam::Cast(UserId), FileName, bShouldCloudDelete, bShouldLocallyDelete))
342 Возвращает true
```

<a id="sym-556633"></a>

## FOnlineUserCloudSteam::RequestUsageInfo

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 345 · function

```
bool FOnlineUserCloudSteam::RequestUsageInfo(const FUniqueNetId & UserId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 345–349

```
348 Возвращает false
```

<a id="sym-556634"></a>

## FOnlineUserCloudSteam::DumpCloudState

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 351 · function

```
void FOnlineUserCloudSteam::DumpCloudState(const FUniqueNetId & UserId)
```

AST с фрагментами · строки 351–362

```
353 Объявляет — uint64 TotalBytes, TotalAvailable;
354 Если (SteamRemoteStorage()->GetQuota(&TotalBytes, &TotalAvailable) == false)
356   Записывает в TotalBytes значение TotalAvailable = 0
359 Вызывает UE_LOG_ONLINE_CLOUD(Verbose, TEXT("Steam Disk Quota: %" UINT64_FMT " / %" UINT64_FMT), TotalAvailable, TotalBytes)
360 Вызывает UE_LOG_ONLINE_CLOUD(Verbose, TEXT("Game does %shave cloud storage enabled."), SteamRemoteStorage()->IsCloudEnabledForApp() ? TEXT("") : TEXT("NOT "))
361 Вызывает UE_LOG_ONLINE_CLOUD(Verbose, TEXT("User does %shave cloud storage enabled."), SteamRemoteStorage()->IsCloudEnabledForAccount() ? TEXT("") : TEXT("NOT "))
```

<a id="sym-556635"></a>

## FOnlineUserCloudSteam::DumpCloudFileState

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 364 · function

```
void FOnlineUserCloudSteam::DumpCloudFileState(const FUniqueNetId & UserId,const FString & FileName)
```

AST · строки 364–400

```
366 Если (FileName.Len() > 0)
368   Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("Cloud File State file %s:"), *FileName)
370   Объявляет — FScopeLock ScopeLock(&SteamSubsystem->UserCloudDataLock);
371   Объявляет — FSteamUserCloudData* UserCloud = SteamSubsystem->GetUserCloudEntry(UserId);
372   Объявляет — FCloudFileHeader* FileMetadata = UserCloud->GetFileMetadata(FileName);
373   Если (FileMetadata)
375     Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("\tMeta: FileName:%s DLName:%s FileSize:%d Hash:%s"), *FileMetadata->FileName, *FileMetadata->DLName, FileMetadata->FileSize, *FileMetadata->Hash)
377   Иначе
379     Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("\tNo metadata found!"))
382   Объявляет — FCloudFile* FileData = UserCloud->GetFileData(FileName);
383   Если (FileData)
385     Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("\tFileCache: FileName:%s State:%s CacheSize:%d"), *FileData->FileName, EOnlineAsyncTaskState::ToString(FileData->AsyncState), FileData->Data.Num())
387   Иначе
389     Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("\tNo cache entry found!"))
393   Объявляет — int32 FileSize = SteamRemoteStorage()->GetFileSize(TCHAR_TO_UTF8(*FileName));
395   Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("\tSteam: FileName:%s Size:%d Exists:%s Persistent:%s"), *FileName, FileSize, SteamRemoteStorage()->FileExists(TCHAR_TO_UTF8(*FileName)) ? TEXT("Y") : TEXT("N"), SteamRemoteStorage()->FilePersisted(TCHAR_TO_UTF8(*FileName)) ? TEXT("Y") : TEXT("N"))
```

<a id="sym-556636"></a>

## FOnlineAsyncTaskSteamDeleteUserFile::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 402 · function

```
FString FOnlineAsyncTaskSteamDeleteUserFile::ToString() const
```

AST · строки 402–406

```
404 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamDeleteUserFile bWasSuccessful:%d UserId:%s FileName:%s"), WasSuccessful(), *UserId->ToDebugString(), *FileName)
```

<a id="sym-556637"></a>

## FOnlineAsyncTaskSteamDeleteUserFile::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 408 · function

```
void FOnlineAsyncTaskSteamDeleteUserFile::Tick()
```

AST · строки 408–451

```
410 Записывает в bWasSuccessful значение false
412 Если (SteamRemoteStorage() && FileName.Len() > 0)
414   Если (SteamUser()->BLoggedOn() && SteamUser()->GetSteamID() == *UserId)
416     Объявляет — bool bCloudDeleteSuccess = true;
417     Если (bShouldCloudDelete)
420       Записывает в bCloudDeleteSuccess значение SteamRemoteStorage()->FileForget(TCHAR_TO_UTF8(*FileName))
423     Объявляет — bool bLocalDeleteSuccess = true;
424     Если (bShouldLocallyDelete)
426       Записывает в bLocalDeleteSuccess значение false
429       Объявляет — IOnlineUserCloudPtr UserCloud = Subsystem->GetUserCloudInterface();
430       Если (UserCloud->ClearFile(*UserId, FileName))
433         Записывает в bLocalDeleteSuccess значение SteamRemoteStorage()->FileDelete(TCHAR_TO_UTF8(*FileName))
434         Вызывает Subsystem->ClearUserCloudMetadata(*UserId, FileName)
438     Записывает в bWasSuccessful значение bCloudDeleteSuccess && bLocalDeleteSuccess
440   Иначе
442     Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("Can only delete cloud files for logged in user."))
445 Иначе
447   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("Steam remote storage API disabled."))
450 Записывает в bIsComplete значение true
```

<a id="sym-556638"></a>

## FOnlineAsyncTaskSteamDeleteUserFile::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.cpp, строка 453 · function

```
void FOnlineAsyncTaskSteamDeleteUserFile::TriggerDelegates()
```

AST · строки 453–459

```
455 Вызывает FOnlineAsyncTaskSteam::TriggerDelegates()
457 Объявляет — IOnlineUserCloudPtr UserCloudInterface = Subsystem->GetUserCloudInterface();
458 Вызывает UserCloudInterface->TriggerOnDeleteUserFileCompleteDelegates(bWasSuccessful, *UserId, FileName)
```

<a id="sym-556639"></a>

## FOnlineAsyncTaskSteamEnumerateUserFiles::FOnlineAsyncTaskSteamEnumerateUserFiles

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 18 · prototype

```
FOnlineAsyncTaskSteamEnumerateUserFiles::FOnlineAsyncTaskSteamEnumerateUserFiles()
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-556640"></a>

## FOnlineAsyncTaskSteamEnumerateUserFiles::FOnlineAsyncTaskSteamEnumerateUserFiles

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 21 · function

```
FOnlineAsyncTaskSteamEnumerateUserFiles::FOnlineAsyncTaskSteamEnumerateUserFiles(class FOnlineSubsystemSteam * InSubsystem,const FUniqueNetIdSteam & InUserId)
```

AST · строки 21–25

```
21 Инициализирует — : FOnlineAsyncTaskSteam(InSubsystem, k_uAPICallInvalid), UserId(InUserId.AsShared())
24 Пустое тело функции.
```

<a id="sym-556641"></a>

## FOnlineAsyncTaskSteamEnumerateUserFiles::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 30 · prototype

```
FString FOnlineAsyncTaskSteamEnumerateUserFiles::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556613)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-556642"></a>

## FOnlineAsyncTaskSteamEnumerateUserFiles::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 36 · prototype

```
void FOnlineAsyncTaskSteamEnumerateUserFiles::Tick()
```

[Разбор связанной реализации](symbols-0557.md#sym-556614)

Комментарий исходника

```
Give the async task time to do its work
Can only be called on the async task manager thread
```

<a id="sym-556643"></a>

## FOnlineAsyncTaskSteamEnumerateUserFiles::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 41 · prototype

```
void FOnlineAsyncTaskSteamEnumerateUserFiles::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556615)

Комментарий исходника

```
Async task is given a chance to trigger it's delegates
```

<a id="sym-556644"></a>

## FOnlineAsyncTaskSteamReadUserFile::FOnlineAsyncTaskSteamReadUserFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 57 · prototype

```
FOnlineAsyncTaskSteamReadUserFile::FOnlineAsyncTaskSteamReadUserFile()
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-556645"></a>

## FOnlineAsyncTaskSteamReadUserFile::FOnlineAsyncTaskSteamReadUserFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 61 · function

```
FOnlineAsyncTaskSteamReadUserFile::FOnlineAsyncTaskSteamReadUserFile(class FOnlineSubsystemSteam * InSubsystem,const FUniqueNetIdSteam & InUserId,const FString & InFileName)
```

AST · строки 61–66

```
61 Инициализирует — : FOnlineAsyncTaskSteam(InSubsystem, k_uAPICallInvalid), UserId(InUserId.AsShared()), FileName(InFileName)
65 Пустое тело функции.
```

<a id="sym-556646"></a>

## FOnlineAsyncTaskSteamReadUserFile::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 71 · prototype

```
FString FOnlineAsyncTaskSteamReadUserFile::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556616)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-556647"></a>

## FOnlineAsyncTaskSteamReadUserFile::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 77 · prototype

```
void FOnlineAsyncTaskSteamReadUserFile::Tick()
```

[Разбор связанной реализации](symbols-0557.md#sym-556617)

Комментарий исходника

```
Give the async task time to do its work
Can only be called on the async task manager thread
```

<a id="sym-556648"></a>

## FOnlineAsyncTaskSteamReadUserFile::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 82 · prototype

```
void FOnlineAsyncTaskSteamReadUserFile::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556618)

Комментарий исходника

```
Async task is given a chance to trigger it's delegates
```

<a id="sym-556649"></a>

## FOnlineAsyncTaskSteamWriteUserFile::FOnlineAsyncTaskSteamWriteUserFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 100 · prototype

```
FOnlineAsyncTaskSteamWriteUserFile::FOnlineAsyncTaskSteamWriteUserFile()
```

Явное объявление · строки 100–100

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-556650"></a>

## FOnlineAsyncTaskSteamWriteUserFile::WriteUserFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 111 · prototype

```
bool FOnlineAsyncTaskSteamWriteUserFile::WriteUserFile(const FUniqueNetId & UserId,const FString & FileToWrite,const TArray<uint8> & Contents)
```

[Разбор связанной реализации](symbols-0557.md#sym-556619)

Комментарий исходника

```
Write the specified user file to the network platform's file store

@param UserId User owning the storage
@param FileToWrite the name of the file to write
@param FileContents the out buffer to copy the data into

@return true if the calls starts successfully, false otherwise
```

<a id="sym-556651"></a>

## FOnlineAsyncTaskSteamWriteUserFile::FOnlineAsyncTaskSteamWriteUserFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 115 · function

```
FOnlineAsyncTaskSteamWriteUserFile::FOnlineAsyncTaskSteamWriteUserFile(class FOnlineSubsystemSteam * InSubsystem,const FUniqueNetIdSteam & InUserId,const FString & InFileName,const TArray<uint8> & InContents)
```

AST · строки 115–121

```
115 Инициализирует — : FOnlineAsyncTaskSteam(InSubsystem, k_uAPICallInvalid), Contents(InContents), UserId(InUserId.AsShared()), FileName(InFileName)
120 Пустое тело функции.
```

<a id="sym-556652"></a>

## FOnlineAsyncTaskSteamWriteUserFile::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 126 · prototype

```
FString FOnlineAsyncTaskSteamWriteUserFile::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556620)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-556653"></a>

## FOnlineAsyncTaskSteamWriteUserFile::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 132 · prototype

```
void FOnlineAsyncTaskSteamWriteUserFile::Tick()
```

[Разбор связанной реализации](symbols-0557.md#sym-556621)

Комментарий исходника

```
Give the async task time to do its work
Can only be called on the async task manager thread
```

<a id="sym-556654"></a>

## FOnlineAsyncTaskSteamWriteUserFile::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 137 · prototype

```
void FOnlineAsyncTaskSteamWriteUserFile::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556622)

Комментарий исходника

```
Async task is given a chance to trigger it's delegates
```

<a id="sym-556655"></a>

## FOnlineAsyncTaskSteamDeleteUserFile::FOnlineAsyncTaskSteamDeleteUserFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 155 · prototype

```
FOnlineAsyncTaskSteamDeleteUserFile::FOnlineAsyncTaskSteamDeleteUserFile()
```

Явное объявление · строки 155–155

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-556656"></a>

## FOnlineAsyncTaskSteamDeleteUserFile::FOnlineAsyncTaskSteamDeleteUserFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 158 · function

```
FOnlineAsyncTaskSteamDeleteUserFile::FOnlineAsyncTaskSteamDeleteUserFile(class FOnlineSubsystemSteam * InSubsystem,const FUniqueNetIdSteam & InUserId,const FString & InFileName,bool bInShouldCloudDelete,bool bInShouldLocallyDelete)
```

AST · строки 158–165

```
158 Инициализирует — : FOnlineAsyncTaskSteam(InSubsystem, k_uAPICallInvalid), bShouldCloudDelete(bInShouldCloudDelete), bShouldLocallyDelete(bInShouldLocallyDelete), UserId(InUserId.AsShared()), FileName(InFileName)
164 Пустое тело функции.
```

<a id="sym-556657"></a>

## FOnlineAsyncTaskSteamDeleteUserFile::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 170 · prototype

```
FString FOnlineAsyncTaskSteamDeleteUserFile::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556636)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-556658"></a>

## FOnlineAsyncTaskSteamDeleteUserFile::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 176 · prototype

```
void FOnlineAsyncTaskSteamDeleteUserFile::Tick()
```

[Разбор связанной реализации](symbols-0557.md#sym-556637)

Комментарий исходника

```
Give the async task time to do its work
Can only be called on the async task manager thread
```

<a id="sym-556659"></a>

## FOnlineAsyncTaskSteamDeleteUserFile::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 181 · prototype

```
void FOnlineAsyncTaskSteamDeleteUserFile::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556638)

Комментарий исходника

```
Async task is given a chance to trigger it's delegates
```

<a id="sym-556660"></a>

## FOnlineUserCloudSteam::FOnlineUserCloudSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 193 · function

```
FOnlineUserCloudSteam::FOnlineUserCloudSteam()
```

AST · строки 193–196

```
193 Инициализирует — : SteamSubsystem(NULL)
195 Пустое тело функции.
```

<a id="sym-556661"></a>

## FOnlineUserCloudSteam::~FOnlineUserCloudSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 207 · prototype

```
FOnlineUserCloudSteam::~FOnlineUserCloudSteam()
```

[Разбор связанной реализации](symbols-0557.md#sym-556623)

<a id="sym-556662"></a>

## FOnlineUserCloudSteam::GetFileContents

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 210 · prototype

```
bool FOnlineUserCloudSteam::GetFileContents(const FUniqueNetId & UserId,const FString & FileName,TArray<uint8> & FileContents)
```

[Разбор связанной реализации](symbols-0557.md#sym-556624)

Комментарий исходника

```
IOnlineUserCloud
```

<a id="sym-556663"></a>

## FOnlineUserCloudSteam::ClearFiles

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 211 · prototype

```
bool FOnlineUserCloudSteam::ClearFiles(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0557.md#sym-556625)

<a id="sym-556664"></a>

## FOnlineUserCloudSteam::ClearFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 212 · prototype

```
bool FOnlineUserCloudSteam::ClearFile(const FUniqueNetId & UserId,const FString & FileName)
```

[Разбор связанной реализации](symbols-0557.md#sym-556626)

<a id="sym-556665"></a>

## FOnlineUserCloudSteam::EnumerateUserFiles

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 213 · prototype

```
void FOnlineUserCloudSteam::EnumerateUserFiles(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0557.md#sym-556627)

<a id="sym-556666"></a>

## FOnlineUserCloudSteam::GetUserFileList

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 214 · prototype

```
void FOnlineUserCloudSteam::GetUserFileList(const FUniqueNetId & UserId,TArray<FCloudFileHeader> & UserFiles)
```

[Разбор связанной реализации](symbols-0557.md#sym-556628)

<a id="sym-556667"></a>

## FOnlineUserCloudSteam::ReadUserFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 215 · prototype

```
bool FOnlineUserCloudSteam::ReadUserFile(const FUniqueNetId & UserId,const FString & FileName)
```

[Разбор связанной реализации](symbols-0557.md#sym-556629)

<a id="sym-556668"></a>

## FOnlineUserCloudSteam::WriteUserFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 216 · prototype

```
bool FOnlineUserCloudSteam::WriteUserFile(const FUniqueNetId & UserId,const FString & FileName,TArray<uint8> & FileContents,bool bCompressBeforeUpload=false)
```

[Разбор связанной реализации](symbols-0557.md#sym-556630)

<a id="sym-556669"></a>

## FOnlineUserCloudSteam::CancelWriteUserFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 217 · prototype

```
void FOnlineUserCloudSteam::CancelWriteUserFile(const FUniqueNetId & UserId,const FString & FileName)
```

[Разбор связанной реализации](symbols-0557.md#sym-556631)

<a id="sym-556670"></a>

## FOnlineUserCloudSteam::DeleteUserFile

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 218 · prototype

```
bool FOnlineUserCloudSteam::DeleteUserFile(const FUniqueNetId & UserId,const FString & FileName,bool bShouldCloudDelete,bool bShouldLocallyDelete)
```

[Разбор связанной реализации](symbols-0557.md#sym-556632)

<a id="sym-556671"></a>

## FOnlineUserCloudSteam::RequestUsageInfo

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 219 · prototype

```
bool FOnlineUserCloudSteam::RequestUsageInfo(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0557.md#sym-556633)

<a id="sym-556672"></a>

## FOnlineUserCloudSteam::DumpCloudState

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 220 · prototype

```
void FOnlineUserCloudSteam::DumpCloudState(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0557.md#sym-556634)

<a id="sym-556673"></a>

## FOnlineUserCloudSteam::DumpCloudFileState

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineUserCloudInterfaceSteam.h, строка 221 · prototype

```
void FOnlineUserCloudSteam::DumpCloudFileState(const FUniqueNetId & UserId,const FString & FileName)
```

[Разбор связанной реализации](symbols-0557.md#sym-556635)

<a id="sym-556674"></a>

## SessionKeyToSteamKey

Plugins/Online/OnlineSubsystemSteam/Source/Private/SteamSessionKeys.h, строка 43 · function

```
bool SessionKeyToSteamKey(const FName Key,const FVariantData & Data,FString & KeyStr)
```

AST · строки 43–72

```
45 Выбор ветви — switch (Data.GetType())
47   Ветка EOnlineKeyValuePairDataType::Int32
48     Записывает в KeyStr значение FString::Printf(TEXT("%s_i"), *Key.ToString())
49     Выходит из ближайшего цикла или switch — break;
50   Ветка EOnlineKeyValuePairDataType::Int64
51     Записывает в KeyStr значение FString::Printf(TEXT("%s_l"), *Key.ToString())
52     Выходит из ближайшего цикла или switch — break;
53   Ветка EOnlineKeyValuePairDataType::Double
54     Записывает в KeyStr значение FString::Printf(TEXT("%s_d"), *Key.ToString())
55     Выходит из ближайшего цикла или switch — break;
56   Ветка EOnlineKeyValuePairDataType::String
57     Записывает в KeyStr значение FString::Printf(TEXT("%s_s"), *Key.ToString())
58     Выходит из ближайшего цикла или switch — break;
59   Ветка EOnlineKeyValuePairDataType::Float
60     Записывает в KeyStr значение FString::Printf(TEXT("%s_f"), *Key.ToString())
61     Выходит из ближайшего цикла или switch — break;
62   Ветка EOnlineKeyValuePairDataType::Bool
63     Записывает в KeyStr значение FString::Printf(TEXT("%s_b"), *Key.ToString())
64     Выходит из ближайшего цикла или switch — break;
65   Ветка EOnlineKeyValuePairDataType::Empty
66   Ветка EOnlineKeyValuePairDataType::Blob
67   Ветка default
68     Возвращает false
71 Возвращает true
```

<a id="sym-556675"></a>

## SteamKeyToSessionSetting

Plugins/Online/OnlineSubsystemSteam/Source/Private/SteamSessionKeys.h, строка 85 · function

```
bool SteamKeyToSessionSetting(const TCHAR * SteamKey,const ANSICHAR * SteamValue,FName & Key,FOnlineSessionSetting & Setting)
```

AST · строки 85–141

```
87 Объявляет — bool bSuccess = false;
89 Объявляет — TCHAR SteamKeyCopy[1024];
91 Вызывает FCString::Strncpy(SteamKeyCopy, SteamKey, UE_ARRAY_COUNT(SteamKeyCopy))
93 Объявляет — TCHAR* DataType = FCString::Strrchr(SteamKeyCopy, '_');
94 Если (DataType)
96   Записывает в bSuccess значение true
99   Записывает в *DataType значение '\0'
100   Записывает в Key значение FName(SteamKeyCopy)
103   Обновляет DataType операцией += с 1
105   Выбор ветви — switch(DataType[0])
107     Ветка 'i'
108       Вызывает Setting.Data.SetValue((int32)0)
109       Вызывает Setting.Data.FromString(ANSI_TO_TCHAR(SteamValue))
110       Выходит из ближайшего цикла или switch — break;
111     Ветка 'l'
112       Вызывает Setting.Data.SetValue((uint64)0)
113       Вызывает Setting.Data.FromString(ANSI_TO_TCHAR(SteamValue))
114       Выходит из ближайшего цикла или switch — break;
115     Ветка 'd'
116       Вызывает Setting.Data.SetValue((double)0)
117       Вызывает Setting.Data.FromString(ANSI_TO_TCHAR(SteamValue))
118       Выходит из ближайшего цикла или switch — break;
119     Ветка 's'
120       Вызывает Setting.Data.SetValue(ANSI_TO_TCHAR(SteamValue))
121       Выходит из ближайшего цикла или switch — break;
122     Ветка 'f'
123       Вызывает Setting.Data.SetValue((float)0)
124       Вызывает Setting.Data.FromString(ANSI_TO_TCHAR(SteamValue))
125       Выходит из ближайшего цикла или switch — break;
126     Ветка 'b'
127       Вызывает Setting.Data.SetValue(false)
128       Вызывает Setting.Data.FromString(ANSI_TO_TCHAR(SteamValue))
129       Выходит из ближайшего цикла или switch — break;
130     Ветка default
131       Записывает в bSuccess значение false
135 Если (!bSuccess)
137   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unknown or unsupported data type from Steam key data %s %s"), SteamKey, ANSI_TO_TCHAR(SteamValue))
140 Возвращает bSuccess
```

<a id="sym-556676"></a>

## SteamResultString

Plugins/Online/OnlineSubsystemSteam/Source/Private/SteamUtilities.cpp, строка 13 · function

```
FString SteamResultString(EResult Result)
```

AST · строки 13–105

```
15 Объявляет — FString ReturnVal;
17 Операция — #define SteamResultCase(Value, Desc) \ case Value: ReturnVal = FString::Printf(TEXT("'%i' %s (%s)"), (int32)Value, TEXT(#Value), Desc); break;
20 Выбор ветви — switch (Result)
22   Вызывает SteamResultCase(k_EResultOK, TEXT("success"))
23   Вызывает SteamResultCase(k_EResultFail, TEXT("failure"))
24   Вызывает SteamResultCase(k_EResultNoConnection, TEXT("no connection"))
25   Вызывает SteamResultCase(k_EResultInvalidPassword, TEXT("invalid password/ticket"))
26   Вызывает SteamResultCase(k_EResultLoggedInElsewhere, TEXT("same user logged in elsewhere"))
27   Вызывает SteamResultCase(k_EResultInvalidProtocolVer, TEXT("incorrect protocol version"))
28   Вызывает SteamResultCase(k_EResultInvalidParam, TEXT("a parameter is incorrect"))
29   Вызывает SteamResultCase(k_EResultFileNotFound, TEXT("file not found"))
30   Вызывает SteamResultCase(k_EResultBusy, TEXT("called method busy, no action taken"))
31   Вызывает SteamResultCase(k_EResultInvalidState, TEXT("called object in invalid state"))
32   Вызывает SteamResultCase(k_EResultInvalidName, TEXT("invalid name"))
33   Вызывает SteamResultCase(k_EResultInvalidEmail, TEXT("invalid email"))
34   Вызывает SteamResultCase(k_EResultDuplicateName, TEXT("duplicate name"))
35   Вызывает SteamResultCase(k_EResultAccessDenied, TEXT("access denied"))
36   Вызывает SteamResultCase(k_EResultTimeout, TEXT("operation timed out"))
37   Вызывает SteamResultCase(k_EResultBanned, TEXT("VAC banned"))
38   Вызывает SteamResultCase(k_EResultAccountNotFound, TEXT("account not found"))
39   Вызывает SteamResultCase(k_EResultInvalidSteamID, TEXT("steamid invalid"))
40   Вызывает SteamResultCase(k_EResultServiceUnavailable, TEXT("requested service currently unavailable"))
41   Вызывает SteamResultCase(k_EResultNotLoggedOn, TEXT("user is not logged on"))
42   Вызывает SteamResultCase(k_EResultPending, TEXT("request is pending - may be in process, or waiting on third party"))
43   Вызывает SteamResultCase(k_EResultEncryptionFailure, TEXT("encryption or decryption failed"))
44   Вызывает SteamResultCase(k_EResultInsufficientPrivilege, TEXT("insufficient privilege"))
45   Вызывает SteamResultCase(k_EResultLimitExceeded, TEXT("limit exceeded"))
46   Вызывает SteamResultCase(k_EResultRevoked, TEXT("access revoked"))
47   Вызывает SteamResultCase(k_EResultExpired, TEXT("license or guest pass expired"))
48   Вызывает SteamResultCase(k_EResultAlreadyRedeemed, TEXT("guest pass already redeemed"))
49   Вызывает SteamResultCase(k_EResultDuplicateRequest, TEXT("duplicate request, already occurred, ignoring"))
50   Вызывает SteamResultCase(k_EResultAlreadyOwned, TEXT("already owned"))
51   Вызывает SteamResultCase(k_EResultIPNotFound, TEXT("IP address not found"))
52   Вызывает SteamResultCase(k_EResultPersistFailed, TEXT("failed to write change to data store"))
53   Вызывает SteamResultCase(k_EResultLockingFailed, TEXT("failed to acquire access lock for operation"))
54   Вызывает SteamResultCase(k_EResultLogonSessionReplaced, TEXT("???"))
55   Вызывает SteamResultCase(k_EResultConnectFailed, TEXT("???"))
56   Вызывает SteamResultCase(k_EResultHandshakeFailed, TEXT("???"))
57   Вызывает SteamResultCase(k_EResultIOFailure, TEXT("input/output failure"))
58   Вызывает SteamResultCase(k_EResultRemoteDisconnect, TEXT("???"))
59   Вызывает SteamResultCase(k_EResultShoppingCartNotFound, TEXT("failed to find shopping cart requested"))
60   Вызывает SteamResultCase(k_EResultBlocked, TEXT("blocked"))
61   Вызывает SteamResultCase(k_EResultIgnored, TEXT("ignored"))
62   Вызывает SteamResultCase(k_EResultNoMatch, TEXT("nothing matching request found"))
63   Вызывает SteamResultCase(k_EResultAccountDisabled, TEXT("???"))
64   Вызывает SteamResultCase(k_EResultServiceReadOnly, TEXT("service not accepting content changes right now"))
65   Вызывает SteamResultCase(k_EResultAccountNotFeatured, TEXT("???"))
66   Вызывает SteamResultCase(k_EResultAdministratorOK, TEXT("allowed to take this action, but only because requester is admin"))
67   Вызывает SteamResultCase(k_EResultContentVersion, TEXT("version mismatch in transmitted content"))
68   Вызывает SteamResultCase(k_EResultTryAnotherCM, TEXT("???"))
69   Вызывает SteamResultCase(k_EResultPasswordRequiredToKickSession, TEXT("???"))
70   Вызывает SteamResultCase(k_EResultAlreadyLoggedInElsewhere, TEXT("already logged in elsewhere, must wait"))
71   Вызывает SteamResultCase(k_EResultSuspended, TEXT("operation suspended/paused"))
72   Вызывает SteamResultCase(k_EResultCancelled, TEXT("operation cancelled"))
73   Вызывает SteamResultCase(k_EResultDataCorruption, TEXT("operation cancelled due to corrupt data"))
74   Вызывает SteamResultCase(k_EResultDiskFull, TEXT("operation cancelled due to lack of disk space"))
75   Вызывает SteamResultCase(k_EResultRemoteCallFailed, TEXT("remote call or IPC call failed"))
76   Вызывает SteamResultCase(k_EResultPasswordUnset, TEXT("password not verified, as it's unset serverside"))
77   Вызывает SteamResultCase(k_EResultExternalAccountUnlinked, TEXT("external account not linked to a steam account"))
78   Вызывает SteamResultCase(k_EResultPSNTicketInvalid, TEXT("PSN ticket invalid"))
79   Вызывает SteamResultCase(k_EResultExternalAccountAlreadyLinked, TEXT("external account linked to other account"))
80   Вызывает SteamResultCase(k_EResultRemoteFileConflict, TEXT("sync cannot resume, conflict between local and remote files"))
81   Вызывает SteamResultCase(k_EResultIllegalPassword, TEXT("requested password not legal"))
82   Вызывает SteamResultCase(k_EResultSameAsPreviousValue, TEXT("new value same as old"))
83   Вызывает SteamResultCase(k_EResultAccountLogonDenied, TEXT("account login denied due to 2nd factor auth failure"))
84   Вызывает SteamResultCase(k_EResultCannotUseOldPassword, TEXT("requested password not legal"))
85   Вызывает SteamResultCase(k_EResultInvalidLoginAuthCode, TEXT("account login denied, invalid auth code"))
86   Вызывает SteamResultCase(k_EResultAccountLogonDeniedNoMail, TEXT("account login denied due to 2nd factor auth failure"))
87   Вызывает SteamResultCase(k_EResultHardwareNotCapableOfIPT, TEXT("???"))
88   Вызывает SteamResultCase(k_EResultIPTInitError, TEXT("???"))
89   Вызывает SteamResultCase(k_EResultParentalControlRestricted, TEXT("operation failed due to parental controls"))
90   Вызывает SteamResultCase(k_EResultFacebookQueryError, TEXT("facebook query returned error"))
91   Вызывает SteamResultCase(k_EResultExpiredLoginAuthCode, TEXT("account login denied, expired auth code"))
92   Вызывает SteamResultCase(k_EResultIPLoginRestrictionFailed, TEXT("???"))
93   Вызывает SteamResultCase(k_EResultAccountLockedDown, TEXT("???"))
94   Вызывает SteamResultCase(k_EResultAccountLogonDeniedVerifiedEmailRequired, TEXT("???"))
95   Вызывает SteamResultCase(k_EResultNoMatchingURL, TEXT("no matching URL"))
97   Ветка default
98     Записывает в ReturnVal значение FString::Printf(TEXT("Unknown EResult result: %i (check Steam SDK)"), (int32)Result)
99     Выходит из ближайшего цикла или switch — break;
102 Операция — #undef SteamResultCase
104 Возвращает ReturnVal
```

<a id="sym-556677"></a>

## SteamChatRoomEnterResponseString

Plugins/Online/OnlineSubsystemSteam/Source/Private/SteamUtilities.cpp, строка 113 · function

```
FString SteamChatRoomEnterResponseString(EChatRoomEnterResponse Response)
```

AST · строки 113–141

```
115 Объявляет — FString ReturnVal;
117 Операция — #define SteamResultCase(Value, Desc) \ case Value: ReturnVal = FString::Printf(TEXT("'%i' %s (%s)"), (int32)Value, TEXT(#Value), Desc); break;
120 Выбор ветви — switch (Response)
122   Вызывает SteamResultCase(k_EChatRoomEnterResponseSuccess, TEXT("Success"))
123   Вызывает SteamResultCase(k_EChatRoomEnterResponseDoesntExist, TEXT("Chat doesn't exist (probably closed)"))
124   Вызывает SteamResultCase(k_EChatRoomEnterResponseNotAllowed, TEXT("General Denied - You don't have the permissions needed to join the chat"))
125   Вызывает SteamResultCase(k_EChatRoomEnterResponseFull, TEXT("Chat room has reached its maximum size"))
126   Вызывает SteamResultCase(k_EChatRoomEnterResponseError, TEXT("Unexpected Error"))
127   Вызывает SteamResultCase(k_EChatRoomEnterResponseBanned, TEXT("You are banned from this chat room and may not join"))
128   Вызывает SteamResultCase(k_EChatRoomEnterResponseLimited, TEXT("Joining this chat is not allowed because you are a limited user (no value on account)"))
129   Вызывает SteamResultCase(k_EChatRoomEnterResponseClanDisabled, TEXT("Attempt to join a clan chat when the clan is locked or disabled"))
130   Вызывает SteamResultCase(k_EChatRoomEnterResponseCommunityBan, TEXT("Attempt to join a chat when the user has a community lock on their account"))
131   Вызывает SteamResultCase(k_EChatRoomEnterResponseMemberBlockedYou, TEXT("Join failed - some member in the chat has blocked you from joining"))
132   Вызывает SteamResultCase(k_EChatRoomEnterResponseYouBlockedMember, TEXT("Join failed - you have blocked some member already in the chat"))
134   Ветка default
135     Записывает в ReturnVal значение FString::Printf(TEXT("Unknown EChatRoomEnterResponse result: %i (check Steam SDK)"), (int32)Response)
136     Выходит из ближайшего цикла или switch — break;
137 Операция — ;
138 Операция — #undef SteamResultCase
140 Возвращает ReturnVal
```

<a id="sym-556678"></a>

## SteamChatMemberStateChangeString

Plugins/Online/OnlineSubsystemSteam/Source/Private/SteamUtilities.cpp, строка 149 · function

```
FString SteamChatMemberStateChangeString(EChatMemberStateChange StateChange)
```

AST · строки 149–171

```
151 Объявляет — FString ReturnVal;
153 Операция — #define SteamResultCase(Value, Desc) \ case Value: ReturnVal = FString::Printf(TEXT("'%i' %s (%s)"), (int32)Value, TEXT(#Value), Desc); break;
156 Выбор ветви — switch (StateChange)
158   Вызывает SteamResultCase(k_EChatMemberStateChangeEntered, TEXT("Join chat"))
159   Вызывает SteamResultCase(k_EChatMemberStateChangeLeft, TEXT("Left chat"))
160   Вызывает SteamResultCase(k_EChatMemberStateChangeDisconnected, TEXT("Chat disconnect"))
161   Вызывает SteamResultCase(k_EChatMemberStateChangeKicked, TEXT("Chat kicked"))
162   Вызывает SteamResultCase(k_EChatMemberStateChangeBanned, TEXT("Chat kicked and banned"))
164   Ветка default
165     Записывает в ReturnVal значение FString::Printf(TEXT("Unknown EChatMemberStateChange result: %i (check Steam SDK)"), (int32)StateChange)
166     Выходит из ближайшего цикла или switch — break;
167 Операция — ;
168 Операция — #undef SteamResultCase
170 Возвращает ReturnVal
```

<a id="sym-556679"></a>

## SteamMatchMakingServerResponseString

Plugins/Online/OnlineSubsystemSteam/Source/Private/SteamUtilities.cpp, строка 179 · function

```
FString SteamMatchMakingServerResponseString(EMatchMakingServerResponse Response)
```

AST · строки 179–199

```
181 Объявляет — FString ReturnVal;
183 Операция — #define SteamResultCase(Value, Desc) \ case Value: ReturnVal = FString::Printf(TEXT("'%i' %s (%s)"), (int32)Value, TEXT(#Value), Desc); break;
186 Выбор ветви — switch (Response)
188   Вызывает SteamResultCase(eServerResponded, TEXT("Server success"))
189   Вызывает SteamResultCase(eServerFailedToRespond, TEXT("Server failed to respond"))
190   Вызывает SteamResultCase(eNoServersListedOnMasterServer, TEXT("No servers match"))
192   Ветка default
193     Записывает в ReturnVal значение FString::Printf(TEXT("Unknown EMatchMakingServerResponse result: %i (check Steam SDK)"), (int32)Response)
194     Выходит из ближайшего цикла или switch — break;
195 Операция — ;
196 Операция — #undef SteamResultCase
198 Возвращает ReturnVal
```

<a id="sym-556680"></a>

## SteamP2PConnectError

Plugins/Online/OnlineSubsystemSteam/Source/Private/SteamUtilities.cpp, строка 206 · function

```
FString SteamP2PConnectError(EP2PSessionError InError)
```

AST · строки 206–227

```
208 Объявляет — FString ReturnVal;
210 Операция — #define SteamResultCase(Value, Desc) \ case Value: ReturnVal = FString::Printf(TEXT("'%i' %s (%s)"), (int32)Value, TEXT(#Value), Desc); break;
213 Выбор ветви — switch (InError)
216   Вызывает SteamResultCase(k_EP2PSessionErrorNone, TEXT("None"))
217   Вызывает SteamResultCase(k_EP2PSessionErrorNoRightsToApp, TEXT("NoRightsToApp"))
218   Вызывает SteamResultCase(k_EP2PSessionErrorTimeout, TEXT("Timeout"))
220   Ветка default
221     Записывает в ReturnVal значение FString::Printf(TEXT("Unknown EP2PSessionError result: %i (check Steam SDK)"), (int32)InError)
222     Выходит из ближайшего цикла или switch — break;
223 Операция — ;
224 Операция — #undef SteamResultCase
226 Возвращает ReturnVal
```

<a id="sym-556681"></a>

## SteamVoiceResult

Plugins/Online/OnlineSubsystemSteam/Source/Private/SteamUtilities.cpp, строка 234 · function

```
FString SteamVoiceResult(EVoiceResult Result)
```

AST · строки 234–259

```
236 Объявляет — FString ReturnVal;
238 Операция — #define SteamResultCase(Value, Desc) \ case Value: ReturnVal = FString::Printf(TEXT("'%i' %s (%s)"), (int32)Value, TEXT(#Value), Desc); break;
241 Выбор ветви — switch (Result)
243   Вызывает SteamResultCase(k_EVoiceResultOK, TEXT("Voice OK"))
244   Вызывает SteamResultCase(k_EVoiceResultNotInitialized, TEXT("Voice Not Initialized"))
245   Вызывает SteamResultCase(k_EVoiceResultNotRecording, TEXT("Voice Not Recording"))
246   Вызывает SteamResultCase(k_EVoiceResultNoData, TEXT("Voice No Data"))
247   Вызывает SteamResultCase(k_EVoiceResultBufferTooSmall, TEXT("Voice Buffer Too Small"))
248   Вызывает SteamResultCase(k_EVoiceResultDataCorrupted, TEXT("Voice Data Corrupted"))
249   Вызывает SteamResultCase(k_EVoiceResultRestricted, TEXT("Voice Restricted"))
250   Вызывает SteamResultCase(k_EVoiceResultUnsupportedCodec, TEXT("Voice Unsupported Codec"))
252   Ветка default
253     Записывает в ReturnVal значение FString::Printf(TEXT("Unknown EVoiceResult result: %i (check Steam SDK)"), (int32)Result)
254     Выходит из ближайшего цикла или switch — break;
255 Операция — ;
256 Операция — #undef SteamResultCase
258 Возвращает ReturnVal
```

<a id="sym-556682"></a>

## SteamConnectionResult

Plugins/Online/OnlineSubsystemSteam/Source/Private/SteamUtilities.cpp, строка 266 · function

```
EOnlineServerConnectionStatus::Type SteamConnectionResult(const EResult Result)
```

AST · строки 266–308

```
268 Выбор ветви — switch (Result)
270   Ветка k_EResultAdministratorOK
271   Ветка k_EResultOK
272     Возвращает EOnlineServerConnectionStatus::Connected
274   Ветка k_EResultNoConnection
275     Возвращает EOnlineServerConnectionStatus::NoNetworkConnection
277   Ветка k_EResultInvalidPassword
278   Ветка k_EResultNotLoggedOn
279   Ветка k_EResultAccessDenied
280   Ветка k_EResultBanned
281   Ветка k_EResultAccountNotFound
282   Ветка k_EResultInvalidSteamID
283   Ветка k_EResultRevoked
284   Ветка k_EResultExpired
285   Ветка k_EResultAlreadyRedeemed
286   Ветка k_EResultBlocked
287   Ветка k_EResultIgnored
288   Ветка k_EResultAccountDisabled
289   Ветка k_EResultAccountNotFeatured
290   Ветка k_EResultInsufficientPrivilege
291     Возвращает EOnlineServerConnectionStatus::InvalidUser
293   Ветка k_EResultLogonSessionReplaced
294   Ветка k_EResultRemoteDisconnect
295   Ветка k_EResultLoggedInElsewhere
296     Возвращает EOnlineServerConnectionStatus::DuplicateLoginDetected
298   Ветка k_EResultInvalidProtocolVer
299   Ветка k_EResultContentVersion
300     Возвращает EOnlineServerConnectionStatus::UpdateRequired
302   Ветка k_EResultBusy
303     Возвращает EOnlineServerConnectionStatus::ServersTooBusy
305   Ветка default
306     Возвращает EOnlineServerConnectionStatus::ServiceUnavailable
```

<a id="sym-556683"></a>

## SteamResultString

Plugins/Online/OnlineSubsystemSteam/Source/Private/SteamUtilities.h, строка 26 · prototype

```
FString SteamResultString(EResult Result)
```

[Разбор связанной реализации](symbols-0557.md#sym-556676)

Комментарий исходника

```
Takes a Steam EResult value, and converts it into a string (with extra debug info)

@param Result	The EResult value to convert to a string
@return the converted string for the given result
```

<a id="sym-556684"></a>

## SteamChatMemberStateChangeString

Plugins/Online/OnlineSubsystemSteam/Source/Private/SteamUtilities.h, строка 34 · prototype

```
FString SteamChatMemberStateChangeString(EChatMemberStateChange StateChange)
```

[Разбор связанной реализации](symbols-0557.md#sym-556678)

Комментарий исходника

```
Takes a Steam EChatMemberStateChange value, and converts it into a string (with extra debug info)

@param StateChange	The EChatMemberStateChange value to convert to a string
@return the converted string for the given state change
```

<a id="sym-556685"></a>

## SteamChatRoomEnterResponseString

Plugins/Online/OnlineSubsystemSteam/Source/Private/SteamUtilities.h, строка 42 · prototype

```
FString SteamChatRoomEnterResponseString(EChatRoomEnterResponse Response)
```

[Разбор связанной реализации](symbols-0557.md#sym-556677)

Комментарий исходника

```
Takes a Steam EChatRoomEnterResponse value, and converts it into a string (with extra debug info)

@param Response	The EChatRoomEnterResponse value to convert to a string
@return the converted string for the given response
```

<a id="sym-556686"></a>

## SteamMatchMakingServerResponseString

Plugins/Online/OnlineSubsystemSteam/Source/Private/SteamUtilities.h, строка 50 · prototype

```
FString SteamMatchMakingServerResponseString(EMatchMakingServerResponse Response)
```

[Разбор связанной реализации](symbols-0557.md#sym-556679)

Комментарий исходника

```
Takes a Steam EMatchMakingServerResponse value, and converts it into a string (with extra debug info)

@param Response	The EMatchMakingServerResponse value to convert to a string
@return the converted string for the given response
```

<a id="sym-556687"></a>

## SteamP2PConnectError

Plugins/Online/OnlineSubsystemSteam/Source/Private/SteamUtilities.h, строка 57 · prototype

```
FString SteamP2PConnectError(EP2PSessionError InError)
```

[Разбор связанной реализации](symbols-0557.md#sym-556680)

Комментарий исходника

```
Converts a Steam EP2PSessionError value to a readable/descriptive string
@param InError	The EP2PSessionError value to convert to a string
@return the converted string for the given error
```

<a id="sym-556688"></a>

## SteamVoiceResult

Plugins/Online/OnlineSubsystemSteam/Source/Private/SteamUtilities.h, строка 64 · prototype

```
FString SteamVoiceResult(EVoiceResult Result)
```

[Разбор связанной реализации](symbols-0557.md#sym-556681)

Комментарий исходника

```
Converts a Steam EVoiceResult value to a readable/descriptive string
@param Result	The EVoiceResult value to convert to a string
@return the converted string for the given error
```

<a id="sym-556689"></a>

## SteamConnectionResult

Plugins/Online/OnlineSubsystemSteam/Source/Private/SteamUtilities.h, строка 71 · prototype

```
EOnlineServerConnectionStatus::Type SteamConnectionResult(const EResult Result)
```

[Разбор связанной реализации](symbols-0557.md#sym-556682)

Комментарий исходника

```
Takes a Steam EResult value, and converts it to an online connection state
@param Result	The EResult value to convert to a connection state
@return the connection state for the given result
```

<a id="sym-556690"></a>

## FVoiceEngineSteam::FVoiceEngineSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoiceEngineSteam.cpp, строка 6 · function

```
FVoiceEngineSteam::FVoiceEngineSteam(IOnlineSubsystem * InSubsystem)
```

AST · строки 6–11

```
6 Инициализирует — : FVoiceEngineImpl(InSubsystem), SteamUserPtr(SteamUser()), SteamFriendsPtr(SteamFriends())
10 Пустое тело функции.
```

<a id="sym-556691"></a>

## FVoiceEngineSteam::~FVoiceEngineSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoiceEngineSteam.cpp, строка 13 · function

```
FVoiceEngineSteam::~FVoiceEngineSteam()
```

AST · строки 13–19

```
15 Если (IsRecording())
17   Вызывает SteamFriendsPtr->SetInGameVoiceSpeaking(SteamUserPtr->GetSteamID(), false)
```

<a id="sym-556692"></a>

## FVoiceEngineSteam::StartRecording

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoiceEngineSteam.cpp, строка 21 · function

```
void FVoiceEngineSteam::StartRecording() const
```

AST · строки 21–35

```
23 Вызывает UE_LOG_ONLINE_VOICEENGINE(VeryVerbose, TEXT("VOIP StartRecording"))
24 Если (GetVoiceCapture().IsValid())
26   Если (!GetVoiceCapture()->Start())
28     Вызывает UE_LOG_ONLINE_VOICEENGINE(Warning, TEXT("Failed to start voice recording"))
30   Иначе
30     Если (SteamFriendsPtr)
32       Вызывает SteamFriendsPtr->SetInGameVoiceSpeaking(SteamUserPtr->GetSteamID(), true)
```

<a id="sym-556693"></a>

## FVoiceEngineSteam::StoppedRecording

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoiceEngineSteam.cpp, строка 37 · function

```
void FVoiceEngineSteam::StoppedRecording() const
```

AST · строки 37–44

```
39 Вызывает UE_LOG_ONLINE_VOICEENGINE(VeryVerbose, TEXT("VOIP StoppedRecording"))
40 Если (SteamFriendsPtr)
42   Вызывает SteamFriendsPtr->SetInGameVoiceSpeaking(SteamUserPtr->GetSteamID(), false)
```

<a id="sym-556694"></a>

## FVoiceEngineSteam::StartRecording

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoiceEngineSteam.h, строка 23 · prototype

```
void FVoiceEngineSteam::StartRecording() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556692)

Комментарий исходника

```
Start capturing voice data
```

<a id="sym-556695"></a>

## FVoiceEngineSteam::StoppedRecording

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoiceEngineSteam.h, строка 26 · prototype

```
void FVoiceEngineSteam::StoppedRecording() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556693)

Комментарий исходника

```
Called when "last half second" is over
```

<a id="sym-556696"></a>

## FVoiceEngineSteam::FVoiceEngineSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoiceEngineSteam.h, строка 39 · prototype

```
FVoiceEngineSteam::FVoiceEngineSteam(IOnlineSubsystem * InSubsystem)
```

[Разбор связанной реализации](symbols-0557.md#sym-556690)

<a id="sym-556697"></a>

## FVoiceEngineSteam::~FVoiceEngineSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoiceEngineSteam.h, строка 40 · prototype

```
FVoiceEngineSteam::~FVoiceEngineSteam()
```

[Разбор связанной реализации](symbols-0557.md#sym-556691)

<a id="sym-556698"></a>

## FOnlineVoiceSteam::FOnlineVoiceSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoiceInterfaceSteam.h, строка 21 · function

```
FOnlineVoiceSteam::FOnlineVoiceSteam(class IOnlineSubsystem * InOnlineSubsystem)
```

AST · строки 21–25

```
21 Инициализирует — : FOnlineVoiceImpl(InOnlineSubsystem)
24 Вызывает check(InOnlineSubsystem)
```

<a id="sym-556699"></a>

## FOnlineVoiceSteam::CreateVoiceEngine

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoiceInterfaceSteam.h, строка 27 · function

```
IVoiceEnginePtr FOnlineVoiceSteam::CreateVoiceEngine()
```

AST · строки 27–30

```
29 Возвращает MakeShareable(new FVoiceEngineSteam(OnlineSubsystem))
```

<a id="sym-556700"></a>

## FOnlineVoiceSteam::~FOnlineVoiceSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoiceInterfaceSteam.h, строка 33 · function

```
FOnlineVoiceSteam::~FOnlineVoiceSteam()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-556701"></a>

## FVoicePacketSteam::FVoicePacketSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoicePacketSteam.cpp, строка 8 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FVoicePacketSteam::FVoicePacketSteam(const FVoicePacketSteam & Other)
```

AST · строки 8–18

```
8 Инициализирует — : FVoicePacket(Other)
11 Записывает в Sender значение Other.Sender
12 Записывает в Length значение Other.Length
15 Вызывает Buffer.Empty(Other.Length)
16 Вызывает Buffer.AddUninitialized(Other.Length)
17 Вызывает FMemory::Memcpy(Buffer.GetData(), Other.Buffer.GetData(), Other.Length)
```

<a id="sym-556702"></a>

## FVoicePacketSteam::GetTotalPacketSize

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoicePacketSteam.cpp, строка 20 · function

```
uint16 FVoicePacketSteam::GetTotalPacketSize()
```

AST · строки 20–23

```
22 Возвращает Sender->GetSize() + sizeof(Length) + Length
```

<a id="sym-556703"></a>

## FVoicePacketSteam::GetBufferSize

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoicePacketSteam.cpp, строка 25 · function

```
uint16 FVoicePacketSteam::GetBufferSize()
```

AST · строки 25–28

```
27 Возвращает Length
```

<a id="sym-556704"></a>

## FVoicePacketSteam::GetSender

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoicePacketSteam.cpp, строка 30 · function

```
FUniqueNetIdPtr FVoicePacketSteam::GetSender()
```

AST · строки 30–33

```
32 Возвращает Sender
```

<a id="sym-556705"></a>

## FVoicePacketSteam::Serialize

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoicePacketSteam.cpp, строка 35 · function

```
void FVoicePacketSteam::Serialize(class FArchive & Ar)
```

AST · строки 35–64

```
38 Если (Ar.IsLoading())
40   Объявляет — uint64 SenderUID;
41   Операция — Ar << SenderUID
42   Записывает в Sender значение FUniqueNetIdSteam::Create(SenderUID)
43   Операция — Ar << Length
45   Если (Length <= MAX_VOICE_DATA_SIZE)
47     Вызывает Buffer.Empty(Length)
48     Вызывает Buffer.AddUninitialized(Length)
49     Вызывает Ar.Serialize(Buffer.GetData(), Length)
51   Иначе
53     Записывает в Length значение 0
56 Иначе
58   Операция — Ar << *(uint64*)Sender->GetBytes()
59   Операция — Ar << Length
62   Вызывает Ar.Serialize(Buffer.GetData(), Length)
```

<a id="sym-556706"></a>

## FVoicePacketSteam::FVoicePacketSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoicePacketSteam.h, строка 23 · function

```
FVoicePacketSteam::FVoicePacketSteam()
```

AST · строки 23–28

```
23 Инициализирует — : Sender(NULL), Length(0)
27 Вызывает Buffer.Empty(MAX_VOICE_DATA_SIZE)
```

<a id="sym-556707"></a>

## FVoicePacketSteam::~FVoicePacketSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoicePacketSteam.h, строка 31 · function

```
FVoicePacketSteam::~FVoicePacketSteam()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-556708"></a>

## FVoicePacketSteam::FVoicePacketSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoicePacketSteam.h, строка 40 · prototype

```
FVoicePacketSteam::FVoicePacketSteam(const FVoicePacketSteam & Other)
```

[Разбор связанной реализации](symbols-0557.md#sym-556701)

Комментарий исходника

```
Copies another packet

@param Other packet to copy
```

<a id="sym-556709"></a>

## FVoicePacketSteam::GetTotalPacketSize

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoicePacketSteam.h, строка 43 · prototype

```
uint16 FVoicePacketSteam::GetTotalPacketSize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556702)

Комментарий исходника

```
~ Begin FVoicePacket interface
```

<a id="sym-556710"></a>

## FVoicePacketSteam::GetBufferSize

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoicePacketSteam.h, строка 44 · prototype

```
uint16 FVoicePacketSteam::GetBufferSize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556703)

<a id="sym-556711"></a>

## FVoicePacketSteam::GetSender

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoicePacketSteam.h, строка 45 · prototype

```
FUniqueNetIdPtr FVoicePacketSteam::GetSender()
```

[Разбор связанной реализации](symbols-0557.md#sym-556704)

<a id="sym-556712"></a>

## FVoicePacketSteam::IsReliable

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoicePacketSteam.h, строка 46 · function

```
bool FVoicePacketSteam::IsReliable()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-556713"></a>

## FVoicePacketSteam::Serialize

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoicePacketSteam.h, строка 47 · prototype

```
void FVoicePacketSteam::Serialize(class FArchive & Ar)
```

[Разбор связанной реализации](symbols-0557.md#sym-556705)

<a id="sym-556714"></a>

## FVoiceDataSteam::FVoiceDataSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoicePacketSteam.h, строка 66 · function

```
FVoiceDataSteam::FVoiceDataSteam()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-556715"></a>

## FVoiceDataSteam::~FVoiceDataSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/VoicePacketSteam.h, строка 67 · function

```
FVoiceDataSteam::~FVoiceDataSteam()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-556716"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineAuthInterfaceUtilsSteam.h, строка 32 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnSteamAuthFailure,const class FUniqueNetId &)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSteamAuthFailure,const class FUniqueNetId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-556717"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineAuthInterfaceUtilsSteam.h, строка 38 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSteamAuthResult,const class FUniqueNetId &,bool)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSteamAuthResult,const class FUniqueNetId &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-556718"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineAuthInterfaceUtilsSteam.h, строка 45 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnSteamAuthResultWithCode,const class FUniqueNetId &,bool,ESteamAuthResponseCode)
```

Явное объявление · строки 45–45

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSteamAuthResultWithCode,const class FUniqueNetId &,bool,ESteamAuthResponseCode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-556719"></a>

## FOnlineAuthUtilsSteam::~FOnlineAuthUtilsSteam

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineAuthInterfaceUtilsSteam.h, строка 53 · function

```
FOnlineAuthUtilsSteam::~FOnlineAuthUtilsSteam()
```

AST · строки 53–58

```
55 Вызывает OverrideFailureDelegate.Unbind()
56 Вызывает OnAuthenticationResultDelegate.Unbind()
57 Вызывает OnAuthenticationResultWithCodeDelegate.Unbind()
```

<a id="sym-556720"></a>

## FOnlineAuthUtilsSteam::IsSteamAuthEnabled

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineAuthInterfaceUtilsSteam.h, строка 67 · prototype

```
bool FOnlineAuthUtilsSteam::IsSteamAuthEnabled() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555795)

Комментарий исходника

```
Checks to see if Steam Authentication is enabled due to being defined
in any PacketHandlerComponent list.

@return the true if SteamAuth is enabled.
```

<a id="sym-556721"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineEncryptedAppTicketInterfaceSteam.h, строка 32 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnEncryptedAppTicketResponse,bool,int32)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEncryptedAppTicketResponse,bool,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-556722"></a>

## FOnlineEncryptedAppTicketSteam::~FOnlineEncryptedAppTicketSteam

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineEncryptedAppTicketInterfaceSteam.h, строка 39 · prototype

```
UE_API FOnlineEncryptedAppTicketSteam::~FOnlineEncryptedAppTicketSteam()
```

[Разбор связанной реализации](symbols-0556.md#sym-555828)

<a id="sym-556723"></a>

## FOnlineEncryptedAppTicketSteam::OnAPICallComplete

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineEncryptedAppTicketInterfaceSteam.h, строка 47 · prototype

```
void FOnlineEncryptedAppTicketSteam::OnAPICallComplete(bool bEncryptedDataAvailable,int32 ResultCode)
```

[Разбор связанной реализации](symbols-0556.md#sym-555830)

Комментарий исходника

```
Callback function informed of a result of the latest successful call to RequestEncryptedAppTicket.

@param bEncryptedDataAvailable - True if function call was a success and the data is available, else false.
@param ResultCode - Steam API EResult code describing the result of the API call.
```

<a id="sym-556724"></a>

## FOnlineEncryptedAppTicketSteam::RequestEncryptedAppTicket

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineEncryptedAppTicketInterfaceSteam.h, строка 60 · prototype

```
UE_API bool FOnlineEncryptedAppTicketSteam::RequestEncryptedAppTicket(void * DataToEncrypt,int SizeOfDataToEncrypt)
```

[Разбор связанной реализации](symbols-0556.md#sym-555829)

Комментарий исходника

```
Requests data encrypting with Steam Encrypted Application ticket API.

The encryption key used is the one configured on the App Admin page for your app on Steam portal.
There can only be one data encrypting request pending, and this call is subject to a 60 second rate limit.

@param DataToEncrypt - Data to encrypt.
@param SizeOfDataToEncrypt - Length of data to encrypt.
@return True on success, false on failure.
```

<a id="sym-556725"></a>

## FOnlineEncryptedAppTicketSteam::GetEncryptedAppTicket

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineEncryptedAppTicketInterfaceSteam.h, строка 69 · prototype

```
UE_API bool FOnlineEncryptedAppTicketSteam::GetEncryptedAppTicket(TArray<uint8> & OutEncryptedData)
```

[Разбор связанной реализации](symbols-0556.md#sym-555831)

Комментарий исходника

```
Retrieve encrypted data once it's available.

@param OutEncryptedData - Upon successful call, contains the encrypted application ticket data.
@return True if the function call was successful, otherwise false.
@warning Only call this after OnDataEncryptResultDelegate has reported the data to be available.
```

<a id="sym-556726"></a>

## FOnlineEncryptedAppTicketSteam::Exec_Dev

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineEncryptedAppTicketInterfaceSteam.h, строка 76 · prototype

```
UE_API bool FOnlineEncryptedAppTicketSteam::Exec_Dev(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0556.md#sym-555832)

Комментарий исходника

```
FSelfRegisteringExec
```

<a id="sym-556727"></a>

## FOnlinePingInterfaceSteam::FOnlinePingInterfaceSteam

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePingInterfaceSteam.h, строка 14 · function

```
FOnlinePingInterfaceSteam::FOnlinePingInterfaceSteam(class FOnlineSubsystemSteam * InSubsystem)
```

AST · строки 14–17

```
14 Инициализирует — : Subsystem(InSubsystem)
16 Пустое тело функции.
```

<a id="sym-556728"></a>

## FOnlinePingInterfaceSteam::~FOnlinePingInterfaceSteam

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePingInterfaceSteam.h, строка 19 · function

```
FOnlinePingInterfaceSteam::~FOnlinePingInterfaceSteam()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-556729"></a>

## FOnlinePingInterfaceSteam::IsUsingP2PRelays

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePingInterfaceSteam.h, строка 31 · prototype

```
bool FOnlinePingInterfaceSteam::IsUsingP2PRelays() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-556730"></a>

## FOnlinePingInterfaceSteam::GetHostPingData

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePingInterfaceSteam.h, строка 40 · prototype

```
FString FOnlinePingInterfaceSteam::GetHostPingData() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-556731"></a>

## FOnlinePingInterfaceSteam::GetPingFromHostData

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePingInterfaceSteam.h, строка 50 · prototype

```
int32 FOnlinePingInterfaceSteam::GetPingFromHostData(const FString & HostPingStr) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-556732"></a>

## FOnlinePingInterfaceSteam::IsRecalculatingPing

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePingInterfaceSteam.h, строка 60 · prototype

```
bool FOnlinePingInterfaceSteam::IsRecalculatingPing() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-556733"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 45 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnOffersUpdated,TArray<FString>,TArray<FOnlineStoreOfferRef>)
```

Явное объявление · строки 45–45

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOffersUpdated,TArray<FString>,TArray<FOnlineStoreOfferRef>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-556734"></a>

## ISteamPurchasingServerLink::~ISteamPurchasingServerLink

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 52 · prototype

```
ISteamPurchasingServerLink::~ISteamPurchasingServerLink()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-556735"></a>

## ISteamPurchasingServerLink::InitiateTransaction

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 59 · prototype

```
void ISteamPurchasingServerLink::InitiateTransaction(const FUniqueNetId & UserId,TArray<FSteamPurchaseDef> Mtxns,const FOnPurchaseCheckoutComplete & Delegate)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-556736"></a>

## ISteamPurchasingServerLink::FinalizePurchase

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 72 · function

```
void ISteamPurchasingServerLink::FinalizePurchase(const FUniqueNetId & UserId,const FString & ReceiptId)
```

Текст тела в диапазоне Ctags · строки 72–74

```
73 Строка реализации — UE_LOG_ONLINE_PURCHASE(Error, TEXT("FinalizePurchase called but server link does not override!"))
```

<a id="sym-556737"></a>

## ISteamPurchasingServerLink::FinalizeReceiptValidationInfo

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 80 · function

```
void ISteamPurchasingServerLink::FinalizeReceiptValidationInfo(const FUniqueNetId & UserId,FString & InReceiptValidationInfo,const FOnFinalizeReceiptValidationInfoComplete & Delegate)
```

Текст тела в диапазоне Ctags · строки 80–82

```
81 Строка реализации — UE_LOG_ONLINE_PURCHASE(Error, TEXT("FinalizeReceiptValidationInfo called but server link does not override!"))
```

<a id="sym-556738"></a>

## FOnlinePurchaseSteam::FOnlinePurchaseSteam

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 105 · prototype

```
FOnlinePurchaseSteam::FOnlinePurchaseSteam(FOnlineSubsystemSteam * InSteamSubsystem)
```

[Разбор связанной реализации](symbols-0557.md#sym-556093)

<a id="sym-556739"></a>

## FOnlinePurchaseSteam::~FOnlinePurchaseSteam

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 106 · prototype

```
FOnlinePurchaseSteam::~FOnlinePurchaseSteam()
```

[Разбор связанной реализации](symbols-0557.md#sym-556094)

<a id="sym-556740"></a>

## FOnlinePurchaseSteam::IsAllowedToPurchase

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 110 · prototype

```
bool FOnlinePurchaseSteam::IsAllowedToPurchase(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0557.md#sym-556095)

Комментарий исходника

```
~ Begin IOnlinePurchase Interface
```

<a id="sym-556741"></a>

## FOnlinePurchaseSteam::IsAllowedToPurchase

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 111 · prototype

```
bool FOnlinePurchaseSteam::IsAllowedToPurchase(const FUniqueNetId & UserId,FOnlineError & Error)
```

[Разбор связанной реализации](symbols-0557.md#sym-556096)

<a id="sym-556742"></a>

## FOnlinePurchaseSteam::Checkout

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 112 · prototype

```
void FOnlinePurchaseSteam::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseCheckoutComplete & Delegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556097)

<a id="sym-556743"></a>

## FOnlinePurchaseSteam::Checkout

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 113 · prototype

```
void FOnlinePurchaseSteam::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseReceiptlessCheckoutComplete & Delegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556099)

<a id="sym-556744"></a>

## FOnlinePurchaseSteam::FinalizePurchase

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 114 · prototype

```
void FOnlinePurchaseSteam::FinalizePurchase(const FUniqueNetId & UserId,const FString & ReceiptId)
```

[Разбор связанной реализации](symbols-0557.md#sym-556101)

<a id="sym-556745"></a>

## FOnlinePurchaseSteam::RedeemCode

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 115 · prototype

```
void FOnlinePurchaseSteam::RedeemCode(const FUniqueNetId & UserId,const FRedeemCodeRequest & RedeemCodeRequest,const FOnPurchaseRedeemCodeComplete & Delegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556102)

<a id="sym-556746"></a>

## FOnlinePurchaseSteam::QueryReceipts

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 116 · prototype

```
void FOnlinePurchaseSteam::QueryReceipts(const FUniqueNetId & UserId,bool bRestoreReceipts,const FOnQueryReceiptsComplete & Delegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556104)

<a id="sym-556747"></a>

## FOnlinePurchaseSteam::GetReceipts

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 117 · prototype

```
void FOnlinePurchaseSteam::GetReceipts(const FUniqueNetId & UserId,TArray<FPurchaseReceipt> & OutReceipts) const
```

[Разбор связанной реализации](symbols-0557.md#sym-556105)

<a id="sym-556748"></a>

## FOnlinePurchaseSteam::FinalizeReceiptValidationInfo

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 118 · prototype

```
void FOnlinePurchaseSteam::FinalizeReceiptValidationInfo(const FUniqueNetId & UserId,FString & InReceiptValidationInfo,const FOnFinalizeReceiptValidationInfoComplete & Delegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556106)

<a id="sym-556749"></a>

## FOnlinePurchaseSteam::RegisterServerLink

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 121 · prototype

```
void FOnlinePurchaseSteam::RegisterServerLink(TSharedRef<ISteamPurchasingServerLink> InServerLink)
```

[Разбор связанной реализации](symbols-0557.md#sym-556107)

<a id="sym-556750"></a>

## FOnlinePurchaseSteam::GetStoreCategories

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 123 · prototype

```
void FOnlinePurchaseSteam::GetStoreCategories(TArray<FOnlineStoreCategory> & OutCategories) const
```

[Разбор связанной реализации](symbols-0557.md#sym-556109)

<a id="sym-556751"></a>

## FOnlinePurchaseSteam::GetStoreOffers

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 124 · prototype

```
void FOnlinePurchaseSteam::GetStoreOffers(TArray<FOnlineStoreOfferRef> & OutOffers) const
```

[Разбор связанной реализации](symbols-0557.md#sym-556110)

<a id="sym-556752"></a>

## FOnlinePurchaseSteam::GetStoreOffer

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 125 · prototype

```
TSharedPtr<FOnlineStoreOffer> FOnlinePurchaseSteam::GetStoreOffer(const FUniqueOfferId & OfferId) const
```

[Разбор связанной реализации](symbols-0557.md#sym-556111)

<a id="sym-556753"></a>

## FOnlinePurchaseSteam::OnServerLinkOffersUpdated

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 135 · prototype

```
void FOnlinePurchaseSteam::OnServerLinkOffersUpdated(TArray<FString> Categories,TArray<FOnlineStoreOfferRef> Mtxns)
```

[Разбор связанной реализации](symbols-0557.md#sym-556108)

<a id="sym-556754"></a>

## FSteamPurchasingServerLinkDebug::FSteamPurchasingServerLinkDebug

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 146 · prototype

```
FSteamPurchasingServerLinkDebug::FSteamPurchasingServerLinkDebug()
```

[Разбор связанной реализации](symbols-0557.md#sym-556112)

<a id="sym-556755"></a>

## FSteamPurchasingServerLinkDebug::~FSteamPurchasingServerLinkDebug

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 147 · prototype

```
FSteamPurchasingServerLinkDebug::~FSteamPurchasingServerLinkDebug()
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-556756"></a>

## FSteamPurchasingServerLinkDebug::InitiateTransaction

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlinePurchaseInterfaceSteam.h, строка 149 · prototype

```
void FSteamPurchasingServerLinkDebug::InitiateTransaction(const FUniqueNetId & UserId,TArray<FSteamPurchaseDef> Mtxns,const FOnPurchaseCheckoutComplete & Delegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556113)

<a id="sym-556757"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 52 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnSteamServerLoginCompleted,bool)
```

Явное объявление · строки 52–52

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSteamServerLoginCompleted,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-556758"></a>

## FOnlineSubsystemSteam::FOnlineSubsystemSteam

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 150 · function

```
FOnlineSubsystemSteam::FOnlineSubsystemSteam(FName InInstanceName)
```

AST · строки 150–178

```
150 Инициализирует — : FOnlineSubsystemImpl(STEAM_SUBSYSTEM, InInstanceName), bSteamworksClientInitialized(false), bSteamworksGameServerInitialized(false), bUsingSteamNetworking(false), SteamAppID(0), GameServerGamePort(0), GameServerQueryPort(0), SessionInterface(nullptr), IdentityInterface(nullptr), FriendInterface(nullptr), SharedCloudInterface(nullptr), UserCloudInterface(nullptr), LeaderboardsInterface(nullptr), VoiceInterface(nullptr), bVoiceInterfaceInitialized(false), ExternalUIInterface(nullptr), PresenceInterface(nullptr), AuthInterface(nullptr), AuthInterfaceUtils(nullptr), PingInterface(nullptr), EncryptedAppTicketInterface(nullptr), PurchaseInterface(nullptr), StoreInterface(nullptr), OnlineAsyncTaskThreadRunnable(nullptr), OnlineAsyncTaskThread(nullptr), SteamAPIClientHandle(nullptr), SteamAPIServerHandle(nullptr)
178 Пустое тело функции.
```

<a id="sym-556759"></a>

## FOnlineSubsystemSteam::InitSteamworksClient

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 187 · prototype

```
UE_API bool FOnlineSubsystemSteam::InitSteamworksClient(bool bRelaunchInSteam,int32 SteamAppId)
```

[Разбор связанной реализации](symbols-0557.md#sym-556541)

Комментарий исходника

```
Initialize the client side APIs for Steam 
@return true if the API was initialized successfully, false otherwise
```

<a id="sym-556760"></a>

## FOnlineSubsystemSteam::InitSteamworksServer

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 193 · prototype

```
UE_API bool FOnlineSubsystemSteam::InitSteamworksServer()
```

[Разбор связанной реализации](symbols-0557.md#sym-556542)

Комментарий исходника

```
Initialize the server side APIs for Steam 
@return true if the API was initialized successfully, false otherwise
```

<a id="sym-556761"></a>

## FOnlineSubsystemSteam::ShutdownSteamworks

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 198 · prototype

```
UE_API void FOnlineSubsystemSteam::ShutdownSteamworks()
```

[Разбор связанной реализации](symbols-0557.md#sym-556543)

Комментарий исходника

```
Shutdown the Steam APIs
```

<a id="sym-556762"></a>

## FOnlineSubsystemSteam::QueueAsyncTask

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 204 · prototype

```
UE_API void FOnlineSubsystemSteam::QueueAsyncTask(class FOnlineAsyncTask * AsyncTask)
```

[Разбор связанной реализации](symbols-0557.md#sym-556535)

Комментарий исходника

```
Add an async task onto the task queue for processing
@param AsyncTask - new heap allocated task to process on the async task thread
```

<a id="sym-556763"></a>

## FOnlineSubsystemSteam::QueueAsyncOutgoingItem

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 210 · prototype

```
UE_API void FOnlineSubsystemSteam::QueueAsyncOutgoingItem(class FOnlineAsyncItem * AsyncItem)
```

[Разбор связанной реализации](symbols-0557.md#sym-556536)

Комментарий исходника

```
Add an async task onto the outgoing task queue for processing
@param AsyncItem - new heap allocated task to process on the async task thread
```

<a id="sym-556764"></a>

## FOnlineSubsystemSteam::GetUserCloudEntry

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 221 · prototype

```
UE_API struct FSteamUserCloudData * FOnlineSubsystemSteam::GetUserCloudEntry(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0557.md#sym-556546)

Комментарий исходника

```
**INTERNAL**
Get the metadata related to a given user
This information is only available after calling EnumerateUserFiles

@param UserId the UserId to search for
@return the struct with the metadata about the requested user, will always return a valid struct, creating one if necessary
```

<a id="sym-556765"></a>

## FOnlineSubsystemSteam::ClearUserCloudMetadata

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 234 · prototype

```
UE_API bool FOnlineSubsystemSteam::ClearUserCloudMetadata(const FUniqueNetId & UserId,const FString & Filename)
```

[Разбор связанной реализации](symbols-0557.md#sym-556547)

Комментарий исходника

```
**INTERNAL**
Clear the metadata related to a given user's file on Steam
This information is only available after calling EnumerateUserFiles
It doesn't actually delete any of the actual data on disk

@param UserId the UserId for the file to search for
@param Filename the file to get metadata about
@return the true if the delete was successful, false otherwise
```

<a id="sym-556766"></a>

## FOnlineSubsystemSteam::ClearUserCloudFiles

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 239 · prototype

```
UE_API void FOnlineSubsystemSteam::ClearUserCloudFiles()
```

[Разбор связанной реализации](symbols-0557.md#sym-556548)

Комментарий исходника

```
Clear out all the data related to user cloud storage
```

<a id="sym-556767"></a>

## FOnlineSubsystemSteam::GetInternalLeaderboardsInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 247 · prototype

```
UE_API FOnlineLeaderboardsSteam * FOnlineSubsystemSteam::GetInternalLeaderboardsInterface()
```

[Разбор связанной реализации](symbols-0557.md#sym-556545)

Комментарий исходника

```
**INTERNAL** 
Get the interface for accessing leaderboards/stats

@return pointer for the appropriate class
```

<a id="sym-556768"></a>

## FOnlineSubsystemSteam::~FOnlineSubsystemSteam

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 251 · function

```
FOnlineSubsystemSteam::~FOnlineSubsystemSteam()
```

AST · строки 251–253

```
252 Пустое тело функции.
```

<a id="sym-556769"></a>

## FOnlineSubsystemSteam::GetEncryptedAppTicketInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 255 · prototype

```
UE_API FOnlineEncryptedAppTicketSteamPtr FOnlineSubsystemSteam::GetEncryptedAppTicketInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556509)

<a id="sym-556770"></a>

## FOnlineSubsystemSteam::GetAuthInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 257 · prototype

```
UE_API FOnlineAuthSteamPtr FOnlineSubsystemSteam::GetAuthInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556505)

<a id="sym-556771"></a>

## FOnlineSubsystemSteam::GetAuthInterfaceUtils

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 258 · prototype

```
UE_API FOnlineAuthSteamUtilsPtr FOnlineSubsystemSteam::GetAuthInterfaceUtils() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556506)

<a id="sym-556772"></a>

## FOnlineSubsystemSteam::GetPingInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 260 · prototype

```
UE_API FOnlinePingSteamPtr FOnlineSubsystemSteam::GetPingInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556507)

<a id="sym-556773"></a>

## FOnlineSubsystemSteam::SetPingInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 261 · prototype

```
UE_API void FOnlineSubsystemSteam::SetPingInterface(FOnlinePingSteamPtr InPingInterface)
```

[Разбор связанной реализации](symbols-0557.md#sym-556508)

<a id="sym-556774"></a>

## FOnlineSubsystemSteam::GetSessionInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 265 · prototype

```
UE_API IOnlineSessionPtr FOnlineSubsystemSteam::GetSessionInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556510)

<a id="sym-556775"></a>

## FOnlineSubsystemSteam::GetFriendsInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 266 · prototype

```
UE_API IOnlineFriendsPtr FOnlineSubsystemSteam::GetFriendsInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556511)

<a id="sym-556776"></a>

## FOnlineSubsystemSteam::GetPartyInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 267 · prototype

```
UE_API IOnlinePartyPtr FOnlineSubsystemSteam::GetPartyInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556513)

<a id="sym-556777"></a>

## FOnlineSubsystemSteam::GetGroupsInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 268 · prototype

```
UE_API IOnlineGroupsPtr FOnlineSubsystemSteam::GetGroupsInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556512)

<a id="sym-556778"></a>

## FOnlineSubsystemSteam::GetSharedCloudInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 269 · prototype

```
UE_API IOnlineSharedCloudPtr FOnlineSubsystemSteam::GetSharedCloudInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556514)

<a id="sym-556779"></a>

## FOnlineSubsystemSteam::GetUserCloudInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 270 · prototype

```
UE_API IOnlineUserCloudPtr FOnlineSubsystemSteam::GetUserCloudInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556515)

<a id="sym-556780"></a>

## FOnlineSubsystemSteam::GetLeaderboardsInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 271 · prototype

```
UE_API IOnlineLeaderboardsPtr FOnlineSubsystemSteam::GetLeaderboardsInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556516)

<a id="sym-556781"></a>

## FOnlineSubsystemSteam::GetVoiceInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 272 · prototype

```
UE_API IOnlineVoicePtr FOnlineSubsystemSteam::GetVoiceInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556517)

<a id="sym-556782"></a>

## FOnlineSubsystemSteam::GetExternalUIInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 273 · prototype

```
UE_API IOnlineExternalUIPtr FOnlineSubsystemSteam::GetExternalUIInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556518)

<a id="sym-556783"></a>

## FOnlineSubsystemSteam::GetTimeInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 274 · prototype

```
UE_API IOnlineTimePtr FOnlineSubsystemSteam::GetTimeInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556519)

<a id="sym-556784"></a>

## FOnlineSubsystemSteam::GetIdentityInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 275 · prototype

```
UE_API IOnlineIdentityPtr FOnlineSubsystemSteam::GetIdentityInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556520)

<a id="sym-556785"></a>

## FOnlineSubsystemSteam::GetTitleFileInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 276 · prototype

```
UE_API IOnlineTitleFilePtr FOnlineSubsystemSteam::GetTitleFileInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556521)

<a id="sym-556786"></a>

## FOnlineSubsystemSteam::GetEntitlementsInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 277 · prototype

```
UE_API IOnlineEntitlementsPtr FOnlineSubsystemSteam::GetEntitlementsInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556522)

<a id="sym-556787"></a>

## FOnlineSubsystemSteam::GetStoreV2Interface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 278 · prototype

```
UE_API IOnlineStoreV2Ptr FOnlineSubsystemSteam::GetStoreV2Interface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556530)

<a id="sym-556788"></a>

## FOnlineSubsystemSteam::GetPurchaseInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 279 · prototype

```
UE_API IOnlinePurchasePtr FOnlineSubsystemSteam::GetPurchaseInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556529)

<a id="sym-556789"></a>

## FOnlineSubsystemSteam::GetEventsInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 280 · prototype

```
UE_API IOnlineEventsPtr FOnlineSubsystemSteam::GetEventsInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556523)

<a id="sym-556790"></a>

## FOnlineSubsystemSteam::GetAchievementsInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 281 · prototype

```
UE_API IOnlineAchievementsPtr FOnlineSubsystemSteam::GetAchievementsInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556524)

<a id="sym-556791"></a>

## FOnlineSubsystemSteam::GetSharingInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 282 · prototype

```
UE_API IOnlineSharingPtr FOnlineSubsystemSteam::GetSharingInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556525)

<a id="sym-556792"></a>

## FOnlineSubsystemSteam::GetUserInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 283 · prototype

```
UE_API IOnlineUserPtr FOnlineSubsystemSteam::GetUserInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556526)

<a id="sym-556793"></a>

## FOnlineSubsystemSteam::GetMessageInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 284 · prototype

```
UE_API IOnlineMessagePtr FOnlineSubsystemSteam::GetMessageInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556527)

<a id="sym-556794"></a>

## FOnlineSubsystemSteam::GetPresenceInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 285 · prototype

```
UE_API IOnlinePresencePtr FOnlineSubsystemSteam::GetPresenceInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556528)

<a id="sym-556795"></a>

## FOnlineSubsystemSteam::GetChatInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 286 · prototype

```
UE_API IOnlineChatPtr FOnlineSubsystemSteam::GetChatInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556531)

<a id="sym-556796"></a>

## FOnlineSubsystemSteam::GetStatsInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 287 · prototype

```
UE_API IOnlineStatsPtr FOnlineSubsystemSteam::GetStatsInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556532)

<a id="sym-556797"></a>

## FOnlineSubsystemSteam::GetTurnBasedInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 288 · prototype

```
UE_API IOnlineTurnBasedPtr FOnlineSubsystemSteam::GetTurnBasedInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556533)

<a id="sym-556798"></a>

## FOnlineSubsystemSteam::GetTournamentInterface

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 289 · prototype

```
UE_API IOnlineTournamentPtr FOnlineSubsystemSteam::GetTournamentInterface() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556534)

<a id="sym-556799"></a>

## FOnlineSubsystemSteam::IsLocalPlayer

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 290 · prototype

```
UE_API bool FOnlineSubsystemSteam::IsLocalPlayer(const FUniqueNetId & UniqueId) const
```

[Разбор связанной реализации](symbols-0557.md#sym-556544)

<a id="sym-556800"></a>

## FOnlineSubsystemSteam::Init

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 291 · prototype

```
UE_API bool FOnlineSubsystemSteam::Init()
```

[Разбор связанной реализации](symbols-0557.md#sym-556538)

<a id="sym-556801"></a>

## FOnlineSubsystemSteam::Shutdown

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 292 · prototype

```
UE_API bool FOnlineSubsystemSteam::Shutdown()
```

[Разбор связанной реализации](symbols-0557.md#sym-556539)

<a id="sym-556802"></a>

## FOnlineSubsystemSteam::Exec

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 293 · prototype

```
UE_API bool FOnlineSubsystemSteam::Exec(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0557.md#sym-556550)

<a id="sym-556803"></a>

## FOnlineSubsystemSteam::IsEnabled

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 294 · prototype

```
UE_API bool FOnlineSubsystemSteam::IsEnabled() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556540)

<a id="sym-556804"></a>

## FOnlineSubsystemSteam::GetAppId

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 295 · prototype

```
UE_API FString FOnlineSubsystemSteam::GetAppId() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556551)

<a id="sym-556805"></a>

## FOnlineSubsystemSteam::GetOnlineServiceName

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 296 · prototype

```
UE_API FText FOnlineSubsystemSteam::GetOnlineServiceName() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556552)

<a id="sym-556806"></a>

## FOnlineSubsystemSteam::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 300 · prototype

```
UE_API bool FOnlineSubsystemSteam::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0557.md#sym-556537)

<a id="sym-556807"></a>

## FOnlineSubsystemSteam::IsSteamClientAvailable

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 310 · function

```
bool FOnlineSubsystemSteam::IsSteamClientAvailable()
```

AST · строки 310–313

```
312 Возвращает bSteamworksClientInitialized
```

<a id="sym-556808"></a>

## FOnlineSubsystemSteam::IsSteamServerAvailable

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 322 · function

```
bool FOnlineSubsystemSteam::IsSteamServerAvailable()
```

AST · строки 322–327

```
326 Возвращает bSteamworksGameServerInitialized
```

<a id="sym-556809"></a>

## FOnlineSubsystemSteam::GetSteamAppId

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 332 · function

```
uint32 FOnlineSubsystemSteam::GetSteamAppId() const
```

AST · строки 332–335

```
334 Возвращает SteamAppID
```

<a id="sym-556810"></a>

## FOnlineSubsystemSteam::GetGameServerGamePort

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 340 · function

```
int32 FOnlineSubsystemSteam::GetGameServerGamePort() const
```

AST · строки 340–343

```
342 Возвращает GameServerGamePort
```

<a id="sym-556811"></a>

## FOnlineSubsystemSteam::GetGameServerQueryPort

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 348 · function

```
int32 FOnlineSubsystemSteam::GetGameServerQueryPort() const
```

AST · строки 348–351

```
350 Возвращает GameServerQueryPort
```

<a id="sym-556812"></a>

## FOnlineSubsystemSteam::IsUsingSteamNetworking

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 357 · function

```
bool FOnlineSubsystemSteam::IsUsingSteamNetworking() const
```

AST · строки 357–360

```
359 Возвращает bUsingSteamNetworking
```

<a id="sym-556813"></a>

## FOnlineSubsystemSteam::DEFINE_ONLINE_DELEGATE_ONE_PARAM

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteam.h, строка 366 · prototype

```
FOnlineSubsystemSteam::DEFINE_ONLINE_DELEGATE_ONE_PARAM(OnSteamServerLoginCompleted,bool)
```

[Одноимённые определения макроса](macros.md#macro-435)

Комментарий исходника

```
This delegate fires whenever a steam login has succeeded or failed its async task.
Useful for modules that need to check to see if a user is logged in before running other behavior
```

<a id="sym-556814"></a>

## FOnlineSubsystemSteamModule::FOnlineSubsystemSteamModule

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteamModule.h, строка 21 · function

```
FOnlineSubsystemSteamModule::FOnlineSubsystemSteamModule()
```

AST · строки 21–23

```
22 Инициализирует — : SteamFactory(NULL)
23 Пустое тело функции.
```

<a id="sym-556815"></a>

## FOnlineSubsystemSteamModule::~FOnlineSubsystemSteamModule

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteamModule.h, строка 25 · function

```
FOnlineSubsystemSteamModule::~FOnlineSubsystemSteamModule()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-556816"></a>

## FOnlineSubsystemSteamModule::StartupModule

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteamModule.h, строка 29 · prototype

```
void FOnlineSubsystemSteamModule::StartupModule()
```

[Разбор связанной реализации](symbols-0557.md#sym-556498)

<a id="sym-556817"></a>

## FOnlineSubsystemSteamModule::ShutdownModule

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteamModule.h, строка 30 · prototype

```
void FOnlineSubsystemSteamModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0557.md#sym-556499)

<a id="sym-556818"></a>

## FOnlineSubsystemSteamModule::SupportsDynamicReloading

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteamModule.h, строка 32 · function

```
bool FOnlineSubsystemSteamModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–35

```
34 Возвращает false
```

<a id="sym-556819"></a>

## FOnlineSubsystemSteamModule::SupportsAutomaticShutdown

Plugins/Online/OnlineSubsystemSteam/Source/Public/OnlineSubsystemSteamModule.h, строка 37 · function

```
bool FOnlineSubsystemSteamModule::SupportsAutomaticShutdown()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–40

```
39 Возвращает false
```

<a id="sym-556820"></a>

## FOnlineAsyncTaskManagerTencent::FOnlineAsyncTaskManagerTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 16 · function

```
FOnlineAsyncTaskManagerTencent::FOnlineAsyncTaskManagerTencent()
```

AST · строки 16–22

```
17 Инициализирует — : Subsystem(nullptr)
19 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
20   Вызывает RegisterRailEvents()
```

<a id="sym-556821"></a>

## FOnlineAsyncTaskManagerTencent::FOnlineAsyncTaskManagerTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 25 · function

```
FOnlineAsyncTaskManagerTencent::FOnlineAsyncTaskManagerTencent(class FOnlineSubsystemTencent * InSubsystem)
```

AST · строки 25–31

```
26 Инициализирует — : Subsystem(InSubsystem)
28 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
29   Вызывает RegisterRailEvents()
```

<a id="sym-556822"></a>

## FOnlineAsyncTaskManagerTencent::~FOnlineAsyncTaskManagerTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 33 · function

```
FOnlineAsyncTaskManagerTencent::~FOnlineAsyncTaskManagerTencent()
```

AST · строки 33–38

```
35 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
36   Вызывает UnregisterRailEvents()
```

<a id="sym-556823"></a>

## FOnlineAsyncTaskManagerTencent::OnlineTick

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 40 · function

```
void FOnlineAsyncTaskManagerTencent::OnlineTick()
```

AST · строки 40–52

```
42 Вызывает check(Subsystem)
43 Вызывает check(FPlatformTLS::GetCurrentThreadId() == OnlineThreadId || !FPlatformProcess::SupportsMultithreading())
45 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
46   Объявляет — RailSdkWrapper& RailSDK = RailSdkWrapper::Get();
47   Если (RailSDK.IsInitialized())
49     Вызывает RailSDK.RailFireEvents()
```

<a id="sym-556824"></a>

## FOnlineAsyncTaskManagerTencent::RegisterRailEvents

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 56 · function

```
void FOnlineAsyncTaskManagerTencent::RegisterRailEvents()
```

AST · строки 56–134

```
58 Объявляет — RailSdkWrapper& RailSDK = RailSdkWrapper::Get();
59 Если (RailSDK.IsInitialized())
66   Вызывает RegisteredRailEvents.Add(rail::kRailEventSystemStateChanged)
73   Вызывает RegisteredRailEvents.Add(rail::kRailEventFriendsAddFriendResult)
75   Вызывает RegisteredRailEvents.Add(rail::kRailEventFriendsFriendsListChanged)
77   Вызывает RegisteredRailEvents.Add(rail::kRailEventFriendsOnlineStateChanged)
79   Вызывает RegisteredRailEvents.Add(rail::kRailEventFriendsMetadataChanged)
86   Вызывает RegisteredRailEvents.Add(rail::kRailEventShowFloatingWindow)
88   Вызывает RegisteredRailEvents.Add(rail::kRailEventShowFloatingNotifyWindow)
95   Вызывает RegisteredRailEvents.Add(rail::kRailEventUsersNotifyInviter)
97   Вызывает RegisteredRailEvents.Add(rail::kRailEventUsersInviteUsersResult)
99   Вызывает RegisteredRailEvents.Add(rail::kRailEventUsersInviteJoinGameResult)
101   Вызывает RegisteredRailEvents.Add(rail::kRailEventUsersRespondInvitation)
103   Вызывает RegisteredRailEvents.Add(rail::kRailPlatformNotifyEventJoinGameByUser)
109   Вызывает RegisteredRailEvents.Add(rail::kRailEventAssetsAssetsChanged)
116   Вызывает RegisteredRailEvents.Add(rail::kRailEventFriendsGetFriendPlayedGamesResult)
118   Вызывает RegisteredRailEvents.Add(rail::kRailEventUsersGetUsersInfo)
120   Вызывает RegisteredRailEvents.Add(rail::kRailEventUsersCancelInviteResult)
121   Вызывает RegisteredRailEvents.Add(rail::kRailEventFriendsDialogShow)
126   Вызывает RegisteredRailEvents.Add(rail::kRailEventFriendsSetMetadataResult)
127   Вызывает RegisteredRailEvents.Add(rail::kRailEventFriendsGetInviteCommandLine)
129   Перебор — for (auto EventId : RegisteredRailEvents)
131     Вызывает RailSDK.RailRegisterEvent(EventId, this)
```

<a id="sym-556825"></a>

## FOnlineAsyncTaskManagerTencent::UnregisterRailEvents

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 136 · function

```
void FOnlineAsyncTaskManagerTencent::UnregisterRailEvents()
```

AST · строки 136–147

```
138 Объявляет — RailSdkWrapper& RailSDK = RailSdkWrapper::Get();
139 Если (RailSDK.IsInitialized())
141   Перебор — for (auto EventId : RegisteredRailEvents)
143     Вызывает RailSDK.RailUnregisterEvent(EventId, this)
145   Вызывает RegisteredRailEvents.Empty()
```

<a id="sym-556826"></a>

## FOnlineAsyncTaskManagerTencent::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 149 · function

```
void FOnlineAsyncTaskManagerTencent::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

AST · строки 149–221

```
151 Вызывает UE_LOG_ONLINE(Verbose, TEXT("FOnlineAsyncTaskManagerTencent::OnRailEvent EventId: %d Result: %d"), static_cast<uint32>(event_id), param ? param->get_result() : -1)
154 Если ((OnlineThreadId != 0) && (FPlatformTLS::GetCurrentThreadId() != OnlineThreadId))
156   Вызывает UE_LOG_ONLINE(Warning, TEXT("Task ran on thread other than online!"))
159 Выбор ветви — switch (event_id)
161   Ветка rail::kRailEventSystemStateChanged
162     Вызывает OnRailSystemStateChanged(static_cast<rail::rail_event::RailSystemStateChanged*>(param))
163     Выходит из ближайшего цикла или switch — break;
164   Ветка rail::kRailEventShowFloatingWindow
165     Вызывает OnRailShowFloatingWindow(static_cast<rail::rail_event::ShowFloatingWindowResult*>(param))
166     Выходит из ближайшего цикла или switch — break;
167   Ветка rail::kRailEventShowFloatingNotifyWindow
168     Вызывает OnRailShowFloatingNotifyWindow(static_cast<rail::rail_event::ShowNotifyWindow*>(param))
169     Выходит из ближайшего цикла или switch — break;
170   Ветка rail::kRailEventFriendsDialogShow
171     Выходит из ближайшего цикла или switch — break;
172   Ветка rail::kRailEventUsersNotifyInviter
173     Вызывает OnRailInviteSentNotification(static_cast<rail::rail_event::RailUsersNotifyInviter*>(param))
174     Выходит из ближайшего цикла или switch — break;
175   Ветка rail::kRailEventUsersInviteUsersResult
176     Вызывает OnRailInviteUsersResult(static_cast<rail::rail_event::RailUsersInviteUsersResult*>(param))
177     Выходит из ближайшего цикла или switch — break;
178   Ветка rail::kRailEventUsersInviteJoinGameResult
179     Вызывает OnRailInviteJoinGameResult(static_cast<rail::rail_event::RailUsersInviteJoinGameResult*>(param))
180     Выходит из ближайшего цикла или switch — break;
181   Ветка rail::kRailEventUsersRespondInvitation
182     Вызывает OnRailFriendsInviteRespondInvitation(static_cast<rail::rail_event::RailUsersRespondInvitation*>(param))
183     Выходит из ближайшего цикла или switch — break;
184   Ветка rail::kRailPlatformNotifyEventJoinGameByUser
185     Вызывает OnRailFriendsJoinGameByUser(static_cast<rail::rail_event::RailPlatformNotifyEventJoinGameByUser*>(param))
186     Выходит из ближайшего цикла или switch — break;
187   Ветка rail::kRailEventAssetsAssetsChanged
188     Вызывает OnRailAssetsChanged(static_cast<rail::rail_event::RailAssetsChanged*>(param))
189     Выходит из ближайшего цикла или switch — break;
190   Ветка rail::kRailEventUsersGetUsersInfo
191     Вызывает OnRailGetUsersInfo(static_cast<rail::rail_event::RailUsersInfoData*>(param))
192     Выходит из ближайшего цикла или switch — break;
193   Ветка rail::kRailEventFriendsGetFriendPlayedGamesResult
194     Вызывает OnRailGetFriendPlayedGamesResult(static_cast<rail::rail_event::RailFriendsQueryFriendPlayedGamesResult*>(param))
195     Выходит из ближайшего цикла или switch — break;
196   Ветка rail::kRailEventFriendsGetInviteCommandLine
197     Вызывает OnRailInviteCommandline(static_cast<rail::rail_event::RailFriendsGetInviteCommandLine*>(param))
198     Выходит из ближайшего цикла или switch — break;
199   Ветка rail::kRailEventUsersCancelInviteResult
200     Вызывает OnRailCancelInviteResult(static_cast<rail::rail_event::RailUsersCancelInviteResult*>(param))
201     Выходит из ближайшего цикла или switch — break;
202   Ветка rail::kRailEventFriendsSetMetadataResult
203     Вызывает OnRailFriendsSetMetadataResult(static_cast<rail::rail_event::RailFriendsSetMetadataResult*>(param))
204     Выходит из ближайшего цикла или switch — break;
205   Ветка rail::kRailEventFriendsAddFriendResult
206     Вызывает OnRailEventFriendsAddFriendResult(static_cast<rail::rail_event::RailFriendsAddFriendResult*>(param))
207     Выходит из ближайшего цикла или switch — break;
208   Ветка rail::kRailEventFriendsFriendsListChanged
209     Вызывает OnRailFriendsListChanged(static_cast<const rail::rail_event::RailFriendsListChanged*>(param))
210     Выходит из ближайшего цикла или switch — break;
211   Ветка rail::kRailEventFriendsOnlineStateChanged
212     Вызывает OnRailFriendsOnlineStateChanged(static_cast<const rail::rail_event::RailFriendsOnlineStateChanged*>(param))
213     Выходит из ближайшего цикла или switch — break;
214   Ветка rail::kRailEventFriendsMetadataChanged
215     Вызывает OnRailFriendsMetadataChanged(static_cast<const rail::rail_event::RailFriendsMetadataChanged*>(param))
216     Выходит из ближайшего цикла или switch — break;
217   Ветка default
218     Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncTaskManagerTencent::OnRailEvent Unhandled Event"))
219     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-556827"></a>

## FOnlineAsyncTaskManagerTencent::OnRailSystemStateChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 223 · function

```
void FOnlineAsyncTaskManagerTencent::OnRailSystemStateChanged(const rail::rail_event::RailSystemStateChanged * param)
```

AST · строки 223–228

```
225 Объявляет — FOnlineAsyncEventRailSystemStateChanged* NewEvent = new FOnlineAsyncEventRailSystemStateChanged(Subsystem, param);
226 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
227 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-556828"></a>

## FOnlineAsyncTaskManagerTencent::OnRailShowFloatingWindow

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 230 · function

```
void FOnlineAsyncTaskManagerTencent::OnRailShowFloatingWindow(const rail::rail_event::ShowFloatingWindowResult * param)
```

AST · строки 230–235

```
232 Объявляет — FOnlineAsyncEventRailShowFloatingWindow* NewEvent = new FOnlineAsyncEventRailShowFloatingWindow(Subsystem, param);
233 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
234 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-556829"></a>

## FOnlineAsyncTaskManagerTencent::OnRailShowFloatingNotifyWindow

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 237 · function

```
void FOnlineAsyncTaskManagerTencent::OnRailShowFloatingNotifyWindow(const rail::rail_event::ShowNotifyWindow * param)
```

AST · строки 237–245

```
239 Если (IModularFeatures::Get().IsModularFeatureAvailable(IOnlinePlayTimeLimit::GetModularFeatureName()))
241   Объявляет — FOnlineAsyncEventRailShowFloatingNotifyWindow* NewEvent = new FOnlineAsyncEventRailShowFloatingNotifyWindow(Subsystem, param);
242   Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
243   Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-556830"></a>

## FOnlineAsyncTaskManagerTencent::OnRailInviteSentNotification

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 247 · function

```
void FOnlineAsyncTaskManagerTencent::OnRailInviteSentNotification(const rail::rail_event::RailUsersNotifyInviter * param)
```

AST · строки 247–252

```
249 Объявляет — FOnlineAsyncEventRailInviteSent* NewEvent = new FOnlineAsyncEventRailInviteSent(Subsystem, param);
250 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
251 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-556831"></a>

## FOnlineAsyncTaskManagerTencent::OnRailInviteUsersResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 254 · function

```
void FOnlineAsyncTaskManagerTencent::OnRailInviteUsersResult(const rail::rail_event::RailUsersInviteUsersResult * param)
```

AST · строки 254–259

```
256 Объявляет — FOnlineAsyncEventRailInviteSentEx* NewEvent = new FOnlineAsyncEventRailInviteSentEx(Subsystem, param);
257 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
258 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-556832"></a>

## FOnlineAsyncTaskManagerTencent::OnRailInviteJoinGameResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 261 · function

```
void FOnlineAsyncTaskManagerTencent::OnRailInviteJoinGameResult(const rail::rail_event::RailUsersInviteJoinGameResult * param)
```

AST · строки 261–266

```
263 Объявляет — FOnlineAsyncEventRailJoinGameResult* NewEvent = new FOnlineAsyncEventRailJoinGameResult(Subsystem, param);
264 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
265 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-556833"></a>

## FOnlineAsyncTaskManagerTencent::OnRailFriendsInviteRespondInvitation

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 268 · function

```
void FOnlineAsyncTaskManagerTencent::OnRailFriendsInviteRespondInvitation(const rail::rail_event::RailUsersRespondInvitation * param)
```

AST · строки 268–273

```
270 Объявляет — FOnlineAsyncEventRailInviteResponse* NewEvent = new FOnlineAsyncEventRailInviteResponse(Subsystem, param);
271 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
272 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-556834"></a>

## FOnlineAsyncTaskManagerTencent::OnRailFriendsJoinGameByUser

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 275 · function

```
void FOnlineAsyncTaskManagerTencent::OnRailFriendsJoinGameByUser(const rail::rail_event::RailPlatformNotifyEventJoinGameByUser * param)
```

AST · строки 275–280

```
277 Объявляет — FOnlineAsyncEventRailJoinGameByUser* NewEvent = new FOnlineAsyncEventRailJoinGameByUser(Subsystem, param);
278 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
279 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-556835"></a>

## FOnlineAsyncTaskManagerTencent::OnRailAssetsChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 282 · function

```
void FOnlineAsyncTaskManagerTencent::OnRailAssetsChanged(const rail::rail_event::RailAssetsChanged * param)
```

AST · строки 282–287

```
284 Объявляет — FOnlineAsyncEventRailAssetsChanged* NewEvent = new FOnlineAsyncEventRailAssetsChanged(Subsystem, param);
285 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
286 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-556836"></a>

## FOnlineAsyncTaskManagerTencent::OnRailGetUsersInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 289 · function

```
void FOnlineAsyncTaskManagerTencent::OnRailGetUsersInfo(const rail::rail_event::RailUsersInfoData * param)
```

AST · строки 289–292

```
291 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskManagerTencent::OnRailGetUsersInfo NOOP %s"), *LexToString(param ? param->get_result() : rail::RailResult::kErrorUnknown))
```

<a id="sym-556837"></a>

## FOnlineAsyncTaskManagerTencent::OnRailGetFriendPlayedGamesResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 294 · function

```
void FOnlineAsyncTaskManagerTencent::OnRailGetFriendPlayedGamesResult(const rail::rail_event::RailFriendsQueryFriendPlayedGamesResult * param)
```

AST · строки 294–297

```
296 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskManagerTencent::OnRailGetFriendPlayedGamesResult NOOP %s"), *LexToString(param ? param->get_result() : rail::RailResult::kErrorUnknown))
```

<a id="sym-556838"></a>

## FOnlineAsyncTaskManagerTencent::OnRailInviteCommandline

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 299 · function

```
void FOnlineAsyncTaskManagerTencent::OnRailInviteCommandline(const rail::rail_event::RailFriendsGetInviteCommandLine * param)
```

AST · строки 299–302

```
301 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskManagerTencent::OnRailInviteCommandline NOOP %s"), *LexToString(param ? param->get_result() : rail::RailResult::kErrorUnknown))
```

<a id="sym-556839"></a>

## FOnlineAsyncTaskManagerTencent::OnRailCancelInviteResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 304 · function

```
void FOnlineAsyncTaskManagerTencent::OnRailCancelInviteResult(const rail::rail_event::RailUsersCancelInviteResult * param)
```

AST · строки 304–307

```
306 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskManagerTencent::OnRailCancelInviteResult NOOP %s"), *LexToString(param ? param->get_result() : rail::RailResult::kErrorUnknown))
```

<a id="sym-556840"></a>

## FOnlineAsyncTaskManagerTencent::OnRailFriendsSetMetadataResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 309 · function

```
void FOnlineAsyncTaskManagerTencent::OnRailFriendsSetMetadataResult(const rail::rail_event::RailFriendsSetMetadataResult * param)
```

AST · строки 309–312

```
311 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskManagerTencent::OnRailFriendsSetMetadataResult NOOP %s"), *LexToString(param ? param->get_result() : rail::RailResult::kErrorUnknown))
```

<a id="sym-556841"></a>

## FOnlineAsyncTaskManagerTencent::OnRailEventFriendsAddFriendResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 314 · function

```
void FOnlineAsyncTaskManagerTencent::OnRailEventFriendsAddFriendResult(const rail::rail_event::RailFriendsAddFriendResult * param)
```

AST · строки 314–317

```
316 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskManagerTencent::OnRailEventFriendsAddFriendResult NOOP %s"), *LexToString(param ? param->get_result() : rail::RailResult::kErrorUnknown))
```

<a id="sym-556842"></a>

## FOnlineAsyncTaskManagerTencent::OnRailFriendsListChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 319 · function

```
void FOnlineAsyncTaskManagerTencent::OnRailFriendsListChanged(const rail::rail_event::RailFriendsListChanged * param)
```

AST · строки 319–324

```
321 Объявляет — FOnlineAsyncEventRailFriendsListChanged* NewEvent = new FOnlineAsyncEventRailFriendsListChanged(Subsystem, param);
322 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
323 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-556843"></a>

## FOnlineAsyncTaskManagerTencent::OnRailFriendsOnlineStateChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 326 · function

```
void FOnlineAsyncTaskManagerTencent::OnRailFriendsOnlineStateChanged(const rail::rail_event::RailFriendsOnlineStateChanged * param)
```

AST · строки 326–331

```
328 Объявляет — FOnlineAsyncEventRailFriendsOnlineStateChanged* NewEvent = new FOnlineAsyncEventRailFriendsOnlineStateChanged(Subsystem, param);
329 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
330 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-556844"></a>

## FOnlineAsyncTaskManagerTencent::OnRailFriendsMetadataChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.cpp, строка 333 · function

```
void FOnlineAsyncTaskManagerTencent::OnRailFriendsMetadataChanged(const rail::rail_event::RailFriendsMetadataChanged * param)
```

AST · строки 333–338

```
335 Объявляет — FOnlineAsyncEventRailFriendsMetadataChanged* NewEvent = new FOnlineAsyncEventRailFriendsMetadataChanged(Subsystem, param);
336 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
337 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-556845"></a>

## FOnlineAsyncTaskManagerTencent::FOnlineAsyncTaskManagerTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 31 · prototype

```
FOnlineAsyncTaskManagerTencent::FOnlineAsyncTaskManagerTencent()
```

[Разбор связанной реализации](symbols-0557.md#sym-556820)

<a id="sym-556846"></a>

## FOnlineAsyncTaskManagerTencent::FOnlineAsyncTaskManagerTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 35 · prototype

```
FOnlineAsyncTaskManagerTencent::FOnlineAsyncTaskManagerTencent(FOnlineSubsystemTencent * InSubsystem)
```

[Разбор связанной реализации](symbols-0557.md#sym-556821)

<a id="sym-556847"></a>

## FOnlineAsyncTaskManagerTencent::~FOnlineAsyncTaskManagerTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 36 · prototype

```
FOnlineAsyncTaskManagerTencent::~FOnlineAsyncTaskManagerTencent()
```

[Разбор связанной реализации](symbols-0557.md#sym-556822)

<a id="sym-556848"></a>

## FOnlineAsyncTaskManagerTencent::OnlineTick

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 44 · prototype

```
void FOnlineAsyncTaskManagerTencent::OnlineTick()
```

[Разбор связанной реализации](symbols-0557.md#sym-556823)

Комментарий исходника

```
** CALL ONLY FROM ONLINE THREAD **
Give the online service a chance to do work
```

<a id="sym-556849"></a>

## FOnlineAsyncTaskManagerTencent::RegisterRailEvents

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 47 · prototype

```
void FOnlineAsyncTaskManagerTencent::RegisterRailEvents()
```

[Разбор связанной реализации](symbols-0557.md#sym-556824)

<a id="sym-556850"></a>

## FOnlineAsyncTaskManagerTencent::UnregisterRailEvents

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 48 · prototype

```
void FOnlineAsyncTaskManagerTencent::UnregisterRailEvents()
```

[Разбор связанной реализации](symbols-0557.md#sym-556825)

<a id="sym-556851"></a>

## FOnlineAsyncTaskManagerTencent::OnRailSystemStateChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 50 · prototype

```
void FOnlineAsyncTaskManagerTencent::OnRailSystemStateChanged(const rail::rail_event::RailSystemStateChanged * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556827)

<a id="sym-556852"></a>

## FOnlineAsyncTaskManagerTencent::OnRailShowFloatingWindow

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 52 · prototype

```
void FOnlineAsyncTaskManagerTencent::OnRailShowFloatingWindow(const rail::rail_event::ShowFloatingWindowResult * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556828)

Комментарий исходника

```
Event notification that any of the floating windows have been opened or closed
```

<a id="sym-556853"></a>

## FOnlineAsyncTaskManagerTencent::OnRailShowFloatingNotifyWindow

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 53 · prototype

```
void FOnlineAsyncTaskManagerTencent::OnRailShowFloatingNotifyWindow(const rail::rail_event::ShowNotifyWindow * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556829)

<a id="sym-556854"></a>

## FOnlineAsyncTaskManagerTencent::OnRailInviteSentNotification

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 54 · prototype

```
void FOnlineAsyncTaskManagerTencent::OnRailInviteSentNotification(const rail::rail_event::RailUsersNotifyInviter * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556830)

<a id="sym-556855"></a>

## FOnlineAsyncTaskManagerTencent::OnRailInviteUsersResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 55 · prototype

```
void FOnlineAsyncTaskManagerTencent::OnRailInviteUsersResult(const rail::rail_event::RailUsersInviteUsersResult * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556831)

<a id="sym-556856"></a>

## FOnlineAsyncTaskManagerTencent::OnRailInviteJoinGameResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 56 · prototype

```
void FOnlineAsyncTaskManagerTencent::OnRailInviteJoinGameResult(const rail::rail_event::RailUsersInviteJoinGameResult * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556832)

<a id="sym-556857"></a>

## FOnlineAsyncTaskManagerTencent::OnRailFriendsInviteRespondInvitation

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 57 · prototype

```
void FOnlineAsyncTaskManagerTencent::OnRailFriendsInviteRespondInvitation(const rail::rail_event::RailUsersRespondInvitation * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556833)

<a id="sym-556858"></a>

## FOnlineAsyncTaskManagerTencent::OnRailFriendsJoinGameByUser

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 58 · prototype

```
void FOnlineAsyncTaskManagerTencent::OnRailFriendsJoinGameByUser(const rail::rail_event::RailPlatformNotifyEventJoinGameByUser * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556834)

<a id="sym-556859"></a>

## FOnlineAsyncTaskManagerTencent::OnRailAssetsChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 59 · prototype

```
void FOnlineAsyncTaskManagerTencent::OnRailAssetsChanged(const rail::rail_event::RailAssetsChanged * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556835)

<a id="sym-556860"></a>

## FOnlineAsyncTaskManagerTencent::OnRailGetUsersInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 60 · prototype

```
void FOnlineAsyncTaskManagerTencent::OnRailGetUsersInfo(const rail::rail_event::RailUsersInfoData * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556836)

<a id="sym-556861"></a>

## FOnlineAsyncTaskManagerTencent::OnRailGetFriendPlayedGamesResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 61 · prototype

```
void FOnlineAsyncTaskManagerTencent::OnRailGetFriendPlayedGamesResult(const rail::rail_event::RailFriendsQueryFriendPlayedGamesResult * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556837)

<a id="sym-556862"></a>

## FOnlineAsyncTaskManagerTencent::OnRailInviteCommandline

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 62 · prototype

```
void FOnlineAsyncTaskManagerTencent::OnRailInviteCommandline(const rail::rail_event::RailFriendsGetInviteCommandLine * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556838)

<a id="sym-556863"></a>

## FOnlineAsyncTaskManagerTencent::OnRailCancelInviteResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 63 · prototype

```
void FOnlineAsyncTaskManagerTencent::OnRailCancelInviteResult(const rail::rail_event::RailUsersCancelInviteResult * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556839)

<a id="sym-556864"></a>

## FOnlineAsyncTaskManagerTencent::OnRailFriendsSetMetadataResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 64 · prototype

```
void FOnlineAsyncTaskManagerTencent::OnRailFriendsSetMetadataResult(const rail::rail_event::RailFriendsSetMetadataResult * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556840)

<a id="sym-556865"></a>

## FOnlineAsyncTaskManagerTencent::OnRailEventFriendsAddFriendResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 65 · prototype

```
void FOnlineAsyncTaskManagerTencent::OnRailEventFriendsAddFriendResult(const rail::rail_event::RailFriendsAddFriendResult * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556841)

<a id="sym-556866"></a>

## FOnlineAsyncTaskManagerTencent::OnRailFriendsListChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 66 · prototype

```
void FOnlineAsyncTaskManagerTencent::OnRailFriendsListChanged(const rail::rail_event::RailFriendsListChanged * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556842)

<a id="sym-556867"></a>

## FOnlineAsyncTaskManagerTencent::OnRailFriendsOnlineStateChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 68 · prototype

```
void FOnlineAsyncTaskManagerTencent::OnRailFriendsOnlineStateChanged(const rail::rail_event::RailFriendsOnlineStateChanged * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556843)

Комментарий исходника

```
Event notification that remote friend online state has changed
```

<a id="sym-556868"></a>

## FOnlineAsyncTaskManagerTencent::OnRailFriendsMetadataChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 70 · prototype

```
void FOnlineAsyncTaskManagerTencent::OnRailFriendsMetadataChanged(const rail::rail_event::RailFriendsMetadataChanged * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556844)

Комментарий исходника

```
Event notification that remote friend metadata keys/values have changed
```

<a id="sym-556869"></a>

## FOnlineAsyncTaskManagerTencent::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTaskManagerTencent.h, строка 73 · prototype

```
void FOnlineAsyncTaskManagerTencent::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556826)

Комментарий исходника

```
Begin IRailEvent interface
```

<a id="sym-556870"></a>

## __anon75bbed330111::VariantKeyToRailKey

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 36 · function

```
bool __anon75bbed330111::VariantKeyToRailKey(const FString & Key,const FVariantData & Data,FString & KeyStr)
```

AST · строки 36–72

```
38 Выбор ветви — switch (Data.GetType())
40   Ветка EOnlineKeyValuePairDataType::Int32
41     Записывает в KeyStr значение FString::Printf(TEXT("%s_i"), *Key)
42     Выходит из ближайшего цикла или switch — break;
43   Ветка EOnlineKeyValuePairDataType::UInt32
44     Записывает в KeyStr значение FString::Printf(TEXT("%s_u"), *Key)
45     Выходит из ближайшего цикла или switch — break;
46   Ветка EOnlineKeyValuePairDataType::Int64
47     Записывает в KeyStr значение FString::Printf(TEXT("%s_l"), *Key)
48     Выходит из ближайшего цикла или switch — break;
49   Ветка EOnlineKeyValuePairDataType::Double
50     Записывает в KeyStr значение FString::Printf(TEXT("%s_d"), *Key)
51     Выходит из ближайшего цикла или switch — break;
52   Ветка EOnlineKeyValuePairDataType::String
53     Записывает в KeyStr значение FString::Printf(TEXT("%s_s"), *Key)
54     Выходит из ближайшего цикла или switch — break;
55   Ветка EOnlineKeyValuePairDataType::Json
56     Записывает в KeyStr значение FString::Printf(TEXT("%s_j"), *Key)
57     Выходит из ближайшего цикла или switch — break;
58   Ветка EOnlineKeyValuePairDataType::Float
59     Записывает в KeyStr значение FString::Printf(TEXT("%s_f"), *Key)
60     Выходит из ближайшего цикла или switch — break;
61   Ветка EOnlineKeyValuePairDataType::Bool
62     Записывает в KeyStr значение FString::Printf(TEXT("%s_b"), *Key)
63     Выходит из ближайшего цикла или switch — break;
64   Ветка EOnlineKeyValuePairDataType::Empty
65   Ветка EOnlineKeyValuePairDataType::Blob
66   Ветка default
67     Возвращает false
70 Вызывает KeyStr.ToLowerInline()
71 Возвращает true
```

<a id="sym-556871"></a>

## __anon75bbed330111::RailKeyToVariantData

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 81 · function

```
bool __anon75bbed330111::RailKeyToVariantData(const ANSICHAR * RailKey,const ANSICHAR * RailValue,FString & Key,FVariantData & OutVariantData)
```

AST · строки 81–145

```
83 Объявляет — bool bSuccess = false;
85 Объявляет — TCHAR RailKeyCopy[kRailCommonMaxKeyLength];
87 Вызывает FCString::Strncpy(RailKeyCopy, ANSI_TO_TCHAR(RailKey), UE_ARRAY_COUNT(RailKeyCopy))
89 Объявляет — TCHAR* DataType = FCString::Strrchr(RailKeyCopy, '_');
90 Если (DataType)
92   Записывает в bSuccess значение true
95   Записывает в *DataType значение '\0'
96   Записывает в Key значение FString(RailKeyCopy).ToLower()
99   Обновляет DataType операцией += с 1
101   Выбор ветви — switch (DataType[0])
103     Ветка 'i'
104       Вызывает OutVariantData.SetValue((int32)0)
105       Вызывает OutVariantData.FromString(ANSI_TO_TCHAR(RailValue))
106       Выходит из ближайшего цикла или switch — break;
107     Ветка 'u'
108       Вызывает OutVariantData.SetValue((uint32)0)
109       Вызывает OutVariantData.FromString(ANSI_TO_TCHAR(RailValue))
110       Выходит из ближайшего цикла или switch — break;
111     Ветка 'l'
112       Вызывает OutVariantData.SetValue((uint64)0)
113       Вызывает OutVariantData.FromString(ANSI_TO_TCHAR(RailValue))
114       Выходит из ближайшего цикла или switch — break;
115     Ветка 'd'
116       Вызывает OutVariantData.SetValue((double)0)
117       Вызывает OutVariantData.FromString(ANSI_TO_TCHAR(RailValue))
118       Выходит из ближайшего цикла или switch — break;
119     Ветка 's'
120       Вызывает OutVariantData.SetValue(ANSI_TO_TCHAR(RailValue))
121       Выходит из ближайшего цикла или switch — break;
122     Ветка 'j'
123       Вызывает OutVariantData.SetJsonValueFromString(ANSI_TO_TCHAR(RailValue))
124       Выходит из ближайшего цикла или switch — break;
125     Ветка 'f'
126       Вызывает OutVariantData.SetValue((float)0)
127       Вызывает OutVariantData.FromString(ANSI_TO_TCHAR(RailValue))
128       Выходит из ближайшего цикла или switch — break;
129     Ветка 'b'
130       Вызывает OutVariantData.SetValue(false)
131       Вызывает OutVariantData.FromString(ANSI_TO_TCHAR(RailValue))
132       Выходит из ближайшего цикла или switch — break;
133     Ветка default
134       Записывает в bSuccess значение false
135       Выходит из ближайшего цикла или switch — break;
139 Если (!bSuccess)
141   Вызывает UE_LOG_ONLINE(Warning, TEXT("Unknown or unsupported data type from Rail key data %s %s"), ANSI_TO_TCHAR(RailKey), ANSI_TO_TCHAR(RailValue))
144 Возвращает bSuccess
```

<a id="sym-556872"></a>

## __anon75bbed330111::FillMetadataFromRailResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 153 · function

```
void __anon75bbed330111::FillMetadataFromRailResult(const rail_event::RailFriendsGetMetadataResult * MetadataResult,FMetadataPropertiesRail & OutMetadata)
```

AST · строки 153–177

```
155 Цикл — for (uint32 KeyIdx = 0; KeyIdx < MetadataResult->friend_kvs.size(); ++KeyIdx)
157   Объявляет — const rail::RailKeyValueResult& KeyValuePair = MetadataResult->friend_kvs[KeyIdx];
158   Если (KeyValuePair.error_code == rail::RailResult::kSuccess)
160     Объявляет — FString NewKey;
161     Объявляет — FVariantData NewValue;
163     Если (RailKeyToVariantData(KeyValuePair.key.c_str(), KeyValuePair.value.c_str(), NewKey, NewValue))
165       Вызывает OutMetadata.Add(NewKey, NewValue)
167     Иначе
169       Вызывает UE_LOG_ONLINE(Warning, TEXT("Failed to convert metadata %s %s"), ANSI_TO_TCHAR(KeyValuePair.key.c_str()), ANSI_TO_TCHAR(KeyValuePair.value.c_str()))
172   Иначе
174     Вызывает UE_LOG_ONLINE(Warning, TEXT("FillMetadataFromRail Key %s returned Result: %d"), ANSI_TO_TCHAR(KeyValuePair.key.c_str()), static_cast<uint32>(KeyValuePair.error_code))
```

<a id="sym-556873"></a>

## __anon75bbed330111::FillMetadataFromRailResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 179 · function

```
void __anon75bbed330111::FillMetadataFromRailResult(const rail::RailFriendMetadata & FriendMetadata,FMetadataPropertiesRail & OutMetadata)
```

AST · строки 179–199

```
181 Если (FriendMetadata.friend_rail_id != rail::kInvalidRailId)
183   Цикл — for (uint32 KeyIdx = 0; KeyIdx < FriendMetadata.metadatas.size(); ++KeyIdx)
185     Объявляет — FString NewKey;
186     Объявляет — FVariantData NewValue;
188     Объявляет — const RailKeyValue& KeyValuePair = FriendMetadata.metadatas[KeyIdx];
189     Если (RailKeyToVariantData(KeyValuePair.key.c_str(), KeyValuePair.value.c_str(), NewKey, NewValue))
191       Вызывает OutMetadata.Add(NewKey, NewValue)
193     Иначе
195       Вызывает UE_LOG_ONLINE(Warning, TEXT("Failed to convert metadata %s %s"), ANSI_TO_TCHAR(KeyValuePair.key.c_str()), ANSI_TO_TCHAR(KeyValuePair.value.c_str()))
```

<a id="sym-556874"></a>

## __anon75bbed330111::DoesMetadataNeedUpdate

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 202 · function

```
bool __anon75bbed330111::DoesMetadataNeedUpdate(const TMap<FString,FString> & MetadataCache,const FString & Key,const FString & NewValue)
```

AST · строки 202–206

```
204 Объявляет — const FString* ExistingValue = MetadataCache.Find(Key);
205 Возвращает (!ExistingValue || (ExistingValue && !ExistingValue->Equals(NewValue, ESearchCase::CaseSensitive)))
```

<a id="sym-556875"></a>

## __anon75bbed330111::ParseRailResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 214 · function

```
void __anon75bbed330111::ParseRailResult(rail::RailResult InResult,FOnlineError & OutOnlineError)
```

AST · строки 214–226

```
216 Если (InResult != rail::kSuccess)
218   Записывает в OutOnlineError.bSucceeded значение false
219   Записывает в OutOnlineError.ErrorCode значение LexToString(InResult)
220   Записывает в OutOnlineError.ErrorRaw значение FString::Printf(TEXT("0x%08x"), static_cast<int32>(InResult))
222 Иначе
224   Записывает в OutOnlineError.bSucceeded значение true
```

<a id="sym-556876"></a>

## __anon75bbed330111::ParseRailResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 234 · function

```
void __anon75bbed330111::ParseRailResult(const rail::EventBase * InResult,FOnlineError & OutOnlineError)
```

AST · строки 234–238

```
236 Объявляет — RailResult Result = InResult ? InResult->get_result() : RailResult::kErrorUnknown;
237 Вызывает ParseRailResult(Result, OutOnlineError)
```

<a id="sym-556877"></a>

## __anon75bbed330111::FRailAssetInfoJson::FRailAssetInfoJson

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 246 · function

```
__anon75bbed330111::FRailAssetInfoJson::FRailAssetInfoJson(rail::RailAssetInfo & InRailAssetInfo)
```

AST · строки 246–248

```
247 Инициализирует — : RailAssetInfo(InRailAssetInfo)
248 Пустое тело функции.
```

<a id="sym-556878"></a>

## __anon75bbed330111::RailAssetInfoToJsonString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 288 · function

```
FString __anon75bbed330111::RailAssetInfoToJsonString(const rail::RailAssetInfo & RailAssetInfo)
```

AST · строки 288–292

```
290 Объявляет — FRailAssetInfoJson RailAssetInfoJson = {const_cast<rail::RailAssetInfo&>(RailAssetInfo)};
291 Возвращает RailAssetInfoJson.ToJson(false)
```

<a id="sym-556879"></a>

## __anon75bbed330111::RailAssetInfosToPurchaseReceipt

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 294 · function

```
void __anon75bbed330111::RailAssetInfosToPurchaseReceipt(const FUniqueNetId & UserId,const rail::RailArray<rail::RailAssetInfo> & AssetInfos,FPurchaseReceipt & OutPurchaseReceipt)
```

AST · строки 294–317

```
296 Объявляет — FPurchaseReceipt::FReceiptOfferEntry ReceiptOfferEntry(TEXT(""), TEXT(""), 1);
298 Цикл — for (uint32 AssetIndex = 0; AssetIndex < AssetInfos.size(); ++AssetIndex)
300   Объявляет — FPurchaseReceipt::FLineItemInfo LineItemInfo;
302   Объявляет — const rail::RailAssetInfo& AssetInfo(AssetInfos[AssetIndex]);
303   Операция — static_assert(std::is_same_v<decltype(AssetInfo.product_id), uint32>, "Change how we construct string from AssetInfo.product_id");
304   Операция — static_assert(std::is_same_v<decltype(AssetInfo.asset_id), uint64>, "Change how we construct string from AssetInfo.asset_id");
305   Записывает в LineItemInfo.ItemName значение FString::Printf(TEXT("%u"), AssetInfo.product_id)
306   Записывает в LineItemInfo.UniqueId значение FString::Printf(TEXT("%llu"), AssetInfo.asset_id)
307   Если (AssetInfo.state == rail::EnumRailAssetState::kRailAssetStateNormal)
310     Записывает в LineItemInfo.ValidationInfo значение UserId.ToString()
313   Вызывает ReceiptOfferEntry.LineItems.Emplace(MoveTemp(LineItemInfo))
316 Вызывает OutPurchaseReceipt.AddReceiptOffer(MoveTemp(ReceiptOfferEntry))
```

<a id="sym-556880"></a>

## FOnlineAsyncTaskRail::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 320 · function

```
void FOnlineAsyncTaskRail::Initialize()
```

AST · строки 320–330

```
322 Объявляет — RailSdkWrapper& RailSDK = RailSdkWrapper::Get();
323 Если (RailSDK.IsInitialized())
325   Перебор — for (auto EventId : RegisteredRailEvents)
327     Вызывает RailSDK.RailRegisterEvent(EventId, this)
```

<a id="sym-556881"></a>

## FOnlineAsyncTaskRail::Tick

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 332 · function

```
void FOnlineAsyncTaskRail::Tick()
```

AST · строки 332–344

```
335 Если (bCanTimeout)
337   Если (GetElapsedTime() >= ASYNC_RAIL_TASK_TIMEOUT)
339     Вызывает UE_LOG_ONLINE(Error, TEXT("TIMEOUT: %s"), *ToString())
340     Записывает в bIsComplete значение true
341     Записывает в bWasSuccessful значение false
```

<a id="sym-556882"></a>

## FOnlineAsyncTaskRail::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 346 · function

```
void FOnlineAsyncTaskRail::Finalize()
```

AST · строки 346–356

```
348 Объявляет — RailSdkWrapper& RailSDK = RailSdkWrapper::Get();
349 Если (RailSDK.IsInitialized())
351   Перебор — for (auto EventId : RegisteredRailEvents)
353     Вызывает RailSDK.RailUnregisterEvent(EventId, this)
```

<a id="sym-556883"></a>

## FOnlineAsyncTaskRail::ParseRailResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 358 · function

```
void FOnlineAsyncTaskRail::ParseRailResult(rail::RailResult InResult,FOnlineError & OutOnlineError) const
```

AST · строки 358–361

```
360 Вызывает ::ParseRailResult(InResult, OutOnlineError)
```

<a id="sym-556884"></a>

## FOnlineAsyncTaskRail::ParseRailResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 363 · function

```
void FOnlineAsyncTaskRail::ParseRailResult(const rail::EventBase * InResult,FOnlineError & OutOnlineError) const
```

AST · строки 363–370

```
365 Объявляет — const bool bSameAppId = (InResult && InResult->game_id.IsValid()) ? (Subsystem->GetAppId() == LexToString(InResult->game_id.get_id())) : false;
366 Вызывает UE_CLOG_ONLINE(InResult && !bSameAppId, Warning, TEXT("RailEvent app id mismatch %llu"), InResult->game_id.get_id())
368 Объявляет — RailResult Result = InResult ? InResult->get_result() : RailResult::kErrorUnknown;
369 Вызывает ::ParseRailResult(Result, OutOnlineError)
```

<a id="sym-556885"></a>

## FOnlineAsyncEventRail::ParseRailResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 372 · function

```
void FOnlineAsyncEventRail::ParseRailResult(rail::RailResult InResult,FOnlineError & OutOnlineError) const
```

AST · строки 372–375

```
374 Вызывает ::ParseRailResult(InResult, OutOnlineError)
```

<a id="sym-556886"></a>

## FOnlineAsyncEventRail::ParseRailResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 377 · function

```
void FOnlineAsyncEventRail::ParseRailResult(const rail::EventBase * InResult,FOnlineError & OutOnlineError) const
```

AST · строки 377–384

```
379 Объявляет — const bool bSameAppId = (InResult && InResult->game_id.IsValid()) ? (Subsystem->GetAppId() == LexToString(InResult->game_id.get_id())) : false;
380 Вызывает UE_CLOG_ONLINE(InResult && !bSameAppId, Warning, TEXT("RailEvent app id mismatch %llu"), InResult->game_id.get_id())
382 Объявляет — RailResult Result = InResult ? InResult->get_result() : RailResult::kErrorUnknown;
383 Вызывает ::ParseRailResult(Result, OutOnlineError)
```

<a id="sym-556887"></a>

## FOnlineAsyncTaskRailAcquireSessionTicket::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 386 · function

```
void FOnlineAsyncTaskRailAcquireSessionTicket::Initialize()
```

AST · строки 386–417

```
388 Если (rail::IRailPlayer* RailPlayer = RailSdkWrapper::Get().RailPlayer())
390   Если (RailPlayer->GetRailID() == PlayerId)
392     Вызывает FOnlineAsyncTaskRail::Initialize()
394     Объявляет — rail::RailString RailUserData;
395     Объявляет — RailResult Result = RailPlayer->AsyncAcquireSessionTicket(RailUserData);
396     Если (Result != RailResult::kSuccess)
398       Вызывает OnlineError.SetFromErrorCode(FString::Printf(TEXT("AsyncAcquireSessionTicket initial call failed with result %u"), *LexToString(Result)))
401   Иначе
403     Вызывает OnlineError.SetFromErrorCode(FString::Printf(TEXT("RailPlayer RailID does not match our expected ID (theirs %llu, ours %llu)"), RailPlayer->GetRailID().get_id(), PlayerId.get_id()))
406 Иначе
408   Вызывает OnlineError.SetFromErrorCode(TEXT("RailSDK is not initialized"))
411 Если (!OnlineError.GetErrorCode().IsEmpty())
413   Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncTaskRailAcquireSessionTicket::Initialize failed %s"), *OnlineError.ToLogString())
414   Записывает в bWasSuccessful значение false
415   Записывает в bIsComplete значение true
```

<a id="sym-556888"></a>

## FOnlineAsyncTaskRailAcquireSessionTicket::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 419 · function

```
void FOnlineAsyncTaskRailAcquireSessionTicket::TriggerDelegates()
```

AST · строки 419–423

```
421 Вызывает FOnlineAsyncTaskRail::TriggerDelegates()
422 Вызывает CompletionDelegate.ExecuteIfBound(OnlineError, SessionTicket)
```

<a id="sym-556889"></a>

## FOnlineAsyncTaskRailAcquireSessionTicket::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 425 · function

```
void FOnlineAsyncTaskRailAcquireSessionTicket::OnRailEvent(rail::RAIL_EVENT_ID EventId,rail::EventBase * Param)
```

AST · строки 425–436

```
427 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskRailAcquireSessionTicket::OnRailEvent"))
428 Выбор ветви — switch (EventId)
430   Ветка rail::kRailEventSessionTicketGetSessionTicket
431     Вызывает OnRailGetSessionTicket(static_cast<rail_event::AcquireSessionTicketResponse*>(Param))
432     Выходит из ближайшего цикла или switch — break;
433   Ветка default
434     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-556890"></a>

## FOnlineAsyncTaskRailAcquireSessionTicket::OnRailGetSessionTicket

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 438 · function

```
void FOnlineAsyncTaskRailAcquireSessionTicket::OnRailGetSessionTicket(const rail::rail_event::AcquireSessionTicketResponse * SessionTicketResponse)
```

AST · строки 438–451

```
440 Вызывает ParseRailResult(SessionTicketResponse, OnlineError)
441 Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncTaskRailAcquireSessionTicket::OnRailGetSessionTicket SessionTicket Result: %s"), *OnlineError.ToLogString())
443 Если (OnlineError.WasSuccessful())
445   Записывает в SessionTicket значение LexToString(SessionTicketResponse->session_ticket.ticket)
446   Записывает в OnlineError.bSucceeded значение true
449 Записывает в bWasSuccessful значение OnlineError.WasSuccessful()
450 Записывает в bIsComplete значение true
```

<a id="sym-556891"></a>

## FOnlineAsyncTaskRailShowFloatingWindow::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 453 · function

```
void FOnlineAsyncTaskRailShowFloatingWindow::Initialize()
```

AST · строки 453–481

```
455 Объявляет — RailResult Result = RailResult::kErrorUnknown;
457 Объявляет — RailSdkWrapper& RailSDK = RailSdkWrapper::Get();
458 Если (RailSDK.IsInitialized())
460   Объявляет — IRailFactory* RailFactory = RailSDK.RailFactory();
461   Если (RailFactory)
463     Объявляет — IRailFloatingWindow* FloatingWindow = RailFactory->RailFloatingWindow();
464     Если (FloatingWindow)
467       Вызывает FOnlineAsyncTaskRail::Initialize()
468       Записывает в Result значение FloatingWindow->AsyncShowRailFloatingWindow(WindowType, RailString())
469       Вызывает FloatingWindow->SetNotifyWindowEnable(rail::kRailNotifyWindowAntiAddiction, false)
474 Если (Result != RailResult::kSuccess)
476   Вызывает ParseRailResult(Result, TaskResult.Error)
477   Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncShowFloatingWindow::Initialize failed %s"), *TaskResult.Error.ToLogString())
478   Записывает в bWasSuccessful значение false
479   Записывает в bIsComplete значение true
```

<a id="sym-556892"></a>

## FOnlineAsyncTaskRailShowFloatingWindow::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 483 · function

```
void FOnlineAsyncTaskRailShowFloatingWindow::Finalize()
```

Передаёт управление FOnlineAsyncTaskRail::Finalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 483–489

```
488 Вызывает FOnlineAsyncTaskRail::Finalize()
```

<a id="sym-556893"></a>

## FOnlineAsyncTaskRailShowFloatingWindow::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 491 · function

```
void FOnlineAsyncTaskRailShowFloatingWindow::TriggerDelegates()
```

AST · строки 491–494

```
492 Пустое тело функции.
```

<a id="sym-556894"></a>

## FOnlineAsyncTaskRailShowFloatingWindow::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 496 · function

```
void FOnlineAsyncTaskRailShowFloatingWindow::OnRailEvent(RAIL_EVENT_ID event_id,EventBase * param)
```

AST · строки 496–507

```
498 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskRailShowFloatingWindow::OnRailEvent"))
499 Выбор ветви — switch (event_id)
501   Ветка rail::kRailEventShowFloatingWindow
502     Вызывает OnRailShowFloatingWindow(static_cast<rail_event::ShowFloatingWindowResult*>(param))
503     Выходит из ближайшего цикла или switch — break;
504   Ветка default
505     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-556895"></a>

## FOnlineAsyncTaskRailShowFloatingWindow::OnRailShowFloatingWindow

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 509 · function

```
void FOnlineAsyncTaskRailShowFloatingWindow::OnRailShowFloatingWindow(rail_event::ShowFloatingWindowResult * WindowResult)
```

AST · строки 509–521

```
511 Вызывает ParseRailResult(WindowResult, TaskResult.Error)
512 Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncShowFloatingWindow::OnRailShowFloatingWindow Result: %s"), *TaskResult.Error.ToLogString())
514 Если (WindowResult)
516   Записывает в TaskResult.bOpened значение WindowResult->is_show
519 Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
520 Записывает в bIsComplete значение true
```

<a id="sym-556896"></a>

## FOnlineAsyncTaskRailSetUserMetadata::GenerateRailMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 523 · function

```
bool FOnlineAsyncTaskRailSetUserMetadata::GenerateRailMetadata(FMetadataPropertiesRail & InMetadata,TMap<FString,FString> & OutFinalData,rail::RailArray<rail::RailKeyValue> & OutRailKeyValuePairs)
```

AST · строки 523–579

```
525 Если (InMetadata.Num() <= kRailCommonMaxRepeatedKeys)
528   Объявляет — const TMap<FString, FString>& MetadataCache = Subsystem->GetMetadataCache();
530   Объявляет — FString KeyStr;
531   Объявляет — rail::RailKeyValue RailKey;
532   Перебор — for (const TPair<FString, FVariantData>& Setting : InMetadata)
534     Если (VariantKeyToRailKey(Setting.Key, Setting.Value, KeyStr))
536       Объявляет — FString SettingStr = Setting.Value.ToString();
537       Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("SetMetadata [%s] %s"), *KeyStr, *SettingStr)
539       Если ((KeyStr.Len() <= kRailCommonMaxKeyLength) && (SettingStr.Len() <= kRailCommonMaxValueLength))
541         Если (SettingStr.IsEmpty())
543           Вызывает UE_LOG_ONLINE(Log, TEXT("Clearing metadata key %s"), *KeyStr)
546         Если (DoesMetadataNeedUpdate(MetadataCache, KeyStr, SettingStr))
548           Вызывает ToRailString(KeyStr, RailKey.key)
549           Вызывает ToRailString(SettingStr, RailKey.value)
550           Вызывает UE_LOG_ONLINE(Verbose, TEXT("SetMetadata Rail [%s] %s"), ANSI_TO_TCHAR(RailKey.key.c_str()), ANSI_TO_TCHAR(RailKey.value.c_str()))
551           Вызывает OutRailKeyValuePairs.push_back(RailKey)
553         Иначе
555           Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("Metadata already set, skipping key %s"), *KeyStr)
559         Вызывает OutFinalData.Emplace(MoveTemp(KeyStr), MoveTemp(SettingStr))
561       Иначе
563         Вызывает UE_LOG_ONLINE(Warning, TEXT("Metadata too large %s %s"), *KeyStr, *Setting.Value.ToString())
566     Иначе
568       Вызывает UE_LOG_ONLINE(Warning, TEXT("Unsupported metadata %s %s of type %s"), *Setting.Key, *Setting.Value.ToString(), EOnlineKeyValuePairDataType::ToString(Setting.Value.GetType()))
572   Возвращает true
574 Иначе
576   Вызывает UE_LOG_ONLINE(Warning, TEXT("Too many keys to set metadata %d"), InMetadata.Num())
577   Возвращает false
```

<a id="sym-556897"></a>

## FOnlineAsyncTaskRailSetUserMetadata::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 581 · function

```
void FOnlineAsyncTaskRailSetUserMetadata::Initialize()
```

AST · строки 581–608

```
583 Вызывает UE_LOG_ONLINE(Verbose, TEXT("FOnlineAsyncTaskRailSetUserMetadata::Initialize"))
585 Объявляет — rail::RailArray<rail::RailKeyValue> RailKeyValuePairs;
586 Объявляет — rail::RailResult RailResult = rail::RailResult::kErrorUnknown;
588 Если (rail::IRailFriends* RailFriends = RailSdkWrapper::Get().RailFriends())
590   Если (GenerateRailMetadata(Metadata, TaskResult.FinalData, RailKeyValuePairs))
592     Записывает в RailResult значение rail::RailResult::kSuccess
593     Если (RailKeyValuePairs.size() > 0)
595       Вызывает FOnlineAsyncTaskRail::Initialize()
596       Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("- setting %d keys"), RailKeyValuePairs.size())
597       Записывает в RailResult значение RailFriends->AsyncSetMyMetadata(RailKeyValuePairs, RailString())
602 Если ((RailResult != rail::RailResult::kSuccess) || (RailKeyValuePairs.size() == 0))
604   Вызывает ParseRailResult(RailResult, TaskResult.Error)
605   Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
606   Записывает в bIsComplete значение true
```

<a id="sym-556898"></a>

## FOnlineAsyncTaskRailSetUserMetadata::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 610 · function

```
void FOnlineAsyncTaskRailSetUserMetadata::OnRailEvent(RAIL_EVENT_ID event_id,EventBase * param)
```

AST · строки 610–621

```
612 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskRailSetUserMetadata::OnRailEvent"))
613 Выбор ветви — switch (event_id)
615   Ветка rail::kRailEventFriendsSetMetadataResult
616     Вызывает OnRailEventFriendsSetMetadataResult(static_cast<rail_event::RailFriendsSetMetadataResult*>(param))
617     Выходит из ближайшего цикла или switch — break;
618   Ветка default
619     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-556899"></a>

## FOnlineAsyncTaskRailSetUserMetadata::OnRailEventFriendsSetMetadataResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 623 · function

```
void FOnlineAsyncTaskRailSetUserMetadata::OnRailEventFriendsSetMetadataResult(const rail_event::RailFriendsSetMetadataResult * MetadataResult)
```

AST · строки 623–630

```
625 Вызывает ParseRailResult(MetadataResult, TaskResult.Error)
626 Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncTaskRailSetUserMetadata::OnRailEventFriendsSetMetadataResult Result: %s"), *TaskResult.Error.ToLogString())
628 Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
629 Записывает в bIsComplete значение true
```

<a id="sym-556900"></a>

## FOnlineAsyncTaskRailSetUserMetadata::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 632 · function

```
void FOnlineAsyncTaskRailSetUserMetadata::Finalize()
```

AST · строки 632–639

```
635 Вызывает Subsystem->AddToMetadataCache(TaskResult.FinalData)
638 Вызывает FOnlineAsyncTaskRail::Finalize()
```

<a id="sym-556901"></a>

## FOnlineAsyncTaskRailSetUserMetadata::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 641 · function

```
void FOnlineAsyncTaskRailSetUserMetadata::TriggerDelegates()
```

Передаёт управление CompletionDelegate.ExecuteIfBound с аргументами TaskResult. Сам вызов записан как отдельная инструкция.

AST · строки 641–644

```
643 Вызывает CompletionDelegate.ExecuteIfBound(TaskResult)
```

<a id="sym-556902"></a>

## FOnlineAsyncTaskRailSetUserPresence::GenerateRailMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 646 · function

```
bool FOnlineAsyncTaskRailSetUserPresence::GenerateRailMetadata(FMetadataPropertiesRail & InMetadata,TMap<FString,FString> & OutFinalData,rail::RailArray<rail::RailKeyValue> & OutRailKeyValuePairs)
```

AST с фрагментами · строки 646–691

```
648 Объявляет — bool bSuccess = false;
649 Если ((InMetadata.Num() + 1) <= kRailCommonMaxRepeatedKeys)
652   Если (FOnlineAsyncTaskRailSetUserMetadata::GenerateRailMetadata(InMetadata, OutFinalData, OutRailKeyValuePairs))
655     Объявляет — FString KeyStr = RAIL_PRESENCE_PRESENCE_KEYS TEXT("_s");
657     Объявляет — TArray<FString> FinalKeys;
658     Вызывает OutFinalData.GenerateKeyArray(FinalKeys)
659     Объявляет — FString ValueStr = FString::Join(FinalKeys, RAIL_METADATA_KEY_SEPARATOR);
660     Если ((KeyStr.Len() <= kRailCommonMaxKeyLength) && (ValueStr.Len() <= kRailCommonMaxValueLength))
662       Объявляет — const TMap<FString, FString>& MetadataCache = Subsystem->GetMetadataCache();
663       Если (DoesMetadataNeedUpdate(MetadataCache, KeyStr, ValueStr))
665         Объявляет — rail::RailKeyValue RailKey;
666         Вызывает ToRailString(KeyStr, RailKey.key)
667         Вызывает ToRailString(ValueStr, RailKey.value)
668         Вызывает OutRailKeyValuePairs.push_back(RailKey)
670       Иначе
672         Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("Metadata already set, skipping key %s"), *KeyStr)
676       Вызывает OutFinalData.Emplace(MoveTemp(KeyStr), MoveTemp(ValueStr))
677       Записывает в bSuccess значение true
679     Иначе
681       Вызывает UE_LOG_ONLINE(Warning, TEXT("Presence metadata too large %s %s"), *KeyStr, *ValueStr)
685 Иначе
687   Вызывает UE_LOG_ONLINE(Warning, TEXT("Too many keys to set presence %d"), InMetadata.Num())
690 Возвращает bSuccess
```

<a id="sym-556903"></a>

## FOnlineAsyncTaskRailSetSessionMetadata::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 693 · function

```
void FOnlineAsyncTaskRailSetSessionMetadata::Initialize()
```

AST · строки 693–744

```
695 Вызывает UE_LOG_ONLINE(Verbose, TEXT("FOnlineAsyncTaskRailSetSessionMetadata::Initialize"))
697 Объявляет — rail::RailArray<rail::RailKeyValue> RailKeyValuePairs;
698 Объявляет — rail::RailResult RailResult = rail::RailResult::kErrorUnknown;
700 Объявляет — IOnlineSessionPtr SessionInt = Subsystem->GetSessionInterface();
701 Если (SessionInt.IsValid())
703   Объявляет — FOnlineSessionTencentRailPtr TencentSessionInt = StaticCastSharedPtr<FOnlineSessionTencentRail>(SessionInt);
704   Если (TencentSessionInt.IsValid())
706     Если (rail::IRailFriends* RailFriends = RailSdkWrapper::Get().RailFriends())
708       Если (GenerateRailMetadata(Metadata, TaskResult.FinalData, RailKeyValuePairs))
712         Объявляет — const TArray<FString>& CurrentKeys = TencentSessionInt->GetCurrentPresenceKeys();
713         Перебор — for (const FString& Key : CurrentKeys)
715           Если (!TaskResult.FinalData.Contains(Key))
717             Объявляет — rail::RailKeyValue RailKey;
718             Вызывает ToRailString(Key, RailKey.key)
719             Записывает в RailKey.value значение rail::RailString()
720             Вызывает UE_LOG_ONLINE(Verbose, TEXT("Clearing previous key %s"), ANSI_TO_TCHAR(RailKey.key.c_str()))
721             Вызывает RailKeyValuePairs.push_back(RailKey)
722             Вызывает TaskResult.FinalData.Add(Key, FString())
726         Записывает в RailResult значение rail::RailResult::kSuccess
727         Если (RailKeyValuePairs.size() > 0)
729           Вызывает FOnlineAsyncTaskRail::Initialize()
730           Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("- setting %d keys"), RailKeyValuePairs.size())
731           Записывает в RailResult значение RailFriends->AsyncSetMyMetadata(RailKeyValuePairs, RailString())
738 Если ((RailResult != rail::RailResult::kSuccess) || (RailKeyValuePairs.size() == 0))
740   Вызывает ParseRailResult(RailResult, TaskResult.Error)
741   Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
742   Записывает в bIsComplete значение true
```

<a id="sym-556904"></a>

## FOnlineAsyncTaskRailSetSessionMetadata::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 746 · function

```
void FOnlineAsyncTaskRailSetSessionMetadata::Finalize()
```

AST · строки 746–760

```
748 Объявляет — FOnlineSessionTencentRailPtr SessionInt = StaticCastSharedPtr<FOnlineSessionTencentRail>(Subsystem->GetSessionInterface());
749 Если (SessionInt.IsValid())
752   Вызывает SessionInt->CurrentSessionPresenceKeys.Empty(TaskResult.FinalData.Num())
753   Если (TaskResult.FinalData.Num() > 0)
755     Вызывает TaskResult.FinalData.GenerateKeyArray(SessionInt->CurrentSessionPresenceKeys)
759 Вызывает FOnlineAsyncTaskRailSetUserMetadata::Finalize()
```

<a id="sym-556905"></a>

## FOnlineAsyncTaskRailSetInviteCommandline::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 762 · function

```
void FOnlineAsyncTaskRailSetInviteCommandline::Initialize()
```

AST · строки 762–784

```
764 Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncTaskRailSetInviteCommandline::Initialize"))
765 Объявляет — rail::RailResult RailResult = rail::RailResult::kErrorUnknown;
767 Если (rail::IRailFriends* RailFriends = RailSdkWrapper::Get().RailFriends())
769   Вызывает UE_LOG_ONLINE(Verbose, TEXT("Invite command line: %s"), *Cmdline)
771   Объявляет — rail::RailString RailCmdLine;
772   Вызывает ToRailString(Cmdline, RailCmdLine)
774   Вызывает FOnlineAsyncTaskRail::Initialize()
775   Записывает в RailResult значение RailFriends->AsyncSetInviteCommandLine(RailCmdLine, RailString())
778 Если (RailResult != rail::RailResult::kSuccess)
780   Вызывает ParseRailResult(RailResult, TaskResult.Error)
781   Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
782   Записывает в bIsComplete значение true
```

<a id="sym-556906"></a>

## FOnlineAsyncTaskRailSetInviteCommandline::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 786 · function

```
void FOnlineAsyncTaskRailSetInviteCommandline::OnRailEvent(RAIL_EVENT_ID event_id,EventBase * param)
```

AST · строки 786–797

```
788 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskRailSetInviteCommandline::OnRailEvent"))
789 Выбор ветви — switch (event_id)
791   Ветка rail::kRailEventFriendsSetMetadataResult
792     Вызывает OnRailEventFriendsSetMetadataResult(static_cast<rail_event::RailFriendsSetMetadataResult*>(param))
793     Выходит из ближайшего цикла или switch — break;
794   Ветка default
795     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-556907"></a>

## FOnlineAsyncTaskRailSetInviteCommandline::OnRailEventFriendsSetMetadataResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 799 · function

```
void FOnlineAsyncTaskRailSetInviteCommandline::OnRailEventFriendsSetMetadataResult(const rail_event::RailFriendsSetMetadataResult * MetadataResult)
```

AST · строки 799–806

```
801 Вызывает ParseRailResult(MetadataResult, TaskResult.Error)
802 Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncTaskRailSetInviteCommandline::OnRailEventFriendsSetMetadataResult Result: %s"), *TaskResult.Error.ToLogString())
804 Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
805 Записывает в bIsComplete значение true
```

<a id="sym-556908"></a>

## FOnlineAsyncTaskRailSetInviteCommandline::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 808 · function

```
void FOnlineAsyncTaskRailSetInviteCommandline::Finalize()
```

Передаёт управление FOnlineAsyncTaskRail::Finalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 808–814

```
813 Вызывает FOnlineAsyncTaskRail::Finalize()
```

<a id="sym-556909"></a>

## FOnlineAsyncTaskRailSetInviteCommandline::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 816 · function

```
void FOnlineAsyncTaskRailSetInviteCommandline::TriggerDelegates()
```

Передаёт управление CompletionDelegate.ExecuteIfBound с аргументами TaskResult. Сам вызов записан как отдельная инструкция.

AST · строки 816–819

```
818 Вызывает CompletionDelegate.ExecuteIfBound(TaskResult)
```

<a id="sym-556910"></a>

## FOnlineAsyncTaskRailGetUserMetadata::FOnlineAsyncTaskRailGetUserMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 821 · function

```
FOnlineAsyncTaskRailGetUserMetadata::FOnlineAsyncTaskRailGetUserMetadata(FOnlineSubsystemTencent * InSubsystem,const FUniqueNetIdRail & InUserId,const TArray<FString> & InMetadataKeys,const FOnOnlineAsyncTaskRailGetUserMetadataComplete & InCompletionDelegate)
```

AST · строки 821–827

```
822 Инициализирует — : FOnlineAsyncTaskRail(InSubsystem, {rail::kRailEventFriendsGetMetadataResult}) , RailUserId((rail::RailID)InUserId) , MetadataKeys(InMetadataKeys) , CompletionDelegate(InCompletionDelegate)
826 Пустое тело функции.
```

<a id="sym-556911"></a>

## FOnlineAsyncTaskRailGetUserMetadata::~FOnlineAsyncTaskRailGetUserMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 829 · function

```
FOnlineAsyncTaskRailGetUserMetadata::~FOnlineAsyncTaskRailGetUserMetadata()
```

AST · строки 829–831

```
830 Пустое тело функции.
```

<a id="sym-556912"></a>

## FOnlineAsyncTaskRailGetUserMetadata::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 833 · function

```
void FOnlineAsyncTaskRailGetUserMetadata::Initialize()
```

AST · строки 833–844

```
835 Записывает в TaskResult.UserId значение FUniqueNetIdRail::Create(RailUserId)
837 Объявляет — rail::RailResult Result = QueryMetadata(MetadataKeys);
838 Если ((Result != rail::RailResult::kSuccess) || (MetadataKeys.Num() == 0))
840   Вызывает ParseRailResult(Result, TaskResult.Error)
841   Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
842   Записывает в bIsComplete значение true
```

<a id="sym-556913"></a>

## FOnlineAsyncTaskRailGetUserMetadata::QueryMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 846 · function

```
rail::RailResult FOnlineAsyncTaskRailGetUserMetadata::QueryMetadata(const TArray<FString> & InMetadata)
```

AST · строки 846–869

```
848 Объявляет — rail::RailResult Result = rail::RailResult::kErrorUnknown;
849 Если (rail::IRailFriends* RailFriends = RailSdkWrapper::Get().RailFriends())
851   Записывает в Result значение rail::RailResult::kSuccess
852   Если (InMetadata.Num() > 0)
854     Объявляет — rail::RailArray<rail::RailString> RailPresenceKeys(InMetadata.Num());
855     Цикл — for (int32 KeyIdx = 0; KeyIdx < InMetadata.Num(); ++KeyIdx)
857       Объявляет — const FPresenceKey& KeyStr = InMetadata[KeyIdx];
858       Объявляет — rail::RailString Key;
859       Вызывает ToRailString(KeyStr, Key)
860       Вызывает RailPresenceKeys.push_back(Key)
862     Вызывает ensure(RailPresenceKeys.size() == InMetadata.Num())
863     Вызывает FOnlineAsyncTaskRail::Initialize()
864     Записывает в Result значение RailFriends->AsyncGetFriendMetadata(RailUserId, RailPresenceKeys, RailString())
868 Возвращает Result
```

<a id="sym-556914"></a>

## FOnlineAsyncTaskRailGetUserMetadata::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 871 · function

```
void FOnlineAsyncTaskRailGetUserMetadata::OnRailEvent(RAIL_EVENT_ID event_id,EventBase * param)
```

AST · строки 871–882

```
873 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskRailGetUserMetadata::OnRailEvent"))
874 Выбор ветви — switch (event_id)
876   Ветка rail::kRailEventFriendsGetMetadataResult
877     Вызывает OnRailEventFriendsGetMetadataResult(static_cast<rail_event::RailFriendsGetMetadataResult*>(param))
878     Выходит из ближайшего цикла или switch — break;
879   Ветка default
880     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-556915"></a>

## FOnlineAsyncTaskRailGetUserMetadata::OnRailEventFriendsGetMetadataResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 884 · function

```
void FOnlineAsyncTaskRailGetUserMetadata::OnRailEventFriendsGetMetadataResult(const rail_event::RailFriendsGetMetadataResult * MetadataResult)
```

AST · строки 884–897

```
886 Вызывает ParseRailResult(MetadataResult, TaskResult.Error)
887 Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncTaskRailGetUserMetadata::OnRailEventFriendsGetMetadataResult Result: %s"), *TaskResult.Error.ToLogString())
889 Если (MetadataResult)
891   Вызывает ensure((rail::RailID)(*TaskResult.UserId) == MetadataResult->friend_id)
892   Вызывает FillMetadataFromRailResult(MetadataResult, TaskResult.Metadata)
895 Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
896 Записывает в bIsComplete значение true
```

<a id="sym-556916"></a>

## FOnlineAsyncTaskRailGetUserMetadata::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 899 · function

```
void FOnlineAsyncTaskRailGetUserMetadata::Finalize()
```

Передаёт управление FOnlineAsyncTaskRail::Finalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 899–905

```
904 Вызывает FOnlineAsyncTaskRail::Finalize()
```

<a id="sym-556917"></a>

## FOnlineAsyncTaskRailGetUserMetadata::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 907 · function

```
void FOnlineAsyncTaskRailGetUserMetadata::TriggerDelegates()
```

Передаёт управление CompletionDelegate.ExecuteIfBound с аргументами TaskResult. Сам вызов записан как отдельная инструкция.

AST · строки 907–910

```
909 Вызывает CompletionDelegate.ExecuteIfBound(TaskResult)
```

<a id="sym-556918"></a>

## FOnlineAsyncTaskRailGetUserMetadata::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 912 · function

```
FString FOnlineAsyncTaskRailGetUserMetadata::ToString() const
```

AST · строки 912–915

```
914 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailGetUserMetadata %s bWasSuccessful: %d"), TaskResult.UserId.IsValid() ? *TaskResult.UserId->ToString() : TEXT("Invalid"), WasSuccessful())
```

<a id="sym-556919"></a>

## FOnlineAsyncTaskRailGetUserPresence::FOnlineAsyncTaskRailGetUserPresence

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 917 · function

```
FOnlineAsyncTaskRailGetUserPresence::FOnlineAsyncTaskRailGetUserPresence(FOnlineSubsystemTencent * InSubsystem,const FUniqueNetIdRail & InUserId,const FOnOnlineAsyncTaskRailGetUserMetadataComplete & InCompletionDelegate)
```

AST · строки 917–922

```
918 Инициализирует — : FOnlineAsyncTaskRailGetUserMetadata(InSubsystem, InUserId, TArray<FString>(), InCompletionDelegate) , bKeysQueried(false)
920 Пустое тело функции.
```

<a id="sym-556920"></a>

## FOnlineAsyncTaskRailGetUserPresence::~FOnlineAsyncTaskRailGetUserPresence

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 924 · function

```
FOnlineAsyncTaskRailGetUserPresence::~FOnlineAsyncTaskRailGetUserPresence()
```

AST · строки 924–926

```
925 Пустое тело функции.
```

<a id="sym-556921"></a>

## FOnlineAsyncTaskRailGetUserPresence::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 928 · function

```
void FOnlineAsyncTaskRailGetUserPresence::Initialize()
```

AST с фрагментами · строки 928–941

```
930 Записывает в TaskResult.UserId значение FUniqueNetIdRail::Create(RailUserId)
932 Объявляет — TArray<FString> PresenceKey;
933 Вызывает PresenceKey.Add(RAIL_PRESENCE_PRESENCE_KEYS TEXT("_s"))
934 Объявляет — rail::RailResult Result = QueryMetadata(PresenceKey);
935 Если (Result != rail::RailResult::kSuccess)
937   Вызывает ParseRailResult(Result, TaskResult.Error)
938   Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
939   Записывает в bIsComplete значение true
```

<a id="sym-556922"></a>

## FOnlineAsyncTaskRailGetUserPresence::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 943 · function

```
FString FOnlineAsyncTaskRailGetUserPresence::ToString() const
```

AST · строки 943–946

```
945 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailGetUserPresence %s bWasSuccessful: %d"), TaskResult.UserId.IsValid() ? *TaskResult.UserId->ToString() : TEXT("Invalid"), WasSuccessful())
```

<a id="sym-556923"></a>

## FOnlineAsyncTaskRailGetUserPresence::OnRailEventFriendsGetMetadataResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 948 · function

```
void FOnlineAsyncTaskRailGetUserPresence::OnRailEventFriendsGetMetadataResult(const rail::rail_event::RailFriendsGetMetadataResult * MetadataResult)
```

AST · строки 948–1017

```
950 Если (bKeysQueried)
953   Вызывает FOnlineAsyncTaskRailGetUserMetadata::OnRailEventFriendsGetMetadataResult(MetadataResult)
954   Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
955   Записывает в bIsComplete значение true
957 Иначе
959   Записывает в bKeysQueried значение true
962   Объявляет — FMetadataPropertiesRail PresenceKey;
963   Вызывает FillMetadataFromRailResult(MetadataResult, PresenceKey)
964   Если (PresenceKey.Num() > 0)
966     Объявляет — FString PresenceKeysStr;
967     Объявляет — FVariantData* PresenceData = PresenceKey.Find(RAIL_PRESENCE_PRESENCE_KEYS);
968     Если (PresenceData)
970       Вызывает PresenceData->GetValue(PresenceKeysStr)
971       Если (!PresenceKeysStr.IsEmpty())
973         Объявляет — TArray<FString> PresenceKeys;
974         Объявляет — int32 NumKeys = PresenceKeysStr.ParseIntoArray(PresenceKeys, RAIL_METADATA_KEY_SEPARATOR);
975         Объявляет — rail::RailResult Result = QueryMetadata(PresenceKeys);
976         Если ((Result != rail::RailResult::kSuccess) || (PresenceKeys.Num() == 0))
978           Вызывает ParseRailResult(Result, TaskResult.Error)
979           Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
980           Записывает в bIsComplete значение true
982         Иначе
985           Записывает в TaskResult.Error.bSucceeded значение true
988       Иначе
991         Записывает в TaskResult.Error.bSucceeded значение true
992         Записывает в bWasSuccessful значение true
993         Записывает в bIsComplete значение true
996     Иначе
999       Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("FOnlineAsyncTaskRailGetUserPresence failure"))
1000       Вызывает TaskResult.Error.SetFromErrorCode(TEXT("railPresence.query_failure"))
1003   Иначе
1006     Записывает в TaskResult.Error.bSucceeded значение true
1007     Записывает в bWasSuccessful значение true
1008     Записывает в bIsComplete значение true
1011   Если (!TaskResult.Error.WasSuccessful())
1013     Записывает в bWasSuccessful значение false
1014     Записывает в bIsComplete значение true
```

<a id="sym-556924"></a>

## FOnlineAsyncTaskRailGetInviteCommandline::FOnlineAsyncTaskRailGetInviteCommandline

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1019 · function

```
FOnlineAsyncTaskRailGetInviteCommandline::FOnlineAsyncTaskRailGetInviteCommandline(FOnlineSubsystemTencent * InSubsystem,const FUniqueNetIdRail & InUserId,const FOnOnlineAsyncTaskRailGetInviteCommandLineComplete & InCompletionDelegate)
```

AST · строки 1019–1024

```
1020 Инициализирует — : FOnlineAsyncTaskRail(InSubsystem, {rail::kRailEventFriendsGetInviteCommandLine}) , RailUserId((rail::RailID)InUserId) , CompletionDelegate(InCompletionDelegate)
1023 Пустое тело функции.
```

<a id="sym-556925"></a>

## FOnlineAsyncTaskRailGetInviteCommandline::~FOnlineAsyncTaskRailGetInviteCommandline

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1026 · function

```
FOnlineAsyncTaskRailGetInviteCommandline::~FOnlineAsyncTaskRailGetInviteCommandline()
```

AST · строки 1026–1028

```
1027 Пустое тело функции.
```

<a id="sym-556926"></a>

## FOnlineAsyncTaskRailGetInviteCommandline::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1030 · function

```
void FOnlineAsyncTaskRailGetInviteCommandline::Initialize()
```

AST · строки 1030–1047

```
1032 Объявляет — rail::RailResult Result = rail::RailResult::kErrorUnknown;
1033 Записывает в TaskResult.UserId значение FUniqueNetIdRail::Create(RailUserId)
1035 Если (rail::IRailFriends* RailFriends = RailSdkWrapper::Get().RailFriends())
1037   Вызывает FOnlineAsyncTaskRail::Initialize()
1038   Записывает в Result значение RailFriends->AsyncGetInviteCommandLine(RailUserId, RailString())
1041 Если (Result != rail::RailResult::kSuccess)
1043   Вызывает ParseRailResult(Result, TaskResult.Error)
1044   Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
1045   Записывает в bIsComplete значение true
```

<a id="sym-556927"></a>

## FOnlineAsyncTaskRailGetInviteCommandline::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1049 · function

```
void FOnlineAsyncTaskRailGetInviteCommandline::OnRailEvent(RAIL_EVENT_ID event_id,EventBase * param)
```

AST · строки 1049–1060

```
1051 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskRailGetInviteCommandline::OnRailEvent"))
1052 Выбор ветви — switch (event_id)
1054   Ветка rail::kRailEventFriendsGetInviteCommandLine
1055     Вызывает OnRailEventFriendsGetInviteCommandLine(static_cast<rail_event::RailFriendsGetInviteCommandLine*>(param))
1056     Выходит из ближайшего цикла или switch — break;
1057   Ветка default
1058     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-556928"></a>

## FOnlineAsyncTaskRailGetInviteCommandline::OnRailEventFriendsGetInviteCommandLine

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1062 · function

```
void FOnlineAsyncTaskRailGetInviteCommandline::OnRailEventFriendsGetInviteCommandLine(const rail_event::RailFriendsGetInviteCommandLine * InviteResult)
```

AST · строки 1062–1075

```
1064 Вызывает ParseRailResult(InviteResult, TaskResult.Error)
1065 Вызывает UE_LOG_ONLINE(Verbose, TEXT("FOnlineAsyncTaskRailGetInviteCommandline::OnRailEventFriendsGetInviteCommandLine Result: %s"), *TaskResult.Error.ToLogString())
1067 Если (InviteResult)
1069   Вызывает ensure((rail::RailID)(*TaskResult.UserId) == InviteResult->friend_id)
1070   Записывает в TaskResult.Commandline значение FString(ANSI_TO_TCHAR(InviteResult->invite_command_line.c_str()))
1073 Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
1074 Записывает в bIsComplete значение true
```

<a id="sym-556929"></a>

## FOnlineAsyncTaskRailGetInviteCommandline::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1077 · function

```
void FOnlineAsyncTaskRailGetInviteCommandline::Finalize()
```

Передаёт управление FOnlineAsyncTaskRail::Finalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1077–1083

```
1082 Вызывает FOnlineAsyncTaskRail::Finalize()
```

<a id="sym-556930"></a>

## FOnlineAsyncTaskRailGetInviteCommandline::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1085 · function

```
void FOnlineAsyncTaskRailGetInviteCommandline::TriggerDelegates()
```

Передаёт управление CompletionDelegate.ExecuteIfBound с аргументами TaskResult. Сам вызов записан как отдельная инструкция.

AST · строки 1085–1088

```
1087 Вызывает CompletionDelegate.ExecuteIfBound(TaskResult)
```

<a id="sym-556931"></a>

## FOnlineAsyncTaskRailGetUserInvite::FOnlineAsyncTaskRailGetUserInvite

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1090 · function

```
FOnlineAsyncTaskRailGetUserInvite::FOnlineAsyncTaskRailGetUserInvite(FOnlineSubsystemTencent * InSubsystem,const FUniqueNetIdRail & InUserId,const FOnOnlineAsyncTaskRailGetUserInviteComplete & InCompletionDelegate)
```

AST · строки 1090–1099

```
1091 Инициализирует — : FOnlineAsyncTaskRail(InSubsystem, {rail::kRailEventFriendsGetMetadataResult, rail::kRailEventFriendsGetInviteCommandLine}) , bMetadataReceived(false) , MetadataReceivedResult(rail::RailResult::kErrorUnknown) , bCommandLineReceived(false) , CommandLineResult(rail::RailResult::kErrorUnknown) , RailUserId((rail::RailID)InUserId) , CompletionDelegate(InCompletionDelegate)
1098 Пустое тело функции.
```

<a id="sym-556932"></a>

## FOnlineAsyncTaskRailGetUserInvite::~FOnlineAsyncTaskRailGetUserInvite

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1101 · function

```
FOnlineAsyncTaskRailGetUserInvite::~FOnlineAsyncTaskRailGetUserInvite()
```

AST · строки 1101–1103

```
1102 Пустое тело функции.
```

<a id="sym-556933"></a>

## FOnlineAsyncTaskRailGetUserInvite::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1105 · function

```
void FOnlineAsyncTaskRailGetUserInvite::Initialize()
```

AST · строки 1105–1134

```
1107 Объявляет — rail::RailResult Result = rail::RailResult::kErrorUnknown;
1108 Записывает в TaskResult.UserId значение FUniqueNetIdRail::Create(RailUserId)
1110 Если (rail::IRailFriends* RailFriends = RailSdkWrapper::Get().RailFriends())
1112   Вызывает FOnlineAsyncTaskRail::Initialize()
1115   Записывает в Result значение RailFriends->AsyncGetInviteCommandLine(RailUserId, RailString())
1116   Если (Result != RailResult::kSuccess)
1118     Записывает в bCommandLineReceived значение true
1119     Записывает в CommandLineResult значение Result
1120     Записывает в bMetadataReceived значение true
1123 Иначе
1125   Записывает в bCommandLineReceived значение true
1126   Записывает в bMetadataReceived значение true
1130 Если (bCommandLineReceived && bMetadataReceived)
1132   Вызывает OnEventComplete()
```

<a id="sym-556934"></a>

## FOnlineAsyncTaskRailGetUserInvite::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1136 · function

```
void FOnlineAsyncTaskRailGetUserInvite::OnRailEvent(RAIL_EVENT_ID event_id,EventBase * param)
```

AST · строки 1136–1150

```
1138 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskRailGetUserInvite::OnRailEvent"))
1139 Выбор ветви — switch (event_id)
1141   Ветка rail::kRailEventFriendsGetMetadataResult
1142     Вызывает OnRailEventFriendsGetMetadataResult(static_cast<rail_event::RailFriendsGetMetadataResult*>(param))
1143     Выходит из ближайшего цикла или switch — break;
1144   Ветка rail::kRailEventFriendsGetInviteCommandLine
1145     Вызывает OnRailEventFriendsGetInviteCommandLine(static_cast<rail_event::RailFriendsGetInviteCommandLine*>(param))
1146     Выходит из ближайшего цикла или switch — break;
1147   Ветка default
1148     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-556935"></a>

## FOnlineAsyncTaskRailGetUserInvite::OnRailEventFriendsGetMetadataResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1152 · function

```
void FOnlineAsyncTaskRailGetUserInvite::OnRailEventFriendsGetMetadataResult(const rail_event::RailFriendsGetMetadataResult * MetadataResult)
```

AST · строки 1152–1165

```
1154 Записывает в MetadataReceivedResult значение MetadataResult ? MetadataResult->get_result() : RailResult::kErrorUnknown
1155 Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncTaskRailGetUserInvite::OnRailEventFriendsGetMetadataResult Result: %s"), *LexToString(MetadataReceivedResult))
1157 Если (MetadataResult)
1159   Вызывает ensure((rail::RailID)(*TaskResult.UserId) == MetadataResult->friend_id)
1160   Вызывает FillMetadataFromRailResult(MetadataResult, TaskResult.Metadata)
1163 Записывает в bMetadataReceived значение true
1164 Вызывает OnEventComplete()
```

<a id="sym-556936"></a>

## FOnlineAsyncTaskRailGetUserInvite::OnRailEventFriendsGetInviteCommandLine

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1167 · function

```
void FOnlineAsyncTaskRailGetUserInvite::OnRailEventFriendsGetInviteCommandLine(const rail_event::RailFriendsGetInviteCommandLine * InviteResult)
```

AST · строки 1167–1183

```
1169 Записывает в CommandLineResult значение InviteResult ? InviteResult->get_result() : RailResult::kErrorUnknown
1170 Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncTaskRailGetUserInvite::OnRailEventFriendsGetInviteCommandLine Result: %s"), *LexToString(CommandLineResult))
1172 Если (InviteResult)
1174   Вызывает ensure((rail::RailID)(*TaskResult.UserId) == InviteResult->friend_id)
1175   Записывает в TaskResult.Commandline значение FString(ANSI_TO_TCHAR(InviteResult->invite_command_line.c_str()))
1178 Записывает в bCommandLineReceived значение true
1180 Вызывает RetrieveFromInviteCommandLine(TaskResult.Commandline)
1182 Вызывает OnEventComplete()
```

<a id="sym-556937"></a>

## FOnlineAsyncTaskRailGetUserInvite::RetrieveFromInviteCommandLine

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1185 · function

```
void FOnlineAsyncTaskRailGetUserInvite::RetrieveFromInviteCommandLine(const FString & InviteCommandline)
```

AST · строки 1185–1225

```
1187 Если (!InviteCommandline.IsEmpty())
1189   Вызывает InviteCommandline.ParseIntoArray(MetadataKeys, RAIL_METADATA_KEY_SEPARATOR)
1192 Если (MetadataKeys.Num() > 0)
1194   Объявляет — rail::RailArray<rail::RailString> RailPresenceKeys(MetadataKeys.Num());
1195   Цикл — for (int32 KeyIdx = 0; KeyIdx < MetadataKeys.Num(); ++KeyIdx)
1197     Объявляет — const FPresenceKey& KeyStr = MetadataKeys[KeyIdx];
1198     Объявляет — rail::RailString Key;
1199     Вызывает ToRailString(KeyStr, Key)
1200     Вызывает RailPresenceKeys.push_back(Key)
1202   Вызывает ensure(RailPresenceKeys.size() == MetadataKeys.Num())
1204   Если (rail::IRailFriends* RailFriends = RailSdkWrapper::Get().RailFriends())
1206     Объявляет — rail::RailResult Result = RailFriends->AsyncGetFriendMetadata(RailUserId, RailPresenceKeys, RailString());
1207     Если (Result != RailResult::kSuccess)
1209       Записывает в bMetadataReceived значение true
1210       Записывает в MetadataReceivedResult значение Result
1213   Иначе
1215     Записывает в bMetadataReceived значение true
1216     Записывает в MetadataReceivedResult значение RailResult::kErrorFriends
1219 Иначе
1222   Записывает в bMetadataReceived значение true
1223   Записывает в MetadataReceivedResult значение RailResult::kSuccess
```

<a id="sym-556938"></a>

## FOnlineAsyncTaskRailGetUserInvite::OnEventComplete

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1227 · function

```
void FOnlineAsyncTaskRailGetUserInvite::OnEventComplete()
```

AST · строки 1227–1251

```
1229 Если (bCommandLineReceived && bMetadataReceived)
1231   Если ((MetadataReceivedResult == RailResult::kSuccess) && (CommandLineResult == RailResult::kSuccess))
1233     Записывает в TaskResult.Error.bSucceeded значение true
1235   Иначе
1235     Если ((MetadataReceivedResult != RailResult::kSuccess) && (CommandLineResult != RailResult::kSuccess))
1237       Вызывает TaskResult.Error.SetFromErrorCode(FString::Printf(TEXT("Both async tasks failed Meta: %d CmdLine: %d"), *LexToString(MetadataReceivedResult), *LexToString(CommandLineResult)))
1239     Иначе
1239       Если (MetadataReceivedResult != RailResult::kSuccess)
1241         Вызывает ParseRailResult(MetadataReceivedResult, TaskResult.Error)
1243       Иначе
1243         Если (CommandLineResult != RailResult::kSuccess)
1245           Вызывает ParseRailResult(CommandLineResult, TaskResult.Error)
1248   Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
1249   Записывает в bIsComplete значение true
```

<a id="sym-556939"></a>

## FOnlineAsyncTaskRailGetUserInvite::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1253 · function

```
void FOnlineAsyncTaskRailGetUserInvite::Finalize()
```

Передаёт управление FOnlineAsyncTaskRail::Finalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1253–1259

```
1258 Вызывает FOnlineAsyncTaskRail::Finalize()
```

<a id="sym-556940"></a>

## FOnlineAsyncTaskRailGetUserInvite::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1261 · function

```
void FOnlineAsyncTaskRailGetUserInvite::TriggerDelegates()
```

Передаёт управление CompletionDelegate.ExecuteIfBound с аргументами TaskResult. Сам вызов записан как отдельная инструкция.

AST · строки 1261–1264

```
1263 Вызывает CompletionDelegate.ExecuteIfBound(TaskResult)
```

<a id="sym-556941"></a>

## FOnlineAsyncTaskRailClearAllMetadata::FOnlineAsyncTaskRailClearAllMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1266 · function

```
FOnlineAsyncTaskRailClearAllMetadata::FOnlineAsyncTaskRailClearAllMetadata(FOnlineSubsystemTencent * InSubsystem,const FUniqueNetIdRail & InUserId)
```

AST · строки 1266–1270

```
1267 Инициализирует — : FOnlineAsyncTaskRail(InSubsystem, {rail::kRailEventFriendsClearMetadataResult}) , RailUserId((rail::RailID)InUserId)
1269 Пустое тело функции.
```

<a id="sym-556942"></a>

## FOnlineAsyncTaskRailClearAllMetadata::~FOnlineAsyncTaskRailClearAllMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1272 · function

```
FOnlineAsyncTaskRailClearAllMetadata::~FOnlineAsyncTaskRailClearAllMetadata()
```

AST · строки 1272–1274

```
1273 Пустое тело функции.
```

<a id="sym-556943"></a>

## FOnlineAsyncTaskRailClearAllMetadata::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1276 · function

```
void FOnlineAsyncTaskRailClearAllMetadata::Initialize()
```

AST · строки 1276–1291

```
1278 Объявляет — rail::RailResult Result = rail::RailResult::kErrorUnknown;
1279 Если (rail::IRailFriends* RailFriends = RailSdkWrapper::Get().RailFriends())
1281   Вызывает FOnlineAsyncTaskRail::Initialize()
1282   Записывает в Result значение RailFriends->AsyncClearAllMyMetadata(RailString())
1285 Если (Result != rail::RailResult::kSuccess)
1287   Вызывает ParseRailResult(Result, TaskResult)
1288   Записывает в bWasSuccessful значение TaskResult.WasSuccessful()
1289   Записывает в bIsComplete значение true
```

<a id="sym-556944"></a>

## FOnlineAsyncTaskRailClearAllMetadata::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1293 · function

```
void FOnlineAsyncTaskRailClearAllMetadata::OnRailEvent(RAIL_EVENT_ID event_id,EventBase * param)
```

AST · строки 1293–1304

```
1295 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskRailClearAllMetadata::OnRailEvent"))
1296 Выбор ветви — switch (event_id)
1298   Ветка rail::kRailEventFriendsClearMetadataResult
1299     Вызывает OnRailEventFriendsClearAllMetadataResult(static_cast<rail_event::RailFriendsClearMetadataResult*>(param))
1300     Выходит из ближайшего цикла или switch — break;
1301   Ветка default
1302     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-556945"></a>

## FOnlineAsyncTaskRailClearAllMetadata::OnRailEventFriendsClearAllMetadataResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1306 · function

```
void FOnlineAsyncTaskRailClearAllMetadata::OnRailEventFriendsClearAllMetadataResult(const rail_event::RailFriendsClearMetadataResult * MetadataResult)
```

AST · строки 1306–1313

```
1308 Вызывает ParseRailResult(MetadataResult, TaskResult)
1309 Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncTaskRailClearAllMetadata::OnRailEventFriendsClearAllMetadataResult Result: %s"), *TaskResult.ToLogString())
1311 Записывает в bWasSuccessful значение TaskResult.WasSuccessful()
1312 Записывает в bIsComplete значение true
```

<a id="sym-556946"></a>

## FOnlineAsyncTaskRailClearAllMetadata::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1315 · function

```
void FOnlineAsyncTaskRailClearAllMetadata::Finalize()
```

Передаёт управление FOnlineAsyncTaskRail::Finalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1315–1321

```
1320 Вызывает FOnlineAsyncTaskRail::Finalize()
```

<a id="sym-556947"></a>

## FOnlineAsyncTaskRailClearAllMetadata::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1323 · function

```
void FOnlineAsyncTaskRailClearAllMetadata::TriggerDelegates()
```

AST · строки 1323–1325

```
1324 Пустое тело функции.
```

<a id="sym-556948"></a>

## FOnlineAsyncTaskRailAddFriend::FOnlineAsyncTaskRailAddFriend

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1327 · function

```
FOnlineAsyncTaskRailAddFriend::FOnlineAsyncTaskRailAddFriend(FOnlineSubsystemTencent * InSubsystem,const FUniqueNetIdRail & InUserId,const FOnOnlineAsyncTaskRailAddFriendComplete & InCompletionDelegate)
```

AST · строки 1327–1332

```
1328 Инициализирует — : FOnlineAsyncTaskRail(InSubsystem, {rail::kRailEventFriendsAddFriendResult}) , RailUserId((rail::RailID)InUserId) , CompletionDelegate(InCompletionDelegate)
1331 Пустое тело функции.
```

<a id="sym-556949"></a>

## FOnlineAsyncTaskRailAddFriend::~FOnlineAsyncTaskRailAddFriend

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1334 · function

```
FOnlineAsyncTaskRailAddFriend::~FOnlineAsyncTaskRailAddFriend()
```

AST · строки 1334–1336

```
1335 Пустое тело функции.
```

<a id="sym-556950"></a>

## FOnlineAsyncTaskRailAddFriend::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1338 · function

```
void FOnlineAsyncTaskRailAddFriend::Initialize()
```

AST · строки 1338–1357

```
1340 Объявляет — rail::RailResult Result = rail::RailResult::kErrorUnknown;
1341 Если (rail::IRailFriends* RailFriends = RailSdkWrapper::Get().RailFriends())
1343   Вызывает FOnlineAsyncTaskRail::Initialize()
1345   Объявляет — RailFriendsAddFriendRequest AddFriendRequest;
1346   Записывает в AddFriendRequest.target_rail_id значение RailUserId
1348   Записывает в Result значение RailFriends->AsyncAddFriend(AddFriendRequest, rail::RailString())
1351 Если (Result != rail::RailResult::kSuccess)
1353   Вызывает ParseRailResult(Result, TaskResult)
1354   Записывает в bWasSuccessful значение TaskResult.WasSuccessful()
1355   Записывает в bIsComplete значение true
```

<a id="sym-556951"></a>

## FOnlineAsyncTaskRailAddFriend::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1359 · function

```
void FOnlineAsyncTaskRailAddFriend::OnRailEvent(RAIL_EVENT_ID event_id,EventBase * param)
```

AST · строки 1359–1372

```
1361 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskRailClearAllMetadata::OnRailEvent"))
1362 Выбор ветви — switch (event_id)
1364   Ветка rail::kRailEventFriendsAddFriendResult
1366     Вызывает OnRailEventFriendsAddFriendResult(static_cast<rail_event::RailFriendsAddFriendResult*>(param))
1367     Выходит из ближайшего цикла или switch — break;
1369   Ветка default
1370     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-556952"></a>

## FOnlineAsyncTaskRailAddFriend::OnRailEventFriendsAddFriendResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1374 · function

```
void FOnlineAsyncTaskRailAddFriend::OnRailEventFriendsAddFriendResult(const rail_event::RailFriendsAddFriendResult * AddFriendResult)
```

AST · строки 1374–1381

```
1376 Вызывает ParseRailResult(AddFriendResult, TaskResult)
1377 Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncTaskRailAddFriend::OnRailEventFriendsAddFriendResult Result: %s"), *TaskResult.ToLogString())
1379 Записывает в bWasSuccessful значение TaskResult.WasSuccessful()
1380 Записывает в bIsComplete значение true
```

<a id="sym-556953"></a>

## FOnlineAsyncTaskRailAddFriend::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1383 · function

```
void FOnlineAsyncTaskRailAddFriend::TriggerDelegates()
```

Передаёт управление CompletionDelegate.ExecuteIfBound с аргументами TaskResult. Сам вызов записан как отдельная инструкция.

AST · строки 1383–1386

```
1385 Вызывает CompletionDelegate.ExecuteIfBound(TaskResult)
```

<a id="sym-556954"></a>

## FOnlineAsyncTaskRailGetUsersInfo::FOnlineAsyncTaskRailGetUsersInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1390 · function

```
FOnlineAsyncTaskRailGetUsersInfo::FOnlineAsyncTaskRailGetUsersInfo(FOnlineSubsystemTencent * InSubsystem,const TArray<FUniqueNetIdRef> & InUserIds,const FOnOnlineAsyncTaskRailGetUsersInfoComplete & InCompletionDelegate)
```

AST · строки 1390–1396

```
1391 Инициализирует — : FOnlineAsyncTaskRail(InSubsystem, {rail::kRailEventUsersGetUsersInfo}) , UserIds(InUserIds) , CompletionDelegate(InCompletionDelegate)
1395 Записывает в RequestId значение RequestIdCounter.Increment()
```

<a id="sym-556955"></a>

## FOnlineAsyncTaskRailGetUsersInfo::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1398 · function

```
void FOnlineAsyncTaskRailGetUsersInfo::Initialize()
```

AST · строки 1398–1422

```
1401 Объявляет — rail::RailResult Result = rail::RailResult::kErrorUnknown;
1402 Если (rail::IRailUsersHelper* const UsersHelper = RailSdkWrapper::Get().RailUsersHelper())
1404   Вызывает FOnlineAsyncTaskRail::Initialize()
1405   Объявляет — rail::RailArray<rail::RailID> RailIds;
1406   Перебор — for (const FUniqueNetIdRef& UserId : UserIds)
1408     Вызывает RailIds.push_back(StaticCastSharedRef<const FUniqueNetIdRail>(UserId)->RailID)
1410   Объявляет — const FString UserData = FString::FromInt(RequestId);
1411   Объявляет — rail::RailString RailUserData;
1412   Вызывает ToRailString(UserData, RailUserData)
1413   Записывает в Result значение UsersHelper->AsyncGetUsersInfo(RailIds, RailUserData)
1416 Если (Result != rail::RailResult::kSuccess)
1418   Вызывает ParseRailResult(Result, TaskResult.Error)
1419   Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
1420   Записывает в bIsComplete значение true
```

<a id="sym-556956"></a>

## FOnlineAsyncTaskRailGetUsersInfo::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1424 · function

```
void FOnlineAsyncTaskRailGetUsersInfo::OnRailEvent(RAIL_EVENT_ID event_id,EventBase * param)
```

AST · строки 1424–1448

```
1426 Объявляет — const int32 ParamRequestId = FCStringAnsi::Atoi(param->user_data.c_str());
1427 Объявляет — const bool bMatchesRequestId = (ParamRequestId == RequestId);
1428 Если (bMatchesRequestId)
1430   Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskRailGetUsersInfo::OnRailEvent"))
1431   Выбор ветви — switch (event_id)
1433     Ветка rail::kRailEventUsersGetUsersInfo
1434       Вызывает OnRailEventUsersGetUsersInfo(static_cast<rail_event::RailUsersInfoData*>(param))
1435       Выходит из ближайшего цикла или switch — break;
1436     Ветка default
1437       Выходит из ближайшего цикла или switch — break;
1440 Иначе
1442   Объявляет — const bool bParamRequestIdIsEmpty = (param->user_data.size() == 0);
1443   Если (bParamRequestIdIsEmpty)
1445     Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineAsyncTaskRailGetUsersInfo::OnRailEvent: Received event %d with empty user_data"), static_cast<int32>(event_id))
```

<a id="sym-556957"></a>

## FOnlineAsyncTaskRailGetUsersInfo::OnRailEventUsersGetUsersInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1450 · function

```
void FOnlineAsyncTaskRailGetUsersInfo::OnRailEventUsersGetUsersInfo(const rail_event::RailUsersInfoData * UsersInfoData)
```

AST · строки 1450–1477

```
1452 Вызывает ParseRailResult(UsersInfoData, TaskResult.Error)
1453 Вызывает UE_LOG_ONLINE(Log, TEXT("OnRailEventUsersGetUsersInfo Result: %s"), *TaskResult.Error.ToLogString())
1455 Если (UsersInfoData)
1457   Вызывает TaskResult.UserInfos.Reserve(UsersInfoData->user_info_list.size())
1458   Цикл — for (uint32 Index = 0; Index < UsersInfoData->user_info_list.size(); ++Index)
1460     Объявляет — const rail::PlayerPersonalInfo& RailInfo = UsersInfoData->user_info_list[Index];
1461     Если (RailInfo.error_code == rail::kSuccess)
1463       Объявляет — FUniqueNetIdRailRef RailId = FUniqueNetIdRail::Create(RailInfo.rail_id);
1464       Объявляет — FOnlineUserInfoTencentRef OnlineUser = MakeShared<FOnlineUserInfoTencent>(RailId);
1465       Вызывает OnlineUser->SetUserAttribute(USER_ATTR_DISPLAYNAME, LexToString(RailInfo.rail_name))
1466       Вызывает TaskResult.UserInfos.Emplace(OnlineUser)
1468     Иначе
1470       Вызывает UE_LOG_ONLINE(Log, TEXT("OnRailEventUsersGetUsersInfo: User %llu has error %s"), RailInfo.rail_id.get_id(), *LexToString(RailInfo.error_code))
1475 Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
1476 Записывает в bIsComplete значение true
```

<a id="sym-556958"></a>

## FOnlineAsyncTaskRailGetUsersInfo::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1479 · function

```
void FOnlineAsyncTaskRailGetUsersInfo::TriggerDelegates()
```

Передаёт управление CompletionDelegate.ExecuteIfBound с аргументами TaskResult. Сам вызов записан как отдельная инструкция.

AST · строки 1479–1482

```
1481 Вызывает CompletionDelegate.ExecuteIfBound(TaskResult)
```

<a id="sym-556959"></a>

## FOnlineAsyncEventRailSystemStateChanged::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1484 · function

```
void FOnlineAsyncEventRailSystemStateChanged::Finalize()
```

AST · строки 1484–1487

```
1485 Пустое тело функции.
```

<a id="sym-556960"></a>

## FOnlineAsyncEventRailSystemStateChanged::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1489 · function

```
void FOnlineAsyncEventRailSystemStateChanged::TriggerDelegates()
```

AST · строки 1489–1523

```
1491 Выбор ветви — switch (State)
1493   Ветка rail::RailSystemState::kSystemStateUnknown
1494   Ветка rail::RailSystemState::kSystemStatePlatformOffline
1495   Ветка rail::RailSystemState::kSystemStatePlatformExit
1496     Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncEventRailSystemStateChanged: Calling identity logout on system state %s"), *LexToString(State))
1498     Объявляет — IOnlineIdentityPtr Identity = Subsystem->GetIdentityInterface();
1499     Если (ensure(Identity.IsValid()))
1501       Объявляет — static const constexpr int32 LocalUserNum = 0;
1502       Вызывает Identity->Logout(LocalUserNum)
1505     Выходит из ближайшего цикла или switch — break;
1506   Ветка rail::RailSystemState::kSystemStatePlatformOnline
1507     Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncEventRailSystemStateChanged: Platform went online, but not doing anything, waiting for game to call identity login"))
1508     Выходит из ближайшего цикла или switch — break;
1510   Ветка rail::RailSystemState::kSystemStatePlayerOwnershipExpired
1511   Ветка rail::RailSystemState::kSystemStatePlayerOwnershipActivated
1512     Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncEventRailSystemStateChanged: Unsure of what to do for player ownership state %s"), *LexToString(State))
1513     Выходит из ближайшего цикла или switch — break;
1514   Ветка rail::RailSystemState::kSystemStateGameExitByAntiAddiction
1515     Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncEventRailSystemStateChanged: Exiting the game by AntiAddiction on state %s"), *LexToString(State))
1516     Вызывает FPlayTimeLimitImpl::Get().GameExitByRequest()
1517     Выходит из ближайшего цикла или switch — break;
1519   Ветка default
1520     Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncEventRailSystemStateChanged: Unexpected state %s"), *LexToString(State))
1521     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-556961"></a>

## FOnlineAsyncEventRailShowFloatingWindow::FOnlineAsyncEventRailShowFloatingWindow

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1525 · function

```
FOnlineAsyncEventRailShowFloatingWindow::FOnlineAsyncEventRailShowFloatingWindow(FOnlineSubsystemTencent * InSubsystem,const rail::rail_event::ShowFloatingWindowResult * InParams)
```

AST · строки 1525–1530

```
1526 Инициализирует — : FOnlineAsyncEventRail(InSubsystem)
1528 Вызывает ParseRailResult(InParams, TaskResult.Error)
1529 Записывает в TaskResult.bOpened значение InParams ? InParams->is_show : false
```

<a id="sym-556962"></a>

## FOnlineAsyncEventRailShowFloatingWindow::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1532 · function

```
void FOnlineAsyncEventRailShowFloatingWindow::Finalize()
```

Передаёт управление FOnlineAsyncEventRail::Finalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1532–1536

```
1535 Вызывает FOnlineAsyncEventRail::Finalize()
```

<a id="sym-556963"></a>

## FOnlineAsyncEventRailShowFloatingWindow::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1538 · function

```
void FOnlineAsyncEventRailShowFloatingWindow::TriggerDelegates()
```

AST · строки 1538–1543

```
1540 Вызывает FOnlineAsyncEventRail::TriggerDelegates()
1541 Объявляет — IOnlineExternalUIPtr ExternalUIInterface = Subsystem->GetExternalUIInterface();
1542 Вызывает ExternalUIInterface->TriggerOnExternalUIChangeDelegates(TaskResult.bOpened)
```

<a id="sym-556964"></a>

## FOnlineAsyncEventRailShowFloatingNotifyWindow::FOnlineAsyncEventRailShowFloatingNotifyWindow

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1545 · function

```
FOnlineAsyncEventRailShowFloatingNotifyWindow::FOnlineAsyncEventRailShowFloatingNotifyWindow(FOnlineSubsystemTencent * InSubsystem,const rail::rail_event::ShowNotifyWindow * InParams)
```

AST · строки 1545–1555

```
1546 Инициализирует — : FOnlineAsyncEventRail(InSubsystem) , bShowAntiAddictionMessage(false)
1549 Если (InParams && InParams->window_type == rail::kRailNotifyWindowAntiAddiction)
1552   Записывает в bShowAntiAddictionMessage значение true
1553   Вызывает Payload.FromJson(LexToString(InParams->json_content))
```

<a id="sym-556965"></a>

## FOnlineAsyncEventRailShowFloatingNotifyWindow::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1557 · function

```
void FOnlineAsyncEventRailShowFloatingNotifyWindow::TriggerDelegates()
```

AST · строки 1557–1567

```
1559 Если (bShowAntiAddictionMessage)
1561   Объявляет — FOnlineSubsystemTencent* OSS = StaticCast<FOnlineSubsystemTencent*>(IOnlineSubsystem::Get(TENCENT_SUBSYSTEM));
1562   Если (OSS)
1564     Вызывает OSS->TriggerOnAASDialogDelegates(Payload.DialogTitle, Payload.DialogText, Payload.ButtonText)
```

<a id="sym-556966"></a>

## FOnlineAsyncEventRailInviteSent::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1569 · function

```
void FOnlineAsyncEventRailInviteSent::Finalize()
```

AST · строки 1569–1572

```
1570 Пустое тело функции.
```

<a id="sym-556967"></a>

## FOnlineAsyncEventRailInviteSent::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1574 · function

```
void FOnlineAsyncEventRailInviteSent::TriggerDelegates()
```

AST · строки 1574–1577

```
1575 Пустое тело функции.
```

<a id="sym-556968"></a>

## FOnlineAsyncEventRailInviteSentEx::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1579 · function

```
void FOnlineAsyncEventRailInviteSentEx::Finalize()
```

AST · строки 1579–1582

```
1580 Пустое тело функции.
```

<a id="sym-556969"></a>

## FOnlineAsyncEventRailInviteSentEx::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1584 · function

```
void FOnlineAsyncEventRailInviteSentEx::TriggerDelegates()
```

AST · строки 1584–1587

```
1585 Пустое тело функции.
```

<a id="sym-556970"></a>

## FOnlineAsyncEventRailInviteResponse::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1589 · function

```
void FOnlineAsyncEventRailInviteResponse::Finalize()
```

AST · строки 1589–1625

```
1591 Если (Response == rail::kRailInviteResponseTypeAccepted)
1593   Объявляет — IOnlineIdentityPtr IdentityInt = Subsystem->GetIdentityInterface();
1594   Если (IdentityInt.IsValid())
1596     Объявляет — FUniqueNetIdRailRef UserId = FUniqueNetIdRail::Create(InviteeId);
1597     Если (IdentityInt->GetLoginStatus(*UserId) == ELoginStatus::LoggedIn)
1599       Объявляет — FUniqueNetIdRailRef RemoteUserId = FUniqueNetIdRail::Create(InviterId);
1601       Объявляет — FOnlineSessionTencentRailPtr SessionInt = StaticCastSharedPtr<FOnlineSessionTencentRail>(Subsystem->GetSessionInterface());
1602       Если (SessionInt.IsValid())
1604         Вызывает SessionInt->QueryAcceptedUserInvitation(UserId, RemoteUserId)
1606       Иначе
1608         Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncEventRailInviteResponse: No session interface"))
1611     Иначе
1613       Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncEventRailInviteResponse: No user logged in"))
1616   Иначе
1618     Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncEventRailInviteResponse: No identity interface"))
1621 Иначе
1623   Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncEventRailInviteResponse: Invite not accepted %d"), static_cast<int32>(Response))
```

<a id="sym-556971"></a>

## FOnlineAsyncEventRailInviteResponse::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1627 · function

```
void FOnlineAsyncEventRailInviteResponse::TriggerDelegates()
```

AST · строки 1627–1631

```
1628 Пустое тело функции.
```

<a id="sym-556972"></a>

## FOnlineAsyncEventRailJoinGameByUser::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1633 · function

```
void FOnlineAsyncEventRailJoinGameByUser::Finalize()
```

AST · строки 1633–1662

```
1635 Объявляет — IOnlineIdentityPtr IdentityInt = Subsystem->GetIdentityInterface();
1636 Если (IdentityInt.IsValid())
1638   Объявляет — FUniqueNetIdRailPtr UserId = StaticCastSharedPtr<const FUniqueNetIdRail>(GetFirstSignedInUser(IdentityInt));
1639   Если (UserId.IsValid() && IdentityInt->GetLoginStatus(*UserId) == ELoginStatus::LoggedIn)
1641     Объявляет — FUniqueNetIdRailRef RemoteUserId = FUniqueNetIdRail::Create(UserToJoin);
1643     Объявляет — FOnlineSessionTencentRailPtr SessionInt = StaticCastSharedPtr<FOnlineSessionTencentRail>(Subsystem->GetSessionInterface());
1644     Если (SessionInt.IsValid())
1646       Вызывает SessionInt->QueryAcceptedUserInvitation(UserId.ToSharedRef(), RemoteUserId)
1648     Иначе
1650       Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncEventRailInviteResponse: No session interface"))
1653   Иначе
1655     Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncEventRailJoinGameByUser: No user logged in"))
1658 Иначе
1660   Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncEventRailInviteResponse: No identity interface"))
```

<a id="sym-556973"></a>

## FOnlineAsyncEventRailJoinGameByUser::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1664 · function

```
void FOnlineAsyncEventRailJoinGameByUser::TriggerDelegates()
```

AST · строки 1664–1668

```
1665 Пустое тело функции.
```

<a id="sym-556974"></a>

## FOnlineAsyncEventRailJoinGameResult::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1670 · function

```
void FOnlineAsyncEventRailJoinGameResult::Finalize()
```

AST · строки 1670–1673

```
1671 Пустое тело функции.
```

<a id="sym-556975"></a>

## FOnlineAsyncEventRailJoinGameResult::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1675 · function

```
void FOnlineAsyncEventRailJoinGameResult::TriggerDelegates()
```

AST · строки 1675–1678

```
1676 Пустое тело функции.
```

<a id="sym-556976"></a>

## FOnlineAsyncEventRailFriendsListChanged::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1680 · function

```
void FOnlineAsyncEventRailFriendsListChanged::TriggerDelegates()
```

AST · строки 1680–1708

```
1682 Объявляет — IOnlineIdentityPtr IdentityInt = Subsystem->GetIdentityInterface();
1683 Объявляет — FOnlineFriendsTencentPtr FriendsInt = StaticCastSharedPtr<FOnlineFriendsTencent>(Subsystem->GetFriendsInterface());
1684 Если (IdentityInt.IsValid() && FriendsInt.IsValid())
1686   Объявляет — FUniqueNetIdRailPtr UniqueNetId = StaticCastSharedPtr<const FUniqueNetIdRail>(IdentityInt->CreateUniquePlayerId(reinterpret_cast<uint8*>(&UserId), sizeof(UserId)));
1687   Если (UniqueNetId.IsValid())
1689     Объявляет — ELoginStatus::Type LoginStatus = IdentityInt->GetLoginStatus(*UniqueNetId);
1690     Если (LoginStatus == ELoginStatus::LoggedIn)
1692       Вызывает FriendsInt->OnRailFriendsListChanged(*UniqueNetId)
1694     Иначе
1696       Вызывает UE_LOG_ONLINE(Verbose, TEXT("FOnlineAsyncEventRailFriendsListChanged: User %s is not logged in, status is %s"), *UniqueNetId->ToDebugString(), ELoginStatus::ToString(LoginStatus))
1699   Иначе
1701     Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineAsyncEventRailFriendsListChanged: Failed to create a unique player id for rail id %llu"), UserId.get_id())
1704 Иначе
1706   Вызывает UE_LOG_ONLINE(Verbose, TEXT("FOnlineAsyncEventRailFriendsListChanged: Missing identity or friends interface"))
```

<a id="sym-556977"></a>

## FOnlineAsyncEventRailFriendsOnlineStateChanged::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1710 · function

```
void FOnlineAsyncEventRailFriendsOnlineStateChanged::Finalize()
```

AST · строки 1710–1722

```
1712 Если (OnlineState.friend_rail_id != rail::kInvalidRailId)
1714   Объявляет — IOnlinePresencePtr PresenceInt = Subsystem->GetPresenceInterface();
1715   Если (PresenceInt.IsValid())
1717     Объявляет — FOnlinePresenceTencentPtr TencentPresenceInt = StaticCastSharedPtr<FOnlinePresenceTencent>(PresenceInt);
1718     Объявляет — FUniqueNetIdRef UserId = FUniqueNetIdRail::Create(OnlineState.friend_rail_id);
1719     Вызывает TencentPresenceInt->SetUserOnlineState(*UserId, RailOnlineStateToOnlinePresence(OnlineState.friend_online_state))
```

<a id="sym-556978"></a>

## FOnlineAsyncEventRailFriendsMetadataChanged::FOnlineAsyncEventRailFriendsMetadataChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1724 · function

```
FOnlineAsyncEventRailFriendsMetadataChanged::FOnlineAsyncEventRailFriendsMetadataChanged(FOnlineSubsystemTencent * InSubsystem,const rail::rail_event::RailFriendsMetadataChanged * InParams)
```

AST · строки 1724–1744

```
1725 Инициализирует — : FOnlineAsyncEventRail(InSubsystem)
1727 Если (InParams)
1729   Цикл — for (uint32 Index = 0; Index < InParams->friends_changed_metadata.size(); ++Index)
1731     Объявляет — const rail::RailFriendMetadata& ChangedFriend = InParams->friends_changed_metadata[Index];
1732     Если (ChangedFriend.friend_rail_id != rail::kInvalidRailId && ChangedFriend.metadatas.size() > 0)
1735       Объявляет — FMetadataPropertiesRail Metadata;
1736       Вызывает FillMetadataFromRailResult(ChangedFriend, Metadata)
1737       Если (Metadata.Num() > 0)
1739         Вызывает ChangedMetadata.Emplace(FUniqueNetIdRail::Create(ChangedFriend.friend_rail_id), Metadata)
```

<a id="sym-556979"></a>

## FOnlineAsyncEventRailFriendsMetadataChanged::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1746 · function

```
void FOnlineAsyncEventRailFriendsMetadataChanged::TriggerDelegates()
```

AST · строки 1746–1760

```
1748 Перебор — for (const TPair<FUniqueNetIdRef, FMetadataPropertiesRail>& FriendMetadata : ChangedMetadata)
1750   Вызывает UE_LOG_ONLINE(Verbose, TEXT("FriendsMetadataChanged: User: %s Count: %d"), *FriendMetadata.Key->ToDebugString(), FriendMetadata.Value.Num())
1751   Если (UE_LOG_ACTIVE(LogOnline, VeryVerbose))
1753     Перебор — for (const TPair<FString, FVariantData>& Changes : FriendMetadata.Value)
1755       Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT(" - %s : %s"), *Changes.Key, *Changes.Value.ToString())
1758   Вызывает Subsystem->TriggerOnFriendMetadataChangedDelegates(*FriendMetadata.Key, FriendMetadata.Value)
```

<a id="sym-556980"></a>

## FOnlineAsyncTaskRailQueryFriendsPresence::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1762 · function

```
void FOnlineAsyncTaskRailQueryFriendsPresence::Initialize()
```

AST · строки 1762–1789

```
1764 Объявляет — IOnlinePresencePtr PresenceInt = Subsystem->GetPresenceInterface();
1765 Если (PresenceInt.IsValid())
1767   Объявляет — IOnlinePresence::FOnPresenceTaskCompleteDelegate UserCompletionDelegate;
1768   Вызывает UserCompletionDelegate.BindLambda([this](const FUniqueNetId& User, bool bInWasSuccessful) { TaskResult.QueryCount++; TaskResult.SuccessCount += (bInWasSuccessful ? 1 : 0); if (TaskResult.QueryCount >= FriendsList.Num()) { TaskResult.Error.bSucceeded = (TaskResult.SuccessCount == FriendsList.Num()); if (!TaskResult.Error.WasSuccessful()) { TaskResult.Error.SetFromErrorCode(TEXT("railPresence.query_friends_failure")); } bWasSuccessful = TaskResult.Error.WasSuccessful(); bIsComplete = true; } })
1784   Перебор — for (const FUniqueNetIdRef& Friend : FriendsList)
1786     Вызывает PresenceInt->QueryPresence(*Friend, UserCompletionDelegate)
```

<a id="sym-556981"></a>

## FOnlineAsyncTaskRailQueryFriendsPresence::Initialize::__anon75bbed330202

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1769 · function

```
FOnlineAsyncTaskRailQueryFriendsPresence::Initialize::__anon75bbed330202(const FUniqueNetId& User, bool bInWasSuccessful)
```

Лямбда AST · строки 1769–1782

```
1768 Захват лямбды — [this]
1770 Операция — TaskResult.QueryCount++
1771 Обновляет TaskResult.SuccessCount операцией += с (bInWasSuccessful ? 1 : 0)
1772 Если (TaskResult.QueryCount >= FriendsList.Num())
1774   Записывает в TaskResult.Error.bSucceeded значение (TaskResult.SuccessCount == FriendsList.Num())
1775   Если (!TaskResult.Error.WasSuccessful())
1777     Вызывает TaskResult.Error.SetFromErrorCode(TEXT("railPresence.query_friends_failure"))
1779   Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
1780   Записывает в bIsComplete значение true
```

<a id="sym-556982"></a>

## FOnlineAsyncTaskRailQueryFriendsPresence::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1791 · function

```
void FOnlineAsyncTaskRailQueryFriendsPresence::Finalize()
```

AST · строки 1791–1793

```
1792 Пустое тело функции.
```

<a id="sym-556983"></a>

## FOnlineAsyncTaskRailQueryFriendsPresence::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1795 · function

```
void FOnlineAsyncTaskRailQueryFriendsPresence::TriggerDelegates()
```

Передаёт управление CompletionDelegate.ExecuteIfBound с аргументами TaskResult. Сам вызов записан как отдельная инструкция.

AST · строки 1795–1798

```
1797 Вызывает CompletionDelegate.ExecuteIfBound(TaskResult)
```

<a id="sym-556984"></a>

## FOnlineAsyncTaskRailSendInvite::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1800 · function

```
void FOnlineAsyncTaskRailSendInvite::Initialize()
```

AST · строки 1800–1826

```
1802 Объявляет — rail::RailResult Result = rail::RailResult::kErrorUnknown;
1803 Если (rail::IRailUsersHelper* const UsersHelper = RailSdkWrapper::Get().RailUsersHelper())
1805   Вызывает FOnlineAsyncTaskRail::Initialize()
1807   Объявляет — RailInviteOptions Options;
1808   Записывает в Options.invite_type значение EnumRailUsersInviteType::kRailUsersInviteTypeGame
1810   Объявляет — rail::RailArray<rail::RailID> RailIds;
1811   Перебор — for (const FUniqueNetIdRef& UserId : UserIds)
1813     Вызывает RailIds.push_back(StaticCastSharedRef<const FUniqueNetIdRail>(UserId)->RailID)
1815   Объявляет — rail::RailString RailInviteStr;
1816   Вызывает ToRailString(TaskResult.InviteStr, RailInviteStr)
1817   Записывает в Result значение UsersHelper->AsyncInviteUsers(RailInviteStr, RailIds, Options, RailString())
1820 Если (Result != rail::RailResult::kSuccess)
1822   Вызывает ParseRailResult(Result, TaskResult.Error)
1823   Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
1824   Записывает в bIsComplete значение true
```

<a id="sym-556985"></a>

## FOnlineAsyncTaskRailSendInvite::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1828 · function

```
void FOnlineAsyncTaskRailSendInvite::Finalize()
```

Передаёт управление FOnlineAsyncTaskRail::Finalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1828–1831

```
1830 Вызывает FOnlineAsyncTaskRail::Finalize()
```

<a id="sym-556986"></a>

## FOnlineAsyncTaskRailSendInvite::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1832 · function

```
void FOnlineAsyncTaskRailSendInvite::TriggerDelegates()
```

Передаёт управление CompletionDelegate.ExecuteIfBound с аргументами TaskResult. Сам вызов записан как отдельная инструкция.

AST · строки 1832–1835

```
1834 Вызывает CompletionDelegate.ExecuteIfBound(TaskResult)
```

<a id="sym-556987"></a>

## FOnlineAsyncTaskRailSendInvite::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1837 · function

```
void FOnlineAsyncTaskRailSendInvite::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

AST · строки 1837–1848

```
1839 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskRailSendInvite::OnRailEvent"))
1840 Выбор ветви — switch (event_id)
1842   Ветка rail::kRailEventUsersInviteUsersResult
1843     Вызывает OnRailEventFriendsSendInviteResult(static_cast<rail_event::RailUsersInviteUsersResult*>(param))
1844     Выходит из ближайшего цикла или switch — break;
1845   Ветка default
1846     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-556988"></a>

## FOnlineAsyncTaskRailSendInvite::OnRailEventFriendsSendInviteResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1850 · function

```
void FOnlineAsyncTaskRailSendInvite::OnRailEventFriendsSendInviteResult(const rail::rail_event::RailUsersInviteUsersResult * InviteResult)
```

AST · строки 1850–1857

```
1852 Вызывает ParseRailResult(InviteResult, TaskResult.Error)
1853 Вызывает UE_LOG_ONLINE(Verbose, TEXT("FOnlineAsyncTaskRailSendInvite::OnRailEventFriendsSendInviteResult Result: %s"), *TaskResult.Error.ToLogString())
1855 Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
1856 Записывает в bIsComplete значение true
```

<a id="sym-556989"></a>

## FOnlineAsyncTaskRailGetInviteDetails::FOnlineAsyncTaskRailGetInviteDetails

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1859 · function

```
FOnlineAsyncTaskRailGetInviteDetails::FOnlineAsyncTaskRailGetInviteDetails(FOnlineSubsystemTencent * InSubsystem,const FUniqueNetIdRail & InUserId,const FOnOnlineAsyncTaskRailGetInviteDetailsComplete & InCompletionDelegate)
```

AST · строки 1859–1864

```
1860 Инициализирует — : FOnlineAsyncTaskRail(InSubsystem, {rail::kRailEventUsersGetInviteDetailResult}) , RailUserId((rail::RailID)InUserId) , CompletionDelegate(InCompletionDelegate)
1863 Пустое тело функции.
```

<a id="sym-556990"></a>

## FOnlineAsyncTaskRailGetInviteDetails::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1866 · function

```
void FOnlineAsyncTaskRailGetInviteDetails::Initialize()
```

AST · строки 1866–1881

```
1868 Объявляет — rail::RailResult Result = rail::RailResult::kErrorUnknown;
1869 Если (rail::IRailUsersHelper* const UsersHelper = RailSdkWrapper::Get().RailUsersHelper())
1871   Вызывает FOnlineAsyncTaskRail::Initialize()
1872   Записывает в Result значение UsersHelper->AsyncGetInviteDetail(RailUserId, rail::kRailUsersInviteTypeGame, RailString())
1875 Если (Result != rail::RailResult::kSuccess)
1877   Вызывает ParseRailResult(Result, TaskResult.Error)
1878   Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
1879   Записывает в bIsComplete значение true
```

<a id="sym-556991"></a>

## FOnlineAsyncTaskRailGetInviteDetails::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1882 · function

```
void FOnlineAsyncTaskRailGetInviteDetails::Finalize()
```

Передаёт управление FOnlineAsyncTaskRail::Finalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1882–1885

```
1884 Вызывает FOnlineAsyncTaskRail::Finalize()
```

<a id="sym-556992"></a>

## FOnlineAsyncTaskRailGetInviteDetails::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1886 · function

```
void FOnlineAsyncTaskRailGetInviteDetails::TriggerDelegates()
```

Передаёт управление CompletionDelegate.ExecuteIfBound с аргументами TaskResult. Сам вызов записан как отдельная инструкция.

AST · строки 1886–1889

```
1888 Вызывает CompletionDelegate.ExecuteIfBound(TaskResult)
```

<a id="sym-556993"></a>

## FOnlineAsyncTaskRailGetInviteDetails::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1891 · function

```
void FOnlineAsyncTaskRailGetInviteDetails::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

AST · строки 1891–1902

```
1893 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskRailGetInviteDetails::OnRailEvent"))
1894 Выбор ветви — switch (event_id)
1896   Ветка rail::kRailEventUsersGetInviteDetailResult
1897     Вызывает OnRailEventFriendsGetInviteDetailsResult(static_cast<rail_event::RailUsersGetInviteDetailResult*>(param))
1898     Выходит из ближайшего цикла или switch — break;
1899   Ветка default
1900     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-556994"></a>

## FOnlineAsyncTaskRailGetInviteDetails::OnRailEventFriendsGetInviteDetailsResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1904 · function

```
void FOnlineAsyncTaskRailGetInviteDetails::OnRailEventFriendsGetInviteDetailsResult(const rail::rail_event::RailUsersGetInviteDetailResult * InviteDetails)
```

AST · строки 1904–1925

```
1906 Вызывает ParseRailResult(InviteDetails, TaskResult.Error)
1907 Вызывает UE_LOG_ONLINE(Log, TEXT("OnRailEventFriendsGetInviteDetailsResult Result: %s"), *TaskResult.Error.ToLogString())
1909 Если (InviteDetails)
1911   Если (RailUserId == InviteDetails->inviter_id && InviteDetails->invite_type == EnumRailUsersInviteType::kRailUsersInviteTypeGame)
1914     Записывает в TaskResult.InviteString значение LexToString(InviteDetails->command_line)
1916   Иначе
1918     Объявляет — const FUniqueNetIdRailRef RailInviterId = FUniqueNetIdRail::Create(InviteDetails->inviter_id);
1919     Вызывает UE_LOG_ONLINE(Verbose, TEXT("Unsupported or invalid invite details %s %s"), *RailInviterId->ToDebugString(), *LexToString(InviteDetails->invite_type))
1923 Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful() && !TaskResult.InviteString.IsEmpty()
1924 Записывает в bIsComplete значение true
```

<a id="sym-556995"></a>

## FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1927 · function

```
FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo(FOnlineSubsystemTencent * InSubsystem,const FUniqueNetIdRail & InUserId,const FOnOnlineAsyncTaskRailQueryFriendPlayedGamesComplete & InCompletionDelegate)
```

AST · строки 1927–1932

```
1928 Инициализирует — : FOnlineAsyncTaskRail(InSubsystem, {rail::kRailEventFriendsGetFriendPlayedGamesResult}) , CompletionDelegate(InCompletionDelegate)
1931 Записывает в TaskResult.FriendId значение StaticCastSharedRef<const FUniqueNetIdRail>(InUserId.AsShared())
```

<a id="sym-556996"></a>

## FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1934 · function

```
void FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::Initialize()
```

AST · строки 1934–1949

```
1936 Объявляет — rail::RailResult Result = rail::RailResult::kErrorUnknown;
1937 Если (rail::IRailFriends* const RailFriends = RailSdkWrapper::Get().RailFriends())
1939   Вызывает FOnlineAsyncTaskRail::Initialize()
1940   Записывает в Result значение RailFriends->AsyncQueryFriendPlayedGamesInfo((rail::RailID)(*TaskResult.FriendId), RailString())
1943 Если (Result != rail::RailResult::kSuccess)
1945   Вызывает ParseRailResult(Result, TaskResult.Error)
1946   Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
1947   Записывает в bIsComplete значение true
```

<a id="sym-556997"></a>

## FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1951 · function

```
void FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::Finalize()
```

Передаёт управление FOnlineAsyncTaskRail::Finalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1951–1954

```
1953 Вызывает FOnlineAsyncTaskRail::Finalize()
```

<a id="sym-556998"></a>

## FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1956 · function

```
void FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::TriggerDelegates()
```

Передаёт управление CompletionDelegate.ExecuteIfBound с аргументами TaskResult. Сам вызов записан как отдельная инструкция.

AST · строки 1956–1959

```
1958 Вызывает CompletionDelegate.ExecuteIfBound(TaskResult)
```

<a id="sym-556999"></a>

## FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1961 · function

```
void FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

AST · строки 1961–1972

```
1963 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::OnRailEvent"))
1964 Выбор ветви — switch (event_id)
1966   Ветка rail::kRailEventFriendsGetFriendPlayedGamesResult
1967     Вызывает OnRailEventQueryFriendPlayedGamesResult(static_cast<rail_event::RailFriendsQueryFriendPlayedGamesResult *>(param))
1968     Выходит из ближайшего цикла или switch — break;
1969   Ветка default
1970     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-557000"></a>

## FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::OnRailEventQueryFriendPlayedGamesResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 1974 · function

```
void FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::OnRailEventQueryFriendPlayedGamesResult(const rail::rail_event::RailFriendsQueryFriendPlayedGamesResult * PlayedGamesDetail)
```

AST · строки 1974–2005

```
1976 Вызывает ParseRailResult(PlayedGamesDetail, TaskResult.Error)
1977 Вызывает UE_LOG_ONLINE(Log, TEXT("OnRailEventQueryFriendPlayedGamesResult Result: %s"), *TaskResult.Error.ToLogString())
1979 Если (PlayedGamesDetail)
1981   Цикл — for (uint32 Index = 0; Index < PlayedGamesDetail->friend_played_games_info_list.size(); ++Index)
1983     Объявляет — const RailFriendPlayedGameInfo& PlayedGameInfo = PlayedGamesDetail->friend_played_games_info_list[Index];
1984     Если ((rail::RailID)(*TaskResult.FriendId) == PlayedGameInfo.friend_id)
1986       Объявляет — FQueryFriendPlayedGamesTaskResult::FRailGamePlayedInfo GameInfo;
1987       Записывает в GameInfo.bInServer значение PlayedGameInfo.in_game_server
1988       Записывает в GameInfo.bInRoom значение PlayedGameInfo.in_room
1991       Записывает в GameInfo.GameId значение PlayedGameInfo.game_id
1992       Записывает в GameInfo.GamePlayState значение PlayedGameInfo.friend_played_game_play_state
1994       Вызывает TaskResult.GameInfos.Emplace(GameInfo)
1996     Иначе
1998       Вызывает UE_LOG_ONLINE(Verbose, TEXT("OnRailEventQueryFriendPlayedGamesResult friend id doesn't match"))
2003 Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
2004 Записывает в bIsComplete значение true
```

